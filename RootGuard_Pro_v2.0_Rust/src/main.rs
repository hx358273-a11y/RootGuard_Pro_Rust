mod action;
mod config;
mod http;
mod ipc;
mod scanner;
mod util;
mod whitelist;

use std::{env, fs, path::Path, thread, time::Duration};
use util::{ROOT, ensure_dir, log_line};

fn output<T: serde::Serialize>(data: T) {
    println!("{}", serde_json::json!({"ok":true,"data":data}));
}
fn error(msg: &str) { println!("{}", serde_json::json!({"ok":false,"error":msg})); }

fn cli(args: &[String]) {
    let cmd = args.get(0).map(String::as_str).unwrap_or("status");
    match cmd {
        "status" => {
            let pid = fs::read_to_string(format!("{ROOT}/rootguardd.pid")).unwrap_or_default();
            output(serde_json::json!({"pid":pid.trim(),"mode":"monitor","enabled":true,"preview":true}));
        }
        "scan" => {
            let w = whitelist::load();
            output(scanner::scan(&w));
        }
        "whitelist" | "custom-list" => {
            let w = whitelist::load();
            output(serde_json::json!({"uid_packages":w.uid_packages,"custom_packages":w.packages,"errors":w.errors}));
        }
        "config-get" => {
            let c = config::Config::load(Path::new(&format!("{ROOT}/config.json")));
            output(c);
        }
        "log-tail" => {
            let n = args.get(1).and_then(|x|x.parse::<usize>().ok()).unwrap_or(50).clamp(1,500);
            let s = fs::read_to_string(format!("{ROOT}/events.jsonl")).unwrap_or_default();
            let lines: Vec<&str> = s.lines().rev().take(n).collect();
            output(lines.into_iter().rev().collect::<Vec<_>>());
        }
        "stop" => { error("This preview daemon stops when the module is disabled or device reboots."); }
        _ => error("command not implemented in monitor-only preview"),
    }
}

fn daemon() {
    if ensure_dir().is_err() { return; }
    let pid_path = format!("{ROOT}/rootguardd.pid");
    let _ = fs::write(&pid_path, std::process::id().to_string());
    log_line("daemon_start", "monitor-only preview");
    loop {
        let c = config::Config::load(Path::new(&format!("{ROOT}/config.json")));
        if c.enabled == 1 {
            let w = whitelist::load();
            let r = scanner::scan(&w);
            log_line("scan_complete", &format!("scanned={} candidates={} unattributed={} elapsed_us={}",r.scanned,r.root_candidates,r.unattributed,r.elapsed_us));
        }
        thread::sleep(Duration::from_secs(c.scan_interval));
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|x| x == "--daemon") { daemon(); return; }
    if args.first().map(String::as_str) == Some("--cli") { cli(&args[1..]); return; }
    error("usage: rootguardd --daemon | --cli <status|scan|whitelist|config-get|log-tail>");
}
