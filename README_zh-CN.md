# RootGuard 🛡️

[English](README.md) | [繁體中文](README_zh-TW.md) | **简体中文**

[![License](https://shields.io)](LICENSE)
[![Platform](https://shields.io)]()
[![Root](https://shields.io)]()

一个专为 Android Root 环境设计的轻量级系统防护与管理模块，内置高性能后台守护进程（`rootguardd`）与可视化 WebUI 操作界面。

---

## ✨ 核心功能

* **后台守护进程 (`rootguardd`)**：低功耗常驻后台运行，实时监控与执行[请简述核心功能，例如：Root 环境保护 / 特定进程防护]。
* **可视化 WebUI 管理**：内置 `webroot` 网页控制台，无需额外安装 App 即可直观调整设置与查看状态。
* **快捷动作支持 (`action.sh`)**：支持在管理器中一键触发快速切换或状态刷新。
* **完善权限规则 (`sepolicy.rule`)**：预置精简的 SELinux 策略规则，确保模块功能正常运行同时维持系统安全性。

## 📱 支持环境

* **系统要求**：Android [例如：10.0+]
* **架构支持**：`arm64-v8a` [若有支持其他架构请补充]
* **Root 框架**：
  * [x] **KernelSU**（原生支持 WebUI 与 Action）
  * [x] **APatch**（原生支持 WebUI 与 Action）
  * [x] **Magisk**（建议搭配 KSU WebUI Standalone 或新版 Magisk 使用）

## 🚀 安装与使用方式

1. 前往本仓库的 [Releases](../../releases) 页面下载最新版本的 `RootGuard-vX.X.X.zip`。
2. 打开 **KernelSU / APatch / Magisk** 管理器，选择“从本地安装”并刷入压缩包。
3. 重启设备使后台服务与 SELinux 规则生效。
4. **打开设置界面**：
   * **KernelSU / APatch**：在模块列表中点击本模块的“WebUI”按钮即可打开管理面板。
   * **Magisk**：点击模块旁的“操作 (Action)”按钮，或通过独立 WebUI 应用程序打开。

## 🛠️ 项目结构

```text
├── bin/
│   └── rootguardd        # 核心后台守护进程二进制文件
├── webroot/              # WebUI 前端界面 (HTML/CSS/JS)
├── action.sh             # 管理器快捷动作脚本
├── customize.sh          # 模块安装与权限配置脚本
├── service.sh            # 开机自启服务脚本
├── uninstall.sh          # 模块卸载清理脚本
├── sepolicy.rule         # 自定义 SELinux 策略规则
└── module.prop           # 模块基本信息定义
```

## ⚠️ 免责声明

本项目仅供技术研究与学习交流使用。修改系统底层与 SELinux 规则可能存在一定风险，使用前请先做好数据备份，开发者不对因使用本模块造成的任何设备异常或数据丢失负责。

## 📄 开源协议

本项目采用 **GNU General Public License v3.0 (GPL-3.0)** 开源协议，详情请参阅 [LICENSE](LICENSE) 文件。
