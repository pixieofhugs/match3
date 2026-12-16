#!/bin/sh
# usage: shot.sh out.png [ENV=val ...]  (hidden workspace, SIGILS_BANK=50, silent; run after cargo build)
# ask.png:   shot.sh ask.png SIGILS_SCREEN=focussetup                  (3+ charms, unasked)
# faces.png: shot.sh faces.png SIGILS_SCREEN=focussetup SIGILS_MOOD=2  (sad picked; 1 unpicked, 3 tired)
W=$(dirname "$0")/../../..
W=$(realpath "$W")
O=$(realpath -m "$1"); shift
rm -f "$O"
hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$HOME SIGILS_BANK=50 SIGILS_STEP=0.016 SIGILS_SHOT=$O SIGILS_SHOT_AT=12 $* $W/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"360 800\"})"
for i in $(seq 120); do [ -s "$O" ] && break; sleep 1; done
sleep 1
ls -la "$O"
