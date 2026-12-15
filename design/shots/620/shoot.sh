#!/bin/sh
# Shoots Settings on the hidden workspace (silent, SIGILS_BANK=50). Run from the repo root after cargo build --release.
R=$(pwd)
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_SCREEN=settings SIGILS_SHOT=$R/design/shots/620/settings.png SIGILS_SHOT_AT=12 $R/target/release/starshinesigils\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})"
