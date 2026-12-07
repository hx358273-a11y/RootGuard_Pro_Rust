'use strict';

const RG = '/data/adb/modules/rootguard_pro/bin/rootguardd';
const GITHUB_AUTHOR = 'https://github.com/hx358273-a11y/RootGuard_Pro_Rust';
const GITHUB_GLASS = 'https://github.com/Kyant0/AndroidLiquidGlass';
const $ = (id) => document.getElementById(id);
const PAGES = 4;
const GLASS_KEY = 'rg.glass';
const VIBE_KEY = 'rg.vibe';

let seq = 0;
let currentMode = 'monitor';
let pendingMode = 'monitor';
let modeArmed = false;
let busy = false;
let page = 0;
let loadedProcs = false;
let CURRENT_VERSION = '0.0.0';
let latestReleaseUrl = 'https://github.com/hx358273-a11y/RootGuard_Pro_Rust/releases/latest';
let wlState = { complete: false, managerPackages: [], managers: [] };

const track = $('track');
const viewport = $('viewport');
const tabs = Array.from(document.querySelectorAll('.tab'));
const panels = Array.from(document.querySelectorAll('.page'));
const modeCards = Array.from(document.querySelectorAll('.mode-card'));

/* ------------------------------------------------------------- utilities --- */

function storeGet(key, fallback) {
  try {
    const v = localStorage.getItem(key);
    return v === null ? fallback : v;
  } catch (_) {
    return fallback;
  }
}

function storeSet(key, value) {
  try { localStorage.setItem(key, value); } catch (_) { /* private mode */ }
}

function haptic(ms) {
  const t = $('vibrate-toggle');
  if (t && !t.checked) return;
  try {
    if (navigator.vibrate) navigator.vibrate(ms);
  } catch (_) { /* ignore */ }
}

let toastTimer = 0;
function toast(msg) {
  const t = $('toast');
  if (!t) return;
  t.textContent = msg;
  t.classList.add('show');
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => t.classList.remove('show'), 2600);
}

function showError(e) {
  const box = $('error');
  const msg = e ? String(e.message || e) : '';
  if (!box) return;
  box.textContent = msg;
  box.classList.toggle('show', !!msg);
}

function clear(el) {
  while (el.firstChild) el.removeChild(el.firstChild);
}

function tag(text, cls) {
  const s = document.createElement('span');
  s.className = 'tag ' + cls;
  s.textContent = text;
  return s;
}

function chip(text, cls) {
  const s = document.createElement('span');
  s.className = 'chip' + (cls ? ' ' + cls : '');
  s.textContent = text;
  return s;
}

function fmtMs(us) {
  return us >= 1000 ? (us / 1000).toFixed(2) + ' ms' : us + ' µs';
}

function kindTag(kind) {
  const map = {
    candidate: [tr('未授權'), 'candidate'],
    authorized: [tr('已授權'), 'authorized'],
    manager: [tr('管理器'), 'manager'],
    system: [tr('系統'), 'system'],
    unattributed: [tr('未歸屬'), 'unattributed'],
    exempt: [tr('豁免'), 'manager']
  };
  const m = map[kind] || [kind || tr('未知'), 'system'];
  return tag(m[0], m[1]);
}

/* ------------------------------------------------------------------- CLI --- */

// Only [A-Za-z0-9_.-] tokens are ever placed into the command line.
function cli(args) {
  for (const a of args) {
    if (!/^[A-Za-z0-9_.-]+$/.test(a)) return Promise.reject(new Error(tr('非法參數：{arg}', { arg: a })));
  }
  if (typeof ksu === 'undefined' || typeof ksu.exec !== 'function') {
    return Promise.reject(new Error(tr('請從 KernelSU / APatch 管理器開啟此模組的 WebUI（此版本尚未提供外部瀏覽器模式）。')));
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
        if (j.ok) finish(resolve, j.data);
        else finish(reject, new Error(j.error || tr('未知錯誤')));
      } catch (e) {
        finish(reject, new Error(tr('無法解析輸出：{text}', { text: String(text).slice(0, 200) })));
      }
    };
    const timer = setTimeout(() => finish(reject, new Error(tr('逾時（30 秒）'))), 30000);
    window[cb] = (errno, stdout, stderr) => {
      if (errno) finish(reject, new Error(String(stderr || tr('指令失敗 ({code})', { code: errno }))));
      else parse(stdout);
    };
    try {
      const r = ksu.exec(cmd, '{}', cb);
      if (typeof r === 'string') parse(r); // old synchronous API
    } catch (e) {
      finish(reject, e);
    }
  });
}

