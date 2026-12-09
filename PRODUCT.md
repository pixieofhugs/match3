# Product Definition — *Starshine Sigils*

> Start here in every "go into design" / "go into architecture" session.
> Research backing: `research/match3-deep-research.md` (§ refs below point there).
> Last updated 2026-12-09.

## 1. One-liner
A cozy, magical-girl match-3 game for Android where **real-life habits are the currency**: they replace the "pay money" layer that commercial match-3s are built around, and they never punish you for skipping a day.

## 2. Audience and phases
**Android only. Molly is the primary customer.** Every decision optimizes for her phone (Pixel 9 Pro XL) and her habits; other players come later, if ever.

| Phase | Who | Distribution | Habit source |
|---|---|---|---|
| **1. Personal** (now) | Molly only | Sideloaded Android build | Molly's Habit Log sheet (Finch ticks, steps, workout/mindful, Fitbit AZM, Focus Friend). Reads only. |
| 2. Friends | A few testers | Sideload / Play internal testing | Same sheet or Health Connect |
| 3. Public | Play first; iOS only if ever needed | Store review, privacy policy | Health Connect / HealthKit, plus in-app habit check-offs |

Don't ship to stores until it's fun for Molly after lots of self-testing (research §8.1 #8).

## 3. Pillars
1. **Snappy.** Input response and animation feel instant. Native code, fast start-up, no loading spinners between levels.
2. **Habits replace money, not the puzzle.** Every level is beatable with no boosters (Playrix rule, §2). Habits make play *more generous*; skipping them never locks the game.
3. **Lean.** One puzzle mode plus one meta. Every system has to earn its place. The anti-reference is Township's sprawl.
4. **Cheerful, never guilty.** No HP loss, no wilting, no fragile streaks (Habitica lesson, §6).
5. **Hand-made levels.** Molly designs the levels herself, so the tooling has to make that fast and pleasant.

## 4. Theme and story
- **Aesthetic:** cute magical girls, a night sky, stars, moons, mana. Visual and voice cues are taken from **Cozy Coven** in World Zero (`WorldZeroPlayground/docs/adr/0050-wow-and-coven-visual-identity.md`):
  - pink marker-sticker cards (`#ec5f99`, `#f3b6d2`, `#fffdfa`)
  - moon phases on a night plate
  - ✨ as the main glyph
  - cozy-casual voice ("all done!")
- **Praise ladder** after cascades: `sweet · lovely · wonderful · magical · iconic` (replaces "Sweet! Divine!").
- **Title:** *Starshine Sigils* (sigil = a magic symbol). **Setting:** the Cloud Kingdom.
- **Premise (Molly writes the story):** evil wizards are attacking the Cloud Kingdom. The coven has to grow **[star power — name TBD]** to stop them. Keep the story very basic: short beats and one-line order notes from coven friends. No adventure mode.
- **IP caution:** moons plus magical girls sits close to Sailor Moon. Character designs and transformation imagery must be clearly original.

## 5. Core loops
```
 Habit done (Habit Log) ──► mana ✨  (daily cap; same rate every day, no decay)
          │
          ├─► lives / +moves on fail / pre-level boosters        (the "money layer")
          │
 Match-3 level ──► ingredients (stardust, moonbeams, dew…) ──► MERGE board
                                                                  │
                              merge up chains (moon phases, star chain, potions)
                                                                  │
                        orders from coven friends ──► [star power] ──► push back the evil wizards / restore the kingdom
```
- **Puzzle (primary, confirmed):** swap-to-match on a grid (confirmed; not tap-collapse); industry-standard specials and blockers (§3).
- **Meta: merge (confirmed).** Combine 2 identical items into the next tier. Candidate chains:
  - **Moon:** new → crescent → half → gibbous → full
  - **Star:** stardust → spark → twinkle → star → shooting star → constellation piece
  - **Potion:** dew → vial → tonic → elixir
- Merge is a large system, so v1 ships **one short chain**, the smallest version that proves the loop.

## 6. Habit integration
- **v1:** read Molly's Habit Log Apps Script endpoint (`doGet ?day=`; config in `~/.config/habit-log/env`). The day starts at 6am, matching Finch Bridge.
- The code sits behind one adapter (`HabitSource` → today's completions → reward rules), so Health Connect and HealthKit can plug in later without touching game logic (§8.1 #3).
- Reward rules: one currency (mana), a daily cap, nothing ever taken away.
- Health data stays read-only and on the device. Never use it for ads (Apple 5.1.3).

## 7. Tech decisions (settled)
- **Rust + macroquad.** Chosen for native speed and fast start-up. Targets: Linux desktop (editor, dev) and **Android only**. iOS is out of scope; macroquad keeps it possible later.
- **Workspace layout:**
  ```
  core/    board rules, seeded RNG, cascades, goals — pure Rust, no rendering; runs headless
  game/    macroquad app (phone + desktop)
  editor/  desktop level editor: core + egui panels, "play this level" button
  levels/  one text file per level, committed to git
  ```
- **Deterministic core:** the same seed and inputs always give the same result. That enables unit tests, replay files for bugs, and a bot that plays a level hundreds of times to estimate its pass rate (§2.2).

## 8. First milestone: the level editor
Most of Molly's hands-on time goes into making levels, so the tooling comes first:
1. `core`: grid, swap, match, cascade/refill from a seed, move limit, one goal type. Unit-tested.
2. `editor`: paint cells (holes, blockers), set the goal, move count and colors; save and load level files; playtest in the same window.
3. **Bot pass-rate:** a random or greedy bot plays the level N times and reports the win %, so difficulty is a number rather than a guess.
4. Only then: the phone build of `game`, juice, and the meta.

## 9. Non-goals (v1)
Card collections, adventure/expedition modes, live-ops events and timers, clans, ads, real-money purchases, a production-chain meta, more than one merge chain, iOS builds.

## 10. Open decisions
- Name for [star power].
- Mana exchange rates and the daily cap; do hard habits (exercise) pay more?
- How the game relates to Finch Bridge's TV and Games blocker: inside the budget, or the reward outside it?
- Level file format (RON vs JSON) and the v1 level-count target.
- Art: CC0 packs, commission, or AI-assisted? Probably the biggest solo cost.
