#!/system/bin/sh
# Module installer hook (Magisk / KernelSU / APatch). $MODPATH, $ARCH are provided.
#
# Install-time mode selection: for 15 seconds the volume keys choose the
# default operating mode written to /data/adb/rootguard/config.json.
#   KEY_VOLUMEUP   -> monitor   (record only: no kill, no permission change,
#                                no uninstall; the pre-existing behaviour)
#   KEY_VOLUMEDOWN -> uninstall (full enforcement: freeze, kill, strip Device
#                                Admin / accessibility / overlay, uninstall);
#                                needs a second volume-down press to confirm
# No key within 15 s -> monitor (fail-open default).
#
# The installer itself never enforces anything; it only writes the setting.
# Enforcement stays fail-open: an incomplete whitelist means nothing is
# touched (see README).

ui_print " "
ui_print "*******************************"
ui_print " RootGuard Pro (Rust) v2.1.5"
ui_print " monitor / uninstall build"
ui_print "*******************************"

[ "$ARCH" = "arm64" ] || abort "! ARM64 devices only."
# Files are not executable yet at this point, so test existence, not -x.
[ -f "$MODPATH/bin/rootguardd" ] || abort "! Missing bin/rootguardd (use the zip built by GitHub Actions)."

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
# getevent -l prints e.g. "EV_KEY KEY_VOLUMEDOWN DOWN" / "... UP". "DOWN" is also
# part of "KEY_VOLUMEDOWN", so the patterns below need a SECOND "DOWN" after the
# key name: only a real press matches, never the release event.
confirm_down() {
  # uninstall is destructive: require a second volume-down press within 10 s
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
  ui_print ">>> 15 秒內按音量鍵選擇預設運作模式（逾時 = monitor）"
  ui_print "    音量上鍵：monitor（僅記錄，不終止、不變更權限、不移除套件）"
  ui_print "    音量下鍵：uninstall（高風險：需再按一次音量下鍵確認）"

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
          ui_print "    -> 偵測到音量上鍵：monitor"
          break
          ;;
        *KEY_VOLUMEDOWN*DOWN*)
          CHOSEN=1
          ui_print "    -> 音量下鍵：uninstall。10 秒內再按一次音量下鍵確認；"
          ui_print "       按音量上鍵或逾時 = monitor"
          if confirm_down; then
            MODE=uninstall
            ui_print "    -> 已確認：uninstall"
          else
            MODE=monitor
            ui_print "    -> 未確認：使用 monitor"
          fi
          break
          ;;
      esac
    done
  fi

  [ "$CHOSEN" = "1" ] || ui_print "    -> 未偵測到音量鍵，使用預設 monitor"
else
  ui_print "! getevent/timeout 不可用，維持預設 monitor"
fi

# ------------------------------------------------------------- write config ---
if [ ! -f "$CONF" ]; then
  printf '%s\n' '{"enabled":1,"mode":"'"$MODE"'","scan_interval":3,"grace_ms":1500,"extra_exempt":[]}' \
    > "$CONF"
  chmod 0600 "$CONF"
else
  # Keep every other key (scan_interval, grace_ms, extra_exempt, ...) intact.
  sed -i 's/"mode"[[:space:]]*:[[:space:]]*"[^"]*"/"mode":"'"$MODE"'"/' "$CONF" 2>/dev/null
fi
chmod 0600 "$CONF"

if ! grep -q '"mode"' "$CONF" 2>/dev/null; then
  ui_print "! 無法寫入 $CONF，將維持程式內的 fail-open 預設（monitor）。"
fi
ACTUAL=$(sed -n 's/.*"mode"[[:space:]]*:[[:space:]]*"\([a-z]*\)".*/\1/p' "$CONF" 2>/dev/null | head -n 1)
[ -n "$ACTUAL" ] && MODE=$ACTUAL

if [ ! -f "$CONF_DIR/known_managers.txt" ]; then
  cat > "$CONF_DIR/known_managers.txt" <<'EOT'
# Extra root-manager packages to exempt: "<type> <package>"
# type = ksu | apatch | magisk. An entry only takes effect when that manager
# type is installed (ksu: /data/adb/ksu, apatch: /data/adb/ap, magisk: /data/adb/magisk*).
# Built-in: KernelSU, SukiSU, APatch, FolkPatch, Magisk. Add forks below, e.g.
# ksu com.example.manager
EOT
  chmod 0600 "$CONF_DIR/known_managers.txt"
fi

ui_print " "
if [ "$MODE" = "uninstall" ]; then
  ui_print "Mode: UNINSTALL (full enforcement)"
  ui_print "Unauthorized root apps are killed, stripped of Device"
  ui_print "Admin / accessibility / overlay, then uninstalled."
  ui_print "System apps, shared-UID packages, root managers and"
  ui_print "everything on the whitelist are never touched. An"
  ui_print "incomplete whitelist disables enforcement (fail-open)."
else
  ui_print "Mode: MONITOR. Nothing is frozen, killed, disabled or"
  ui_print "uninstalled. Events go to:"
fi
ui_print "Config: $CONF"
ui_print "Events: $CONF_DIR/events.jsonl"
ui_print "Enforcement log: $CONF_DIR/killed.log"
ui_print "WebUI: 事件日誌 → 匯出至 Download / 分享日誌"
ui_print "KernelSU allowlist v4 / APatch / Magisk grants"
ui_print "are read automatically. Other formats: use"
ui_print "custom_whitelist.txt (WebUI or CLI)."
