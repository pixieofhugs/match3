# Feed: tea for two at a midnight picnic

All generated with Animagine XL 4.0 on the desktop ComfyUI (`tools/art/comfy_gen.py`). The sheets are in `design/shots/feed-takes/`.

## Why it's split this way
Round 1 (takes A–C) mixed props generated one at a time, and Molly called the result mismatched. Two causes:
- Each prompt had its own style.
- Each prop was scaled down by a different amount. Outline weight on screen depends on how far a picture is shrunk: the stand shrank by about 0.5, the foods by about 0.1.

The fix:
- Every part uses one style suffix: "thick dark outline, soft cel shading, white highlights, pastel colours, storybook sticker style, cozy".
- Every part is generated near the same source-to-screen scale (about 0.26 game px per source px).
  - The **foods** share one 3x3 sheet (`picnic_guides.py`, guide-foods, denoise 0.72, seed 501, pick `_00002_`).
  - The **stand** has its own canvas, big (`picnic_guides2.py`, d0.74, seed 521, pick `_00001_`).
  - The **teapot, cups and basket** share a sheet (d0.76, pick `_00004_`).
  - The **blanket** is generated from a plain shape (d0.8, pick `_00002_`). A gingham grid in the guide made every output a flat diagram.
- Prompt lessons:
  - No "kawaii/chibi" for food, or faces appear.
  - "face, eyes, … animal, mascot" goes in the negative prompt.

## Cutting out
- **Porcelain** (stand, teapot, cups): white flood fill from the outside only, or the white porcelain goes transparent.
- **Foods and basket:** large near-white areas are removed (connected components; area threshold 120 for foods, 900 for the basket), which clears gaps enclosed by stems and handles but keeps small white highlights. The blueberry's middle gap was greyish and needed a flood fill at full resolution.
- **Dropped:** the lavender sprig (it read as dango) and bok choy (never generated right).
