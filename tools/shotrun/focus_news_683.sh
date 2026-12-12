#!/usr/bin/env bash
# Shoots #683 at level 29: FocusDone with Bumbleina's news of the barn, kitchen and caves (a full session settles in-run),
# and Main with the ready places glowing, on the hidden special:shots workspace, silent.
# Usage: tools/shotrun/focus_news_683.sh [OUT_DIR]   (default design/shots/683)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/683}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound. XP 30450 is level 29.
base="SIGILS_BANK=50 SIGILS_XP=30450"
for s in "focusdone:SIGILS_SCREEN=focusdone SIGILS_SEAL=1 SIGILS_BARN=0 SIGILS_KITCHEN=0 SIGILS_CAVES=20" \
         "main:SIGILS_SCREEN=main SIGILS_BARN=50 SIGILS_KITCHEN=30"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-13} $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "focus_news_683: $n timed out" >&2
done
