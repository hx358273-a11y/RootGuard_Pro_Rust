# RootGuard Pro (Rust Edition) — Preview

此 ZIP 是**原始碼預覽包**，不是可直接刷入的模組 ZIP。它目前沒有預編譯的 `bin/rootguardd`，也沒有正式的 Magisk/KernelSU/APatch 安裝器；請勿直接在管理器中刷入本 ZIP。

## 安全範圍
- 預設 `mode=monitor`。
- 不會發送 `SIGSTOP`、`SIGCONT`、`SIGKILL`。
- 不會停用或卸載應用程式。
- 管理器授權資料格式尚未整合；本版讀取 `/data/system/packages.list` 與自訂白名單，無法可靠判斷所有管理器授權狀態。
- 無法確認程序歸屬時只記錄，不採取動作。

## 已知限制
- `/proc` 掃描可能漏掉生命週期短於掃描間隔的程序。
- 這是事後監控，無法阻止核心層漏洞在被發現前的行為。
- 不同管理器版本的白名單格式可能變動。
- Magisk `su` 子程序可能無法從 cgroup 正確還原原始 App UID。
- 本預覽版尚未提供完整 IPC、HTTP API、外部瀏覽器 WebUI、應用清單、日誌匯出及熱重載。
- WebUI 是靜態預覽；主要 CLI 入口仍需在相容的管理器環境驗證。

## 建置
需要 Rust stable 與 Android NDK：

```sh
rustup target add aarch64-linux-android
export ANDROID_NDK_HOME=/path/to/android-ndk
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android29-clang"
cargo check --target aarch64-linux-android
cargo build --release --target aarch64-linux-android
```

GitHub Actions 可產生 ARM64 `rootguardd` 執行檔供檢查。即使編譯成功，也不能直接把本預覽包當成可刷入模組；仍需完成並驗證正式安裝器、守護程序控制通道與前後端整合。

## 安裝測試
僅在可還原的備用設備測試。安裝前保留重要資料與可用的救援方式。若出現啟動異常，停用模組或移除模組後再重開機。

## 相容性
| 管理器 | 狀態 |
|---|---|
| KernelSU / SukiSU | 安裝腳本格式預期相容；實機未驗證 |
| APatch | 安裝腳本格式預期相容；實機未驗證 |
| Magisk | 安裝腳本格式預期相容；實機未驗證 |

## 除錯
- `rootguardd --cli status`
- `rootguardd --cli scan`
- `rootguardd --cli whitelist`
- 查看 `/data/adb/rootguard/daemon.log`
- 查看 `/data/adb/rootguard/events.jsonl`

所有輸出都應視為診斷資料；不要因單次候選事件就手動停用系統程序。
