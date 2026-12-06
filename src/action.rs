//! Enforcement for confirmed unauthorized root processes ("uninstall" mode).
//!
//! Phases, executed in order:
//!   0. SIGSTOP (freeze) every process of the app, wait `grace_ms`, then
//!      re-read every whitelist; a grant written meanwhile releases the app
//!   1. structured "enforce_begin" record in /data/adb/rootguard/killed.log
//!   2. SIGKILL the frozen processes, then `am force-stop --user 0 <pkg>`
//!   3. drop Device Admin, accessibility service (filtered out of
//!      `enabled_accessibility_services`) and SYSTEM_ALERT_WINDOW
//!   4. `pm uninstall --user 0 <pkg>`, then one residual SIGKILL pass
//!   5. structured "enforce_done" / "enforce_partial" record
//!
//! Fail-open: every uncertainty (incomplete whitelist, unreadable /proc,
//! shared UID, system UID, root-manager package, failed log write) leaves the
//! process alone. Nothing here is reachable while mode = "monitor".
//!
//! Every external program is invoked with `std::process::Command::new`, an
//! absolute path, an argument array and a hard timeout. `sh -c` is never used.

use crate::{
    config::Config,
    scanner::{Finding, Key},
    util::{self, ROOT},
    whitelist::{self, appid},
};
use serde_json::json;
use std::{
    fs,
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

const KILL_LOG: &str = "/data/adb/rootguard/killed.log";
const KILL_LOG_MAX: u64 = 1024 * 1024;

/// /proc/<pid>/status "Name:" is truncated to 15 characters. These processes
/// are never signalled, even if they appear inside an app cgroup.
const EXEMPT_NAMES: [&str; 13] = [
    "system_server",
    "zygote",
    "zygote64",
    "surfaceflinger",
    "servicemanager",
    "hwservicemanager",
    "vndservicemanager",
    "vold",
    "netd",
    "logd",
    "lmkd",
    "init",
    "ueventd",
];

/// Built-in root-manager packages. They are exempt from uninstallation even
/// when manager detection failed, so a broken allowlist can never remove the
/// user's root manager itself.
const MANAGER_PACKAGES: [&str; 6] = [
    "me.weishu.kernelsu",
    "com.sukisu.ultra",
    "com.sukisu.nova",
    "me.bmax.apatch",
    "me.yuki.folk",
    "com.topjohnwu.magisk",
];

struct CmdOut {
    ok: bool,
    code: Option<i32>,
    text: String,
    timed_out: bool,
}

/// Run an absolute-path program with a timeout, capturing stdout in a temp
/// file (avoids a full pipe deadlocking a chatty `dumpsys`). No shell.
fn run_capture(prog: &str, args: &[&str], timeout_ms: u64) -> CmdOut {
    let tmp = format!("{ROOT}/.cmd_{}.out", std::process::id());
    let file = match fs::File::create(&tmp) {
        Ok(f) => f,
        Err(e) => {
            return CmdOut {
                ok: false,
                code: None,
                text: format!("cannot create {tmp}: {e}"),
                timed_out: false,
            }
        }
    };
    let mut child = match Command::new(prog)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::from(file))
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            return CmdOut { ok: false, code: None, text: format!("{prog}: {e}"), timed_out: false };
        }
    };
    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) => {
                if start.elapsed() >= Duration::from_millis(timeout_ms) {
                    timed_out = true;
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let mut text = String::new();
    if let Ok(mut f) = fs::File::open(&tmp) {
        let mut buf = Vec::new();
        let _ = f.read_to_end(&mut buf);
        text = String::from_utf8_lossy(&buf).into_owned();
    }
    let _ = fs::remove_file(&tmp);
    CmdOut {
        ok: !timed_out && matches!(status, Some(ref s) if s.success()),
        code: status.and_then(|s| s.code()),
        text,
        timed_out,
    }
}

fn brief(o: &CmdOut) -> String {
    let first = o.text.lines().next().unwrap_or("").trim();
    if o.timed_out {
        "timeout".to_string()
    } else if let Some(c) = o.code {
        format!("exit {c}: {}", first.chars().take(160).collect::<String>())
    } else {
        format!("killed: {}", first.chars().take(160).collect::<String>())
    }
}

fn append_line(path: &str, line: &str) -> bool {
    if util::ensure_dir().is_err() {
        return false;
    }
    if let Ok(m) = fs::metadata(path) {
        if m.len() > KILL_LOG_MAX {
            let _ = fs::rename(path, format!("{path}.1"));
        }
    }
    let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(Path::new(path)) else {
        return false;
    };
    f.write_all(line.as_bytes()).is_ok() && f.write_all(b"\n").is_ok()
}

fn status_field<'a>(status: &'a str, key: &str) -> Option<&'a str> {
    status.lines().find_map(|l| l.strip_prefix(key)).map(str::trim)
}

