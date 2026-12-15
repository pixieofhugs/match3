#!/usr/bin/env bash
# Shoots #869 on the hidden special:shots workspace, silent: level 3 won with 8 moves left, the finale at 0.2 / 0.6 / 1.0 s
# (SIGILS_STEP fixes the clock), after a skip tap, and a Win card that cleared 4 colours (stamps + sparks = the pay).
# Usage: tools/shotrun/spare_sparks_869.sh [OUT_DIR]   (default design/shots/869)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/869}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
base="SIGILS_BANK=50 SIGILS_SCREEN=play SIGILS_LEVEL=3 SIGILS_END=win SIGILS_MOVES=8 SIGILS_STEP=0.016667"
for s in "f0.2:SIGILS_SHOT_AT=0.25" "f0.6:SIGILS_SHOT_AT=0.65" "f1.0:SIGILS_SHOT_AT=1.05" \
         "skip:SIGILS_TAPS=195,300@0.3 SIGILS_SHOT_AT=0.5" "card:SIGILS_SHOT_AT=4.5" \
         "stamps:SIGILS_CLEARED=20,12,8,4,0,0 SIGILS_SHOT_AT=4.5"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 90); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "spare_sparks_869: $n timed out" >&2
done
