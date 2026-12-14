#!/bin/sh
# usage: shot.sh out.png "x,y@t" [shot_at]   (wardrobe, optional taps)
W=$(cd "$(dirname "$0")/../../.." && pwd)
rm -f "$1"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SHOT=$1 SIGILS_SHOT_AT=${3:-14} SIGILS_SCREEN=wardrobe SIGILS_TAPS='$2' $W/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
for i in $(seq 90); do [ -s "$1" ] && break; sleep 1; done
sleep 1; ls -la "$1"
