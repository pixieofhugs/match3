# Research Brief: Habit-Powered Match-3 + Meta Game

**Date:** 2026-12-09
**Type:** Investigation (7 sub-questions, about 45 searches and fetches)
**Downstream use:** Input to a product definition doc, which will then seed separate "design" and "architecture" sessions for Molly's hobby project. The game is a mobile (Android + iOS) match-3 in the vein of Township, Gardenscapes and Royal Match, where real-world habits and fitness (from the habit tracker, or Health Connect / HealthKit) feed the reward loop instead of money.
**Time-sensitivity:** Engine pricing, store rules and Health API policy change every year. Recheck sections 1 and 6.4 before any build or publish decision (the Unity, Google Play and Health Connect facts are as of late 2025 to 2026).

How to use this file: each numbered section stands alone. Section 8 holds the recommendations and open decisions. Tags: `[unverified]` means I could not confirm the claim from a primary or reputable source; `[inference]` means it is my own reasoning, not a sourced fact.

---

## TL;DR

- **Engine:** Godot 4 is the best fit for a solo developer on Linux. It is MIT-licensed and free, the 2D workflow is good, an open-source Godot match-3 research toolkit exists, and there is a native HealthKit plugin. Every engine needs a Mac (or a cloud Mac) to build for iOS. Unity's free Build Automation now includes 100 Mac build minutes, which is the one real Unity advantage here.
- **Fitness data:** Google's Health Connect policy explicitly lists "Health-integrated games" as an approved use case. Apple only requires that HealthKit is used "for health and fitness purposes", plus strict privacy rules. Both stores allow this design.
- **Hard part = content, not code:** Commercial match-3s live on content: Candy Crush has 20,000+ levels, Royal Match adds new ones every 2 weeks, and live-ops events are the revenue engine. A solo hobby game has to replace "lots of hand-made content plus paid continues" with something cheaper, such as a modest hand-tuned level set, procedural or bot-assisted levels, and a light meta.
- **Habits change the reward slot, not the loop:** Remove the money layer and habits become the "currency" for the things players normally buy: lives, boosters, extra moves and meta progress. The main design risk is that cheap game rewards end up crowding out the real habit, or that the game becomes a guilt machine. The precedents (Finch, Habitica, Pokémon GO studies) show what to avoid.

---

## 1. Tech: what the big studios use, and what a solo Linux developer should use

### 1.1 Engines at the top studios

| Studio / game | Engine | Confidence | Source |
|---|---|---|---|
| Playrix (Gardenscapes, Fishdom; likely Township and Homescapes) | In-house C++ engine **VSO (Visual Scene Object)**, started 2009, with ImGui editors (scene, quest, state, animation and effects editors, plus an interactive cutscene scripter). They considered Unity and Godot and rejected both because porting the existing C++ games would be too costly. Unity was used only for the Gardenscapes web build. | High for Gardenscapes and Fishdom. Township and Homescapes are `[unverified]` but likely. | DOU.ua, written by a Playrix VFX programmer: https://dou.ua/lenta/articles/custom-engine-playrix/ |
| King (Candy Crush) | In-house tech. King built **Defold** (open-sourced through the Defold Foundation) and used it for Blossom Blast Saga. King said in 2016–17 that it uses Unity for development but had never shipped a Unity game. A forum claim says Candy Crush runs on an older in-house engine `[unverified]`. | Medium | PocketGamer.biz (2017): http://www.pocketgamer.biz/what-tools-does-king-use-to-develop-its-hugely-successful-games/ ; MCV: https://mcvuk.com/development-news/king-releases-defold-game-engine-for-free/ ; Defold forum: https://forum.defold.com/t/king-games-made-with-defold/67352 |
| Dream Games (Royal Match) | **Unity** | Medium (Wikipedia infobox; no Dream Games engineering source) | https://en.wikipedia.org/wiki/Royal_Match |
| Peak (Toon Blast) | **Unity** `[unverified]`, from a third-party catalog only | Low | https://gamescrobbler.com/fr/games/toon-blast |
| Supercell (Hay Day) | In-house C++ engine **Titan**, shared across all Supercell games and built for low-end phones | High | https://supercell.com/en/news/game-engine-called-titan ; https://www.pocketgamer.biz/supercells-titan-engine-spanning-flagships-to-the-cheapest-oldest-android-handset-in-the-world/ |

Takeaway: the older giants built their own C++ engines and tooling because they predate good off-the-shelf options. The newest hit, Royal Match, appears to run on Unity. None of this matters for a solo project, except that **their real moat is tooling**: level editors, quest and event editors, and analytics. Playrix's article is a good list of the editors a meta game eventually needs.

### 1.2 Solo developer on Linux, shipping to Android and iOS

