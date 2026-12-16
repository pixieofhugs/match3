#!/usr/bin/env bash
# Shoots #1305 on the hidden special:shots workspace, silent: FocusRun with a preset task (start line, then end line),
# a custom task, and just focus. SIGILS_BANK is a number, never a path.
# Usage: tools/shotrun/task_lines_1305.sh [OUT_DIR]   (default design/shots/1305)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/1305}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
for s in "preset-start:SIGILS_FOCUS_MIN=0.05 SIGILS_TASK=tidy" \
         "preset-end:SIGILS_FOCUS_MIN=24.2 SIGILS_TASK=read" \
         "custom:SIGILS_FOCUS_MIN=0.05 SIGILS_TASK=Feed_the_goldfish" \
         "just-focus:SIGILS_FOCUS_MIN=0.05"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 SIGILS_SCREEN=focusrun $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-8} $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "task_lines_1305: $n timed out" >&2
  rm -rf "$home"
done
