#!/usr/bin/env bash
# Touch up a See-through split of Bumbleina into the master face: clean skin where the old bangs were,
# eyebrows above the face. Checklist items 1 and 2 in design/art-touchup.md.
#   tools/art/pc_master_face.sh <split.psd> <out.psd>
# Coordinates are See-through's 1280x1280 space for the rig pose.
set -euo pipefail
in=$1 out=$2
skin='#fff3f0' # her chin, sampled from the bob split
fill=(--cmd edit.fill --params "{\"contents\":\"color\",\"color\":\"$skin\",\"preserveTransparency\":true}" --cmd select.deselect --params '{}')
face=(--cmd layer.select --params '{"layer":{"name":"face"}}')
photocraft-cli run "$in" \
  "${face[@]}" --cmd select.rect --params '{"x":556,"y":40,"width":190,"height":122,"ellipse":true,"feather":12}' "${fill[@]}" \
  "${face[@]}" --cmd select.colorRange --params '{"points":[[650,168],[625,150]],"fuzziness":60,"sampleAllLayers":false}' \
    --cmd select.rect --params '{"x":556,"y":60,"width":190,"height":122,"mode":"intersect"}' \
    --cmd select.modify.feather --params '{"radius":2}' "${fill[@]}" \
  "${face[@]}" --cmd select.colorRange --params '{"points":[[650,172],[620,176],[685,176]],"fuzziness":90,"sampleAllLayers":false}' \
    --cmd select.rect --params '{"x":570,"y":140,"width":165,"height":46,"mode":"intersect"}' \
    --cmd select.modify.feather --params '{"radius":2}' "${fill[@]}" \
  "${face[@]}" --cmd select.colorRange --params '{"points":[[655,192],[640,198],[670,196]],"fuzziness":80,"sampleAllLayers":false}' \
    --cmd select.rect --params '{"x":575,"y":176,"width":150,"height":40,"mode":"intersect"}' \
    --cmd select.modify.feather --params '{"radius":2}' "${fill[@]}" \
  --cmd layer.arrange.bringForward --params '{"layer":{"name":"eyebrow"}}' \
  --cmd layer.arrange.bringForward --params '{"layer":{"name":"eyebrow"}}' \
  --out "$out" > /dev/null
# self-check: no blue-leaning (bangs-shadow) skin left on the forehead or between the eyes
for xy in "650 120" "650 168" "655 192"; do
  set -- $xy
  c=$(photocraft-cli run "$out" "${face[@]}" --cmd document.sampleColor \
      --params "{\"x\":$1,\"y\":$2,\"size\":5,\"sampleLayer\":\"current\"}" | grep sampleColor)
  python3 -c "import json,sys; r,g,b,a=json.loads(sys.argv[1])['result']; assert a<0.5 or b<=g+0.02, ('patch left at', sys.argv[2], r,g,b)" "$c" "$xy"
done
echo "master face: $out"