function apiCall(cmd, args) {
  return cli([cmd].concat(args || []));
}

async function guard(fn) {
  try {
    showError(null);
    await fn();
  } catch (e) {
    showError(e);
  }
}

/* ------------------------------------------------------------- navigation --- */

function goPage(index, instant) {
  page = Math.max(0, Math.min(PAGES - 1, index));
  track.style.transition = instant ? 'none' : '';
  track.style.transform = 'translate3d(' + (-25 * page) + '%, 0, 0)';
  if (instant) {
    // Force the transition reset after the first paint.
    requestAnimationFrame(() => { track.style.transition = ''; });
  }
  tabs.forEach((b, i) => {
    const on = i === page;
    b.classList.toggle('active', on);
    b.setAttribute('aria-selected', String(on));
  });
  panels.forEach((p, i) => p.setAttribute('aria-hidden', String(i !== page)));
  const pill = $('pill');
  if (pill) pill.style.left = 'calc(' + (page * 25) + '% + 4px)';
  if (page === 1 && !loadedProcs) {
    loadedProcs = true;
    guard(loadProcs);
  }
}

function bindNavigation() {
  tabs.forEach((b) => b.addEventListener('click', () => {
    const i = Number(b.dataset.page);
    if (i !== page) {
      goPage(i);
      haptic(8);
    }
  }));

  let drag = null;
  let suppressClick = false;

  viewport.addEventListener('pointerdown', (e) => {
    if (e.pointerType === 'mouse' && e.button !== 0) return;
    if (e.target.closest('input, textarea, select')) return;
    drag = { id: e.pointerId, x: e.clientX, y: e.clientY, dx: 0, active: false };
  });

  viewport.addEventListener('pointermove', (e) => {
    if (!drag || e.pointerId !== drag.id) return;
    const dx = e.clientX - drag.x;
    const dy = e.clientY - drag.y;
    if (!drag.active) {
      if (Math.abs(dx) < 10) return;
      if (Math.abs(dx) < Math.abs(dy) * 1.15) { drag = null; return; }
      drag.active = true;
      suppressClick = true;
      try { viewport.setPointerCapture(e.pointerId); } catch (_) { /* ignore */ }
      track.style.transition = 'none';
    }
    let d = dx;
    if ((page === 0 && d > 0) || (page === PAGES - 1 && d < 0)) d *= 0.35;
    drag.dx = d;
    track.style.transform = 'translate3d(calc(' + (-25 * page) + '% + ' + d + 'px), 0, 0)';
  });

  function endDrag() {
    if (!drag) return;
    const dx = drag.dx;
    const wasActive = drag.active;
    drag = null;
    track.style.transition = '';
    if (!wasActive) return;
    setTimeout(() => { suppressClick = false; }, 60);
    if (dx <= -56 && page < PAGES - 1) goPage(page + 1);
    else if (dx >= 56 && page > 0) goPage(page - 1);
    else goPage(page);
    haptic(8);
  }

  viewport.addEventListener('pointerup', endDrag);
  viewport.addEventListener('pointercancel', () => {
    if (!drag) return;
    drag = null;
    track.style.transition = '';
    goPage(page);
  });

  // A swipe must never turn into a click on a card/button underneath.
  viewport.addEventListener('click', (e) => {
    if (!suppressClick) return;
    e.preventDefault();
    e.stopPropagation();
    suppressClick = false;
  }, true);

  // ---------------------------------------------------- draggable capsule ---
  // The liquid-glass capsule can be dragged across the four tabs; it follows
  // the finger, tickles the nearest tab and snaps to it on release. This is
  // the WebView equivalent of LiquidBottomTabs' damped drag.
  const navEl = $('nav');
  const navPill = $('pill');
  let barDrag = null;
  let barMoved = false;

  const restLeft = (i) => 'calc(' + i * 25 + '% + 4px)';
  const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));

  navEl.addEventListener('pointerdown', (e) => {
    if (e.pointerType === 'mouse' && e.button !== 0) return;
    barDrag = { id: e.pointerId, x: e.clientX, page, dx: 0, moved: false, near: page };
    barMoved = false;
  });

  navEl.addEventListener('pointermove', (e) => {
    if (!barDrag || e.pointerId !== barDrag.id) return;
    const raw = e.clientX - barDrag.x;
    if (!barDrag.moved) {
      if (Math.abs(raw) < 6) return;
      barDrag.moved = true;
      barMoved = true;
      navEl.classList.add('dragging');
      try { navEl.setPointerCapture(e.pointerId); } catch (_) { /* ignore */ }
    }
    const r = navEl.getBoundingClientRect();
    const tabW = r.width / 4;
    const base = barDrag.page * tabW + 4;
    const left = clamp(base + raw, 4, r.width - tabW + 4);
    barDrag.dx = left - base;
    navPill.style.left = left + 'px';

    const near = clamp(Math.round((left - 4) / tabW), 0, 3);
    if (near !== barDrag.near) {
      barDrag.near = near;
      tabs.forEach((t, i) => t.classList.toggle('near', i === near));
      haptic(4);
    }

    // The page under the bar peeks a few pixels in the drag direction.
    const peek = clamp(barDrag.dx * 0.055, -16, 16);
    track.style.transition = 'none';
    track.style.transform = 'translate3d(calc(' + (-25 * barDrag.page) + '% + ' + peek + 'px), 0, 0)';
  });

  function endBarDrag() {
    if (!barDrag) return;
    const d = barDrag;
    barDrag = null;
    navEl.classList.remove('dragging');
    tabs.forEach((t) => t.classList.remove('near'));

    if (!d.moved) {
      navPill.style.left = restLeft(page);
      return;
    }

    const r = navEl.getBoundingClientRect();
    const tabW = r.width / 4;
    const base = d.page * tabW + 4;
    const finalLeft = clamp(base + d.dx, 4, r.width - tabW + 4);
    const target = clamp(Math.round((finalLeft - 4) / tabW), 0, 3);

    track.style.transition = '';
    navPill.style.left = restLeft(target);
    goPage(target);
    haptic(10);
    setTimeout(() => { barMoved = false; }, 80);
  }

  navEl.addEventListener('pointerup', endBarDrag);
  // Fallback for the rare case where pointer capture is unavailable.
  window.addEventListener('pointerup', endBarDrag);
  navEl.addEventListener('pointercancel', () => {
    if (!barDrag) return;
    barDrag = null;
    navEl.classList.remove('dragging');
    tabs.forEach((t) => t.classList.remove('near'));
    navPill.style.left = restLeft(page);
    track.style.transition = '';
    goPage(page);
  });

  // A drag that started on a tab must not also trigger that tab's click.
  navEl.addEventListener('click', (e) => {
    if (!barMoved) return;
    e.preventDefault();
    e.stopPropagation();
    barMoved = false;
  }, true);

  // Moving specular light inside the glass bar.
  const trackLight = (e) => {
    const r = navEl.getBoundingClientRect();
    navEl.style.setProperty('--gx', (((e.clientX - r.left) / r.width) * 100).toFixed(1) + '%');
    navEl.style.setProperty('--gy', (((e.clientY - r.top) / r.height) * 100).toFixed(1) + '%');
  };
  navEl.addEventListener('pointerdown', trackLight);
  navEl.addEventListener('pointermove', (e) => {
    if (e.pointerType !== 'mouse' || e.buttons) trackLight(e);
  });
}

