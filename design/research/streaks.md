# Streaks and streak repair, counting phone-down time

**Date:** 2026-12-17 · **Issue:** #1673 · **Type:** research for a design pick. No decisions are made here.

**Direction (Molly, 2026-12-17):** the game should have streaks and streak repair. It replaces other apps by being the daily habit itself, and people take breaks because they want to play match-3. Streaks may count **phone-down time only**. This replaces PRODUCT.md's "Never: … streaks" and "no fragile streaks" rules.

**Source write-ups** next to this file. Each claim in them has a URL and a tag saying how much to trust it:
- `streaks/products.md`: how 12 products run streaks, freezes and repairs, with their published numbers
- `streaks/evidence.md`: the peer-reviewed evidence, 12 design rules, and open questions. Tags: **[V]** read in the paper itself, **[S]** abstract or secondary only, **[M]** from memory.

---

## What the evidence says, in five lines

1. **A streak that's still going works, and a broken one hurts. Self-blame makes it much worse.** Silverman & Barasch 2023 [V]:
   - Exercise: 66% kept going with the streak intact vs 58% after a break.
   - Language questions: 78% vs 53%.
   - **Who caused the break:** 53% intact, 42% when something outside caused it, **29% when they caused it themselves**.
2. **Repair recovers most of the loss.** Same paper: 93% intact, 69% after a break, **85% when they could fill in the missed day**. And 27% had changed what they did offline to keep a streak, so a streak really does steer real-life behaviour. That's the point of a phone-down streak.
3. **Built-in skips beat strict goals,** but only when a skip actually covers the miss. Sharif & Shu 2021 [V]: two "emergency skips" a week raised the next-day success after a miss to 0.55, vs 0.37 for a strict goal. Too much slack backfires.
4. **Coming back should be rewarded.** The best of 54 interventions in a 61,293-person megastudy was a small reward for returning after a missed workout (Milkman 2021). The game already has this: the comeback gift.
5. **Gains, not losses.** 90% of people accepted reward-based programs but only 14% accepted ones where they could lose (Halpern 2015). Loss framing works during a trial, but the effect ends when it does (Patel 2016).

## What products do (numbers from their own blogs or investor letters)
- **Duolingo Streak Revival (June 2026):** free, and you earn a broken streak back with **3 lessons**. 15.4M learners revived a streak, and nearly 8M of those had no active streak. Partly credited for user growth in Q2.
- **Duolingo freezes:** raising the most freezes you can hold from 1 to 2 gave +0.38% daily users, with no rise in skipped days. The Weekend Amulet made people 5% less likely to lose a streak. Separating the streak from the daily goal ("one lesson is enough") gave +3.3% 14-day retention.
- **Finch:** a free repair item every 3 adventures, up to 2 banked, **earned only, never sold**. It also has a pause mode.
- **Strava:** a weekly streak of one activity of at least 60 s. A **late upload repairs it automatically**.
- **Apple Fitness:** you can pause rings for up to 90 days and keep the streak. **Gentler Streak:** rest days count toward it. **Ten Percent Happier:** a weekly streak, plus a lifetime total that never goes down.
- **HoYoverse / Pokémon GO:** daily stamps that **don't need to be consecutive**, plus 3 make-up days a month.
- **GitHub removed streaks in 2016** over burnout. After that, token "keep it alive" commits dropped, which suggests people had been padding them.

---

## What this means for Starshine Sigils

