#!/system/bin/sh
# Module installer hook (Magisk / KernelSU / APatch). $MODPATH, $ARCH are provided.
ui_print " "
ui_print "*******************************"
ui_print " RootGuard Pro (Rust) v2.1"
ui_print " MONITOR-ONLY build"
ui_print "*******************************"

[ "$ARCH" = "arm64" ] || abort "! ARM64 devices only."
# Files are not executable yet at this point, so test existence, not -x.
[ -f "$MODPATH/bin/rootguardd" ] || abort "! Missing bin/rootguardd (use the zip built by GitHub Actions)."

set_perm_recursive "$MODPATH" 0 0 0755 0644
set_perm "$MODPATH/bin/rootguardd" 0 0 0755
for f in customize.sh service.sh action.sh uninstall.sh; do
  [ -f "$MODPATH/$f" ] && set_perm "$MODPATH/$f" 0 0 0755
done

mkdir -p /data/adb/rootguard || abort "! Cannot create /data/adb/rootguard."
chmod 0700 /data/adb/rootguard
if [ ! -f /data/adb/rootguard/config.json ]; then
  printf '%s\n' '{"enabled":1,"mode":"monitor","scan_interval":3,"grace_ms":1500,"extra_exempt":[]}' \
    > /data/adb/rootguard/config.json
  chmod 0600 /data/adb/rootguard/config.json
fi

if [ ! -f /data/adb/rootguard/known_managers.txt ]; then
  cat > /data/adb/rootguard/known_managers.txt <<'EOT'
# Extra root-manager packages to exempt: "<type> <package>"
# type = ksu | apatch | magisk. An entry only takes effect when that manager
# type is installed (ksu: /data/adb/ksu, apatch: /data/adb/ap, magisk: /data/adb/magisk*).
# Built-in: KernelSU, SukiSU, APatch, FolkPatch, Magisk. Add forks below, e.g.
# ksu com.example.manager
EOT
  chmod 0600 /data/adb/rootguard/known_managers.txt
fi

ui_print " "
ui_print "Mode: MONITOR ONLY. Nothing is frozen, killed,"
ui_print "disabled or uninstalled. Events go to:"
ui_print "/data/adb/rootguard/events.jsonl"
ui_print "KernelSU allowlist v4 / APatch / Magisk grants"
ui_print "are read automatically. Other formats: use"
ui_print "custom_whitelist.txt (WebUI or CLI)."