/* ------------------------------------------------------------------ mode --- */

function renderMode() {
  const changing = pendingMode !== currentMode;
  modeCards.forEach((c) => {
    const sel = c.dataset.mode === pendingMode;
    c.classList.toggle('selected', sel);
    c.setAttribute('aria-checked', String(sel));
  });

  const badge = $('mode-current');
  badge.textContent = currentMode;
  badge.classList.toggle('bad', currentMode === 'uninstall');

  $('mode-banner').textContent = currentMode === 'uninstall'
    ? tr('Uninstall 模式：已確認未授權的單一套件會被凍結、擊殺、拔除權限並卸載。')
    : tr('Monitor 模式：只記錄事件，不凍結、不擊殺、不變更權限、不移除任何應用。');

  const btn = $('btn-apply');
  btn.disabled = !changing || busy;
  btn.textContent = !changing ? tr('目前模式') : (modeArmed ? tr('再按一次確認') : tr('確定套用'));
  const danger = changing && pendingMode === 'uninstall';
  btn.classList.toggle('primary', !changing || pendingMode === 'monitor');
  btn.classList.toggle('danger', danger);
  btn.classList.toggle('block', true);

  const risky = changing && pendingMode === 'uninstall';
  const warn = $('mode-warn');
  warn.hidden = !risky;
  if (risky) {
    warn.textContent = modeArmed
      ? tr('最後確認：啟用 uninstall 後，被判定未授權的 Root 應用會被直接卸載，資料無法復原。確定要啟用嗎？')
      : tr('提醒：uninstall 會真的卸載套件（pm uninstall --user 0）。請先確認「白名單完整」，並在備用機測試。');
  }
}

