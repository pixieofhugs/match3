#!/usr/bin/env bash
# usage: shoot.sh PREFIX  (builds, shoots FocusDone with seal bonuses)
set -eu
root=$(cd "$(dirname "$0")/../../.." && pwd); out=$root/design/shots/845
cargo build -q --release -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_FOCUS_MIN=40: a 25-min default-preset session started 40 min ago, so it reads done (SEAL alone gives 15 min)
for s in "seal:SIGILS_SEAL=1"; do
  n=$1_${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$home SIGILS_BANK=50 SIGILS_XP=60 SIGILS_SCREEN=focusdone SIGILS_FOCUS_MIN=40 $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=12 $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "$n timed out" >&2
done