/// (ppid, starttime in clock ticks) from /proc/<pid>/stat.
fn read_stat(pid: u32) -> Option<(u32, u64)> {
    let s = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let rest = &s[s.rfind(')')? + 1..];
    let f: Vec<&str> = rest.split_whitespace().collect();
    let ppid = f.get(1)?.parse().ok()?;
    let start = f.get(19)?.parse().ok()?;
    Some((ppid, start))
}

fn is_exempt_name(name: &str) -> bool {
    EXEMPT_NAMES
        .iter()
        .any(|n| *n == name || (name.len() == 15 && n.starts_with(name)))
}

/// Does this cgroup line contain the exact token "uid_<uid>"?
fn cgroup_has_uid(cg: &str, uid: u32) -> bool {
    let needle = format!("uid_{uid}");
    let mut rest = cg;
    while let Some(i) = rest.find(&needle) {
        let after = &rest[i + needle.len()..];
        if !after.as_bytes().first().map_or(false, |c| c.is_ascii_digit()) {
            return true;
        }
        rest = after;
    }
    false
}

/// Every non-exempt PID that belongs to the app's cgroup.
///
/// Root shells spawned by the app land in the same cgroup but run as uid 0,
/// so uid 0 is kept; other system UIDs (< 10000) are skipped. Manager daemons
/// under /data/adb are protected because killing them would break root.
fn cgroup_pids(uid: u32) -> Vec<(u32, u64)> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir("/proc") else {
        return out;
    };
    let me = std::process::id();
    for ent in entries.flatten() {
        let Some(pid) = ent.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else {
            continue;
        };
        if pid <= 2 || pid == me {
            continue;
        }
        let Ok(cg) = fs::read_to_string(format!("/proc/{pid}/cgroup")) else {
            continue;
        };
        if !cgroup_has_uid(&cg, uid) {
            continue;
        }
        let Ok(status) = fs::read_to_string(format!("/proc/{pid}/status")) else {
            continue;
        };
        if is_exempt_name(status_field(&status, "Name:").unwrap_or("")) {
            continue;
        }
        let ruid = status_field(&status, "Uid:")
            .and_then(|l| l.split_whitespace().next())
            .and_then(|x| x.parse::<u32>().ok());
        match ruid {
            Some(0) => {}
            Some(u) if u >= 10_000 => {}
            _ => continue, // unreadable or system UID
        }
        if let Ok(exe) = fs::read_link(format!("/proc/{pid}/exe")) {
            let e = exe.to_string_lossy();
            if e.starts_with("/data/adb") || e.starts_with(ROOT) {
                continue;
            }
        }
        if let Some((_, start)) = read_stat(pid) {
            out.push((pid, start));
        }
    }
    out
}

/// SIGKILL, but only if the process instance is still the one we inspected.
fn kill_pid(pid: u32, start: u64) -> bool {
    if pid <= 2 || pid == std::process::id() {
        return false;
    }
    match read_stat(pid) {
        Some((_, st)) if st == start => {}
        _ => return false,
    }
    let rc = unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
    rc == 0
}

fn kill_cgroup(uid: u32) -> (u32, u32) {
    let mut killed = 0u32;
    let mut failed = 0u32;
    for (pid, start) in cgroup_pids(uid) {
        if kill_pid(pid, start) {
            killed += 1;
        } else {
            failed += 1;
        }
    }
    (killed, failed)
}

fn is_protected_package(pkg: &str) -> bool {
    if MANAGER_PACKAGES.contains(&pkg) {
        return true;
    }
    if pkg == "android" || pkg.starts_with("com.android.") || pkg.starts_with("com.google.android.") {
        return true;
    }
    let mut errs = Vec::new();
    whitelist::read_known_managers(&mut errs).iter().any(|(_, p)| p == pkg)
}

