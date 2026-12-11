#!/bin/sh
# Shoots Win's loot row and lockets (#462) on the hidden workspace: win_lockets.sh <name>. Never touches the audio server.
W=$(cd "$(dirname "$0")/../.." && pwd)
OUT=$W/design/shots/win-lockets
mkdir -p "$OUT"
n=${1:-after}
rm -f "$OUT/$n.png"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SCREEN=play SIGILS_END=win SIGILS_WIN_T=3 SIGILS_SHOT=$OUT/$n.png SIGILS_SHOT_AT=10 $W/target/release/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
for i in $(seq 1 40); do [ -f "$OUT/$n.png" ] && break; sleep 1; done
ls -la "$OUT"
