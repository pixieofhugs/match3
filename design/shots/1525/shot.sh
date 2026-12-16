#!/bin/sh
# usage: shot.sh out.png [ENV=val ...]  (hidden workspace, SIGILS_BANK=50, 360x800; run from the repo root after cargo build)
# e.g. run.png: SIGILS_SCREEN=focusrun SIGILS_FOCUS_LEN=5 SIGILS_FOCUS_MIN=2.7 SIGILS_GARDEN=6
O=$(realpath -m "$1"); shift
rm -f "$O"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_STEP=0.016 SIGILS_SHOT=$O SIGILS_SHOT_AT=8 $* $(pwd)/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"360 800\"})"
for i in $(seq 120); do [ -s "$O" ] && break; sleep 1; done
sleep 1
ls -la "$O"