/// Active Device Admin components owned by `pkg`, e.g. "com.foo/.Admin".
fn admin_components(dumpsys: &str, pkg: &str) -> Vec<String> {
    const MARK: &str = "ComponentInfo{";
    let mut out: Vec<String> = Vec::new();
    for line in dumpsys.lines() {
        let Some(i) = line.find(MARK) else {
            continue;
        };
        let rest = &line[i + MARK.len()..];
        let Some(j) = rest.find('}') else {
            continue;
        };
        let comp = rest[..j].trim();
        let Some((owner, _)) = comp.split_once('/') else {
            continue;
        };
        if owner == pkg && !out.iter().any(|c| c == comp) {
            out.push(comp.to_string());
        }
    }
    out
}

/// Return the remaining `enabled_accessibility_services` value after removing
/// every component owned by `pkg`, or None when nothing changed.
fn filter_accessibility(raw: &str, pkg: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() || raw == "null" {
        return None;
    }
    let entries: Vec<&str> =
        raw.split(':').map(str::trim).filter(|s| !s.is_empty()).collect();
    let kept: Vec<&str> = entries
        .iter()
        .copied()
        .filter(|e| !matches!(e.split_once('/'), Some((owner, _)) if owner == pkg))
        .collect();
    if kept.len() == entries.len() {
        return None;
    }
    Some(kept.join(":"))
}

fn sleep_ms(ms: i32) {
    // poll() with no fds is a signal-interruptible sleep
    unsafe {
        libc::poll(std::ptr::null_mut(), 0, ms);
    }
}

/// Root processes created by a root framework (KernelSU / SukiSU "su" or "ksu",
/// APatch / Magisk "magisk") run in one of these SELinux domains. Such a
/// process was handed root by the manager framework itself - typically the
/// manager's own WebUI shell, including managers with a hidden package name -
/// and is not an exploit. It is never killed or uninstalled automatically.
fn framework_domain(ctx: &str) -> bool {
    ["u:r:ksu:", "u:r:su:", "u:r:magisk:"].iter().any(|p| ctx.starts_with(p))
}

/// Some(true) = system package (incl. updated system apps), Some(false) = a
/// normal user-installed app, None = could not be determined (treated as unsafe).
fn is_system_package(pkg: &str) -> Option<bool> {
    let r = run_capture("/system/bin/pm", &["list", "packages", "-s"], 20_000);
    if !r.ok || r.text.lines().count() < 10 {
        return None;
    }
    let needle = format!("package:{pkg}");
    Some(r.text.lines().any(|l| l.trim() == needle))
}

/// SIGSTOPs a set of processes and resumes them when dropped, so every exit
/// path (early return, daemon shutdown, panic) leaves nothing frozen.
/// Processes are identified by (pid, start time): a reused pid is never touched.
struct Freeze {
    procs: Vec<Key>,
}

impl Freeze {
    fn new(candidates: Vec<Key>) -> Self {
        let mut f = Freeze { procs: Vec::new() };
        for (pid, st) in candidates {
            if read_stat(pid).map(|(_, s)| s) == Some(st) {
                unsafe {
                    libc::kill(pid as libc::pid_t, libc::SIGSTOP);
                }
                f.procs.push((pid, st));
            }
        }
        f
    }

    fn kill_all(&self) -> (u32, u32) {
        let mut ok = 0u32;
        let mut failed = 0u32;
        for (pid, st) in &self.procs {
            if kill_pid(*pid, *st) {
                ok += 1;
            } else {
                failed += 1;
            }
        }
        (ok, failed)
    }
}

impl Drop for Freeze {
    fn drop(&mut self) {
        for (pid, st) in &self.procs {
            if read_stat(*pid).map(|(_, s)| s) == Some(*st) {
                unsafe {
                    libc::kill(*pid as libc::pid_t, libc::SIGCONT);
                }
            }
        }
    }
}

const MAX_ENFORCEMENTS_PER_HOUR: usize = 3;

/// Circuit breaker: if the whitelist logic ever misjudged (parser regression,
/// unexpected manager behaviour), this caps the damage at a few packages.
pub struct Breaker {
    hits: Vec<Instant>,
}

impl Breaker {
    pub fn new() -> Self {
        Breaker { hits: Vec::new() }
    }

    fn allow(&mut self) -> bool {
        self.hits.retain(|t| t.elapsed() < Duration::from_secs(3600));
        self.hits.len() < MAX_ENFORCEMENTS_PER_HOUR
    }

