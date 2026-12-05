#!/system/bin/sh
MODDIR=${0%/*}
PATH=/system/bin:/system/xbin:/data/adb/ksu/bin:/data/adb/ap/bin:/data/adb/magisk
export PATH
n=0
while [ "$(getprop sys.boot_completed)" != "1" ] && [ "$n" -lt 60 ]; do
  sleep 5
  n=$((n+1))
done
[ "$(getprop sys.boot_completed)" = "1" ] || exit 0
[ -f "$MODDIR/disable" ] && exit 0
mkdir -p /data/adb/rootguard
[ -f /data/adb/rootguard/config.json ] || printf '%s\n' '{"enabled":1,"mode":"monitor","scan_interval":3,"grace_ms":1500,"extra_exempt":[]}' > /data/adb/rootguard/config.json
chmod 0600 /data/adb/rootguard/config.json
if [ -x "$MODDIR/bin/rootguardd" ]; then
  "$MODDIR/bin/rootguardd" --daemon >> /data/adb/rootguard/daemon.log 2>&1 &
fi
