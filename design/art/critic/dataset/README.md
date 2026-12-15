# Critic dataset

Molly's art-pick verdicts as labelled images, for a local vision model (LLaVA-style) to learn or be few-shot prompted with.

- `images/<sheet>__<option>.jpg`: every tile from every pick sheet, cropped from its source generation at the same geometry the sheet used, fitted to 384x384 on white. `images/final__<dir>-<name>.jpg` are the cut assets she approved (`app/art/{barn,kitchen,decor,caves}/**`).
- `labels.jsonl`: one line per image: `image, sheet, item, option, verdict, reason, rule, round`.
- `llava.json`: the `picked` and `rejected` entries as LLaVA conversations ("accept" or "reject: <reason>").

## Counts (841 images)
| verdict | n |
|---|---|
| picked | 111 (56 sheet tiles + 55 finals) |
| rejected | 378 |
| not_chosen | 280 |
| pending | 72 |

`llava.json` has 489 entries. The rejects are lopsided: 270 of them are harvest icons (four whole sheets rejected at once), so balance or subsample by item before training.

## How the labels were made
- The ground truth is the verdict table in `../decisions.md` (commit 11583c4), checked against her own messages in the session transcript. Reasons quote her words, lightly de-typo'd.
- `picked`: she named it. `rejected`: she turned it down with a reason (true negative). `not_chosen`: another option on the same sheet won. `pending`: no verdict yet.
- `rule` is the rubric number from `decisions.md` when it clearly applies, otherwise null.
- `round` counts which attempt this is for that item (for example, omelette: dish-picks 1, dish-redo 2, dish-redo2 3, omelette-picks 4).
- The tile maps came from the pick lists in the session scratchpad (`*-picks*.txt`) and from the inline montage commands in the transcript. The build script is `scratchpad/ds/build.py`, which won't be kept if the scratchpad is cleared.

## Known gaps and judgement calls
- `basket-full-picks`: tiles re-made from the source PNGs `basket-full-{a,b,c}.png` on white.
- `basket-states`: tiles come from the preview PNGs `bf-basket*.png` (teal background). The `empty` tile is basket24 again, labelled picked.
- `harvest-solo-picks-hs` (72, pending): an earlier version of the harvest-solo sheet that was overwritten before she judged it.
- `harvest-solo-picks-hi` and `-hu`: her "a lot of art styles that are not correct" was said about the text-only `ht` round. The decisions row covers the hi, hu and ht rounds, so all three are labelled rejected with that reason.
- `harvest-picks`: the labels follow the sheet's cell positions, but the model sometimes drew a different ingredient in a cell. The `item` is the intended one, which may not match what the picture shows.
- `props-picks` stove3 was picked (circle-assets.md, 2026-12-11); stove1, 2 and 4 are `not_chosen`.
- `perfect-test`: she picked the OV overlay; GEN is `not_chosen`.
- Rejections whose reason is only "redo" (produce honey Y1–3: "redo honey"; later-animals MM1–3: "try moon moth again") are kept as `rejected` because `decisions.md` lists them that way. They carry little signal.
- `lanternon`/`forgelit` are `not_chosen`, with a reason that cites rule 10 (lit states were made by editing the unlit pick instead).

## Storage
Images are JPEG q88 (white background, 384px) to keep the repo small. Built by `tools/art/critic_dataset.py`, which reads the session scratchpad: its sources are gone once that is cleared, so add new verdicts by hand (a row in labels.jsonl + an image) or adapt the script.
