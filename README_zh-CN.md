# RootGuard Pro (Rust Edition) 🛡️

[English](README.md) | [繁體中文](README_zh-TW.md) | **简体中文**

[![License](https://shields.io)](LICENSE)
[![Language](https://shields.io)]()
[![Platform](https://shields.io)]()
[![Root](https://shields.io)]()

一款基于原生 Rust 守护引擎（`rootguardd`）与双环境离线 WebUI 的通用型 Root 白名单实时监控与防提权守护模块。专为在用户自己的设备上，实时检测并处置“未经管理器授权、却通过系统漏洞获取 Root 权限的第三方应用程序”而设计。

---

## ✨ 核心架构与特色

* **零 Shell 轮询原生引擎 (`rootguardd`)**：
  * 常态扫描直接通过 Rust 读取 `/proc` 与 `/data/system/packages.list`，**严禁派生任何外部命令**（不调用 `pm`、`dumpsys`、`grep` 等），大幅降低 CPU 唤醒与耗电。
  * 采用 Linux `inotify` + `poll` 事件驱动唤醒（监听父目录以应对原子覆盖），告别高耗电的传统死循环轮询。
* **失败即放行（Fail-Open）安全哲学**：
  * **默认 `monitor` 观察模式**：安装后默认仅记录不处置，待您在 WebUI 确认白名单与运行正常后再手动切换模式。
  * **严格防误杀机制**：任一管理器白名单读取/解析失败、超时、进程归属不明（`unattributed`），或开机未满 60 秒内，一律只记日志、绝不冻结或击杀任何程序。
  * **多重豁免保护**：内置 Android 核心系统进程、Root 管理器本身，以及共用 UID（`sharedUserId`）应用的防误伤保护。
* **TOCTOU 竞态条件防御（整组冻结 + 二次核对）**：
  * 发现非白名单应用持有 Root 时，先对同属该 `uid_N` cgroup 的整个进程组发送 `SIGSTOP` 冻结，强制重载所有白名单并等待宽限期后二次确认；全流程配备 RAII 自动 `SIGCONT` 解冻保险，杜绝死锁。
* **五步连环处置机制**（仅在 `isolate` 或 `uninstall` 模式下触发）：
  1. 写入结构化日志（`killed.log`，超 1MB 自动轮替）并原子更新拦截统计（`stats.json`）。
  2. 对整个进程组发送 `SIGKILL` 并执行 `am force-stop`。
  3. 剥夺设备管理员权限（`device_policy`）。
  4. 剥夺无障碍服务（`enabled_accessibility_services`）与悬浮窗权限（`SYSTEM_ALERT_WINDOW`）。
  5. 执行最终隔离（`pm disable-user` 并记入 `isolated.list`）或彻底卸载（`pm uninstall`）。
* **双环境离线 WebUI 与内置安全 HTTP 服务器**：
  * **KernelSU / SukiSU / APatch**：通过管理器内置 `ksu.exec` 桥接直接通信，完全无需开启网络端口。
  * **Magisk**：按需启动内置 Rust 微型 HTTP 服务器（仅绑定 `127.0.0.1` 随机高端口），采用一次性 32 字符 Hex Token（经由 URL `#token=` 传递）、`Host`/`Origin` 严格校验与闲置 10 分钟自动关闭机制。

---

## 📱 兼容性矩阵

| Root 管理器 | 白名单来源 | WebUI 打开方式 | 快捷操作 (`action.sh`) |
| :--- | :--- | :--- | :--- |
| **KernelSU / SukiSU** | `ksud` CLI / `.allowlist` | 管理器内置 WebUI 按钮 | 支持 |
| **APatch** | `/data/adb/ap/package_config` | 管理器内置 WebUI 按钮 | 支持 |
| **Magisk (v28+)** | `magisk --sqlite` | 点击 Action 自动唤起浏览器 | 支持 |
| **Magisk (< v28)** | `magisk --sqlite` | 搭配 KSU WebUI 独立版或 CLI | 原生不支持 Action |

* **支持架构**：`arm64-v8a`（`aarch64-linux-android`）

---

## 🚀 安装与使用步骤

1. 前往 [Releases](../../releases) 页面下载最新版本的 `RootGuard_Pro_v2.0_Rust.zip`。
2. 打开 **KernelSU**、**APatch** 或 **Magisk**，从本地刷入压缩包后**重新启动设备**。
3. 开机后请等待约 **60 秒**（系统启动初期守护进程会保持在安全缓冲状态，不执行处置）。
4. **打开控制台**：
   * **KernelSU / SukiSU / APatch**：在模块列表中点击 **WebUI** 按钮。
   * **Magisk**：点击模块旁的 **操作 (Action)** 按钮，系统将自动启动本地安全服务器并跳转浏览器。
5. 先在默认的 **`monitor`（仅观察）** 模式下检查“合并白名单”是否正确识别您已授权的 Root 应用，确认无误后再按需切换至 `isolate`（隔离）或 `uninstall`（卸载）模式。

---

## ⚠️ 已知限制（诚实声明）

* **短生命周期进程**：常态 `/proc` 扫描（默认间隔 `3` 秒）可能漏掉执行时间短于扫描间隔的瞬时 Root 进程。
* **事后检测机制**：本模块运行于用户空间（Userspace），属于提权发生后的实时检测与处置，无法在内核层级漏洞触发前预先阻断。
* **归属不明进程**：部分 Root 方案（例如 Magisk `su` 衍生出的子进程其 cgroup 归属于 `magiskd` 而非调用端 App）无法精准追溯原始第三方应用 UID；遵循 **Fail-Open** 原则，此类情况仅记录为 `unattributed` 而不予终止。
* **上游格式变动**：各 Root 管理器未来改版可能调整数据库或白名单格式，若解析失败将自动退回仅记录模式以确保系统稳定。

---

## 🛠️ 配置文件与 CLI 调试命令

配置文件位于 `/data/adb/rootguard/config.conf`（支持 WebUI 与命令热重载）：

```ini
enabled=1
mode=monitor          # monitor (仅观察) | isolate (停用隔离) | uninstall (彻底卸载)
scan_interval=3       # 扫描间隔秒数 (1 - 60)
grace_ms=1500         # TOCTOU 冻结宽限期毫秒 (500 - 10000)
extra_exempt=         # 额外豁免包名（以半角逗号分隔）
```

亦可通过 Root 终端直接操作守护进程（输出为标准单行 JSON）：

```bash
/data/adb/modules/rootguard_pro/bin/rootguardd --cli status
/data/adb/modules/rootguard_pro/bin/rootguardd --cli scan
/data/adb/modules/rootguard_pro/bin/rootguardd --cli whitelist
/data/adb/modules/rootguard_pro/bin/rootguardd --cli http-start
```

---

## 📄 免责声明与开源协议

本项目仅供安全研究与个人设备防护使用。修改系统策略与停用/卸载应用程序具有一定风险，使用前请做好数据备份，开发者不对任何设备异常负责。

本项目采用 **GNU General Public License v3.0 (GPL-3.0)** 开源协议，详情请参阅 [LICENSE](LICENSE)。