### What counts as a streak day
- **A real off-phone stretch, not a flip.** GitHub's lesson: if a 10-second action keeps a streak alive, people do the 10-second action. A day counts when she completes **one off-phone stretch of at least N minutes** (suggest 5, or one full off-phone period after a focus session; Molly's call).
- **Any time of day** (Beshears 2021: flexible timing beat a fixed window). The day runs **6 am to 6 am local**, the boundary the game already uses (`meta/src/today.rs`, `bonus.rs`), so a 1 am break counts for "today".
- **Active minutes (#455) could also count.** The band proves she's off the phone and moving. Option, not default.

### A hard dependency: the measurement must be trustworthy
- Phone-down time is miscounted today. On battery, a face-down break stops counting about 6 s after the flip (#1639), and the game has no single "is she on the phone?" answer (#1645).
- A streak broken by **the game's own bug** is the worst case in the evidence: a break she didn't cause, but one that *feels* like hers.
- **So:** ship streaks after #1639 and #1645. Or, until they land, never break a streak on a day the logs show a sensor drop (`face_down_missed`, sleep-stopped readings). Spend a free skip instead.

### How it fits what already exists
- **The comeback gift** (`bonus.rs`, `RETURN`) already rewards coming back, which is the megastudy's winner. It should play right after a broken streak, so a new run starts with a gift, not a zero.
- **The first-of-day focus bonus** is the obvious place for streak milestones to show, or to stay separate from (a builder question).
- **Copy rules stay:** no "Bumbleina is sad", no "you missed", no "streak at risk!". The streak is lanterns she lit, never a debt.

---

## Four streak designs to pick from

All four share these rules, straight from the evidence:
- Repair is **earned by taking a break**, never bought, never an ad.
- A **lifetime "days off the phone" total** never goes down and sits next to the run.
- Copy never blames her.
- A new run starts the next day, with the comeback gift.
- The streak can be hidden.
- Nothing is shared with friends.

**1. Lantern path (daily, with two moon-ice)**
- Each streak day lights a lantern on a path. Moon-ice is earned **every 3 lit days, up to 2 held** (Finch, Duolingo's cap of 2), and is used automatically on a missed day.
- With no ice left, she can **mend yesterday within 48 h** by taking a longer off-phone break (Duolingo's Revival, Calm's back-fill).
- *Feels like* a classic streak with soft edges. *Strongest daily pull;* also the most to build.

**2. Moon week (weekly, two skips built in)**
- A week counts when she has **5 phone-down days out of 7**. The two skips are built in and need no item (Sharif & Shu).
- The streak is the number of good weeks in a row, and a short week can be mended in the next week's first two days.
- *Feels like* Strava or Ten Percent Happier. *Kindest,* and missing one day never matters. Weaker daily pull.

**3. Star stamps (not consecutive)**
- A monthly card gets a stamp for each phone-down day, with rewards at 7, 14 and 21 stamps and **3 make-up days a month**.
- There's no run to break at all.
- *Feels like* HoYoverse or Pokémon GO. *No guilt possible.* But strictly it's not a streak, and you asked for streaks.

**4. Lantern path + moon week** (daily view, weekly safety)
- Daily lanterns as in design 1, but the built-in skips are per week (2 a week), so moon-ice isn't needed.
- Repair is the 48 h mend-by-a-longer-break.
- *Best of both:* a daily ritual and no item to manage. *My lean,* because it has the fewest parts for its strength.

---

## Questions for Molly
1. **Which design?** (Lean: 4.)
2. **Minimum for a streak day:** 5 off-phone minutes, or one full off-phone period after focus?
3. **Do active minutes (#455) count** toward a streak day?
4. **What do milestones pay?** Moves, a keepsake, an outfit piece? (Evidence: make early milestones the biggest celebration, and use surprise extras over a slot machine.)
5. **Reminders:** at most one gentle evening bell ("a quiet minute is waiting"), never after about 9 pm, or none? This pulls against the old "letters on return, never nags" rule.
6. **Ship before or after #1639 / #1645?** (Lean: after, or with the "sensor drop never breaks a streak" guard.)
7. **Update PRODUCT.md** (§4 "no fragile streaks", line 122 "Never: … streaks") in the next design session.

## Not checked
- Duolingo's repair price, repair window and Streak Society details come from guide sites, not Duolingo.
- No peer-reviewed study of Duolingo's freezes; blog numbers only.
- No study tests streaks for an off-phone behaviour, or measures anxiety from loss-framed streaks in adults.
- Several classic papers (Lally 2010, Kivetz 2006, Nunes & Drèze 2006, Deci 1999) were not opened in full. Check their figures before quoting them.
