#!/usr/bin/env bash
# Shoots #898: FocusSetup's break list resting (4 picks, then 3 and "add"), with the tray open, and FocusRun with 3 picks.
# Usage: tools/shotrun/break_list_898.sh [OUT_DIR]   (default design/shots/898)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/898}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound.
# The last of four charms hangs at mock (294, 638): a tap takes it down (it falls into the tray, which opens), and the "add" slot takes its place.
base="SIGILS_BANK=50 SIGILS_SCREEN=focussetup"
for s in "four:" \
         "resting:SIGILS_TAPS='294,638@2;195,300@4'" \
         "tray:SIGILS_TAPS='294,638@2'" \
         "run:SIGILS_TAPS='294,638@2;195,300@3;195,797@4'"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$home $base SIGILS_SHOT_AT=${SHOT_AT:-8} $e SIGILS_SHOT=$out/$n.png $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "break_list_898: $n timed out" >&2
done
