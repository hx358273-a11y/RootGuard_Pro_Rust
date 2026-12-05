#!/system/bin/sh
BIN=/data/adb/modules/rootguard_pro/bin/rootguardd
if [ ! -x "$BIN" ]; then
  echo "rootguardd not found."
  exit 1
fi
echo "== status =="
"$BIN" --cli status
echo
echo "== scan =="
"$BIN" --cli scan
echo
echo "Events: /data/adb/rootguard/events.jsonl"
echo "WebUI: open this module's WebUI from KernelSU / APatch manager."
