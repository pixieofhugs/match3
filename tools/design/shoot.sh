#!/bin/bash
# shoot.sh <out.png> <env...> : run the game on the hidden workspace, wait for the PNG
out=$1; shift
BIN=/home/pixieofhugs/Projects/match3/.claude/worktrees/design-lantern/target/release/starshinesigils
rm -f "$out"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SHOT_AT=${AT:-6} SIGILS_SHOT=$out $* $BIN\", {workspace=\"special:shots silent\", float=true, size=\"585 1266\"})" >/dev/null
for i in $(seq 60); do [ -s "$out" ] && sleep 0.5 && exit 0; sleep 0.5; done; echo "timeout $out"
