#!/usr/bin/env bash
# Shoots Feed's full-heart gift as a satchel charm (#436) on the hidden special:shots workspace, silent: the parcel, then the charm she made.
# Usage: tools/shotrun/gift_436.sh [OUT_DIR]
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/436}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
base="SIGILS_BANK=50 SIGILS_DISHES=1 SIGILS_FEED=8 SIGILS_WINS=40 SIGILS_XP=100000 SIGILS_SCREEN=feed SIGILS_STEP=0.016"
for s in "parcel:SIGILS_CARRY=225,200@12,13:15.2" "charm:SIGILS_CARRY=225,200@12,13:16.5"; do
  n=${s%%:*}; r=${s#*:}; e=${r%:*}; at=${r##*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=$at $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 90); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "gift_436: $n timed out" >&2
  rm -rf "$home"
done
for f in "$out"/*.png; do magick "$f" -quality 88 "${f%.png}.jpg" && rm "$f"; done
