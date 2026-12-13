#!/bin/sh
# Frame strips of every break and use effect (#725): one gallery launch per pinned clock on the hidden
# workspace, then strip.py picks each effect's frames. Usage: fx_725.sh <out-dir> (SIGILS_BANK runs are silent).
W=$(cd "$(dirname "$0")/../.." && pwd)
OUT=${1:?out dir}
mkdir -p "$OUT/raw"
n=0
for i in $(seq 0 44); do
  t=$(awk "BEGIN{printf \"%.2f\", $i*0.05}")
  [ -f "$OUT/raw/$t.png" ] && continue
  hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_GALLERY=fx SIGILS_FX_T=$t SIGILS_SHOT=$OUT/raw/$t.png SIGILS_SHOT_AT=3 $W/target/release/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"540 960\"})" >/dev/null
  n=$((n+1))
  [ $((n % 6)) -eq 0 ] && sleep 6
done
sleep 8
ls "$OUT/raw" | wc -l
