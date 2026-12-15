#!/usr/bin/env bash
# Shoots #1085 (charm journeys) on the hidden special:shots workspace, silent: the break's cue at moon 3 with the People
# journey on offer (after the seal), and the same cue after a tap on its locket (the charm hangs on the break list).
# Usage: tools/shotrun/journey_1085.sh [OUT_DIR]   (default design/shots/1085)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/1085}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
base="SIGILS_BANK=50 SIGILS_LADDER=1 SIGILS_XP=80 SIGILS_TOLD=1 SIGILS_WATER=1 SIGILS_SCREEN=focusdone SIGILS_BREAK=cue"
for s in "offer:13:SIGILS_TAPS=\"195,232@5;267,572@9\"" "added:16:SIGILS_TAPS=\"195,232@5;267,572@9;195,612@12\""; do
  n=${s%%:*}; e=${s#*:}; at=${e%%:*}; e=${e#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-$at} $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "journey_1085: $n timed out" >&2
  rm -rf "$home"
done
