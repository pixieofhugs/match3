#!/bin/sh
# usage: shot.sh out.png [ENV=val ...]  (hidden workspace, SIGILS_BANK=50, silent)
# main-w3.png:  shot.sh main-w3.png SIGILS_SCREEN=main SIGILS_WINS=3 SIGILS_SHOT_AT=12
# main-w45.png: shot.sh main-w45.png SIGILS_SCREEN=main SIGILS_WINS=45 SIGILS_SHOT_AT=12
# main-w55.png: shot.sh main-w55.png SIGILS_SCREEN=main SIGILS_WINS=55 SIGILS_SHOT_AT=12
# popover.png:  shot.sh popover.png SIGILS_SCREEN=main SIGILS_WINS=55 SIGILS_TAPS=45,130@11 SIGILS_SHOT_AT=13
W=$(git rev-parse --show-toplevel)
O=$1; shift
rm -f "$O"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_STEP=0.016 SIGILS_SHOT=$O $* $W/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
for i in $(seq 120); do [ -s "$O" ] && break; sleep 1; done
sleep 1
ls -la "$O"
