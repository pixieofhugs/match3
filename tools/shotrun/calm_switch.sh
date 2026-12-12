#!/bin/sh
# Shoots Settings with the Calm pages row at 432x960 on the hidden workspace (#523).
W=$(cd "$(dirname "$0")/../.." && pwd)
OUT=$W/design/shots/calm-switch
mkdir -p "$OUT"
rm -f "$OUT/settings.png"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SCREEN=settings SIGILS_SHOT=$OUT/settings.png SIGILS_SHOT_AT=10 $W/target/release/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"432 960\"})"
for i in $(seq 1 25); do
  [ -f "$OUT/settings.png" ] && break
  sleep 1
done
ls -la "$OUT"
