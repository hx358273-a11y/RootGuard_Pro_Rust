'use strict';
const RG = '/data/adb/modules/rootguard_pro/bin/rootguardd';
const $ = (id) => document.getElementById(id);
let seq = 0;
let currentMode = 'monitor';
let modeArmed = false;

function showError(e) { $('error').textContent = e ? String(e.message || e) : ''; }

// Only [A-Za-z0-9_.-] tokens are ever placed into the command line.
function cli(args) {
  for (const a of args) {
    if (!/^[A-Za-z0-9_.-]+$/.test(a)) return Promise.reject(new Error('非法參數：' + a));
  }
  if (typeof ksu === 'undefined' || typeof ksu.exec !== 'function') {
    return Promise.reject(new Error('請從 KernelSU / APatch 管理器開啟此模組的 WebUI（此版本尚未提供外部瀏覽器模式）。'));
  }
  const cmd = RG + ' --cli ' + args.join(' ');
  return new Promise((resolve, reject) => {
    const cb = '__rgcb_' + (++seq);
    let finished = false;
    const finish = (fn, v) => {
      if (finished) return;
      finished = true;
      clearTimeout(timer);
      delete window[cb];
      fn(v);
    };
    const parse = (text) => {
      try {
        const j = JSON.parse(String(text).trim());
        if (j.ok) finish(resolve, j.data); else finish(reject, new Error(j.error || '未知錯誤'));
      } catch (e) { finish(reject, new Error('無法解析輸出：' + String(text).slice(0, 200))); }
    };
    const timer = setTimeout(() => finish(reject, new Error('逾時（30 秒）')), 30000);
    window[cb] = (errno, stdout, stderr) => {
      if (errno) finish(reject, new Error(String(stderr || ('指令失敗 (' + errno + ')'))));
      else parse(stdout);
    };
    try {
      const r = ksu.exec(cmd, '{}', cb);
      if (typeof r === 'string') parse(r); // old synchronous API
    } catch (e) { finish(reject, e); }
  });
}

// Thin wrapper around cli() so new features read like apiCall('log-export').
function apiCall(cmd, args) { return cli([cmd].concat(args || [])); }

async function guard(fn) { try { showError(null); await fn(); } catch (e) { showError(e); } }

function clear(el) { while (el.firstChild) el.removeChild(el.firstChild); }
function tag(text, cls) { const s = document.createElement('span'); s.className = 'tag ' + cls; s.textContent = text; return s; }

function showMode(mode) {
  currentMode = mode;
  $('mode').value = mode;
  const b = $('mode-banner');
  if (mode === 'uninstall') {
    b.className = 'notice danger';
    b.textContent = '處置模式：uninstall · 未授權的 Root 應用會被凍結、擊殺、拔權限並卸載';
  } else {
    b.className = 'notice';
    b.textContent = '監控模式 · 只記錄，不凍結、不擊殺、不卸載任何應用';
  }
}

function resetModeConfirm() {
  modeArmed = false;
  $('confirm-text').hidden = true;
  $('btn-mode').textContent = '套用模式';
}

async function saveMode() {
  const mode = $('mode').value;
  if (mode === currentMode) { resetModeConfirm(); return; }
  if (mode === 'uninstall' && !modeArmed) {
    modeArmed = true;
    $('confirm-text').hidden = false;
    $('confirm-text').textContent = '確認啟用 uninstall？之後被確認未授權的 Root 應用會被凍結、擊殺、拔除權限並直接卸載（資料一併刪除，無法復原）。請先確認「白名單完整：是」。';
    $('btn-mode').textContent = '再按一次確認啟用';
    return;
  }
  resetModeConfirm();
  const c = await cli(['config-set', 'mode', mode]);
  showMode(c.mode);
  await loadStatus();
}

async function loadStatus() {
  const d = await cli(['status']);
  $('status').textContent = JSON.stringify(d, null, 2);
  showMode(d.config.mode);
}

async function doScan() {
  const d = await cli(['scan']);
  const t = d.elapsed_us >= 1000 ? (d.elapsed_us / 1000).toFixed(2) + ' ms' : d.elapsed_us + ' µs';
  $('scan-summary').textContent =
    '掃描進程：' + d.scanned + '\n耗時：' + t + '\n' + JSON.stringify(d.counts) +
    '\n白名單完整：' + (d.whitelist.complete ? '是' : '否（部分管理器授權無法讀取）');
  const box = $('findings');
  clear(box);
  for (const f of d.findings) {
    const row = document.createElement('div');
    row.className = 'item';
    const left = document.createElement('div');
    left.appendChild(tag(f.kind === 'unauthorized_root' ? '未授權' : '未驗證', 'warn'));
    left.appendChild(document.createTextNode(
      (f.packages.join(', ') || ('uid ' + f.uid)) + '  pid=' + f.pid + '  ' + f.name));
    row.appendChild(left);
    if (f.packages.length) {
      const pkg = f.packages[0];
      const add = document.createElement('button');
      add.className = 'small';
      add.textContent = '加入白名單';
      let armed = false;
      add.addEventListener('click', () => {
        if (!armed) { armed = true; add.textContent = '再按一次確認'; return; }
        guard(async () => { await cli(['custom-add', pkg]); await doScan(); await loadWhitelist(); });
      });
      row.appendChild(add);
    }
    box.appendChild(row);
  }
  if (!d.findings.length) box.textContent = '沒有發現未授權的 Root 進程。';
}

