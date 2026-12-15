#!/usr/bin/env bash
# Shoots building a home in the Barn (#448) from saved state: the cow stall's ghost, half paid, built and waiting for
# focus, the animal's arrival, and its naming. On the hidden special:shots workspace, silent.
# Usage: tools/shotrun/barn_home_448.sh [OUT_DIR]   (default design/shots/448)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/448}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); XP 450 is level 6, so the hen lives here and the stall is studied.
base="SIGILS_BANK=50 SIGILS_XP=450 SIGILS_SCREEN=barn"
for s in "b-build:build:2" "b-fill:fill:2" "b-built:built:2" "b-arrive:arrive:2.6" "b-name:arrive:5"; do
  IFS=: read -r n step at <<<"$s"; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base SIGILS_BARN=$step SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=$at $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "barn_home_448: $n timed out" >&2
  rm -rf "$home"
done
