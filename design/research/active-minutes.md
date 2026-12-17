# Active minutes: what the Fitbit can tell the game, and how moving should feel

**Date:** 2026-12-17 · **Issue:** #1664 (for #455) · **Type:** research for a design brainstorm. No decisions are made here.

**Scope (Molly, 2026-12-17):** she wears a Fitbit. For the prototype, **only heart-rate active minutes count**, because they are easy to measure and hard to fake. The Fitbit app is very plain, so the game brings the joy. Already decided on #455: an active minute pays **5×** a focus minute by default, with a player slider, and active minutes never overlap focus minutes.

**Source write-ups** next to this file. Every claim in them has a URL, a date, and a tag saying how much to trust it:
- `active-minutes/tech.md`: Health Connect, the Google Health API, permissions, Play policy, the Rust bridge
- `active-minutes/apps.md`: 12 fitness apps, the evidence on rewarding exercise, and the guilt patterns to avoid

---

## Facts that limit the design

1. **The Fitbit app is now the Google Health app** (since May 19, 2026). **Google Fit is being shut down** (deprecated in 2026, no new sign-ups since May 2024). **The old Fitbit Web API is off** (Nov 2, 2026, returns HTTP 410). Only two routes are left: Health Connect on the phone, and the cloud **Google Health API**.
2. **Health Connect never receives Active Zone Minutes.** The Google Health app writes heart rate, resting heart rate, exercise sessions and steps, but not AZM, activity intensity or active calories. I checked this on Google's help page myself (support.google.com/googlehealth/answer/14506680). So on the phone, the game would have to **work out AZM itself** from heart rate, resting heart rate and age, using Fitbit's published rule.
3. **Whether that is possible is unproven.** It depends on how many heart-rate samples reach Health Connect. Users report sparse data (one value every 30 min to 2 h), but that comes from secondary sources only. **The first build step is a one-hour spike:** read one day of heart-rate records on Molly's Pixel and count them. If they are sparse, the on-phone route is dead.
4. **The cloud route has AZM directly**, at 1-minute resolution (developers.google.com/health/data-types, checked). The cost:
   - Google sign-in with a restricted health scope.
   - While the app is unverified, **Molly re-consents every 7 days**, and there is a 100-user cap.
   - A security review before any commercial release.
5. **Nothing is instant.** The band syncs to the phone about every 15 minutes, and only while the Google Health app is open. Health Connect can't notify the game, so the game checks when it opens (or polls hourly with an extra background permission). **Active minutes arrive later, as a delivery, never as a live meter.**
6. **A home-made AZM will not exactly match Fitbit's number,** because Fitbit adjusts its zones as fitness changes. Never show the game's number next to Fitbit's.
7. **Store rules allow it.** Play lists "games" and "rewards" as approved uses of Health Connect data. Release needs a Health apps declaration, a Data safety section, and an in-app privacy-policy screen. Using the data for ads is banned. Sideloaded builds on the Pixel are probably unaffected (unconfirmed).
8. **History is limited.** Health Connect reads only go back 30 days before the first grant, and change tokens expire after 30 days unused. A player returning after a long gap needs a re-read fallback.

**Fitbit's AZM rule** (support.google.com/fitbit/answer/14236509):
- 1 point a minute in the moderate zone (40–59% of heart rate reserve), and 2 a minute in vigorous (60–84%) and peak (85%+).
- Heart rate reserve = (220 − age) − resting heart rate.
- The default goal is 150 a week.

---

## 1. How good fitness apps make moving feel rewarding

Details and sources are in `apps.md`. The short version:

| App | Counts | When it pays | Missed days | The moment |
|---|---|---|---|---|
| Pikmin Bloom | steps | after the fact | nothing lost | **9 pm Daily Lookback**: your day's route replayed |
| Zombies, Run! | runs | story live; loot spent after | story waits | **bring the haul home** and build the base with it |
| Finch | self-care goals | end of day | no punishment, but "I miss you" pings | **the bird comes back with a story** |
| Apple rings | calories / brisk minutes / stand | live | harsh, softened 2024 with **pause rings** | ring closes with a sparkle |
| Fitbit | **AZM** (heart rate) | after sync | no streak | badges named after journeys; **150 a week** |
| Strava | any activity | upload | weekly streak, **late uploads still count** | kudos from friends (comparison) |
| Walkr | steps | after the fact | nothing lost | arriving at a new cute planet |
| Ring Fit | in-game exercise | live | adventure waits | the game tells you **"that's enough for today"** |
| Pokémon GO sync | distance | after the fact | weekly tiers pay less | **Monday gift box** at a set time |
| Sweatcoin | steps | after the fact | — | cautionary: "walked 1000, paid 650" |
| Gentler Streak | readiness | — | **rest days count** | Apple Design Award 2024 |
| Habitica | habits | — | **you take damage** | cautionary: loss mechanics |

