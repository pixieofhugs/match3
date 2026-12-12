#!/usr/bin/env bash
# Shoots the Barn screen (#438) at level 29 (hen, cow and bees awake, the sheep asleep) after 50 lit focus minutes: at rest on the cow
# with milk waiting, the hen, a dark lantern (no sun), the opening from Main, and the collect moment, on the hidden special:shots workspace, silent.
# Usage: tools/shotrun/barn_build.sh [OUT_DIR]   (default design/shots/barn-build)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/barn-build}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound. XP 30450 is level 29.
base="SIGILS_BANK=50 SIGILS_XP=30450"
cow="SIGILS_BARN=50 SIGILS_SCREEN=barn SIGILS_TAPS=120,648@8"
for s in "rest:$cow" "hen:SIGILS_BARN=50 SIGILS_SCREEN=barn" "dark:SIGILS_SCREEN=barn" \
         "open-a:SIGILS_BARN=50 SIGILS_SCREEN=main SIGILS_TAPS=335,530@8 SIGILS_PAGE_T=0.35" "open-b:SIGILS_BARN=50 SIGILS_SCREEN=main SIGILS_TAPS=335,530@8 SIGILS_PAGE_T=0.7" \
         "open-c:SIGILS_BARN=50 SIGILS_SCREEN=main SIGILS_TAPS=335,530@8 SIGILS_PAGE_T=1.1" \
         "collect-a:$cow SIGILS_COLLECT=1000" "collect-b:$cow SIGILS_COLLECT=1900" "collect-c:$cow SIGILS_COLLECT=2350"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-13} $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "barn_build: $n timed out" >&2
done
