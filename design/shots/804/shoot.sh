#!/bin/zsh
# usage: shoot.sh name screen [extra env...]  -- runs the release build on the hidden workspace
D=/home/pixieofhugs/Projects/match3/.claude/worktrees/agent-a3484aae1b882a35f
out=$D/design/shots/804/$1.png
rm -f $out
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SHOT=$out SIGILS_SHOT_AT=10 SIGILS_SCREEN=$2 ${@:3} $D/target/release/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
for i in {1..40}; do [ -s $out ] && break; sleep 1; done
ls -la $out
