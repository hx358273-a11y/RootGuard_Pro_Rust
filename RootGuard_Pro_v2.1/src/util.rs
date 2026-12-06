use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub const ROOT: &str = "/data/adb/rootguard";
const LOG_MAX: u64 = 512 * 1024;

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// Android package name: >= 2 dot-separated segments, the first char of the
/// first segment is a letter, every segment only [A-Za-z0-9_].
pub fn valid_package(s: &str) -> bool {
    if s.is_empty() || s.len() > 255 {
        return false;
    }
    let mut segs = 0;
    for (i, seg) in s.split('.').enumerate() {
        let mut ch = seg.chars();
        match ch.next() {
            Some(c) if c.is_ascii_alphabetic() || (i > 0 && (c.is_ascii_digit() || c == '_')) => {}
            _ => return false,
        }
        if !ch.all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return false;
        }
        segs += 1;
    }
    segs >= 2
}

pub fn ensure_dir() -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::create_dir_all(ROOT)?;
    fs::set_permissions(ROOT, fs::Permissions::from_mode(0o700))
}

/// Append one JSON line to events.jsonl; rotate to events.jsonl.1 above 512 KB.
pub fn log_event(event: &str, detail: serde_json::Value) {
    let _ = ensure_dir();
    let path = Path::new(ROOT).join("events.jsonl");
    if let Ok(m) = fs::metadata(&path) {
        if m.len() > LOG_MAX {
            let _ = fs::rename(&path, Path::new(ROOT).join("events.jsonl.1"));
        }
    }
    let row = serde_json::json!({"ts_ms": now_ms(), "event": event, "detail": detail});
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{}", row);
    }
}

/// Write to a temp file, then rename over the target (atomic replace).
pub fn atomic_write(path: &str, data: &str) -> io::Result<()> {
    let tmp = format!("{path}.tmp");
    fs::write(&tmp, data)?;
    fs::rename(&tmp, path)
}

/// Run an external program with a timeout. Arguments are passed directly
/// (never through a shell). Stdout is returned when the exit status is 0.
pub fn run_cmd(prog: &str, args: &[&str], timeout_ms: u64) -> io::Result<String> {
    let mut child = Command::new(prog)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let start = Instant::now();
    loop {
        match child.try_wait()? {
            Some(status) => {
                let mut out = String::new();
                if let Some(mut so) = child.stdout.take() {
                    let _ = so.read_to_string(&mut out);
                }
                return if status.success() {
                    Ok(out)
                } else {
                    Err(io::Error::new(io::ErrorKind::Other, format!("exit status {status}")))
                };
            }
            None => {
                if start.elapsed() >= Duration::from_millis(timeout_ms) {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(io::Error::new(io::ErrorKind::TimedOut, "timeout"));
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
}
