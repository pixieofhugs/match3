#!/usr/bin/env bash
# Shoots the Kitchen screen (#434) at level 5 (three burners): pumpkin soup ready on burner 1, shortcake cooking on 2,
# setting a pot of corn and milk (a new recipe "?"), the cooking moment, the dinner moment, the recipe book and the
# opening from Main, on the hidden special:shots workspace, silent, on the SIGILS_STEP clock.
# Usage: tools/shotrun/kitchen_build.sh [OUT_DIR]   (default design/shots/kitchen-build)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/kitchen-build}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound. XP 800 is level 5.
base="SIGILS_BANK=50 SIGILS_XP=800 SIGILS_KITCHEN=10 SIGILS_STEP=0.016"
kit="SIGILS_SCREEN=kitchen"
set_new="$kit SIGILS_KSEL=corn,milk"
open="SIGILS_SCREEN=main SIGILS_TAPS=149,530@8"
for s in "rest:$kit" "cooking:$kit SIGILS_TAPS=120,648@8" "setpot:$set_new" \
         "cook-a:$set_new SIGILS_KMOMENT=700" "cook-b:$set_new SIGILS_KMOMENT=1500" "cook-c:$set_new SIGILS_KMOMENT=2600" "cook-d:$set_new SIGILS_KMOMENT=3400" \
         "dinner-a:$kit SIGILS_KMOMENT=500" "dinner-b:$kit SIGILS_KMOMENT=1200" "dinner-c:$kit SIGILS_KMOMENT=1800" "dinner-d:$kit SIGILS_KMOMENT=3200" \
         "book:$kit SIGILS_KBOOK=1" "book-pick:$kit SIGILS_KBOOK=1 SIGILS_TAPS=121,200@8" \
         "open-a:$open SIGILS_PAGE_T=0.35" "open-b:$open SIGILS_PAGE_T=0.7" "open-c:$open SIGILS_PAGE_T=1.1"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-13} $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "kitchen_build: $n timed out" >&2
done