    fn record(&mut self) {
        self.hits.push(Instant::now());
    }
}

pub enum Outcome {
    /// Enforcement ran (a begin record exists, whether or not every step worked).
    Done,
    /// The whitelist changed during the grace period; the app was resumed untouched.
    Released,
    /// Nothing was done. The reason is logged by the caller.
    Skipped(&'static str),
}

/// Enforcement for one confirmed unauthorized root process. Fails open: any
/// doubt returns `Skipped` and leaves the app alone.
pub fn enforce(f: &Finding, key: Key, cfg: &Config, stop: &AtomicBool, breaker: &mut Breaker) -> Outcome {
    // ---- cheap preflight ---------------------------------------------------
    if cfg.enabled != 1 || cfg.mode != "uninstall" {
        return Outcome::Skipped("not_uninstall_mode");
    }
    if f.kind != "unauthorized_root" {
        return Outcome::Skipped("whitelist_not_confirmed");
    }
    if f.uid < 10_000 {
        return Outcome::Skipped("system_uid");
    }
    if f.uid >= 100_000 {
        // every command below targets user 0; never touch another user's copy
        return Outcome::Skipped("secondary_user");
    }
    if f.shared_uid || f.packages.len() != 1 {
        return Outcome::Skipped("shared_or_unknown_package");
    }
    let pkg = f.packages[0].as_str();
    if !util::valid_package(pkg) {
        return Outcome::Skipped("invalid_package");
    }
    if is_protected_package(pkg) {
        return Outcome::Skipped("protected_package");
    }
    if framework_domain(&f.selinux) {
        return Outcome::Skipped("root_framework_domain");
    }
    if read_stat(key.0).map(|(_, st)| st) != Some(key.1) {
        return Outcome::Skipped("process_gone");
    }
    match is_system_package(pkg) {
        Some(false) => {}
        _ => return Outcome::Skipped("system_or_unverifiable_package"),
    }
    if !breaker.allow() {
        return Outcome::Skipped("circuit_open");
    }

    // ---- 0. freeze, grace period, second whitelist check -------------------
    let mut procs = cgroup_pids(f.uid);
    if !procs.contains(&key) {
        procs.push(key); // e.g. a root process attributed through its parent chain
    }
    let freeze = Freeze::new(procs);
    if freeze.procs.is_empty() {
        return Outcome::Skipped("process_gone");
    }
    let mut waited: u64 = 0;
    while waited < cfg.grace_ms {
        if stop.load(Ordering::SeqCst) {
            return Outcome::Skipped("daemon_stopping");
        }
        sleep_ms(100);
        waited += 100;
    }
    let wl = whitelist::load(cfg);
    if !wl.complete {
        return Outcome::Skipped("whitelist_incomplete");
    }
    let aid = appid(f.uid);
    if wl.allowed.contains_key(&aid) || wl.exempt_uids.contains(&aid) {
        return Outcome::Released;
    }
    match wl.installed.get(&aid) {
        Some(pkgs) if pkgs.iter().any(|p| p == pkg) => {}
        _ => return Outcome::Skipped("package_changed"),
    }

    // ---- 1. structured begin record ----------------------------------------
    let begin = json!({
        "ts_ms": util::now_ms(),
        "event": "enforce_begin",
        "mode": "uninstall",
        "package": pkg,
        "uid": f.uid,
        "pid": f.pid,
        "name": f.name,
        "cmdline": f.cmdline,
        "selinux": f.selinux,
        "attributed_via": f.via,
        "frozen_pids": freeze.procs.len(),
        "grace_ms": cfg.grace_ms,
        "reason": "root process not covered by any manager grant or exemption",
    });
    if !append_line(KILL_LOG, &begin.to_string()) {
        return Outcome::Skipped("log_unwritable");
    }
    breaker.record();

    // ---- 2. kill the frozen processes, then force-stop ----------------------
    let (killed, kill_failed) = freeze.kill_all();
    drop(freeze);
    let stop_r = run_capture("/system/bin/am", &["force-stop", "--user", "0", pkg], 8_000);

    // ---- 3. strip Device Admin, accessibility and overlay -------------------
    let dp = run_capture("/system/bin/dumpsys", &["device_policy"], 10_000);
    let mut admins_removed = 0u32;
    let mut admin_errors: Vec<String> = Vec::new();
    if dp.ok {
        for comp in admin_components(&dp.text, pkg) {
            let r = run_capture(
                "/system/bin/cmd",
                &["device_policy", "remove-active-admin", comp.as_str()],
                10_000,
            );
            if r.ok {
                admins_removed += 1;
            } else {
                admin_errors.push(format!("{comp}: {}", brief(&r)));
            }
        }
    } else {
        admin_errors.push(format!("dumpsys device_policy: {}", brief(&dp)));
    }

    let a11y = run_capture(
        "/system/bin/settings",
        &["get", "secure", "enabled_accessibility_services"],
        8_000,
    );
    let mut a11y_changed = false;
    let mut a11y_note = String::from("unchanged");
    if a11y.ok {
        if let Some(kept) = filter_accessibility(&a11y.text, pkg) {
            let r = if kept.is_empty() {
                run_capture(
                    "/system/bin/settings",
                    &["delete", "secure", "enabled_accessibility_services"],
                    8_000,
                )
            } else {
                run_capture(
                    "/system/bin/settings",
                    &["put", "secure", "enabled_accessibility_services", kept.as_str()],
                    8_000,
                )
            };
            a11y_changed = r.ok;
            a11y_note = if r.ok { "filtered".into() } else { brief(&r) };
        }
    } else {
        a11y_note = brief(&a11y);
    }

    let ops = run_capture(
        "/system/bin/cmd",
        &["appops", "set", pkg, "SYSTEM_ALERT_WINDOW", "deny"],
        8_000,
    );

    // ---- 4. uninstall, then one residual kill pass --------------------------
    let un = run_capture("/system/bin/pm", &["uninstall", "--user", "0", pkg], 20_000);
    let uninstalled = un.ok && un.text.contains("Success");
    let (residual_killed, residual_failed) = kill_cgroup(f.uid);

    // ---- 5. structured result ------------------------------------------------
    let done = json!({
        "ts_ms": util::now_ms(),
        "event": if uninstalled { "enforce_done" } else { "enforce_partial" },
        "mode": "uninstall",
        "package": pkg,
        "uid": f.uid,
        "pid": f.pid,
        "steps": {
            "force_stop": { "ok": stop_r.ok, "detail": brief(&stop_r) },
            "kill_frozen": {
                "killed": killed,
                "failed": kill_failed,
                "residual_killed": residual_killed,
                "residual_failed": residual_failed,
            },
            "device_admin": { "removed": admins_removed, "errors": admin_errors },
            "accessibility": { "changed": a11y_changed, "detail": a11y_note },
            "system_alert_window": { "denied": ops.ok, "detail": brief(&ops) },
            "uninstall": { "ok": uninstalled, "detail": brief(&un) },
        },
    });
    append_line(KILL_LOG, &done.to_string());
    Outcome::Done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cgroup_uid_token_must_match_exactly() {
        assert!(cgroup_has_uid("0::/uid_10123/pid_9\n", 10123));
        assert!(!cgroup_has_uid("0::/uid_101230/pid_9\n", 10123));
        assert!(!cgroup_has_uid("0::/uid_1012/pid_9\n", 10123));
    }

    #[test]
    fn accessibility_filter_removes_only_target_package() {
        let raw = "com.a/.Svc:com.b/com.b.Svc:com.c/.X";
        assert_eq!(
            filter_accessibility(raw, "com.b").as_deref(),
            Some("com.a/.Svc:com.c/.X")
        );
        assert!(filter_accessibility(raw, "com.z").is_none());
        assert!(filter_accessibility("null", "com.a").is_none());
    }

    #[test]
    fn device_admin_parser_matches_owner() {
        let dump = "  Admin: ComponentInfo{com.a/.Admin}\n  ComponentInfo{com.b/.B}\n";
        assert_eq!(admin_components(dump, "com.a"), vec!["com.a/.Admin".to_string()]);
    }

    #[test]
    fn root_framework_domains_are_recognised() {
        assert!(framework_domain("u:r:ksu:s0"));
        assert!(framework_domain("u:r:magisk:s0"));
        assert!(framework_domain("u:r:su:s0"));
        assert!(!framework_domain("u:r:untrusted_app:s0:c1,c2"));
        assert!(!framework_domain(""));
    }

    #[test]
    fn protected_packages_include_managers_and_system() {
        assert!(is_protected_package("com.android.settings"));
        assert!(is_protected_package("me.weishu.kernelsu"));
        assert!(!is_protected_package("com.example.app"));
    }
}
