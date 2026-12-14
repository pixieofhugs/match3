# Adaptive first experience: one game for experts and new players

**Date:** 2026-12-13 · **Question (Molly):** "Where could we eventually subtly influence the experience so a very talented match-3 player and a very new match-3 player both have an entertaining first experience?"
**Type:** Web research (about 15 searches, 5 pages read) plus a code inventory. Untracked. Each source is tagged **[doc]** for a published or primary source, **[2nd]** for secondhand reporting and **[fan]** for teardowns and wikis.

## TL;DR

- No big match-3 studio documents *per-player hidden* difficulty. King publicly denied tailoring Candy Crush to individuals. What is documented is **level-wide tuning from player data**, **labelled hard levels** and **visible win-streak boosters**.
- EA did document and ship hidden DDA, and it optimised engagement (stay time). That is the objective this game must not adopt.
- An independent field study (300k players) found that easing levels for players at risk of quitting raised long-term engagement and revenue.
- Kind versions of DDA in other games are **visible and offered**, not secret: Hades' God Mode, Celeste's Assist Mode.
- The codebase already has almost every lever, and one sensor that most games lack: the **Fair bot's expected moves left per level** (`meta/src/level_pay.rs`). Comparing a player's moves left with the bot's is a cheap, honest skill signal.
- **Prototype first: a visible "par" line.** It is an optional stretch goal from the Fair bot's moves left, and the same data becomes the skill estimate that every later design reads.

## A. What the field does

### Commercial match-3: documented vs rumour

| Claim | Status | Source |
|---|---|---|
| King estimates each player's skill from wins, losses and attempts per level, then maps skill across level designs to predict difficulty. It uses "time to abandon" and "time to pass" to separate difficulty from fun, and says harder levels should be shorter. | **[2nd]** interview with King data leads; no per-player adjustment mentioned | mobilegamer.biz |
| King trained a CNN on real player moves to predict level difficulty in Candy Crush and Soda (human-like playtesting). | **[doc]** IEEE CIG 2018 paper | Gudmundsson et al. |
| King's Tommy Palm denied that Candy Crush difficulty is tailored to individual players' behaviour. | **[2nd]** 2014 report of conference remarks | GamesBrief |
| Candy Crush, Fishdom, Royal Match ("Butler's Gift") and Toon Blast give **win-streak boosters** at the start of the next level. A loss resets the streak, and Candy Crush applies it to first attempts only. Super Light Ball doubles a power piece after N wins. | **[doc]** for Candy Crush via King's own KB; **[fan]** for Royal Match details | King community KB; Deconstructor of Fun; Naavik |
| Hard and Super Hard levels are labelled. | **[doc]** visible in-game | King KB |
| "Every level beatable without boosters." | **[doc]** Playrix rule, already cited in PRODUCT.md §3 | repo research |
| Refill bias, seeded "winnable" boards on retry, a secret losing-streak relief. | **Rumour.** I found no developer statement, patent or paper confirming any of these for King, Playrix, Dream Games or Peak. Treat it as folklore. | — |
| A match-3 patent lists the difficulty knobs as score target, moves or time, and booster grants. | **[doc]** patent; no seed selection | US 9,724,602 |

### Academic work

