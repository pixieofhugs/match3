#!/usr/bin/env bash
# Shoots the Feed odds sheet (#447) open (odds.jpg) and the "?" locket closed (odds-closed.jpg) on the hidden special:shots workspace, silent.
# Usage: tools/shotrun/odds_447.sh [OUT_DIR]
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/447}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
home=$(mktemp -d)
shoot() { # name, taps
  rm -f "$out/$1.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 SIGILS_SCREEN=feed SIGILS_STEP=0.016 SIGILS_TAPS=$2 SIGILS_SHOT=$out/$1.png SIGILS_SHOT_AT=12 $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 90); do [ -s "$out/$1.png" ] && break; sleep 1; done
  [ -s "$out/$1.png" ] || echo "odds_447: $1 timed out" >&2
  magick "$out/$1.png" -quality 88 "$out/$1.jpg" && rm "$out/$1.png"
}
shoot odds 298,434@10
shoot odds-closed ''
rm -rf "$home"