async function loadWhitelist() {
  const d = await cli(['whitelist']);
  $('wl-summary').textContent = JSON.stringify(d.summary.managers, null, 2) +
    '\n白名單完整：' + (d.summary.complete ? '是' : '否');
  const box = $('wl-list');
  clear(box);
  for (const a of d.allowed) {
    const row = document.createElement('div');
    row.className = 'item';
    const left = document.createElement('div');
    for (const s of a.sources) left.appendChild(tag(s, s));
    left.appendChild(document.createTextNode((a.packages.join(', ') || '(未安裝)') + '  uid=' + a.uid));
    row.appendChild(left);
    box.appendChild(row);
  }
  for (const e of d.exempt_uids) {
    const row = document.createElement('div');
    row.className = 'item';
    const left = document.createElement('div');
    left.appendChild(tag('豁免', 'exempt'));
    left.appendChild(document.createTextNode((e.packages.join(', ') || '(未安裝)') + '  uid=' + e.uid));
    row.appendChild(left);
    box.appendChild(row);
  }
  renderCustom(d.custom);
}

function renderCustom(list) {
  const box = $('custom-list');
  clear(box);
  for (const p of list) {
    const row = document.createElement('div');
    row.className = 'item';
    const name = document.createElement('span');
    name.textContent = p;
    const btn = document.createElement('button');
    btn.className = 'small danger';
    btn.textContent = '移除';
    btn.addEventListener('click', () => guard(async () => { renderCustom(await cli(['custom-remove', p])); await loadWhitelist(); }));
    row.appendChild(name);
    row.appendChild(btn);
    box.appendChild(row);
  }
}

async function addCustom(p) {
  const pkg = String(p || '').trim();
  if (!pkg) throw new Error('請輸入套件名稱');
  renderCustom(await cli(['custom-add', pkg]));
  $('pkg').value = '';
  await loadWhitelist();
}

async function loadLog() {
  const lines = await cli(['log-tail', '50']);
  $('log').textContent = lines.length ? lines.join('\n') : '（沒有日誌）';
}

function showExport(msg) { $('export-result').textContent = msg; }

async function exportLog() {
  const d = await apiCall('log-export');
  const path = (d && typeof d.path === 'string') ? d.path : '';
  showExport(path ? ('已匯出，儲存路徑：' + path) : '已匯出，但未取得儲存路徑。');
}

async function copyText(text) {
  try {
    if (navigator.clipboard && typeof navigator.clipboard.writeText === 'function') {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch (_) { /* fall through to the legacy path */ }
  try {
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.setAttribute('readonly', '');
    ta.style.position = 'fixed';
    ta.style.top = '-1000px';
    ta.style.opacity = '0';
    document.body.appendChild(ta);
    ta.select();
    ta.setSelectionRange(0, ta.value.length);
    const ok = document.execCommand('copy');
    document.body.removeChild(ta);
    return ok;
  } catch (_) {
    return false;
  }
}

async function shareLog() {
  let text = '';
  const d = await apiCall('log-text', ['500']);
  if (d && typeof d.text === 'string' && !d.empty) text = d.text;
  if (!text) {
    const lines = await cli(['log-tail', '200']);
    text = (lines && lines.length) ? lines.join('\n') : '（沒有日誌）';
  }
  if (typeof navigator.share === 'function') {
    try {
      await navigator.share({ title: 'RootGuard Pro 日誌', text: text });
      showExport('已開啟系統分享面板。');
      return;
    } catch (e) {
      if (e && e.name === 'AbortError') {
        showExport('已取消分享。');
        return;
      }
      // No share target / unsupported payload: use the clipboard instead.
    }
  }
  const copied = await copyText(text);
  showExport(copied ? '已複製日誌到剪貼簿。' : '此環境不支援分享與剪貼簿，請改用「匯出至 Download」。');
}

$('btn-status').addEventListener('click', () => guard(loadStatus));
$('btn-mode').addEventListener('click', () => guard(saveMode));
$('mode').addEventListener('change', resetModeConfirm);
$('btn-scan').addEventListener('click', () => guard(doScan));
$('btn-wl').addEventListener('click', () => guard(loadWhitelist));
$('btn-add').addEventListener('click', () => guard(() => addCustom($('pkg').value)));
for (const b of document.querySelectorAll('button.quick')) {
  b.addEventListener('click', () => guard(() => addCustom(b.dataset.pkg)));
}
$('btn-log').addEventListener('click', () => guard(loadLog));
$('btn-export').addEventListener('click', () => guard(exportLog));
$('btn-share').addEventListener('click', () => guard(shareLog));
$('btn-clear').addEventListener('click', () => guard(async () => { await cli(['log-clear']); await loadLog(); }));

guard(async () => { await loadStatus(); await loadWhitelist(); });
