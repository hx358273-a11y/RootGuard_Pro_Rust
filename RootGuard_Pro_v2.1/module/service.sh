#!/system/bin/sh
MODDIR=${0%/*}
PATH=/system/bin:/system/xbin:/data/adb/ksu/bin:/data/adb/ap/bin:/data/adb/magisk:$PATH
export PATH

n=0
while [ "$(getprop sys.boot_completed)" != "1" ] && [ "$n" -lt 60 ]; do
  sleep 5
  n=$((n+1))
done
[ "$(getprop sys.boot_completed)" = "1" ] || exit 0
[ -f "$MODDIR/disable" ] && exit 0

mkdir -p /data/adb/rootguard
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

LOG=/data/adb/rootguard/daemon.log
if [ -f "$LOG" ] && [ "$(wc -c < "$LOG")" -gt 262144 ]; then
  : > "$LOG"
fi

# rootguardd takes a lock itself, so a second start exits immediately.
if [ -x "$MODDIR/bin/rootguardd" ]; then
  nohup "$MODDIR/bin/rootguardd" --daemon >> "$LOG" 2>&1 &
fi
