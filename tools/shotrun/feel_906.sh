#!/usr/bin/env bash
# Shoots #906 on the hidden special:shots workspace, silent: FocusDone with the daily feel check-in showing, after a face
# is tapped (gone), and after a tap elsewhere (gone). Each run gets a fresh HOME, so the day's check-in is still due.
# Usage: tools/shotrun/feel_906.sh [OUT_DIR]   (default design/shots/906)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/906}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
base="SIGILS_BANK=50 SIGILS_SCREEN=focusdone"
for s in "asked:" "answered:SIGILS_TAPS=267,572@5" "dismissed:SIGILS_TAPS=195,300@5"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-8} $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "feel_906: $n timed out" >&2
done
