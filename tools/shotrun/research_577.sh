#!/usr/bin/env bash
# Shoots #577's Research screen on the hidden special:shots workspace, silent: the coop study started (0 min), partway
# (25 min) and done (learned); picker = the tray with every plan; stall-25min = another animal's plan mid-draw. Usage: tools/shotrun/research_577.sh [OUT_DIR]   (default design/shots/577)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/577}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
base="SIGILS_BANK=50 SIGILS_SCREEN=research SIGILS_SHOT_AT=5"
for s in "picker:SIGILS_X=1" "stall-25min:SIGILS_STUDY=25 SIGILS_STUDY_OF=stall" "study-0min:SIGILS_STUDY=0" "study-25min:SIGILS_STUDY=25" "study-done:SIGILS_STUDY=50"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "research_577: $n timed out" >&2
  rm -rf "$home"
done
