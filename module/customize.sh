#!/system/bin/sh
# Module installer hook (Magisk / KernelSU / APatch). $MODPATH, $ARCH are provided.
#
# Install-time language: the device locale is read with getprop and all
# installer text is printed in English, Traditional Chinese or Simplified
# Chinese. Anything that is not Traditional/Simplified Chinese falls back to
# English. The resolved value is written to config.json -> "lang" so the WebUI
# starts in the same language; it can be changed later in Settings.
#
# Install-time mode selection: for 15 seconds the volume keys choose the
# default operating mode written to /data/adb/rootguard/config.json.
#   KEY_VOLUMEUP   -> monitor   (record only)
#   KEY_VOLUMEDOWN -> uninstall (full enforcement; needs a second DOWN press)
# No key within 15 s -> monitor (fail-open default).
#
# The installer itself never enforces anything; it only writes settings.

# ------------------------------------------------------------- language ---
detect_lang() {
  LOC=$(getprop persist.sys.locale 2>/dev/null)
  [ -n "$LOC" ] || LOC=$(getprop ro.product.locale 2>/dev/null)
  if [ -z "$LOC" ]; then
    LOC="$(getprop ro.product.locale.language 2>/dev/null)-$(getprop ro.product.locale.region 2>/dev/null)"
  fi
  LOC=$(printf '%s' "$LOC" | tr 'A-Z' 'a-z')
  case "$LOC" in
    zh*hant*|zh*tw*|zh*hk*|zh*mo*|*_tw*|*-tw*|*_hk*|*-hk*) LANG_SEL=zh-TW ;;
    zh*) LANG_SEL=zh-CN ;;
    *) LANG_SEL=en ;;
  esac
}

