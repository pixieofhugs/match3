# Anime assets for the circle: the catalogue

This is the to-do list for the **anime art** the circle epic (#433) needs: animals, produce, dishes, props and backgrounds.
The full asset table is #442. UI chrome (buttons, recipe-book pages, the pantry shelf, odds sheets, menu animation) belongs to the UI design session, not here. Sounds go to the sound agent.

It takes several sessions. **Each session:** pick the next `todo` batch, run a round, show Molly, write the picks into the batch's row and the log at the bottom, and commit on branch `design-assets` (worktree `.claude/worktrees/design-assets`).

## Style rules (read before generating)
- **One look per screen.** Every batch uses the same style suffix: "thick dark outline, soft cel shading, white highlights, pastel colours, storybook sticker style, cozy".
- **One scale.** Generate near the same source-to-screen scale (about 0.26 game px per source px). Outline weight follows how far a picture is shrunk.
- **Related items share one sheet.** Use a rough layout guide, then img2img on it, the way `tools/art/place_guide.py` and `picnic_guides.py` do. Recipes: `design/art/feed/README.md` (branch `design-feed`) and `design/art/places/README.md` (branch `design-board`).
- **Faces:** animals and the existing plant, crystal and mushroom pals have faces. **Food has no faces** (produce, ingredients, dishes). Put "face, eyes, mascot, animal" in the negative prompt and leave out "kawaii/chibi" for food.
- **Cute, not sexy.** Round, chubby, dot eyes, blush, like the plant pals (`app/art/plants/`, style anchor r5 kale).
- **Tools:** Animagine XL 4.0 on the desktop ComfyUI via `tools/art/comfy_gen.py`. Licence-clean models only (see `research/cute-asset-generation.md`).
- **Cutting out:** flood-fill white from the outside only; drop large near-white connected areas. Final PNGs go in `app/art/<kind>/`.
- **Movement is not ours.** Make stills and layered parts only. Idle and "made something" animation waits for the animator agent.

Status values: `todo` · `round N` (being generated) · `picked` (Molly chose, not cut yet) · `done` (cut and in `app/art/`) · `blocked`.

## The list, in suggested order

| # | Batch (one sheet each) | Items | Source | Status |
|---|---|---|---|---|
| 1 | **Barn animals, style test** | hen, cow, bee hive with 2–3 bees, cloud-sheep. Each one idle pose. Show Molly before any other animal work. | #438 | done: `app/art/barn/` (hen, cow, hive, sheep) |
| 2 | Barn produce | egg, milk (bottle), honey (jar), cloud-wool (skein) | #438 | done: `app/art/barn/` (egg, milk, honey, wool) |
| 3 | Golden produce | golden egg, star cream, moon honey, starwool. Same sheet guide as batch 2, so they match. | #447 | done: `app/art/barn/` (golden-egg, star-cream, moon-honey, starwool) |
| 4 | Animal "made something" poses | hen beside an egg, cow and pail, bees at the hive door, sheep fluffed up. Stills for the animator. | #438, #442 | round 1: picks in `design/art/barn/made-picks.jpg`, waiting on Molly |
| 5 | Dishes, sheet 1 of 2 | 6 plated dishes (draft list below) | #434, #442 | done: all 12 in `app/art/kitchen/` |
| 6 | Dishes, sheet 2 of 2 | the other 6 | #434, #442 | on batch 5's row |
| 7 | Perfect-dish look | one dish redone with a sparkle and garnish, to test whether "perfect" can be an overlay instead of 12 more pictures | #447 | round 1: `design/art/kitchen/perfect-test.jpg` (overlay vs generated), waiting on Molly |
| 8 | Harvest ingredient icons | each bloom cropped onto a little plate or basket, no face (~18). Try cropping existing blooms first; generate only if that looks wrong. | #442 | done: **reuse the garden bloom art as-is** (`app/art/plants/*-bloom.png`, `app/art/mushrooms/*-bloom.png`); Molly's call after four rounds where generated icons came out in the wrong art styles. No new files. |
| 9 | Kitchen props | cook pot (bubbling and resting), stove or burner (2–3 burners), apron on a hook | #434 | round 1: picks in `design/art/kitchen/props-picks.jpg`, waiting on Molly |
| 10 | Barn props | stall, lantern (unlit and lit), basket (empty, some, full) | #438 | round 1: on `design/art/kitchen/props-picks.jpg` |
| 11 | Caves props | moon forge, charm bench | #439, #444 | round 1: on `design/art/kitchen/props-picks.jpg` |
| 12 | Later animals | duck, goat, moon-moth, star-rabbit, hen chick, shimmer chick | #448 | done: `app/art/barn/` (duck, goat, star-bunny, chick, shimmer-chick, moon-moth) |
| 13 | Shimmer animals | shimmer versions of hen, cow, bees and sheep (a colour or sparkle variant of batch 1) | #448 | round 1: picks in `design/art/barn/shimmer-picks.jpg`, waiting on Molly |
| 14 | Place backgrounds | Kitchen, Caves, Barn, Garden interiors | #408, #434, #438, #439 | blocked: needs each screen's layout from the UI design pass |
| 15 | Bumbleina cooking | apron outfit layer, a stir-and-taste pose, a charm in her hands | #434, #442 | blocked: all Bumbleina art waits for her remake (#19) |
| 16 | Coop and kitchen decor | barn paint, weathervane, lantern styles, kitchen curtains | #445, #448 | round 1 (barn paint waits for batch 14): picks in `design/art/barn/decor-picks.jpg`, waiting on Molly |

Already exists, reuse it: the 12 garden plants, 6 crystals and 6 mushrooms (`app/art/plants`, `crystals`, `mushrooms`), the place thumbnails (`app/art/places`, branch `design-board`) and the mirror frame.

Ask Molly or the UI session who owns these: the starshine currency icon (#444) and the satchel charm icons (#429 is ready-for-agent as glow line-art, so probably UI's).

## Layouts needed from the UI design pass
Backgrounds (batch 14) can't be painted until these are settled. The props (batches 9–11) also need each prop's on-screen size, so they keep the one scale.

For **every place screen**:
- Is it one screen or does it scroll? Portrait, at the game's screen size.
- The HUD's safe zones: top bar, back locket, anything along the bottom. The art stays quiet there.
- The viewpoint: straight on, or looking down a little. Where the floor or horizon line sits.
- What's painted into the background and what's a separate sprite, since sprites can change state (lit or unlit, empty or full).
- Where the slots sit and how big they are, including the ones that are still locked. Do locked slots show in the art, or appear later as sprites?

| Screen | Its slots | Issue |
|---|---|---|
| Garden | pots or beds: how many, and how more unlock; the seed tin; the rain cloud's spot; a way to the herbarium | #408 |
| Kitchen | 2 burners, with a 3rd later; the pot on each; the recipe book's spot; the pantry shelf (#430); where Bumbleina stands to cook | #434 |
| Barn | 4 stalls at first, up to about 10 with the later animals; per stall: animal, lantern, basket, fill ring; where an arriving animal walks in | #438, #448 |
| Caves | crystal spots and mushroom spots (how many of each); the moon forge; the charm bench | #439 |

## Draft dish list (an assumption: Molly hasn't picked dishes)
Built from what grows now plus Barn produce. Each is 2–3 ingredients. The flavour steers her gift (#436).

| Dish | Ingredients | Flavour |
|---|---|---|
| pumpkin soup | pumpkin, milk | cozy |
| strawberry shortcake | strawberry, egg, milk | sweet |
| honey peach tart | peach, honey, egg | sweet |
| corn chowder | corn, milk | hearty |
| tomato omelette | tomato, egg | hearty |
| mushroom stew | button, chanterelle | cozy |
| bok choy noodle bowl | bok choy, enoki, egg | hearty |
| kale and edamame salad | kale, edamame | bright |
| blueberry pancakes | blueberry, egg, milk | sweet |
| watermelon cherry punch | watermelon, cherry | bright |
| dragonfruit smoothie bowl | dragonfruit, milk, honey | sparkly |
| glowcap jelly | glowcap, honey | sparkly |

Open: nothing is "spicy" yet; no plant gives heat. Toadstool and morel aren't in any dish.

## Session log
- 2026-12-11: catalogue written from #433–#448. No art made yet. Next: batch 1.
- 2026-12-11: batch 1, rounds 1–3 (desktop output `a1-*`, `a2-*`, `a3-*`). Guide: `tools/art/animal_guide.py` (2x2, grass mound each, thick outline). img2img, denoise 0.68–0.82.
  - Round 1 (house sticker suffix) came out thin-lined and pale next to the pals. Fix: reuse the pals' own prompt (read from `r5-kc-d68_00002_.png` metadata): "no humans, chibi, kawaii, … mascot, cute smiling faces, small black dot eyes, pink blush, thick black outline, flat colors, soft cel shading, sticker art, plain beige background", plus a grass mound in the guide.
  - Round 3 added "soft cel shading, shading on the underside, white highlights", "woven straw dome beehive skep made of coiled rope", and "gold bars, stacked blocks" in the negative.
  - Known problems: tiny bees mostly vanish (plan: the bee as its own pal beside the hive); brown coiled hives can read badly; cows sometimes grow little wings from their ears.
- 2026-12-11: Molly: "ADORABLE". Picks from `design/art/barn/round1-picks.jpg`: H1 hen (`a3-d74-s802_00003_` top left), C4 cow, winged ears kept (`a3-d82-s802_00003_` top right), B1 golden hive with bees (`a2-d68-s701_00001_` bottom left), S2 sheep (`a3-d74-s802_00004_` bottom right). Cut by a corner flood fill (fuzz 7%) from each 512 quadrant, cropped clear of the neighbouring mound, kept at source size (~420–460 px wide, like the plant blooms). **This is now the animal style anchor:** later animals reuse the round-3 prompt and guide. Next: batch 2 (produce).
- 2026-12-11: batch 2, produce. Guide `tools/art/produce_guide.py` (its `golden` arg recolours the same shapes for batch 3). Round `p1-*`: the animals' prompt minus chibi/kawaii/faces, with "face, eyes, mouth, mascot, animal, character" in the negative (a few still grew faces; skip those). Egg, milk and honey came out well. The wool read as a cloud with a stripe, so `p2-*` inpainted only the bottom-right quarter of `p1-d70-s901_00004_` from a ball-of-yarn guide (mask = that quarter, d0.75/0.85). Wool options W1–W4 are on the pick sheet.
- 2026-12-11: Molly picked E1 egg, M3 milk, W1 wool, and asked to redo honey. Cut into `app/art/barn/` (egg, milk, wool). W1's thin ribbon outline was thickened: erode the alpha 1.5px, then a 3.5px dark (#140f1e) stroke around the silhouette.
  - Honey redo `p3a-*` (round pot, wooden dipper, drip) and `p3b-*` (jar with honeycomb): inpainted into the bottom-left quarter of `p1-d70-s901_00004_`. Picks H1–H8. The pot's dipper tip is the flat guide drawing (it ran above the mask), so redraw it or crop it if a pot is picked.
- 2026-12-11: batch 3, golden produce. Init = the picked cut-outs recoloured with `+level-colors` (egg gold, milk pale cream, honey lavender, wool pale gold), then img2img d0.55/0.65 (`g1-*`). Egg and star cream worked. Moon honey and starwool came out brown and beige, so `g2-*` inpainted the bottom half at d0.7/0.8: the honey turned lavender, but the starwool is still beige and sometimes grows a face. Next try: recolour W1 itself and add woven-in stars. **Gotcha:** use a unique output prefix; `g2-*` also matched an older session's `g2-em-*` files.
- 2026-12-11: batches 5–6, dishes. Guide `tools/art/dish_guide.py out.png 1|2` (3x2 on 1216x832, so each dish is about the produce's size). Prompt: the produce prompt + "cozy home cooking", "six dishes in a 3x2 grid", each slot named; negative adds chopsticks, spoon, table. `dsA1-*` and `dsB1-*` at d0.75/0.83 (d0.83 has more character). Animagine often swaps which dish lands in which slot, so picks are taken per dish from any sheet (all share one look). The weak four (omelette, peach tart, dragonfruit bowl, glowcap jelly) were redone on a 2x2 (`dsC1-*`): the jelly and omelette got better, the tart and dragonfruit bowl are still so-so. Pick sheet labels = dish number + letter.
- 2026-12-11: Molly picked H6 honey (jar with honeycomb, `p3b-d75_00003_`, crop 512x544+0+480). Cut to `app/art/barn/honey.png`. Batch 2 done.
- 2026-12-11: batch 12, later animals. **Anchor trick:** the init is a 2x2 with Molly's picked hen (`a3-d74-s802_00003_` top-left quarter) pasted top left and rough guides in the other three; the mask covers only those three, so the new animals take the hen's look. `b12s1-*` duck/goat/star-rabbit, `b12s2-*` chick/shimmer chick/moon-moth, d0.72/0.8. The style matches well. Moths sometimes grow faces on their wings (MM3 has them) and stand on a stalk; fix in the cut or re-inpaint.
- 2026-12-11: Molly picked GE3 golden egg (`g1-d65-s931_00004_` TL) and MH4 moon honey (`g2-d80_00004_` BL), cut to `app/art/barn/golden-egg.png` and `moon-honey.png`. GE3 has two faint dots on the egg; take them out in touch-up if they read as a face. Star cream and starwool were "not golden enough". Round `g3x-*`: init = her picked M3 milk and W1 wool cut-outs, recoloured with a gold gradient map (black → dark, mid → #e19614, white → bright gold) plus drawn stars, 2x2 on white; plain img2img at d0.45/0.55/0.65 with "shining rich gold, metallic gold" and "white, cream color, pale, beige" in the negative. **Lesson:** golden variants need the gold already in the init; the model won't push a pale init to gold. Picks SC4–SC9, SW3–SW8. d65_00001's wool grew a face (left out); SW7 may have a tiny mouth.
- 2026-12-11: Molly picked SC4 star cream (`g3x-d45_00001_` BL) and SW8 starwool (`g3x-d65_00003_` TR). Cut to `app/art/barn/star-cream.png` and `starwool.png`. Batch 3 done.
- 2026-12-11: Molly's dish picks: 1c pumpkin soup, 2b shortcake (she typed "tb"; read as 2b), 3a peach tart, 4a corn chowder, 6b mushroom stew, 9a pancakes, 10b punch, 12c glowcap jelly. Cut to `app/art/kitchen/<dish>.png` (corner flood fill from each 405x416 cell). Rejected: every omelette, every noodle bowl ("they made a cherry on top of the only one with noodles"; use common noodle-bowl toppings), every kale salad ("they all look like bowls of peas/edamame"). Dragonfruit bowl regenerated **using her approved bowls as the model**.
  - Redo guide `tools/art/dish_redo_guide.py`: pastes her approved pumpkin-soup bowl into three quarters and masks only the contents above the rim, so every bowl matches the house bowl exactly. `dr1-*` (d0.72/0.82): the kale salads worked; most noodle bowls turned into salads. `dr2-*` (d0.55/0.65, omelette and dragonfruit only): the dragonfruit came out pink. `dr3-*` (d0.6/0.7, a heap of noodles drawn into the guide, "salad, lettuce, cucumber, cherry" in the negative): real ramen heaps. The omelettes are still weak: Animagine draws omurice domes or flat buns. If none pass, next try a rolled tamagoyaki or a top-down omelette in a pan. Face risk: two egg halves can read as eyes (07e), and dragonfruit slices sometimes grow x-eyes (11k). Picks 05g–l, 07d–i, 08d–i, 11f–k.
- 2026-12-11: Molly picked 7h noodle bowl (`dr3-d70-s991_00004_` TR) and 8i kale salad (`dr1-d82-s971_00002_` BL), cut to `app/art/kitchen/noodle-bowl.png` and `kale-salad.png`. The omelettes were still all off. Dragonfruit was "much better, but the things are not stacked or put together in a realistic way".
  - Guide `tools/art/dish_redo2_guide.py`. Omelette (`dr4-*`): rolled tamagoyaki slices came out as little cakes (dropped). A round omelette in a pan seen from above worked best: picks 05m–r (05o and 05m are the best; 05p, 05q and 05r have blueberries or cherries on top).
  - Dragonfruit: thin neat rows (`dr4-*`) read as rows of teeth. **What works:** cover the whole smoothie surface in packed bands (dragonfruit, banana, granola, blueberries), clipped to the surface ellipse, at d0.5/0.6 (`dr5-*`). That gives a real acai-bowl look. Picks 11l–q.
- 2026-12-11: Molly picked 11l dragonfruit bowl (`dr5-d50-s1011_00001_` BL), cut to `app/art/kitchen/dragonfruit-bowl.png`. Omelette "heading in the right direction"; she asked for the filling to match the recipe (tomato + egg only). `dr6-*`: the guide in `dish_redo2_guide.py` now has tomato slices with seed pockets, and "berries, cherries, fruit, pizza, pepperoni" in the negative. Open omelettes in the pan work (picks 05s–x). The folded-in-pan version (05y, 05z) keeps the guide's hard fold line and reads less well. Watch for tomato slices that grow faces (d65-s1021_00002, d65-s1022_00001 were dropped).
- 2026-12-11: Molly picked 05x omelette (`dr6-d65-s1022_00003_` TR), cut to `app/art/kitchen/omelette.png`. Batches 5–6 done: all 12 dishes are in `app/art/kitchen/`. Touch-up note: the omelette has a small pink glint on the pan rim and a few lilac dots; take them out in PhotoCraft if they bother her.
- 2026-12-11: Molly picked G2 goat (`b12s1-d80_00004_` BL), R3 star-bunny "but with a smile" (`b12s1-d80_00002_` BR), K3 chick (`b12s2-d72_00001_` TR) and SK2 shimmer chick (`b12s2-d80_00002_` BL). Cut to `app/art/barn/goat.png`, `star-bunny.png`, `chick.png`, `shimmer-chick.png`. The bunny's wavy mouth was painted over with a feathered patch of her face colour, and an ω smile drawn in her maroon (#751343) with PIL. The chick and shimmer chick keep their floating sparkles.
  - Redo: the duck "looks almost like a lemon", and the moth too. Guide `tools/art/duck_moth_guide.py` (her hen still pasted top left as the anchor): a duck silhouette with the head on the body, upturned tail, wide flat bill and webbed feet, yellow and white; a moth sitting on fuzzy legs with tailed wings. `dm1-*` d0.65/0.75. The ducks now read as ducks (D4–D9). The moths lost the stalk, but the wings come out stiff and angular (the guide's straight polygons), and the hen anchor gives some of them a beak and bird feet (MM7–MM9). If the moths fail again: round the wings in the guide, put "beak, bird, bird feet" in the negative, and maybe drop the hen anchor for the moth.
- 2026-12-11: Molly picked D6 duck (`dm1-d75-s1032_00002_` TR), cut to `app/art/barn/duck.png`. Moth: "should be cuter :D". Guide `tools/art/moth_guide.py`: **anchor = her smiling star-bunny** instead of the hen (the hen anchor was what gave moths beaks). A chubby ball body like the pals, a fluffy ruff, big round wings with crescent moons, tiny feet; mint, lavender and pale-blue colourways. `mo1-*` d0.6/0.7, "beak, bird, insect legs, scary, bug" in the negative. Every result is a cute round pal. Picks MM10–MM18.
- 2026-12-11: Molly picked MM15 moon-moth (lavender, `mo1-d70-s1042_00003_` BL), cut to `app/art/barn/moon-moth.png` (the wing outline reaches x≈510 of the 512 cell; the neighbour starts at 517, so nothing is clipped). Batch 12 done. Every sheet so far is picked and cut. Next suggested: batch 13 (shimmer hen, cow, hive, sheep), then batch 4 (made-something poses) or batch 7 (perfect-dish look).
- 2026-12-11 (Molly away an hour; "generate all the assets", plus a critic). Every round below is on a pick sheet waiting for her:
  - **Batch 13 shimmer** (`tools/art/shimmer_guide.py`, `sh1p-*`/`sh1m-*`, d0.45/0.55): her picks with a pastel opal tint on the light areas, a gold star and sparkles. The pink colourway reads best; the mint makes the hen look a bit sickly yellow. The hive's mid-tone gold ignored the tint, so `sh2h-*` hue-shifted hive.png (`-modulate`) into pink, lavender, mint and pearl. Those look shimmery, but the shift also recoloured the grass mound (swap in the original mound when cutting). Sheet: `barn/shimmer-picks.jpg`.
  - **Batch 4 made-something** (`tools/art/made_guide.py`, `mk1-*`): her cut-outs plus their product (E1 egg, a pail, bees at the door, extra wool puffs), d0.5/0.6. At d0.5 the bees stay at the door; at d0.6 they turn into leaves. Sheet: `barn/made-picks.jpg`.
  - **Batch 7 perfect dish** (`tools/art/perfect_guide.py`): the overlay (a soft gold glow behind plus six gold sparkles in front, `design/art/kitchen/perfect/`) reads as "special" on any dish. The generated "perfect" dishes (`pf1-*`, d0.45/0.55) barely changed. **So "perfect" can be an overlay.** Sheet: `kitchen/perfect-test.jpg`.
  - **Batch 8 harvest icons** (`tools/art/harvest_guide.py`, `hv1-3-*`, masked d0.72/0.85): cropping the blooms didn't work (they have faces and dirt), so the guide keeps each bloom pixel-exact, finds its face (interior dark blobs and blush), and masks only the face and a drawn basket. Most faces are gone; some are left (a strawberry, the dragonfruit, kale, bok choy). The baskets read as planters; only d0.85 came out woven. Sheet: `kitchen/harvest-picks.jpg`.
  - **Batches 9–11 props** (`tools/art/props_guide.py`, `pr1ki/ba/ca-*`, d0.65/0.75). **Assumption:** drawn at the dishes' scale because the layouts aren't settled; rescale once the UI pass gives sizes. The output is flatter and more icon-like than the house style. The basket handles float (copied from the guide). The lanterns, pots, stove and apron are good. Name clash: the barn and basket sheets both came out as `pr1ba`, numbered 1–2 for the barn and 3–4 for the baskets. Sheet: `kitchen/props-picks.jpg`.
  - **Batch 16 decor** (`tools/art/decor_guide.py`, `dc1-*`): weathervane, gingham curtains, paper lantern, star lantern. The weathervane post runs into the lantern string below it (crop them apart); the d75_1 star lantern grew a face. Sheet: `barn/decor-picks.jpg`.
  - **Critic:** `design/art/critic/` has her verdicts as a dataset (`decisions.md`) and a brief for a vision subagent (`critic-brief.md`). The critic predicts blind (it isn't allowed to read this log), into `predictions-2026-12-11.md`. After Molly judges, score it in `critic-log.md`.
- 2026-12-11: Molly picked vane6 (`dc1-d75_00003_` TL; the lantern string below the base trimmed off) and curtain5 (`dc1-d75_00002_` TR), cut to `app/art/decor/weathervane.png` and `curtains.png`. Lanterns: paper "cuter, more round", star "cuter". Guide `tools/art/lantern_guide.py paper|star`: chubby near-spherical paper lanterns in peach, pink, butter and lavender with tassels; puffy round-tipped stars with a bow on top, a glow inside and a tassel. No faces. `ln1p-*`/`ln1s-*` d0.55/0.68. They stay close to the guide (flat); d0.68 (17–24) has more shading. The star tassels float below the star (guide gap). Sheet: `barn/lantern-picks.jpg`.
- 2026-12-11: Molly picked paper16 (`ln1p-d68_00001_` BR) and star20 (`ln1s-d68_00002_` BR), both lavender, cut to `app/art/decor/paper-lantern.png` and `star-lantern.png` (the star's tassel string came out joined). Batch 16 done except barn paint (waits for batch 14).
- 2026-12-11: Molly's picks, cut:
  - **Props:** potlid1 + potbubble1 (`pr1ki-d65_00001_` TL/TR, picked as a pair because they match) to `kitchen/props/pot.png`, `pot-bubbling.png`; stall2 and lanternoff2 (`pr1ba-d65_00002_` TL/TR) to `barn/props/stall.png`, `lantern.png` (the white inside the handle loop cleared); forge4 (`pr1ca-d75_00002_` TL) to `caves/moon-forge.png`; bench3 (`pr1ca-d75_00001_` BL) to `caves/charm-bench.png`; benchcharms1 (`pr1ca-d65_00001_` BR) to `caves/charm-bench-charms.png`.
  - **Her rule for multi-state assets: pick one, edit it into the other states.** `tools/art/lit_edit.py`: `moon-forge-lit.png` (the forge's purple recoloured to fire, yellow at the window's centre to red at the edge) and `barn/props/lantern-lit.png` (warm glass and a drawn flame).
  - **Shimmer:** hen2, cow2, sheep2 (`sh1p-d45_00002_` TL/TR/BR) and hive2 (lavender, `sh2h-d45_00002_` TR) to `barn/shimmer-*.png`. The hive's mound was recoloured back to the original grass green. Batch 13 done.
  - **Baskets:** every one "not correct". `tools/art/basket_guide.py`: empty wicker baskets with the handle ends on the rim (`bk1-*`); she picks one, then eggs get pasted in for the some/full states.
  - **Harvest:** redo as the veggie on its own. `harvest_guide.py ... solo` crops each bloom above its mound and masks the face and the bottom band. On the 3x2 sheets (`hs*`) the model mixed up cells (strawberries in the pumpkin cell) and the unmasked d0.55 kept the faces, so each ingredient was rerun alone (`hi-<name>`, 2x crop of its cell, its own prompt, masked d0.88).
- 2026-12-11: Molly picked the made-something poses hen5 (`mk1-d50-s1062_00002_` TL), cow2 (`mk1-d50-s1061_00002_` 512x490+512+0), hive1 (`mk1-d50-s1061_00001_` BL), sheep6 (`mk1-d60-s1061_00001_` 512x534+512+490; a stray line from the cell above trimmed), cut to `barn/*-made.png`. Batch 4 done (stills; the animator agent animates them).
  - **Apron:** "make the aprons cuter". `tools/art/apron_guide.py`: rounded bib, ruffled hem, big waist bow, a pocket with a motif (heart, strawberry, flower, star) in pink, cream, mint gingham and lavender, on a hook (`ap1-*`).
  - **Harvest, single-ingredient (`hi-*`):** the masked runs left half-veggies with flat bottoms and many kept eyes; usable: strawberry2, peach4, corn1, kale1–4, pumpkin4, button2, chanterelle4, toadstool1–4. Also ran unmasked d0.8 (`hu-*`) so the whole ingredient gets redrawn.
- 2026-12-11: Molly picked apron22 (`ap1-d65_00003_` TR), cut to `kitchen/props/apron.png` (the white triangle inside the neck strap cleared).
- 2026-12-11: baskets `bk1-*` rejected: no black outline on the handle's outer edge (PIL arcs grow inward, so the tan fill sat on the outer edge), and the handle should be tall like an Easter basket, so the veggies fit inside. Guide fixed; `bk2-*` d0.55/0.65 replace the sheet `barn/basket-picks.jpg`.
- 2026-12-11: Molly picked basket24 (`bk2-d65_00003_` BR), cut to `barn/props/basket.png` (handle loop cleared). `tools/art/basket_fill.py` makes `basket-some.png` (3 eggs) and `basket-full.png` (9 eggs) from it: her egg with its straw nest cropped off and the bottom closed with a drawn curve, tucked behind the rim. Preview: `barn/basket-states.jpg`. She mentioned veggies fitting in the basket; veggie-filled states not made yet.
- 2026-12-11: basket-some OK; basket-full (pyramid of 9) rejected. `basket_fill.py` now writes three full options: a (low packed heap of 11 small eggs), b (7 big eggs), c (8 eggs tilted like a natural pile). Sheet: `barn/basket-full-picks.jpg`.
- Harvest, text-only (`ht-<name>`, no init, 1024 txt2img, n4): faceless at last, but "sticker art" gave many dark backgrounds and white sticker borders, and some came out as several items (chanterelle4, enoki4). Mostly the first option of each is on white. The art no longer matches the garden plants. Sheet: `kitchen/harvest-solo-picks.jpg` (replaces the masked `hi-*` sheet).
- 2026-12-11: Molly picked full b, saved as `barn/props/basket-full.png` (eggs basket states done: `basket.png`, `basket-some.png`, `basket-full.png`). Harvest icons: "many of the fruit/veggies look of a lot of art styles that are not correct. why don't we just use the ones we already have": batch 8 = the existing bloom art, unchanged. This overrides "food has no faces" for ingredient icons only (the blooms are the garden pals). Batch 8 done.