function showMode(mode) {
  currentMode = mode;
  pendingMode = mode;
  modeArmed = false;
  renderMode();
}

async function applyMode() {
  if (busy || pendingMode === currentMode) return;
  if (pendingMode === 'uninstall' && !modeArmed) {
    modeArmed = true;
    renderMode();
    haptic([12, 40, 12]);
    return;
  }
  busy = true;
  renderMode();
  try {
    const c = await cli(['config-set', 'mode', pendingMode]);
    showMode(c.mode);
    toast(tr('已切換為 {mode}', { mode: c.mode }));
    haptic([10, 30, 10]);
    await loadStatus();
    await loadWhitelist();
  } finally {
    busy = false;
    renderMode();
  }
}

/* ---------------------------------------------------------------- status --- */

async function loadStatus() {
  const d = await cli(['status']);
  CURRENT_VERSION = d.version;
  applyLanguage(d.config.lang);
  $('version-line').textContent = 'v' + d.version + ' · Rust';
  $('about-version').textContent = 'v' + d.version;
  $('update-current').textContent = 'v' + d.version;
  $('about-mode').textContent = d.config.mode;
  $('stat-run').textContent = d.running ? tr('執行中') : tr('未執行');
  $('stat-run').classList.toggle('ok', !!d.running);
  $('stat-run').classList.toggle('bad', !d.running);
  $('run-dot').classList.toggle('on', !!d.running);
  $('run-dot').title = d.running
    ? tr('rootguardd 執行中 · pid {pid}', { pid: d.pid })
    : tr('rootguardd 未執行');
  showMode(d.config.mode);
}

/* ------------------------------------------------------------- whitelist --- */

function managerLabel(m) {
  const bits = [m.brand || m.name];
  if (m.package) bits.push(m.package);
  bits.push(m.status);
  return bits.join(' · ');
}

async function loadWhitelist() {
  const d = await cli(['whitelist']);
  const s = d.summary;
  wlState = {
    complete: !!s.complete,
    managerPackages: s.manager_packages || [],
    managers: s.managers || []
  };

  $('stat-wl').textContent = s.complete ? tr('完整') : tr('不完整');
  $('stat-wl').classList.toggle('ok', !!s.complete);
  $('stat-wl').classList.toggle('bad', !s.complete);
  $('about-wl').textContent = s.complete ? tr('完整') : tr('不完整（fail-open）');

  const brands = [];
  for (const m of wlState.managers) {
    if (m.package && brands.indexOf(m.brand || m.name) < 0) brands.push(m.brand || m.name);
  }
  $('stat-mgr').textContent = brands.length
    ? brands.join(' / ')
    : (wlState.managerPackages.length ? tr('已偵測 {n} 個管理器', { n: wlState.managerPackages.length }) : tr('未偵測'));
  $('stat-mgr').title = wlState.managerPackages.join('\n');

  // Whitelist card
  $('wl-summary').textContent = wlState.managers.length
    ? wlState.managers.map(managerLabel).join('\n')
    : tr('沒有讀到管理器授權名單。');

  const chips = $('wl-chips');
  clear(chips);
  chips.appendChild(chip(tr('授權 UID：{n}', { n: s.allowed_uids }), 'ok'));
  chips.appendChild(chip(tr('已安裝 UID：{n}', { n: s.installed_uids })));
  chips.appendChild(chip(s.complete ? tr('白名單完整') : tr('白名單不完整'), s.complete ? 'ok' : 'bad'));

  const box = $('wl-list');
  clear(box);
  for (const a of d.allowed) {
    box.appendChild(itemRow(
      (a.packages.join(', ') || tr('(未安裝)')) + '  uid=' + a.uid,
      a.sources,
      null
    ));
  }
  for (const e of d.exempt_uids) {
    box.appendChild(itemRow(
      (e.packages.join(', ') || tr('(未安裝)')) + '  uid=' + e.uid,
      [tr('豁免')],
      null
    ));
  }
  if (!d.allowed.length && !d.exempt_uids.length) {
    box.appendChild(emptyRow(tr('目前沒有授權或豁免的 UID。')));
  }
  renderCustom(d.custom);
}

