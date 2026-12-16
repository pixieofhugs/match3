#!/usr/bin/env bash
# Shoots #1304: FocusSetup's "we're doing" chip and the shelf sheet (resting, hold ring mid-fill, the 5th charm's shake,
# edit mode, the edit card, two frames of the ghost hand's tutorial), on the hidden workspace.
# Usage: tools/shotrun/focus_sheet_1304.sh [OUT_DIR]   (default design/shots/1304)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/1304}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound.
# Mock px: the chip (195, 509); the sheet's tiles (15 with water and breathe picked but hidden, 5 across, 3 rows): stretch (120, 501), tidy (270, 501), the pencil (350, 428).
# A tap at the sheet's handle (195, 404) skips the first-open tutorial; DRAG holds a finger down ("x,y>x,y@from,to").
open="195,509@3"; skip="195,404@4.2"
base="SIGILS_BANK=50 SIGILS_SCREEN=focussetup"
for s in "chip:6:" \
         "sheet:6:SIGILS_TAPS='$open;$skip'" \
         "focus:6.2:SIGILS_TAPS='$open;$skip' SIGILS_DRAG='270,501>270,501@5,9'" \
         "shake:5.15:SIGILS_TAPS='$open;$skip;270,501@5'" \
         "edit:6:SIGILS_TAPS='$open;$skip;350,428@5'" \
         "card:7.2:SIGILS_TAPS='$open;$skip;350,428@5;270,501@5.8'" \
         "tutorial1:5.0:SIGILS_TAPS='$open'" \
         "tutorial2:6.8:SIGILS_TAPS='$open'"; do
  n=${s%%:*}; r=${s#*:}; at=${r%%:*}; e=${r#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$home $base SIGILS_SHOT_AT=$at $e SIGILS_SHOT=$out/$n.png $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "focus_sheet_1304: $n timed out" >&2
  rm -rf "$home"
done
