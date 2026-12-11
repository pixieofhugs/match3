#!/usr/bin/env bash
# Shoots the four screens that wear the mirror frame (#432) on the hidden special:shots workspace, silent.
# Usage: tools/shotrun/mirror_more.sh [OUT_DIR]   (default design/shots/mirror-more)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/mirror-more}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
for s in bloom breakover reunion startergift; do
  home=$(mktemp -d); rm -f "$out/$s.png"
  # SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound
  hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 SIGILS_SCREEN=$s SIGILS_GARDEN=3 SIGILS_BLOOM=1 SIGILS_AWAY=1 SIGILS_SHOT=$out/$s.png SIGILS_SHOT_AT=2.5 $bin', { workspace = 'special:shots silent', float = true, size = '432 960' })"
  for _ in $(seq 60); do [ -s "$out/$s.png" ] && break; sleep 1; done
  [ -s "$out/$s.png" ] || echo "mirror_more: $s timed out" >&2
done
