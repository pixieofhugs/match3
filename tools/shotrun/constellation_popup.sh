#!/usr/bin/env bash
# Shoots the Constellation pop-up (#358): LevelStart at 0.1, 0.3 and 0.55 s in, and a Pause exit at 0.06 and 0.3 s (#396), on the hidden
# special:shots workspace, silent. SIGILS_PAGE_T holds the popup's arrival, SIGILS_EXIT_T freezes an exit.
# Usage: tools/shotrun/constellation_popup.sh [OUT_DIR]   (default design/shots/constellation-popup)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/constellation-popup}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
shoot() { # name, env...
  local n=$1; shift; local home; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 $* SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=9 $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "constellation_popup: $n timed out" >&2
}
# Main's Play locket opens LevelStart; the tap lands at 3 s
for t in 0.1 0.3 0.55; do shoot "levelstart-t$t" SIGILS_SCREEN=main SIGILS_PAGE_T=$t SIGILS_TAPS='195,702@3'; done
# Pause's Resume at 3 s starts the exit, held part way (contents fading and the frame un-threading, then the star leaving)
for t in 0.06 0.3; do shoot "pause-exit-t$t" SIGILS_SCREEN=pause SIGILS_EXIT_T=$t SIGILS_TAPS='195,477@3'; done
