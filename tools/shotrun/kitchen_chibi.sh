#!/usr/bin/env bash
# Design prototype (#599, #591): shoots the Kitchen with relit art and chibi Bumbleina at the stove (SIGILS_CHIBI=1),
# on the hidden special:shots workspace, silent. Writes OUT_DIR/<state>-TAG.png; never deletes anything.
# Usage: tools/shotrun/kitchen_chibi.sh OUT_DIR TAG
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "$1"); tag=$2; mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
base="SIGILS_BANK=50 SIGILS_XP=800 SIGILS_KITCHEN=10 SIGILS_STEP=0.016 SIGILS_CHIBI=1"
kit="SIGILS_SCREEN=kitchen"
for s in "rest:$kit" "cooking:$kit SIGILS_TAPS=120,648@8" "setpot:$kit SIGILS_KSEL=corn,milk" "dinner:$kit SIGILS_KMOMENT=1200" "book:$kit SIGILS_KBOOK=1"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); f="$out/$n-$tag.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$f SIGILS_SHOT_AT=13 $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 60); do [ -s "$f" ] && break; sleep 1; done
  [ -s "$f" ] || echo "kitchen_chibi: $n timed out" >&2
done