- **EA, "Dynamic Difficulty Adjustment for Maximized Engagement" (Xue et al., WWW 2017) [doc].** It models progression as a graph and picks per-state difficulty by dynamic programming to maximise **stay time**. It shipped in several EA games and reported "up to 9% improvement in player engagement with a neutral impact on monetization". It also notes that one player losing a level a few times feels different from losing it dozens of times, so loss count is a real signal.
- **EOMM (Chen et al., EA, 2017) [doc].** Matchmaking that optimises churn rather than fairness. It is the cautionary twin: the objective is the platform's, not the player's.
- **Ascarza, Netzer and Runge, "Personalized games" (IJRM 2025) [doc].** A 12-week field experiment with 300k+ players of a Candy-Crush-like game. Players at risk of churning got easier levels. Engagement and long-term revenue rose, while purchases in the eased round fell. This is evidence that easing is not commercially naive.
- **Kristensen, Valdivia and Burelli (Tactile Games / ITU) [doc].** Difficulty should be modelled as the *distribution of attempts* (negative binomial, survival analysis), not pass rate alone. Their 2024 paper found that **cohort stats combined with simulated (bot) data** predict difficulty best, including for individual players. That is exactly the Fair-bot-plus-play-log pairing this repo can build.
- **Hunicke and Chapman, Hamlet (2004), and Hunicke, "The case for DDA" (ACE 2005) [doc].** Hamlet adjusted supply and demand (items, enemies) invisibly in Half-Life. The concern raised there, and since, is that hidden help undermines mastery when players notice it.
- **Near-miss engineering: Larche, Musielak and Dixon, J. Gambling Studies 2017 [doc].** In Candy Crush, near-misses were the most arousing and frustrating outcome and produced the strongest urge to keep playing. The authors link them to playing longer than intended. A game that wants you to leave must not tune toward near-misses.

### FTUE for mixed skill

- **Visible, player-owned help.**
  - **Hades' God Mode** is opt-in: 20% damage resistance, +2% per death, capped at 80%. Kasavin framed it as keeping the loop intact ("you keep dying"), just gentler. [2nd]
  - **Celeste's Assist Mode** is framed as a choice. Thorson renamed it from "Cheat Mode" and removed the save-file badge as judgmental. [2nd]
- **Optional challenge for experts.** Common forms are star or par goals, labelled hard levels and streak rewards. Experts get a target without novices being blocked.
- **Placement.** Duolingo-style placement tests let experts skip ahead, and the same pattern fits early levels.

### Ethics and regulation

