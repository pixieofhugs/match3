#!/bin/sh
# usage: shot.sh out.png SHOT_AT "ENV=.. ENV=.." (hidden workspace, SIGILS_BANK=50; run from the repo root).
W=$(pwd)
out=$1; at=$2; extra=$3
rm -f "$out"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SHOT=$out SIGILS_SHOT_AT=$at SIGILS_SCREEN=focussetup SIGILS_LADDER=1 SIGILS_GEMS=5 $extra $W/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"360 800\"})"
for i in $(seq 90); do [ -s "$out" ] && break; sleep 1; done
sleep 1
ls -la "$out"
