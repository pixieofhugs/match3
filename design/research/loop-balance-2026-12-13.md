# Loop balance: why puzzle 30 comes before player level 2 (2026-12-13)

Molly: "I can get to puzzle level ~30, but I don't know how to become player level 2, so the Kitchen isn't unlocked."
Tool: `meta/examples/loopcheck_curve.rs` (untracked; `cargo run --release -q -p coven-meta --example loopcheck_curve -- 15 0`). It drives the real `Save` API with `LEVEL_PAY` (Fair bot means, 50 games a level).

## 1. Sources, and how puzzle 30 needs no XP

**XP** has two sources:
- 1 XP per paid focus minute, granted when the session settles (`meta/src/xp.rs:11`, `meta/src/lib.rs:241`).
- 10 XP for the daily question (`meta/src/journal.rs:9`, `:129`).

There is nothing else; `SIGILS_XP` (`app/src/main.rs:3070`) works only in test runs. Level n→n+1 costs 75·n XP, so levels 2–7 sit at 75, 225, 450, 750, 1125 and 1575 XP.

**Moves** come from these sources:

| Source | Pays | Where |
|---|---|---|
| Starter gift | 60, once | `lib.rs:50` |
| Focus | 1 per paid minute | `focus.rs:178` |
| First-ever session | +paid minutes (double) | `bonus.rs:124` |
| First of day | +10 | `bonus.rs:10` |
| Return after 3+ days | +20 | `bonus.rs:12` |
| Sealed roll | 5/10/20/40, scaled by (min/25)^1.5 | `bonus.rs:14,151` |
| Want granted | +15 (needs a bloom, so focus) | `want.rs:8,59` |
| Welcome-back spell | one free level per break | `break_over.rs:96-115` |
| **Win** | **+moves_left** | `lib.rs:187` |

**The leak:** each legal swap draws one move from the bank (`main.rs:187-190`, `:3641`), and a win *also* credits `moves_left` (`lib.rs:187`). The leftover moves were never drawn, so a win's net change is **2·left − limit**, not the "refund" PRODUCT §5 describes. `sim.rs:145-157` models the intended rule instead (it draws the whole limit, then refunds the leftovers), so every sim number so far understates how fast the puzzle goes.

Net bank change per win, levels 1–30 (selected rows):

| lvl | limit | win% | left | app (2L−M) | intended (L−M) |
|---|---|---|---|---|---|
| 1 | 20 | 100 | 11 | +2 | −9 |
| 3 | 22 | 100 | 13 | +4 | −9 |
| 11 | 22 | 100 | 16 | **+10** | −6 |
| 15 | 22 | 100 | 17 | **+12** | −5 |
| 20 | 21 | 74 | 5 | −11 | −16 |
| 28 | 23 | 100 | 18 | **+13** | −5 |
| 29 | 22 | 48 | 6 | −10 | −16 |
| **sum, one win each** | | | | **−23** | **−335** |

Twelve of the thirty levels break even or pay. The player only needs focus for the hard levels, and a win on an easy level refills the bank.

**Starter gift only, never focusing (200 seeds):**
- Under the app's rule, the furthest level reached is min 13, **median 24**, max 35, all at 0 XP.
- Under the intended rule, it is a median of 5.

A human who leaves more moves than the bot goes further. One or two sessions (25–50 XP, still under 75) carry her past 30. **This matches Molly's report exactly.**

## 2. Does the game say how to level up?

What exists:
- **Main's locket** (`main.rs:1717-1721`) shows a bare number. Only on tap does it say "level 1 · N XP to go, one per focused minute · level 2 unlocks violet mana…, the kitchen wakes". This is the only place the word XP appears in the app.
- **Her thoughts** (`thoughts.rs:58`, `main.rs:1766`) say "at level 2: the kitchen wakes!".
- **House's sleeping spot** (`house_map.rs:97`) says "wakes at lv 2". The kitchen, barn, garden and herbarium plaques say "lv N" the same way.

Gaps (each with what to build):
1. **"Level" means two things on screen.**
   - The HUD reads "Level 30" (`main.rs:1345`) and LevelStart reads "level 30" (`main.rs:2039`).
   - Her thought "at level 2: the kitchen wakes!" reads as already passed.
   - The satchel's "napping till level 10" (`main.rs:1062`, `:2080`) means the *puzzle* level. Caves uses "map level" and "level" side by side (`caves.rs:106`, `:217`).
   - This breaks GLOSSARY's "avoid using level alone for the player level".
   - **Fix:** give the player level its own word everywhere (e.g. "star lv 2", or her heart/lantern), and keep "level" for boards only.
2. **FocusDone shows moves only** ("+N moves", `focus_done.rs:237-255`). It shows no XP and no "kitchen in 50 XP". **Fix:** add a "+25 XP" line to the tally, with progress toward the next unlock.
3. **No level-up moment.** `grant_xp` returns the new unlocks (`xp.rs:152-160`), but `Save::settle` (`lib.rs:241`) and the journal (`journal.rs:129`) throw the result away. **Fix:** a level-up card on FocusDone ("the kitchen woke!") that opens the place.
4. **The Win card** (`main.rs:2296-2305`) shows a seed, mana and "+left". It shows no XP and never says that focus is the way to the next place.
5. **The locket has no label and no progress bar.** Its popover is the only explanation, and only if you tap it.
6. **The recipe book hides unfound recipes** as "? ? ?" (design/ui/README.md Kitchen row). Even with the Kitchen open, she can't tell what to plant: Molly's exact complaint. **Fix:** show the ingredients of any recipe whose inputs are already unlocked.
7. **Nothing says the daily question pays XP.**

## 3. Dependency chain

Recipes (`kitchen.rs:107-120`) against the unlock table (`xp.rs:44-62`):