**Patterns to steal**
- **Delay as ritual.** Every strong after-the-fact app turns sync lag into a moment: an evening lookback, a companion coming home, a gift box at a set time. Fitbit's 15-minute-plus lag fits this naturally.
- **Show what the minutes made,** not the count. Etkin (2016): people who tracked their walking walked more but **enjoyed it less**, and walked less once tracking stopped.
- **Weekly budgets, not daily ones.** Fitbit's own goal is 150 a week, so a rest day costs nothing.
- **Late data counts in full** (Strava). The day she moved matters, not the day it synced.
- **Rest is normal** (Apple's pause rings, Gentler Streak). The game can even say "that's enough for today" (Ring Fit).

**Patterns to avoid** (each has a source in `apps.md`)
- Broken-streak screens and all-or-nothing daily rings. Users describe feeling "bullied" by Apple's rings, and runners skip rest days to protect a streak.
- "I miss you" notifications, even in a kind voice.
- Taking back anything that was earned.
- Leaderboards and public comparison.
- Visible conversion losses.
- Buying shortcuts to what moving earns.

**What the evidence says**
- **Game-style rewards raise activity, then fade.** Mazeas 2022 meta-analysis: about +1,600 steps a day while playing, much smaller by about 14 weeks. The Pokémon GO boost was gone by week 6. Plan slow new surprises, not bigger payouts.
- **Crowding out is real but avoidable.** Rewards can spoil activities people already enjoy (Deci 1999). That effect isn't seen for paid health behaviours, and it doesn't happen when the reward is **not tangible or comes as a surprise** (Promberger & Marteau 2013). **Make it a gift, not a wage.**
- **Rewards help people who aren't active yet the most** (Charness & Gneezy 2009). That fits "get off the phone" better than "train harder".

---

## 2. What the phone can tell us

All of this is in the "Facts that limit the design" list above. The fork that matters:

| Route | Gives | Cost | Status |
|---|---|---|---|
| **A. Health Connect heart rate → AZM worked out on the phone** | minutes that roughly follow Fitbit's | needs dense heart-rate data; the number drifts from Fitbit's | **unproven: spike first** |
| **B. Google Health API (cloud)** | Fitbit's own AZM at 1-minute resolution | Google sign-in, weekly re-consent while unverified, token storage, security review to ship | works, but heavy |
| C. Health Connect exercise sessions + average heart rate | coarse "you worked out for 40 min" | misses walks she didn't log as a workout | fallback only |

**Suggested order:** first the spike (count heart-rate samples on the Pixel; about one hour, using the one-agent-on-the-Pixel rule). If the data is dense, take route A for the prototype. It needs no account, no network, and no weekly re-consent. If not, take route B.

**Build notes:**
- The game's Java `MainActivity` already calls Android from Rust over JNI. Android 14+'s built-in `HealthConnectManager` is plain Java, so a Pixel-only prototype needs no Kotlin and no SDK bump.
- The Jetpack library would need compileSdk 36 / AGP 8.9.1 (the repo is on 35 / 8.7.3).

---

## 3. Ideas that fit Starshine Sigils

### The economy: what 5× means
- Focus pays 1 move per minute plus a finishing bonus, about **36 moves per pomodoro** (PRODUCT.md §117–121). The move bank has no cap.
- **30 active minutes × 5 = 150 moves ≈ 4 pomodoros.**
- If mana follows Fitbit's count (vigorous minutes count double), a 30-minute hard workout pays **300 moves**.
- On an active day, moving becomes the **main** source of moves, ahead of focus. That may be exactly right: moving is the most "in your body" thing the game can reward. But it is a real change to who the game is for. It belongs in the brainstorm, not here.

### Where it sits in the three kinds of time (#1659)
- Time spent moving is off-phone time by nature: the band proves it, with no face-down needed. Two options:
  - **(a)** Active minutes are their own earner and pay only moves.
  - **(b)** Active minutes also **count as off-phone time**, so they pay the break welcome and charms too, as if she'd put the phone face down.
- Either way, active minutes come from the band's clock, not the game's. They can't overlap focus (decided), but they can overlap off-phone time. Paying both for the same minute is a choice to make on purpose.

### Which mana or place it feeds (#1088)
- #455 says active minutes pay **moves**, like focus, so no mana colour gets a second job.
- If the brainstorm wants a *place* to show the movement, the nearest fit is the **map**. "Distance means something" there, and part 1 of the story is **climbing home**, so a walk can literally carry her along the map. This is decoration on top of moves, not a new currency.

### Streaks (Molly, 2026-12-17: wanted, with repair)
Molly reversed the old "no streaks" rule: the game should be the daily habit that replaces other apps, so streaks and streak repair belong in the system. The evidence on *how* to build them:
- **A streak that's still going works.** Silverman & Barasch 2023: an unbroken streak raised repeat use (about 66% vs 58%).
- **A broken one drives people away,** worst when they blame themselves, and **less when the streak can be repaired.** So repair isn't optional; it is what makes a streak safe.
- **Weekly streaks are gentler than daily ones.** Strava's streak needs one activity per Mon–Sun week, and **late uploads still restore it**. Fitbit's goal is already weekly (150).
- **Rest that doesn't break it:** Apple's pause rings (2024), Gentler Streak counting rest days.
- **What the streak counts matters.** "Opened the app" trains app-opening. "Moved this week" or "focused and took the break" trains the real habit.

For active minutes the natural fit is a **weekly movement streak**:
- **The rule:** a week counts if she reaches a small active-minute goal (well under 150, so it's always reachable).
- **Late data:** minutes that sync late still count toward the week they happened in.
- **Repair:** a week can be mended. Molly to pick how (mana, a focus session, or a free mend every few weeks).

The game-wide streak design (what it counts, daily or weekly, how repair works) is bigger than this issue and needs its own research pass.

---

## Five experience sketches (for Molly to react to)

Each one could use either data route. Pick, mix, or throw out.

**1. Bumbleina's satchel**
- When the game opens after a sync, Bumbleina flies in from "out with you" carrying a satchel of light. Each active minute is a mote dropping into the moves bank.
- If nothing new has arrived: "still on her way ✨", never "you didn't move". The last-sync time sits quietly in a corner.
- *Steals:* Finch's homecoming. *Simple to build;* it's the default shape.

**2. The evening lookback**
- Once a day, at a time she picks or on the first open after 6 pm, a short scene shows what today's moving made: the path she walked lights up on the map, and the moves arrive together.
- Minutes that sync late go into tomorrow's lookback, credited to the right day.
- *Steals:* Pikmin Bloom's 9 pm Lookback. *Turns lag into a ritual;* one moment a day, not a stream.

**3. The weekly moonwell**
- A well fills over the week toward Fitbit's own 150. Moves pay as minutes arrive. On a fixed day, a **gift from the full well** opens (a rare seed, a keepsake), sized by tiers like Pokémon GO's.
- Below the first tier, the well just waits. Rest days cost nothing, and nothing ever drains.
- *Steals:* Fitbit's weekly goal, Pokémon GO's Monday box. *Gives a surprise gift on top of the fixed pay,* the reward type that doesn't crowd out.

**4. Moving is off-phone time**
- Active minutes count as off-phone time (#1659 option b). A walk after focus fills the off-phone bar, the charms light, and Bumbleina's welcome says "you went outside!".
- No separate active-minutes screen at all. Moving becomes the best way to spend the time the game already asks for.
- *Steals:* nothing; this is native to the game. *The smallest new UI,* and it keeps the game to "three kinds of time". The 5× moves still pay on top.

**5. The road home**
- Lifetime active minutes become **distance on the long road home** (the part-1 story). Milestones are places along the way, each with a new friend or keepsake: "your feet carried you to the Moonwell".
- Only totals that go up; never a rate, never a daily bar.
- *Steals:* Walkr's journey, Fitbit's place-named lifetime badges. *A slow surprise source* for the novelty fade at 6–14 weeks.

---

## Questions for the brainstorm

1. **Do vigorous minutes pay double?** Following Fitbit's count nudges toward "harder is better". Paying every active minute the same is gentler. (Lean: pay the same.)
2. **Does an active minute also count as off-phone time?** (sketch 4)
3. **Is 5× right once moving outpays focus on active days?** Or should the slider default lower?
4. **One moment a day, or a delivery on every open?** (sketch 2 vs sketch 1)
5. **Movement streak:** weekly, and what's the weekly goal? How is a broken week repaired?
6. **Route A or B?** Decided by the heart-rate spike, unless she'd rather match Fitbit's number exactly (B).

## Not checked
- How dense heart-rate data is in Health Connect on her Pixel (the spike).
- How soon the Google Health app writes to Health Connect after a sync.
- Whether sideloaded builds can get the health permission screen.
- Fitbit's current default weekly goal on an official page (a community post says 150).
- Several app mechanics come from fan wikis and reviews; `apps.md` tags each one.
