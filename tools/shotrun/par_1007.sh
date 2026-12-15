#!/usr/bin/env bash
# Shoots #1007: par on level 13 (par 11 of 22); Win on level 6 (par 8), 12 and 5 left: LevelStart (full orb, bonus slot), the HUD orb above par, at par and below it, and Win with par beaten / not.
# Usage: tools/shotrun/par_1007.sh [OUT_DIR]   (default design/shots/1007)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/1007}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound.
base="SIGILS_BANK=50 SIGILS_LEVEL=13"
for s in "levelstart:SIGILS_SCREEN=levelstart" \
         "play_22:SIGILS_SCREEN=play" \
         "play_15:SIGILS_SCREEN=play SIGILS_MOVES=15" \
         "play_11:SIGILS_SCREEN=play SIGILS_MOVES=11" \
         "play_7:SIGILS_SCREEN=play SIGILS_MOVES=7" \
         "win_par:SIGILS_SCREEN=play SIGILS_END=win SIGILS_LEVEL=6 SIGILS_MOVES=12 SIGILS_STEP=0.016667 SIGILS_CLEARED=20,12,8,4,0,0 SIGILS_SHOT_AT=4.5" \
         "win_under:SIGILS_SCREEN=play SIGILS_END=win SIGILS_LEVEL=6 SIGILS_MOVES=5 SIGILS_STEP=0.016667 SIGILS_CLEARED=20,12,8,4,0,0 SIGILS_SHOT_AT=4.5"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$home $base SIGILS_SHOT_AT=${SHOT_AT:-8} $e SIGILS_SHOT=$out/$n.png $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "par_1007: $n timed out" >&2
done
