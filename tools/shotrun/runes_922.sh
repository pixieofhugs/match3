#!/usr/bin/env bash
# Shoots #922's rune gallery (SIGILS_GALLERY=runes) on the hidden special:shots workspace, silent.
# Usage: tools/shotrun/runes_922.sh [OUT_DIR]   (default design/shots/922)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/922}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
home=$(mktemp -d); rm -f "$out/runes.png"
hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 SIGILS_GALLERY=runes SIGILS_SHOT_AT=12 SIGILS_SHOT=$out/runes.png $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
for _ in $(seq 120); do [ -s "$out/runes.png" ] && break; sleep 1; done
[ -s "$out/runes.png" ] || echo "runes_922: timed out" >&2
