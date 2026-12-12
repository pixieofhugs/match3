#!/usr/bin/env bash
# Shoots a fixed set of screens with a pinned env, for before/after pixel diffs of a no-look-change refactor (#329, #400),
# on the hidden special:shots workspace, silent. Diff two runs with: compare -metric AE a.png b.png null:
# Usage: tools/shotrun/theme_329.sh OUT_DIR [BIN]   (BIN defaults to this tree's release build)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "$1"); mkdir -p "$out"
bin=${2:-}
if [ -z "$bin" ]; then
  cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
  bin=$root/target/release/starshinesigils
fi
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound. XP 30450 is level 29.
# SIGILS_STEP pins the clock to frames, so one build shoots the same pixels twice.
base="SIGILS_BANK=50 SIGILS_STEP=0.0166666667 SIGILS_XP=30450 SIGILS_DAY=20000 SIGILS_WANT=kale"
for s in "main:SIGILS_SCREEN=main" "board:SIGILS_SCREEN=play SIGILS_LEVEL=3" "levelstart:SIGILS_SCREEN=levelstart" \
         "focussetup:SIGILS_SCREEN=focussetup" "focusrun:SIGILS_SCREEN=focusrun SIGILS_FOCUS_MIN=14" "focusdone:SIGILS_SCREEN=focusdone" \
         "garden:SIGILS_SCREEN=garden SIGILS_GARDEN=3 SIGILS_MINT=4 SIGILS_BLOOM=1" "barn:SIGILS_SCREEN=barn SIGILS_BARN=50" \
         "caves:SIGILS_SCREEN=caves SIGILS_CAVES=50" "feed:SIGILS_SCREEN=feed" "settings:SIGILS_SCREEN=settings" \
         "potsheet:SIGILS_SCREEN=potsheet" "herbarium:SIGILS_SCREEN=herbarium" "journal:SIGILS_SCREEN=journal SIGILS_JOURNAL=4" \
         "reunion:SIGILS_SCREEN=reunion" "create:SIGILS_SCREEN=create" "apps:SIGILS_SCREEN=apps" "bloom:SIGILS_SCREEN=bloom"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-8} $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "theme_329: $n timed out" >&2
done
