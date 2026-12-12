#!/usr/bin/env bash
# Shoots the Garden screen (#408): at rest, harvesting, a growing plot with the sleeping plot, an empty plot, and the seed tin's planting,
# on the hidden special:shots workspace, silent. Usage: tools/shotrun/garden_build.sh [OUT_DIR]   (default design/shots/garden-build)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/garden-build}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound
base="SIGILS_BANK=50 SIGILS_SCREEN=garden SIGILS_GARDEN=3 SIGILS_MINT=4"
for s in "rest:SIGILS_BLOOM=1" "harvest-a:SIGILS_BLOOM=1 SIGILS_HARVEST=1100" "harvest-b:SIGILS_BLOOM=1 SIGILS_HARVEST=2000" \
         "growing:" "empty:SIGILS_TAPS=${TAP_EMPTY:-196,670}@8" "tin:SIGILS_TAPS=${TAP_TIN:-340,670}@8"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-13} $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "garden_build: $n timed out" >&2
done