function itemRow(text, tags, right) {
  const row = document.createElement('div');
  row.className = 'item';
  const grow = document.createElement('div');
  grow.className = 'grow';
  const line = document.createElement('div');
  line.className = 'line';
  for (const t of tags || []) {
    const cls = t === 'custom' ? 'custom' : (t === tr('豁免') ? 'manager' : t);
    line.appendChild(tag(t, cls));
  }
  grow.appendChild(line);
  const p = document.createElement('div');
  p.className = 'meta';
  p.textContent = text;
  grow.appendChild(p);
  row.appendChild(grow);
  if (right) row.appendChild(right);
  return row;
}

function emptyRow(text) {
  const row = document.createElement('div');
  row.className = 'item';
  const grow = document.createElement('div');
  grow.className = 'grow';
  const p = document.createElement('div');
  p.className = 'meta';
  p.textContent = text;
  grow.appendChild(p);
  row.appendChild(grow);
  return row;
}

function renderCustom(list) {
  const box = $('custom-list');
  clear(box);
  for (const p of list) {
    const row = document.createElement('div');
    row.className = 'item';
    const name = document.createElement('div');
    name.className = 'grow';
    const line = document.createElement('div');
    line.className = 'line';
    line.appendChild(tag(tr('自訂'), 'custom'));
    line.appendChild(document.createTextNode(p));
    name.appendChild(line);
    const btn = document.createElement('button');
    btn.className = 'btn ghost small danger-text';
    btn.textContent = tr('移除');
    btn.addEventListener('click', () => guard(async () => {
      renderCustom(await cli(['custom-remove', p]));
      await loadWhitelist();
    }));
    row.appendChild(name);
    row.appendChild(btn);
    box.appendChild(row);
  }
  if (!list.length) box.appendChild(emptyRow(tr('尚未加入自訂白名單。')));
}

async function addCustom(p) {
  const pkg = String(p || '').trim();
  if (!pkg) throw new Error(tr('請輸入套件名稱'));
  renderCustom(await cli(['custom-add', pkg]));
  $('pkg').value = '';
  await loadWhitelist();
  toast(tr('已加入自訂白名單：{pkg}', { pkg }));
}

/* ------------------------------------------------------------------ procs --- */

async function loadProcs() {
  $('proc-summary').textContent = tr('讀取中…');
  const d = await cli(['root-procs']);
  const list = d.processes || [];
  $('proc-summary').textContent = tr('UID 0 進程：{n} 個 · 白名單{state}', {
    n: list.length,
    state: d.whitelist_complete ? tr('完整') : tr('不完整')
  });

  const chips = $('proc-chips');
  clear(chips);
  const counts = { candidate: 0, authorized: 0, manager: 0, system: 0, unattributed: 0 };
  for (const p of list) counts[p.kind] = (counts[p.kind] || 0) + 1;
  if (counts.candidate) chips.appendChild(chip(tr('未授權 {n}', { n: counts.candidate }), 'bad'));
  if (counts.authorized) chips.appendChild(chip(tr('已授權 {n}', { n: counts.authorized }), 'ok'));
  if (counts.manager) chips.appendChild(chip(tr('管理器 {n}', { n: counts.manager })));
  if (counts.system) chips.appendChild(chip(tr('系統 {n}', { n: counts.system })));
  if (counts.unattributed) chips.appendChild(chip(tr('未歸屬 {n}', { n: counts.unattributed }), 'warn'));

  const box = $('proc-list');
  clear(box);
  for (const p of list) box.appendChild(procRow(p));
  if (!list.length) box.appendChild(emptyRow(tr('目前沒有 UID 0 的進程。')));
}

