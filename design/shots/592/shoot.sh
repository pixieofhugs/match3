#!/usr/bin/env bash
# #592 shots on the hidden Hyprland workspace. Run from the worktree root: design/shots/592/shoot.sh <name> <env...>
set -u
R=$(pwd)
name=$1; shift
out="$R/design/shots/592/$name.png"
rm -f "$out"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SHOT=$out SIGILS_SHOT_AT=10 $* $R/target/release/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
for _ in $(seq 90); do [ -s "$out" ] && break; sleep 0.5; done
ls -la "$out"
