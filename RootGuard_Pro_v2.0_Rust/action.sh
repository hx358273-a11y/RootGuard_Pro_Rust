#!/system/bin/sh
BIN=/data/adb/modules/rootguard_pro/bin/rootguardd
if [ ! -x "$BIN" ]; then
  echo "RootGuard binary not found."
  exit 1
fi
OUT=$("$BIN" --cli status 2>/dev/null)
echo "$OUT"
echo "This preview exposes status/scan through CLI only."
echo "The embedded HTTP dashboard is not enabled in this preview build."
