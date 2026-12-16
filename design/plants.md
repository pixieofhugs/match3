# Plants

> Product rules live in `PRODUCT.md` §5; words in `GLOSSARY.md`. Settled 2026-12-09.

- 5 categories × 6 species = 30 plants.
- Plants grow from **green mana** and keep their natural colours: no tinting (Molly, 2026-12-09). The other mana colours do other jobs (purple: magic crystals).
- Each species comes in normal or shimmer, so 30 × 2 = **60 collectibles**. Shimmer is drawn in code (sparkle overlay) on the same art.
- Every category has the same rarity split: 2 common, 2 dewy, 1 starlit, 1 moonkissed.
- **v1 ships fruits, veggies and mushrooms** (18 plants; mushrooms count as plants). The other categories unlock with XP as their art lands.

| Category | Job | Common | Dewy | Starlit | Moonkissed |
|---|---|---|---|---|---|
| Veggies (v1) | food: harvest to fill her energy | kale, corn | edamame, bok choy | pumpkin | tomato |
| Fruits (v1) | food | strawberry, blueberry | cherry, peach | watermelon | dragonfruit |
| Mushrooms | food, grown in the Caves' nooks (never garden pots, #439) | button, enoki | chanterelle, morel | toadstool | glowcap |
| Flowers | kept as garden decoration; later, gifts for friends | daisy, tulip | sunflower, lavender | rose | moonflower |
| Carnivorous | collection and decoration in v1; later they guard the kingdom (maybe a pre-level booster) | sundew, butterwort | pitcher plant, bladderwort | cobra lily | venus flytrap |

Every food plant gives the same energy when harvested; rarity is for the collection, not the meter.

A seed grows into one thing and is used up: harvesting empties the pot (#532). Fruit trees that keep producing, Stardew-style, are a possible later mechanic; nothing is built for them.

Only the veggie tiers were picked by Molly. The tiers in the other rows are Claude's draft and can be swapped freely.

## Art (v1, 2026-12-09)

`app/art/plants/<species>-{sprout,bud,bloom}.png`, loaded by `app/src/plants.rs` (desktop preview: **K**).
Every stage rises out of its own soil mound, so it sits on the pot sprite. Natural colours are final.
Made locally (Animagine, no LoRA): style anchor is the kale/corn sheet `r5-kc-d68_00002`. Other plants were inpainted under its kale row
(`tools/art/stage_guide.sh`, `comfy_gen.py` with `mask`, cut by `split_stages.py`). Raw sheets: desktop `~/Projects/ComfyUI/output/r5-*`, `r6-*`.

## Crystals (purple mana, art 2026-12-09)

Amethyst, ruby, sapphire, diamond, opal, emerald, all with faces, each sitting on a rock, in the same three stages.
Art: `app/art/crystals/<crystal>-{sprout,bud,bloom}.png`, loaded by `Plants::crystals()` (desktop preview: press **K** twice).
Made like the plants (`STAND=rock tools/art/stage_guide.sh`); raw sheets on the desktop: `g1a-d62_00004`, `g2-em_00003`.
They grow in the Caves' crystal nooks (#439). A grown crystal's magic sets into one satchel charm at the charm bench (`meta/src/caves.rs` `CHARM_OF`: amethyst star charm, ruby bomb charm, sapphire moon pin, diamond comet charm, opal teacup twirl, emerald fairy swap), and the crystal goes back to a baby and regrows on focus minutes. At the moon forge its magic returns as mana (#444). Diamond offers a choice of all six colours.

## Mushrooms (art 2026-12-09)

Six mushroom pals, characters first rather than true-to-species. Each has little arms and a face, and every stage rises out of a soil mound like the plants:
button (cream pal), enoki (cream blob with a cluster of tiny orange caps on its head), chanterelle (wide orange spotted cap),
morel (pink waving pal in a brown cap; reads more like a porcini), toadstool (red cap, white spots), glowcap (raver: neon purple cap, glowing dots, glow stick).
Animagine can't draw real enoki or morel, so those slots use the pals Molly picked.
Art: `app/art/mushrooms/<name>-{sprout,bud,bloom}.png`, loaded by `Plants::mushrooms()` (desktop preview: press **K** three times).
Made like the plants, guided by figures cut from her concept picks; raw sheets on the desktop: `m4-button-enoki-d65_00004` (button), `_00003` (enoki),
`m4-chanterelle-morel-d55_00004`, `m4-toadstool-glowcap-d65_00002` (toadstool), `m5-glowcap-d72_00001` (glowcap).
Mushrooms count as plants (the default recorded on #9): they drop seeds like any other unlocked category, but only once the Caves are awake, and the seeds are planted in the Caves' mushroom nooks with violet mana (Molly, #439). A mushroom already growing in a garden pot from before stays there.
