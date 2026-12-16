#!/usr/bin/env bash
# Shoots the improvised dishes (#1292) in the Kitchen's dinner moment on the hidden special:shots workspace, silent:
# fruit cup, veggie soup, sauteed mushrooms (and the concoction), the fruit cup and concoction with their real ingredients at the rim.
# Usage: tools/shotrun/improvised_1292.sh [OUT_DIR]   (default design/shots/improvised-1292)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/improvised-1292}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
base="SIGILS_BANK=50 SIGILS_XP=800 SIGILS_KITCHEN=10 SIGILS_STEP=0.016 SIGILS_SCREEN=kitchen"
for s in "fruit:strawberry,cherry" "soup:corn,bok_choy,kale" "mushrooms:button,enoki"; do
  for t in ${MOMENTS:-1800 3200}; do
    n=${s%%:*}-$t; e="SIGILS_KMIX=${s#*:} SIGILS_KMOMENT=$t"; home=$(mktemp -d); rm -f "$out/$n.png"
    hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-13} $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
    for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
    [ -s "$out/$n.png" ] || echo "improvised_1292: $n timed out" >&2
    rm -rf "$home"
  done
done
