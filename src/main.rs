mod action;
mod config;
mod ipc;
mod scanner;
mod util;
mod whitelist;

use config::Config;
use scanner::{Counts, Key};
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    ffi::CString,
    fs,
    io::Write,
    os::unix::io::AsRawFd,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use util::{log_event, ROOT};

const VERSION: &str = "2.1.6";

/// Files whose change triggers a config / whitelist reload.
const WATCH_NAMES: [&str; 8] = [
    "packages.list",
    "config.json",
    "custom_whitelist.txt",
    "known_managers.txt",
    "magisk.db",
    "magisk.db-wal",
    ".allowlist",
    "package_config",
];

static STOP: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(_sig: libc::c_int) {
    STOP.store(true, Ordering::SeqCst);
}

fn out_ok(data: Value) {
    println!("{}", json!({"ok": true, "data": data}));
}

fn out_err(msg: &str) {
    println!("{}", json!({"ok": false, "error": msg}));
}

fn pid_path() -> String {
    format!("{ROOT}/rootguardd.pid")
}

fn log_path() -> String {
    format!("{ROOT}/events.jsonl")
}

fn custom_path() -> String {
    format!("{ROOT}/custom_whitelist.txt")
}

// ---------------------------------------------------------------- daemon ---

/// Single-instance lock: the daemon holds an exclusive flock on the pid file.
fn lock_pidfile() -> Option<fs::File> {
    let f = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .open(pid_path())
        .ok()?;
    if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return None;
    }
    let _ = f.set_len(0);
    let _ = (&f).write_all(std::process::id().to_string().as_bytes());
    Some(f)
}

/// Returns the daemon pid if another process currently holds the lock.
fn daemon_running() -> Option<u32> {
    let f = fs::File::open(pid_path()).ok()?;
    let held_by_other =
        unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_SH | libc::LOCK_NB) } != 0;
    if !held_by_other {
        return None;
    }
    fs::read_to_string(pid_path()).ok()?.trim().parse::<u32>().ok()
}

/// inotify on PARENT directories (Android replaces files via rename, which
/// invalidates watches placed on the files themselves). Missing directories
/// are skipped. Returns -1 if inotify is unavailable.
fn setup_inotify() -> i32 {
    let fd = unsafe { libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK) };
    if fd < 0 {
        return -1;
    }
    let mask = libc::IN_CLOSE_WRITE | libc::IN_MOVED_TO | libc::IN_CREATE;
    for dir in ["/data/system", ROOT, "/data/adb", "/data/adb/ksu", "/data/adb/ap"] {
        let Ok(c) = CString::new(dir) else { continue };
        let wd = unsafe { libc::inotify_add_watch(fd, c.as_ptr(), mask) };
        if wd < 0 {
            log_event("inotify_skip", json!({"dir": dir}));
        }
    }
    fd
}

/// Drain pending inotify events; true if a watched file name appeared.
fn drain_events(fd: i32) -> bool {
    let mut changed = false;
    let mut buf = [0u8; 4096];
    loop {
        let n = unsafe { libc::read(fd, buf.as_mut_ptr() as *mut libc::c_void, buf.len()) };
        if n <= 0 {
            break;
        }
        let n = n as usize;
        let mut off = 0usize;
        // struct inotify_event { i32 wd; u32 mask; u32 cookie; u32 len; char name[]; }
        while off + 16 <= n {
            let len = u32::from_ne_bytes([buf[off + 12], buf[off + 13], buf[off + 14], buf[off + 15]])
                as usize;
            let end = (off + 16 + len).min(n);
            let raw = &buf[off + 16..end];
            let name = raw.split(|b| *b == 0).next().unwrap_or(&[]);
            if let Ok(s) = std::str::from_utf8(name) {
                if WATCH_NAMES.contains(&s) {
                    changed = true;
                }
            }
            off += 16 + len;
        }
    }
    changed
}

