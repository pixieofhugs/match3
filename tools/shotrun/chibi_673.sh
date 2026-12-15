#!/usr/bin/env bash
# Shoots every screen with chibi Bumbleina (#599, #673) in the girl, neutral and boy art, 405x720, on the hidden
# special:shots workspace, silent (SIGILS_BANK is a number, so no sound and the real save is untouched).
# Bloom is shot after the reveal (SIGILS_SEEN) and the Kitchen with the lid off (no minutes credited, so the pot is still cooking).
# Usage: tools/shotrun/chibi_673.sh [OUT_DIR] [ART...]   (default design/shots/673, all three: she he they)
# ONLY="win bloom" shoots just those screens.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/673}"); mkdir -p "$out"; shift || true
arts=${*:-she he they}
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=${BIN:-$root/target/release/starshinesigils}
base="SIGILS_BANK=50 SIGILS_XP=800 SIGILS_GARDEN=3 SIGILS_BLOOM=1 SIGILS_KITCHEN=10 SIGILS_WANT=bok_choy"
for a in $arts; do
  case $a in she) who="" ; art=girl;; he) who="SIGILS_HE=1"; art=boy;; they) who="SIGILS_THEY=1"; art=neutral;; esac
  for s in "main:SIGILS_SCREEN=main" "focus-setup:SIGILS_SCREEN=focussetup" "focus-run:SIGILS_SCREEN=focusrun SIGILS_FOCUS_MIN=14" \
           "focus-done:SIGILS_SCREEN=focusdone SIGILS_SEAL=1" "break-over:SIGILS_SCREEN=breakover" "bank-empty:SIGILS_SCREEN=bankempty" \
           "out-of-moves:SIGILS_SCREEN=play SIGILS_END=lose" "reunion:SIGILS_SCREEN=reunion SIGILS_AWAY=1" "feed:SIGILS_SCREEN=feed SIGILS_FEED=3" \
           "bloom:SIGILS_SCREEN=bloom SIGILS_SEEN=1" "garden:SIGILS_SCREEN=garden" "kitchen:SIGILS_SCREEN=kitchen SIGILS_KITCHEN=0" \
           "win:SIGILS_SCREEN=play SIGILS_END=win SIGILS_WIN_T=${WIN_T:-2.5}" "settings:SIGILS_SCREEN=settings" \
           "create:SIGILS_SCREEN=create" "starter-gift:SIGILS_SCREEN=startergift"; do
    n=${s%%:*}; e=${s#*:}; case " ${ONLY:-$n} " in *" $n "*) ;; *) continue;; esac; f="$out/$n-$art.png"; home=$(mktemp -d); rm -f "$f"
    hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $who $e SIGILS_SHOT=$f SIGILS_SHOT_AT=${SHOT_AT:-6} $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
    for _ in $(seq 60); do [ -s "$f" ] && break; sleep 1; done
    [ -s "$f" ] || echo "chibi_673: $n-$art timed out" >&2
  done
done
