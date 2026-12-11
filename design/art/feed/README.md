# Feed take props and faceless harvest

All generated with Animagine XL 4.0 on the desktop ComfyUI (`tools/art/comfy_gen.py`), sheets in `design/shots/feed-takes/art-sheets.jpg`.

- **stand / pot:** img2img from `tools/art/feed_guides.py` guides (denoise 0.72 / 0.75, seed 201), picks `fa-stand-s201_00001_`, `fa-pot-s201_00001_`. The pot's white rim merged into the background when cut, so it reads as a glass moon orb with its moon lid floating over it.
- **Foods, basket and tea:** txt2img from a blank white init (denoise 1.0).
  - Lesson: "kawaii, chibi" in the prompt adds faces and animals. Drop those words, and add "animal, cat, bear, mascot" to the negative prompt.
  - Lesson: "game item icon" adds card frames, so leave it out.
  - Picks: cherry `fc-cherry_00004_`, pumpkin `fb-pumpkin-s301_00004_`, strawberry `fc-strawberry_00001_`, blueberry `fc-blueberry_00002_`, lavender tea `fb-tea-s301_00004_`, basket `fc-basket_00002_`. Bok choy never came out right.
- **Cut-out:** white flood fill from the corners (fuzz 10–14%), then trim. `mirror-frame.png` is copied from design-board (#417).
