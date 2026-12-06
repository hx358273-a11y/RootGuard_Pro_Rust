#!/system/bin/sh
BIN=/data/adb/modules/rootguard_pro/bin/rootguardd
if [ ! -x "$BIN" ]; then
  echo "rootguardd not found."
  exit 1
fi
# The CLI prints one long JSON line; split it so manager UIs can show it.
echo "== status =="
"$BIN" --cli status | tr ',' '\n'
echo
echo "== scan =="
"$BIN" --cli scan | tr ',' '\n'
echo
echo "Events: /data/adb/rootguard/events.jsonl"
