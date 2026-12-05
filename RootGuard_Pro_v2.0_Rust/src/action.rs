use crate::util::log_line;
pub fn record_monitor_only(pid: u32, uid: u32) {
    log_line("monitor_only_candidate", &format!("pid={pid} uid={uid}; no action taken"));
}
// Safety boundary: this preview never sends SIGSTOP/SIGCONT/SIGKILL and never
// disables or uninstalls applications, regardless of config values.
