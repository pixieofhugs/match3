#!/bin/sh
# Shoots Main's energy popover and wish card with they/them, on the hidden workspace (#348).
W=$(cd "$(dirname "$0")/../.." && pwd)
OUT=/home/pixieofhugs/Projects/match3/.claude/reviews/shots/pronouns
mkdir -p "$OUT"
for s in "energy:150,552" "wish:60,185"; do
  n=${s%%:*}; t=${s#*:}
  hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SCREEN=main SIGILS_THEY=1 SIGILS_GARDEN=3 SIGILS_BLOOM=1 SIGILS_FEED=3 SIGILS_WANT=bok_choy SIGILS_TAPS=$t@8 SIGILS_SHOT=$OUT/$n.png SIGILS_SHOT_AT=13 $W/target/release/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
  sleep 3
  for i in $(seq 1 20); do
    for id in $(pactl list sink-inputs short | awk '{print $1}'); do pactl set-sink-input-mute "$id" 1; done
    sleep 1
  done
done
