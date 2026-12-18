# Product Definition — *Starshine Sigils*

> Start here in every "go into design" / "go into architecture" session.
> Research backing: `research/match3-deep-research.md` (§ refs below point there).
> Last updated 2026-12-09 (pass 2: garden meta, pomodoro moves, Princess Bumbleina; grilled with research/garden-meta.md, move-economy.md, neglect.md).

## 1. One-liner
A cozy, magical-girl match-3 game for Android where **doing good things in real life is the currency**: it replaces the "pay money" layer that commercial match-3s are built around, and it never punishes you for skipping a day. You're taking care of **Princess Bumbleina** and her garden kingdom, Finch-style. v1's good thing is **focus time**: a built-in pomodoro timer pays out moves.

The slot-machine pull of match-3 is the point, aimed at good behaviour. Making it compelling is a design goal (its own session), within pillar 4: never guilt, never punishment.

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
2. **Focus is the key.** Moves only come from focus. Every level can be beaten with no boosters (Playrix rule, §2); focus makes play possible and more generous.
3. **Lean.** One puzzle mode plus one meta. Every system has to earn its place. The anti-reference is Township's sprawl.
4. **Cheerful, never guilty.** Bumbleina is never harmed, sad at you, or in debt. You feel absence through what she saved up to share with you, never through damage. No HP loss, no wilting, no fragile streaks. (Evidence: `research/neglect.md`, Habitica lesson §6.)
5. **Hand-made levels.** Molly designs the levels herself, so the tooling has to make that fast and pleasant.
6. **Moves are never sold.** If money ever enters (phase 3), it buys cosmetics or the like, never moves. Selling moves would cut the focus = play link. Money never buys output. Extra Kitchen burners and Barn stalls come only from levelling up.

## 4. Theme and story
- **Aesthetic:** cute magical girls, a night sky, stars, moons. Visual and voice cues are taken from **Cozy Coven** in World Zero (`WorldZeroPlayground/docs/adr/0050-wow-and-coven-visual-identity.md`):
  - pink marker-sticker cards (`#ec5f99`, `#f3b6d2`, `#fffdfa`)
  - moon phases on a night plate
  - ✨ as the main glyph
  - cozy-casual voice ("all done!")
- **Praise ladder** after cascades: `sweet · lovely · wonderful · magical · iconic` (replaces "Sweet! Divine!").
- **Title:** *Starshine Sigils* (sigil = a magic symbol). **Setting:** the Cloud Kingdom.
- **Princess Bumbleina** (working name in our docs and code) is a **starling**: a cute, anime-style magical royal of the Cloud Kingdom. The player takes care of her the way Finch has you take care of your bird.
- **Creation:** the player picks
  - her **name**
  - her **title**, which sets her pronouns: Princess (default, she/her), Prince (he/him), or Royal or none (they/them)
  - her outfit follows the title for now (girl / neutral / boy chibi art)

  The title sets her pronouns; there's no separate pronoun pick.

  All copy is templated on these ("{name} loves the moonbells you grew!").
