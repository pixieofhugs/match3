#!/usr/bin/env bash
# Shoots #1135 on the hidden special:shots workspace, silent: the first break's FocusDone with the seal uncast (lockets veiled), after
# a tap on a veiled locket (the seal breathes), and after the seal is cast (lockets lit), on a ladder save and on an old save.
# Usage: tools/shotrun/break_1135.sh [OUT_DIR]   (default design/shots/1135)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/1135}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
base="SIGILS_BANK=50 SIGILS_SCREEN=focusdone SIGILS_SEAL=1"
for s in "ladder-before:SIGILS_LADDER=1" "ladder-nudge:SIGILS_LADDER=1 SIGILS_TAPS=195,686@4" "ladder-after:SIGILS_LADDER=1 SIGILS_TAPS=195,206@3" \
         "old-before:" "old-after:SIGILS_TAPS=195,206@3"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-6} $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "break_1135: $n timed out" >&2
  rm -rf "$home"
done
