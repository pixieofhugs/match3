#!/usr/bin/env bash
# Shoots Feed's drag (#617) on the hidden special:shots workspace, silent: carrying a bowl's food with the mirror
# glowing, a drop on the mirror (the spoonful on its way), and a drop elsewhere (the food floating home).
# SIGILS_CARRY="x,y@t0,t1" presses the picked bowl at t0, drags to mockup (x,y), lets go at t1.
# Usage: tools/shotrun/feed_drag_617.sh [OUT_DIR]   (default design/shots/617)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/617}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
base="SIGILS_BANK=50 SIGILS_KINDS=3 SIGILS_SCREEN=feed SIGILS_STEP=0.016"
for s in "carrying:SIGILS_CARRY=225,200@3,30:4" "fed:SIGILS_CARRY=225,200@3,5:6.3" "home:SIGILS_CARRY=90,500@3,5:5.15"; do
  n=${s%%:*}; r=${s#*:}; e=${r%:*}; at=${r##*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=$at $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "feed_drag_617: $n timed out" >&2
  rm -rf "$home"
done
for f in "$out"/*.png; do magick "$f" -quality 88 "${f%.png}.jpg" && rm "$f"; done
