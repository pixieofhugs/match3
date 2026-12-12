#!/usr/bin/env bash
# Design prototype (#591): relights the place art in place, line colour = the mana each set belongs to.
# Usage: tools/art/relight_all.sh   (needs uv; overwrites app/art/{kitchen,plants,barn,mushrooms,crystals}/*.png)
set -eu
cd "$(dirname "$0")/../.."
run() { uv run -q --with pillow --with numpy --with scipy python tools/art/relight.py --png "$1" "$2" "$1" "$3"; }
for f in app/art/kitchen/*.png; do run "$f" f0a050 line; done
for f in app/art/plants/*.png; do run "$f" 6fcf97 line; done
for f in app/art/barn/*.png; do run "$f" f2d36b line; done
for f in app/art/mushrooms/*.png app/art/crystals/*.png; do run "$f" b58cf0 line; done
# a ready dinner is the lantern state (#592)
git show HEAD:app/art/kitchen/pumpkin-soup.png > /tmp/relight-pumpkin.png
uv run -q --with pillow --with numpy --with scipy python tools/art/relight.py --png /tmp/relight-pumpkin.png f0a050 app/art/kitchen/pumpkin-soup.png lantern
