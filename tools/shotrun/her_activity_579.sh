#!/usr/bin/env bash
# Shoots #579: Main with a plant growing (she waters) and with a dish cooking (she stirs), 405x720 on the hidden
# special:shots workspace, silent (SIGILS_BANK is a number, so the real save is untouched).
# Usage: tools/shotrun/her_activity_579.sh [OUT_DIR]   (default design/shots/579)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/579}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
for s in "main-plant:SIGILS_GARDEN=3" "main-dish:SIGILS_KITCHEN=0"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$home SIGILS_BANK=50 SIGILS_XP=800 $e SIGILS_SCREEN=main SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-6} $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "her_activity_579: $n timed out" >&2
done
