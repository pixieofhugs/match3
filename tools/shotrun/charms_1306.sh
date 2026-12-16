#!/usr/bin/env bash
# Shoots #1306 on the hidden special:shots workspace, silent: the "her magic" Charms page on an empty week, a busy week,
# the tap card, and the journey sky (two stars of the move journey walked). SIGILS_BANK is a number, never a path.
# Usage: tools/shotrun/charms_1306.sh [OUT_DIR]   (default design/shots/1306)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/1306}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
for s in "empty-week:SIGILS_SCREEN=charms" \
         "busy-week:SIGILS_SCREEN=charms SIGILS_CHARMS=1" \
         "tap-card:SIGILS_SCREEN=charms SIGILS_CHARMS=1 SIGILS_TAPS=${CARD_TAP:-195,274}@4" \
         "journey-sky:SIGILS_SCREEN=charms SIGILS_CHARMS=2 SIGILS_XP=4000" \
         "main-locket:SIGILS_SCREEN=main SIGILS_TUTORIAL=off"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-6} $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "charms_1306: $n timed out" >&2
  rm -rf "$home"
done