function procRow(p) {
  const row = document.createElement('div');
  row.className = 'item';

  const grow = document.createElement('div');
  grow.className = 'grow';

  const line = document.createElement('div');
  line.className = 'line';
  const name = document.createElement('span');
  name.style.fontWeight = '650';
  name.textContent = p.name || ('pid ' + p.pid);
  line.appendChild(name);
  line.appendChild(kindTag(p.kind));
  grow.appendChild(line);

  const meta = document.createElement('div');
  meta.className = 'meta';
  meta.textContent = p.app_uid
    ? tr('pid {pid} · ppid {ppid} · root(uid 0) · app uid {uid}', {
        pid: p.pid, ppid: p.ppid, uid: p.app_uid
      })
    : tr('pid {pid} · ppid {ppid} · root(uid 0) · app uid 未歸屬', {
        pid: p.pid, ppid: p.ppid
      });
  grow.appendChild(meta);

  const pkg = document.createElement('div');
  pkg.className = 'meta';
  pkg.textContent = p.packages && p.packages.length
    ? tr('套件：{pkgs}', { pkgs: p.packages.join(', ') })
    : tr('套件：—');
  grow.appendChild(pkg);

  const cmd = document.createElement('div');
  cmd.className = 'cmd';
  cmd.textContent = p.cmdline || '';
  grow.appendChild(cmd);

  row.appendChild(grow);
  return row;
}

/* ------------------------------------------------------------------- scan --- */

async function doScan() {
  const d = await cli(['scan']);
  $('scan-time').textContent = fmtMs(d.elapsed_us);
  $('scan-summary').textContent = tr('已掃描 {n} 個進程 · {counts}', {
    n: d.scanned,
    counts: JSON.stringify(d.counts)
  });

  const chips = $('scan-chips');
  clear(chips);
  chips.appendChild(chip(d.whitelist.complete ? tr('白名單完整') : tr('白名單不完整'), d.whitelist.complete ? 'ok' : 'bad'));
  if (d.counts.candidates) chips.appendChild(chip(tr('未授權 {n}', { n: d.counts.candidates }), 'bad'));
  if (d.counts.authorized) chips.appendChild(chip(tr('已授權 {n}', { n: d.counts.authorized }), 'ok'));
  if (d.counts.exempt) chips.appendChild(chip(tr('豁免 {n}', { n: d.counts.exempt })));
  if (d.counts.unattributed) chips.appendChild(chip(tr('未歸屬 {n}', { n: d.counts.unattributed }), 'warn'));

  const box = $('findings');
  clear(box);
  for (const f of d.findings) {
    const row = document.createElement('div');
    row.className = 'item';
    const grow = document.createElement('div');
    grow.className = 'grow';

    const line = document.createElement('div');
    line.className = 'line';
    line.appendChild(tag(f.kind === 'unauthorized_root' ? tr('未授權') : tr('未驗證'), 'candidate'));
    const nm = document.createElement('span');
    nm.style.fontWeight = '650';
    nm.textContent = f.name || ('pid ' + f.pid);
    line.appendChild(nm);
    grow.appendChild(line);

    const meta = document.createElement('div');
    meta.className = 'meta';
    meta.textContent = (f.packages.join(', ') || ('uid ' + f.uid)) + ' · pid ' + f.pid;
    grow.appendChild(meta);

    const cmd = document.createElement('div');
    cmd.className = 'cmd';
    cmd.textContent = f.cmdline || '';
    grow.appendChild(cmd);
    row.appendChild(grow);

    if (f.packages.length) {
      const pkg = f.packages[0];
      const add = document.createElement('button');
      add.className = 'btn ghost small';
      add.textContent = tr('加入白名單');
      let armed = false;
      add.addEventListener('click', () => {
        if (!armed) {
          armed = true;
          add.textContent = tr('再按一次確認');
          haptic(10);
          return;
        }
        guard(async () => {
          await cli(['custom-add', pkg]);
          await doScan();
          await loadWhitelist();
          toast(tr('已加入白名單：{pkg}', { pkg }));
        });
      });
      row.appendChild(add);
    }
    box.appendChild(row);
  }
  if (!d.findings.length) box.appendChild(emptyRow(tr('沒有發現未授權的 Root 進程。')));
  haptic(12);
}

