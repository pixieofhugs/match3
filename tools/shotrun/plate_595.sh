#!/usr/bin/env bash
# Shoots the spell plate (#595) at 405x720 on the hidden special:shots workspace, silent: Focus setup, the Garden and
# Level start lit and unavailable (SIGILS_BTNOFF=1), and every other screen whose main button became a plate.
# Usage: tools/shotrun/plate_595.sh [OUT_DIR] [BIN] [SUFFIX]   (default design/shots/595/build, this tree's release build)
# Run it with an older build as BIN and SUFFIX=-before for the before shots.
set -eu
R=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$R/design/shots/595/build}"); mkdir -p "$out"
bin=${2:-$R/target/release/starshinesigils}
suf=${3:-}
[ -n "${2:-}" ] || cargo build -q --release --manifest-path "$R/Cargo.toml" -p starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound
base="SIGILS_BANK=50"
shots=("focus:SIGILS_SCREEN=focussetup" "garden:SIGILS_SCREEN=garden" "start:SIGILS_SCREEN=levelstart"
  "breakover:SIGILS_SCREEN=breakover" "focusdone:SIGILS_SCREEN=focusdone" "potsheet:SIGILS_SCREEN=potsheet SIGILS_MINT=4"
  "bloom:SIGILS_SCREEN=bloom" "feed:SIGILS_SCREEN=feed" "journal:SIGILS_SCREEN=journal SIGILS_DRAFT=thanks"
  "reunion:SIGILS_SCREEN=reunion SIGILS_AWAY=1" "kitchen:SIGILS_SCREEN=kitchen SIGILS_XP=800 SIGILS_KITCHEN=10"
  "barn:SIGILS_SCREEN=barn SIGILS_XP=30450" "caves:SIGILS_SCREEN=caves SIGILS_XP=30450 SIGILS_CAVES=50"
  "bankempty:SIGILS_SCREEN=bankempty" "create:SIGILS_SCREEN=create" "win:SIGILS_SCREEN=play SIGILS_END=win"
  "lose:SIGILS_SCREEN=play SIGILS_END=lose")
[ -n "$suf" ] || shots+=("focus-off:SIGILS_SCREEN=focussetup SIGILS_BTNOFF=1" "garden-off:SIGILS_SCREEN=garden SIGILS_BTNOFF=1" "start-off:SIGILS_SCREEN=levelstart SIGILS_BTNOFF=1")
for s in "${shots[@]}"; do
  n=${s%%:*}$suf; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-10} $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "plate_595: $n timed out" >&2
done
for f in "$out"/*.png; do magick "$f" -quality 85 "${f%.png}.jpg" && rm "$f"; done # jpgs keep the folder small
