# Garden Meta: Growth Model and Seeds × Variants

**Date:** 2026-12-09
**Scope:** Two open design questions for the Starshine Sigils garden layer. Builds on `match3-deep-research.md` (sections 4–6 cover Township/Hay Day loops, dark patterns, and habit-app precedent). Those sections are not repeated here.
**Tags:** `[unverified]` = could not confirm from a primary or reputable source. `[inference]` = my reasoning, not a sourced fact. Fan wikis are marked `[wiki]`.

**Design constraints (from brief):** the garden is the home screen. Match-3 pays out seeds and coloured mana. Plants never wilt or die. No guilt, no fragile streaks. Real-life focus gates play (1 focus minute = 1 move). Strong compulsion is wanted, pointed at good real-life behaviour.

---

## TL;DR

- **Growth:** a hybrid wins. Pour mana to advance a plant to *bud* (instant, no clock, under player control). The bud **blooms when the next focus session finishes**, and that is the reveal moment. Absence pauses growth and never reverses it. Avoid real-time timers: the focus timer already is the clock, and a second clock just adds an appointment mechanic.
- **Variants:** "seed = species, mana colour = variant" has a near-exact precedent. Pikmin Bloom ships 57 species × up to 4 colours = **200 variants** [wiki]. Make species + colour deterministic (you get what you planted). Add one **random, purely additive roll** at bloom for a rare "shimmer" variant, tuned to **roughly 1 in 30**, not Pokémon GO's 1 in 500, because this game produces only a few blooms a day.
- **Art budget:** one drawing per species, with petals tinted at runtime (palette swap). 12 species × 5 colours × (normal + shimmer) = **120 collectibles from 12 drawings**.

---

## 1. Growth model

### 1a. Real-time timers (Township, Hay Day, FarmVille)

