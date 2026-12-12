#!/usr/bin/env bash
# Shoots the satchel items drawn in light (#722): the gallery, the level 45 tray, the caves charm bench, and the
# moon pin and fairy swap unlock cards, at 405x720 on the hidden special:shots workspace, silent.
# Usage: tools/shotrun/satchel_722.sh [OUT_DIR]   (default design/shots/722)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/722}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound. XP 30450 is level 29.
base="SIGILS_BANK=50 SIGILS_XP=30450"
for s in "gallery:SIGILS_GALLERY=1" "tray:SIGILS_WINS=45 SIGILS_LEVEL=45 SIGILS_SCREEN=play" \
         "bench:SIGILS_CAVES=50 SIGILS_SCREEN=caves SIGILS_MAGIC=3150" \
         "unlock-moon:SIGILS_WINS=12 SIGILS_LEVEL=12 SIGILS_SCREEN=levelstart" \
         "unlock-fairy:SIGILS_WINS=21 SIGILS_LEVEL=21 SIGILS_SCREEN=levelstart"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-4} $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "satchel_722: $n timed out" >&2
done
