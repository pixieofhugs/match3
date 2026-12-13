#!/usr/bin/env bash
# Shoots #301 (body charms and the break off the phone) at 405x720 on the hidden special:shots workspace, silent:
# Settings' "your charms" row, the editor, FocusRun with the garland (and after two taps on water), the cue after the
# cast, the nightlight, and the welcome back (and after answering water and walk).
# Usage: tools/shotrun/break_301.sh [OUT_DIR]   (default design/shots/301)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/301}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound
base="SIGILS_BANK=50"
for s in "settings:SIGILS_SCREEN=settings" "edit:SIGILS_SCREEN=bodycharms" \
         "focus:SIGILS_SCREEN=focusrun SIGILS_FOCUS_MIN=14" \
         "focus2:SIGILS_SCREEN=focusrun SIGILS_FOCUS_MIN=14 SIGILS_TAPS=\"71,672@7;71,672@9\"" \
         "cue:SIGILS_SCREEN=focusdone SIGILS_BREAK=cue SIGILS_TAPS=195,232@5" \
         "rest:SIGILS_SCREEN=focusdone SIGILS_BREAK=rest" \
         "back:SIGILS_SCREEN=breakover SIGILS_BREAK=back" \
         "back2:SIGILS_SCREEN=breakover SIGILS_BREAK=back SIGILS_TAPS=\"63,452@6;261,462@7\""; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-10} $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "break_301: $n timed out" >&2
done
