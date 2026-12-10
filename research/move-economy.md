# Move Economy: Starter Gift, Allowances, Reward Hooks, Exchange Rate

> Research for *Starshine Sigils* (see `PRODUCT.md` §5–6, §10). 2026-12-09.
> Builds on `match3-deep-research.md` (§3.4 lives, §5 near-miss / variable reward) and
> `garden-meta.md` (Kao variance result, hidden pity, Forest/Finch/Pikmin). Those aren't repeated here.
> Tags: `[unverified]` = secondary source only or not read in full; `[inference]` = my reasoning, no source;
> `[memory]` = well-known result I didn't re-fetch this session.

**Setup recap:** every swap is drawn from the **move bank**. The bank fills only from **focus sessions**,
at 1 move per focused minute (paid even if stopped early), with no cap. An empty bank pauses the level
and never fails it. The goal is commercial-grade pull, aimed at focusing, with no guilt.

## TL;DR
- **Give a one-time starter gift. Don't give an unconditional daily allowance.** The gift hooks the first
  session (endowed progress). Free daily moves teach "open the app", not "focus".
- **Every daily bonus should be gated on a focus session**: a flat first-session-of-the-day bonus, not a free refill.
- **Put the variability on finishing a session** (a bonus roll at minute 25). Keep the base pay flat
  and predictable. Never tie a reward to *how well* you focused.
- **Your economy is harsher than Candy Crush's in one way:** there, a *win* costs nothing and only failures
  cost a life. Here, every swap costs. Refunding unused level moves closes most of that gap.
- **Starting numbers:** 1 move/min base, a +10 bonus for finishing a full 25 min, a 60-move starter gift.
  About 35 moves per pomodoro, which is about one level win.

---

## 1. Starter gift vs. daily allowance

### What commercial match-3 actually does
- **Lives gate *failure*, not play.** Candy Crush and Township: 5 lives, one lost per *failed* level, one back
  every 30 min (Township is confirmed in `match3-deep-research.md` §3.4; the Candy Crush numbers are `[memory]`).
  A skilled player who keeps winning plays for free. A "move bank that pays per swap" has no commercial
  precedent that I found `[inference]`. It's closer to an arcade token than to lives.
