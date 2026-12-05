# RootGuard 🛡️

**English** | [繁體中文](README_zh-TW.md) | [简体中文](README_zh-CN.md)

[![License](https://shields.io)](LICENSE)
[![Platform](https://shields.io)]()
[![Root](https://shields.io)]()

A lightweight system protection and management module designed for rooted Android devices, powered by a high-efficiency background daemon (`rootguardd`) and a built-in WebUI.

---

## ✨ Features

* **Background Daemon (`rootguardd`)**: Runs quietly in the background with minimal resource usage to provide [describe core feature, e.g., root environment protection / process monitoring].
* **Built-in WebUI**: Integrated `webroot` control panel allows visual configuration and status monitoring without installing any extra APK.
* **Quick Action Support (`action.sh`)**: Trigger quick toggles or status refreshes directly from your root manager.
* **Minimalist SELinux Policy (`sepolicy.rule`)**: Pre-configured SELinux rules ensure smooth operation while maintaining system security.

## 📱 Compatibility

* **Android Version**: Android [e.g., 10.0+]
* **Architecture**: `arm64-v8a` [add others if supported]
* **Root Solutions**:
  * [x] **KernelSU** (Native WebUI & Action support)
  * [x] **APatch** (Native WebUI & Action support)
  * [x] **Magisk** (Use with KSU WebUI Standalone or latest Magisk)

## 🚀 Installation & Usage

1. Download the latest `RootGuard-vX.X.X.zip` from the [Releases](../../releases) page.
2. Open **KernelSU**, **APatch**, or **Magisk**, select "Install from storage", and flash the ZIP file.
3. Reboot your device to activate the daemon and SELinux rules.
4. **Open Configuration UI**:
   * **KernelSU / APatch**: Tap the **WebUI** button next to the module in your manager.
   * **Magisk**: Tap the **Action** button or open via a standalone WebUI app.

## 🛠️ Project Structure

```text
├── bin/
│   └── rootguardd        # Core background daemon binary
├── webroot/              # WebUI frontend (HTML/CSS/JS)
├── action.sh             # Manager quick action script
├── customize.sh          # Installation & permission setup script
├── service.sh            # Boot-time startup service script
├── uninstall.sh          # Clean removal script
├── sepolicy.rule         # Custom SELinux policy rules
└── module.prop           # Module metadata
```

## ⚠️ Disclaimer

This project is for educational and technical research purposes only. Modifying system files and SELinux rules carries inherent risks. Please back up your data before flashing. The developer is not responsible for any device damage or data loss.

## 📄 License

This project is licensed under the **GNU General Public License v3.0 (GPL-3.0)** - see the [LICENSE](LICENSE) file for details.