/* ------------------------------------------------------------------- logs --- */

async function loadLog() {
  const lines = await cli(['log-tail', '50']);
  $('log').textContent = lines.length ? lines.join('\n') : tr('（沒有日誌）');
}

async function exportLog() {
  const d = await apiCall('log-export');
  const path = (d && typeof d.path === 'string') ? d.path : '';
  $('export-result').textContent = path
    ? tr('已匯出，儲存路徑：{path}', { path })
    : tr('已匯出，但未取得儲存路徑。');
  toast(path ? tr('日誌已匯出至 Download') : tr('日誌已匯出'));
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
    text = (lines && lines.length) ? lines.join('\n') : tr('（沒有日誌）');
  }
  if (typeof navigator.share === 'function') {
    try {
      await navigator.share({ title: tr('RootGuard Pro 日誌'), text: text });
      $('export-result').textContent = tr('已開啟系統分享面板。');
      return;
    } catch (e) {
      if (e && e.name === 'AbortError') {
        $('export-result').textContent = tr('已取消分享。');
        return;
      }
      // No share target / unsupported payload: use the clipboard instead.
    }
  }
  const copied = await copyText(text);
  $('export-result').textContent = copied
    ? tr('已複製日誌到剪貼簿。')
    : tr('此環境不支援分享與剪貼簿，請改用「匯出至 Download」。');
  toast(copied ? tr('已複製日誌') : tr('無法開啟分享'));
}

/* --------------------------------------------------------------- settings --- */

function applyGlass(on) {
  document.body.classList.toggle('glass-off', !on);
  document.body.classList.toggle('glass-on', on);
  const t = $('glass-toggle');
  if (t) t.checked = on;
  storeSet(GLASS_KEY, on ? '1' : '0');
}

function initSettings() {
  applyGlass(storeGet(GLASS_KEY, '1') === '1');
  $('vibrate-toggle').checked = storeGet(VIBE_KEY, '1') === '1';

  $('glass-toggle').addEventListener('change', (e) => {
    applyGlass(e.target.checked);
    haptic(8);
    toast(e.target.checked ? tr('已啟用液態玻璃底欄') : tr('已關閉液態玻璃底欄'));
  });
  $('vibrate-toggle').addEventListener('change', (e) => {
    storeSet(VIBE_KEY, e.target.checked ? '1' : '0');
    if (e.target.checked) haptic(15);
  });

  $('lang-select').addEventListener('change', (e) => guard(async () => {
    const value = e.target.value;
    try {
      await cli(['config-set', 'lang', value]);
      storeSet('rg.lang', value);
      location.reload();
    } catch (err) {
      e.target.value = LANG;
      throw err;
    }
  }));

  $('btn-update').addEventListener('click', () => guard(() => checkUpdate(true)));
  $('btn-release').addEventListener('click', () => openExternal(latestReleaseUrl));

  for (const [id, url] of [['author-github', GITHUB_AUTHOR], ['glass-github', GITHUB_GLASS]]) {
    const a = $(id);
    if (!a) continue;
    a.addEventListener('click', (e) => {
      e.preventDefault();
      openExternal(url);
    });
  }
}

function openExternal(url) {
  if (typeof ksu !== 'undefined' && typeof ksu.exec === 'function') {
    try {
      const cb = '__rgopen' + (++seq);
      window[cb] = () => { delete window[cb]; };
      ksu.exec('/system/bin/am start -a android.intent.action.VIEW -d "' + url + '"', '{}', cb);
      return;
    } catch (_) { /* fall through */ }
  }
  try { window.open(url, '_blank', 'noopener'); } catch (_) { toast(tr('無法開啟連結')); }
}

/* ---------------------------------------------------------------- update --- */

const UPDATE_API = 'https://api.github.com/repos/hx358273-a11y/RootGuard_Pro_Rust/releases/latest';
const UPDATE_PAGE = 'https://github.com/hx358273-a11y/RootGuard_Pro_Rust/releases/latest';
const UPDATE_KEY = 'rg.update';

