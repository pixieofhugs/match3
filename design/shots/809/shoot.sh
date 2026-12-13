#!/bin/sh
# usage: shoot.sh out.png screen binary [extra env...]  -- runs a release build on the hidden workspace (silent, SIGILS_BANK=50). Run from the repo root.
R=$(pwd)
out=$R/$1; rm -f "$out"; bin=$3; scr=$2; shift 3
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SHOT=$out SIGILS_SHOT_AT=10 SIGILS_SCREEN=$scr $* $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
for i in $(seq 40); do [ -s "$out" ] && break; sleep 1; done
ls -la "$out"
