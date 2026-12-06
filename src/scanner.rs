use crate::whitelist::{appid, Whitelist};
use serde::Serialize;
use std::{collections::HashSet, fs, time::Instant};

/// (pid, start time in clock ticks) - uniquely identifies a process instance.
pub type Key = (u32, u64);

/// /proc/<pid>/status "Name:" is truncated to 15 characters.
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

#[derive(Serialize, Clone)]
pub struct Finding {
    /// "unauthorized_root" (whitelist complete) or "unverified_root"
    /// (a manager list could not be read, so authorisation is unknown).
    pub kind: &'static str,
    pub pid: u32,
    pub uid: u32,
    pub packages: Vec<String>,
    pub shared_uid: bool,
    pub name: String,
    pub cmdline: String,
    pub selinux: String,
    pub app_domain: bool,
    pub ppid: u32,
    /// how the owning app UID was found: "cgroup" or "ppid_chain"
    pub via: &'static str,
}

#[derive(Serialize, Default, Clone, PartialEq)]
pub struct Counts {
    pub root_procs: usize,
    pub authorized: usize,
    pub exempt: usize,
    pub unattributed: usize,
    pub candidates: usize,
}

pub struct ScanResult {
    pub scanned: usize,
    pub counts: Counts,
    pub elapsed_us: u64,
    pub findings: Vec<(Key, Finding)>,
    /// every root process instance seen in this scan (for de-duplication)
    pub alive: HashSet<Key>,
    pub unattributed_samples: Vec<String>,
}

fn is_exempt_name(name: &str) -> bool {
    EXEMPT_NAMES
        .iter()
        .any(|n| *n == name || (name.len() == 15 && n.starts_with(name)))
}

fn status_field<'a>(status: &'a str, key: &str) -> Option<&'a str> {
    status.lines().find_map(|l| l.strip_prefix(key)).map(str::trim)
}

/// Returns (ppid, starttime) from /proc/<pid>/stat.
fn read_stat(pid: u32) -> Option<(u32, u64)> {
    let s = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let rest = &s[s.rfind(')')? + 1..];
    let f: Vec<&str> = rest.split_whitespace().collect();
    // after ')': f[0]=state(3) f[1]=ppid(4) ... f[19]=starttime(22)
    let ppid = f.get(1)?.parse().ok()?;
    let start = f.get(19)?.parse().ok()?;
    Some((ppid, start))
}

/// Find "uid_<N>" (N >= 10000) in the cgroup file. Matching only the
/// explicit "uid_" token avoids mistaking "pid_12345" for a UID.
fn cgroup_app_uid(pid: u32) -> Option<u32> {
    let cg = fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()?;
    let mut rest = cg.as_str();
    while let Some(i) = rest.find("uid_") {
        let after = &rest[i + 4..];
        let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(u) = digits.parse::<u32>() {
            if u >= 10000 {
                return Some(u);
            }
        }
        rest = after;
    }
    None
}

/// Walk up the parent chain (max 4 levels) looking for an app cgroup.
fn chain_app_uid(mut p: u32) -> Option<u32> {
    for _ in 0..4 {
        if p <= 1 {
            return None;
        }
        if let Some(u) = cgroup_app_uid(p) {
            return Some(u);
        }
        p = read_stat(p)?.0;
    }
    None
}

pub fn scan(w: &Whitelist) -> ScanResult {
    let start = Instant::now();
    let me = std::process::id();
    let mut res = ScanResult {
        scanned: 0,
        counts: Counts::default(),
        elapsed_us: 0,
        findings: Vec::new(),
        alive: HashSet::new(),
        unattributed_samples: Vec::new(),
    };
    let entries = match fs::read_dir("/proc") {
        Ok(v) => v,
        Err(_) => return res,
    };
    for ent in entries.flatten() {
        let fname = ent.file_name();
        let Some(s) = fname.to_str() else { continue };
        let Ok(pid) = s.parse::<u32>() else { continue };
        if pid == me {
            continue;
        }
        res.scanned += 1;

        let Ok(status) = fs::read_to_string(format!("/proc/{pid}/status")) else {
            continue;
        };
        let Some(uid_line) = status_field(&status, "Uid:") else {
            continue;
        };
        // real / effective / saved / fs - parse every field as a number
        let ids: Vec<u32> = uid_line
            .split_whitespace()
            .filter_map(|x| x.parse().ok())
            .collect();
        if ids.len() != 4 || ids[1] != 0 {
            continue;
        }
        let name = status_field(&status, "Name:").unwrap_or("").to_string();
        let Some((ppid, st)) = read_stat(pid) else { continue };
        if pid == 2 || ppid == 2 {
            continue; // kernel threads
        }
        let cmd_raw = fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
        if cmd_raw.is_empty() {
            continue;
        }
        res.counts.root_procs += 1;
        let key: Key = (pid, st);
        res.alive.insert(key);

        if is_exempt_name(&name) {
            res.counts.exempt += 1;
            continue;
        }
        let exe = fs::read_link(format!("/proc/{pid}/exe"))
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        if exe.starts_with("/data/adb/") {
            // ksud / magisk / apd / rootguardd / module daemons
            res.counts.exempt += 1;
            continue;
        }

        // attribute the process to an app UID
        let (uid, via) = match cgroup_app_uid(pid) {
            Some(u) => (u, "cgroup"),
            None => match chain_app_uid(ppid) {
                Some(u) => (u, "ppid_chain"),
                None => {
                    res.counts.unattributed += 1;
                    if res.unattributed_samples.len() < 20 {
                        res.unattributed_samples.push(format!("{pid}:{name}"));
                    }
                    continue;
                }
            },
        };

        let aid = appid(uid);
        if w.exempt_uids.contains(&aid) {
            res.counts.exempt += 1;
            continue;
        }
        if w.allowed.contains_key(&aid) {
            res.counts.authorized += 1;
            continue;
        }

        res.counts.candidates += 1;
        let packages = w.installed.get(&aid).cloned().unwrap_or_default();
        let selinux = fs::read_to_string(format!("/proc/{pid}/attr/current"))
            .unwrap_or_default()
            .trim_matches(|c: char| c == '\0' || c.is_whitespace())
            .to_string();
        let cmdline: String = cmd_raw
            .split(|b| *b == 0)
            .filter(|p| !p.is_empty())
            .map(|p| String::from_utf8_lossy(p).into_owned())
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(200)
            .collect();
        let app_domain = selinux.contains("untrusted_app") || selinux.contains("isolated_app");
        res.findings.push((
            key,
            Finding {
                kind: if w.complete { "unauthorized_root" } else { "unverified_root" },
                pid,
                uid,
                shared_uid: packages.len() > 1,
                packages,
                name,
                cmdline,
                selinux,
                app_domain,
                ppid,
                via,
            },
        ));
    }
    res.elapsed_us = start.elapsed().as_micros() as u64;
    res
}

