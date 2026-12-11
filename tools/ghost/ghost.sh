#!/usr/bin/env bash
# Ghost player: taps a 30px grid over each scenario in ghost_scenarios.txt and maps the taps that do nothing.
# Usage: tools/ghost/ghost.sh OUT_DIR [SCENARIO...]   (all scenarios when none are named)
# Needs Hyprland: windows open muted on the hidden special:shots workspace, seven at a time.
# Each tap is logged to OUT_DIR/NAME.tsv as: x y moved sound bubble saved picked line
# and tapmap.py draws OUT_DIR/NAME-map.png (red = a silent tap).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
out=$(realpath -m "$1"); shift
mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
names=("$@")
[ ${#names[@]} -eq 0 ] && mapfile -t names < <(cut -d'|' -f1 "$here/ghost_scenarios.txt")
for ((i = 0; i < ${#names[@]}; i += 7)); do
  for name in "${names[@]:i:7}"; do
    envs=$(grep "^$name|" "$here/ghost_scenarios.txt" | cut -d'|' -f2)
    home=$out/home-$name; rm -rf "$home" "$out/$name.tsv"; mkdir -p "$home"
    # SIGILS_BANK must be a number: a path falls back to the real save
    hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 SIGILS_GHOST=$out/$name.tsv SIGILS_SHOT=$out/$name.png SIGILS_SHOT_AT=1.2 $envs $bin', { workspace = 'special:shots silent', float = true, size = '432 960' })"
  done
  for name in "${names[@]:i:7}"; do
    deadline=$((SECONDS + 600)) # a crashed window or a ghost that never idles would wait forever
    until [ -s "$out/$name.tsv" ] || [ $SECONDS -ge $deadline ]; do sleep 5; done
    [ -s "$out/$name.tsv" ] || { echo "ghost: $name timed out after 10 min, skipping" >&2; continue; }
    python3 "$here/tapmap.py" "$out" "$name"
  done
done
