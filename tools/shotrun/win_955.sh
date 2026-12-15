#!/usr/bin/env bash
# Shoots #955/#963/#979/#981: Win with moves in the bank (home locket, 4+ stamps), an empty bank (focus plate), and mint 3 (live plant locket), plus LevelStart on an empty bank.
# Usage: tools/shotrun/win_955.sh [OUT_DIR]   (default design/shots/955)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/955}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound.
for s in "win_dead:SIGILS_BANK=50 SIGILS_LEVEL=6 SIGILS_SCREEN=play SIGILS_END=win SIGILS_WIN_T=4" \
         "win_live:SIGILS_BANK=50 SIGILS_MINT=3 SIGILS_LEVEL=6 SIGILS_SCREEN=play SIGILS_END=win SIGILS_WIN_T=4" \
         "win_empty_bank:SIGILS_BANK=0 SIGILS_LEVEL=6 SIGILS_SCREEN=play SIGILS_END=win SIGILS_WIN_T=4" \
         "levelstart_empty_bank:SIGILS_BANK=0 SIGILS_LEVEL=6 SIGILS_SCREEN=levelstart"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$home $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-8} $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "win_955: $n timed out" >&2
done
