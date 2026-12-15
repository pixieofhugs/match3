#!/usr/bin/env bash
# Shoots #578: Main (Play in the middle of four lockets, chibi, journal) and the House and Map screens, awake and asleep,
# 405x720 on the hidden special:shots workspace, silent (SIGILS_BANK is a number, so no sound and the real save is untouched).
# Usage: tools/shotrun/housemap_578.sh [OUT_DIR]   (default design/shots/578)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/578}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=${BIN:-$root/target/release/starshinesigils}
awake="SIGILS_XP=800 SIGILS_GARDEN=3 SIGILS_BLOOM=1 SIGILS_KITCHEN=10"
for s in "main-she:SIGILS_SCREEN=main $awake" "main-they:SIGILS_SCREEN=main SIGILS_THEY=1" "main-lv1:SIGILS_SCREEN=main" \
         "map:SIGILS_SCREEN=map $awake" "house:SIGILS_SCREEN=house $awake" "map-lv1:SIGILS_SCREEN=map" "house-lv1:SIGILS_SCREEN=house"; do
  n=${s%%:*}; e=${s#*:}; f="$out/$n.png"; home=$(mktemp -d); rm -f "$f"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 $e SIGILS_SHOT=$f SIGILS_SHOT_AT=${SHOT_AT:-10} $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$f" ] && break; sleep 1; done
  [ -s "$f" ] || echo "housemap_578: $n timed out" >&2
done
