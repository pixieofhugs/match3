#!/usr/bin/env bash
# Shoots the screens #601's sparkle cuts touch, on the hidden special:shots workspace, silent.
# Usage: tools/shotrun/sparkles_601.sh BIN OUT_DIR   (run it with a master build for "before", this branch for "after")
set -eu
bin=$(realpath "$1"); out=$(realpath -m "$2"); mkdir -p "$out"
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound. XP 30450 is level 29.
lv="SIGILS_XP=30450 SIGILS_GARDEN=50"
for s in "main:SIGILS_SCREEN=main $lv" "settings:SIGILS_SCREEN=settings" "focusrun:SIGILS_SCREEN=focusrun SIGILS_FOCUS_MIN=14" \
         "focusdone:SIGILS_SCREEN=focusdone" "reunion:SIGILS_SCREEN=reunion SIGILS_AWAY=1" "levelstart:SIGILS_SCREEN=levelstart" \
         "garden:SIGILS_SCREEN=garden $lv" "kitchen:SIGILS_SCREEN=kitchen $lv"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$home SIGILS_BANK=50 $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-10} $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "sparkles_601: $n timed out" >&2
done
