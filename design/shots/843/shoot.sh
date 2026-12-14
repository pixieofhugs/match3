#!/bin/sh
# usage: shoot.sh before|after  (run from the worktree root; shoots Create in each hand on the hidden workspace)
W=$(pwd)
for h in 0 1 2; do
  out=$W/design/shots/843/$1-hand$h.png; rm -f "$out"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_HAND=$h SIGILS_SHOT=$out SIGILS_SHOT_AT=12 SIGILS_SCREEN=create $W/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for i in $(seq 60); do [ -s "$out" ] && break; sleep 1; done
  sleep 1
done
ls design/shots/843
