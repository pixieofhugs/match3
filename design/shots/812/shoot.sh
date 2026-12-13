#!/bin/sh
# Kitchen with two ready dishes: the ghost finger teaching the sweep (#812). Run from the worktree root.
R=$(pwd)
for at in 2; do
rm -f "$R/design/shots/812/kitchen-sweep-ghost-$at.png"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_XP=9000 SIGILS_WINS=60 SIGILS_PAGE_T=1.9 SIGILS_KITCHEN=99 SIGILS_SCREEN=kitchen SIGILS_SHOT=$R/design/shots/812/kitchen-sweep-ghost-$at.png SIGILS_SHOT_AT=$at $R/target/release/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
for i in $(seq 60); do [ -f "$R/design/shots/812/kitchen-sweep-ghost-$at.png" ] && break; sleep 1; done
done
