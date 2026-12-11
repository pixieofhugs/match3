# The way home: cloud isles and the castle

Animagine XL 4.0 img2img on the desktop ComfyUI from layout guides (`tools/art/sky_guide.py` on design-board @ 865cdf6: four isles in a 2x2, the castle on its cloud), the same style as the place pictures (`design/art/places` on design-board @ 865cdf6). Round 1's guide shapes were too big to cut out; round 2 shrank them and asked for empty space round each.

Picks (desktop `~/Projects/ComfyUI/output/`):
- isle-lantern: `sk2-isle-d72-s51_00001_.png` top left
- isle-flowers: `sk2-isle-d76-s52_00002_.png` top right
- isle-moon: `sk2-isle-d72-s51_00001_.png` bottom left
- isle-sign: `sk2-isle-d76-s52_00001_.png` bottom right
- castle: `sk2-castle-d78-s62_00003_.png`, its cloud's bottom 22% faded to clear (the cloud ran off the sheet)

White flood fill from the corners (fuzz 7%), trimmed, isles 160 px, castle 220 px, in `app/art/road/`.
