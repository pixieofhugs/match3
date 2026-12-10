#!/usr/bin/env bash
# Build a growth-stage guide for img2img in comfy_gen.py ({"init": "<guide>.png", "denoise": 0.5-0.65}),
# one row per plant: sprout, young, grown, each rising out of a soil mound (or rock). Cut results with split_stages.py.
# Usage: stage_guide.sh out.png figure.png [figure.png ...]   (figures on a flat background; the corner colour is removed)
# STAND=rock draws a grey rock instead of a soil mound (crystals).
set -euo pipefail
out=$1; shift
BG='srgb(243,233,221)' W=1344 RH=448   # 1344 x 448n keeps SDXL-friendly multiples of 64
if [ "${STAND:-}" = rock ]; then FILL='#a3a0b3' EDGE='#2b2838'; else FILL='#7a5236' EDGE='#2b1d14'; fi
tmp=$(mktemp -d); trap 'rm -r "$tmp"' EXIT
args=(-size "${W}x$((RH * $#))" "xc:$BG")
row=0
for f in "$@"; do
  magick "$f" -fuzz 7% -fill none -draw 'color 2,2 floodfill' -trim +repage "$tmp/fig.png"
  base=$((row * RH + 400))
  for st in "220 110" "620 230" "1060 360"; do   # centre x, height; slots sit 100px+ apart for the cutter
    read -r cx h <<<"$st"
    magick "$tmp/fig.png" -resize "$((h * 11 / 10))x$h" "$tmp/$row-$cx.png"   # cap width so wide figures do not overlap
    w=$(magick identify -format %w "$tmp/$row-$cx.png")
    ry=$((h / 8 + 10)); rx=$((w * 6 / 10 + 10))
    # figure's bottom sinks into the mound so it grows out of the ground
    args+=("$tmp/$row-$cx.png" -geometry "+$((cx - w / 2))+$((base + ry / 2 - h))" -composite
           -fill "$FILL" -stroke "$EDGE" -strokewidth 5 -draw "ellipse $cx,$base $rx,$ry 180,360"
           -stroke none -fill "$BG" -draw "rectangle $((cx - rx - 5)),$((base + 3)) $((cx + rx + 5)),$((base + ry + 8))")
  done
  row=$((row + 1))
done
magick "${args[@]}" -alpha off "$out"
