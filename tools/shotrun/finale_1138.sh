#!/usr/bin/env bash
# Shoots #1138 on the hidden special:shots workspace, silent: level 3 won with 16 moves left, the finale at 0.9 / 2.4 / 3.2 / 4.0 / 5.0 s
# (SIGILS_STEP fixes the clock), after a skip tap, and a Win card that cleared 4 colours (stamps + sparks = the pay).
# Usage: tools/shotrun/spare_sparks_1138.sh [OUT_DIR]   (default design/shots/1138)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/1138}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
base="SIGILS_BANK=50 SIGILS_SCREEN=play SIGILS_LEVEL=3 SIGILS_END=win SIGILS_MOVES=16 SIGILS_STEP=0.016667"
for s in "f0.9:SIGILS_SHOT_AT=0.9" "f2.4:SIGILS_SHOT_AT=2.4" "f3.2:SIGILS_SHOT_AT=3.2" "f4.0:SIGILS_SHOT_AT=4.0" "f5.0:SIGILS_SHOT_AT=5.0" \
         "skip:SIGILS_TAPS=195,300@0.3 SIGILS_SHOT_AT=0.5" "card:SIGILS_SHOT_AT=9"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png";
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 90); do [ -s "$out/$n.png" ] && break; sleep 1; done
  rm -rf "$home"
  [ -s "$out/$n.png" ] || echo "spare_sparks_1138: $n timed out" >&2
done
