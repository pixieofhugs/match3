#!/usr/bin/env bash
# Shoots the Feed odds sheet (#447): taps the small "?" beside the gift on the hidden special:shots workspace, silent.
# Usage: tools/shotrun/odds_447.sh [OUT_DIR]
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/447}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
home=$(mktemp -d); rm -f "$out/odds.png"
hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 SIGILS_SCREEN=feed SIGILS_STEP=0.016 SIGILS_TAPS=298,434@10 SIGILS_SHOT=$out/odds.png SIGILS_SHOT_AT=12 $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
for _ in $(seq 90); do [ -s "$out/odds.png" ] && break; sleep 1; done
[ -s "$out/odds.png" ] || echo "odds_447: timed out" >&2
rm -rf "$home"
magick "$out/odds.png" -quality 88 "$out/odds.jpg" && rm "$out/odds.png"
