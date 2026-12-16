#!/usr/bin/env bash
# Shoots petting (#1250): hearts mid-pet on the Barn's hen and on a growing Garden plant, on the hidden special:shots workspace, silent.
# SIGILS_PET=0 fires a pet on slot 0 at 11.8 s; the shot lands at 12. Usage: tools/shotrun/petting_1250.sh [OUT_DIR]   (default design/shots/petting-1250)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/petting-1250}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
base="SIGILS_BANK=50 SIGILS_PET=0"
for s in "hen:SIGILS_SCREEN=barn SIGILS_XP=30450 SIGILS_ANIMALS=hen:full,cow:lit" \
         "plant:SIGILS_SCREEN=garden SIGILS_GARDEN=3 SIGILS_MINT=4 SIGILS_POTS=pumpkin,bok_choy,kale"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=12 $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "petting_1250: $n timed out" >&2
  rm -rf "$home"
done
