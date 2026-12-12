#!/usr/bin/env bash
# Design prototype (#591): relights the place art in place, line colour = the mana each set belongs to.
# Usage: tools/art/relight_all.sh   (needs uv; overwrites app/art/{kitchen,plants,barn,mushrooms,crystals}/*.png)
# Safe to run twice: every source is read from the pre-relight commit, never from the working tree.
# Refuses (touching nothing) if a file was redrawn since SRC: re-pin SRC when the source art changes.
# New files not in SRC are listed and skipped.
set -eu
cd "$(dirname "$0")/../.."
SRC=c828afc
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/out"
bad=
run() { # file color mode: relight SRC's version into $tmp/out
  git show "$SRC:$1" > "$tmp/in.png"
  mkdir -p "$tmp/out/$(dirname "$1")"
  uv run -q --with pillow --with numpy --with scipy python tools/art/relight.py --png "$tmp/in.png" "$2" "$tmp/out/$1" "$3"
  # fine if the file is still SRC's art or already our relit output; anything else was redrawn
  git show "$SRC:$1" | cmp -s - "$1" || cmp -s "$tmp/out/$1" "$1" || bad="$bad $1"
}
for set in kitchen:f0a050 plants:6fcf97 barn:f2d36b mushrooms:b58cf0 crystals:b58cf0; do
  d=app/art/${set%%:*}
  for f in $d/*.png; do
    git cat-file -e "$SRC:$f" 2>/dev/null || echo "skipping new file (not in $SRC): $f"
  done
  for f in $(git ls-tree --name-only "$SRC" "$d/" | grep '\.png$'); do
    [ "$f" = app/art/kitchen/pumpkin-soup.png ] || run "$f" "${set##*:}" line
  done
done
# a ready dinner is the lantern state (#592)
run app/art/kitchen/pumpkin-soup.png f0a050 lantern
if [ -n "$bad" ]; then
  echo "refusing: redrawn since $SRC (neither $SRC art nor its relit output); re-pin SRC or revert:" >&2
  for f in $bad; do echo "  $f" >&2; done
  exit 1
fi
cp -r "$tmp/out/app" .
