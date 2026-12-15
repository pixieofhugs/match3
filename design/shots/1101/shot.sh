#!/bin/sh
# usage: shot.sh out.png [ENV=val ...]  (hidden workspace, SIGILS_BANK=50, silent; run after cargo build)
# main-feed.png:    shot.sh main-feed.png SIGILS_SCREEN=main SIGILS_XP=385 SIGILS_TOLD=1 SIGILS_GARDEN=3 SIGILS_BLOOM=1 SIGILS_FEED=3
# main-kitchen.png: shot.sh main-kitchen.png SIGILS_SCREEN=main SIGILS_XP=385 SIGILS_TOLD=1 SIGILS_KITCHEN=1
# main-map.png:     shot.sh main-map.png SIGILS_SCREEN=main SIGILS_XP=385 SIGILS_TOLD=1 SIGILS_BARN=1
# done-*.png: SIGILS_SCREEN=focusdone SIGILS_SEAL=1 SIGILS_SEALT=1 SIGILS_XP=385 SIGILS_TOLD=1, plus
#   bloom: SIGILS_GARDEN=3 SIGILS_BLOOM=1 | dinner: SIGILS_KITCHEN=1 | food: SIGILS_GARDEN=3 SIGILS_BLOOM=1 SIGILS_FEED=3
# card.png: HOME=$H shot.sh card.png SIGILS_SCREEN=saveunreadable SIGILS_SHOT_AT=12  (H = a temp dir holding save.json `{not json`)
W=$(git rev-parse --show-toplevel)
O=$(realpath -m "$1"); shift
rm -f "$O"
hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$HOME SIGILS_BANK=50 SIGILS_STEP=0.016 SIGILS_SHOT=$O SIGILS_SHOT_AT=8 $* $W/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
for i in $(seq 120); do [ -s "$O" ] && break; sleep 1; done
sleep 1
ls -la "$O"
