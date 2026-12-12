#!/usr/bin/env bash
# Shoots wave 457's follow-ups (#472) on the hidden special:shots workspace, silent: Main's saving-paused pill, Feed
# (default and 9 kinds), BreakOver and Reunion's bubbles.
# Usage: tools/shotrun/wave457_fu.sh [OUT_DIR]   (default design/shots/wave457-fu)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/wave457-fu}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
for s in "main:SIGILS_SCREEN=main" "feed:SIGILS_SCREEN=feed SIGILS_GARDEN=3 SIGILS_BLOOM=1 SIGILS_FEED=2" "feed9:SIGILS_SCREEN=feed SIGILS_GARDEN=3 SIGILS_BLOOM=1 SIGILS_FEED=2 SIGILS_KINDS=9" "breakover:SIGILS_SCREEN=breakover" "reunion:SIGILS_SCREEN=reunion SIGILS_AWAY=1"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=2.5 $bin', { workspace = 'special:shots silent', float = true, size = '432 960' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "wave457_fu: $n timed out" >&2
done
