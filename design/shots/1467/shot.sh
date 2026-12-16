#!/bin/sh
# usage: shot.sh out.png SHOT_AT  (hidden workspace, SIGILS_BANK=50; run from the repo root).
# Opens Body's card (done, so "walk it again"), taps Begin at 6 s, holds the star from 8 s.
W=$(pwd)
out=$1; at=$2
rm -f "$out"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SHOT=$out SIGILS_SHOT_AT=$at SIGILS_SCREEN=charms SIGILS_CHARMS=4 SIGILS_TAPS='100,230@3;195,733@6' SIGILS_DRAG='195,470>195,470@8,40' $W/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"360 800\"})"
for i in $(seq 90); do [ -s "$out" ] && break; sleep 1; done
sleep 1
ls -la "$out"
