#!/usr/bin/env bash
# Shoots the ghost finger (#768) in the Garden, Barn and Caves with something ready, mid-glide, and the Garden before it
# (no harvest ribbon either way), on the hidden special:shots workspace, silent. Usage: tools/shotrun/swipe_768.sh [OUT_DIR]
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/768}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound. XP 30450 is level 29.
base="SIGILS_BANK=50 SIGILS_XP=30450"
for s in "garden-before:SIGILS_SCREEN=garden SIGILS_GARDEN=3 SIGILS_MINT=4 SIGILS_BLOOM=1 SIGILS_SEEN=1 SIGILS_SHOT_AT=5" \
         "garden-ghost:SIGILS_SCREEN=garden SIGILS_GARDEN=3 SIGILS_MINT=4 SIGILS_BLOOM=1 SIGILS_SEEN=1 SIGILS_SHOT_AT=${GLIDE:-2.6}" \
         "barn-ghost:SIGILS_SCREEN=barn SIGILS_BARN=50 SIGILS_SHOT_AT=${GLIDE:-2.6}" \
         "caves-ghost:SIGILS_SCREEN=caves SIGILS_CAVES=50 SIGILS_SHOT_AT=${GLIDE:-2.6}"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$home $base $e SIGILS_SHOT=$out/$n.png $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "swipe_768: $n timed out" >&2
done
