#!/bin/sh
# Shoots Feed with 9 food kinds, the next one peeking (#430), on the hidden workspace.
W=$(cd "$(dirname "$0")/../.." && pwd)
OUT=$W/design/shots/shelf
mkdir -p "$OUT"
for s in "feed:SIGILS_SCREEN=feed"; do
  n=${s%%:*}; e=${s#*:}
  rm -f "$OUT/$n.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_KINDS=9 $e SIGILS_SHOT=$OUT/$n.png SIGILS_SHOT_AT=6 $W/target/release/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
  for i in $(seq 1 25); do
    [ -f "$OUT/$n.png" ] && break
    sleep 1
  done
  sleep 1
done
ls -la "$OUT"
