#!/usr/bin/env bash
# Shoots the constellation page change (#357), Main to Journal, at 0.3, 0.45 and 0.6 s into it, on the hidden special:shots
# workspace, silent. SIGILS_PAGE_T holds the Journal's arrival at that time, so a hidden window's frame rate can't skew it.
# Usage: tools/shotrun/constellation_page.sh [OUT_DIR]   (default design/shots/constellation-page)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/constellation-page}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
for t in 0.3 0.45 0.6; do
  home=$(mktemp -d); rm -f "$out/t$t.png"
  # SIGILS_BANK must be a number (a path falls back to the real save); the tap opens the question page's Journal
  hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 SIGILS_SCREEN=main SIGILS_JOURNAL=4 SIGILS_GARDEN=3 SIGILS_BLOOM=1 SIGILS_WANT=bok_choy SIGILS_PAGE_T=$t SIGILS_TAPS=116,388@8 SIGILS_SHOT=$out/t$t.png SIGILS_SHOT_AT=13 $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$out/t$t.png" ] && break; sleep 1; done
  [ -s "$out/t$t.png" ] || echo "constellation_page: $t timed out" >&2
done
