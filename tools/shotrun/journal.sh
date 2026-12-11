#!/bin/sh
# Shoots the Journal's diary page: empty, a draft, a draft with no earlier pages, answered (#395), on the hidden workspace.
W=$(cd "$(dirname "$0")/../.." && pwd)
OUT=/home/pixieofhugs/Projects/match3/.claude/reviews/shots/journal-diary
mkdir -p "$OUT"
DRAFT="my sister! mint tea on the porch, talking for hours"
for s in "empty:SIGILS_JOURNAL=4" "draft:SIGILS_JOURNAL=4 SIGILS_DRAFT='$DRAFT'" "none:SIGILS_DRAFT='$DRAFT'" "answered:SIGILS_JOURNAL=4 SIGILS_ANSWERED='$DRAFT'"; do
  n=${s%%:*}; e=${s#*:}
  rm -f "$OUT/$n.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SCREEN=journal $e SIGILS_SHOT=$OUT/$n.png SIGILS_SHOT_AT=10 $W/target/release/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
  for i in $(seq 1 25); do
    for id in $(pactl -f json list sink-inputs | jq -r '.[] | select(.properties["application.process.binary"] == "starshinesigils") | .index'); do pactl set-sink-input-mute "$id" 1; done
    [ -f "$OUT/$n.png" ] && break
    sleep 1
  done
  sleep 1
done
ls -la "$OUT"