fn daemon() -> i32 {
    if util::ensure_dir().is_err() {
        eprintln!("cannot create {ROOT}");
        return 1;
    }
    let _lock = match lock_pidfile() {
        Some(f) => f,
        None => {
            eprintln!("rootguardd is already running");
            return 0;
        }
    };
    unsafe {
        libc::signal(libc::SIGTERM, on_signal as libc::sighandler_t);
        libc::signal(libc::SIGINT, on_signal as libc::sighandler_t);
    }
    let _ = fs::write("/proc/self/oom_score_adj", "-1000");

    let mut ifd = setup_inotify();
    let mut cfg = Config::load();
    let mut wl = whitelist::load(&cfg);
    let mut last_sig = format!("{}|{}|{:?}", wl.complete, wl.allowed.len(), wl.errors);
    log_event(
        "daemon_start",
        json!({
            "version": VERSION,
            "mode": cfg.mode.clone(),
            "scan_interval": cfg.scan_interval,
            "inotify": ifd >= 0,
            "whitelist": wl.summary(),
        }),
    );

    let mut seen: HashSet<Key> = HashSet::new();
    // Process instances already handed to the enforcement module (whatever the
    // outcome), so a failing uninstall never turns into a kill loop.
    let mut handled: HashSet<Key> = HashSet::new();
    let mut breaker = action::Breaker::new();
    let started = Instant::now();
    let mut last_counts: Option<Counts> = None;
    let mut reload = false;
    let mut ticks: u32 = 0;
    let mut next_scan = Instant::now();

    while !STOP.load(Ordering::SeqCst) {
        let now = Instant::now();
        let wait_ms = if next_scan > now {
            (next_scan - now).as_millis().min(60_000) as i32
        } else {
            0
        };
        // poll() sleeps in the kernel (no busy loop) and is interrupted by
        // SIGTERM (EINTR) so shutdown is immediate. fd = -1 is ignored.
        let mut pfd = libc::pollfd { fd: ifd, events: libc::POLLIN, revents: 0 };
        let r = unsafe { libc::poll(&mut pfd, 1, wait_ms) };
        if STOP.load(Ordering::SeqCst) {
            break;
        }
        if r > 0 && ifd >= 0 {
            if pfd.revents & libc::POLLIN != 0 {
                if drain_events(ifd) {
                    reload = true;
                }
            } else if pfd.revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL) != 0 {
                unsafe { libc::close(ifd) };
                ifd = -1; // fall back to timer-only operation
            }
        }

        if reload {
            reload = false;
            cfg = Config::load();
            wl = whitelist::load(&cfg);
            let sig = format!("{}|{}|{:?}", wl.complete, wl.allowed.len(), wl.errors);
            if sig != last_sig {
                last_sig = sig;
                log_event("whitelist_reload", wl.summary());
            }
        }

        if Instant::now() >= next_scan {
            next_scan = Instant::now() + Duration::from_secs(cfg.scan_interval);
            ticks = ticks.wrapping_add(1);
            if ticks % 60 == 0 {
                reload = true; // low-frequency backup in case inotify missed an event
            }
            if cfg.enabled == 1 {
                let res = scanner::scan(&wl);
                for (k, f) in res.findings.iter() {
                    // log each process instance once, not on every scan
                    if seen.insert(*k) {
                        log_event(f.kind, serde_json::to_value(f).unwrap_or(Value::Null));
                    }
                }
                // Enforcement (mode = "uninstall" only). A confirmed finding
                // is handled at most once per process instance; action::enforce
                // repeats the whitelist/exemption checks itself and fails open.
                // Never during the first 60 s of the daemon.
                if cfg.mode == "uninstall"
                    && cfg.enabled == 1
                    && wl.complete
                    && started.elapsed() >= Duration::from_secs(60)
                {
                    let todo: Vec<(Key, scanner::Finding)> = res
                        .findings
                        .iter()
                        .filter(|kf| kf.1.kind == "unauthorized_root" && !handled.contains(&kf.0))
                        .cloned()
                        .collect();
                    for (k, f) in todo {
                        if STOP.load(Ordering::SeqCst) {
                            break;
                        }
                        handled.insert(k);
                        match action::enforce(&f, k, &cfg, &STOP, &mut breaker) {
                            action::Outcome::Done => reload = true,
                            action::Outcome::Released => {
                                reload = true;
                                log_event(
                                    "enforce_released",
                                    json!({"uid": f.uid, "packages": f.packages}),
                                );
                            }
                            action::Outcome::Skipped(reason) => {
                                // a sibling process of an app that was just handled
                                if reason != "process_gone" {
                                    log_event(
                                        "enforce_skipped",
                                        json!({"uid": f.uid, "packages": f.packages, "reason": reason}),
                                    );
                                }
                            }
                        }
                    }
                }
                seen.retain(|k| res.alive.contains(k));
                handled.retain(|k| res.alive.contains(k));
                if last_counts.as_ref() != Some(&res.counts) {
                    log_event(
                        "scan_summary",
                        json!({
                            "counts": res.counts,
                            "scanned": res.scanned,
                            "elapsed_us": res.elapsed_us,
                            "whitelist_complete": wl.complete,
                        }),
                    );
                    last_counts = Some(res.counts.clone());
                }
            }
        }
    }
    log_event("daemon_stop", json!({}));
    0
}

