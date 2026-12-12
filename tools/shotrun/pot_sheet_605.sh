#!/usr/bin/env bash
# Shoots Plant a seed (#605) with 0, 1 and 5 seed kinds, on the hidden special:shots workspace, silent.
# Usage: tools/shotrun/pot_sheet_605.sh [OUT_DIR]   (default design/shots/605)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/605}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
for s in empty:0 one:1 several:5; do
  n=${s%%:*}; k=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 SIGILS_SCREEN=potsheet SIGILS_MINT=4 SIGILS_KINDS=$k SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-6} $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "pot_sheet_605: $n timed out" >&2
done
