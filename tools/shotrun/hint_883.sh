#!/usr/bin/env bash
# Shoots #857's idle hint (level 3) and #883's practice nudge (level 12) on the hidden special:shots workspace, silent.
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
shoot hint "$root/design/shots/857" SIGILS_LEVEL=3 SIGILS_SHOT_AT=${HINT_AT:-12}
