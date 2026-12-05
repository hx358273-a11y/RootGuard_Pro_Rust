use std::{fs, time::Instant};
use crate::{whitelist::Whitelist, util::log_line};

#[derive(serde::Serialize)]
pub struct ScanReport { pub scanned: usize, pub root_candidates: usize, pub unattributed: usize, pub elapsed_us: u128 }

fn number_after(line: &str, key: &str) -> Option<u32> {
    line.lines().find(|l| l.starts_with(key)).and_then(|l| l.split_whitespace().nth(1)?.parse().ok())
}
pub fn scan(w: &Whitelist) -> ScanReport {
    let start = Instant::now();
    let mut report = ScanReport { scanned:0, root_candidates:0, unattributed:0, elapsed_us:0 };
    let entries = match fs::read_dir("/proc") { Ok(v)=>v, Err(e)=>{log_line("scan_error",&e.to_string()); return report;} };
    for ent in entries.flatten() {
        let name = ent.file_name();
        let pid_s = name.to_string_lossy();
        if !pid_s.chars().all(|c| c.is_ascii_digit()) { continue; }
        let pid: u32 = match pid_s.parse() { Ok(v)=>v, Err(_)=>continue };
        if pid < 1000 || pid == std::process::id() { continue; }
        report.scanned += 1;
        let status = match fs::read_to_string(format!("/proc/{pid}/status")) { Ok(v)=>v, Err(_)=>continue };
        let uid_line = match status.lines().find(|l| l.starts_with("Uid:")) { Some(v)=>v, None=>continue };
        let ids: Vec<u32> = uid_line.split_whitespace().skip(1).filter_map(|x|x.parse().ok()).collect();
        if ids.len() != 4 || ids[1] != 0 { continue; }
        let cmdline = fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
        if cmdline.is_empty() { continue; }
        report.root_candidates += 1;
        // Only attribute if the process cgroup explicitly exposes an app UID.
        let cg = fs::read_to_string(format!("/proc/{pid}/cgroup")).unwrap_or_default();
        let app_uid = cg.split(|c: char| !c.is_ascii_digit()).filter_map(|s|s.parse::<u32>().ok()).find(|u| *u >= 10000);
        if let Some(uid) = app_uid {
            let allowed = w.uid_packages.get(&uid).map(|v| !v.is_empty()).unwrap_or(false);
            if !allowed { log_line("unattributed_or_unlisted_root", &format!("pid={pid} uid={uid}")); }
        } else {
            report.unattributed += 1;
            log_line("unattributed", &format!("pid={pid}"));
        }
    }
    report.elapsed_us = start.elapsed().as_micros();
    report
}
