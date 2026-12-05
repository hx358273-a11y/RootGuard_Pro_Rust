#!/system/bin/sh
ui_print " "
ui_print "*******************************"
ui_print " RootGuard Pro (Rust) Preview"
ui_print "*******************************"
[ "$ARCH" = "arm64" ] || abort "! This preview supports ARM64 only."
[ -x "$MODPATH/bin/rootguardd" ] || abort "! Missing ARM64 rootguardd binary."
set_perm_recursive "$MODPATH" 0 0 0755 0644
set_perm "$MODPATH/bin/rootguardd" 0 0 0755
for f in customize.sh service.sh action.sh uninstall.sh; do
  set_perm "$MODPATH/$f" 0 0 0755
done
mkdir -p /data/adb/rootguard || abort "! Cannot create data directory."
if [ ! -f /data/adb/rootguard/config.json ]; then
  cat > /data/adb/rootguard/config.json <<'EOF'
{"enabled":1,"mode":"monitor","scan_interval":3,"grace_ms":1500,"extra_exempt":[]}
EOF
  chmod 0600 /data/adb/rootguard/config.json
fi
ui_print " "
ui_print "Default mode: MONITOR ONLY."
ui_print "No process will be frozen, killed, disabled or uninstalled."
ui_print "This is a preview build; verify on a spare device."
