#!/bin/sh
# usage: shoot.sh <screen> <out.png> [extra env...]; runs the release build on the hidden special workspace, memory-only save
scr=$1; out=$2; shift 2
rm -f "$out"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SCREEN=$scr SIGILS_SHOT=$out SIGILS_SHOT_AT=12 $* $(pwd)/target/release/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
for i in $(seq 40); do [ -f "$out" ] && break; sleep 1; done
sleep 1
ls -la "$out"
