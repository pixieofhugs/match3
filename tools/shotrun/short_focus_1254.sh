#!/usr/bin/env bash
# Shoots #1254: BankEmpty on a fresh save (first ever, short 10 beside the 25). Hidden workspace, memory-only (SIGILS_BANK=0).
# Usage: tools/shotrun/short_focus_1254.sh [OUT_DIR]   (default design/shots/short-focus-1254)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/short-focus-1254}"); mkdir -p "$out"
bin=${BIN:-$root/target/release/starshinesigils}
[ -x "$bin" ] || cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
home=$(mktemp -d); rm -f "$out/first.png"
hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$home SIGILS_BANK=0 SIGILS_LADDER=1 SIGILS_SCREEN=bankempty SIGILS_SHOT_AT=${SHOT_AT:-12} SIGILS_SHOT=$out/first.png $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
for _ in $(seq 90); do [ -s "$out/first.png" ] && break; sleep 1; done
[ -s "$out/first.png" ] || echo "short_focus_1254: timed out" >&2
rm -rf "$home"
