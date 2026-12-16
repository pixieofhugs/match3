#!/usr/bin/env bash
# Shoots the Caves screen (#439) at level 29 after 50 focus minutes, every nook grown: the two ledges, harvesting a
# ripe mushroom from the moss, the opening from Main, and the charm bench moment (the uses bloom, the starlight pours, the charm bursts),
# on the hidden special:shots workspace, silent.
# Usage: tools/shotrun/caves_build.sh [OUT_DIR]   (default design/shots/caves-build)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/caves-build}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound. XP 30450 is level 29.
base="SIGILS_BANK=50 SIGILS_XP=30450 SIGILS_CAVES=50"
cave="SIGILS_SCREEN=caves"
open="SIGILS_SCREEN=main SIGILS_TAPS=242,530@8"
for s in "rest:$cave" "mushroom:$cave SIGILS_TAPS=272,459@8" \
         "open-a:$open SIGILS_PAGE_T=0.35" "open-b:$open SIGILS_PAGE_T=0.7" "open-c:$open SIGILS_PAGE_T=1.1" \
         "magic-a:$cave SIGILS_MAGIC=1000" "magic-b:$cave SIGILS_MAGIC=2400" "magic-c:$cave SIGILS_MAGIC=3150" "magic-d:$cave SIGILS_MAGIC=3500"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-13} $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "caves_build: $n timed out" >&2
done
