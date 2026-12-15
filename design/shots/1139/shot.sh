#!/bin/sh
# usage: shot.sh out.png [ENV=val ...]  (hidden workspace, SIGILS_BANK=50, silent; run after cargo build)
# square.png: shot.sh square.png SIGILS_SCREEN=play SIGILS_LEVEL=3 SIGILS_DEAL=6 SIGILS_TOLD=1 "SIGILS_DRAG='253.8,501.3>312.5,501.3@5,5.2'" SIGILS_SHOT_AT=5.5  (quote the drag: a bare > redirects)
W=$(git rev-parse --show-toplevel)
O=$(realpath -m "$1"); shift
rm -f "$O"
hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$HOME SIGILS_BANK=50 SIGILS_STEP=0.016 SIGILS_SHOT=$O SIGILS_SHOT_AT=8 $* $W/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
for i in $(seq 120); do [ -s "$O" ] && break; sleep 1; done
sleep 1
ls -la "$O"
