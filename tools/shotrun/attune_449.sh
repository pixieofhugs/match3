#!/usr/bin/env bash
# Shoots #449 on the hidden special:shots workspace, silent: a-pick (a rune tapped: the picker), a-setup (the poured
# colour), a-run (FocusRun's tinted orb), a-done (FocusDone with its find). SIGILS_BANK is a number, never a path.
# Usage: tools/shotrun/attune_449.sh [OUT_DIR]   (default design/shots/449)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/449}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# the amber rune sits at mock (275, 355) on the dial
for s in "a-pick:SIGILS_SCREEN=focussetup SIGILS_GEMS=6" \
         "a-setup:SIGILS_SCREEN=focussetup SIGILS_GEMS=6 SIGILS_TAPS=275,355@3" \
         "a-run:SIGILS_SCREEN=focusrun SIGILS_GEMS=6 SIGILS_FOCUS_MIN=14 SIGILS_ATTUNE=rose" \
         "a-done:SIGILS_SCREEN=focusdone SIGILS_FOCUS_MIN=40 SIGILS_ATTUNE=sky SIGILS_FOUND=1"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-8} $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "attune_449: $n timed out" >&2
  rm -rf "$home"
done
