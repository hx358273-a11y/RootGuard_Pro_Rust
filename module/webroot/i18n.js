/* RootGuard Pro v2.1.6 — UI translations (en / zh-TW / zh-CN). */
'use strict';

const I18N = {
  "en": {
    "Rust · 載入中…": "Rust · Loading…",
    "目前模式": "Current mode",
    "讀取中…": "Loading…",
    "左右滑動切換頁面 · 由下方分頁欄快速前往": "Swipe left or right to switch pages · or use the tab bar below",
    "選擇運作模式": "Choose a mode",
    "只記錄，不凍結、不擊殺、不變更權限、不移除套件。": "Record only. No freeze, no kill, no permission changes, no uninstall.",
    "凍結 → 二次核對 → 擊殺 → 拔除管理員／無障礙／懸浮窗 → 卸載。": "Freeze → re-check → kill → strip admin / accessibility / overlay → uninstall.",
    "切換到 uninstall 需要再按一次確認。白名單不完整時，執法程式只會放行，不會卸載任何東西。": "Switching to uninstall needs a second confirmation. If the whitelist is incomplete, enforcement only releases — nothing is uninstalled.",
    "白名單": "Whitelist",
    "管理器": "Manager",
    "守護進程": "Daemon",
    "進程表": "Processes",
    "只顯示 UID 0（root）進程": "UID 0 (root) processes only",
    "重新整理": "Refresh",
    "尚未讀取": "Not loaded",
    "標記「未授權」代表進程不屬於任何管理器授權或豁免；實際處置仍受 uninstall 模式、白名單完整性與多重安全閘限制。": "An “Unauthorized” tag means the process is not covered by any manager grant or exemption. Enforcement is still limited by uninstall mode, whitelist completeness and multiple safety gates.",
    "掃描": "Scan",
    "偵測未授權的 root 進程與白名單": "Detect unauthorized root processes and the whitelist",
    "立即掃描": "Scan now",
    "掃描結果": "Scan result",
    "尚未掃描": "Not scanned",
    "重新讀取": "Reload",
    "自訂白名單": "Custom whitelist",
    "加入": "Add",
    "+ MT 管理器": "+ MT Manager",
    "事件日誌": "Event log",
    "讀取": "Load",
    "匯出至 Download": "Export to Download",
    "分享日誌": "Share log",
    "清空": "Clear",
    "設定": "Settings",
    "外觀、回饋與關於": "Appearance, feedback and about",
    "外觀": "Appearance",
    "液態玻璃底欄": "Liquid glass tab bar",
    "即時模糊、折射高光與滑動光斑（WebView 近似實作）": "Live blur, refractive highlights and a moving light spot (WebView approximation)",
    "震動回饋": "Haptics",
    "切換頁面、套用模式與掃描時短震動": "Short vibration on tab change, mode apply and scan",
    "關於": "About",
    "RootGuard Pro 作者": "Author of RootGuard Pro",
    "點擊連結會在系統瀏覽器中開啟。": "The link opens in your system browser.",
    "開源與致謝": "Open source & credits",
    "Liquid Glass 視覺靈感": "Liquid Glass inspiration",
    "本頁以 CSS backdrop-filter、漸層高光與位移動畫在 WebView 中近似呈現，並非原專案的 Compose 實作。": "Approximated in a WebView with CSS backdrop-filter, gradient highlights and drag animation — not the original Compose implementation.",
    "版本": "Version",
    "模式": "Mode",
    "RootGuard Pro · Rust · 失敗即放行（fail-open）": "RootGuard Pro · Rust · fail-open",
    "進程": "Procs",
    "語言": "Language",
    "English / 繁體中文 / 简体中文": "English / 繁體中文 / 简体中文",
    "更新": "Updates",
    "目前版本": "Current version",
    "尚未檢查": "Not checked yet",
    "檢查更新": "Check for updates",
    "前往下載": "Download",
    "檢查中…": "Checking…",
    "未授權": "Unauthorized",
    "已授權": "Authorized",
    "系統": "System",
    "未歸屬": "Unattributed",
    "豁免": "Exempt",
    "未知": "Unknown",
    "未驗證": "Unverified",
    "非法參數：{arg}": "Invalid argument: {arg}",
    "請從 KernelSU / APatch 管理器開啟此模組的 WebUI（此版本尚未提供外部瀏覽器模式）。": "Open this module's WebUI from KernelSU / APatch Manager (external-browser mode is not available in this build).",
    "未知錯誤": "Unknown error",
    "無法解析輸出：{text}": "Cannot parse output: {text}",
    "逾時（30 秒）": "Timeout (30 s)",
    "指令失敗 ({code})": "Command failed ({code})",
    "Uninstall 模式：已確認未授權的單一套件會被凍結、擊殺、拔除權限並卸載。": "Uninstall mode: confirmed unauthorized single-package apps are frozen, killed, stripped of permissions and uninstalled.",
    "Monitor 模式：只記錄事件，不凍結、不擊殺、不變更權限、不移除任何應用。": "Monitor mode: events are only recorded. No freeze, kill, permission change or uninstall.",
    "再按一次確認": "Tap again to confirm",
    "確定套用": "Apply mode",
    "最後確認：啟用 uninstall 後，被判定未授權的 Root 應用會被直接卸載，資料無法復原。確定要啟用嗎？": "Final confirmation: enabling uninstall will immediately uninstall apps judged unauthorized; data cannot be recovered. Continue?",
    "提醒：uninstall 會真的卸載套件（pm uninstall --user 0）。請先確認「白名單完整」，並在備用機測試。": "Warning: uninstall really uninstalls packages (pm uninstall --user 0). Make sure the whitelist is complete and test on a spare device first.",
    "已切換為 {mode}": "Switched to {mode}",
    "執行中": "Running",
    "未執行": "Stopped",
    "rootguardd 執行中 · pid {pid}": "rootguardd running · pid {pid}",
    "rootguardd 未執行": "rootguardd stopped",
    "完整": "Complete",
    "不完整": "Incomplete",
    "不完整（fail-open）": "Incomplete (fail-open)",
    "已偵測 {n} 個管理器": "{n} manager(s) detected",
    "未偵測": "Not detected",
    "沒有讀到管理器授權名單。": "No manager grant list was read.",
    "授權 UID：{n}": "Granted UIDs: {n}",
    "已安裝 UID：{n}": "Installed UIDs: {n}",
    "白名單完整": "Whitelist complete",
    "白名單不完整": "Whitelist incomplete",
    "(未安裝)": "(not installed)",
    "目前沒有授權或豁免的 UID。": "No granted or exempt UIDs yet.",
    "自訂": "Custom",
    "移除": "Remove",
    "尚未加入自訂白名單。": "No custom whitelist entries yet.",
    "請輸入套件名稱": "Enter a package name",
    "已加入自訂白名單：{pkg}": "Added to custom whitelist: {pkg}",
    "UID 0 進程：{n} 個 · 白名單{state}": "UID 0 processes: {n} · whitelist {state}",
    "未授權 {n}": "Unauthorized {n}",
    "已授權 {n}": "Authorized {n}",
    "管理器 {n}": "Manager {n}",
    "系統 {n}": "System {n}",
    "未歸屬 {n}": "Unattributed {n}",
    "目前沒有 UID 0 的進程。": "No UID 0 processes right now.",
    "pid {pid} · ppid {ppid} · root(uid 0) · app uid {uid}": "pid {pid} · ppid {ppid} · root(uid 0) · app uid {uid}",
    "pid {pid} · ppid {ppid} · root(uid 0) · app uid 未歸屬": "pid {pid} · ppid {ppid} · root(uid 0) · app uid unattributed",
    "套件：{pkgs}": "Packages: {pkgs}",
    "套件：—": "Packages: —",
    "已掃描 {n} 個進程 · {counts}": "Scanned {n} processes · {counts}",
    "豁免 {n}": "Exempt {n}",
    "加入白名單": "Add to whitelist",
    "已加入白名單：{pkg}": "Added to whitelist: {pkg}",
    "沒有發現未授權的 Root 進程。": "No unauthorized root processes found.",
    "（沒有日誌）": "(no log)",
    "已匯出，儲存路徑：{path}": "Exported to: {path}",
    "已匯出，但未取得儲存路徑。": "Exported, but no path was returned.",
    "日誌已匯出至 Download": "Log exported to Download",
    "日誌已匯出": "Log exported",
    "RootGuard Pro 日誌": "RootGuard Pro log",
    "已開啟系統分享面板。": "System share sheet opened.",
    "已取消分享。": "Share cancelled.",
    "已複製日誌到剪貼簿。": "Log copied to clipboard.",
    "此環境不支援分享與剪貼簿，請改用「匯出至 Download」。": "This environment supports neither sharing nor the clipboard. Use Export to Download instead.",
    "已複製日誌": "Log copied",
    "無法開啟分享": "Cannot open share",
    "已啟用液態玻璃底欄": "Liquid glass tab bar enabled",
    "已關閉液態玻璃底欄": "Liquid glass tab bar disabled",
    "無法開啟連結": "Cannot open link",
    "日誌已清空。": "Log cleared.",
    "日誌已清空": "Log cleared",
    "發現新版本 {v}": "New version available: {v}",
    "已是最新版本（{v}）": "Up to date ({v})",
    "無法檢查更新（{err}）": "Cannot check for updates ({err})"
  },
  "zh-CN": {
    "Rust · 載入中…": "Rust · 加载中…",
    "目前模式": "当前模式",
    "讀取中…": "读取中…",
    "左右滑動切換頁面 · 由下方分頁欄快速前往": "左右滑动切换页面 · 由下方分页栏快速前往",
    "選擇運作模式": "选择运作模式",
    "只記錄，不凍結、不擊殺、不變更權限、不移除套件。": "只记录，不冻结、不击杀、不变更权限、不移除应用。",
    "凍結 → 二次核對 → 擊殺 → 拔除管理員／無障礙／懸浮窗 → 卸載。": "冻结 → 二次核对 → 击杀 → 拔除管理员／无障碍／悬浮窗 → 卸载。",
    "切換到 uninstall 需要再按一次確認。白名單不完整時，執法程式只會放行，不會卸載任何東西。": "切换到 uninstall 需要再按一次确认。白名单不完整时，执法程序只会放行，不会卸载任何东西。",
    "白名單": "白名单",
    "管理器": "管理器",
    "守護進程": "守护进程",
    "進程表": "进程表",
    "只顯示 UID 0（root）進程": "只显示 UID 0（root）进程",
    "重新整理": "刷新",
    "尚未讀取": "尚未读取",
    "標記「未授權」代表進程不屬於任何管理器授權或豁免；實際處置仍受 uninstall 模式、白名單完整性與多重安全閘限制。": "标记「未授权」代表进程不属于任何管理器授权或豁免；实际处置仍受 uninstall 模式、白名单完整性与多重安全闸门限制。",
    "掃描": "扫描",
    "偵測未授權的 root 進程與白名單": "检测未授权的 root 进程与白名单",
    "立即掃描": "立即扫描",
    "掃描結果": "扫描结果",
    "尚未掃描": "尚未扫描",
    "重新讀取": "重新读取",
    "自訂白名單": "自定义白名单",
    "加入": "加入",
    "+ MT 管理器": "+ MT 管理器",
    "事件日誌": "事件日志",
    "讀取": "读取",
    "匯出至 Download": "导出至 Download",
    "分享日誌": "分享日志",
    "清空": "清空",
    "設定": "设置",
    "外觀、回饋與關於": "外观、反馈与关于",
    "外觀": "外观",
    "液態玻璃底欄": "液态玻璃底栏",
    "即時模糊、折射高光與滑動光斑（WebView 近似實作）": "即时模糊、折射高光与滑动光斑（WebView 近似实现）",
    "震動回饋": "震动反馈",
    "切換頁面、套用模式與掃描時短震動": "切换页面、应用模式与扫描时短震动",
    "關於": "关于",
    "RootGuard Pro 作者": "RootGuard Pro 作者",
    "點擊連結會在系統瀏覽器中開啟。": "点击链接会在系统浏览器中打开。",
    "開源與致謝": "开源与致谢",
    "Liquid Glass 視覺靈感": "Liquid Glass 视觉灵感",
    "本頁以 CSS backdrop-filter、漸層高光與位移動畫在 WebView 中近似呈現，並非原專案的 Compose 實作。": "本页以 CSS backdrop-filter、渐层高光与位移动画在 WebView 中近似呈现，并非原项目的 Compose 实现。",
    "版本": "版本",
    "模式": "模式",
    "RootGuard Pro · Rust · 失敗即放行（fail-open）": "RootGuard Pro · Rust · 失败即放行（fail-open）",
    "進程": "进程",
    "語言": "语言",
    "English / 繁體中文 / 简体中文": "English / 繁体中文 / 简体中文",
    "更新": "更新",
    "目前版本": "当前版本",
    "尚未檢查": "尚未检查",
    "檢查更新": "检查更新",
    "前往下載": "前往下载",
    "檢查中…": "检查中…",
    "未授權": "未授权",
    "已授權": "已授权",
    "系統": "系统",
    "未歸屬": "未归属",
    "豁免": "豁免",
    "未知": "未知",
    "未驗證": "未验证",
    "非法參數：{arg}": "非法参数：{arg}",
    "請從 KernelSU / APatch 管理器開啟此模組的 WebUI（此版本尚未提供外部瀏覽器模式）。": "请从 KernelSU / APatch 管理器打开此模块的 WebUI（此版本尚未提供外部浏览器模式）。",
    "未知錯誤": "未知错误",
    "無法解析輸出：{text}": "无法解析输出：{text}",
    "逾時（30 秒）": "超时（30 秒）",
    "指令失敗 ({code})": "指令失败 ({code})",
    "Uninstall 模式：已確認未授權的單一套件會被凍結、擊殺、拔除權限並卸載。": "Uninstall 模式：已确认未授权的单一应用会被冻结、击杀、拔除权限并卸载。",
    "Monitor 模式：只記錄事件，不凍結、不擊殺、不變更權限、不移除任何應用。": "Monitor 模式：只记录事件，不冻结、不击杀、不变更权限、不移除任何应用。",
    "再按一次確認": "再按一次确认",
    "確定套用": "确定应用",
    "最後確認：啟用 uninstall 後，被判定未授權的 Root 應用會被直接卸載，資料無法復原。確定要啟用嗎？": "最后确认：激活 uninstall 后，被判定未授权的 Root 应用会被直接卸载，数据无法复原。确定要激活吗？",
    "提醒：uninstall 會真的卸載套件（pm uninstall --user 0）。請先確認「白名單完整」，並在備用機測試。": "提醒：uninstall 会真的卸载应用（pm uninstall --user 0）。请先确认「白名单完整」，并在备用机测试。",
    "已切換為 {mode}": "已切换为 {mode}",
    "執行中": "运行中",
    "未執行": "未运行",
    "rootguardd 執行中 · pid {pid}": "rootguardd 运行中 · pid {pid}",
    "rootguardd 未執行": "rootguardd 未运行",
    "完整": "完整",
    "不完整": "不完整",
    "不完整（fail-open）": "不完整（fail-open）",
    "已偵測 {n} 個管理器": "已检测 {n} 个管理器",
    "未偵測": "未检测",
    "沒有讀到管理器授權名單。": "没有读到管理器授权名单。",
    "授權 UID：{n}": "授权 UID：{n}",
    "已安裝 UID：{n}": "已安装 UID：{n}",
    "白名單完整": "白名单完整",
    "白名單不完整": "白名单不完整",
    "(未安裝)": "(未安装)",
    "目前沒有授權或豁免的 UID。": "当前没有授权或豁免的 UID。",
    "自訂": "自定义",
    "移除": "移除",
    "尚未加入自訂白名單。": "尚未加入自定义白名单。",
    "請輸入套件名稱": "请输入应用名称",
    "已加入自訂白名單：{pkg}": "已加入自定义白名单：{pkg}",
    "UID 0 進程：{n} 個 · 白名單{state}": "UID 0 进程：{n} 个 · 白名单{state}",
    "未授權 {n}": "未授权 {n}",
    "已授權 {n}": "已授权 {n}",
    "管理器 {n}": "管理器 {n}",
    "系統 {n}": "系统 {n}",
    "未歸屬 {n}": "未归属 {n}",
    "目前沒有 UID 0 的進程。": "当前没有 UID 0 的进程。",
    "pid {pid} · ppid {ppid} · root(uid 0) · app uid {uid}": "pid {pid} · ppid {ppid} · root(uid 0) · app uid {uid}",
    "pid {pid} · ppid {ppid} · root(uid 0) · app uid 未歸屬": "pid {pid} · ppid {ppid} · root(uid 0) · app uid 未归属",
    "套件：{pkgs}": "应用：{pkgs}",
    "套件：—": "应用：—",
    "已掃描 {n} 個進程 · {counts}": "已扫描 {n} 个进程 · {counts}",
    "豁免 {n}": "豁免 {n}",
    "加入白名單": "加入白名单",
    "已加入白名單：{pkg}": "已加入白名单：{pkg}",
    "沒有發現未授權的 Root 進程。": "没有发现未授权的 Root 进程。",
    "（沒有日誌）": "（没有日志）",
    "已匯出，儲存路徑：{path}": "已导出，保存路径：{path}",
    "已匯出，但未取得儲存路徑。": "已导出，但未取得保存路径。",
    "日誌已匯出至 Download": "日志已导出至 Download",
    "日誌已匯出": "日志已导出",
    "RootGuard Pro 日誌": "RootGuard Pro 日志",
    "已開啟系統分享面板。": "已打开系统分享面板。",
    "已取消分享。": "已取消分享。",
    "已複製日誌到剪貼簿。": "已拷贝日志到剪贴板。",
    "此環境不支援分享與剪貼簿，請改用「匯出至 Download」。": "此环境不支持分享与剪贴板，请改用「导出至 Download」。",
    "已複製日誌": "已拷贝日志",
    "無法開啟分享": "无法打开分享",
    "已啟用液態玻璃底欄": "已激活液态玻璃底栏",
    "已關閉液態玻璃底欄": "已关闭液态玻璃底栏",
    "無法開啟連結": "无法打开链接",
    "日誌已清空。": "日志已清空。",
    "日誌已清空": "日志已清空",
    "發現新版本 {v}": "发现新版本 {v}",
    "已是最新版本（{v}）": "已是最新版本（{v}）",
    "無法檢查更新（{err}）": "无法检查更新（{err}）"
  }
};

