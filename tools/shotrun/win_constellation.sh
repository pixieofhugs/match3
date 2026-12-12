#!/usr/bin/env bash
# Shoots Win's constellation entrance (#359) at 0.3, 0.6, 0.9 and 1.3 s in, on the hidden special:shots workspace, silent.
# SIGILS_WIN_T pins Win's clock (and its parts) at t.
# Usage: tools/shotrun/win_constellation.sh [OUT_DIR]   (default design/shots/win-constellation)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/win-constellation}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
for t in 0.3 0.6 0.9 1.3; do
  n=win-t$t; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 SIGILS_SCREEN=play SIGILS_END=win SIGILS_WIN_T=$t SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=9 $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "win_constellation: $n timed out" >&2
done
