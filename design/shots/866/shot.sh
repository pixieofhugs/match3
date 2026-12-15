#!/bin/sh
# usage: shot.sh out.png [ENV=val ...]  (hidden workspace, SIGILS_BANK=50, silent; run from the repo root after cargo build)
# fallback.png: shot.sh design/shots/866/fallback.png SIGILS_SCREEN=kitchen SIGILS_XP=400 SIGILS_KITCHEN=0 SIGILS_KSEL=strawberry,cherry
# book.png:     shot.sh design/shots/866/book.png     SIGILS_SCREEN=kitchen SIGILS_XP=400 SIGILS_KITCHEN=0 SIGILS_KBOOK=1
O=$(pwd)/$1; shift
rm -f "$O"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SHOT=$O SIGILS_SHOT_AT=8 $* $(pwd)/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
for i in $(seq 120); do [ -s "$O" ] && break; sleep 1; done
sleep 1
ls -la "$O"
