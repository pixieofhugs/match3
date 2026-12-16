#!/bin/sh
# usage: shot.sh out.png taps  (hidden workspace, SIGILS_BANK=50, 360x800; run from the repo root after cargo build)
# sets.png: shot.sh sets.png '330,150@2'  |  slip.png: shot.sh slip.png '330,150@2;195,772@4'
O=$(realpath -m "$1")
rm -f "$O"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SCREEN=moth SIGILS_MOTH=200 SIGILS_STEP=0.016 SIGILS_SHOT=$O SIGILS_SHOT_AT=8 SIGILS_TAPS='$2' $(pwd)/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"360 800\"})"
for i in $(seq 120); do [ -s "$O" ] && break; sleep 1; done
sleep 1
ls -la "$O"
