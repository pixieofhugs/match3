#!/bin/sh
# Shoots FocusSetup with the usage-access card (no access) and without it (granted) (#394), on the hidden workspace.
W=$(cd "$(dirname "$0")/../.." && pwd)
OUT=/home/pixieofhugs/Projects/match3/.claude/reviews/shots/413
mkdir -p "$OUT"
for s in "card:SIGILS_NO_ACCESS=1" "granted:"; do
  n=${s%%:*}; e=${s#*:}
  rm -f "$OUT/$n.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SCREEN=focussetup $e SIGILS_SHOT=$OUT/$n.png SIGILS_SHOT_AT=10 $W/target/release/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
  for i in $(seq 1 25); do
    for id in $(pactl -f json list sink-inputs | jq -r '.[] | select(.properties["application.process.binary"] == "starshinesigils") | .index'); do pactl set-sink-input-mute "$id" 1; done
    [ -f "$OUT/$n.png" ] && break
    sleep 1
  done
  sleep 1
done
ls -la "$OUT"
