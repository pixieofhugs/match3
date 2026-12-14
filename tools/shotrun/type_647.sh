#!/bin/bash
# Shoots screens on the hidden workspace for #647 (font roles). Run from the repo root.
# Usage: tools/shotrun/type_647.sh <out dir> <binary> <hand> [screen...]
# <hand> is SIGILS_HAND (0 Schoolbell, 1 Hi Melody, 2 Gochi Hand), or "-" for none (a build from before #647).
# A screen is a SIGILS_SCREEN name, or name+tag:VAR=VAL,VAR2=VAL for a variant with more env. Default: every screen.
R=$(pwd)
OUT=$1 BIN=$2 HAND=$3
shift 3
ALL="main levelstart play pause settings bodycharms focussetup apps focusrun focusdone potsheet bloom feed herbarium
garden barn caves kitchen house map journal reunion create bankempty breakover sky fall hatch name who breathe cast
play+win:SIGILS_END=win play+lose:SIGILS_END=lose"
[ $# -eq 0 ] && set -- $ALL
case $OUT in /*) ;; *) OUT=$R/$OUT ;; esac
mkdir -p "$OUT"
for s in "$@"; do
  name=${s%%:*}
  extra=""
  [ "$s" != "$name" ] && extra=$(echo "${s#*:}" | tr ',' ' ')
  f="$OUT/$name.png"
  rm -f "$f"
  h=""
  [ "$HAND" != "-" ] && h="SIGILS_HAND=$HAND"
  hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 $h $extra SIGILS_SCREEN=${name%%+*} SIGILS_SHOT=$f SIGILS_SHOT_AT=10 $BIN\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for i in $(seq 1 40); do
    [ -f "$f" ] && break
    sleep 0.5
  done
  sleep 0.5
  [ -f "$f" ] && echo "ok $f" || echo "MISSING $f"
done
