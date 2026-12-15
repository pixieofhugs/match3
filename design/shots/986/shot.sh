#!/bin/sh
# usage: shot.sh out.png [ENV=val ...]  (hidden workspace, SIGILS_BANK=50, silent; run from the repo root after cargo build)
# usual.png: shot.sh usual.png SIGILS_SCREEN=focusdone SIGILS_SEAL=1 SIGILS_SEALT=1 SIGILS_XP=385 SIGILS_TOLD=1
# woke.png:  shot.sh woke.png  SIGILS_SCREEN=focusdone SIGILS_SEAL=1 SIGILS_SEALT=1 SIGILS_XP=60
# bloom.png: shot.sh bloom.png SIGILS_SCREEN=focusdone SIGILS_SEAL=1 SIGILS_SEALT=1 SIGILS_XP=385 SIGILS_TOLD=1 SIGILS_GARDEN=3 SIGILS_BLOOM=1
# early.png: shot.sh early.png SIGILS_SCREEN=focusrun SIGILS_FOCUS_MIN=3 SIGILS_XP=385 SIGILS_TOLD=1 SIGILS_TAPS=272,752@4 SIGILS_SHOT_AT=9
O=$(pwd)/$1; shift
rm -f "$O"
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SHOT=$O SIGILS_SHOT_AT=8 $* $(pwd)/target/debug/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
for i in $(seq 120); do [ -s "$O" ] && break; sleep 1; done
sleep 1
ls -la "$O"
