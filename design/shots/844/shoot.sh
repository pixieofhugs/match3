#!/bin/sh
# usage: shoot.sh before|after  (binary at target/release/starshinesigils, run on the hidden workspace)
W=$(cd "$(dirname "$0")/../../.." && pwd)
OUT=$W/design/shots/844
T=$1
for sz in "405 720" "390 844"; do
  tag=$(echo $sz | tr ' ' x)
  for scr in focusrun focussetup; do
    f=$OUT/$T-$scr-$tag.png
    rm -f $f
    hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_FOCUS_MIN=14 SIGILS_SHOT=$f SIGILS_SHOT_AT=12 SIGILS_SCREEN=$scr $W/target/release/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"$sz\"})" >/dev/null
    for i in $(seq 1 40); do [ -f $f ] && break; sleep 1; done
    sleep 1
  done
done
ls $OUT
