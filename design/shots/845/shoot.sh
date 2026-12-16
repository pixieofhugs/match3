#!/usr/bin/env bash
# Usage: shoot.sh [prefix] on a desktop display, or xvfb-run -a ./shoot.sh.
# Both sessions run with a memory-only bank. An optional BIN points at a build of this revision.
set -euo pipefail
cd "$(dirname "$0")/../../.."
out=$PWD/design/shots/845
prefix=${1:-after}
if [[ -z ${BIN:-} ]]; then
    cargo build -q --release -p starshinesigils
    BIN=${CARGO_TARGET_DIR:-target}/release/starshinesigils
fi

capture() {
    local name=$1
    shift
    env SIGILS_BANK=50 SIGILS_XP=60 SIGILS_NOMUSIC=1 SIGILS_STEP=0.033333 \
        SIGILS_SHOT="$out/${prefix}_$name.png" "$@" "$BIN"
}

# A full 25-minute session before the seal opens, with first-session and daily bonuses.
capture seal SIGILS_SCREEN=focusdone SIGILS_FOCUS_MIN=40 SIGILS_SHOT_AT=5
# End a session early through its normal locket. The twelve focused minutes pay without a bonus.
capture plain SIGILS_SCREEN=focusrun SIGILS_FOCUS_MIN=12 SIGILS_TAPS=272,752@2 SIGILS_SHOT_AT=5
