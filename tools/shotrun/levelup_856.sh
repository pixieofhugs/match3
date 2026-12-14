#!/usr/bin/env bash
# Shoots #853/#855/#856 on the hidden special:shots workspace, silent: FocusDone after a 25-minute session from 60 XP
# (+25 XP, "the kitchen woke!"), the Kitchen it opens, the recipe book at level 3, the Win card's "+N spare sparks" and the
# journal's level-up card.
# Usage: tools/shotrun/levelup_856.sh [OUT_DIR]   (default design/shots/853)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/853}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound.
for s in "focusdone:SIGILS_XP=60 SIGILS_SCREEN=focusdone SIGILS_FOCUS_MIN=40" \
         "kitchen:SIGILS_XP=85 SIGILS_SCREEN=kitchen" \
         "recipes:SIGILS_XP=85 SIGILS_SCREEN=kitchen SIGILS_KBOOK=1" \
         "win:SIGILS_XP=85 SIGILS_SCREEN=play SIGILS_END=win SIGILS_WIN_T=4" \
         "journal:SIGILS_XP=15 SIGILS_SCREEN=journal SIGILS_ANSWERED=a_walk_by_the_river"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$home SIGILS_BANK=50 $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-12} $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "levelup_856: $n timed out" >&2
done