/// One euid-0 process for the WebUI process table.
#[derive(Serialize, Clone)]
pub struct RootProc {
    pub pid: u32,
    pub ppid: u32,
    /// App UID the process was attributed to (None = unattributed).
    pub app_uid: Option<u32>,
    pub name: String,
    pub cmdline: String,
    pub selinux: String,
    /// "system" | "manager" | "authorized" | "unattributed" | "candidate"
    pub kind: &'static str,
    pub packages: Vec<String>,
}

fn framework_domain(ctx: &str) -> bool {
    ["u:r:ksu:", "u:r:su:", "u:r:magisk:"].iter().any(|p| ctx.starts_with(p))
}

/// Every process whose effective UID is 0, annotated with attribution and
/// exemption state. Used by `--cli root-procs` (WebUI process table).
pub fn root_processes(w: &Whitelist) -> Vec<RootProc> {
    let mut out = Vec::new();
    let me = std::process::id();
    let Ok(entries) = fs::read_dir("/proc") else {
        return out;
    };
    for ent in entries.flatten() {
        let Some(pid) = ent.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else {
            continue;
        };
        if pid <= 2 || pid == me {
            continue;
        }
        let Ok(status) = fs::read_to_string(format!("/proc/{pid}/status")) else {
            continue;
        };
        let Some(uid_line) = status_field(&status, "Uid:") else {
            continue;
        };
        let ids: Vec<u32> = uid_line
            .split_whitespace()
            .filter_map(|x| x.parse().ok())
            .collect();
        if ids.len() != 4 || ids[1] != 0 {
            continue;
        }
        let name = status_field(&status, "Name:").unwrap_or("").to_string();
        let Some((ppid, _start)) = read_stat(pid) else {
            continue;
        };
        if ppid == 2 {
            continue; // kernel thread
        }
        let cmd_raw = fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
        if cmd_raw.is_empty() {
            continue;
        }
        let cmdline: String = cmd_raw
            .split(|b| *b == 0)
            .filter(|p| !p.is_empty())
            .map(|p| String::from_utf8_lossy(p).into_owned())
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(240)
            .collect();
        let selinux = fs::read_to_string(format!("/proc/{pid}/attr/current"))
            .unwrap_or_default()
            .trim_matches(|c: char| c == '\0' || c.is_whitespace())
            .to_string();
        let exe = fs::read_link(format!("/proc/{pid}/exe"))
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        let app_uid = cgroup_app_uid(pid).or_else(|| chain_app_uid(ppid));
        let packages = app_uid
            .map(|u| w.installed.get(&appid(u)).cloned().unwrap_or_default())
            .unwrap_or_default();

        let kind = if is_exempt_name(&name) || exe.starts_with("/data/adb") {
            "system"
        } else if framework_domain(&selinux) {
            "manager"
        } else if let Some(u) = app_uid {
            let aid = appid(u);
            if w.exempt_uids.contains(&aid) {
                "manager"
            } else if w.allowed.contains_key(&aid) {
                "authorized"
            } else if packages.is_empty() {
                "unattributed"
            } else {
                "candidate"
            }
        } else {
            "unattributed"
        };

        out.push(RootProc {
            pid,
            ppid,
            app_uid,
            name,
            cmdline,
            selinux,
            kind,
            packages,
        });
    }
    out.sort_by_key(|p| p.pid);
    out
}
