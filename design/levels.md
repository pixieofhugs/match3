# Levels 1–100: elements, schedule, curve

> Written 2026-12-09. Level files: `levels/0001.txt`–`0100.txt` (0001–0002 are Molly's; 0003–0100 were generated from this plan and are free to hand-edit).
> Art and asset list for these elements: `design/level-art.md`. File format: `ARCHITECTURE.md` § Level format.

## Status today
`core` plays holes, colours, power pieces and every blocker: gloom clouds, frost, star seeds, hex chains, mana jars, hex stones, hex brambles and invader towers. Their levels are retuned with the bot. The one-move bot never builds a power piece on purpose, and only a blast breaks a stone, so it under-reads stone levels; those cap at 40 moves (#67), except stone levels 87 and 99 (see § Difficulty knobs).

## Rules the plan follows (research)
1. **Order and curve first.** Decide the order elements arrive in and the difficulty curve before building levels (Playrix, [WN 2019](https://gameworldobserver.com/2019/09/27/playrix-levels-elements-match-3)).
2. **One new thing at a time.** An element is introduced alone, on an easy level with spare moves, then practised for 2–4 levels with nothing else new, then mixed with older ones. No level introduces two things.
3. **Complexity staircase.** Simple blockers first, complicated ones later. Late difficulty comes from layouts, goal mixes and tighter moves, not from piling on new blockers. New levels mix recent and long-known elements (King, [PocketGamer 2026](https://www.pocketgamer.biz/crafting-candy-crushs-difficulty-blockers-level-design-ai-and-the-complexity-staircase)).
4. **Every element behaves differently.** None is a reskin of another; layer counts are variations of one element, introduced as their own small step.
5. **Sawtooth, with relief.** A hard level is followed by an easy one. Hard spikes come every 6–9 levels from level 20, never in the first 19 ([Game Developer](https://gamedeveloper.com/design/the-player-s-progress-designing-levels-for-mobile-puzzle-games)). We keep the relief levels the industry dropped for KPIs: pillar 4, never punishing.
6. **Power pieces before obstacles.** Match, then each power piece, then combos, then the first blocker. This matches Dream Games' opening: match, rocket, bomb, then obstacle ([Royal Kingdom analysis](https://medium.com/@chrisjameswallace/royal-kingdom-the-next-puzzle-hit-from-dream-games-c7395e26b185)).
7. **About one new element per 8–10 levels.** Royal Match brings in 6 obstacles over its first 50 levels ([analysis](https://medium.com/@ekinmelissezer/game-analysis-for-royal-match-and-toon-blast-9c4bff8ef48b)). We bring in 7 blockers plus 2 layer steps by level 73, then nothing new.
8. **Beatable without magic items** (Playrix; PRODUCT pillar 2). No level needs the satchel.

## Difficulty knobs
In rough order of strength:
- **colours:** 4 (easy, lots of cascades) → 5 (normal) → 6 (hard levels only, from 54). Exception: jar levels mostly use 4 colours (at 5 the one-move bot did badly on them); medium jar levels 50, 51, 59, 63, 71, 80, 87, 92, 96, 99 do. Level 52 (jars, medium) stays at 5. See the #66 assumptions. #266 fixed the jar mediums with extra moves alone.
- **moves:** 20–35 (jar, hex chain and blocker levels may run outside it: 39 and 48 sit at 13, 65 at 9, 74 at 13, 77 at 14, 66 at 16; cloud/frost mediums 14, 22, 25, 26 at 11-18 (#721); 54, 60, 82, 88 and 92 at 37, 84 at 39, 56, 62 and 95 at 40, 93 at 42, 87 at 46, 71 at 52, 86 at 49; jar mediums 50, 51, 52, 59, 63, 80, 96 at 28–38); star-seed levels up to 46, and 99 at 62 (33, 47, 83, 90). The win-rate bot plays one greedy move at a time and can't set up a seed's drop or build a blast on purpose, so it needs spare moves on seed and stone levels to reach the § Schedule targets. Per #65's assumption, revisit with play data (#202).
  - **Check against a human** (too short for the bot curve; bramble and tower mediums are very easy for the bot): 39 and 48 (13 moves only work because the greedy bot never runs short of colour-goal gems), 65 (medium, 9), 74 (medium, 13), 77 (HARD, 14).
  - **Stale notes:** 62 (77%) and 86 (68%) sit fine; the old 12% and 53% numbers were stale since the #210 retune, not caused by the bot peeking.
  - Stone levels are capped at 40 moves because the bot can't plan blasts; real players should do better. Named exceptions: 87 (46) and 99 (62) mix goal stones with jars, and #266 retuned them with moves alone.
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
| 10 | **Invader tower** | `T` (2×2) | Fixed, 4 cells, 8 hits. Each adjacent hit or blast touching it takes one. At 0 the invader wizard inside flees with a poof. | `goal towers` | 73 |

The theme is the evil wizards' spells over the Cloud Kingdom: gloom, frost, hexes, stones and bramble, with their towers as the "boss" element. Star seeds and mana jars are Bumbleina's own magic you rescue, which ties the board to the garden.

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
| 71–80 | Towers | 73 invader tower | 71–72 mixes; 73–75 towers; 76 relief; **77 HARD**; 78 relief; 79–80 mixes |
| 81–90 | No new elements | – | relief at 81, 85, 89; **84, 88 HARD**; 90 medium-hard |
| 91–100 | The last push | – | relief at 91, 94, 98; **93, 97 HARD**; **100 HARD**: the invaders' fortress |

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
Greedy (peeking) bot, `winrate`, 200 seeds per level, after the #266 retune. Before = the same bot on the old levels; both columns rerun in #305 (before = the levels just before #300, after = master). Tier comes from each level file's header (1–2 count as easy, 100 as hard).

| tier | levels | before | after |
|---|---|---|---|
| easy | 42 | 97.9% | 98.1% |
| medium (incl. 2 medium-hard) | 45 | 70.4% | 78.5% |
| HARD | 13 | 61.7% | 61.7% |

Easy > medium > hard on average, and every hard level is followed by relief or an easy intro. No easy level is under 85% (lowest: 53 at 89%, 56 at 89.5%, 85 at 90%, 30 at 90.5%).

Levels changed (moves; win rate before → after):

| level | tier | moves | win rate |
|---|---|---|---|
| 49 | easy | unchanged | 94% |
| 50 | medium | 27 → 33 | 43% → 73% |
| 51 | medium | 26 → 30 | 55% → 71% |
| 52 | medium | 34 → 38 | 50% → 74% |
| 53 | easy | 30 → 32 | 87% → 89% |
| 59 | medium | 32 → 38 | 58% → 76.5% |
| 63 | medium | 25 → 28 | 57.5% → 76.5% |
| 71 | medium | 48 → 52 | 66.5% → 73.5% |
| 74 | medium | 11 → 13 | 54.5% → 77.5% |
| 80 | medium | 18 → 28 | 13% → 75% |
| 85 | easy | 30 → 32 | 86% → 90% |
| 87 | medium | 40 → 46 | 68.5% → 82% (was below the next hard, 88 at 69%) |
| 92 | medium | 24 → 37 | 15.5% → 76% (next hard 93: 68%) |
| 96 | medium | 24 → 32 | 30.5% → 83.5% (next hard 97: 60%) |
| 99 | medium-hard | 46 → 62 | 32.5% → 66.5% |

All fixed with moves alone; no level needed 4 colours beyond what it already had.

**Still low, by design or out of scope for #266:** HARD 77 sits at 35.5% (14 moves, flagged "check against a human"); HARD 45 at 53.5% and 36 at 57.5% are the next hardest. Bramble levels 86 and 100 may shift a point or two when `grow_bramble` reshuffles instead of redealing (#283).
Per-level numbers: rerun `winrate`.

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
- `cargo run --release --example winrate -- levels/*.txt` gives the greedy bot's win rate per level.
- When an element lands, rerun the bot on that element's levels and set moves so the curve above holds: easy ≫ medium > hard, with relief after each hard level.
