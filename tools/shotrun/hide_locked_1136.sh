#!/usr/bin/env bash
# Shoots #1136: LevelStart, the board and Win on a ladder save (nothing locked drawn) and on an old save, at level 1, plus levels 13 and 22.
# Usage: tools/shotrun/hide_locked_1136.sh [OUT_DIR]   (default design/shots/1136)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/1136}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound.
for who in "ladder:SIGILS_LADDER=1" "old:"; do
  for lv in 1 13 22; do
    for s in "start:SIGILS_SCREEN=levelstart" "board:SIGILS_SCREEN=play" "win:SIGILS_SCREEN=play SIGILS_END=win SIGILS_WIN_T=4 SIGILS_MOVES=5"; do
      n=${who%%:*}_L${lv}_${s%%:*}; e="SIGILS_BANK=50 ${who#*:} SIGILS_LEVEL=$lv ${s#*:}"; home=$(mktemp -d); rm -f "$out/$n.png"
      hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$home $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-5} $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
      for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
      [ -s "$out/$n.png" ] || echo "hide_locked_1136: $n timed out" >&2
      rm -rf "$home"
    done
  done
done
