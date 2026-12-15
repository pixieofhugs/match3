#!/bin/sh
# usage: shot.sh out.png [ENV=val ...]  (hidden workspace, SIGILS_BANK=50, silent; run after cargo build)
# cast.png:  shot.sh cast.png SIGILS_SCREEN=cast   (the "your moves are waiting" orb: a numeric bank always sets gifted)
# fresh save ("60 moves", gifted=false): needs a save without SIGILS_BANK, which the dev knobs refuse, so it has not been shot (#1154)
W=$(git rev-parse --show-toplevel)
O=$(realpath -m "$1"); shift
rm -f "$O"
hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$HOME SIGILS_BANK=50 SIGILS_STEP=0.016 SIGILS_SHOT=$O SIGILS_SHOT_AT=8 $* $W/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
for i in $(seq 120); do [ -s "$O" ] && break; sleep 1; done
sleep 1
ls -la "$O"
