# RootGuard Pro (Rust Edition) 🛡️

**English** | [繁體中文](README_zh-TW.md) | [简体中文](README_zh-CN.md)

[![License](https://shields.io)](LICENSE)
[![Language](https://shields.io)]()
[![Platform](https://shields.io)]()
[![Root](https://shields.io)]()

A universal, low-power Root whitelist monitoring and privilege escalation defense module built with a native Rust daemon (`rootguardd`) and a dual-environment offline WebUI. Designed to detect and neutralize third-party apps that acquire unauthorized Root privileges via system exploits on your own device.

---

## ✨ Core Architecture & Features

* **Zero-Shell Native Engine (`rootguardd`)**:
  * Directly parses `/proc` and `/data/system/packages.list` in Rust without spawning external shell commands (`pm`, `dumpsys`, `grep`, etc.) during routine scans.
  * Driven by Linux `inotify` + `poll` event-based wakeup (monitoring parent directories for atomic file updates), eliminating CPU wake-lock drain from traditional polling loops.
* **Fail-Open Safety Philosophy**:
  * **Default `monitor` Mode**: Logs anomalies without taking destructive action until you verify everything works smoothly on your device.
  * **Strict Fail-Open**: Any whitelist read/parse error, timeout, unattributed process, or early boot window (< 60s) strictly results in logging (`skipped` / `unattributed`) rather than false-positive kills or freezes.
  * **Hardcoded & Custom Exemptions**: Protects core Android system daemons, Root managers, and `sharedUserId` apps from accidental disruption.
* **TOCTOU Race-Condition Defense**:
  * Freezes the entire cgroup (`SIGSTOP`) upon detecting an unauthorized Root process, force-reloads all manager whitelists, and verifies again after a configurable grace period before acting—backed by RAII `SIGCONT` guarantees to prevent deadlocks.
* **5-Step Escalation Pipeline** (in `isolate` / `uninstall` modes):
  1. Structured logging (`killed.log` with auto-rotation) & atomic stats counter (`stats.json`).
  2. Full cgroup `SIGKILL` + `am force-stop`.
  3. Revokes active Device Administrator privileges (`device_policy`).
  4. Strips Accessibility Services (`enabled_accessibility_services`) and Overlay permissions (`SYSTEM_ALERT_WINDOW`).
  5. Freezes (`pm disable-user` to `isolated.list`) or removes (`pm uninstall`) the offending package.
* **Dual-Environment Offline WebUI & Built-in Secure HTTP Server**:
  * **KernelSU / SukiSU / APatch**: Communicates directly via native `ksu.exec` bridge inside the manager.
  * **Magisk**: Spins up an on-demand Rust HTTP server bound strictly to `127.0.0.1` with ephemeral 32-char hex tokens (passed via URL fragment `#token=`), `Host`/`Origin` validation, and 10-minute idle auto-shutdown.

---

## 📱 Compatibility Matrix

| Root Solution | Whitelist Source | WebUI Access | Quick Action (`action.sh`) |
| :--- | :--- | :--- | :--- |
| **KernelSU / SukiSU** | `ksud` CLI / `.allowlist` | Built-in WebUI button | Supported |
| **APatch** | `/data/adb/ap/package_config` | Built-in WebUI button | Supported |
| **Magisk (v28+)** | `magisk --sqlite` | External browser via Action | Supported |
| **Magisk (< v28)** | `magisk --sqlite` | KSU WebUI Standalone / CLI | Not supported natively |

* **Architecture**: `arm64-v8a` (`aarch64-linux-android`)

---

## 🚀 Installation & Usage

1. Download the latest `RootGuard_Pro_v2.0_Rust.zip` from the [Releases](../../releases) page.
2. Flash the ZIP in **KernelSU**, **APatch**, or **Magisk**, then **reboot** your device.
3. Wait at least **60 seconds** after boot (the daemon stays in safe startup buffer during early boot).
4. **Open the Control Panel**:
   * **KernelSU / SukiSU / APatch**: Tap **WebUI** on the module card.
   * **Magisk**: Tap **Action** on the module card to start the local HTTP server and automatically launch your browser.
5. Verify your authorized apps appear properly in the **Merged Whitelist** tab while in **`monitor` (Observe Only)** mode before switching to `isolate` or `uninstall`.

---

## ⚠️ Known Limitations (Honest Disclosure)

* **Short-Lived Processes**: Periodic `/proc` scanning (default `3s`) may miss rogue Root processes whose entire execution lifespan is shorter than the scan interval.
* **Post-Facto Detection**: As a userspace daemon, `rootguardd` detects unauthorized Root *after* privilege escalation occurs; it cannot block kernel-level exploit payloads prior to detection.
* **Unattributed Processes**: Certain Root implementations (e.g., Magisk `su` child processes spawned under `magiskd`'s cgroup) cannot be reliably traced back to the calling third-party app UID. Per the **Fail-Open** rule, these are logged as `unattributed` and never terminated.
* **Upstream Format Changes**: Manager database/allowlist schemas may change in future updates; if parsing fails, the daemon defaults to logging without enforcement.

---

## 🛠️ Configuration & CLI Reference

Configuration is stored at `/data/adb/rootguard/config.conf` (supports hot-reload):

```ini
enabled=1
mode=monitor          # monitor | isolate | uninstall
scan_interval=3       # 1 - 60 seconds
grace_ms=1500         # 500 - 10000 ms
extra_exempt=         # Comma-separated package names
```

You can also interact with the daemon directly via root shell:

```bash
/data/adb/modules/rootguard_pro/bin/rootguardd --cli status
/data/adb/modules/rootguard_pro/bin/rootguardd --cli scan
/data/adb/modules/rootguard_pro/bin/rootguardd --cli whitelist
/data/adb/modules/rootguard_pro/bin/rootguardd --cli http-start
```

---

## 📄 Disclaimer & License

This tool is intended for security research and personal device protection only. Modifying system policies and freezing/uninstalling apps carries inherent risks. Use at your own responsibility.

Licensed under the **GNU General Public License v3.0 (GPL-3.0)**. See [LICENSE](LICENSE) for details.
