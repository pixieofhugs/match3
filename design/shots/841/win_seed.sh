#!/bin/sh
# usage: win_seed.sh <binary> <out.png> <seed_name>, Win with that seed on the hidden workspace
B=$1; O=$2; S=$3
rm -f "$O"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SHOT=$O SIGILS_SHOT_AT=12 SIGILS_END=win SIGILS_SEED=$S $B\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
for i in $(seq 40); do [ -s "$O" ] && break; sleep 1; done
ls -la "$O"
