#!/usr/bin/env bash
# Shoots #651 on the hidden special:shots workspace, silent: FocusDone's spell waiting to be cast, the cast pinned at
# 0.35 s (release) and 0.6 s ("+n"), the after state from a real tap on the circle, and FocusSetup without the seal.
# Usage: tools/shotrun/last_cast_651.sh [OUT_DIR]   (default design/shots/651)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/651}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound
base="SIGILS_BANK=50"
for s in "waiting:SIGILS_SCREEN=focusdone SIGILS_SEAL=1" \
         "cast-035:SIGILS_SCREEN=focusdone SIGILS_SEAL=1 SIGILS_SEALT=0.35" \
         "cast-060:SIGILS_SCREEN=focusdone SIGILS_SEAL=1 SIGILS_SEALT=0.6" \
         "after:SIGILS_SCREEN=focusdone SIGILS_SEAL=1 SIGILS_TAPS=195,232@8" \
         "setup:SIGILS_SCREEN=focussetup"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-13} $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "last_cast_651: $n timed out" >&2
done
