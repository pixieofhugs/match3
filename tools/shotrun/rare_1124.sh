#!/usr/bin/env bash
# Shoots #1124/#1090/#1070 on the hidden special:shots workspace, silent: the Garden with a rare bloom glowing, its reveal
# 1.2 s in, and FocusDone with the seed-packet stamp. Usage: tools/shotrun/rare_1124.sh [OUT_DIR]   (default design/shots/1124)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/1124}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound
base="SIGILS_BANK=50 SIGILS_XP=30450"
garden="SIGILS_SCREEN=garden SIGILS_GARDEN=3 SIGILS_MINT=4 SIGILS_POTS=edamame,kale,tomato SIGILS_BLOOM=1 SIGILS_SEEN=1"
for s in "garden-rare-glow:$garden SIGILS_SHOT_AT=5" \
         "garden-rare-reveal:$garden SIGILS_HARVEST=1200 SIGILS_SHOT_AT=5" \
         "focusdone-stamp:SIGILS_SCREEN=focusdone SIGILS_SEAL=1 SIGILS_SEALT=1.6 SIGILS_SHOT_AT=13"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "rare_1124: $n timed out" >&2
  rm -rf "$home"
done
