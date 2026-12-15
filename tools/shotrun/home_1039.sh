#!/usr/bin/env bash
# Shoots #1039: the homecoming card (numbers are a fresh test save's).
# Usage: tools/shotrun/home_1039.sh [OUT_DIR]   (default design/shots/1039)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/1039}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
for s in "home_card:SIGILS_BANK=50 SIGILS_WINS=100 SIGILS_SCREEN=home"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$home $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-5} $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "home_1039: $n timed out" >&2
done
