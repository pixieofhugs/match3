#!/bin/sh
# usage: shoot.sh <binary> <tag>, run from the worktree root; shots on the hidden workspace
B=$1; T=$2; D=$PWD/design/shots/841
shot() {
  n=$1; shift
  rm -f "$D/$n-$T.png"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SHOT=$D/$n-$T.png SIGILS_SHOT_AT=12 $* $B\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for i in $(seq 40); do [ -s "$D/$n-$T.png" ] && break; sleep 1; done
}
shot levelstart SIGILS_SCREEN=levelstart SIGILS_LEVEL=40
shot win SIGILS_END=win SIGILS_SEED=venus_flytrap
shot main SIGILS_SCREEN=main SIGILS_PAUSED=1
