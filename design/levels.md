# Levels 1–100: elements, schedule, curve

> Written 2026-12-09. Level files: `levels/0001.txt`–`0100.txt` (0001–0002 are Molly's; 0003–0100 were generated from this plan and are free to hand-edit).
> Art and asset list for these elements: `design/level-art.md`. File format: `ARCHITECTURE.md` § Level format.

## Status today
`core` plays holes, colours, power pieces and every blocker: gloom clouds, frost, star seeds, hex chains, mana jars, hex stones, hex brambles and invader towers (the last not used before 101). Their levels are retuned with the bot. The one-move bot never builds a power piece on purpose, and only a blast breaks a stone, so it under-reads stone levels; they were capped at 40 moves (#67). The Fair bot breaks stones fine, and 56-58 now sit at 21-29 (see § Difficulty knobs).

## Rules the plan follows (research)
1. **Order and curve first.** Decide the order elements arrive in and the difficulty curve before building levels (Playrix, [WN 2019](https://gameworldobserver.com/2019/09/27/playrix-levels-elements-match-3)).
2. **One new thing at a time.** An element is introduced alone, on an easy level with spare moves, then practised for 2–4 levels with nothing else new, then mixed with older ones. No level introduces two things.
3. **Complexity staircase.** Simple blockers first, complicated ones later. Late difficulty comes from layouts, goal mixes and tighter moves, not from piling on new blockers. New levels mix recent and long-known elements (King, [PocketGamer 2026](https://www.pocketgamer.biz/crafting-candy-crushs-difficulty-blockers-level-design-ai-and-the-complexity-staircase)).
4. **Every element behaves differently.** None is a reskin of another; layer counts are variations of one element, introduced as their own small step.
5. **Sawtooth, with relief.** A hard level is followed by an easy one. Hard spikes come every 6–9 levels from level 20, never in the first 19 ([Game Developer](https://gamedeveloper.com/design/the-player-s-progress-designing-levels-for-mobile-puzzle-games)). We keep the relief levels the industry dropped for KPIs: pillar 4, never punishing.
6. **Power pieces before obstacles.** Match, then each power piece, then combos, then the first blocker. This matches Dream Games' opening: match, rocket, bomb, then obstacle ([Royal Kingdom analysis](https://medium.com/@chrisjameswallace/royal-kingdom-the-next-puzzle-hit-from-dream-games-c7395e26b185)).
7. **About one new element per 8–10 levels.** Royal Match brings in 6 obstacles over its first 50 levels ([analysis](https://medium.com/@ekinmelissezer/game-analysis-for-royal-match-and-toon-blast-9c4bff8ef48b)). We bring in 6 blockers plus 2 layer steps by level 64, then nothing new in part 1.
8. **Beatable without magic items** (Playrix; PRODUCT pillar 2). No level needs the satchel.

## Difficulty knobs
In rough order of strength:
- **colours:** 4 (easy, lots of cascades) → 5 (normal) → 6 (hard levels only, from 54). Exception: jar levels mostly use 4 colours (at 5 the one-move bot did badly on them); medium jar levels 50, 51, 59, 63, 71, 80, 87, 92, 96, 99 use 4 colours too. Level 52 (jars, medium) went to 4 colours in #773 (5 colours needed 50 moves). See the #66 assumptions.
- **moves:** 20–35 is the usual range; jar, hex chain, seed and blocker levels run outside it (11 to 78). Named exceptions to any move cap: jar levels 50, 51, 59, 71 and 99 run 55-78 moves (accepted in #786; jars always start empty, so there is no knob to trim them). Current counts are in the per-level table in § Win rates. The bots play one move at a time and can't set up a seed's drop or build a blast on purpose, so seed and stone levels need spare moves to reach the § Schedule targets. Per #65's assumption, revisit with play data (#202).
  - **Check against a human** (short move counts the bots may misread): 39, 48, 65, 74, 77.
  - Stone levels are capped at 40 moves; with the Fair bot 56-58 now sit at 21-29. Named exceptions: 59, 87 and 99 mix goal stones with jars.
- **goal size**
- **blocker count and layers**
- **board shape**

## The elements

Specs for `core`. Shared rules:
- **Fixed** elements fill a cell, never move or swap, and gravity passes them like a hole.
- **Adjacent** means the 4 orthogonal neighbours.
- **Hit** means one cascade wave: several adjacent matches in one wave still count as one hit.
- **Blast** means the area of a power piece going off.

| # | Element | Grid | Behaviour | Goal | First level |
|---|---|---|---|---|---|
| – | Row/Col clearer, Bomb, Star, combos | – | Already built (`core`). | – | 3, 5, 7, 9 |
| 1 | **Gloom cloud** | `1` | Fixed. A hit from an adjacent match or a blast removes it. | `goal clouds` | 11 |
| 2 | **Frost** | `frost` grid `1` | Lies under a piece. Clearing the piece on top (match or blast) removes it. | `goal frost` | 17 |
| 3 | **Thick / storm cloud** | `2` / `3` | A gloom cloud with 2 or 3 layers. Each hit takes one layer. | `goal clouds` | 24 (25 for 3) |
| 4 | **Star seed** | `*` | A colourless piece. It swaps and falls, but never matches and is never blasted. Collected when it reaches the lowest open cell of its column. At most 2 are on the board at once; more drop in from the top until the goal count has spawned. | `goal seeds N` | 30 |
| 5 | **Hex chain** | `&` | A gem of a random colour, tied in place. It can't be swapped and doesn't fall, but it still matches when others line up with it. That match, or a blast, clears the gem and the ribbon. | `goal ribbons` | 37 |
| 6 | **Deep frost** | `frost` grid `2` | Frost with 2 layers. Each clear above it takes one. | `goal frost` | 43 |
| 7 | **Mana jar** | `r o y g b p` | Fixed, with one colour. Each piece of **its colour** cleared next to it adds one charge. At 6 charges it bursts and clears. Blasts don't fill it. | `goal jars` | 49 |
| 8 | **Hex stone** | `x` | Fixed. Ignores matches; only a blast breaks it. It teaches you to make power pieces on purpose. | `goal stones` | 56 |
| 9 | **Hex bramble** | `v` | Fixed. One hit removes it. If a move clears no bramble, one bramble grows into a random adjacent plain gem (seeded RNG). It never grows over seeds, jars, stones or towers. | `goal brambles` | 64 |
| 10 | **Invader tower** | `T` (2×2) | Fixed, 4 cells, 8 hits. Each adjacent hit or blast touching it takes one. At 0 the invader wizard inside flees with a poof. | `goal towers` | part 2 (101+) |

The theme (#244): part 1 (levels 1–100) is Bumbleina's climb home, with no villains. Gloom and frost are weather; hex chains, stones and bramble are stray wild magic that the spells untangle, and they wear no villain crest. Star seeds and mana jars are Bumbleina's own magic you rescue, which ties the board to the garden. The invader tower belongs to part 2 (101+, the robo-wizards); no level in 1–100 uses it (#863). It stays in `core` and the editor.

## Schedule
Tags: **easy** = intro, practice or relief · **medium** · **HARD** = labelled hard on the level start screen (and pays a better seed, PRODUCT §6).

| Levels | Chapter | New | Shape of the curve |
|---|---|---|---|
| 1–10 | Basics | 3 clearer · 5 bomb · 7 star · 9 combos | All easy; 8 and 10 medium |
| 11–20 | Gloom | 11 gloom cloud · 17 frost | 11–15 cloud only, 15 relief; 17–18 frost only; 19 mix; **20 HARD** (first) |
| 21–30 | Layers | 24 thick cloud · 25 storm cloud · 30 star seed | 21 relief; 22–23 practise frost; 24–27 layers; 28 relief; **29 HARD**; 30 intro as relief |
| 31–40 | Seeds | 37 hex chain | 31–35 seeds (34 relief); **36 HARD**; 37–40 hex chains |
| 41–50 | Deep frost | 43 deep frost · 49 mana jar | 41 relief; 43–44 practise deep frost; **45 HARD**; 46 relief; 47–48 mixes; 49–50 jars |
| 51–60 | Stones | 56 hex stone | 51–53 jars (53 relief); **54 HARD** (first 6-colour level); 55 relief; 56–59 stones; **60 HARD** |
| 61–70 | Bramble | 64 hex bramble | 61 relief; 62–63 mixes; 64–66 bramble; 67 relief; 68 mix; **69 HARD**; 70 relief |
| 71–80 | Mixes | – | 71–72 mixes; 73–75 mixes of stones, bramble and frost; 76 relief; **77 HARD**; 78 relief; 79–80 mixes |
| 81–90 | No new elements | – | relief at 81, 85, 89; **84, 88 HARD**; 90 medium-hard |
| 91–100 | The last push | – | relief at 91, 94, 98; **93, 97 HARD**; **100 HARD**: the end of the climb, a big knot of wild magic (stones, bramble, chains) |

Hard levels: 20, 29, 36, 45, 54, 60, 69, 77, 84, 88, 93, 97, 100. Each one uses only elements that have had practice levels, and is followed by a relief level (4 colours, few blockers, spare moves) or an easy intro (after 29 and 36).

## Satchel: magic items
The satchel is already in the UI spec (`LevelStart`: 3 pre-level slots; `Board`: 4 in-level slots), but no items were defined yet. These follow the genre standard set (Candy Crush, Royal Match), renamed for the theme. Each one unlocks with 3 free uses, on a level right after a practice run, never on an intro level.

| Item | When | Effect | Unlocks at |
|---|---|---|---|
| **Comet charm** | pre-level | Start with a Row/Col clearer on the board | 10 |
| **Moon pin** | in-level | Tap a cell: clear that piece, or one layer of a blocker | 12 |
| **Bomb charm** | pre-level | Start with a Bomb | 16 |
| **Fairy swap** | in-level | Swap any two adjacent pieces, even without a match | 21 |
| **Star charm** | pre-level | Start with a Star | 26 |
| **Shooting star** | in-level | Clear a whole row | 32 |
| **Teacup twirl** | in-level | Shuffle the board | 42 |

**Using an item never costs a move**, from the level or the move bank (genre standard; moves only come from focus). In `core`, each in-level item is its own action next to `swap`: it returns `Step`s like a swap does, runs the cascade, and leaves `moves_left` alone. Pre-level charms place their power piece on random plain cells after the deal.

**Open (meta, not decided):** where items come from after the free ones. PRODUCT §3 rules out buying moves, not items. The garden fits: `plants.md` already suggests carnivorous plants as pre-level boosters. Add this to PRODUCT §10.

## Intro moments
Every **New** level above opens with a one-card intro: the element's art, one line of copy and a pointing hand on the first useful move. Mockups: `design/ui/screens/ElementIntro.png` (element intro) and `design/ui/screens/ItemUnlock.png` (item unlock); routing in `design/ui/README.md`.

## Win rates
The curve tool is the **Fair** autoplayer (`Game::fair_move`): it judges a move by its first wave only and never peeks at the refill, so it plays closest to a person. The greedy bot (`winrate`) peeks at refills, which flatters jar levels by up to 60 points (#773), so it stays as a reference column only. 200 seeds per level; tier comes from the level file (`hard` line, "medium" in the header, else easy).

The Fair column was rerun for all 100 levels (200 seeds) after #918 and #920; the greedy column and its tier means were not. Bands the Fair column must sit in: easy/relief at least 85%; medium 70-88%; HARD 45-65% and below every medium in its chapter; every HARD followed by relief. An `#[ignore]` test (`tier_matches_fair_band`, `RUNS=100 cargo test --release --test autoplay tier_matches -- --ignored`) fails when a level in 14-100 sits outside its tier's band, with 2.5 standard errors of slack (12.5 points at RUNS=100), so 16 and 68 (medium, 90%) and 100 (HARD, 44.5%) pass while sitting just outside the stated bands.

| tier | levels | Fair | greedy |
|---|---|---|---|
| easy | 42 | 98.5% | 98.6% |
| medium (incl. 2 medium-hard) | 45 | 82.8% | 83.9% |
| HARD | 13 | 54.8% | 59.5% |

### Levels 30-100 retune (#773)
Jar levels were walls under Fair (49-52 cost about 390 focus minutes together), stone levels 56-58 had 15-27 spare moves, and HARD 54, 60, 69, 87, 88 were easier than their mediums. Fixes are moves only, except level 52, which went to 4 colours (it would have needed 50 moves). Jar levels 50, 51, 59, 71 and 99 were already at 4 colours and there is no per-level jar-charge knob, so they run 55-78 moves. `BURST` is unchanged. Level pay for `sim` (`meta/src/level_pay.rs`) is regenerated from the Fair bot.

Full per-level table, all 100 levels. Moves and Fair win (moves left) are shown as before -> after where #773 changed the level; greedy is after. Levels 1-13 have no Fair band yet (tuned with the greedy bot).

| level | tier | moves | Fair win (moves left) | greedy win |
|---|---|---|---|---|
| 1 | easy | 20 | 100% (12.2) | 100.0% |
| 2 | easy | 18 | 100% (8.8) | 98.0% |
| 3 | easy | 22 | 100% (14.7) | 100.0% |
| 4 | easy | 20 | 100% (12.2) | 100.0% |
| 5 | easy | 22 | 100% (12.9) | 100.0% |
| 6 | easy | 20 | 98% (8.4) | 99.0% |
| 7 | easy | 22 | 100% (12.1) | 100.0% |
| 8 | medium | 20 | 98% (8.8) | 100.0% |
| 9 | easy | 20 | 100% (10.8) | 100.0% |
| 10 | medium | 22 | 100% (11.7) | 100.0% |
| 11 | easy | 22 | 100% (16.4) | 100.0% |
| 12 | easy | 22 | 92% (8.4) | 94.5% |
| 13 | easy | 22 | 98% (10.8) | 99.0% |
| 14 | medium | 11 | 87% (2.9) | 86.0% |
| 15 | easy | 22 | 100% (17.1) | 100.0% |
| 16 | medium | 30 | 90% (13.6) | 79.5% |
| 17 | easy | 22 | 100% (15.4) | 100.0% |
| 18 | easy | 22 | 98% (11.5) | 96.0% |
| 19 | medium | 20 | 80% (6.4) | 83.5% |
| 20 | HARD | 21 | 62% (5.0) | 68.5% |
| 21 | easy | 22 | 100% (11.9) | 100.0% |
| 22 | medium | 15 | 85% (4.4) | 88.5% |
| 23 | medium | 30 | 78% (12.8) | 70.0% |
| 24 | easy | 24 | 100% (15.8) | 100.0% |
| 25 | medium | 16 | 84% (4.4) | 89.0% |
| 26 | medium | 18 | 88% (5.3) | 94.5% |
| 27 | medium | 31 | 88% (15.0) | 75.0% |
| 28 | easy | 23 | 100% (18.0) | 100.0% |
| 29 | HARD | 22 | 58% (4.9) | 68.5% |
| 30 | easy | 26 | 92% (11.9) | 90.5% |
| 31 | easy | 30 | 96% (15.8) | 94.0% |
| 32 | medium | 25 -> 31 | 58% (7.2) -> 78% (10.1) | 85.5% |
| 33 | medium | 44 -> 36 | 88% (20.0) -> 84% (14.2) | 63.5% |
| 34 | easy | 22 | 100% (13.4) | 100.0% |
| 35 | medium | 28 -> 37 | 56% (6.4) -> 84% (12.1) | 93.0% |
| 36 | HARD | 27 | 54% (4.9) | 57.5% |
| 37 | easy | 22 | 100% (15.1) | 100.0% |
| 38 | easy | 22 | 98% (11.7) | 98.5% |
| 39 | medium | 13 -> 18 | 66% (3.6) -> 86% (6.9) | 92.0% |
| 40 | medium | 24 -> 29 | 66% (7.1) -> 84% (10.5) | 92.0% |
| 41 | easy | 22 | 100% (16.5) | 100.0% |
| 42 | medium | 30 | 82% (15.6) | 73.0% |
| 43 | easy | 32 | 94% (12.5) | 93.0% |
| 44 | medium | 28 | 78% (9.0) | 71.5% |
| 45 | HARD | 22 -> 27 | 31% (5.0) -> 55% (7.2) | 71.5% |
| 46 | easy | 22 | 100% (17.3) | 100.0% |
| 47 | medium | 46 | 84% (20.1) | 72.0% |
| 48 | medium | 13 -> 19 | 54% (3.1) -> 84% (7.1) | 88.0% |
| 49 | easy | 24 -> 36 | 57% (5.4) -> 96% (12.8) | 100.0% |
| 50 | medium | 33 -> 55 | 14% (2.3) -> 78% (13.8) | 99.5% |
| 51 | medium | 30 -> 55 | 10% (2.9) -> 80% (14.3) | 99.5% |
| 52 | medium | 38 -> 23 (5 -> 4 colours) | 33% (5.7) -> 80% (5.9) | 99.5% |
| 53 | easy | 32 -> 40 | 72% (7.1) -> 93% (12.5) | 98.5% |
| 54 | HARD | 37 -> 30 | 72% (13.1) -> 60% (9.9) | 53.0% |
| 55 | easy | 22 | 100% (12.2) | 100.0% |
| 56 | easy | 40 -> 26 | 100% (26.6) -> 92% (15.7) | 81.5% |
| 57 | medium | 32 -> 21 | 96% (17.6) -> 82% (10.3) | 63.0% |
| 58 | medium | 35 -> 29 | 95% (14.8) -> 84% (10.7) | 66.5% |
| 59 | medium | 38 -> 59 | 34% (6.5) -> 81% (17.1) | 99.0% |
| 60 | HARD | 37 -> 30 | 72% (11.4) -> 56% (7.8) | 57.5% |
| 61 | easy | 22 | 100% (14.2) | 98.0% |
| 62 | medium | 40 -> 34 | 88% (20.6) -> 84% (16.0) | 63.5% |
| 63 | medium | 28 -> 36 | 60% (5.7) -> 85% (10.6) | 96.5% |
| 64 | easy | 24 | 100% (18.0) | 99.5% |
| 65 | medium | 9 -> 13 | 62% (2.5) -> 80% (5.2) | 85.0% |
| 66 | medium | 16 | 78% (4.8) | 77.5% |
| 67 | easy | 22 | 100% (18.1) | 100.0% |
| 68 | medium | 24 -> 36 | 46% (6.2) -> 90% (13.0) | 94.5% |
| 69 | HARD | 26 -> 16 | 80% (10.8) -> 46% (5.3) | 36.5% |
| 70 | easy | 26 -> 30 | 82% (6.7) -> 92% (9.6) | 99.5% |
| 71 | medium | 52 -> 61 | 59% (11.3) -> 74% (16.3) | 81.0% |
| 72 | medium | 34 | 80% (10.9) | 81.0% |
| 73 | easy | 26 | 100% (20.2) | n/a (#863) |
| 74 | medium | 15 -> 34 | 84% (2.9) -> 75% (15.4) | n/a (#863) |
| 75 | medium | 22 | 88% (8.3) | n/a (#863) |
| 76 | easy | 24 | 100% (19.5) | n/a (#863) |
| 77 | HARD | 19 -> 36 | 57% (2.6) -> 49% (11.3) | n/a (#863) |
| 78 | easy | 22 | 100% (17.5) | 100.0% |
| 79 | medium | 36 | 72% (11.0) | n/a (#863) |
| 80 | medium | 46 | 86% (10.9) | n/a (#863) |
| 81 | easy | 24 | 100% (18.3) | 100.0% |
| 82 | medium | 37 -> 33 | 89% (17.3) -> 81% (14.1) | 75.5% |
| 83 | medium | 40 | 76% (17.1) | 72.0% |
| 84 | HARD | 33 -> 46 | 52% (7.1) -> 48% (11.9) | n/a (#863) |
| 85 | easy | 32 -> 43 | 65% (7.3) -> 96% (15.4) | 100.0% |
| 86 | medium | 49 -> 59 | 65% (21.5) -> 70% (28.6) | 62.0% |
| 87 | medium | 46 -> 42 | 88% (16.2) -> 80% (12.6) | 75.5% |
| 88 | HARD | 19 | 62% (5.9) | n/a (#863) |
| 89 | easy | 22 | 100% (13.8) | 100.0% |
| 90 | medium | 45 -> 49 | 70% (13.5) -> 84% (15.2) | 74.0% |
| 91 | easy | 22 | 100% (17.4) | 100.0% |
| 92 | medium | 49 | 82% (10.6) | n/a (#863) |
| 93 | HARD | 42 -> 36 | 69% (14.1) -> 58% (9.8) | 60.0% |
| 94 | easy | 24 | 100% (19.7) | n/a (#863) |
| 95 | medium | 40 | 84% (13.4) | 67.0% |
| 96 | medium | 32 -> 44 | 44% (5.0) -> 86% (12.2) | 98.5% |
| 97 | HARD | 34 -> 40 | 62% (10.0) -> 60% (12.2) | n/a (#863) |
| 98 | easy | 22 | 100% (12.5) | 100.0% |
| 99 | medium | 62 -> 78 | 58% (10.6) -> 86% (20.2) | 93.5% |
| 100 | HARD | 25 -> 42 | 48% (5.0) -> 44.5% (12.0) | n/a (#863) |

### Levels 73-100 without the tower (#863)
The invader tower left part 1. Its 13 levels (73-77, 79, 80, 84, 88, 92, 94, 97, 100) were rebuilt with stones, bramble and chains, same tier and same place in the sawtooth; 100 is now a big knot of wild magic (stones, bramble, chains), HARD. Fair bands (200 seeds) are in the table above: the "before" half of a changed row is the old tower level. Bands were rerun after the `fair_move` fix (#920), along with 54, 60 and 90; 100 sits at 44.5% (its stray clouds removed, #921), inside the band test's slack under HARD's 45%. The greedy column was not rerun. Stone levels 84 (46 moves) and 100 (42) run past the 40-move stone cap: only blasts break stones, and fewer stones did not help enough.

### Levels 14-29 curve (#721, #720; play data for #202)
Source: the Fair (non-peeking) autoplayer, `RUNS=200 WHO=fair cargo test --release --test autoplay report -- --ignored --nocapture` (win % and moves left on win). Note `winrate` is a different, stronger greedy bot that judges on peeked refills; the table above and the #266 rows came from it.
The mediums 14, 22, 23, 25, 26 played like easy levels (92-100% Fair), so their moves were trimmed into the 78-88% band; layouts and goals unchanged. 29 (HARD) was a wall at 46% and got 2 more moves. Level 28 was a byte copy of 15, so it is now a new relief (thick clouds, 2 layers, spread out, 4 colours). A test fails if two level files share a body.

| level | tier | moves | Fair win (moves left) |
|---|---|---|---|
| 14 | medium | 24 -> 11 | 100% (15.2) -> 84% (3.2) |
| 22 | medium | 24 -> 15 | 96% (12.3) -> 82% (4.6) |
| 23 | medium | 35 -> 30 | 92% (15.5) -> 84% (11.6) |
| 25 | medium | 24 -> 16 | 98% (11.6) -> 84% (4.5) |
| 26 | medium | 25 -> 18 | 96% (11.4) -> 84% (5.3) |
| 29 | HARD | 20 -> 22 | 46% (3.9) -> 56% (5.0) |
| 28 | easy | 22 -> 23, new layout | 100% (17.1, a copy of 15) -> 100% (18.2) |

Left easy on purpose: 15, 17, 21, 24, 28.

## Retuning
- `RUNS=200 WHO=fair cargo test --release --test autoplay report -- --ignored --nocapture` gives the Fair bot's win rate and moves left per level (the curve tool; `ONLY=50,51` plays just those levels).
- `cargo run --release --example winrate -- levels/*.txt` gives the greedy bot's win rate, for reference.
- When an element lands, rerun the Fair bot on that element's levels and set moves so the curve above holds: easy >> medium > hard, with relief after each hard level. Then regenerate the pay table: `cargo run --release -q -p coven-core --example levelpay > meta/src/level_pay.rs`.
