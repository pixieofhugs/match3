#!/usr/bin/env bash
# Shoots the Barn stage (#1263): 2 animals, 4 animals with mixed lit/dark lanterns and full baskets, and the Garden's bed to show it is unchanged, on the hidden special:shots
# workspace, silent. Usage: tools/shotrun/barn_stage_1263.sh [OUT_DIR]   (default design/shots/barn-stage-1263)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/barn-stage-1263}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound. XP 30450 is level 29.
base="SIGILS_BANK=50 SIGILS_SCREEN=barn"
for s in "two:SIGILS_XP=30450 SIGILS_ANIMALS=hen:full,cow:lit" \
         "four:SIGILS_XP=30450 SIGILS_ANIMALS=hen:full,cow:dark,bees:lit,cloud-sheep:full" \
         "garden:SIGILS_SCREEN=garden SIGILS_GARDEN=3 SIGILS_MINT=4 SIGILS_BLOOM=1"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-12} $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "barn_stage_1263: $n timed out" >&2
  rm -rf "$home"
done
