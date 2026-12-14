#!/bin/sh
# usage: shot846.sh out.png
W=/home/pixieofhugs/Projects/match3/.claude/worktrees/agent-a3b89f0c0ecc5c532
rm -f "$1"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SHOT=$1 SIGILS_SHOT_AT=12 SIGILS_SCREEN=settings $W/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
for i in $(seq 60); do [ -s "$1" ] && break; sleep 1; done
sleep 1
ls -la "$1"
