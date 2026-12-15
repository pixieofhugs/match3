#!/usr/bin/env bash
# Shoots #1134: FocusSetup on a fresh ladder save, after the Ward wake, and on an old save. Hidden workspace.
# Usage: tools/shotrun/simple_focus_1134.sh [OUT_DIR]   (default design/shots/1134)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/1134}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
base="SIGILS_BANK=50 SIGILS_SCREEN=focussetup SIGILS_NO_ACCESS=1"
for s in "fresh:SIGILS_LADDER=1" "ward:SIGILS_LADDER=1 SIGILS_WARD=1" "old:"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$home $base $e SIGILS_SHOT_AT=${SHOT_AT:-8} SIGILS_SHOT=$out/$n.png $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "simple_focus_1134: $n timed out" >&2
  rm -rf "$home"
done
