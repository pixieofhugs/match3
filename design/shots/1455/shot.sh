#!/bin/sh
# usage: shot.sh out.png [ENV=val ...]  (hidden workspace, SIGILS_BANK=50, silent; run from the repo root after cargo build)
# before.png: shot.sh before.png SIGILS_SCREEN=focusdone SIGILS_XP=385 SIGILS_SHOT_AT=3
# after.png:  shot.sh after.png  SIGILS_SCREEN=focusdone SIGILS_XP=385 SIGILS_SHOT_AT=3 SIGILS_TAPS=195,560@2.4
# feel.png:   shot.sh feel.png   SIGILS_SCREEN=bankempty SIGILS_SHOT_AT=3
O=$(pwd)/$1; shift
rm -f "$O"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SHOT=$O SIGILS_SHOT_AT=3 $* $(pwd)/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"360 800\"})"
for i in $(seq 120); do [ -s "$O" ] && break; sleep 1; done
sleep 1
ls -la "$O"
