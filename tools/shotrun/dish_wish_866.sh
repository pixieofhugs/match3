#!/usr/bin/env bash
# Shoots Main with a dish wish (#866) on the hidden special:shots workspace, silent: kale salad with one ingredient held
# (kale), one growing (edamame, 10 of 25 minutes) and one not planted (bok choy). Usage: tools/shotrun/dish_wish_866.sh [OUT_DIR]
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/866}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
n=wish-main; home=$(mktemp -d); rm -f "$out/$n.png"
hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 SIGILS_SCREEN=main SIGILS_XP=60 SIGILS_DISH_WISH=kale_salad SIGILS_KINDS=1 SIGILS_POTS=edamame SIGILS_STEP=0.016 SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=4 $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
for _ in $(seq 90); do [ -s "$out/$n.png" ] && break; sleep 1; done
[ -s "$out/$n.png" ] || echo "dish_wish_866: $n timed out" >&2
rm -rf "$home"
