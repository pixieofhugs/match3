#!/usr/bin/env bash
# Shoots #532/#614: the Garden after a harvest (an empty "plant here" mound), the empty seed tin, and the Herbarium's locked ribbon,
# on the hidden special:shots workspace, silent, as JPG. Usage: tools/shotrun/garden_532.sh [OUT_DIR]   (default design/shots/532)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/532}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
for s in "emptied:SIGILS_SCREEN=garden SIGILS_GARDEN=3 SIGILS_MINT=4 SIGILS_BLOOM=1 SIGILS_TAPS=123,762@7:16" \
         "tin:SIGILS_SCREEN=potsheet SIGILS_MINT=4 SIGILS_KINDS=0:6" "herbarium:SIGILS_SCREEN=herbarium:4"; do
  n=${s%%:*}; r=${s#*:}; e=${r%:*}; at=${r##*:}; home=$(mktemp -d); png=$home/$n.png
  hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 $e SIGILS_SHOT=$png SIGILS_SHOT_AT=$at $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 60); do [ -s "$png" ] && break; sleep 1; done
  if [ -s "$png" ]; then sleep 1; magick "$png" -quality 88 "$out/$n.jpg"; else echo "garden_532: $n timed out" >&2; fi
  rm -rf "$home"
done
