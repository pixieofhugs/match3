#!/usr/bin/env bash
# Shoots #1162 on the hidden special:shots workspace, silent: level 3 won with SIGILS_MOVES (default 45) spare moves, at 2.0 / 4.0 / 5.8 s.
# Usage: tools/shotrun/finale_1162.sh [OUT_DIR] [PREFIX]   (default design/shots/1162, prefix after)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/1162}"); mkdir -p "$out"; pre=${2:-after}
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
base="SIGILS_BANK=50 SIGILS_SCREEN=play SIGILS_LEVEL=3 SIGILS_END=win SIGILS_MOVES=${SIGILS_MOVES:-45} SIGILS_STEP=0.016667"
for at in 2.0 4.0 5.8; do
  n=$pre-f$at; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base SIGILS_SHOT_AT=$at SIGILS_SHOT=$out/$n.png $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 90); do [ -s "$out/$n.png" ] && break; sleep 1; done
  rm -rf "$home"
  [ -s "$out/$n.png" ] || echo "finale_1162: $n timed out" >&2
done