| | **Godot 4.x** | **Unity 6** | **Defold** |
|---|---|---|---|
| License / cost | MIT. Free, no royalties. | Personal is free under $200k revenue plus funding. The Runtime Fee was cancelled in Sept 2024 and the splash screen is optional in Unity 6. From 2026: unlimited Personal seats, and free Build Automation includes macOS/iOS with 100 Mac build minutes. ([cancel](https://unity.com/blog/unity-is-canceling-the-runtime-fee), [2026 changes](https://unity.com/products/pricing-updates)) | Defold License (Apache 2.0 derivative). Free, no royalties ever. You cannot sell the engine itself. ([license](https://defold.com/license/)) |
| Linux editor | First-class | Exists. Linux-to-iOS terminal builds have a "Won't Fix" bug ([issue](https://issuetracker.unity3d.com/issues/linux-ios-builds-from-linux-fail-in-xcode-when-built-from-terminal)). | First-class |
| Android export from Linux | Yes | Yes | Yes |
| iOS build | "You must export for iOS from a computer running macOS with Xcode installed." ([docs](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_ios.html)) | Linux can generate the Xcode project, but compiling needs macOS/Xcode, or **Unity Build Automation in the cloud** ([docs](https://docs.unity3d.com/Manual/ios-environment-setup.html)) | "Bundling a game for iOS is available only on Mac version of the Defold Editor." ([docs](https://defold.com/manuals/ios/)) |
| Language | GDScript (Python-like) or C#. **C# mobile export was still labelled experimental as of 4.5.1** ([forum](https://forum.godotengine.org/t/is-the-ios-support-good-enough-when-using-the-mono-version-for-a-full-release/128950)), so use GDScript for mobile. | C# | Lua |
| 2D suitability | Very good: dedicated 2D renderer, tweens, AnimationPlayer, particles | Good, but a 3D-first engine with a heavier editor | Excellent and very lightweight; built by King for exactly this genre |
| Store and SDK plugins | Godot Foundation maintains **Google Play Billing, Play Games Services and StoreKit 2** plugins ([Apr 2026 update](https://godotengine.org/article/godot-mobile-update-apr-2026/)). Native **HealthKit plugin** for Godot 4 exists ([somnigamestudios](https://somnigamestudios.github.io/godot-healthkit-plugin/)). **No Godot Health Connect plugin found**: you'd write a small Kotlin Android plugin. | Biggest asset store. Health plugins exist in the asset store `[unverified]`. | Small extension ecosystem. No health plugins found `[unverified]`. |
| Match-3 community resources | **Kenney Starter Kit Match-3** (MIT, Godot 4.6) ([store](https://store.godotengine.org/asset/kenney/starter-kit-match-3/)); `match3-board` library (MIT, 4.4); **Würzburg Match3Toolkit** (research toolkit with swap and collapse, bombs, 7 obstacle types and goals): https://github.com/DanielEckmann/Match3Toolkit ([paper](https://downloads.hci.informatik.uni-wuerzburg.de/2024-CoG-RoyalCrush.pdf)) | The most tutorials, e.g. Catlike Coding match-3 ([link](https://catlikecoding.com/unity/tutorials/prototypes/match-3/)); many paid kits | Official "Magic Link" tutorial (a link variant, not a swapper) ([link](https://defold.com/tutorials/magic-link)); britzl's **emthree** match-3 library ([github](https://github.com/britzl/emthree)) |

**Platform overheads (all engines):**
- Apple Developer Program: about $99/yr, needed for TestFlight and the App Store `[unverified: price not re-checked]`. A free Apple ID can sideload to your own device with a provisioning profile that is only "valid for one week" ([Defold iOS manual](https://defold.com/manuals/ios/)).
- Google Play, **personal accounts created after 13 Nov 2023**: you must run a closed test with **at least 12 testers opted in continuously for 14 days** before you can apply for production ([Google](https://support.google.com/googleplay/android-developer/answer/14151465)). For a hobby game, sideloading or internal testing avoids this entirely.
- No Mac: Godot or Defold plus a cloud macOS CI (GitHub Actions macOS runners, Codemagic) can do the iOS build and upload `[unverified: specific free-tier minutes not checked]`. Unity's free Build Automation now does this officially.

`[inference]` Recommendation: **Godot 4 + GDScript**. It is the most comfortable on Linux, the license will never change under you, it has the best open match-3 starting points, and HealthKit is already solved. The cost is writing a small Health Connect Kotlin plugin and setting up cloud-Mac CI for iOS. Defold is the runner-up: technically ideal for 2D mobile and King-built, but it uses Lua and has the smallest ecosystem. Unity makes sense only if Molly already knows C#/Unity or wants the free cloud iOS builds.

---

## 2. Level design at scale

### 2.1 How studios make levels

- **Hand-designed, then data-tuned.** Playrix (Gardenscapes) plans a **master difficulty curve document** listing each level's position, target difficulty, goals and element count. Designers then tune **move count, special-piece fill rates and similar settings** to hit the target. Difficulty is defined as **losses / attempts** (e.g. a target of 80%). Playtesters, including new hires, play like real players. Source: Aleksandr Shilyaev (Playrix lead GD), White Nights 2019: https://gameworldobserver.com/2019/09/27/playrix-levels-elements-match-3
- **Playrix rules of thumb** (same talk):
  - at most 3–4 element types per level
  - a compatibility matrix of element pairs that must never appear together (e.g. Ivy + Honey)
  - each level has one central idea
  - **every level must be beatable without boosters**
  - avoid runs of consecutive very hard levels (92–95% loss rate was flagged)
- **Element introduction pace:** Gardenscapes soft-launched in 2016 with **16 mechanics across 300 levels**. Six months later it had **29 mechanics across 1,300 levels**, with 1–2 new mechanics per update. New elements come in quickly early on and more slowly later. (same source)
- **King "complexity staircase":** newer players get simpler blockers, and later levels get harder through intricate objectives, tight constraints and layouts rather than more blockers. A hard level is usually followed by an easier one. Every new blocker must have a distinct behaviour, and new blockers are rolled out gradually while the team watches the data. John Davies (King), Jan 2026: http://www.pocketgamer.biz/crafting-candy-crushs-difficulty-blockers-level-design-ai-and-the-complexity-staircase/
- **King workflow:** levels start on paper, then go into the level editor, then playtesting, then data-driven tweaks. Jeremy Kang's GDC Europe 2016 talk is "Level Design Saga" (the "4 Ts": theory, thought, tools, testing). https://gdcvault.com/play/1023799/ (summary: https://gamedeveloper.com/design/video-king-s-guide-to-level-design-for-casual-games)

### 2.2 Bots and AI playtesting (King's published work)

- **Gudmundsson et al., "Human-Like Playtesting with Deep Learning," IEEE CIG 2018 (King AI R&D).** They trained a CNN on real player moves from Candy Crush Saga and Soda Saga and used it as an agent policy to predict level difficulty for new levels. It **correlated better with real average difficulty than MCTS** and needed "only a fraction of the computation time." They note it also gives score and moves-used distributions and is useful for QA. PDF: https://www.gwern.net/doc/reinforcement-learning/imitation-learning/2018-gudmundsson.pdf
- **Roohi et al., "Predicting Game Difficulty and Churn Without Players," CHI PLAY 2020 (Aalto + Rovio, Angry Birds Dream Blast).** Deep RL agents estimate pass rates, and a simple population model (skill, persistence, boredom) maps them to churn. Human data is needed only to fit the sim-to-real mapping. https://arxiv.org/abs/2008.12937
- **King in 2024–26:** bots simulate many plays to predict pass rates and catch outliers, but "don't fully capture how a level feels". AI also drafts new levels and reworks old ones. King tracks **pass rate (passes per 100 attempts)** and reshuffle frequency. The library is **20,000+ levels**, and without AI, reworking 18,000 levels would be "extremely difficult." Sources: PocketGamer.biz 2026 (above); AP via ClickOrlando 2025: https://www.clickorlando.com/business/2025/05/11/how-candy-crush-uses-ai-to-keep-players-coming-back-to-its-puzzles/
- `[inference]` For a solo developer: a **greedy or random-legal-move bot** run 1,000× per level is cheap and gives a usable relative difficulty signal (King's paper treats MCTS and simple agents as baselines that still correlate). This should be in the architecture from day one, which means the **board simulation must run headless and fast, separate from rendering.**

### 2.3 Difficulty curves, labels and live tuning

- **Sawtooth:** difficulty rises in waves, with a spike every N levels and an easy breather after each spike. King says "a tough level is often followed by an easier one" (above). One third-party analysis of Royal Match puts super-hard peaks at levels 59, 69, 79, 89, 99 `[unverified, practitioner]`: https://www.gamigion.com/royal-match-level-design-insights/
- **"Hard" / "Super Hard" labels:** Royal Match labels levels this way ([Naavik](https://naavik.co/deep-dives/royal-match/)). Industry rationale `[unverified]`: the label gives players permission to fail and to spend. Players complain that labels feel arbitrary.
- **Live tuning:** Playrix starts analysis 2–3 weeks after a level ships. It tracks **difficulty, dropout (7 days inactive without passing), attempts-to-win and coins spent**, and A/B tests the current level against an easier version and a new one. Trade-off: easier levels improve retention, harder ones improve monetization. Level 77 (2.29% dropout) was replaced, and the new version was kept despite slightly lower monetization (Playrix talk above).
- **King on "fun":** fun is measured with **time-to-abandon and time-to-pass**. Longer levels are less fun, so the harder a level, the shorter it should be. Highly "puzzly" skill levels were the least engaging. King repeatedly finds and fixes the **100 least-fun levels**. Level 65 was the highest-converting level and also the biggest churn point. An early A/B test showed that harder levels raise short-term conversion while easier levels retain players. Wedekind & Guardiola, GDC 2024: https://mobilegamer.biz/how-king-defines-a-good-candy-crush-saga-level-and-why-it-constantly-prunes-the-bad-ones/
- **Luck as a design tool:** Tommy Palm's GDC 2013 postmortem "Luck in the right places" covers removing luck from the making of the game while sprinkling it through the levels: https://gdcvault.com/play/1018053/Candy-Crush-Saga-Postmortem-Luck

### 2.4 Seeded RNG and dynamic difficulty

- No primary source found that documents how a top match-3 adjusts spawns (e.g. friendlier refills after repeated failures). Searches of King patents turned up social and tile patents, not spawn tuning. General DDA patents exist, from EA (US 10,286,323) and Zynga (US 11,498,006). **Assisted spawns in commercial match-3s are widely believed but `[unverified]`.**
- Royal Match does visible assistance. **Butler's Gift** (win streak of up to 3 levels) pre-places up to 3 power-ups. Shuffles replace forced power-ups when no moves remain, and power-up edge cases "lean toward the player" ([Naavik](https://naavik.co/deep-dives/royal-match/), [Deconstructor of Fun](https://www.deconstructoroffun.com/blog/2021/3/21/royal-match-the-new-king-from-turkey)). Players also claim the level before a Hard level is tuned to break win streaks `[unverified, player anecdote]`.
- `[inference]` Architecture implication: use **seeded, deterministic boards** (seed + move list = replayable game). This is needed for the bot sim, bug repro and fair comparisons. Any assistance should be an explicit, logged parameter, not hidden.

### 2.5 Level counts and cadence

| Game | Data point | Source |
|---|---|---|
| Gardenscapes | 300 levels / 16 mechanics at soft launch (2016); 1,300 / 29 after 6 months | Playrix talk (above) |
| Royal Match | ~600 levels around global launch (Mar 2021); new levels **every 2 weeks** | [DoF](https://www.deconstructoroffun.com/blog/2021/3/21/royal-match-the-new-king-from-turkey), [Naavik](https://naavik.co/deep-dives/royal-match/) |
| Candy Crush Saga | 20,000+ (2026). Weekly drops of roughly 15–60 levels are commonly reported `[unverified]` | PocketGamer.biz 2026 (above) |
| King paper | "new content… every few months up to once a week" in the casual genre | Gudmundsson 2018 |

---

## 3. Mechanics checklist (the industry-standard core)

Mostly general genre knowledge, with sources noted where specific. Use this as the menu for the design session.

### 3.1 Board
- **Input type:** swap adjacent pieces (Candy Crush, Royal Match, Gardenscapes) **or** tap a group (Toon Blast "collapse"). Würzburg found swap games are harder than collapse games ([paper](https://downloads.hci.informatik.uni-wuerzburg.de/2024-CoG-RoyalCrush.pdf)). Township's match-3 is described by Playrix as connecting chains of identical tiles ([FAQ](https://playrix.helpshift.com/hc/en/3-township/faq/16465-match-3)).
- **Matches:** 3 in a row. 4 in a row → line clearer (rocket/striped). 2×2 square → propeller/flyer (Royal Match, Homescapes). L/T shape → bomb (wrapped). 5 in a row → colour clearer (light ball/colour bomb). Exact shape mapping varies by game.
- **Cascades:** gravity refill from spawners at the top, with chain reactions. Royal Match allows **concurrent matching while a cascade is still settling** ([DoF](https://www.deconstructoroffun.com/blog/2021/3/21/royal-match-the-new-king-from-turkey)).
- **Special-piece combos:** each pair of specials makes a distinct big effect: rocket+rocket = cross, bomb+rocket = 3-wide cross, bomb+bomb = big blast, colour+X = turn all of a colour into X, colour+colour = clear board. Royal Match lets players **tap to activate** specials, and propellers retarget if their target is gone (DoF).
- **Board shapes:** holes, multiple spawners, portals, conveyors, and multi-board levels (Royal Match had none at launch, per Naavik).
- **No-moves handling:** shuffle.

### 3.2 Blockers (pick a few, add slowly)
Single- and multi-layer covers (boxes, ice/jelly under pieces), locks/chains, spreaders (chocolate, honey, ivy), growers, collectibles that must drop to the bottom, movable obstacles, timed bombs, shielded pieces, and "production" obstacles that emit pieces until closed. The Würzburg toolkit implements blockers, locks, removable, movable, growing, time-bomb and shielded obstacles. Royal Match's mailbox closes once enough is collected, "telling the player when to stop" (DoF).

### 3.3 Goals
Collect N of a colour or item; clear all covers or jelly; drop items to the bottom; destroy N of a blocker; score threshold (older). Royal Match leaned heavily on full-board-clear goals at launch (DoF).

### 3.4 Session economy
- **Move limits** (standard) or time limits (rare).
- **Pre-level boosters** (start with a rocket/bomb/etc.) and **in-level boosters** (hammer, shuffle, swap).
- **Lives:** typically 5 max, one lost per failure, one regained every 30 min. Township uses exactly this, with Town Pass raising the max to 8 and teammates able to send lives ([FAQ](https://playrix.helpshift.com/hc/en/3-township/faq/16465-match-3)).
- **Streaks:** Royal Match's Butler's Gift (above). Losing the streak is a loss-aversion lever.
- **Failure offer (+moves):** the single biggest revenue lever. Royal Match charged about $2 in coins for the first +5 moves, then escalated to $4.35, $6.65 and $8.95 ([Naavik](https://naavik.co/deep-dives/royal-match/)). Levels are tuned so many failures are "almost wins" (DoF, Naavik).

### 3.5 Live ops and events (Royal Match's first year, with revenue lift in the first 30 days, from Naavik)
- Royal Pass (season pass): +31% revenue
- Endless Treasure (chain of offers): +20%
- Sky Race (race against others): +12%
- Piñata Party: +6%
- Team Treasure (team chest): +2%
- Lightning Rush: +9%
- King's Nightmare (side puzzle mode): +1% revenue, and D14 retention up about 3%
- Always-on at launch: Book of Treasure, Propeller Madness. **Card collection** came later as a permanent secondary progression.
- Pattern: overlapping events, so "a few are always active", with short timers that require daily logins.
- Other genre staples: **leagues / weekly leaderboards**, **collection albums** (card sets with duplicates and trading), team tournaments, piggy banks, and limited-time puzzle modes.

### 3.6 Teams / clans
Teams for gifting lives and chat, team chests, team tournaments. Township co-ops: up to 30 members, regattas lasting up to 4 weeks, resource requests ([DoF Township](https://www.deconstructoroffun.com/blog/2020/10/13/how-playrix-township-became-a-billion-dollar-game)). DoF calls Royal Match's team layer "light."

---

## 4. Meta games

### 4.1 Archetypes

| Archetype | Example | Puzzle → meta link |
|---|---|---|
| **Renovate / decorate** | Gardenscapes, Homescapes | Each level win gives 1 star. Stars buy story tasks (restore a fountain, choose 1 of 3 décor styles). Heavy narrative and art cost. |
| **Decorate-lite** | Royal Match | Star → place a preset furniture piece (no choices). Finishing an area gives coins and boosters. Chosen over Gardenscapes-style to keep the content workload down ([DoF](https://www.deconstructoroffun.com/blog/2021/3/21/royal-match-the-new-king-from-turkey)). |
| **Town builder / farm-production hybrid** | Township | Match-3 is one resource source among several (coins, expedition energy, event progress, T-Cash), alongside farming and factories ([Playrix FAQ](https://playrix.helpshift.com/hc/en/3-township/faq/15991-how-to-play), [T-Cash](https://playrix.helpshift.com/hc/en/3-township/faq/16899-economy-shift-in-township)) |
| **Farm / production chain (no puzzle)** | Hay Day | Not match-3. Crops → machines → goods → orders (truck, boat, roadside shop) |
| **Castle / kingdom building** | Royal Kingdom (Dream Games' second game) | New meta progression style ([DoF](https://www.deconstructoroffun.com/blog/2024/07/01/royal-kingdom-will-it-outgrow-its-big-brothers-influence)) |
| **Merge** | Township's recurring merge events; Travel Town, Merge Mansion | Merge board as a meta or as an event layer |

### 4.2 Township's loop (reference design)

From Deconstructor of Fun (2020): https://www.deconstructoroffun.com/blog/2020/10/13/how-playrix-township-became-a-billion-dollar-game, plus the Playrix help center.

- **Core:** plant and harvest → factories craft goods on timers (250+ goods; intuitive recipes such as pizza = cheese + tomato + wheat) → send orders → coins + XP → houses (population) → more factories → more orders. Expansion needs tools (axes, saws, dynamite) from orders, the mine or events. City layout has no gameplay effect.
- **Order channels** (each with its own rhythm):
  - **Helipad:** always-on orders
  - **Train:** from level 5, up to 3 trains with ≤5 h round trips; the main source of Barn and building materials
  - **Airport:** crate rows, with a gem chest if all are filled within 15 h
  - **Zoo:** 2 goods per order, a new order every 3 h, max 8/day, a card box every 12 orders
  - **Ships / islands (expeditions):** up to 4 ships with 3 crates each; treasure chest every 24 h
- **Mine:** from level 21. Pickaxes, dynamite and TNT dig up ores; 5 ores make an ingot; ingots upgrade factories in the Academy of Industry.
- **Zoo:** added Oct 2015. Collection track with gacha-like animal cards. DoF suspects it underperformed.
- **Social:** co-ops of up to 30, regatta seasons, global leaderboards that need a full active team.
- **Match-3:** lives as in 3.4. Rewards are coins, expedition energy and event progress. Later, **T-Cash scaled by level difficulty** (unlocks at town level 35 and match-3 level 800) ([FAQ](https://playrix.helpshift.com/hc/en/3-township/faq/16899-economy-shift-in-township)).
- **Monetization pressure points (per DoF):** Barn capacity bottleneck, timers skippable with hard currency, market dealer refreshes, piggy bank, Gold Pass ($5.99 / 28 days / 30 tiers), and fail-and-continue in mini-games.
- **LiveOps cadence (2020):** events run 7–10 days with about 2-week gaps; Gold Pass about every 2 months.

### 4.3 What Township players complain about
Evidence here is thin. Reddit is mostly blocked to fetching, and the one thread I found came via search snippets.
- **Event sameness and churn:** an r/TownshipGame thread from Apr 2024, "sick of events", complains about the alternating **merge → adventure → repeat** cycle over the past year and the removal of older mini-games. One commenter says **the zoo "sucks up way too many resources."** https://redlib.belloworld.it/r/TownshipGame/comments/1bzdskg/sick_of_events (snippets only)
- **Overload / pressure:** DoF says regattas push players in a way that contradicts the "relaxed" experience many want, and that completing the full Gold Pass is very demanding.
- **Card collections and adventure writing:** **no primary evidence found** that Township players specifically complain about card collections or adventure-event writing. Treat that premise as `[unverified]`. Molly's own experience as a Township player is probably the better source here; the design session should capture it directly.
- Context: Molly's Finch Bridge already blocks Township behind habit completion. That tells us something about the target experience: a game satisfying enough to want, but one that shouldn't swallow the day.

### 4.4 Hay Day (farm and crafting reference)
- Orders come from **trucks, boats and town visitors**. Feed chains sustain animals. Boats are timed, can request long-production items (sometimes from machines not yet unlocked), and two items in a boat can compete for the same ingredient ([AppGamer](https://www.appgamer.com/hay-day/strategy-guide/how-it-works); fan wikis, `[practitioner]`).
- Supercell has tested boats that return faster, ask for simpler goods early and ramp in difficulty with more boats per day (store notes via search, `[unverified]`).
- No Supercell postmortem or formal economy deconstruction found.

### 4.5 How puzzle currency feeds the meta (general pattern)
Level win → **soft currency (coins) + 1 meta token (star)**. The token is the *only* way to advance the meta, so the meta paces puzzle play. Coins buy lives, boosters and +moves (the monetization layer). Events add a third currency that resets each event. `[inference]` In a habit game, **habits most naturally replace the coin/IAP layer** (lives, +moves, boosters, timer skips) and possibly add a fourth, habit-only meta currency.

---

## 5. Psychology: why these games retain, and the critiques

| Mechanism | Where it shows up | Evidence |
|---|---|---|
| **Near-miss** | Levels tuned so that losses are 1–2 moves short, followed by a +moves offer | Larche, Musielak & Dixon (J. Gambling Studies 2017): near-misses in Candy Crush were **more physiologically arousing than losses**, rated **most frustrating**, and produced the **strongest urge to keep playing**. https://www.ncbi.nlm.nih.gov/pmc/articles/PMC5445157/ ; industry confirmation that levels are tuned for near-misses: Naavik, DoF |
| **Variable-ratio rewards** | Random refills, cascades, chests, card packs | Classic operant conditioning (Skinner). Applied to games, it is a theme in the dark-patterns literature. No match-3-specific controlled study found `[unverified for match-3 specifically]`. |
| **Loss aversion** | Win streaks you can lose; "you'll lose your 12 collected propellers" quit prompts | Royal Match quit prompts that show collected items ([Naavik](https://naavik.co/deep-dives/royal-match/)) |
| **Appointment mechanics** | Life regen (30 min), train and zoo timers, daily events, chest timers | Township timers ([DoF](https://www.deconstructoroffun.com/blog/2020/10/13/how-playrix-township-became-a-billion-dollar-game)). Zagal et al. classify these as **temporal dark patterns** (below). |
| **Flow / challenge–skill balance** | Sawtooth curve, short levels | Würzburg 2024 cites flow as the main engagement challenge in Candy Crush. King: harder levels should be shorter, and long levels are less fun ([mobilegamer.biz](https://mobilegamer.biz/how-king-defines-a-good-candy-crush-saga-level-and-why-it-constantly-prunes-the-bad-ones/)). The PMC literature calls skill–challenge balance in mobile games under-studied. |
| **Competence / autonomy / relatedness** | Visible progress, choices in decor, teams | Self-determination theory: Ryan, Rigby & Przybylski, "The Motivational Pull of Video Games," *Motivation and Emotion* 30 (2006) `[citation from memory, not re-fetched]` |

**Ethics and critiques**
- **Zagal, Björk & Lewis, "Dark Patterns in the Design of Games," FDG 2013** names design patterns whose purpose works against the player's interests. Their categories include temporal patterns (grinding, playing on schedule), monetary patterns (pay to skip, pre-delivered content) and social-capital patterns (impersonation, social pyramid schemes) `[categories from memory; paper confirmed, categories not re-fetched]`. https://research.chalmers.se/en/publication/177148
- **Counter-critique:** Deterding, Stenros & Montola (DiGRA 2020) argue that the "dark patterns" framing is analytically weak. It assumes an unstated ethics and treats other patterns as value-neutral. https://eprints.whiterose.ac.uk/156460/1/DiGRA_2020_paper_189.pdf
- King's own data shows the tension: difficulty spikes raise short-term conversion and raise churn (level 65; mobilegamer.biz).
- **Gamification backfire:** Diefenbach & Müssig (2019), "Counterproductive effects of gamification: An analysis on the example of the gamified task manager Habitica," *Int. J. Human-Computer Studies*. Title and venue confirmed via Wikipedia references; **findings not read** `[unverified]`. Worth reading before the design session.

`[inference]` For this project, without money the near-miss → paywall chain disappears. Near-misses that lead to "go do a habit for +5 moves" are mostly benign, though they can still create pressure. The bigger ethical risk changes form: **guilt, streak anxiety, and the game crowding out the habit it was meant to reward.**

---

## 6. Habit and fitness gamification precedent, and the platform health APIs

### 6.1 Precedents

| App | Model | What worked | What failed / risks | Source |
|---|---|---|---|---|
| **Habitica** | RPG character; tasks give XP and gold, missed dailies cost HP; parties and quests | Social accountability (parties); self-defined tasks | Long-term engagement problems; mini-games feel disconnected from tasks (reviews); possible counterproductive effects (Diefenbach 2019, unread) | [Wikipedia](https://en.wikipedia.org/wiki/Habitica), [Yu-kai Chou](https://yukaichou.com/gamification-study/simon-duques-habitica-design-challenge/) |
| **Finch** | Self-care pet; completing self-defined goals gives energy and rainbow stones; the bird goes on adventures | User-defined goals; gentle, no-punishment tone; free tier complete; optional $9.99/mo; 1M+ Play downloads, 4.9 rating (2022) | Opaque energy and adventure mechanics; reviewers call it a habit-building app, not clinical | [YourStory](https://yourstory.com/2022/06/app-review-self-care-pet-finch-gamifies-mental-wellbeing/amp), [WhistleOut](https://www.whistleout.com/CellPhones/Guides/finch-self-care-app-review) |
| **Zombies, Run!** | Audio story missions during real runs | Story as the motivator; top-grossing health & fitness app; moved to free-to-play + subscription in 2015 ($3/mo) and active users "rocketed"; 200+ missions | Content-hungry (writing, voice acting) | [Engadget](https://www.engadget.com/2015/05/15/zombies-run-marks-latest-update-by-going-free-to-play/), [Adrian Hon](https://mssv.net/2016/06/08/how-we-made-an-app-store-subscription-success/) |
| **Pokémon GO** | GPS exploration; Adventure Sync reads Apple Health / Google Fit for eggs and buddy candy | Engaged players walked **~1,473 more steps/day (+25%) over 30 days** (Althoff, White & Horvitz, JMIR 2016). Long-term effect unknown. | GPS spoofing; **manually entered fitness data is excluded** from Adventure Sync; sync can lag by hours | [JMIR](https://www.jmir.org/2016/12/e315), [Niantic help](https://niantic.helpshift.com/hc/en/6-pokemon-go/faq/2045-troubleshooting-adventure-sync/) |
| **Pikmin Bloom** | Steps grow seedlings (~1,000 steps each); walking plants flowers | Passive: counts steps all day; gentle | Step spoofing through phone shakers and fake-step apps that write to the health store | [Niantic](https://niantic.helpshift.com/hc/faq/2857-pikmin), [spoof guide](https://itoolab.com/location/how-to-cheat-pikmin-bloom-steps/) |
| **Walkr** | Steps → spaceship fuel → discover planets | Simple, passive conversion; App Store award | Confusing game elements; battery drain from background step polling | [App Store](https://apps.apple.com/app/id834805518), [Common Sense](https://www.commonsensemedia.org/app-reviews/walkr-a-gamified-fitness-app), [AppAdvice](https://appadvice.com/review/hiddengem-walkr) |
| **STEPN** (move-to-earn, crypto) | Earn tokens for walking or running | Viral for months | **Cautionary tale:** bots and GPS spoofing; tokens fell 98% in 2 months; MAU went from about 700k (May 2022) to about 99k (Oct 2022) | [CryptoSlate](https://cryptoslate.com/is-move-to-earn-dead-stepns-gst-token-tumbles-98-in-2-months/), [Fool](https://www.fool.com/investing/2022/10/20/should-investors-be-worried-about-stepn) |
| Fitness RPG, Zywo, StepSmash | Steps / Health Connect → RPG levels | They exist and read Health Connect / HealthKit | No published anti-cheat details | [Zywo](https://play.google.com/store/apps/details?id=com.m2code.zywo) |

**Patterns:**
1. Successful designs reward **passive, automatic** data (steps) or **self-defined goals** (Finch). Punitive designs (Habitica HP loss) and real-money rewards (STEPN) go badly.
2. **Cheating scales with the value of the reward.** Once the reward is tradable or competitive, spoofing explodes (STEPN, Samsung Health challenges). In a single-player game with no economy, cheating only cheats yourself, so heavy verification is wasted effort.
3. Effects on activity are real but short-term (Pokémon GO); long-term evidence is missing.

### 6.2 Verification and anti-cheat signals available

- **Health Connect** records carry `Metadata.recordingMethod`: `MANUAL_ENTRY`, `AUTOMATICALLY_RECORDED`, `ACTIVELY_RECORDED` or `UNKNOWN`. `dataOrigin` identifies the writing app's package ([Android ref](https://developer.android.com/reference/androidx/health/connect/client/records/metadata/Metadata)). So you can ignore manual entries and/or allow-list sources (e.g. Fitbit, Google Fit, Samsung Health).
- **HealthKit**: the `HKMetadataKeyWasUserEntered` flag is only reliable if the writing app sets it ([Apple](https://developer.apple.com/documentation/HealthKit/HKMetadataKeyWasUserEntered), [forum](https://developer.apple.com/forums/thread/811153)). The source / source revision identifies the writing app.
- Niantic simply **excludes manual entries** (above).

### 6.3 What data is available

**Health Connect (Android)** ([data types](https://developer.android.com/health-and-fitness/guides/health-connect/plan/data-types)):
- **Activity:** steps, distance, active and total calories, exercise sessions (~60 exercise types, incl. yoga, strength, walking), floors, elevation, speed, power, activity intensity (with moderate/vigorous minutes aggregates), wheelchair pushes, VO2 max, planned exercise
- **Sleep:** sessions with stages
- **Vitals:** heart rate, HRV, resting heart rate, SpO2, etc.
- **Wellness:** **mindfulness sessions** (meditation, breathing, etc.)
- **Nutrition and hydration, body measurements, cycle tracking**
- Extra permissions: `READ_HEALTH_DATA_IN_BACKGROUND`, and `READ_HEALTH_DATA_HISTORY` for data older than 30 days.

**HealthKit (iOS):** a similar breadth (steps, workouts, mindful minutes, sleep, Apple Exercise minutes, etc.) `[types list not re-fetched]`. Key quirk: **HealthKit never tells the app whether read access was denied.** A denied read just returns no data, so the UI must treat "no data" as normal ([HKAuthorizationStatus](https://developer.apple.com/documentation/healthkit/hkauthorizationstatus)). Background delivery needs its own entitlement `[from training knowledge, unverified]`.

Molly-specific note: her setup already flows **Finch habit ticks, Health Connect totals (steps, workout and mindful minutes), Fitbit Active Zone Minutes and Focus Friend minutes into the "Habit Log" Google Sheet** (Apps Script with `doGet ?day=`). Finch has no API; the bridge reads its UI through accessibility. `[inference]` For a personal build, **the game could read the Habit Log endpoint directly** and skip both store health reviews. That makes "habit tracker" support essentially free. Health Connect / HealthKit then only matter if the game is ever meant for other people.

### 6.4 Permission and review requirements

**Google Play / Health Connect:**
- Approved use cases include **"Health-integrated games"**: "Games where gameplay mechanics, character progression, or in-game rewards are directly influenced" by health data, and "**The primary purpose must remain gaming**". "Rewards" apps are also listed ([Health Connect policy FAQ](https://support.google.com/googleplay/android-developer/answer/12991134)). **This project fits the policy as written.**
- To publish:
  - complete the **Health apps declaration** in Play Console, justifying **each** data type
  - request the minimum data types
  - provide a privacy policy, identical in the store listing and in Health Connect
  - complete the Data safety form
- Re-declare whenever the data types change. Without approval, users see a "can't access Health Connect" dialog ([publish guide](https://developer.android.com/health-and-fitness/guides/health-connect/publish/declare-access)).
- "Do not access data … using headless apps" (policy FAQ).
- Sideloaded or debug builds can use Health Connect during development without Play approval `[unverified]`.

**Apple App Store / HealthKit** ([App Review Guidelines](https://developer.apple.com/app-store/review/guidelines/)):
- **2.5.1:** HealthKit "should be used for health and fitness purposes and integrate with the Health app", and the integration must be stated in the app description.
- **5.1.3(i):** no use or disclosure of health data for advertising or marketing; you must disclose which health data you collect.
- **5.1.3(ii):** never write false data into HealthKit; **no personal health info in iCloud**.
- **5.1.2(vi)** and **2.5.18:** no ads targeted on health data.
- **5.1.1(i):** a privacy policy link in App Store Connect and in the app.
- Technical: HealthKit capability/entitlement and `NSHealthShareUsageDescription` `[from training knowledge]`.

`[inference]` Implications: no ad SDKs next to health data, keep health data on-device (no cloud saves of raw health data), and read only, with no writes.

---

## 7. Scope reality

### 7.1 Commercial teams
- **Dream Games:** founded 2019 by 5 ex-Peak staff. Royal Match soft-launched in July 2020 (about a year after founding) and launched globally in Feb 2021. The company had **"less than 80 employees"** by Jan 2022 while running a game approaching $1B/yr ([Naavik](https://naavik.co/deep-dives/royal-match/), [TechCrunch](https://techcrunch.com/2021/02/28/istanbuls-dream-games-snaps-up-50m-and-launches-its-first-game-the-puzzle-based-royal-match)). The original build team size is `[unverified]`.
- **Peak:** about 100 employees for the whole company at one point `[unverified]`.
- **Playrix:** about 2,400 employees in 2024 and about 2,100 in 2025 per Revelio estimates. Mobilegamer reports a plan to cut from 4,500 to under 900 ([Revelio](https://www.reveliolabs.com/companies/playrix-holding/employees), [mobilegamer.biz](https://mobilegamer.biz/playrix-quietly-slashes-workforce-as-it-aims-to-get-from-4500-staff-to-under-900/)).
- **Gardenscapes** (above): 300 levels and 16 mechanics just to reach soft launch.
- Lesson: even "lean" Royal Match was a funded team of experienced Peak veterans with about a year to soft launch. Most headcount goes to **art, level design, live ops and UA**, not core code.

### 7.2 Solo reality
- No solo match-3 postmortem with per-level timing was found. One developer spent "two weeks" just getting the swap/match feel right; another match-3 project took about 4 years ([Game Developer](https://www.gamedeveloper.com/design/my-journey-from-working-on-mmos-to-releasing-a-match-3-game)). A solo bubble-shooter developer called 500 levels "a lot" and recommends generation tools over hand-building ([dev.to](https://dev.to/imagebear/building-popverse-what-i-learned-designing-a-bubble-shooter-with-500-levels-1i83)) `[practitioner]`.
- `[inference]` Rough solo hobby estimates (evenings and weekends):
  - **core board feel** (swap, match, cascade, 3–4 specials, combos, juice): about 1–2 months
  - **level tooling** (JSON levels + an in-game editor + a headless bot): 2–4 weeks
  - **minimal meta**: 1–2 months, mostly art
  - **habit integration**: 2–4 weeks for one source; plus a Kotlin Health Connect plugin and the HealthKit plugin if both are wanted
  - **content**: 1–3 hours per hand-tuned level with a bot helper

### 7.3 Minimal viable version `[inference]`
1. Board: swap input; matches of 3, 4 (rocket), 2×2 (propeller), L/T (bomb) and 5 (colour); all pairwise combos; cascades; shuffle.
2. 3–4 blockers (single and double crates, ice under pieces, a collect-drop item) and 2–3 goal types.
3. Move-limited levels; **30–60 hand-tuned levels**, sawtooth with labelled Hard levels; bot-estimated pass rates.
4. Lives (5 / 30 min) and the +5 moves continue, both payable with **habit currency**.
5. One meta: decorate-lite (a star places preset items in one scene), *or* a tiny Township-style loop (1 crop → 1 factory → orders).
6. Habit hook: daily read of habit completions (Habit Log sheet, Health Connect steps/exercise) → grants currency once per habit per day.
7. Local save; no accounts, ads, teams or events.

---

## 8. Implications for our product definition

### 8.1 Recommendations
1. **Engine: Godot 4.x with GDScript.** Start from the Kenney Match-3 starter kit or the Würzburg Match3Toolkit for reference. Plan a GitHub Actions/Codemagic macOS job for iOS, or decide that iOS comes later. Switch to Unity only if Molly prefers C# or wants Unity's free cloud Mac builds.
2. **Architecture from day one:** a **pure, deterministic, seeded board model** with no engine nodes, so it can run headless:
   - a bot for pass-rate estimates
   - replay files for bug repro
   - unit tests of match/cascade rules

   The renderer just animates model events. Levels are data (JSON), with an in-game editor added later.
3. **Habit integration as an adapter layer:** `HabitSource` → normalized daily "completions" → reward rules.
   - First adapter: Molly's **Habit Log sheet** (already includes Finch, HC steps/workout/mindful, AZM and Focus).
   - Later adapters: **Health Connect** (Kotlin plugin; ignore `MANUAL_ENTRY`) and **HealthKit** (existing Godot plugin).
   - Read only; keep raw health data on the device.
4. **Habits replace the money layer, not the puzzle.** Habit currency buys lives, +moves, boosters and meta speed-ups. **Levels must be beatable without any of it** (Playrix's rule), so missing a habit day never locks the game; it just makes it slower and less generous.
5. **Bounded rewards to protect the real goal:** cap habit currency per day, give the same reward per habit regardless of how many are done, and never take anything away for missing a day (avoid Habitica-style HP loss and fragile streaks). Optionally mirror the Finch Bridge "minutes per habit" budget inside the game.
6. **Meta: start decorate-lite** (Royal Match style: low content cost). Keep a Township-style production loop as a v2 option only if the design session decides it's the point of the game. It is the biggest content and complexity sink.
7. **No live-ops machinery in v1.** If events come later, make them habit-themed ("walk 30k steps this week → chest"), not FOMO timers.
8. **Don't publish to stores until it is fun for Molly.** Personal sideload (Android) avoids the 12-tester rule and the Health Connect declaration. A free Apple ID gives 7-day device installs; $99/yr TestFlight only if needed.

### 8.2 Open decisions (for the design and architecture sessions)
- **Audience:** Molly only (sideload, Habit Log adapter) or public (store reviews, Health Connect/HealthKit, privacy policy)? This decides half the architecture.
- **Input type:** swap (harder, Royal Match feel) or tap-collapse (easier, Toon Blast)? Township's own mode is chain-connect.
- **Meta archetype:** decorate-lite, Township-lite production, or merge? What exactly does Molly love or hate in Township? Get the first-hand answer to the "overload / cards / adventures" question.
- **Reward currency model:** one "energy" currency from all habits, or per-habit currencies (steps → fuel, mindful → seeds)?
- **Exchange rate and daily cap:** how many lives/moves per habit, and should hard habits (exercise) pay more than easy ones?
- **Relationship to the Finch Bridge blocker:** is this game inside the TV and Games budget, or is it the *reward* that sits outside it?
- **Missed days:** purely neutral, or a soft decay (e.g. the garden wilts visually with no lost progress)? Mind the guilt risk.
- **Content strategy:** hand-made levels only, bot-assisted, or procedural with a bot filter? What is the target level count for "v1 done"?
- **iOS:** needed at all for v1? If yes, which CI route?
- **Art:** asset packs (Kenney, CC0), commissioned, or AI-assisted? This is likely the biggest solo cost for any meta.

---

## Tensions & Unknowns
- Engines for Township, Homescapes and Candy Crush are not confirmed by primary sources. Royal Match and Toon Blast being on Unity rests on Wikipedia or a catalog only.
- No primary documentation of assisted spawns or hidden DDA in commercial match-3s. Royal Match's streak-breaking before Hard levels is player anecdote.
- The Township complaint premises (card collections, adventure writing) are not evidenced. Only event sameness, the zoo's resource drain and regatta pressure are.
- Habitica's "counterproductive gamification" paper findings were not read.
- Long-term effects of fitness-game rewards are unknown (Pokémon GO data covers 30 days).
- Whether Health Connect works in sideloaded builds without Play approval is unverified. Test it early.
- C# on Godot mobile is "experimental", so commit to GDScript or verify with the current release.

---

## Sources

| Source | URL | Type | Notes |
|---|---|---|---|
| Playrix custom engine (DOU.ua) | https://dou.ua/lenta/articles/custom-engine-playrix/ | primary | VSO engine, editors, why not Unity/Godot |
| King tools (PocketGamer.biz 2017) | http://www.pocketgamer.biz/what-tools-does-king-use-to-develop-its-hugely-successful-games/ | secondary | Unity for dev, never shipped; Defold |
| Supercell Titan | https://supercell.com/en/news/game-engine-called-titan | primary | Hay Day engine |
| Royal Match (Wikipedia) | https://en.wikipedia.org/wiki/Royal_Match | secondary | Unity engine |
| Godot iOS export docs | https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_ios.html | primary | macOS + Xcode required |
| Godot mobile update Apr 2026 | https://godotengine.org/article/godot-mobile-update-apr-2026/ | primary | 4.6; billing / StoreKit plugins |
| Godot C# mobile (forum) | https://forum.godotengine.org/t/is-the-ios-support-good-enough-when-using-the-mono-version-for-a-full-release/128950 | practitioner | experimental in 4.5.1 |
| Godot HealthKit plugin | https://somnigamestudios.github.io/godot-healthkit-plugin/ | primary | |
| Kenney Match-3 kit | https://store.godotengine.org/asset/kenney/starter-kit-match-3/ | primary | MIT, Godot 4.6 |
| Würzburg Royal Crush paper + toolkit | https://downloads.hci.informatik.uni-wuerzburg.de/2024-CoG-RoyalCrush.pdf ; https://github.com/DanielEckmann/Match3Toolkit | primary | IEEE CoG 2024 |
| Unity iOS setup | https://docs.unity3d.com/Manual/ios-environment-setup.html | primary | |
| Unity Runtime Fee cancelled | https://unity.com/blog/unity-is-canceling-the-runtime-fee | primary | |
| Unity 2026 pricing updates | https://unity.com/products/pricing-updates | primary | Build Automation incl. iOS |
| Defold iOS manual / license | https://defold.com/manuals/ios/ ; https://defold.com/license/ | primary | |
| emthree (Defold) | https://github.com/britzl/emthree | practitioner | |
| Google Play 12-tester rule | https://support.google.com/googleplay/android-developer/answer/14151465 | primary | |
| Health Connect data types | https://developer.android.com/health-and-fitness/guides/health-connect/plan/data-types | primary | |
| Health Connect publish / declare | https://developer.android.com/health-and-fitness/guides/health-connect/publish/declare-access | primary | |
| Health Connect policy FAQ | https://support.google.com/googleplay/android-developer/answer/12991134 | primary | "Health-integrated games" |
| Health Connect Metadata | https://developer.android.com/reference/androidx/health/connect/client/records/metadata/Metadata | primary | recordingMethod |
| Apple App Review Guidelines | https://developer.apple.com/app-store/review/guidelines/ | primary | 2.5.1, 5.1.3 |
| HKAuthorizationStatus | https://developer.apple.com/documentation/healthkit/hkauthorizationstatus | primary | read denial hidden |
| HKMetadataKeyWasUserEntered | https://developer.apple.com/documentation/HealthKit/HKMetadataKeyWasUserEntered | primary | |
| Gudmundsson et al. 2018 (King) | https://www.gwern.net/doc/reinforcement-learning/imitation-learning/2018-gudmundsson.pdf | primary | CNN playtesting |
| Roohi et al. 2020 (Rovio) | https://arxiv.org/abs/2008.12937 | primary | difficulty + churn sim |
| King complexity staircase (2026) | http://www.pocketgamer.biz/crafting-candy-crushs-difficulty-blockers-level-design-ai-and-the-complexity-staircase/ | secondary | |
| King "good level" GDC 2024 | https://mobilegamer.biz/how-king-defines-a-good-candy-crush-saga-level-and-why-it-constantly-prunes-the-bad-ones/ | secondary | |
| Candy Crush AI (AP) | https://www.clickorlando.com/business/2025/05/11/how-candy-crush-uses-ai-to-keep-players-coming-back-to-its-puzzles/ | secondary | |
| Kang GDC 2016 Level Design Saga | https://gdcvault.com/play/1023799/ | primary (paywalled) | |
| Palm GDC 2013 postmortem | https://gdcvault.com/play/1018053/Candy-Crush-Saga-Postmortem-Luck | primary (paywalled) | |
| Playrix level design talk 2019 | https://gameworldobserver.com/2019/09/27/playrix-levels-elements-match-3 | secondary | best single level-design source |
| Royal Match DoF 2021 | https://www.deconstructoroffun.com/blog/2021/3/21/royal-match-the-new-king-from-turkey | secondary | |
| Royal Match Naavik | https://naavik.co/deep-dives/royal-match/ | secondary | live-ops revenue lifts, prices |
| Gamigion Royal Match levels | https://www.gamigion.com/royal-match-level-design-insights/ | practitioner | |
| Township DoF 2020 | https://www.deconstructoroffun.com/blog/2020/10/13/how-playrix-township-became-a-billion-dollar-game | secondary | |
| Township help center | https://playrix.helpshift.com/hc/en/3-township/faq/15991-how-to-play ; https://playrix.helpshift.com/hc/en/3-township/faq/16465-match-3 ; https://playrix.helpshift.com/hc/en/3-township/faq/16899-economy-shift-in-township | primary | |
| r/TownshipGame "sick of events" | https://redlib.belloworld.it/r/TownshipGame/comments/1bzdskg/sick_of_events | practitioner (weak) | snippets only |
| Hay Day guide | https://www.appgamer.com/hay-day/strategy-guide/how-it-works | weak | |
| Larche et al. near-miss | https://www.ncbi.nlm.nih.gov/pmc/articles/PMC5445157/ | primary | |
| Zagal et al. Dark Patterns | https://research.chalmers.se/en/publication/177148 | primary | |
| Deterding et al. critique | https://eprints.whiterose.ac.uk/156460/1/DiGRA_2020_paper_189.pdf | primary | |
| Althoff et al. Pokémon GO | https://www.jmir.org/2016/12/e315 | primary | |
| Niantic Adventure Sync troubleshooting | https://niantic.helpshift.com/hc/en/6-pokemon-go/faq/2045-troubleshooting-adventure-sync/ | primary | manual entries excluded |
| Zombies, Run! F2P switch | https://mssv.net/2016/06/08/how-we-made-an-app-store-subscription-success/ | primary | developer blog |
| Finch reviews | https://yourstory.com/2022/06/app-review-self-care-pet-finch-gamifies-mental-wellbeing/amp | secondary | |
| STEPN collapse | https://cryptoslate.com/is-move-to-earn-dead-stepns-gst-token-tumbles-98-in-2-months/ | secondary | |
| Walkr | https://apps.apple.com/app/id834805518 ; https://www.commonsensemedia.org/app-reviews/walkr-a-gamified-fitness-app | primary / secondary | |
| Pikmin Bloom | https://niantic.helpshift.com/hc/faq/2857-pikmin | primary | |
| Playrix headcount | https://www.reveliolabs.com/companies/playrix-holding/employees ; https://mobilegamer.biz/playrix-quietly-slashes-workforce-as-it-aims-to-get-from-4500-staff-to-under-900/ | secondary | estimates |
| Dream Games funding | https://techcrunch.com/2021/02/28/istanbuls-dream-games-snaps-up-50m-and-launches-its-first-game-the-puzzle-based-royal-match | secondary | |
