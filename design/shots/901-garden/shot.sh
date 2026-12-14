#!/bin/sh
# usage: shot.sh out.png [ENV=val ...]  (hidden workspace, SIGILS_BANK=50, silent)
W=$(git rev-parse --show-toplevel)
O=$1; shift
rm -f "$O"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_STEP=0.016 SIGILS_SHOT=$O $* $W/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
for i in $(seq 90); do [ -s "$O" ] && break; sleep 1; done
sleep 1
ls -la "$O"
