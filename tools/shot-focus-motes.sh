#!/bin/sh
# FocusRun shot on the hidden special workspace; muted; SIGILS_BANK=50. Usage: shot-focus-motes.sh out.png [at-seconds]
BIN=$(cd "$(dirname "$0")/.." && pwd)/target/release/starshinesigils
OUT=$1; AT=${2:-12}; rm -f "$OUT"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_FOCUS_MIN=${MIN:-10} SIGILS_SCREEN=focusrun SIGILS_SHOT=$OUT SIGILS_SHOT_AT=$AT $BIN\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
for i in $(seq 60); do
  for id in $(pactl list short sink-inputs | cut -f1); do pactl set-sink-input-mute "$id" 1; done
  [ -s "$OUT" ] && exit 0
  sleep 1
done
exit 1
