#!/usr/bin/env bash
# Shoots #857's idle hint (level 3) and #883's practice nudge (level 13) on the hidden special:shots workspace, silent.
# Usage: tools/shotrun/hint_883.sh   (writes design/shots/857/hint.png and design/shots/883/*.png)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
shoot() { # name outdir env...
  n=$1; out=$2; shift 2; mkdir -p "$out"; rm -f "$out/$n.png"; home=$(mktemp -d)
  hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$home SIGILS_BANK=50 SIGILS_STEP=0.05 SIGILS_SCREEN=play $* SIGILS_SHOT=$out/$n.png $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for _ in $(seq 90); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "hint_883: $n timed out" >&2
}
# level 3 dealt as seed 2, where the Fair move clears yellow (the goal); seed 1 has no yellow match at all
shoot hint "$root/design/shots/857" SIGILS_LEVEL=3 SIGILS_DEAL=2 SIGILS_SHOT_AT=${HINT_AT:-12}
# #883: level 13, seed 1: three swaps that make no goal progress (cells 1-2, 2-9, 4-5), then the nudge. "/" joins SIGILS_DRAG drags.
d1="78,238>137,238@3.0,3.4"; d2="137,238>137,297@9.0,9.4"; d3="255,238>314,238@15.0,15.4" # mockup (390x844) points of cells 1-2, 2-9, 4-5
shoot nudge-after "$root/design/shots/883" SIGILS_LEVEL=13 SIGILS_DRAG="'$d1/$d2/$d3'" SIGILS_SHOT_AT=${NUDGE_AT:-22}
shoot nudge-before "$root/design/shots/883" SIGILS_LEVEL=13 SIGILS_DRAG="'$d1/$d2'" SIGILS_SHOT_AT=${NUDGE_AT:-22}
shoot nudge-off "$root/design/shots/883" SIGILS_LEVEL=13 SIGILS_TUTORIAL=off SIGILS_DRAG="'$d1/$d2/$d3'" SIGILS_SHOT_AT=${NUDGE_AT:-22}