t() {
  case "$LANG_SEL" in
    zh-TW)
      case "$1" in
        banner1) echo " RootGuard Pro (Rust) v2.1.6" ;;
        banner2) echo " monitor／uninstall 版本" ;;
        lang) echo "語言：繁體中文" ;;
        arm64) echo "! 僅支援 ARM64 裝置。" ;;
        missing) echo "! 找不到 bin/rootguardd（請使用 GitHub Actions 建置的 zip）。" ;;
        prompt1) echo ">>> 15 秒內按音量鍵選擇預設運作模式（逾時 = monitor）" ;;
        prompt2) echo "    音量上鍵：monitor（僅記錄，不終止、不變更權限、不移除套件）" ;;
        prompt3) echo "    音量下鍵：uninstall（完整防護：凍結、擊殺、移除管理員／無障礙／懸浮窗、卸載）" ;;
        prompt4) echo "    uninstall 具破壞性：10 秒內再按一次音量下鍵確認；按音量上鍵或逾時 = monitor" ;;
        up) echo "    -> 偵測到音量上鍵：monitor" ;;
        down) echo "    -> 音量下鍵：uninstall。10 秒內再按一次音量下鍵確認；" ;;
        down2) echo "       按音量上鍵或逾時 = monitor" ;;
        confirmed) echo "    -> 已確認：uninstall" ;;
        unconfirmed) echo "    -> 未確認：使用 monitor" ;;
        nokey) echo "    -> 未偵測到音量鍵，使用預設 monitor" ;;
        noget) echo "! getevent/timeout 不可用，維持預設 monitor" ;;
        cfgfail) echo "! 無法寫入 $CONF，將維持程式內的 fail-open 預設（monitor）。" ;;
        modeU1) echo "Mode: UNINSTALL（完整防護）" ;;
        modeU2) echo "未授權的 Root 應用會被凍結、擊殺、拔除 Device" ;;
        modeU3) echo "Admin／無障礙／懸浮窗，然後卸載。" ;;
        modeU4) echo "系統應用、共用 UID、Root 管理器與白名單內的" ;;
        modeU5) echo "套件永遠不會被處理；白名單不完整時一律放行。" ;;
        modeM1) echo "Mode: MONITOR。不會凍結、擊殺、停用或卸載任何應用。" ;;
        cfg) echo "設定：$CONF" ;;
        events) echo "事件：$CONF_DIR/events.jsonl" ;;
        killlog) echo "處置記錄：$CONF_DIR/killed.log" ;;
        webui) echo "WebUI：掃描 → 匯出至 Download／分享日誌" ;;
        wl1) echo "KernelSU allowlist v4 / APatch / Magisk 授權會自動讀取；" ;;
        wl2) echo "其他格式請用 custom_whitelist.txt（WebUI 或 CLI）。" ;;
        *) echo "" ;;
      esac
      ;;
    zh-CN)
      case "$1" in
        banner1) echo " RootGuard Pro (Rust) v2.1.6" ;;
        banner2) echo " monitor / uninstall 版本" ;;
        lang) echo "语言：简体中文" ;;
        arm64) echo "! 仅支持 ARM64 设备。" ;;
        missing) echo "! 找不到 bin/rootguardd（请使用 GitHub Actions 构建的 zip）。" ;;
        prompt1) echo ">>> 15 秒内按音量键选择默认运行模式（超时 = monitor）" ;;
        prompt2) echo "    音量上键：monitor（仅记录，不终止、不变更权限、不移除软件包）" ;;
        prompt3) echo "    音量下键：uninstall（完整防护：冻结、击杀、移除管理员／无障碍／悬浮窗、卸载）" ;;
        prompt4) echo "    uninstall 具有破坏性：10 秒内再按一次音量下键确认；按音量上键或超时 = monitor" ;;
        up) echo "    -> 检测到音量上键：monitor" ;;
        down) echo "    -> 音量下键：uninstall。10 秒内再按一次音量下键确认；" ;;
        down2) echo "       按音量上键或超时 = monitor" ;;
        confirmed) echo "    -> 已确认：uninstall" ;;
        unconfirmed) echo "    -> 未确认：使用 monitor" ;;
        nokey) echo "    -> 未检测到音量键，使用默认 monitor" ;;
        noget) echo "! getevent/timeout 不可用，保持默认 monitor" ;;
        cfgfail) echo "! 无法写入 $CONF，将保持程序内的 fail-open 默认（monitor）。" ;;
        modeU1) echo "Mode: UNINSTALL（完整防护）" ;;
        modeU2) echo "未授权的 Root 应用会被冻结、击杀、移除设备" ;;
        modeU3) echo "管理员／无障碍／悬浮窗，然后卸载。" ;;
        modeU4) echo "系统应用、共享 UID、Root 管理器与白名单内的" ;;
        modeU5) echo "软件包永远不会被处理；白名单不完整时一律放行。" ;;
        modeM1) echo "Mode: MONITOR。不会冻结、击杀、停用或卸载任何应用。" ;;
        cfg) echo "配置：$CONF" ;;
        events) echo "事件：$CONF_DIR/events.jsonl" ;;
        killlog) echo "处置记录：$CONF_DIR/killed.log" ;;
        webui) echo "WebUI：扫描 → 导出至 Download／分享日志" ;;
        wl1) echo "KernelSU allowlist v4 / APatch / Magisk 授权会自动读取；" ;;
        wl2) echo "其他格式请用 custom_whitelist.txt（WebUI 或 CLI）。" ;;
        *) echo "" ;;
      esac
      ;;
    *)
      case "$1" in
        banner1) echo " RootGuard Pro (Rust) v2.1.6" ;;
        banner2) echo " monitor / uninstall build" ;;
        lang) echo "Language: English" ;;
        arm64) echo "! ARM64 devices only." ;;
        missing) echo "! Missing bin/rootguardd (use the zip built by GitHub Actions)." ;;
        prompt1) echo ">>> Press a volume key within 15 seconds to choose the default mode (timeout = monitor)" ;;
        prompt2) echo "    Volume UP: monitor (record only; no kill, no permission change, no uninstall)" ;;
        prompt3) echo "    Volume DOWN: uninstall (freeze, kill, strip Device Admin / accessibility / overlay, uninstall)" ;;
        prompt4) echo "    uninstall is destructive: press volume DOWN again within 10 s; volume UP or timeout = monitor" ;;
        up) echo "    -> Volume UP detected: monitor" ;;
        down) echo "    -> Volume DOWN: uninstall. Press volume DOWN again within 10 seconds;" ;;
        down2) echo "       volume UP or timeout = monitor" ;;
        confirmed) echo "    -> Confirmed: uninstall" ;;
        unconfirmed) echo "    -> Not confirmed: monitor" ;;
        nokey) echo "    -> No volume key detected, using default monitor" ;;
        noget) echo "! getevent/timeout unavailable, keeping default monitor" ;;
        cfgfail) echo "! Cannot write $CONF; keeping the fail-open default (monitor)." ;;
        modeU1) echo "Mode: UNINSTALL (full enforcement)" ;;
        modeU2) echo "Unauthorized root apps are frozen, killed, stripped of" ;;
        modeU3) echo "Device Admin / accessibility / overlay, then uninstalled." ;;
        modeU4) echo "System apps, shared-UID packages, root managers and" ;;
        modeU5) echo "whitelisted packages are never touched; incomplete whitelist = fail-open." ;;
        modeM1) echo "Mode: MONITOR. Nothing is frozen, killed, disabled or uninstalled." ;;
        cfg) echo "Config: $CONF" ;;
        events) echo "Events: $CONF_DIR/events.jsonl" ;;
        killlog) echo "Enforcement log: $CONF_DIR/killed.log" ;;
        webui) echo "WebUI: Scan -> Export to Download / Share log" ;;
        wl1) echo "KernelSU allowlist v4 / APatch / Magisk grants are read" ;;
        wl2) echo "automatically. Other formats: use custom_whitelist.txt." ;;
        *) echo "" ;;
      esac
      ;;
  esac
}

