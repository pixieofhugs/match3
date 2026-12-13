#!/usr/bin/env bash
# Shoots the screens whose state or colour looks changed in #404 and #596, on the hidden special:shots workspace, silent.
# Usage: tools/shotrun/state_404.sh OUT_DIR BIN   (run once per build; name OUT_DIR before/ or after/)
set -eu
out=$(realpath -m "$1"); mkdir -p "$out"; bin=$2
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound.
base="SIGILS_BANK=50 SIGILS_STEP=0.0166666667 SIGILS_XP=30450 SIGILS_DAY=20000 SIGILS_WANT=kale"
for s in "focusrun:SIGILS_SCREEN=focusrun SIGILS_FOCUS_MIN=14" "create:SIGILS_SCREEN=create" "reunion:SIGILS_SCREEN=reunion" \
         "win:SIGILS_SCREEN=play SIGILS_LEVEL=3 SIGILS_END=win" "levelstart:SIGILS_SCREEN=levelstart SIGILS_LEVEL=20" \
         "focussetup:SIGILS_SCREEN=focussetup" "feed:SIGILS_SCREEN=feed" "herbarium:SIGILS_SCREEN=herbarium" \
         "controls:SIGILS_SCREEN=gallery SIGILS_GALLERY=controls" "controls2:SIGILS_SCREEN=gallery SIGILS_GALLERY=controls2"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-8} $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "state_404: $n timed out" >&2
done
