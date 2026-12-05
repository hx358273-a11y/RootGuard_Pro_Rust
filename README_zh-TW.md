# RootGuard 🛡️

[English](README.md) | **繁體中文** | [简体中文](README_zh-CN.md)

[![License](https://shields.io)](LICENSE)
[![Platform](https://shields.io)]()
[![Root](https://shields.io)]()

一個專為 Android Root 環境設計的輕量級系統防護與管理模組，內建高效能背景守護進程（`rootguardd`）與視覺化 WebUI 操作介面。

---

## ✨ 核心功能

* **背景守護進程 (`rootguardd`)**：低功耗常駐背景運行，即時監控與執行[請簡述核心功能，例如：Root 環境保護 / 特定進程防護]。
* **視覺化 WebUI 管理**：內建 `webroot` 網頁控制台，無需額外安裝 App 即可直覺調整設定與檢視狀態。
* **快捷動作支援 (`action.sh`)**：支援在管理器中一鍵觸發快速切換或狀態重整。
* **完善權限規則 (`sepolicy.rule`)**：預置精簡的 SELinux 策略規則，確保模組功能正常運作同時維持系統安全性。

## 📱 支援環境

* **系統需求**：Android [例如：10.0+]
* **架構支援**：`arm64-v8a` [若有支援其他架構請補充]
* **Root 框架**：
  * [x] **KernelSU**（原生支援 WebUI 與 Action）
  * [x] **APatch**（原生支援 WebUI 與 Action）
  * [x] **Magisk**（建議搭配 KSU WebUI Standalone 或新版 Magisk 使用）

## 🚀 安裝與使用方式

1. 前往本倉庫的 [Releases](../../releases) 頁面下載最新版本的 `RootGuard-vX.X.X.zip`。
2. 開啟 **KernelSU / APatch / Magisk** 管理器，選擇「從本機安裝」並刷入壓縮檔。
3. 重新啟動裝置使背景服務與 SELinux 規則生效。
4. **開啟設定介面**：
   * **KernelSU / APatch**：在模組列表中點擊本模組的「WebUI」按鈕即可開啟管理面板。
   * **Magisk**：點擊模組旁的「動作 (Action)」按鈕，或透過獨立 WebUI 應用程式開啟。

## 🛠️ 專案結構

```text
├── bin/
│   └── rootguardd        # 核心背景守護進程二進位檔
├── webroot/              # WebUI 前端介面 (HTML/CSS/JS)
├── action.sh             # 管理器快捷動作腳本
├── customize.sh          # 模組安裝與權限配置腳本
├── service.sh            # 開機自啟服務腳本
├── uninstall.sh          # 模組卸載清理腳本
├── sepolicy.rule         # 自訂 SELinux 策略規則
└── module.prop           # 模組基本資訊定義
```

## ⚠️ 免責聲明

本專案僅供技術研究與學習交流使用。修改系統底層與 SELinux 規則可能存在一定風險，使用前請先做好資料備份，開發者不對因使用本模組造成的任何裝置異常或資料遺失負責。

## 📄 開源授權

本專案採用 **GNU General Public License v3.0 (GPL-3.0)** 授權條款開源，詳情請參閱 [LICENSE](LICENSE) 檔案。