const I18N_PH = {
  "en": {
    "例如 com.termux": "e.g. com.termux"
  },
  "zh-CN": {
    "例如 com.termux": "例如 com.termux"
  }
};


let LANG = 'zh-TW';

function resolveLang(pref) {
  if (pref === 'en' || pref === 'zh-TW' || pref === 'zh-CN') return pref;
  const n = String((navigator.language || 'en')).toLowerCase();
  if (n.indexOf('zh') === 0) {
    return /(hant|tw|hk|mo)/.test(n) ? 'zh-TW' : 'zh-CN';
  }
  return 'en';
}

function tr(key, vars) {
  let out = key;
  if (LANG !== 'zh-TW') {
    const table = I18N[LANG] || I18N.en;
    if (table && typeof table[key] === 'string') out = table[key];
  }
  if (vars) {
    out = out.replace(/\{(\w+)\}/g, function (m, k) {
      return vars[k] === undefined ? m : String(vars[k]);
    });
  }
  return out;
}

function translateDom(root) {
  if (LANG === 'zh-TW') return;
  const table = I18N[LANG] || I18N.en;
  if (!table) return;
  const walker = document.createTreeWalker(root || document.body, NodeFilter.SHOW_TEXT);
  const nodes = [];
  while (walker.nextNode()) nodes.push(walker.currentNode);
  for (const node of nodes) {
    const parent = node.parentElement;
    if (!parent) continue;
    if (parent.tagName === 'SCRIPT' || parent.tagName === 'STYLE') continue;
    const raw = node.nodeValue;
    if (!raw) continue;
    const key = raw.trim();
    if (!key) continue;
    const value = table[key];
    if (typeof value === 'string') node.nodeValue = raw.replace(key, value);
  }
  const ph = I18N_PH[LANG] || {};
  document.querySelectorAll('input[placeholder]').forEach(function (el) {
    if (!el.dataset.ph) el.dataset.ph = el.placeholder;
    const value = ph[el.dataset.ph];
    if (typeof value === 'string') el.placeholder = value;
  });
}

function applyLanguage(pref) {
  const lang = resolveLang(pref);
  LANG = lang;
  document.documentElement.lang = lang;
  const sel = document.getElementById('lang-select');
  if (sel) sel.value = lang;
  translateDom(document.body);
  try { localStorage.setItem('rg.lang', lang); } catch (_) {}
}
