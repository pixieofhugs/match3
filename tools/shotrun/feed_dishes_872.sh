#!/usr/bin/env bash
# Shoots Feed with cooked dishes in the pantry (#872) on the hidden special:shots workspace, silent: the bowls, the dishes after the crops, a
# shortcake carried to her at 8/10, and the gift burst after it. Usage: tools/shotrun/feed_dishes_872.sh [OUT_DIR]
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/872}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
base="SIGILS_BANK=50 SIGILS_DISHES=1 SIGILS_FEED=8 SIGILS_SCREEN=feed SIGILS_STEP=0.016"
for s in "bowls:SIGILS_KINDS=3:12" "carry:SIGILS_CARRY=225,200@12,40:14" "fed:SIGILS_CARRY=225,200@12,13:15.5"; do
  n=${s%%:*}; r=${s#*:}; e=${r%:*}; at=${r##*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=$at $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 90); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "feed_dishes_872: $n timed out" >&2
  rm -rf "$home"
done
for f in "$out"/*.png; do magick "$f" -quality 88 "${f%.png}.jpg" && rm "$f"; done
