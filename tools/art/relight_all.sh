#!/usr/bin/env bash
# Design prototype (#591): relights the place art in place, line colour = the mana each set belongs to.
# Usage: tools/art/relight_all.sh   (needs uv; overwrites app/art/{kitchen,plants,barn,mushrooms,crystals}/*.png)
# Safe to run twice: every source is read from the pre-relight commit, never from the working tree.
set -eu
cd "$(dirname "$0")/../.."
SRC=c828afc
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
run() { git show "$SRC:$1" > "$tmp/in.png"; uv run -q --with pillow --with numpy --with scipy python tools/art/relight.py --png "$tmp/in.png" "$2" "$1" "$3"; }
for set in kitchen:f0a050 plants:6fcf97 barn:f2d36b mushrooms:b58cf0 crystals:b58cf0; do
  for f in $(git ls-tree --name-only "$SRC" "app/art/${set%%:*}/" | grep '\.png$'); do run "$f" "${set##*:}" line; done
done
# a ready dinner is the lantern state (#592)
run app/art/kitchen/pumpkin-soup.png f0a050 lantern
