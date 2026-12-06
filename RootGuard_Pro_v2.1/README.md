# RootGuard Pro (Rust) v2.1.2 — 僅監控版

偵測「持有 Root 權限、卻不在 Root 管理器授權名單內」的第三方 App，並寫入事件日誌。
**本版只監控、只記錄**：不會凍結、擊殺、停用或卸載任何應用（程式內沒有這類程式碼）。

## 這份 zip 是什麼
這是**專案原始碼**，不是可刷入的模組。可刷入的模組 zip 由 GitHub Actions 編譯後自動產生：

1. 建立一個 GitHub 倉庫，把這個資料夾的內容推上去（分支 `main`）。
2. 到倉庫的 **Actions** 頁，等 `Build RootGuard Pro` 跑完（或手動 Run workflow）。
3. 在該次執行的 **Artifacts** 下載 `RootGuard_Pro_v2.1.2_Rust.zip`，這個才是可刷入的模組。
   （推送 `v*` tag 時還會自動建立 Release。）

編譯失敗時，把 Actions 的錯誤訊息貼回來即可修正。

## 目錄
- `src/` — Rust 原始碼（`rootguardd`）
- `module/` — 模組檔案（`module.prop`、腳本、`webroot/`、`META-INF/`）
- `.github/workflows/build.yml` — 編譯並打包成可刷入的 zip

## 運作方式
- `--daemon`：以 inotify 監聽 `/data/system`、`/data/adb/rootguard`、`/data/adb`、`/data/adb/ksu`、`/data/adb/ap`
  的父目錄（packages.list、設定、管理器授權檔變動時重載），每 `scan_interval` 秒（預設 3）掃描一次 `/proc`。
  常態掃描不呼叫任何外部指令；僅在重載白名單時才會呼叫 `magisk --sqlite`（且有逾時）。
- 判斷 Root：`/proc/<pid>/status` 的 `Uid:` 四個欄位逐欄解析，euid == 0。
- 歸屬：解析 cgroup 中的 `uid_<N>`（N ≥ 10000），失敗再沿 PPID 鏈（最多 4 層）找；仍失敗則只計數、不處置。
- 豁免：自身、`/data/adb/` 下的執行檔、核心系統進程名、Root 管理器 App 本身、`extra_exempt`。
- 白名單來源：Magisk（`magisk --sqlite`）、APatch（`package_config`）、模組自訂白名單。
- 日誌：每個進程實例只記一次；`events.jsonl` 超過 512 KB 輪替為 `events.jsonl.1`。

## 管理器與白名單來源
- **APatch（含 FolkPatch 等分支）**：讀取 `/data/adb/ap/package_config`；管理器本身的套件名取自
  `/data/adb/ap/manager_package`，自動豁免。
- **KernelSU / SukiSU**：解析 `/data/adb/ksu/.allowlist`。目前只支援已用實機檔案驗證的
  **版本 4**（8 位元組檔頭 + 每筆 784 位元組；`allow_su=1` 才算授權）。其他版本或大小不會硬猜，
  白名單標記為「不完整」，結果改以 `unverified_root` 記錄，請改用自訂白名單。
- **Magisk**：`magisk --sqlite` 查詢授權（輸出格式未實機驗證）。
- **已知管理器豁免**：內建 KernelSU、SukiSU（`com.sukisu.nova` / `com.sukisu.ultra`）、APatch、FolkPatch（`me.yuki.folk`）、Magisk。
  管理器的 WebUI 會用管理器自己的 UID 開 root shell，所以必須豁免。
  **只有該類型的管理器真的安裝在手機上時才生效**（`ksu` → `/data/adb/ksu`、`apatch` → `/data/adb/ap`、
  `magisk` → `/data/adb/magisk*`），避免山寨 App 只靠抄包名就被放行。
- **其他分支**：編輯 `/data/adb/rootguard/known_managers.txt`，每行 `<類型> <包名>`（類型 = `ksu` / `apatch` / `magisk`），
  不需重新編譯；或用 CLI：`rootguardd --cli manager-add ksu com.example.manager`、`manager-list`、`manager-remove <包名>`。
- **動態管理器 / 隱藏包名的管理器**：無法自動辨識（KernelSU 的 `.dynamic_managers` 格式未知）。第一次出現在掃描結果時，
  在 WebUI 按該項目的「加入白名單」（按兩次確認）即可；管理器改包名後需要再加一次。
- 使用者自行指定的 `config.json` → `extra_exempt` 不受類型限制，一律生效。

## 已知限制
- 輪詢式掃描，可能漏掉存活時間短於掃描間隔的 Root 進程。
- 事後偵測，無法阻止漏洞在被發現前的行為。
- Magisk `su` 的子進程 cgroup 可能不屬於呼叫端 App，這類進程會被計入 `unattributed`。
- Magisk `--sqlite` 輸出格式、`com.sukisu.ultra` 套件名為未驗證假設。
- 尚未提供：處置（凍結/擊殺/停用）、HTTP 伺服器與外部瀏覽器 WebUI、日誌導出。
- 目前僅在 CI 編譯，**尚未在實機測試**；請先在備用機測試。

## CLI
`rootguardd --cli <status | scan | whitelist | custom-list | custom-add <pkg> | custom-remove <pkg> | manager-list | manager-add <類型> <pkg> | manager-remove <pkg> | config-get | log-tail [n] | log-clear | stop>`
輸出皆為單行 JSON：`{"ok":true,"data":...}` 或 `{"ok":false,"error":"..."}`。

## 設定 `/data/adb/rootguard/config.json`
```json
{"enabled":1,"mode":"monitor","scan_interval":3,"grace_ms":1500,"extra_exempt":[]}
```
`mode` 目前一律以 `monitor` 運作。

## 除錯
- `rootguardd --cli status` / `scan`
- `/data/adb/rootguard/events.jsonl`、`/data/adb/rootguard/daemon.log`
- 若開機異常：停用或移除模組後重開機。

## 移除
在管理器中移除模組即可；`uninstall.sh` 會停止守護進程並刪除 `/data/adb/rootguard/`。