// ------------------------------------------------------------------- CLI ---

fn read_custom() -> Vec<String> {
    fs::read_to_string(custom_path())
        .unwrap_or_default()
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| util::valid_package(l))
        .collect()
}

fn custom_edit(pkg: &str, add: bool) -> Result<Vec<String>, String> {
    if !util::valid_package(pkg) {
        return Err("invalid package name".into());
    }
    let mut list = read_custom();
    list.retain(|p| p != pkg);
    if add {
        list.push(pkg.to_string());
    }
    list.sort();
    list.dedup();
    util::ensure_dir().map_err(|e| e.to_string())?;
    util::atomic_write(&custom_path(), &(list.join("\n") + "\n")).map_err(|e| e.to_string())?;
    Ok(list)
}

fn managers_edit(kind: &str, pkg: &str, add: bool) -> Result<Vec<String>, String> {
    if !util::valid_package(pkg) {
        return Err("invalid package name".into());
    }
    if add && !whitelist::MANAGER_KINDS.contains(&kind) {
        return Err("type must be ksu, apatch or magisk".into());
    }
    let mut errs = Vec::new();
    let mut list = whitelist::read_known_managers(&mut errs);
    list.retain(|(_, p)| p != pkg);
    if add {
        list.push((kind.to_string(), pkg.to_string()));
    }
    list.sort();
    list.dedup();
    let lines: Vec<String> = list.iter().map(|(k, p)| format!("{k} {p}")).collect();
    let body = format!(
        "# <type> <package>   type = ksu | apatch | magisk\n{}\n",
        lines.join("\n")
    );
    util::ensure_dir().map_err(|e| e.to_string())?;
    util::atomic_write(&format!("{ROOT}/known_managers.txt"), &body).map_err(|e| e.to_string())?;
    Ok(lines)
}

fn config_set(key: &str, value: &str) -> Result<Config, String> {
    fn range(v: &str, lo: u64, hi: u64) -> Result<u64, String> {
        match v.parse::<u64>() {
            Ok(n) if n >= lo && n <= hi => Ok(n),
            _ => Err(format!("value must be a number between {lo} and {hi}")),
        }
    }
    let mut c = Config::load();
    match key {
        "mode" => {
            if value != "monitor" && value != "uninstall" {
                return Err("mode must be monitor or uninstall".into());
            }
            c.mode = value.to_string();
        }
        "enabled" => c.enabled = range(value, 0, 1)? as u8,
        "scan_interval" => c.scan_interval = range(value, 1, 60)?,
        "grace_ms" => c.grace_ms = range(value, 500, 10000)?,
        "lang" => {
            c.lang = match value {
                "en" => "en".into(),
                "zh-TW" => "zh-TW".into(),
                "zh-CN" => "zh-CN".into(),
                "auto" => "auto".into(),
                _ => return Err("lang must be en, zh-TW, zh-CN or auto".into()),
            };
        }
        _ => return Err("unknown config key".into()),
    }
    c.save().map_err(|e| e.to_string())?;
    Ok(c)
}

