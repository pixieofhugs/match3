# Notes for the next asset bot

For the next agent Molly asks to make anime game assets (animals, food, props, decor), written after the circle-epic
run on 2026-12-11. Read this, then `design/art/circle-assets.md` (the catalogue and log) and
`design/art/critic/decisions.md` (her rubric and every verdict).

## The loop

1. **Draw a guide** with PIL (`tools/art/*_guide.py`): flat shapes with thick black outlines, in the layout you want,
   usually a 2x2 grid on 1024x1024. The guide is the steering wheel. The model copies its shapes *and its mistakes*.
2. **Generate** img2img on the desktop GPU: `tools/art/gen.sh jobs.json outdir guide.png [mask.png]`.
   Animagine XL 4.0 via `tools/art/comfy_gen.py`. Denoise 0.55-0.75; two denoise levels x 3 seeds is a good batch.
   Run long batches in the background.
3. **Look at every output yourself** before showing her. Throw out obvious failures and fix the guide if one shows the
   same flaw everywhere.
4. **Pick sheet**: `tools/art/picks.sh out.jpg cols px < list`. Label each tile with item + number (`hen2`, `apron22`).
   Save the list file: it maps labels to sources. Put the sheet in `design/art/<area>/<thing>-picks.jpg` and open it
   for her with `xdg-open`. 4-6 options per item is enough; 24 is fine when she asked for a redo.
5. **She answers in short codes** ("hen 5, cow 2", "paper 16", "none of the omelettes work"). Cut each pick:
   `tools/art/cut.sh list LABEL app/art/<area>/<name>.png [x,y of enclosed white holes]` and look at the
   `-check.png` on the green background.
6. **Record**, every time: a row in `decisions.md` (picked / rejected with her words / not chosen), a log line in
   `circle-assets.md` with the source file and crop, and commit on `design-assets` (never push, mergebot merges).

## What she wants (learned the hard way)

- **One house style**: chunky black outlines, flat colours, soft cel shading, pastel, cute and round. Anything that drifts
  (sticker borders, dark backgrounds, detailed, painterly, vector-flat) is out. Text-only generation drifts every time:
  always start from a guide or from her approved art.
- **Food has no faces.** Animals and garden pals do. Exception: ingredient icons *are* the garden bloom art, faces and all
  (her call after four failed rounds).
- **Recipes must be right.** The omelette filling must match the recipe's ingredients; noodle bowls need noodle-bowl things.
  Kale salad must not read as peas. Stacked food must stack realistically.
- **Cuter** means rounder, chubbier, bows, ruffles, tassels, a smile on animals. When she says "cuter", redraw the guide
  that way; prompts alone barely move it.
- **Multi-state assets: pick one, edit it into the other states** (her rule). Lit forge = her forge recoloured; lit lantern
  = her lantern + a drawn flame (`lit_edit.py`); basket some/full = her basket + her egg pasted behind the rim
  (`basket_fill.py`). Never generate the states separately.
- **Golden variants**: the gold must already be in the guide, or the model ignores it.
- **Matching sets**: keep approved parts pixel-exact with a mask (an approved bowl for all the dishes, the hen or bunny
  as a style anchor in one quadrant for new animals).
- **Reuse before generating.** Check `app/art` first; she would rather reuse a garden bloom than get a new style.

## Traps

- **Guide flaws get copied**: floating basket handles, a gap between star and tassel, outline missing on one edge.
  PIL `arc` grows *inward*, so a fill arc drawn on the same box as the black arc covers the outer outline: inset it.
- **Grids of different items get mixed up** (strawberries in the pumpkin cell). When the items differ, generate each
  on its own with a one-item prompt.
- **Faces sneak into props** (star lantern, baskets). Put "face, eyes, mouth" in the negative and check every tile.
- **Corner floodfill leaves enclosed white**: inside handles, straps, loops. Pass those points to `cut.sh`.
- **Crops catch the neighbour**: a strip of the next cell along an edge. Check the cut's edges.
- **Hue shifts recolour the ground too** (the shimmer hive's grass went purple); recolour the mound back after cutting.
- **Egg art carries its nest**: crop the nest off before stacking eggs.
- **Shell**: zsh doesn't split `$var` into words (build lists in `bash -c`); `ls` is aliased to eza (use `\ls`);
  run Python with `uv run -q --with pillow`.
- **Job names** must be unique: `gen.sh` pulls by name prefix.

## The critic

`design/art/critic/`: a Claude vision subagent judges sheets blind before she does (`critic-brief.md`), from
`decisions.md`. In round 1 it caught real flaws (crop bug, empty-looking pails) but judged mushrooms against real
mushrooms instead of the garden pals: always show it the house art it should compare to. Score it against her picks in
`critic-log.md`. The labelled dataset for a local vision model (LLaVA-style) is `critic/dataset/`: add every new verdict.

## What's still scriptable

- A `record.py` that appends the decisions row, the log line and the dataset entries from one call.
- Auto-checks before a sheet goes out: face detection on food tiles (`harvest_guide.face_box` works on her style),
  dark-background and multi-object detection, edge-clipping.
