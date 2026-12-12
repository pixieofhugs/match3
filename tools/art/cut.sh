#!/bin/bash
# Cut Molly's pick out of a generated sheet onto a transparent background.
# Usage: cut.sh list LABEL out.png [hole_x,hole_y ...]
#   list: the pick list the sheet was built from (lines "src.png WxH+X+Y LABEL")
#   hole_x,hole_y: points (in the cut image) inside enclosed white areas that are background, e.g. inside a basket
#   handle or an apron strap. The corner floodfill can't reach those; check every cut on a coloured background.
set -e
list=$1; label=$2; out=$3; shift 3
read -r src geo _ < <(grep -E " $label\$" "$list") || true
[ -z "$src" ] && { echo "no $label in $list" >&2; exit 1; }
w=${geo%%x*}; r=${geo#*x}; h=${r%%+*}
magick "$src" -crop "$geo" +repage -alpha set -fuzz 7% -fill none \
  -draw 'color 0,0 floodfill' -draw "color $((w-1)),0 floodfill" -draw "color 0,$((h-1)) floodfill" -draw "color $((w-1)),$((h-1)) floodfill" \
  -trim +repage "$out"
for p in "$@"; do magick "$out" -fuzz 7% -fill none -draw "color ${p/,/,} floodfill" "$out"; done
magick "$out" -background '#7aaa99' -flatten "${out%.png}-check.png"  # look at this, then delete it
echo "$out $(magick identify -format %wx%h "$out")  check: ${out%.png}-check.png"