| | Evidence |
|---|---|
| **Compulsion** | Strong, and well studied. This is the "appointment" mechanic: you plant, leave, and come back on schedule. Bogost coined "cow clickers" for games "which only involve performing tasks at certain intervals" ([Wikipedia: Cow Clicker](https://en.wikipedia.org/wiki/Cow_Clicker)). Zagal et al. class it as a *temporal dark pattern* (see the existing brief, §5). |
| **Absence** | Depends on whether **wither** exists. FarmVille crops wither if not harvested in time (sources say from ~2 h to ~2.5× the grow time) and could be revived for paid currency ([Gamepressure](https://www.gamepressure.com/farmville/guide/z228dd), [CityVille unwither](https://www.aol.com/2011/07/01/cityville-unwither-crops-with-city-cash/)). A design essay notes that "harvest (appointment) and its companion, wither (delay penalty)" were paired in the first social-game wave, and that **Hay Day dropped wither** (Chinese translation of an English trade article; original author `[unverified]`: [gamerboom](https://gamerboom.com/?p=69848), via search snippet only, page unreachable). Hay Day's own store listing: crops "will never die" ([App Store](https://apps.apple.com/app/id506627515)). A FarmVille VP said dead crops were acceptable but dying animals were not, which is why FarmVille animals "run away" instead ([AOL/Skaggs interview](https://www.aol.com/2010/06/01/farmville-vp-of-product-development-mark-skaggs-on-time-based-ga/), via snippet). |
| **Reveal** | Weak. You know exactly what you'll harvest. The payoff is a "ready!" badge, not a surprise. |
| **Fit here** | Poor `[inference]`. Focus time already meters play. A second wall-clock gate means a player who just did 25 focused minutes can be told "come back in 4 h", which breaks the "good behaviour → immediate reward" link. Timers also invite push notifications ("your roses are ready!"), which is where guilt creeps in. Slate's Finch reviewer quit over a "your bird misses you" notification ([Slate, 2026](https://slate.com/technology/2026/09/finch-app-self-care-wellness-review.html)). |

### 1b. Growth by spending a resource, no clock (pour mana)

| | Evidence / reasoning |
|---|---|
| **Compulsion** | Medium. The "one more pour" pull is like Royal Match's star → furniture placement (existing brief §4.1). Progress is fully under the player's control, which is good for autonomy (SDT) but has no pull back once the mana runs out. |
| **Absence** | Perfect. Nothing happens while you're away, so there is nothing to lose. Stardew Valley is the reference: unwatered crops "won't die… they just won't continue to grow" ([Stardew wiki: Crops](https://stardewvalleywiki.com/Crops)). |
| **Reveal** | Immediate but flat. If pouring finishes the plant on the spot, the bloom becomes a receipt, not an event. |
| **Fit here** | Good as the *spend* layer, because it gives mana a clear sink. On its own it lacks the anticipation beat. |

### 1c. Growth tied to real-life activity (Forest, Pikmin Bloom, Finch, Viridi, Kinder World)

| App | Mechanic | Absence / failure | Reveal |
|---|---|---|---|
| **Forest** | One tree grows per focus session. Coins unlock new species (paid tier gives 3× coins and exclusive species). | **Punitive:** leaving the app makes the tree wither. A warning comes first, then the session fails; in group sessions one leaver kills everyone's tree ([App Store](https://apps.apple.com/app/id866450515), [Digital Trends via search](https://www.digitaltrends.com/?p=1368279)). | The tree completes at the end of the session. You see the forest grow over days. |
| **Pikmin Bloom** | Seedlings sit in **Planter Pack slots** and grow by steps: **1,000–10,000 steps**, with rare Huge Seedlings at 10k [wiki/guide]. Plucked Pikmin can pop out as costumed "Decor" variants ([PikminWiki: Seedling](https://www.pikminwiki.com/Seedling), [Dot Esports](https://dotesports.com/news/how-many-steps-does-it-take-to-unlock-new-pikmin-in-pikmin-bloom)). | Passive. Steps accumulate whenever you walk, and seedlings never expire. | **Pluck animation**: the gift-box reveal of what you got. Several slots finish at staggered times, so something is always "almost ready". |
| **Finch** | Completing self-set goals gives energy, and the bird goes on adventures and "will be back… to share stories" ([App Store](https://apps.apple.com/app/1528595748)). | No pet harm on missed days ([Headway review](https://makeheadway.com/blog/finch-app-review/), [Engadget](https://www.engadget.com/apps/this-self-care-virtual-pet-is-helping-me-get-my-act-together-160027169.html)), but notifications can still read as guilt (Slate, above). | The adventure return and story. |
| **Viridi** | Succulents grow in real time over about a week. You spritz "a few times a week" ([Giant Bomb](https://www.giantbomb.com/wd/3030-51037), [Fast Company](https://www.fastcompany.com/3050237/viridi-a-game-about-succulents)). | Whether plants can die is **`[unverified]`**. A Threadless writer says neglect "feels less guilt-ridden" than with Neopets ([Threadless](https://blog.threadless.com/theres-a-game-where-you-just-take-care-of-succulents/)). | Slow. You notice growth on return, and flowering is a rare surprise. |
| **Kinder World** | Wellbeing activities (~2 min) while raising houseplants. Plants "will never die". You can skip the exercises and just water and collect ([TrendWatching](https://www.trendwatching.com/innovation-of-the-day/houseplant-game-kinder-world-blends-play-with-science-backed-self-care), [App Store](https://apps.apple.com/us/app/id1541796687)). Watering cooldown details `[unverified]`. | No death. | Growth stages, plus collecting new plants. |
| **Neko Atsume** (not real-life-tied, but the best "absence = gift" model) | Cats visit **only while the app is closed**. The worst thing absence does is empty the food bowl, so cats stop coming ([TV Tropes](https://www.tvtropes.org/pmwiki/pmwiki.php/VideoGame/NekoAtsume), [Wikipedia](https://en.wikipedia.org/wiki/Neko_Atsume)). An essay praises it for forgiving "players for drifting" ([Ludus Novus](https://ludusnovus.net/2015/07/30/the-feline-grace-of-neko-atsume)). | Gentle. Nothing is lost. | **Opening the app is the reveal**: who visited? The developer's stated rationale was not found `[unverified]`. |

**Takeaways from 1c:**
1. Activity-tied growth gives the strongest link between the reward and the behaviour, which is the whole point of this game. Forest proves that a focus session plus a visible plant works as a loop.
2. Forest's *death* mechanic is the one thing to copy in reverse. The brief forbids it, and it's unnecessary: Pikmin Bloom and Kinder World get pull without it.
3. **Pikmin Bloom's slot structure is the compulsion engine:** several things growing in parallel, each a visible fraction of the way to done. `[inference]` This is the goal-gradient / "almost there" effect. It pulls without a deadline, because nothing expires.

### Recommendation: the hybrid ("pour, then bloom on focus")

1. **Plant** a seed in a pot (limited pots, e.g. 3–4, like Pikmin Bloom's planter slots).
2. **Pour mana** to grow it *seed → sprout → bud*. This is instant and player-controlled (model 1b), and it gives the match-3 payout an immediate, visible sink.
3. **A bud blooms when the next focus session completes** (model 1c). The bloom, and any random roll (§2), is revealed then: a gift-box moment like Pikmin Bloom's pluck, or Neko Atsume's "who came?" on opening the app.
4. **Absence:** growth pauses and never reverses (Stardew/Hay Day rule). Buds wait forever. Optional Neko-style positive: one small "the garden had visitors" gift on return, capped and never scaled by how long you were gone, so there's no streak to protect `[inference]`.
5. **No wall-clock timers anywhere**, and no notifications about the garden. The only clock is the focus timer the player chooses to start.
6. Partial sessions: a focus session abandoned early still pays out its minutes as moves but doesn't trigger blooms. Nothing withers `[inference]`. This is the opposite of Forest.

Why it's the strongest pull: the player ends a match-3 run holding mana, pours it, sees 3 buds "ready", and the only way to open them is to start a focus session. Curiosity about the reveal becomes the hook *into* real-life focus, rather than a pull to keep playing match-3 `[inference]`.

---

## 2. Seeds × variants

### How collection games combine axes

| Game | Combination model | Determinism | Rarity mechanic | Scale |
|---|---|---|---|---|
| **Pikmin Bloom (flowers)** | Species × colour (white, yellow, red, blue). Big Flower colour follows the **majority petal colour** planted nearby; white-heavy or impossible colours roll from species odds [wiki] ([PikminWiki: Big Flower](https://pikminwiki.com/Big_Flower)). | Mostly deterministic, random fallback | Colours added over years as events | **57 species, 200 variants**: 37×4, 15×3, 2×2, 3×1 [wiki] ([PikminWiki: flower types](https://pikminwiki.com/Pikmin_Bloom_flower_types)) |
| **Animal Crossing: NH flowers** | Hidden Mendelian genes (dominant/recessive). Breeding happens overnight when flowers sit diagonally ([GameSpot](https://www.gamespot.com/amp-articles/animal-crossing-new-horizons-hybrid-flowers-guide-/1100-6475346/), [joeyparrish/acnh-flowers](https://github.com/joeyparrish/acnh-flowers)). | Random, with hidden state | Blue rose: several generations deep, "the most annoying" hybrid ([Twinfinite](https://twinfinite.net/guides/animal-crossing-new-horizons-blue-roses/)) | 8 species × several colours. The community needed datamined calculators to play it ([Vegetal Crossing](https://gomtuu.github.io/vegetal-crossing)). |
| **Neko Atsume** | Goodie placed → which cats are *likely*. Each rare cat prefers specific goodies, and pricier goodies raise the odds of rare cats ([fandom wiki](https://nekoatsume.fandom.com/wiki/Cats)). | Lure is deterministic, arrival is random | Rare cats | About 50 regular + 26–34 rare, depending on version and source ([Wikipedia](https://en.wikipedia.org/wiki/Neko_Atsume)) |
| **Pokémon GO** | Species × shiny flag (plus costumes and forms). | Random | Shiny base **~1/500**, Community Day **~1/25**, permanently boosted species ~1/64 (Silph Road data via [Bulbapedia](https://bulbapedia.bulbagarden.net/wiki/Shiny_Pok%C3%A9mon_%28GO%29), [GO Hub](https://pokemongohub.net/post/guide/go-hub-guide-to-shinies/)) | Hundreds of species. Shiny = alternate palette. |
| **Ooblets** | Species × "gleamy" flag. Gleamy seeds come only from beating a gleamy. | Random | Gleamy **1/400**; **20% during Rainbow Rain** weather (community data, early-access era) ([PC Gamer](https://www.pcgamer.com/gleamy-ooblets-locations-list-rainbow-rain), [spreadsheet](https://docs.google.com/spreadsheets/d/163TLDNj6o4jrQj1rbeNj--Hzd1mnQIZgLV2YnYVRxv8/edit)) | ~50 species `[unverified count]` |
| **Tamagotchi** | Evolution branch set by care quality. | Deterministic-ish but opaque | Secret characters | Not researched in depth. Details `[unverified]`. |

**Patterns:**
- **Two-axis grids are the cheapest content multiplier in the genre.** Pikmin Bloom gets 200 collectibles from 57 base flowers, and Pokémon GO's shinies double the dex with recolours.
- **Rarity is almost always a palette flag** (shiny, gleamy), not new art. Both tie it to an **event multiplier** (Community Day 20× the base rate; Rainbow Rain 80×). Boosted windows are the habit hook, so for this game a "rainbow mana" day or a long focus session could play that role `[inference]`.
- **Opaque systems split players.** ACNH's hidden genes produced fan spreadsheets and calculators. That is fun for optimisers, but it's the wrong shape for a 2-minute-reward cozy loop `[inference]`.
- **Reward variance:** Kao's Princeton thesis (2012, adviser Yael Niv) tested reward schedules in a custom game. Players generally preferred *variable* rewards, **but not when the variance range was widened** (findings per search summary; PDF fetched, only the title page read: [Kao 2012](https://www.cs.princeton.edu/techreports/2012/931.pdf)). Moderate randomness beats both flat and wild.
- **Pity / bad-luck protection** keeps dry streaks from souring a random system. Evidence is mostly practitioner writing and gacha literature, which also flags compulsion risk ([TV Tropes: Bad Luck Mitigation](https://tvtropes.org/pmwiki/pmwiki.php/Main/BadLuckMitigationMechanic), [MDPI gacha paper](https://www.mdpi.com/2078-2489/16/10/890/pdf)).
- Showing "how close to completing a set" motivates more than raw counts. This is practitioner opinion, not a study `[unverified]` ([rowatcher](https://rowatcher.com/news/what-card-games-can-teach-you-about-roblox-reward-loops)).

### Evaluation of "seed = species, mana colour = variant"

**Strengths:**
- It's Pikmin Bloom's proven model, so the collection grid (species rows × colour columns) reads instantly. Each visible blank is a concrete "I know how to get that" goal, which gives a strong completion pull.
- It ties the match-3 board to the garden: *which colour you match* decides *which flower you get*. That gives match-3 play intent ("I need blue today") at no extra cost `[inference]`.
- Deterministic species + colour means no duplicate hell and no ACNH-style opacity.

**Weaknesses and fixes:**
- Fully deterministic means no slot-machine beat. **Fix:** add one random roll at bloom, purely additive (see below).
- With 4–5 colours, a grid of 12 species fills in a few weeks. **Fix (later expansion, zero new art):** two-colour pours give hybrid colours (red + blue → violet), Pikmin-majority-style. That turns 5 colours into ~10 without drawing anything.

**The random roll (the "shimmer"):**
- On bloom, roll for a **shimmer variant** (sparkle overlay + iridescent tint). It's never worse than a normal bloom, and it counts as its own collection slot.
- **Rate by volume, not by copying Pokémon** `[inference]`: at ~3–6 blooms/day, 1/500 means a first shimmer after ~3–5 months, which is effectively never. **About 1/30** gives the first shimmer in about 1–2 weeks, and it still feels rare.
- **Boost windows tied to good behaviour:** e.g. a bud that blooms after a long (50-min) focus session rolls at 1/10. That mirrors Community Day / Rainbow Rain, but the "event" is something the player did, not a calendar date `[inference]`.
- **Pity:** a guaranteed shimmer after N blooms without one (e.g. 60). Keep the pity counter hidden, or show it as a gentle "the garden feels magical" glow. A visible counter becomes a streak to protect, which the brief forbids `[inference]`.
- Optional second minor roll: size (giant bloom, like Stardew's Giant Crops) or a visitor creature. Add later if the collection feels thin.

### Realistic content count, solo dev with no art budget

The game is Rust + macroquad. A runtime tint is a few lines of fragment shader, or `color` multiplication on a greyscale petal layer `[inference]`. Recolouring by palette swap or hue shift is standard indie practice ([IndieDB: palette swapping](https://www.indiedb.com/news/shader-capers-palette-swapping), [Tuts+](https://code.tutsplus.com/customizable-palettes-add-simple-variety-to-your-games-characters--gamedev-1846t)).

| Asset | Count | Notes |
|---|---|---|
| Shared growth stages (seed, sprout, bud) | 3 sprites total | Bud tinted with the poured colour, which hints at the result |
| Bloom sprite per species, in 2 layers (greyscale petals + untinted stem/leaves/face) | **8–12 species at launch** | One drawing each; AI-assisted or asset-pack base is fine |
| Colours | 5 (one per mana colour) | Runtime tint. Hand-tune a few combos that look bad. |
| Shimmer | 1 overlay + 1 shader effect | Shared by all species |
| **Collectibles** | **12 × 5 × 2 = 120** | From ~16 drawn sprites |

Pikmin Bloom launched with fewer species than it has now and added colours over years (Carnation yellow in 2023, Hibiscus blue in 2025 [wiki]). Ship 8 species, then add one species per milestone `[inference]`.

---

## Tensions & unknowns
- **Compulsion vs crowding out.** The bloom-on-focus hook is designed to pull people *into* focus sessions. If it pulls them into focus sessions just to farm blooms, the session is still a real focus session, so that's the intended exploit `[inference]`. Watch for players starting sessions and not focusing. A single-player game can't verify this and shouldn't try (existing brief §6.1).
- The Viridi death mechanic, Kinder World's watering rules, and Neko Atsume's design rationale are all **unverified**.
- Pikmin Bloom's colour rules and counts come from fan wikis. They're good enough for design inspiration but not authoritative.
- No controlled study was found on collection-completion pull or pity timers specifically. That evidence is practitioner-grade.

---

## Recommendations

1. **Grow by pouring, bloom on focus.** Mana takes a plant to *bud* instantly. Buds open (with the reveal and roll) when the next focus session completes. There are no wall-clock timers, nothing wilts, and growth only ever pauses.
2. **3–4 pots in parallel (planter-slot style)** so that a few buds are always waiting. This is the "almost ready" pull without deadlines or notifications.
3. **Adopt seed = species, mana colour = variant, deterministically**, with a visible species × colour grid. Mana colour choice makes match-3 runs purposeful.
4. **Add one additive random roll: a shimmer variant at ~1/30**, boosted (~1/10) for long focus sessions, with a hidden pity guarantee. Never a worse outcome, never a visible streak.
5. **Art pipeline: one 2-layer sprite per species plus a runtime tint.** Launch with 8–12 species (≈80–120 collectibles). Add hybrid two-colour pours later as free expansion.
6. **Absence is neutral or positive only.** On return, show what's ready plus at most one small, capped "visitors" gift, never scaled by time away. No garden notifications.