detect_lang

# ---------------------------------------------------------------- banner ---
ui_print " "
ui_print "*******************************"
ui_print "$(t banner1)"
ui_print "$(t banner2)"
ui_print "*******************************"
ui_print "$(t lang)"

[ "$ARCH" = "arm64" ] || abort "$(t arm64)"
# Files are not executable yet at this point, so test existence, not -x.
[ -f "$MODPATH/bin/rootguardd" ] || abort "$(t missing)"

set_perm_recursive "$MODPATH" 0 0 0755 0644
set_perm "$MODPATH/bin/rootguardd" 0 0 0755
for f in customize.sh service.sh action.sh uninstall.sh; do
  [ -f "$MODPATH/$f" ] && set_perm "$MODPATH/$f" 0 0 0755
done

CONF_DIR=/data/adb/rootguard
CONF=$CONF_DIR/config.json
mkdir -p "$CONF_DIR" || abort "! Cannot create $CONF_DIR."
chmod 0700 "$CONF_DIR"

# ---------------------------------------------------------------- mode pick ---
# getevent -l prints e.g. "EV_KEY KEY_VOLUMEDOWN DOWN". "DOWN" is also part of
# "KEY_VOLUMEDOWN", so the patterns need a SECOND "DOWN" after the key name.
confirm_down() {
  T0=$(date +%s 2>/dev/null)
  [ -n "$T0" ] || return 1
  END=$((T0 + 10))
  while :; do
    L=$((END - $(date +%s)))
    [ "$L" -le 0 ] && return 1
    E=$(timeout "$L" getevent -qlc 1 2>/dev/null)
    case "$E" in
      *KEY_VOLUMEDOWN*DOWN*) return 0 ;;
      *KEY_VOLUMEUP*DOWN*) return 1 ;;
    esac
  done
}

