#!/system/bin/sh
BIN=/data/adb/modules/rootguard_pro/bin/rootguardd
[ -x "$BIN" ] && "$BIN" --cli stop >/dev/null 2>&1
sleep 2
PIDFILE=/data/adb/rootguard/rootguardd.pid
if [ -f "$PIDFILE" ]; then
  PID=$(cat "$PIDFILE" 2>/dev/null)
  case "$PID" in
    ''|*[!0-9]*) ;;
    *) kill -TERM "$PID" 2>/dev/null ;;
  esac
fi
rm -rf /data/adb/rootguard
