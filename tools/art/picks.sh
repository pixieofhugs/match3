#!/bin/bash
# Build a labelled pick sheet for Molly from crops of generated images.
# Usage: picks.sh out.jpg cols [cell_px] < list      list lines: "src.png WxH+X+Y LABEL"
# Keep the list file next to your sources: it is the tile -> source mapping that cut.sh and the critic dataset need.
set -e
out=$1; cols=$2; px=${3:-220}; t=$(mktemp -d); args=()
while read -r src g lab; do [ -z "$src" ] && continue; magick "$src" -crop "$g" +repage -resize ${px}x${px} "$t/$lab.png"; args+=(-label "$lab" "$t/$lab.png"); done
montage "${args[@]}" -tile ${cols}x -geometry +5+5 -pointsize 18 "$out"; rm -rf "$t"; echo "$out"
