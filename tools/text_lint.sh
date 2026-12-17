#!/usr/bin/env bash
# Text lint report (#1520): shoots the text_401.sh screens with SIGILS_TEXT_LINT=1 and the stress env, then summarises
# overlaps and edge spills from the rects files saved beside each shot. Non-blocking: always exits 0. Needs a display.
# Usage: tools/text_lint.sh [OUT_DIR]   (window size is the default one)
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
out=$(realpath -m "${1:-${TMPDIR:-/tmp}/text_lint}"); mkdir -p "$out"
log="$out/lint.log"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# same screens and pinned env as tools/shotrun/text_401.sh, but run directly (no Hyprland special workspace); stderr goes to the log
base="SIGILS_TEXT_LINT=1 SIGILS_BANK=9999 SIGILS_GEMS=999 SIGILS_STEP=0.0166666667 SIGILS_XP=30450 SIGILS_DAY=20000 SIGILS_WANT=kale ${EXTRA:-}"
: > "$log"
for s in "main:SIGILS_SCREEN=main" "board:SIGILS_SCREEN=play SIGILS_LEVEL=3" "levelstart:SIGILS_SCREEN=levelstart" \
         "focussetup:SIGILS_SCREEN=focussetup" "focusrun:SIGILS_SCREEN=focusrun SIGILS_FOCUS_MIN=14" "focusdone:SIGILS_SCREEN=focusdone" \
         "garden:SIGILS_SCREEN=garden SIGILS_GARDEN=3 SIGILS_MINT=4 SIGILS_BLOOM=1" "barn:SIGILS_SCREEN=barn SIGILS_BARN=50" \
         "caves:SIGILS_SCREEN=caves SIGILS_CAVES=50" "kitchen:SIGILS_SCREEN=kitchen" "feed:SIGILS_SCREEN=feed" "settings:SIGILS_SCREEN=settings" \
         "herbarium:SIGILS_SCREEN=herbarium" "journal:SIGILS_SCREEN=journal SIGILS_JOURNAL=4" \
         "reunion:SIGILS_SCREEN=reunion" "create:SIGILS_SCREEN=create" "apps:SIGILS_SCREEN=apps" "bloom:SIGILS_SCREEN=bloom" \
         "pause:SIGILS_SCREEN=pause SIGILS_LEVEL=3" "startergift:SIGILS_SCREEN=cast" "bankempty:SIGILS_SCREEN=bankempty" \
         "breakover:SIGILS_SCREEN=breakover" "win:SIGILS_END=win SIGILS_LEVEL=3" "lose:SIGILS_END=lose SIGILS_LEVEL=3"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d)
  # shellcheck disable=SC2086
  env HOME="$home" SIGILS_TASK="fold the laundry mountain" $base $e SIGILS_SHOT="$out/$n.png" SIGILS_SHOT_AT=${SHOT_AT:-8} timeout 90 "$bin" >>"$log" 2>&1 || echo "text_lint: $n did not finish" >&2
  rm -rf "$home"
done
# the game prints each finding to stderr when it saves the shot; the rects are kept beside the shots (*.png.rects.tsv)
grep '^text_lint ' "$log" | sort -u
echo "text_lint: $(grep -c '^text_lint ' "$log") finding(s) over $(ls "$out"/*.png.rects.tsv 2>/dev/null | wc -l) screens (non-blocking)"
exit 0
