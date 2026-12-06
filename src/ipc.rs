//! Log inspection / export helpers used by the `log-export` and `log-text`
//! CLI commands.
//!
//! `log-export` copies the enforcement log to
//! `/sdcard/Download/RootGuard_Log_YYYYMMDD_HHMMSS.txt` and returns the path
//! in a single-line JSON object. When there is no log yet a small explanatory
//! file is written instead, so the WebUI always has something to show/share.

use crate::{
    config::Config,
    util::{self, ROOT},
};
use serde_json::{json, Value};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    time::{SystemTime, UNIX_EPOCH},
};

const KILL_LOG: &str = "/data/adb/rootguard/killed.log";
const EVENT_LOG: &str = "/data/adb/rootguard/events.jsonl";
const DOWNLOAD_DIR: &str = "/sdcard/Download";

/// Local time as `YYYYMMDD_HHMMSS`; falls back to UTC when `date` is missing
/// or returns something unexpected. Never goes through a shell.
fn stamp() -> String {
    if let Ok(out) = util::run_cmd("/system/bin/date", &["+%Y%m%d_%H%M%S"], 3_000) {
        let t = out.trim();
        if t.len() == 15
            && t.as_bytes()[8] == b'_'
            && t.bytes().enumerate().all(|(i, b)| i == 8 || b.is_ascii_digit())
        {
            return t.to_string();
        }
    }
    utc_stamp()
}

fn utc_stamp() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}{m:02}{d:02}_{:02}{:02}{:02}",
        rem / 3_600,
        (rem % 3_600) / 60,
        rem % 60
    )
}

/// Howard Hinnant's civil_from_days: days since 1970-01-01 -> (year, month, day).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn human_now() -> String {
    util::run_cmd("/system/bin/date", &["+%Y-%m-%d %H:%M:%S %z"], 3_000)
        .map(|s| s.trim().to_string())
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| utc_stamp())
}

fn mode_now() -> String {
    Config::load().mode
}

fn status_note() -> String {
    format!(
        "# RootGuard Pro 日誌匯出\n\
         # 產生時間: {}\n\
         # 模式: {}\n\
         # 狀態: {KILL_LOG} 與 {EVENT_LOG} 都不存在或是空的。\n\
         # 可能原因: 守護進程尚未產生事件，或日誌已被清空。\n\
         # 提示: 觸發 uninstall 模式的處置後，這裡會包含每次處置的結構化 JSON 記錄。\n",
        human_now(),
        mode_now()
    )
}

/// A log file plus its rotated predecessor (<path>.1), oldest first.
fn read_log(path: &str) -> String {
    let old = fs::read_to_string(format!("{path}.1")).unwrap_or_default();
    let cur = fs::read_to_string(path).unwrap_or_default();
    old + &cur
}

fn tail(s: &str, n: usize) -> String {
    let mut v: Vec<&str> = s.lines().rev().take(n).collect();
    v.reverse();
    v.join("\n")
}

pub fn log_export() -> Result<Value, String> {
    fs::create_dir_all(DOWNLOAD_DIR).map_err(|e| format!("無法建立 {DOWNLOAD_DIR}: {e}"))?;
    let name = format!("RootGuard_Log_{}.txt", stamp());
    let path = format!("{DOWNLOAD_DIR}/{name}");

    let kill = read_log(KILL_LOG);
    let events = read_log(EVENT_LOG);
    let had_log = !(kill.trim().is_empty() && events.trim().is_empty());
    let body = if had_log {
        format!(
            "# RootGuard Pro 日誌匯出\n# 產生時間: {}\n# 模式: {}\n\n\
             ===== killed.log（處置記錄）=====\n{}\n\
             ===== events.jsonl（偵測事件）=====\n{}\n",
            human_now(),
            mode_now(),
            kill,
            events
        )
    } else {
        status_note()
    };
    fs::write(&path, body.as_bytes()).map_err(|e| format!("無法寫入 {path}: {e}"))?;
    if let Ok(meta) = fs::metadata(&path) {
        let mut perm = meta.permissions();
        perm.set_mode(0o644);
        let _ = fs::set_permissions(&path, perm);
    }
    let bytes = body.len();
    Ok(json!({
        "path": path,
        "bytes": bytes,
        "had_log": had_log,
        "mode": mode_now(),
    }))
}

/// Last `limit` records of killed.log and events.jsonl, for the share sheet / clipboard.
pub fn log_text(limit: usize) -> Result<Value, String> {
    let kill = read_log(KILL_LOG);
    let events = read_log(EVENT_LOG);
    let empty = kill.trim().is_empty() && events.trim().is_empty();
    let text = if empty {
        status_note()
    } else {
        format!(
            "# killed.log\n{}\n# events.jsonl\n{}",
            tail(&kill, limit),
            tail(&events, limit)
        )
    };
    Ok(json!({
        "text": text,
        "lines": text.lines().count(),
        "empty": empty,
        "source": [KILL_LOG, EVENT_LOG],
        "dir": ROOT,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_days() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(10_957), (2000, 1, 1));
        assert_eq!(civil_from_days(20_000), (2024, 10, 4));
    }
}
