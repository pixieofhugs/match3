#!/usr/bin/env bash
# Shoots the Caves' melt into starshine (#444): the grown crystal's two plates at rest, then the melt moment (the forge
# rises, the chip slides in under the mana count, the shards pour into it, the count goes up and settles), on the hidden
# special:shots workspace, silent. SIGILS_MELT=ms holds the melt that many ms in, over a balance of 340.
# Usage: tools/shotrun/melt_444.sh [OUT_DIR]   (default design/shots/444)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/444}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound. XP 30450 is level 29.
base="SIGILS_BANK=50 SIGILS_XP=30450 SIGILS_CAVES=50"
cave="SIGILS_SCREEN=caves"
for s in "rest:$cave" "melt-a:$cave SIGILS_MELT=1500" "melt-b:$cave SIGILS_MELT=2400" "melt-c:$cave SIGILS_MELT=3300" "melt-d:$cave SIGILS_MELT=3800" "melt-e:$cave SIGILS_MELT=4300" "melt-f:$cave SIGILS_MELT=5000"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d /tmp/s444-XXXX); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-13} $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "melt_444: $n timed out" >&2
done
rm -rf /tmp/s444-*
