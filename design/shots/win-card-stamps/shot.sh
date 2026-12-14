#!/bin/sh
# usage: shot.sh <label> <win_t>; shoots Win on a hidden workspace, test bank, silent.
W=$(git rev-parse --show-toplevel); OUT=$W/design/shots/win-card-stamps/$1.png; rm -f "$OUT"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_END=win SIGILS_SEED=strawberry SIGILS_WIN_T=$2 SIGILS_SHOT_AT=12 SIGILS_SHOT=$OUT $W/target/release/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
for i in $(seq 90); do [ -s "$OUT" ] && break; sleep 1; done; ls "$OUT"