MODE=monitor
CHOSEN=0
if command -v getevent >/dev/null 2>&1 && command -v timeout >/dev/null 2>&1; then
  ui_print " "
  ui_print "$(t prompt1)"
  ui_print "$(t prompt2)"
  ui_print "$(t prompt3)"
  ui_print "$(t prompt4)"

  NOW=$(date +%s 2>/dev/null)
  if [ -n "$NOW" ]; then
    DEADLINE=$((NOW + 15))
    while :; do
      LEFT=$((DEADLINE - $(date +%s)))
      [ "$LEFT" -le 0 ] && break
      EV=$(timeout "$LEFT" getevent -qlc 1 2>/dev/null)
      case "$EV" in
        *KEY_VOLUMEUP*DOWN*)
          MODE=monitor
          CHOSEN=1
          ui_print "$(t up)"
          break
          ;;
        *KEY_VOLUMEDOWN*DOWN*)
          CHOSEN=1
          ui_print "$(t down)"
          ui_print "$(t down2)"
          if confirm_down; then
            MODE=uninstall
            ui_print "$(t confirmed)"
          else
            MODE=monitor
            ui_print "$(t unconfirmed)"
          fi
          break
          ;;
      esac
    done
  fi

  [ "$CHOSEN" = "1" ] || ui_print "$(t nokey)"
else
  ui_print "$(t noget)"
fi

# ------------------------------------------------------------- write config ---
if [ ! -f "$CONF" ]; then
  printf '%s\n' '{"enabled":1,"mode":"'"$MODE"'","scan_interval":3,"grace_ms":1500,"extra_exempt":[],"lang":"'"$LANG_SEL"'"}' \
    > "$CONF"
  chmod 0600 "$CONF"
else
  # Keep every other key untouched.
  sed -i 's/"mode"[[:space:]]*:[[:space:]]*"[^"]*"/"mode":"'"$MODE"'"/' "$CONF" 2>/dev/null
  if grep -q '"lang"' "$CONF" 2>/dev/null; then
    sed -i 's/"lang"[[:space:]]*:[[:space:]]*"[^"]*"/"lang":"'"$LANG_SEL"'"/' "$CONF" 2>/dev/null
  else
    sed -i 's/}[[:space:]]*$/,"lang":"'"$LANG_SEL"'"}/' "$CONF" 2>/dev/null
  fi
fi
chmod 0600 "$CONF"

if ! grep -q '"mode"' "$CONF" 2>/dev/null; then
  ui_print "$(t cfgfail)"
fi
ACTUAL=$(sed -n 's/.*"mode"[[:space:]]*:[[:space:]]*"\([a-z]*\)".*/\1/p' "$CONF" 2>/dev/null | head -n 1)
[ -n "$ACTUAL" ] && MODE=$ACTUAL

if [ ! -f "$CONF_DIR/known_managers.txt" ]; then
  cat > "$CONF_DIR/known_managers.txt" <<'EOT'
# Extra root-manager packages to exempt: "<type> <package>"
# type = ksu | apatch | magisk. An entry only takes effect when that manager
# type is installed (ksu: /data/adb/ksu, apatch: /data/adb/ap, magisk: /data/adb/magisk*).
# Built-in detection: KernelSU / SukiSU from ksud, APatch / FolkPatch from apd / fpd.
# Add forks below, e.g.:
# ksu com.example.manager
EOT
  chmod 0600 "$CONF_DIR/known_managers.txt"
fi

ui_print " "
if [ "$MODE" = "uninstall" ]; then
  ui_print "$(t modeU1)"
  ui_print "$(t modeU2)"
  ui_print "$(t modeU3)"
  ui_print "$(t modeU4)"
  ui_print "$(t modeU5)"
else
  ui_print "$(t modeM1)"
fi
ui_print "$(t cfg)"
ui_print "$(t events)"
ui_print "$(t killlog)"
ui_print "$(t webui)"
ui_print "$(t wl1)"
ui_print "$(t wl2)"