- **Coins and boosters come early and generously.** New players in Royal Match are encouraged to bank coins from
  level wins and chests, and a "free coins" gift box appears in the menu now and then
  ([esports.net](https://www.esports.net/news/mobile-games/royal-match-free-coins/), [Freecash](https://freecash.com/academy/en/offers/free-coins-royal-match), both promotional `[unverified]`).
  Official starting balances weren't found.
- **Free daily gifts** (login calendars, daily spins) exist to drive *opens*. Zagal et al. count these
  appointment patterns as temporal dark patterns (already cited in §5 of the deep-research doc).
  An unconditional daily move gift imports exactly that: it rewards opening the app, not focusing `[inference]`.

### Habit apps
- **Forest:** coins come only from completed sessions. One App Store reviewer reports earning "less than half a
  coin per minute", and the developer points to longer sessions and achievements to earn more
  ([App Store](https://apps.apple.com/us/app/id866450515) `[unverified]`, user estimate). There's no free daily allowance,
  so the loop is "focus → currency" with nothing in between. That's the purity this game wants, without the withering.
- **Habitica:** item drops are a random chance on each task completion. The second task ever completed
  *guarantees* an egg plus hatching potion, which is a first-session hook
  ([release v4.136.1](https://newreleases.io/project/github/HabitRPG/habitica/release/v4.136.1)). There's also a daily drop cap
  ([Habitica tools](https://tools.habitica.com), value not stated `[unverified]`).
- **Habitica's backfire, now read at abstract level:** Diefenbach & Müssig 2019 (IJHCS 127:190–210). In a field study
  of 45 users over 2 weeks, **all** participants hit counterproductive effects. The most common was being punished
  in especially *productive* periods, because there was no time to tick tasks off. The prevalence of these effects
  tracked how *inappropriate* users felt the reward system was, and it predicted motivation dropping over time
  ([LMU ePub](https://epub.ub.uni-muenchen.de/77668), [peeref](https://peeref.com/works/10698835); full text not read `[unverified]`).
  → The exchange rate has to *feel fair*. Perceived fairness was the predictor, not reward size.
- **Finch:** energy comes from self-set goals. There's no punishment, but notifications can read as guilt (see `garden-meta.md`).

### Behavioural research
| Effect | Finding | Use here |
|---|---|---|
| **Endowed progress** | Car-wash cards: 10 stamps needed with 2 pre-stamped (34% completed) vs. 8 needed with none pre-stamped (19%). Same real effort ([Nunes & Drèze 2006, JCR](https://ideas.repec.org/a/oup/jconrs/v32y2006i4p504-512.html); the percentages are from [changingminds](https://www.changingminds.org/explanations/theories/endowed_progress.htm) `[unverified]`) | A starter gift framed as *progress* ("your first 2 levels are on us") beats an empty bank. Also prefill the first focus session's progress bar a little. |
| **Goal-gradient** | Coffee card: purchases sped up ~20% from the first stamp to the last. A 12-stamp card with 2 free stamps finished faster than a 10-stamp card ([Kivetz, Urminsky & Zheng 2006, JMR](https://business.columbia.edu/faculty/research/goal-gradient-hypothesis-resurrected-purchase-acceleration-illusionary-goal)) | Show the focus timer as progress toward a *specific* thing ("8 more min → enough to finish this level"), not as an abstract countdown. |
| **Temptation bundling** | Audiobooks available only at the gym raised gym visits. 61% later *paid* for gym-only access. The effect faded after a holiday break ([Milkman, Minson & Volpp 2014](https://pubmed.ncbi.nlm.nih.gov/25843979/)) | This game *is* a temptation bundle: the "want" (match-3) is locked to the "should" (focus). The fade after the break argues for a gentle **re-entry** gift after a gap, not a decay. |
| **Fresh-start effect** | People start goals more often after temporal landmarks: Mondays, new months, birthdays (Dai, Milkman & Riis 2014) `[memory]` | A "first focus of the day" bonus uses the daily landmark. Keep it small so it isn't a streak. |
| **Near-miss** | Already covered (Larche et al. 2017): the strongest urge to continue | Point it at focus: "3 moves short — a 5-min focus gets you there." |

### Verdict
- **One-time starter gift: yes.** It's endowed progress, it lets the first open be play rather than a timer, and it ends
  on a near-miss that hands off to the first focus session `[inference]`.
- **Unconditional daily allowance: no.** It breaks "focus = play", teaches login habits, and invites
  "come claim your gift" notifications (guilt territory). If it's small it doesn't matter, and if it's large it
  replaces focusing `[inference]`.
- **A conditional daily bonus: yes, but flat.** The first *completed* session of the day (day starts 6am, matching Finch Bridge)
  pays +10. Prefer a flat bonus to "double": doubling makes session 1 worth 2× session 2, which teaches "one and done".
  A flat +10 is a nudge to start without devaluing the second pomodoro `[inference]`. Missing a day loses nothing
  that was owned, so there's no loss frame, as long as the UI never says "you missed your bonus."
- **Re-entry gift after an absence:** one capped gift (e.g. +20) on return after ≥3 days, never scaled by days away
  (the same rule as `garden-meta.md`'s visitors gift). Temptation-bundling effects fade after breaks, so make coming back easy.

## 2. Which reward hooks fit an earn-by-focus economy

### Overjustification: who's at risk
- Deci, Koestner & Ryan's meta-analysis of 128 experiments: tangible rewards lower free-choice intrinsic motivation.
  **Performance-contingent** rewards are the worst, and **engagement- and completion-contingent** rewards also lower interest.
  Unexpected rewards and verbal praise don't undermine it ([PubMed 10589297](https://pubmed.ncbi.nlm.nih.gov/10589297/),
  [PDF](https://home.ubalt.edu/ntygmitc/642/Articles%20syllabus/Deci%20Koestner%20Ryan%20meta%20IM%20psy%20bull%2099.pdf);
  the "unexpected rewards don't undermine" and "boring tasks aren't hurt" findings are `[memory]`, check the tables).
- **What's at risk is the *work*, not the game.** The undermining applies to tasks people *already* find interesting.
  Focus work Molly avoids (admin, job search) has little intrinsic interest to crowd out, so rewards are mostly upside.
  Work she loves (making levels, learning) could feel like a chore you get paid for `[inference]`.
  → Make **"is this session's task fun anyway?" irrelevant to pay** and don't nag. Optionally, let her start a
  session as "free focus" that pays nothing, for things she does for joy (an escape hatch, cost: one toggle).
- **Unexpected > expected.** Surprise bonuses (not announced in advance) avoid the "I'm doing this *for* the reward" framing.
  This argues for making the completion bonus a *surprise reveal*, not a promised number `[inference from DKR]`.

### Hooks that fit
| Hook | Why it fits | Guardrail |
|---|---|---|
| **Completion roll at minute 25** (a sealed "starlight pouch": +5 / +10 / +20 / rare +40 moves, or a seed) | Variable ratio on the *wanted* behaviour (finishing). Completion-contingent, not performance-contingent | Moderate spread only (Kao, in `garden-meta.md`). Always ≥ +5, so never a dud. Hidden pity for the +40. |
| **Goal-tagged timer** ("finishing this session gives enough moves to finish *Level 12*") | Goal-gradient. The game's near-miss becomes the reason to focus | Only show it when true. Don't invent urgency. |
| **Near-miss → focus prompt** (paused board: "3 moves from victory") | Larche near-miss arousal, aimed at a 5-min micro-session instead of a paywall | Offer a 5-min preset, so the on-ramp is tiny and a 25-min pomodoro is never required |
| **Occasional surprise multiplier** (e.g. ~1 in 8 completed sessions: "the moon is full, ×1.5 this session") | Unexpected rewards don't undermine. Variable ratio | Reveal it at the *end* of the session, so she doesn't start focusing only on full-moon nights |
| **Long-session sparkle** (≥45 min unbroken: the garden's shimmer chance goes up, as `garden-meta.md` recommends) | Rewards depth without changing the move rate | Cosmetic only. Moves stay linear, so there's no incentive to skip breaks |

### Hooks that backfire
- **Performance-contingent pay** ("focus quality score", "+bonus if you didn't touch the phone"). This is the most undermining
  type in the DKR meta-analysis, and it's a judgement the app can't make fairly (Diefenbach: an unfair-feeling system kills motivation).
- **Streaks of any kind** ("5 days in a row ×2"). Loss aversion becomes guilt, and Diefenbach's most common harm was punishment
  during busy, productive days.
- **Daily caps on earning.** They make a productive day feel wasted and contradict "no cap on the bank".
  (The deep-research doc suggested a cap for *habits*; it doesn't apply to focus minutes.) `[inference]`
- **Expiring moves or mystery gifts that must be opened today.** That's decay under another name.
- **Wild variance** (a 1% jackpot of 500 moves). Kao: wider variance stops being preferred. It also makes base sessions feel worthless.
- **Notifications that mention the game** ("Bumbleina is waiting!"). Slate's Finch reviewer quit over exactly this.
  Notify only at session end ("all done! ✨ +25").

### Gaming the timer
- Paying per minute means a timer left running while scrolling still pays. The main player is the designer, so the
  real risk is self-deception under compulsion, not cheating `[inference]`.
- Cheap mitigation that reuses existing code: Finch Bridge already reads Android **usage stats**. Don't pay minutes where
  another *distraction-category* app (TV/Games/social) was in the foreground. Call them "drifted minutes"
  and show them neutrally ("22 focused · 3 drifted"). That's information, not punishment `[inference]`.
- Lock the board while a session runs (otherwise the timer pays for playtime). Make the completion roll require
  the full 25 min, so the "stop at minute 3" exploit only gets base pay.
- No phone-face-down requirement in v1. It's a Forest-style punishment surface. Revisit only if drifted minutes are common.

## 3. Numbers

**Assumptions** (all `[inference]`, check against bot data): levels have a ~20-move limit, a typical win uses ~15–17
moves, early levels pass ~90%, and mid-game levels ~60%. A level takes ~2–3 min to play.

**Cost per win** if failures burn the full limit and wins refund unused moves to the bank:
`cost ≈ moves_used_on_win + 20 × (1 − p) / p`
- p = 0.9 → 16 + 2 ≈ **18 moves/win**
- p = 0.6 → 16 + 13 ≈ **29 moves/win**
- p = 0.4 → 16 + 30 ≈ **46 moves/win**

**One pomodoro** = 25 base + 10 completion (average roll) ≈ **35 moves ≈ 1–2 wins ≈ 3–5 min of play.**
That roughly matches the pomodoro's 5-minute break: 25 work : 5 play, about 5:1. That feels fair, and fairness
is the thing Diefenbach found mattered `[inference]`. A plain 1 move/min with no completion bonus gives only ~0.9 wins
per pomodoro on mid-game levels, and Hard levels (p ≈ 0.4) would cost almost two full pomodoros for a win. That's
probably too stingy for the "slot machine" feel.

**Starter gift:** tutorial levels at p≈0.95 cost ~16 each. **60 moves** buys ~3 easy wins and then runs dry in the
middle of level 4. That's a deliberate near-miss handoff to the first focus session. The first-ever session pays
**double base** (a one-time onboarding bonus, Habitica's "guaranteed second-task drop" pattern), so the first
pomodoro visibly refills about 2 levels' worth.

**Tuning loop:**
1. Log per day: moves earned, moves spent, bank at end of day, sessions started/completed, drifted minutes.
2. **Bank keeps growing** (ends most days >150) → focus isn't the bottleneck any more. Make levels harder (lower p),
   not pay lower. Cutting pay feels unfair; harder levels feel like content `[inference]`.
3. **Bank often empty mid-level and sessions per day fall** → too stingy. Raise the completion bonus first (+10 → +15),
   then the refund rules, and touch the 1/min base last, since it's the readable promise.
4. **Many sessions stopped at exactly the bonus threshold, or lots of drifted minutes** → the roll is pulling harder than
   the work. Shrink its spread.
5. Use the editor's bot pass-rate (PRODUCT §8) to set p per level. The economy is set by level difficulty, not the exchange rate.

## Tensions & unknowns
- Charging per swap, with no free wins, is untested territory. If it feels mean even with refunds, the fallback
  is lives-like: wins are free and a *failed* attempt costs a flat 15 from the bank `[inference]`.
- Overjustification for work Molly enjoys is a real but unmeasured risk. The "free focus" toggle is the hedge.
- Forest coin rates, Royal Match starting balances and Habitica's drop cap are unverified.
  None of the numbers above depend on them.
- Whether the completion roll pays moves or seeds/mana is open. Moves keep the loop tight, and seeds feed the garden.
  A mix (mostly moves, an occasional rare seed) is probably best `[inference]`.

## Recommendations
1. **A starter gift of 60 moves, once** (~3 easy levels), framed as endowed progress. It runs out mid-level 4 with a "3 moves
   from victory — try a 5-min focus" prompt. The first-ever focus session pays **2× base**.
2. **No unconditional daily allowance.** Instead, the **first completed session of the day pays a flat +10** (day starts 6am),
   plus a **+20 re-entry gift** after ≥3 days away, never scaled by the length of the absence. The UI never mentions a missed bonus.
3. **Exchange rate: keep 1 move/focused minute, plus a completion roll at 25 min**: +5 (40%) / +10 (35%) / +20 (20%) /
   +40 (5%, hidden pity at 15 sessions). Expected value ≈ +11, so ~36 moves per pomodoro ≈ 1–2 wins ≈ the 5-min break.
4. **Refund unused level moves to the bank on a win.** Only swaps actually made are charged, which brings the economy closer
   to commercial "wins are free". If it still feels mean, switch to "a failed attempt costs 15, wins cost 0".
5. **Don't pay "drifted" minutes:** use usage stats (already in Finch Bridge) to exclude minutes with a distraction app in the
   foreground, and show them neutrally. Never score focus quality, and never add streaks, earning caps or expiry.
6. **Tune with level difficulty, not pay rate:** target end-of-day bank of 0–150 and mid-game pass rate p≈0.6 (~29 moves/win).
   If the bank balloons, make levels harder. If it starves, raise the completion bonus to +15 before touching the base rate.
