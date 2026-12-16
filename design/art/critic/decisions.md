# Molly's art verdicts: the critic's dataset

Every pick sheet she has judged for the circle assets, with what she accepted, what she rejected, and her reason in her words.
A critic (a vision model shown these examples) reads a new pick sheet and predicts her verdicts before she sees it.
Comparing its predictions with her real verdicts shows how far it can be trusted. Add every new round here.

## Rules her verdicts teach (the rubric)
1. **It must read as the thing at a glance.** Rejected: a duck that "looks almost like a lemon", wool that read as a cloud, kale salads that "look like bowls of peas/edamame", omelettes that came out as domes, buns or tacos, rolled omelette slices that looked like cakes.
2. **Ingredients match the recipe.** Rejected: "a cherry on top of the only one with noodles". The omelette has to be egg and tomato, so blueberries or cherries on it are wrong.
3. **Food is arranged the way real food is.** The dragonfruit bowl was "much better, but the things are not stacked or put together in a realistic way". Accepted: toppings packed in sections, like a real acai bowl. Thin tidy rows read as teeth.
4. **Golden variants must be clearly gold.** Rejected star cream and starwool: "not golden enough" (pale cream or beige).
5. **Animals: cute, round and chubby, smiling.** The moth "should be cuter" (stiff angular wings, insect build). R3 bunny accepted "but with a smile": a flat or wavy mouth isn't enough.
6. **No faces on food or props.** House rule (food has no faces). Watch egg halves side by side reading as eyes, dragonfruit slices with x-eyes, tomato slices with mouths, wings with faces (MM3).
7. **No wrong-animal parts.** Moths with bird beaks or bird feet (from the hen style anchor) lost. A moth on a stalk lost.
8. **Some quirks are fine.** C4 cow was kept with little wings on her ears ("ADORABLE"). Don't flag cute oddities that don't break rules 1–7.
9. **Bowls should match the approved bowls** (white bowl with a tan zigzag band and handles, from 1c pumpkin soup).

## Sheets and verdicts
| Sheet (in `design/art/`) | Accepted | Rejected (reason) |
|---|---|---|
| barn/round1-picks.jpg | H1 hen, C4 cow, B1 hive, S2 sheep ("ADORABLE") | the rest: not chosen |
| barn/produce-picks.jpg | E1 egg, M3 milk, W1 wool | all honey ("redo honey") |
| barn/honey-picks.jpg | H6 (jar with honeycomb) | the rest: not chosen |
| barn/golden-picks.jpg | GE3 golden egg, MH4 moon honey | SC1–3 star cream, SW1–2 starwool: "not golden enough" |
| barn/golden-redo-picks.jpg | SC4, SW8 | the rest: not chosen |
| kitchen/dish-picks.jpg | 01c, 02b, 03a, 04a, 06b, 09a, 10b, 12c | every 05 omelette ("all off"); every 07 noodle bowl ("a cherry on top of the only one with noodles"); every 08 kale salad ("look like bowls of peas"); 11 dragonfruit: redo it using the approved bowls |
| kitchen/dish-redo-picks.jpg | 07h noodle bowl, 08i kale salad | 05g–l omelettes ("still all off"); 11f–k ("not stacked or put together in a realistic way") |
| kitchen/dish-redo2-picks.jpg | 11l dragonfruit bowl | 05m–r: "heading in the right direction", but the filling must match the recipe |
| kitchen/omelette-picks.jpg | 05x | the rest: not chosen |
| barn/later-animals-picks.jpg | G2 goat, R3 bunny (add a smile), K3 chick, SK2 shimmer chick | D1–3 duck ("looks almost like a lemon"); MM1–3 moth (redo) |
| barn/duck-moth-picks.jpg | D6 duck | MM4–9 moths ("should be cuter") |
| barn/moth-picks.jpg | MM15 | the rest: not chosen |
| barn/decor-picks.jpg | vane6 weathervane, curtain5 curtains | paperlantern1–6 ("regenerate cuter, more round"); starlantern1–6 ("could use a pass on being cuter") |
| barn/lantern-picks.jpg | paper16 (lavender), star20 (lavender) | the rest: not chosen |
| kitchen/props-picks.jpg | potlid1 + potbubble1 ("they do look so close": a matching pair), stall2, lanternoff2, forge4, bench3, benchcharms1 | every basket0/basket3/basketfull ("not correct"); lanternon and forgelit: not chosen, made instead by editing the unlit pick ("for assets in more than one condition this will often be the answer") |
| barn/shimmer-picks.jpg | hen2, cow2, sheep2, hive2 (lavender) | the rest: not chosen |
| barn/made-picks.jpg | hen5, cow2, hive1, sheep6 | the rest: not chosen |
| kitchen/props-picks.jpg (apron) | none | apron1–4: "make the aprons cuter" |
| kitchen/apron-picks.jpg | apron22 (cream, pink bow and ruffles, star pocket) | the rest: not chosen |
| barn/basket-picks.jpg (round 2, bk1) | none | all: the handle has no black outline on its outer edge; make it taller, like an Easter basket |
| barn/basket-picks.jpg (round 3, bk2) | basket24 (plain wicker, tall handle) | the rest: not chosen |
| barn/basket-states.jpg | basket-some (3 eggs) | basket-full (pyramid of 9 eggs): "full doesn't work" |
| barn/basket-full-picks.jpg | full b (7 big eggs, two rows) | a, c: not chosen |
| kitchen/harvest-solo-picks.jpg (hi, hu, ht rounds) | none | the text-only ones are "of a lot of art styles that are not correct"; decision: use the garden blooms we already have |
| kitchen/perfect-test.jpg | OV overlay ("good") | GEN: not chosen. Overlay flaw: "I can see the bloom cutting off in a square, which is sloppy" (glow reached the layer edge; fixed) |
| stove (props-picks.jpg, stove1-4) | stove3 | the rest: not chosen |
| kitchen/harvest-picks.jpg | none | redo as the veggie on its own, no basket (she chose option 1 of: alone / woven basket / cloth) |

"Not chosen" means it lost to a better option, not that it was bad. Only the "Rejected (reason)" entries are true negatives.

**Rule 10 (2026-12-11): an asset with more than one state (lit/unlit, empty/full) is one pick, edited into its other states.** Matching states beat separately generated ones.

## Critic predictions vs her verdicts
Filled in after each blind round: see `critic-log.md`.
| 2026-12-15 | kitchen | confounding concoction | picked C4 (cauldron bubbling over, heart steam, star) | "It's adorable!" | rejected: cm1 stew pots (faces, lids) |
| 2026-12-15 | kitchen | veggie soup | picked V6.2 (V6's bowl + "?" heart, veggie pieces inpainted) | "try v6 but with some veggie pieces" | rejected: plain broths V1–V5 |
| 2026-12-15 | kitchen | mushroom skewer → sautéed mushrooms | picked P14 (tan pan, button halves) | "let's make that sautéed mushrooms" | rejected: every skewer ("none of those look like mushroom skewers"); sm1 pans read as spinach |
| 2026-12-15 | kitchen | fruit cup | picked F4 (glass sundae, cherry pick with heart) | "fr is cute" → F4 | not chosen: F1–F3, F5, F6 |
