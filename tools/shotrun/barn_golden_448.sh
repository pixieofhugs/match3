#!/usr/bin/env bash
# Shoots the Barn's golden egg (#448) from saved state: the hatch-or-pantry choice, the kept egg in its nest, the hatch and the shimmer chick.
# Usage: tools/shotrun/barn_golden_448.sh [OUT_DIR]   (default design/shots/448)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/448}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); XP 450 is level 6, so the hen lives here.
base="SIGILS_BANK=50 SIGILS_XP=450 SIGILS_SCREEN=barn"
for s in "b-golden:golden:2" "b-egg:egg:2" "b-hatch:hatch:1.7" "b-shimmer-chick:shimmer-chick:2"; do
  IFS=: read -r n step at <<<"$s"; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base SIGILS_BARN=$step SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=$at $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "barn_golden_448: $n timed out" >&2
  rm -rf "$home"
done
