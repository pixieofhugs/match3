# Place pictures (Main's Garden, Kitchen, Caves, Barn)

Animagine XL 4.0 img2img on the desktop ComfyUI, from a rough 2x2 layout guide (`tools/art/place_guide.py` on design-board @ 865cdf6), one sheet per seed so the four share a style. Prompt: plant style (thick dark outline, soft cel shading, chubby, dashed stitch lines), no faces.

Picks, cut from 1024px sheets (desktop `~/Projects/ComfyUI/output/`):
- garden, kitchen, barn: `pl2-d80-s22_00004_.png` (top left, top right, bottom right)
- caves: `pl2-d80-s23_00004_.png` (bottom left)

Cut with a white flood fill from the corners (fuzz 7%), trimmed, 256 px wide, into `app/art/places/`. `round2-sheets.jpg` is every round-2 sheet.

Model: Animagine XL 4.0, CreativeML Open RAIL++-M.