fn cli(args: &[String]) {
    let cmd = args.first().map(String::as_str).unwrap_or("status");
    match cmd {
        "status" => {
            let cfg = Config::load();
            let pid = daemon_running();
            out_ok(json!({
                "version": VERSION,
                "running": pid.is_some(),
                "pid": pid,
                "mode": cfg.mode.clone(),
                "config": cfg,
            }));
        }
        "scan" => {
            let cfg = Config::load();
            let wl = whitelist::load(&cfg);
            let r = scanner::scan(&wl);
            let findings: Vec<&scanner::Finding> = r.findings.iter().map(|(_, f)| f).collect();
            out_ok(json!({
                "scanned": r.scanned,
                "counts": r.counts,
                "elapsed_us": r.elapsed_us,
                "whitelist": wl.summary(),
                "findings": findings,
                "unattributed_samples": r.unattributed_samples,
            }));
        }
        "root-procs" | "procs" => {
            let cfg = Config::load();
            let wl = whitelist::load(&cfg);
            let processes = scanner::root_processes(&wl);
            out_ok(json!({
                "count": processes.len(),
                "whitelist_complete": wl.complete,
                "manager_packages": wl.manager_packages,
                "managers": wl.managers,
                "processes": processes,
            }));
        }
        "whitelist" => {
            let cfg = Config::load();
            let wl = whitelist::load(&cfg);
            let mut allowed: Vec<Value> = wl
                .allowed
                .iter()
                .map(|(uid, src)| {
                    json!({
                        "uid": uid,
                        "packages": wl.installed.get(uid).cloned().unwrap_or_default(),
                        "sources": src,
                    })
                })
                .collect();
            allowed.sort_by_key(|v| v["uid"].as_u64().unwrap_or(0));
            let mut exempt: Vec<Value> = wl
                .exempt_uids
                .iter()
                .map(|u| {
                    json!({
                        "uid": u,
                        "packages": wl.installed.get(u).cloned().unwrap_or_default(),
                    })
                })
                .collect();
            exempt.sort_by_key(|v| v["uid"].as_u64().unwrap_or(0));
            out_ok(json!({
                "summary": wl.summary(),
                "allowed": allowed,
                "exempt_uids": exempt,
                "custom": read_custom(),
            }));
        }
        "custom-list" => out_ok(json!(read_custom())),
        "custom-add" | "custom-remove" => match args.get(1) {
            Some(p) => match custom_edit(p, cmd == "custom-add") {
                Ok(list) => out_ok(json!(list)),
                Err(e) => out_err(&e),
            },
            None => out_err("package name required"),
        },
        "manager-list" => {
            let mut errs = Vec::new();
            let list: Vec<String> = whitelist::read_known_managers(&mut errs)
                .iter()
                .map(|(k, p)| format!("{k} {p}"))
                .collect();
            out_ok(json!({"entries": list, "errors": errs}));
        }
        "manager-add" => match (args.get(1), args.get(2)) {
            (Some(k), Some(p)) => match managers_edit(k, p, true) {
                Ok(l) => out_ok(json!(l)),
                Err(e) => out_err(&e),
            },
            _ => out_err("usage: manager-add <ksu|apatch|magisk> <package>"),
        },
        "manager-remove" => match args.get(1) {
            Some(p) => match managers_edit("", p, false) {
                Ok(l) => out_ok(json!(l)),
                Err(e) => out_err(&e),
            },
            None => out_err("usage: manager-remove <package>"),
        },
        "config-get" => out_ok(json!(Config::load())),
        "config-set" => match (args.get(1), args.get(2)) {
            (Some(k), Some(v)) => match config_set(k, v) {
                Ok(c) => out_ok(json!(c)),
                Err(e) => out_err(&e),
            },
            _ => out_err("usage: config-set <mode|enabled|scan_interval|grace_ms|lang> <value>"),
        },
        "log-tail" => {
            let n = args
                .get(1)
                .and_then(|x| x.parse::<usize>().ok())
                .unwrap_or(50)
                .clamp(1, 500);
            let s = fs::read_to_string(log_path()).unwrap_or_default();
            let mut lines: Vec<&str> = s.lines().rev().take(n).collect();
            lines.reverse();
            out_ok(json!(lines));
        }
        "log-export" => match ipc::log_export() {
            Ok(v) => out_ok(v),
            Err(e) => out_err(&e),
        },
        "log-text" => {
            let n = args
                .get(1)
                .and_then(|x| x.parse::<usize>().ok())
                .unwrap_or(200)
                .clamp(1, 2000);
            match ipc::log_text(n) {
                Ok(v) => out_ok(v),
                Err(e) => out_err(&e),
            }
        }
        "log-clear" => {
            for p in [log_path(), format!("{ROOT}/killed.log")] {
                let _ = fs::remove_file(format!("{p}.1"));
                let _ = fs::remove_file(p);
            }
            out_ok(json!("cleared"));
        }
        "stop" => match daemon_running() {
            Some(pid) => {
                let rc = unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
                if rc == 0 {
                    out_ok(json!("SIGTERM sent"));
                } else {
                    out_err("kill failed");
                }
            }
            None => out_ok(json!("not running")),
        },
        _ => out_err(
            "unknown command; try: status scan whitelist custom-list custom-add <pkg> \
             custom-remove <pkg> manager-list manager-add <type> <pkg> manager-remove <pkg> \
             config-get config-set <key> <value> root-procs log-tail [n] log-export log-text [n] \
             log-clear stop",
        ),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--daemon") => std::process::exit(daemon()),
        Some("--cli") => cli(&args[1..]),
        Some("--version") => println!("rootguardd {VERSION}"),
        _ => out_err("usage: rootguardd --daemon | --cli <subcommand> | --version"),
    }
}