function cmpVer(a, b) {
  const pa = String(a).replace(/^v/i, '').split('.').map((x) => parseInt(x, 10) || 0);
  const pb = String(b).replace(/^v/i, '').split('.').map((x) => parseInt(x, 10) || 0);
  const n = Math.max(pa.length, pb.length);
  for (let i = 0; i < n; i++) {
    const d = (pa[i] || 0) - (pb[i] || 0);
    if (d !== 0) return d;
  }
  return 0;
}

function showUpdate(tag, url) {
  latestReleaseUrl = url || UPDATE_PAGE;
  const latest = String(tag || '').replace(/^v/i, '');
  const newer = cmpVer(latest, CURRENT_VERSION) > 0;
  $('update-state').textContent = newer
    ? tr('發現新版本 {v}', { v: 'v' + latest })
    : tr('已是最新版本（{v}）', { v: 'v' + CURRENT_VERSION });
  $('btn-release').hidden = !newer;
  const settingsTab = document.querySelector('.tab[data-page="3"]');
  if (settingsTab) settingsTab.classList.toggle('has-update', newer);
}

async function checkUpdate(manual) {
  if (!manual) {
    try {
      const cached = JSON.parse(storeGet(UPDATE_KEY, 'null') || 'null');
      if (cached && cached.tag && Date.now() - cached.ts < 6 * 3600 * 1000) {
        showUpdate(cached.tag, cached.url);
        return;
      }
    } catch (_) { /* ignore broken cache */ }
  }
  $('update-state').textContent = tr('檢查中…');
  $('btn-release').hidden = true;
  try {
    const res = await fetch(UPDATE_API, {
      cache: 'no-store',
      headers: { Accept: 'application/vnd.github+json' }
    });
    if (!res.ok) throw new Error('HTTP ' + res.status);
    const j = await res.json();
    const tag = String(j.tag_name || j.name || '').replace(/^v/i, '');
    if (!tag) throw new Error('no tag');
    const url = j.html_url || UPDATE_PAGE;
    storeSet(UPDATE_KEY, JSON.stringify({ ts: Date.now(), tag, url }));
    showUpdate(tag, url);
  } catch (e) {
    $('update-state').textContent = tr('無法檢查更新（{err}）', {
      err: String((e && e.message) || e).slice(0, 80)
    });
    $('btn-release').hidden = true;
  }
}

/* ------------------------------------------------------------------- bind --- */

function bindActions() {
  modeCards.forEach((c) => {
    const choose = () => {
      if (busy) return;
      pendingMode = c.dataset.mode;
      modeArmed = false;
      renderMode();
      haptic(6);
    };
    c.addEventListener('click', choose);
    c.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        choose();
      }
    });
  });

  $('btn-apply').addEventListener('click', () => guard(applyMode));
  $('btn-refresh-procs').addEventListener('click', () => guard(loadProcs));
  $('btn-scan').addEventListener('click', () => guard(doScan));
  $('btn-wl').addEventListener('click', () => guard(loadWhitelist));
  $('btn-add').addEventListener('click', () => guard(() => addCustom($('pkg').value)));
  $('pkg').addEventListener('keydown', (e) => {
    if (e.key === 'Enter') guard(() => addCustom($('pkg').value));
  });
  for (const b of document.querySelectorAll('button.quick')) {
    b.addEventListener('click', () => guard(() => addCustom(b.dataset.pkg)));
  }
  $('btn-log').addEventListener('click', () => guard(loadLog));
  $('btn-export').addEventListener('click', () => guard(exportLog));
  $('btn-share').addEventListener('click', () => guard(shareLog));
  $('btn-clear').addEventListener('click', () => guard(async () => {
    await cli(['log-clear']);
    await loadLog();
    $('export-result').textContent = tr('日誌已清空。');
    toast(tr('日誌已清空'));
  }));
}

async function init() {
  bindNavigation();
  bindActions();
  initSettings();
  renderMode();
  goPage(0, true);
  try {
    await loadStatus();
    await loadWhitelist();
    // Cached update state is shown immediately; a manual check bypasses it.
    checkUpdate(false).catch(() => {});
  } catch (e) {
    showError(e);
  } finally {
    document.body.classList.remove('booting');
  }
}

init();
