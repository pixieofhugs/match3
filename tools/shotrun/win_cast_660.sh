#!/usr/bin/env bash
# Shoots #660 on the hidden special:shots workspace, silent: Win pinned (SIGILS_WIN_T) at the issue's beats, plus the
# settled frame from a live run, and a strip of the beats.
# Usage: tools/shotrun/win_cast_660.sh [OUT_DIR]   (default design/shots/660)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/660}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound
base="SIGILS_BANK=50 SIGILS_SCREEN=play SIGILS_END=win"
beats="0.2 0.3 0.4 0.5 0.6 0.75 1.0 4.0"
for s in $(for b in $beats; do echo "t$b:SIGILS_WIN_T=$b"; done) "settled:"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-12} $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "win_cast_660: $n timed out" >&2
done
montage $(for b in $beats; do echo "-label ${b}s $out/t$b.png"; done) -tile 8x1 -geometry 270x480+4+4 -background '#111' -fill white "$out/beats.jpg"