- **Look:** one cute, androgynous base design; the title picks her pronouns and, for now, her outfit, so the art never has to be redrawn per pronoun. No generated art of her is needed yet; she's referred to in text until there's a portrait.
- **Caring for her:**
  - **dress her:** buy clothes
  - **feed her:** with food grown in the garden
  - **fill her energy:** feeding her garden food fills her **energy**. When it's full she brings back a surprise gift (a variable reward), and the meter starts again. It never drains and never resets daily. Energy never gates play: only the move bank does.
  - **talk with her:** like Finch, every day she asks one **daily question** about the (real) world.
    - Answering is optional and pays a fixed gift of one seed (never a random roll) plus 10 XP (`DAILY_XP`), once a day.
    - The seed (default, #13): of the species open at your level, one missing from the herbarium first, then the one you hold fewest seeds of; ties go to catalogue order.
    - Answers go into a journal you can scroll back through.
    - Now and then she brings an old answer back up.
  - **wants:** "I'd love a pink moonbell!" A want waits forever and pays a bonus when granted.
  - **reunion:** coming back after a gap, she shares a diary entry or a trinket she found, along with the one capped return gift. Absence copy is about the situation ("the garden kept your buds safe ✨") and shows only totals that go up, never "days missed". At most a little comic mess (a cloud-bunny in a pot), cleared by one session and never piling up.
  - **Later (not v1):** Sims-style, with several needs rather than one energy meter. Constraint: needs reset to happy each day or drain only during play, never while you're away.
  - **climb home with her:** each match-3 level is a spell she casts to grow and cook what she needs, and each win is one step up the sky road back to the Cloud Kingdom
  - **make her friends:** new friends show up as the kingdom grows; they give one-line notes and requests
- **Premise (Molly writes the story, #244):** robo-wizards took the Cloud Kingdom, and Bumbleina fled and fell to Earth.
  - **Part 1 (levels 1–100 for now; the end may move):** Bumbleina climbs back up to the Cloud Kingdom. The climb takes magic: she eats and focuses to build **mana** (placeholder name), then spend it on the board casting spells that help them grow and cook. There are no villains in part 1. What gets in the way is weather (clouds, frost) and stray wild magic (hex chains, stones, bramble), which the spells untangle.
  - **Part 2 (101+, unbuilt):** the robo-wizards still hold the kingdom. Villains, and blockers such as the tower, start here.
  - Keep the story very basic: short beats and one-line notes from friends. No adventure mode.
- **IP caution:** moons plus magical girls sits close to Sailor Moon. Character designs and transformation imagery must be clearly original.

## 5. Core loops
```
 Pomodoro (focus timer, in-app) ──► moves   (1 minute of focus = 1 move)
                                       │
                                       ▼
 Match-3 level  = a spell she casts   ──► seeds + mana (several varieties)
                                                   │
                                                   ▼
                       GARDEN (home screen) ── plant, grow ──► cute plants
                                                   │
                     food for Bumbleina · coins for clothes · friends arrive
```
- **Home screen = the garden**, Township-style: you land on Bumbleina's garden, with buttons to the **pomodoro** and the **match-3**. (Clothes and friends hang off the garden screen once they exist.)
- **Puzzle (primary, confirmed):** swap-to-match on a grid; industry-standard specials and blockers (§3). Each level is one spell Bumbleina casts; in part 1 the spells grow and cook.
- **Meta: the garden (replaces merge, 2026-12-09).** Levels pay out **seeds** and **mana**. **Every mana colour has two jobs** (below). Plants never wilt or die (pillar 4); an untended garden just waits.
- **Pomodoro (built in, cute).** The only way to earn moves when you run out. It's measurable, and it lives in the same app, so there's nothing to sync.
- **Growth: "pour, then bloom on focus"** (research: `research/garden-meta.md`).
  - Plant a seed in a **pot**, then pour mana: it becomes a **bud** instantly.
  - Buds **bloom** (the reveal) when the next focus session finishes, so a bloom is a reason to focus.
  - 3–4 pots grow at once.
  - No wall-clock timers and no garden notifications. Being away pauses growth and never reverses it.
- **Varieties:**
  - The **seed** decides the species. You always get what you planted.
  - Plants keep their natural colours; mana colour never tints them (Molly, 2026-12-09).
  - Each bloom rolls for a rare **shimmer** variant, which is never a worse result: about 1 in 30 normally, about 1 in 10 after a long focus session. A hidden guaranteed shimmer comes after N misses, kept hidden so it can't become a streak to protect.
  - Art: one drawing per species per growth stage (sprout, bud, bloom), in natural colours (`design/plants.md`).
- **Categories have jobs:** fruits, veggies and mushrooms are food; flowers are kept as decorations; carnivorous plants are collection and decoration now and kingdom guards later.
- **Herbarium:** the first bloom of each species is logged there forever. After that, a bloom can be **harvested** into food (freeing the pot). A shimmer can be **kept** as a garden decoration instead.
- **Mana jobs (Molly approved, 2026-12-11; #440, circle epic #433).** Colours are named by `meta/src/garden.rs` (`name()`, `MANA`), never typed by hand (#383). Each colour is **fuel** for its place and **attunes** a focus session toward its kind of item (#449).

  | Colour | Fuel (its place) | Attune a session toward |
  |---|---|---|
  | mint | grows plants in pots | shimmer blooms and rare seeds |
  | violet | grows crystals in the Caves | shimmer crystals, which return triple mana at the moon forge |
  | amber | the stove's fire, a pinch per pot | perfect dishes |
  | sun | lights an animal's lantern | golden produce |
  | rose | her heart: a feed with rose fills a little more. Rose comes from focus sigils (+2 at 5 min), the rose body charms (say hi, dance) and ruby crystals, not from the board (#1610) | heart-gift tiers (two charms, rare items, the handmade-outfit jackpot, #447) |
  | sky | research: a study costs sky (#577) | a bright idea: a finished study also brings a bonus blueprint or recipe ("let's focus for a bright idea!") |

  - Attunement raises odds and speeds that moment's pity. It never guarantees anything, and the odds sheet shows the attuned odds. Numbers (strength) are tracked on #453.
  - One colour per session, picked on Focus setup; skipping is fine.
  - Match the colour for the job you want to do. Body charms (§6) also earn mana of their colour.
- **Level rewards:**
  - Each cleared gem fills its colour in the HUD mana pouch (#1247), including gems cleared by powers, except rose, which is wild and fills the lowest working colour (`Save::lowest_colour`, #1610). Every 28 gems of one colour earn 1 mana. The first cascade step counts at 1×, the second at 1.25×, the third at 1.5×, up to a cap of 2×.
  - At level end she keeps every whole mana in the pouch, rounded down per colour, even on a loss. On a win she also gets one seed. Each move left at the win stays in the bank (#853) and throws a spare spark that turns a gem into a clearer; the finale's clears pay into the pouch at 17 gems a mana (`FINALE_GEMS_PER_MANA`, #1611), and nothing else (#1513).
  - Seeds are drawn from unlocked species, weighted toward ones missing from the herbarium.
- **Seed rarity:** 4 tiers, **common · dewy · starlit · moonkissed** (placeholder names, kept separate from the praise ladder). Rarity belongs to the species.
  - Rare seeds come from effort: labelled hard levels give better odds, the full-session bonus can roll a rarer seed, and Bumbleina's full-energy gift is a charm (#436), or a starlit-or-better seed before any charm unlocks.
  - A rare seed gets its own reveal (packet, glow, sound) before the bloom reveal.
  - Seed rarity and shimmer stack: a shimmering moonkissed is the jackpot. The herbarium tracks both.
  - Amounts are tuned together with the move economy.
- **Progression:** levels form one linear sequence through the kingdom. Each win is one step up the sky road home to the Cloud Kingdom, and Main shows how far you've climbed (kingdom progress measures the puzzle).
- **Her moon measures you:** XP in the code, never on screen; she sees a moon that waxes with her focused minutes (and daily questions). Each player level unlocks something: another pot, a seed species, a mana colour's use, later outfits.
  - **Builder defaults (#12, 2026-12-10; tune with the month sim):** 1 XP per paid focused minute, granted when the session settles. Levels are front-loaded (#855): level 2 at 10 XP (the first session), 3 at 75, 4 at 150, 5 at 275, 6 at 450, 7 at 700, then level n to n+1 costs 75 × n (level 8 at 1225, 10 at 2500). Level 1 starts with 3 pots, mint mana, and the common and dewy fruits and veggies. Each level then unlocks one thing (`meta/src/xp.rs` `UNLOCKS`): 2 the Kitchen · 3 pumpkin, tomato and the hen · 4 the 4th pot · 5 watermelon · 6 mushrooms (common and dewy) · 8 dragonfruit · 9 toadstool · 10 glowcap. Main draws four pots, so the table stops at four; flowers and carnivorous plants get rows when their art lands. Old saves start at level 1. Places are research, not levels (#1545): the lab wakes with the kitchen, the barn plans are the first study, then the caves map, the pattern book (wardrobe), the record room and the animal homes in any order; a learned place is then built for mana (barn 6 sun + 3 mint, caves 6 violet, wardrobe 6 rose + 4 amber, record room 6 amber + 4 rose). The board deals violet once the caves map is learned (#1512).
  - **Kingdom progress:** one step per challenge won, ever, out of the challenges there are (100). Main and the Win card show it as ten beads, one lit per tenth. Main's locket shows the player level; the Play ribbon shows the challenge number.
- **The match-3 is locked during a focus session.** The garden, herbarium and journal stay open. The break is spent **off the phone** (#301): after the last cast Bumbleina says "come back to your body!", suggests a body charm and asks you to lay the phone face-down. Break minutes count only while the screen is off or the phone is face-down; waking it mid-break shows a nightlight, never the board ("i'm back early" ends the break). Coming back once the break is done, she asks what you did and opens a free **welcome-back spell**: the next level, no moves spent, one per break. The commercial mode, later, keeps only the cue and then the board.
- **Pomodoro screen:** Bumbleina reads her spell book beside the countdown, her body charms on a garland under her and pause / end early as lockets.
- **v1 scope:**
  - creation
  - the garden with pots and **12 plants: fruits and veggies** (24 collectibles with shimmers). The full table is 5 categories × 6 species (`design/plants.md`); the other categories unlock with XP as their art lands.
  - feeding and energy
  - the daily question
  - the pomodoro: default 25 min focus / 5 min break, plus a couple of presets
  - Clothes (beyond the starter outfit) and friends come later.

## 6. Real-life inputs ("good things")
- **v1: pomodoro only.** 1 focused minute = 1 move, paid **per minute as it passes**, so stopping early still pays. Leaving the app is fine (you might be focusing on your PC), but minutes with a **distraction app** in front don't pay. The player names them on a **block-list** (v1; seeded from Finch Bridge's TV/Games list), and they're read from Android usage stats the way Finch Bridge does. Those minutes are shown neutrally ("3 minutes wandered"). Starshine Sigils itself is **exempt from Finch Bridge's blocker** (its play is already paid for by focus; add it to that allowlist when it ships). Finishing the full session can pay a bonus. Breaks pay no moves; the break is spent off the phone (§5).
- **Move bank:** has no cap, so focus is never wasted. An empty bank mid-level **pauses** the board ("go focus ✨") and never fails it. Starting numbers (from `research/move-economy.md`; tune them with level difficulty, not the pay rate):
  - 60-move starter gift, sized to run out partway through a level so the first focus session comes from a near-miss. The first-ever session pays double.
  - No free daily moves. +10 on the day's first completed session; +20 when returning after 3 or more days away (never scaled by time away).
  - 1 move per minute, plus a sealed bonus roll on finishing a full session: +5 (40%), +10 (35%), +20 (20%), +40 (5%, guaranteed within 15 sessions). The roll is for a 25-minute session; other lengths scale it by (minutes / 25)^1.5, minutes capped at 60 (short sessions scale down, so 5 minutes pays least per minute), rounded, so longer sessions pay more per minute (about 1.4 at 15 min, 1.5 at 25, 1.7 at 50). First-of-day and return stay flat; pity counts rolls. About 36 moves per 25-minute pomodoro.
  - Never: paying for focus quality, streaks, earning caps, expiring moves.
  - **Known risk:** paying moves for work you already love could make it feel less like your own choice (overjustification). A "free focus" toggle that pays nothing was considered and skipped for v1; revisit if focusing starts to feel like a job.
- **Later: pledge sessions** (opt-in, Forest-style): pledge a pomodoro and finish it (with a short grace window for brief exits) for a bonus bloom. Quitting loses only the bonus, never anything owned. Per-minute pay is unchanged. Run it as a 2–3 week experiment.
- **Later: dynamic difficulty, both ways** (Molly, 2026-12-09). It eases after repeated losses and gets harder for strong players. Every adjustment is offered or announced, nothing quiet (#858); hard levels are **labelled** and pay a better seed, so a challenge feels like an offer. The reasons: a challenge for experienced players, keeping move spend high enough that a day actually needs focus.
- **Body charms** (#301): small real-life actions on a garland (water, stretch, breathe, walk by default; more in Settings, at most 6). A tap logs one for today (6am day start) and pays +1 of its mana colour, no cap. They show on the focus screen and the break. This is the first step of the habits below.
- **Later: habits** (Finch ticks, steps, workouts via the Habit Log endpoint `doGet ?day=`, config in `~/.config/habit-log/env`, day starts 6am like Finch Bridge). Not decided yet what they pay (moves, seeds, mana). Keep them behind one adapter (`HabitSource` → today's completions → reward rules) so Health Connect can plug in later (§8.1 #3).
- Nothing is ever taken away for skipping. Health data stays read-only and on the device; never used for ads.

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
Card collections, adventure/expedition modes, live-ops events and timers, clans, ads, real-money purchases (v1; see pillar 6), a production-chain meta, a merge meta (the garden replaced it), Habit Log integration (pomodoro first), generated character art, iOS builds.

## 10. Open decisions
- Shimmer rates and N: starting at 1 in 30, 1 in 10 after 50+ focused minutes, N = 40 (`meta/src/bloom.rs`); with the pity the effective rate is about 1 in 22.5, a third above §5's "about 1 in 30". Tune with the month sim.
- Bloom threshold: any session with ≥1 paid minute, stopped early included; revisit if it is gamed.
- Starshine (#444) comes only from purchases. Her balance buys cosmetics (outfits, hair, records, decor and niceties) and the shop’s capped charm bundles (#1256). The balance appears where purchases happen. The display name lives in `garden::STARSHINE_NAME`. The moon forge returns one planting pour of mana (3, or 9 for a shimmer). Amethyst gives violet, ruby rose, sapphire sky, emerald mint and opal amber. Diamond lets her choose any of the six colours. A rare heart gift can still bring a grown crystal.
- Notifications: a separate pass and research topic.
- Store (#1256, decided 2026-12-15): the full shop ships in "for me" mode, priced in starshine, with pretend real-money prices and a pretend checkout that grants the item (no wallet) and logs it. The cosmetic-only founder's pack contains an exclusive outfit, a record and a decor set. Charms are sold with a weekly cap, never on a loss screen. Never sold: moves, quickening, focus skips, energy refills, pity resets, anything on Bumbleina's wellbeing. Commercial mode (phase 3) swaps in a real checkout.
- The addiction design: near-misses, variable rewards, plant reveals. Planned as its own session.
- Later: what habits pay.
- The v1 level-count target (the level format is settled: plain text, see ARCHITECTURE.md). Levels 1–100 are drafted in `design/levels.md`.
- Where satchel magic items come from after their free uses (`design/levels.md` § Satchel); garden plants are the leading idea.
- Art: CC0 packs, commission, or AI-assisted? Probably the biggest solo cost.
