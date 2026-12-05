# RootGuard Pro (Rust Edition) 🛡️

[English](README.md) | **繁體中文** | [简体中文](README_zh-CN.md)

[![License](https://shields.io)](LICENSE)
[![Language](https://shields.io)]()
[![Platform](https://shields.io)]()
[![Root](https://shields.io)]()

一款基於原生 Rust 守護引擎（`rootguardd`）與雙環境離線 WebUI 的通用型 Root 白名單即時監控與防提權守護模組。專為在使用者自己的裝置上，即時偵測並處置「未經管理器授權、卻透過系統漏洞取得 Root 權限的第三方應用程式」而設計。

---

## ✨ 核心架構與特色

* **零 Shell 輪詢原生引擎 (`rootguardd`)**：
  * 常態掃描直接透過 Rust 讀取 `/proc` 與 `/data/system/packages.list`，**嚴禁派生任何外部指令**（不呼叫 `pm`、`dumpsys`、`grep` 等），大幅降低 CPU 喚醒與耗電。
  * 採用 Linux `inotify` + `poll` 事件驅動喚醒（監聽父目錄以應對原子覆寫），告別高耗電的傳統死循環輪詢。
* **失敗即放行（Fail-Open）安全哲學**：
  * **預設 `monitor` 觀察模式**：安裝後預設僅記錄不處置，待您在 WebUI 確認白名單與運作正常後再手動切換模式。
  * **嚴格防誤殺機制**：任一管理器白名單讀取/解析失敗、逾時、進程歸屬不明（`unattributed`），或開機未滿 60 秒內，一律只記日誌、絕不凍結或擊殺任何程式。
  * **多重豁免保護**：內建 Android 核心系統進程、Root 管理器本身，以及共用 UID（`sharedUserId`）應用的防誤傷保護。
* **TOCTOU 競態條件防禦（整組凍結 + 二次核對）**：
  * 發現非白名單應用持有 Root 時，先對同屬該 `uid_N` cgroup 的整個進程組發送 `SIGSTOP` 凍結，強制重載所有白名單並等待寬限期後二次確認；全流程配備 RAII 自動 `SIGCONT` 解凍保險，杜絕死鎖。
* **五步連環處置機制**（僅在 `isolate` 或 `uninstall` 模式下觸發）：
  1. 寫入結構化日誌（`killed.log`，超 1MB 自動輪替）並原子更新攔截統計（`stats.json`）。
  2. 對整個進程組發送 `SIGKILL` 並執行 `am force-stop`。
  3. 剝奪設備管理員權限（`device_policy`）。
  4. 剝奪無障礙服務（`enabled_accessibility_services`）與懸浮窗權限（`SYSTEM_ALERT_WINDOW`）。
  5. 執行最終隔離（`pm disable-user` 並記入 `isolated.list`）或徹底卸載（`pm uninstall`）。
* **雙環境離線 WebUI 與內建安全 HTTP 伺服器**：
  * **KernelSU / SukiSU / APatch**：透過管理器內建 `ksu.exec` 橋接直接通訊，完全無需開啟網路埠。
  * **Magisk**：按需啟動內建 Rust 微型 HTTP 伺服器（僅綁定 `127.0.0.1` 隨機高埠），採用一次性 32 字元 Hex Token（經由 URL `#token=` 傳遞）、`Host`/`Origin` 嚴格校驗與閒置 10 分鐘自動關閉機制。

---

## 📱 相容性矩陣

| Root 管理器 | 白名單來源 | WebUI 開啟方式 | 快捷動作 (`action.sh`) |
| :--- | :--- | :--- | :--- |
| **KernelSU / SukiSU** | `ksud` CLI / `.allowlist` | 管理器內建 WebUI 按鈕 | 支援 |
| **APatch** | `/data/adb/ap/package_config` | 管理器內建 WebUI 按鈕 | 支援 |
| **Magisk (v28+)** | `magisk --sqlite` | 點擊 Action 自動喚起瀏覽器 | 支援 |
| **Magisk (< v28)** | `magisk --sqlite` | 搭配 KSU WebUI 獨立版或 CLI | 原生不支援 Action |

* **支援架構**：`arm64-v8a`（`aarch64-linux-android`）

---

## 🚀 安裝與使用步驟

1. 前往 [Releases](../../releases) 頁面下載最新版本的 `RootGuard_Pro_v2.0_Rust.zip`。
2. 開啟 **KernelSU**、**APatch** 或 **Magisk**，從本機刷入壓縮檔後**重新啟動裝置**。
3. 開機後請等待約 **60 秒**（系統啟動初期守護進程會保持在安全緩衝狀態，不執行處置）。
4. **開啟控制台**：
   * **KernelSU / SukiSU / APatch**：在模組列表中點擊 **WebUI** 按鈕。
   * **Magisk**：點擊模組旁的 **動作 (Action)** 按鈕，系統將自動啟動本機安全伺服器並跳轉瀏覽器。
5. 先在預設的 **`monitor`（僅觀察）** 模式下檢查「合併白名單」是否正確識別您已授權的 Root 應用，確認無誤後再依需求切換至 `isolate`（隔離）或 `uninstall`（卸載）模式。

---

## ⚠️ 已知限制（誠實聲明）

* **短生命週期進程**：常態 `/proc` 掃描（預設間隔 `3` 秒）可能漏掉執行時間短於掃描間隔的瞬時 Root 進程。
* **事後偵測機制**：本模組運作於使用者空間（Userspace），屬於提權發生後的即時偵測與處置，無法在核心層級漏洞觸發前預先阻斷。
* **歸屬不明進程**：部分 Root 方案（例如 Magisk `su` 衍生出的子進程其 cgroup 歸屬於 `magiskd` 而非呼叫端 App）無法精準追溯原始第三方應用 UID；依循 **Fail-Open** 原則，此類情況僅記錄為 `unattributed` 而不予終止。
* **上游格式變動**：各 Root 管理器未來改版可能調整資料庫或白名單格式，若解析失敗將自動退回僅記錄模式以確保系統穩定。

---

## 🛠️ 設定檔與 CLI 除錯指令

設定檔位於 `/data/adb/rootguard/config.conf`（支援 WebUI 與指令熱重載）：

```ini
enabled=1
mode=monitor          # monitor (僅觀察) | isolate (停用隔離) | uninstall (徹底卸載)
scan_interval=3       # 掃描間隔秒數 (1 - 60)
grace_ms=1500         # TOCTOU 凍結寬限期毫秒 (500 - 10000)
extra_exempt=         # 額外豁免套件名（以半形逗號分隔）
```

亦可透過 Root 終端機直接操作守護進程（輸出為標準單行 JSON）：

```bash
/data/adb/modules/rootguard_pro/bin/rootguardd --cli status
/data/adb/modules/rootguard_pro/bin/rootguardd --cli scan
/data/adb/modules/rootguard_pro/bin/rootguardd --cli whitelist
/data/adb/modules/rootguard_pro/bin/rootguardd --cli http-start
```

---

## 📄 免責聲明與開源授權

本專案僅供資安研究與個人裝置防護使用。修改系統策略與停用/卸載應用程式具有一定風險，使用前請做好資料備份，開發者不對任何裝置異常負責。

本專案採用 **GNU General Public License v3.0 (GPL-3.0)** 授權條款開源，詳情請參閱 [LICENSE](LICENSE)。
