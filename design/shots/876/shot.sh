#!/bin/sh
# usage: shot.sh out.png [NAME=val ...]  (hidden workspace, SIGILS_BANK=50; run from the repo root)
W=$(pwd)
out=$1; shift
rm -f "$out"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SHOT=$out SIGILS_SHOT_AT=14 SIGILS_SCREEN=focusrun SIGILS_FOCUS_MIN=2 $* $W/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
for i in $(seq 90); do [ -s "$out" ] && break; sleep 1; done
sleep 1
ls -la "$out"
