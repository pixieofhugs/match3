#!/bin/sh
# usage: shot.sh out.png [ENV=val ...]  (hidden workspace, SIGILS_BANK=50, silent)
W=$(git rev-parse --show-toplevel)
O=$1; shift
rm -f "$O"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_STEP=0.016 SIGILS_SHOT=$O $* $W/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
for i in $(seq 90); do [ -s "$O" ] && break; sleep 1; done
sleep 1
ls -la "$O"

# The exact command for each PNG (run from this folder; SIGILS_SHOT_AT=12 waits out the debug build's load):
#   ./shot.sh $PWD/no-seeds.png SIGILS_SCREEN=garden SIGILS_SHOT_AT=12
#   ./shot.sh $PWD/seeds-empty-plots.png SIGILS_SCREEN=garden SIGILS_KINDS=4 SIGILS_SHOT_AT=12
#   ./shot.sh $PWD/one-planted.png SIGILS_SCREEN=garden SIGILS_KINDS=4 SIGILS_POTS=pumpkin SIGILS_SHOT_AT=12
#   ./shot.sh $PWD/swish-plants.png SIGILS_SCREEN=garden SIGILS_MINT=20 SIGILS_KINDS=4 SIGILS_CARRY="195,500@10,11.2" SIGILS_PLANT_T=900 SIGILS_SHOT_AT=11.6
# locked-cup.png predates this note: its env was not recorded.
