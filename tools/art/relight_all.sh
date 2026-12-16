#!/usr/bin/env bash
# Design prototype (#591): relights the place art in place, line colour = the mana each set belongs to.
# Usage: tools/art/relight_all.sh   (needs uv; overwrites app/art/{kitchen,plants,barn,mushrooms,crystals}/*.png)
# Safe to run twice: every source is read from the pre-relight commit, never from the working tree.
# Refuses (touching nothing) if a file was redrawn since SRC: re-pin SRC when the source art changes.
# Output keeps each source file's exact pixel size (#1012). Only files that existed in OLD are relit; newer ones are listed and skipped.
set -eu
cd "$(dirname "$0")/../.."
SRC=37b15a88 # master before any relit art (its trimmed barn animals are the source)
OLD=c828afc  # the first relit set: the list of files to relight
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/out"
bad=
run() { # file color mode: relight SRC's version into $tmp/out
  git show "$SRC:$1" > "$tmp/in.png"
  mkdir -p "$tmp/out/$(dirname "$1")"
  uv run -q --with pillow --with numpy --with scipy python tools/art/relight.py --png "$tmp/in.png" "$2" "$tmp/out/$1" "$3"
  # fine if the file is still SRC's art or already our relit output (or the last committed one); anything else was redrawn
  git show "$SRC:$1" | cmp -s - "$1" || cmp -s "$tmp/out/$1" "$1" || git show "HEAD:$1" 2>/dev/null | cmp -s - "$1" || bad="$bad $1"
}
for set in kitchen:f0a050 plants:6fcf97 barn:f2d36b mushrooms:b58cf0 crystals:b58cf0; do
  d=app/art/${set%%:*}
  for f in $d/*.png; do
    git cat-file -e "$OLD:$f" 2>/dev/null || echo "skipping new file (not in $OLD): $f"
  done
  for f in $(git ls-tree --name-only "$OLD" "$d/" | grep '\.png$'); do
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