- **Where DDA turns manipulative:**
  - Its objective is stay time or spend (EA DDA, EOMM, Activision's 2017 matchmaking patent US 9,789,406, which Activision said was never implemented).
  - It engineers near-misses.
  - It is hidden *and* tied to paid help.
- **Regulation:**
  - **FTC v. Epic (2022–23):** $245M in refunds for dark patterns, and the order requires affirmative consent before charging.
  - **EU CPC "Key Principles on In-game Virtual Currencies" (March 2025).** The CPC also opened coordinated action against nine games including Candy Crush (late 2026; no breach established).
  - **Proposed EU Digital Fairness Act (Nov 2026):** rules on paid variable rewards (disclose odds, allow switching off), pay-to-progress for children, "artificial difficulty barriers" and addictive design. I did not verify the legislative status.
- **What this means here.** Because moves are never sold, this game is far from the risk zone. But PRODUCT.md:142 gives "keeping the door open to app-store monetization" as a DDA reason. A hidden difficulty system that later sits next to anything paid is exactly what the DFA draft targets. **Rule of thumb: adapt only toward the player's goal, never sell the relief, and make every adjustment something the player could be told without it feeling like a trick.**

## B. Levers already in the code

| # | Lever | Where | Controls | Per-player without lying? |
|---|---|---|---|---|
| 1 | Deal seed | `app/src/main.rs:2932` (clock seed), `:3792` (`seed+1` on every new board), `core/src/lib.rs:141` `Game::new` | The whole board and every refill (core is deterministic) | **Yes if told.** Choosing among seeds by a bot score is hidden steering unless it is shown ("a gentler board"). |
| 2 | Refill RNG | `core/src/lib.rs:66-80` (`Rng`), `:517` (gravity refill), `:191` (deal) | Uniform colour draws | **No, keep uniform.** Biasing refills is the one undetectable lever and the one players already suspect. |
| 3 | Palette and colour count | `core/src/lib.rs:146` `with_palette`; `core/src/level.rs:29` `colors` | 4 colours give many cascades, 6 give few (design/levels.md:21) | Visible in principle (fewer gem kinds), but it changes the level's identity. Use only as a labelled mode. |
| 4 | Move limit | `core/src/level.rs:28` | Per-level moves | Yes as a visible "+3 moves" offer; no as a silent change. |
| 5 | Hard flag | `core/src/level.rs:40`; shown on LevelStart `main.rs:2020` | Label, music and better seed | Already honest: hard levels are offered as a challenge. |
| 6 | Opening pieces (charms, lessons) | `main.rs:367-400`, `:460` `opening`; `core/src/items.rs:89` `teach_charm` | Power pieces placed before move 1 | Yes. It is already visible ("start with a bomb"). |
| 7 | Satchel uses | `meta/src/satchel.rs:8` `UNLOCK_AT`, `:11` `FREE_USES=3`, `:57` `give_back` (a loss refunds charms, #437) | Booster supply | Yes. A gift is visible by nature. |
| 8 | Idle hint | `main.rs:161` `hint_after` (5 s on levels 1–5, else 60 s, #634); `:912` picks `legal_moves().first()` | When and which move pulses | Yes. A hint is openly a hint. Note it pulses the *first* legal move, not a good one; `fair_move` (`core/src/lib.rs:573`) could pick a good one. |
| 9 | Tutorial steps | `meta/src/tutorial.rs:7` `due`, `:19` `set`, `:63` `INTROS` | Which teaching cards show | Yes. It already has a switch. |
| 10 | Move bank cost | `main.rs:186` `draw_swap`, `meta/src/lib.rs:186` `level_won` (leftover moves refunded), `:50` `STARTER_GIFT=60` | A loss spends all its moves; a win refunds leftovers | This is already **implicit adaptation, against novices**: a weak player burns more focus minutes per level. |
| 11 | Loss consolation | `meta/src/garden.rs:25` `LOSS_MANA=2`, `:238` `lose` | Mana on a loss | Yes. Could scale with attempts, visibly. |
| 12 | Focus bonus roll | `meta/src/bonus.rs:14` `TABLE`, `:19` `PITY` | Move income | Should stay skill-blind. Focus pays focus, not play skill. |
| 13 | Skill baselines | `meta/src/level_pay.rs:8` (Fair bot win %, mean moves left per level); `core/src/lib.rs:588` `win_rate`; `core/examples/autoplay.rs` (Random, Greedy, Planner, Fair, Items) | Expected difficulty per level | It is a sensor, not a lever. Fair plays "closest to a person" (design/levels.md:92). |
| 14 | Play log | `main.rs:1140` (`swap … cascades=`), `:3660` (`end … moves_left goals_left`); `app/src/log.rs:172` `Stats` (attempts and wins per level) | Raw signals | Local only, which is fine. Swap lines carry a timestamp, so time per move is derivable. |

## C. Designs, ranked

All five read only local signals, change nothing secretly and never touch the refill RNG.

### 1. Par: a visible stretch goal (expert side, and the sensor for everything else)

- **Signal:** moves left on a win against `LEVEL_PAY[n].left` (the Fair bot's mean).
- **Change:** LevelStart shows a quiet line such as "her best guess: win with 8 to spare ✨". Beating it pays a small, clearly labelled extra: a shimmer chance, a seed rarity bump or a star on the level node.
  - Novices can ignore par entirely, because the main goal is unchanged.
  - Experts get a reason to play well from level 1, which is where talented players get bored.
- **Honesty:** fully visible. Par is a published target, not a hidden adjustment.
- **Risk:** it reads as pressure if it is loud. Keep it optional and never show "you missed par".
  - It is noisy at small N, since the table comes from 50 games a level. Use 200 games.
  - Leftover moves are already refunded, so par is a second, gentler reward for the same skill. That is fine, but tune it with the month sim.
- **Size:** S. Most of the work is the LevelStart line and the reward; the data already exists.
- **Bonus:** logging `moves_left − par` per win is a ready skill estimate. Averaged over 3–5 early levels, it tells designs 2–5 whether this player is ahead of or behind the bot.

### 2. Visible loss relief ("Bumbleina's helping charm") (novice side)

- **Signal:** attempts on this level since its last win (from `Stats.levels` or a counter on the save), as EA and Hades both use.
- **Change:** after the 2nd loss on a level, LevelStart offers a free helping charm: one pre-level power piece (lever 6) or +3 moves shown on the counter. After the 3rd loss, it offers both.
  - Optionally, refund part of the swaps a loss spent (lever 10), so a struggling player's focus minutes aren't drained faster than an expert's. That is the real unkindness in today's economy.
- **Honesty:** offered and declinable. Hades shows that this does not cheapen the win.
- **Risk:** it could become a crutch, which is fine for a kindness game. Keep it tied to attempts on this level only, so it resets on a win.
- **Size:** S.

### 3. Adaptive hints

- **Signal:** median seconds per swap over the last ~20 swaps (from swap timestamps), plus how often the idle hint fired.
- **Change:**
  - `hint_after` (`main.rs:161`) scales per player. A fast mover never sees a hint; a slow, stuck player gets one sooner than 60 s outside levels 1–5.
  - The hint picks `fair_move()` instead of `legal_moves().first()`, so it teaches a good move.
- **Honesty:** a hint is openly a hint. The tutorial switch already governs it.
- **Risk:** slow can mean relaxed rather than stuck, so only shorten the wait, never interrupt mid-thought. Respect calm pages.
- **Size:** S. The `fair_move` swap is about one line; the timing is small.

### 4. Kinder deal on retry, told

- **Signal:** two or more losses on the level.
- **Change:** on retry, deal from the best of K candidate seeds as scored by a few Fair-bot runs, instead of `seed+1`. Say it out loud: "she shuffled you a friendlier sky ✨".
- **Honesty:** honest only because it is announced. Without the line it is the hidden steering players accuse King of. Never apply it to a first attempt, and never make boards harder for strong players this way.
- **Risk:**
  - Running a bot per seed costs CPU on the phone at level start; precompute or cap K.
  - Level replay (`Run`, #633) must still use the chosen seed. That is fine, since `rec.seed` is saved.
- **Size:** M.

### 5. Placement fast-track (expert side)

- **Signal:** levels 1–5 won with moves left well above par, plus power pieces made on purpose (from `Step.created` in swaps).
- **Change:** after level 5 or 6, Bumbleina offers to skip the easy stretch: "you're a natural! want to jump to the gloom clouds?" It jumps to a later level with the skipped levels' seeds granted, and the ElementIntro cards still fire.
- **Honesty:** an explicit offer.
- **Risk:**
  - Skipping blocks the satchel unlocks (`UNLOCK_AT` 10/12/16) and garden pacing, so grant those unlocks too.
  - It conflicts with "levels 1–100 are cozy part 1" pacing.
  - Its value is lower here: the first 10 levels are already short.
- **Size:** M.

**Not recommended:** refill bias, quietly colour-shifting a level, quietly changing move limits, and anything tuned toward near-misses or more play time. They are all invisible, so they violate "without lying". PRODUCT.md:142's "spawn tuning is quiet" should be revisited for this reason.

## Recommendation

Prototype **#1 Par** first.
- It is the cheapest change: the data is in `level_pay.rs`, and the work is one LevelStart line and a small reward.
- It is the only design that serves the *expert's* first session without touching the novice's.
- It produces the skill estimate (`moves_left − par`) that #2, #3 and #5 need as their trigger, so the later designs read a measured signal rather than guesses.

Ship **#2 Loss relief** as the novice counterpart next. Together they cover both ends visibly, and neither needs hidden difficulty.

## Sources

- Xue et al., "Dynamic Difficulty Adjustment for Maximized Engagement in Digital Games", WWW 2017. https://archives.iw3c2.org/www2017/proceedings/companion/p465.pdf
- Chen et al., "EOMM: An Engagement Optimized Matchmaking Framework", 2017. https://arxiv.org/abs/1702.06820
- Ascarza, Netzer and Runge, "Personalized games" (IJRM 2025). https://business.columbia.edu/sites/default/files-efs/citation_file_upload/Personalized_games.pdf · brief: https://business.columbia.edu/research-brief/digital-future/easier-games-more-revenue
- Gudmundsson et al., "Human-Like Playtesting with Deep Learning", IEEE CIG 2018 (King). https://www.gwern.net/doc/reinforcement-learning/imitation-learning/2018-gudmundsson.pdf
- Kristensen, Valdivia and Burelli, "Statistical Modelling of Level Difficulty in Puzzle Games". https://arxiv.org/abs/2107.03305
- Kristensen and Burelli, "Difficulty Modelling in Mobile Puzzle Games…", 2024. https://arxiv.org/abs/2401.17436
- "How King defines a 'good' Candy Crush Saga level", mobilegamer.biz. https://mobilegamer.biz/how-king-defines-a-good-candy-crush-saga-level-and-why-it-constantly-prunes-the-bad-ones/
- Pocket Gamer.biz, "Crafting Candy Crush's difficulty… complexity staircase". https://www.pocketgamer.biz/crafting-candy-crushs-difficulty-blockers-level-design-ai-and-the-complexity-staircase
- GamesBrief (2014), on King denying per-player tuning. https://www.gamesbrief.com/2014/02/if-king-fixes-candy-crush-saga-to-make-you-pay-more-based-on-your-behaviour-they-are-going-to-prison
- Deconstructor of Fun, "Win Streak: the Gift That Keeps on Giving" (2024). https://www.deconstructoroffun.com/blog/2024/8/5/win-streak-the-gift-that-keeps-on-giving
- King KB, "Sweet Streak". https://community.king.com/en/kb/articles/2736-what-is-the-sweet-streak
- Naavik, "Royal Match: finding success through iteration". https://naavik.co/digest/royal-match-finding-success-through-iteration/
- US Patent 9,724,602 (match-3 difficulty knobs). https://www.patentarcade.com/video-game-patent/US9724602/method-for-implementing-a-computer-game
- Hunicke and Chapman, "AI for Dynamic Difficulty Adjustment in Games" (Hamlet). https://users.cs.northwestern.edu/~hunicke/pubs/Hamlet.pdf
- Larche, Musielak and Dixon, "The Candy Crush Sweet Tooth…", J. Gambling Studies 2017. https://www.ncbi.nlm.nih.gov/pmc/articles/PMC5445157/
- Inverse, Hades God Mode interview. https://inverse.com/gaming/hades-god-mode-interview · VICE: https://www.vice.com/en/article/how-hades-made-a-genre-known-for-being-impossibly-hard-accessible
- VICE on Celeste Assist Mode. https://www.vice.com/en/article/celeste-difficulty-assist-mode · https://www.vice.com/en/article/celeste-assist-mode-change-and-accessibility
- Activision matchmaking patent coverage (Activision: never implemented). https://www.gamespot.com/articles/activision-clarifies-its-patent-for-encouraging-mi/1100-6454147
- FTC v. Epic coverage ($245M dark-pattern refunds). https://www.gamespot.com/amp-articles/epic-games-agrees-to-pay-500-million-in-fortnite-ftc-case/1100-6510151/
- Pinsent Masons on the proposed Digital Fairness Act. https://www.pinsentmasons.com/out-law/analysis/digital-fairness-act-proposal-puts-video-game-monetisation-models-in-focus
- Reed Smith Q&A on the CPC virtual-currency principles. https://www.reedsmith.com/es/perspectives/2025/03/qas-on-the-eu-consumer-protection-authorities-joint-guidance-paper