| Unlocks at | What wakes | Recipes it makes cookable |
|---|---|---|
| lv 1 | kale, corn, edamame, bok choy, strawberry, blueberry, cherry, peach | — (no kitchen) |
| lv 2 | kitchen, violet | kale salad, "dragonfruit bowl" (strawberry + blueberry, no dragonfruit: a naming bug) |
| lv 3 | barn, hen (egg per 25 focus min, 3 sun to light), pumpkin | **none**: every egg recipe also needs milk or tomato |
| lv 4 | cow (milk per 50 min), caves, 4th pot | pumpkin soup, corn chowder, pancakes, shortcake |
| lv 5 | bees (honey per 75 min), watermelon, 3rd burner | peach tart, punch |
| lv 6 | mushrooms (caves nooks nap till now) | mushroom stew, noodle bowl |
| lv 7 | tomato | omelette (the hen's simplest recipe, 4 levels after the hen) |
| lv 10 | glowcap | glowcap jelly |

Two things unlock before their inputs exist:
- **Violet mana at lv 2.** Violet gems are dealt only once the Caves wake at lv 4 (`caves.rs:47-50`). The only other source is the 30-minute sigil (`bonus.rs:58`), and the default 25-minute session never lights it. Her save holds 0 violet.
- **Eggs at lv 3,** which have no recipe until lv 4.

Days to each player level, playing first and focusing when the bank runs dry, up to 15 level attempts a day. Each cell is the day, then the puzzle level reached that day:

| Player level | 1 session/day, app rule | 1/day, intended | 2/day, app | 2/day, intended | 3/day, app | 3/day, intended |
|---|---|---|---|---|---|---|
| 2 (kitchen) | d3 / p32 | d3 / p18 | d2 / p28 | d2 / p19 | d1 / p15* | d1 / p15* |
| 3 (barn) | d9 / p57 | d9 / p30 | d5 / p57 | d5 / p26 | d3 / p37 | d3 / p27 |
| 4 (caves, cow) | d18 / p89 | d18 / p44 | d9 / p84 | d9 / p44 | d6 / p62 | d6 / p44 |
| 5 | d30 / p100 | d30 / p58 | d15 / p100 | d15 / p59 | d10 / p98 | d10 / p63 |

\* capped by the 15 attempts.

Under today's rule, the 100 levels run out before the cow arrives (1–2 sessions a day). Without the daily question's 10 XP, the kitchen takes 3 sessions at any pace.

## 4. Her save (backup 2026-12-11, before the fresh start)

Numbers only:

| Field | Value |
|---|---|
| xp | 503 (level 4) |
| wins / reached | 19 / 19 |
| bank | **455** |
| sessions | 28 |
| focused minutes that day | 162 |
| pots | 4, all planted |
| seeds held | **32** (9 pumpkin) |
| food | 10, unfed |
| energy | 3/10 |
| mana | rose 218, amber 186, sun 161, mint 41, sky 139, violet **0** |
| herbarium | 13 |
| kitchen | **book 0, dishes 0** (awake since lv 2) |
| barn | 1 egg; hen and cow lit |
| caves | 1 crystal |

This is her older, focus-heavy save, so it doesn't show the current "<75 XP" state. It does support the rest: moves pile up (455 unspent), seeds, mana and food are hoarded, the kitchen was never used, and violet never arrived.

## 5. Candidate curves

All three assume **fix 0**: drop the double pay. Either draw the level's limit at the start, or stop crediting `moves_left` at `lib.rs:187`. The sim already assumes this. Without fix 0, any curve is outrun by the board. With it, a 25-minute session (about 36 moves) buys about 3 wins.

**A. "The first focus opens the kitchen".** XP stays focus-only.
- Change: replace `xp_for` with a table of 25 / 75 / 150 / 275 / 450 / 700, then +75·n (`xp.rs:80`).
- Move tomato to lv 3 so eggs have the omelette (`xp.rs:58`).
- With the daily question counted:

| Player level | 1 session/day | 2/day | 3/day |
|---|---|---|---|
| 2 kitchen | day 1, p ≈ 6 | day 1 | day 1 |
| 3 barn | day 3, p ≈ 15 | day 2 | day 1 |
| 4 caves | day 5, p ≈ 25 | day 3 | day 2 |
| 5 | day 8 | day 5 | day 4 |
| 7 | day 20 | day 12 | day 9 |

- Trade-off: the purest fit with PRODUCT ("XP measures you"). Every unlock is literally a break taken. The later levels stay slow.

**B. XP per win (+3).**
- Change: a `WIN_XP` call to `grant_xp` in `level_won`. Measured, intended rule: kitchen d2 / d1 / d1, barn d7 / d4 / d3, caves d14 / d7 / d5 (at 1/2/3 sessions a day), puzzle ≈ 14–41 on those days.
- Trade-off: it blurs "XP = you". With fix 0, though, wins are focus-funded, so this is effectively about 1.4 XP per focus minute. It is the weakest at forcing breaks and still misses the kitchen on day 1 at 1 session a day.

**C. A focus-gated way home.**
- Change: puzzle levels 11, 26, 46 and 71 each need the next player level. The board pauses with "the next isle needs your focus"; reuse the BankEmpty pattern.
- Trade-off: it guarantees that the meta keeps pace with the board, and it is the strongest push toward breaks. It is also a hard wall, which is close to Township gating and at risk of feeling like a chore (pillar 4). It needs A's soft curve so the wall arrives rarely.

**Recommendation: fix 0 + A, plus the §2 copy fixes** (one word for the player level, XP on FocusDone, a level-up card, recipes that show their ingredients). Keep C in reserve if the board still outruns the meta after a week of play.
