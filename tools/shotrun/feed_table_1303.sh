#!/usr/bin/env bash
# Shoots the House at its first harvest (table only), with the kitchen awake, Feed opened from the table, Main without
# Feed on the hidden special:shots workspace, silent. Usage: tools/shotrun/feed_table_1303.sh [OUT_DIR]
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/1303}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
shoot() { # name at env...
  n=$1; at=$2; shift 2; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 SIGILS_LADDER=1 SIGILS_STEP=0.016 SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=$at $* $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 90); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "feed_table_1303: $n timed out" >&2
  rm -rf "$home"
}
woke="SIGILS_WOKE=moon,garden,house SIGILS_KINDS=3 SIGILS_FEED=40"
shoot house-first-harvest 4 $woke SIGILS_SCREEN=house
shoot house-kitchen-awake 4 $woke SIGILS_XP=60 SIGILS_SCREEN=house
shoot feed-from-table 6 $woke SIGILS_XP=60 SIGILS_SCREEN=house SIGILS_TAPS="124,588@3"
shoot main-no-feed 4 $woke SIGILS_XP=60 SIGILS_SCREEN=main
