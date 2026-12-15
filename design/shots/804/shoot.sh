#!/bin/zsh
# usage: shoot.sh name screen [extra env...]  -- runs the release build on the hidden workspace; run from the repo root
R=$(pwd)
out=$R/design/shots/804/$1.png
rm -f $out
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SHOT=$out SIGILS_SHOT_AT=10 SIGILS_SCREEN=$2 ${@:3} $R/target/release/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
for i in {1..40}; do [ -s $out ] && break; sleep 1; done
ls -la $out
