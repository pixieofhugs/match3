#!/usr/bin/env bash
# Usage: shoot.sh [prefix]. Games open on the hidden Hyprland special:shots workspace, never on the current display.
# Both sessions run with a memory-only bank. An optional BIN points at a build of this revision.
set -euo pipefail
cd "$(dirname "$0")/../../.."
out=$PWD/design/shots/845
prefix=${1:-after}
if [[ -z ${BIN:-} ]]; then
    cargo build -q --release -p starshinesigils
    BIN=$(realpath "${CARGO_TARGET_DIR:-target}/release/starshinesigils")
fi

capture() {
    local name=$1 png
    shift
    png=$out/${prefix}_$name.png
    rm -f "$png"
    hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_XP=60 SIGILS_NOMUSIC=1 SIGILS_STEP=0.033333 SIGILS_SHOT=$png $* $BIN\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
    for _ in $(seq 60); do [ -s "$png" ] && break; sleep 1; done
    [ -s "$png" ] || echo "$name timed out" >&2
}

# A full 25-minute session before the seal opens, with first-session and daily bonuses.
capture seal SIGILS_SCREEN=focusdone SIGILS_FOCUS_MIN=40 SIGILS_SHOT_AT=5
# End a session early through its normal locket. The twelve focused minutes pay without a bonus.
capture plain SIGILS_SCREEN=focusrun SIGILS_FOCUS_MIN=12 SIGILS_TAPS=272,752@2 SIGILS_SHOT_AT=5
