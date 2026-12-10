# Neglect consequences: should Bumbleina suffer when you don't focus?

> Research for pillar 4 ("Cheerful, never guilty"). Written 2026-12-09.
> Builds on `move-economy.md` (Diefenbach & Müssig on Habitica, why there are no streaks) and `garden-meta.md`
> (Finch notifications, the "growth pauses, never reverses" rule). Those findings aren't repeated here.
> Tags: `[unverified]` = I saw only a snippet or secondary source; `[memory]` = from prior knowledge, not checked
> this session; `[inference]` = my reasoning, not a finding.

## TL;DR
- **Loss framing works in the short term.** In a randomised trial, money that could be *lost* beat money that could be *gained*.
  The effect vanished when the stakes ended. Broken streaks measurably reduce persistence, and they do it most when
  players blame themselves and when the break is highlighted.
- **Every long-lived pet or cozy product softened its penalties over time.** Nintendogs never die. Neko Atsume, Finch and
  Pikmin Bloom don't punish absence. Duolingo's retention *gains* came from making streaks harder to lose.
- **Guilt about a specific action can drive repair. Shame about yourself drives avoidance.** A sad pet you "failed"
  slides from guilt into shame quickly. So does a dead one.
- **Recommendation:** keep "no harm", but let absence be *felt*, not punished. Add warm signals of absence, a reunion
  payoff, and positively framed wants. If stakes are wanted, make them opt-in and limited to a single session (the Forest
  model), never applied between sessions.

## 1. What the games actually do

| Game | Neglect consequence | Hard/soft | Notes / source |
|---|---|---|---|
| **Tamagotchi** | The pet dies; you restart with a new egg | Hard | Children's guilt over dead pets is well documented in journalism and essays ([Vice](https://vice.com/en/article/the-tamagotchi-cemetery), [Wellcome Collection](https://wellcomecollection.org/stories/digital-pets)). Academic source: Bloch & Lemish 1999, "Disposable Love", *New Media & Society* (not read `[unverified]`). |
| **Nintendogs** | Dog gets dirty or picks up fleas, whines, and eventually "runs away". It comes back when you return. It never dies or gets sick. | Soft, reversible | [TV Tropes](https://tvtropes.org/pmwiki/pmwiki.php/VideoGame/Nintendogs), [Kotaku: dogs found "alive" after 10 years](https://kotaku.com/abandoned-nintendogs-found-alive-after-almost-10-years-1798504527). Adults still write "the guilt is eating me alive" pieces about it ([Gfinity](https://www.gfinityesports.com/article/i-left-my-nintendogs-decades-ago-and-the-guilt-is-eating-me-alive)). |
| **Pou / My Talking Tom** | Needs bars (hunger, energy, hygiene) drain in real time; the pet looks sad, dirty or sick | Soft decay | I found no reliable source on whether either can die `[unverified]`. I believe neither does; they just sit at low stats `[memory]`. |
| **Neko Atsume** | The food bowl empties and cats stop visiting. Nothing else happens. | None (opportunity only) | "Doesn't penalise you for taking a break, or systematically shame you" ([TechRadar](https://www.techradar.com/how-to/gaming/neko-atsume-tips-and-tricks-1318716), [Daily Dot](https://dailydot.com/neko-atsume-cat-collecting-guide)) |
| **Finch** | The bird isn't harmed. You just earn no new energy. There's an app-open streak you can repair with Rainbow Stones, and a pause freezes it. | Soft (a streak, with repair and pause) | Help centre "Understanding Streaks" (search snippet only; the page returned 403 `[unverified]`) ([help.finchcare.com](https://help.finchcare.com/hc/en-us/articles/37780736136205-Understanding-Streaks)). "The bird doesn't suffer" ([Headway](https://makeheadway.com/blog/finch-app-review/), [Engadget](https://www.engadget.com/apps/this-self-care-virtual-pet-is-helping-me-get-my-act-together-160027169.html)). The guilt that does exist comes through "missed you" notifications ([Slate](https://slate.com/technology/2026/09/finch-app-self-care-wellness-review.html)). |
| **Habitica** | Missed dailies cost HP. At 0 HP you die: you lose all gold, one random piece of gear (buyable back with gold), a level and a stat point. | Hard | [Habitica wiki: Death](https://habitica.fandom.com/wiki/Death), [FAQ](https://habitica.fandom.com/wiki/FAQ). Backfire evidence is in `move-economy.md`. |
| **Duolingo** | The streak resets to 0. Streak Freezes (hold up to 2), a Weekend Amulet and repair soften it. Guilt-trip push notifications. | Medium | See §2. |
| **Forest** | The tree withers if you leave the app *during* a session. Nothing happens between sessions. | Hard, but limited to the session and chosen up front | [App Store](https://apps.apple.com/us/app/id866450515). Reviewers complain about losing trees to brief, legitimate exits (copying a Wi‑Fi password). |
| **Pikmin Bloom** | Nothing. You plant flowers when you walk; not walking just means no flowers. | None | `[memory]` |
| **Animal Crossing: NH** | Weeds, villagers asking to move out after weeks away, and a returning-player cleanup | Soft and comic, a chore on return | [Kotaku](https://kotaku.com/what-happens-when-you-abandon-your-animal-crossing-new-1844574997), [Destructoid](https://www.destructoid.com/animal-crossing-new-horizons-returning-player-neglected-island/). Cockroaches in the house and "bed head" are widely reported but `[unverified]` here. Someone wrote ["please don't take the weeds out"](https://killscreen.com/rip-animal-crossing-weeds): the mess is part of the charm of coming back. Nintendo's "hiatus" email was read as a guilt trip ([TheGamer](https://www.thegamer.com/nintendo-animal-crossing-new-horizons-hiatus-guilt-trip-email/)). |
| **Stardew Valley** | Unwatered crops don't grow, but they don't die mid-season. Crops die at season change. Unfed animals get unhappy and produce less. | Mild opportunity loss, with one hard edge (season change) | `[memory]`. Game time only advances while you play, so real-life absence costs nothing. |
| **The Sims** | Needs decay continuously and failing them escalates: a bad mood, then refusing actions, then (rarely) death | Hard in principle | `[memory]`. Again, decay only happens *while the game runs*, never across real-life absence. |

**Pattern `[inference]`:** a hard penalty for real-time absence survives only where the product is a toy for a short
season (Tamagotchi) or where the punishment *is* the brand (Habitica). Pet and cozy games meant for years have
penalties that are reversible, comic, or that only tick while you're playing (Sims, Stardew). In those games, needs
are a reason to *play*, not a debt that builds up while you're away.

## 2. Duolingo, the streaks case study
- Duolingo's own numbers: learners with a 7-day streak are **2.4× more likely** to return the next day
  ([Duolingo blog](https://blog.duolingo.com/duolingo-streak-research/)). That's correlational, since committed people both
  build streaks and return.
- Duolingo says loss aversion is the motivator once a streak grows, and that a broken streak is "quite demotivating"
  ([blog](https://blog.duolingo.com/how-duolingo-streak-builds-habit)). Duolingo has published no data on churn after a lost streak.
- **The measured wins all made streaks easier to keep:** letting learners hold 2 freezes (+0.38% DAU), the
  Weekend Amulet (+14% D7 retention), and separating the streak from the daily goal (+3.3% D14)
  ([improving the streak](https://blog.duolingo.com/improving-the-streak), [Lenny's](https://www.lennysnewsletter.com/i/104096876/the-streak-vector)).
- **Guilt notifications** ("You made Duo sad"): Duolingo says they work, and its head of product posted about "the passive
  aggressive reminder" succeeding ([Business Insider](https://businessinsider.nl/duolingo-is-mean-whiny-and-annoying-gen-z-loves-it/)).
  No independent data. They land because the owl is a *joke character* and people respond with memes `[inference]`. A
  princess you're meant to love and care for is not a joke character, so the same lines would read as real sadness.

## 3. Behavioural research
| Topic | Finding | Implication |
|---|---|---|
| **Loss vs gain framing** | Patel et al. 2016 (*Ann Intern Med*, RCT, n=281): only the **loss** arm ($42 given up front, $1.40 removed per missed day) beat control on days meeting the step goal (0.45 vs 0.30). Gain (0.35) and lottery (0.36) arms weren't significantly better. **No arm's effect lasted** after the incentive ended ([PubMed](https://pubmed.ncbi.nlm.nih.gov/26881417/)). | Losses bite harder, but they rent behaviour rather than building a habit. And this was real money. `[inference]` Pixels you can lose have a far weaker pull, while the guilt they cause is just as real. |
| **Broken streaks** | Silverman & Barasch 2023, *J Consumer Research* 49(6): breaking a streak reduces continuing the behaviour (about 66% vs 58% in one exercise-app study). The effect is **stronger when people blame themselves**, **stronger when the break is highlighted**, and **weaker when a repair is offered**. It happens even when the break wasn't their fault ([CU Boulder](https://www.colorado.edu/business/faculty-research/2023/04/19/or-track-how-broken-streaks-affect-consumer-decisions), [Psychology Today](https://www.psychologytoday.com/us/blog/ulterior-motives/202306/how-broken-streaks-sap-motivation), [INSEAD](https://knowledge.insead.edu/marketing/consumer-streaks-are-motivating-key-keeping-them-alive)). | Showing a "she missed you, you failed" state is exactly the "highlighted and self-blamed" condition. |
| **What-the-hell effect** | From dieting research: restrained eaters who "blow" a diet then eat *more* (Herman & Mack 1975; Herman & Polivy) `[memory]`. No direct study of it in streak apps; the app link is mostly blog commentary. | `[inference]` A visible "ruined" state invites "today's already lost". |
| **Abstinence-violation effect** | Marlatt & Gordon's relapse model: one lapse, put down to a personal failing ("I'm weak"), raises the risk of full relapse. Put down to the situation, it doesn't `[memory]`. | The same mechanism as Silverman's self-attribution result. Frame a missed day as circumstance, never as character. |
| **Guilt vs shame** | Tangney: guilt is about the *behaviour* and leads to repair. Shame is about the *self* and leads to withdrawal and avoidance ([PMC review](https://pmc.ncbi.nlm.nih.gov/articles/PMC4886498/)). Newer work says shame can motivate prosocial repair too, *if a repair path is clear* ([PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC6143989/)) `[unverified, abstract-level]`. | A consequence is only safe if there is an obvious, cheap, *immediate* repair. "Do one pomodoro and she's fine" is guilt territory. "She's been sad all week" is shame territory. |
| **Virtual-pet attachment** | The "Tamagotchi effect": real attachment, and real grief or guilt at neglect-death. The evidence is qualitative and journalistic ([Wellcome](https://wellcomecollection.org/stories/digital-pets)). I found no peer-reviewed study of Finch. | Attachment is the lever. It's also why harming the character hurts more than losing points. |
| **Autonomy (self-determination theory)** | Controlling, pressure-based motivation predicts worse persistence than autonomous motivation. Feeling pressured undermines intrinsic interest `[memory]`. | Fits Diefenbach: *perceived fairness* predicted harm. |

## 4. For whom
- **Who loss framing helps** `[inference from Patel + Duolingo]`: people who are already fairly consistent and have
  something big built up. A 200-day streak protects itself. These people would mostly focus anyway.
- **Who it hurts:** people with irregular days. That means illness, travel, crunch weeks (Diefenbach's "punished
  during productive periods"), and sometimes focusing somewhere the game can't see. It also hurts anyone prone to
  shame or self-criticism.
- **ADHD** `[inference; only vendor and indie blogs found, e.g. [Klarity](https://www.helloklarity.com/post/breaking-the-chain-why-streak-features-fail-adhd-users-and-how-to-design-better-alternatives), [dev.to](https://dev.to/nucleusos/why-streaks-make-adhd-worse-and-what-actually-helps-5147)]`:
  - Inconsistency is a core symptom, so any penalty keyed to *regularity* punishes the condition itself.
  - Commonly described traits are interest-driven attention, novelty-seeking and rejection sensitivity. That suggests
    ADHD players respond well to **novelty and anticipation** (what will she have found?) and badly to **accumulating
    debt** (look how sad she got). A sad character on reopening is a classic trigger for avoiding the app ("I can't
    face it"), which is the shame → withdrawal path.
  - Short, opt-in commitment devices that you choose in the moment (body doubling, Forest-style pledges) are widely
    used and liked by ADHD people `[unverified]`. That's because the stakes are chosen, short and immediate, not
    ambient.
- **Molly specifically:** she's the main player and her days are already tracked in the Habit Log. She can test any
  stakes on herself and check the effect on real focus minutes, instead of guessing.

## 5. The spectrum of options
Separate two axes:
- **Between sessions** (absence) vs **within a session** (abandoning a focus block you've started).
- **Wall-clock decay** vs decay that **only ticks while you play**.

| # | Option | Example | Compulsion | Backfire risk | Fit with pillar 4 |
|---|---|---|---|---|---|
| 0 | Nothing visible | Pikmin Bloom | Low | None | Yes |
| 1 | **Pause** (the current rule) | Stardew, the garden waits | Low | None | Yes |
| 2 | **Warm signals of absence, with a reunion payoff** | Finch's bird "will be back to share stories". Bumbleina kept a diary or found something while you were away, and the scene is one capped gift you get on return. | Medium. Curiosity pulls you back. | Low, if it isn't scaled by how long you were away | Yes |
| 3 | **Positive wants** (gain-framed needs) | She *wishes* for a starfruit tart, a nap in the moonflowers or a stargazing session. Granting one gives delight and a bonus. Unmet wants just wait. | Medium-high. Has the pull of a Sims need without debt. | Low | Yes |
| 4 | **Reversible cosmetic mess** | Animal Crossing weeds or bed head: a little clutter or dust in her room that one session clears, with a satisfying sweep | Medium | Low to medium. Fine as comedy, bad if it piles up. | Borderline. Cap it at "one session's worth". |
| 5 | **Mild sadness or loneliness** | "She missed you", a droopy pose, Duolingo-style pings | Medium-high in the short term | **High for a beloved character**: self-attributed and highlighted (Silverman), which is shame | No |
| 6 | **Opportunity expiry** | A time-limited wish or visitor that leaves if not granted in time | High | Medium: you're losing something you didn't have yet. It invites push notifications and FOMO. | Only if rare and never repeated daily. |
| 7 | **Streak with freeze or repair** | Duolingo, Finch | High for consistent users | Medium to high: what-the-hell effect and ADHD harm. Already rejected in `move-economy.md`. | No |
| 8 | **Decay of owned things** | Wilting plants, Pou's stat drain, Habitica HP | High at first | High (Diefenbach) | No |
| 9 | **Death or reset** | Tamagotchi, Habitica death | Highest at first | Highest: abandonment and grief | No |
| S | **Opt-in stakes within a session** | Forest: you pledge a bloom to *this* pomodoro, and it only opens if you finish. Losing it costs only the pledge, never the plant you own or Bumbleina. | High, and it's chosen | Low to medium. Needs a forgiving rule for brief, legitimate exits (Forest reviewers lost trees copying a Wi-Fi password). | Yes, as long as it's opt-in |

**Sims-style needs later** `[inference]`: make them *wants* (option 3), not *debts* (option 8). Either:
- needs drop only during **in-game time** (as in Sims and Stardew), so real-life absence never drains them, or
- needs reset to a happy **neutral baseline** each day and can only be raised above it.

Never let a meter sit in the red waiting for you.

## 6. Answering the designer's question
`[inference, weighing the evidence above]` Yes, *some* felt consequence would make the game more compelling. But the
evidence says the compelling part is **anticipation and attachment**, not **loss**:
- Loss framing gave Patel's trial its effect, and that effect disappeared when the stakes ended.
- Streak loss lowers persistence.
- The products with the longest-lived attachment (Nintendogs, Neko Atsume, Finch) all kept the pet unharmed.

The real pull is "what has she been up to, and what does she want?" Make those answers rich, cute and different
every time. Where real stakes help (pushing through a pomodoro), put them *inside* the session, where they're short,
chosen and fair.

Tension to resolve: PRODUCT §6 pays per minute and says "stopping early still pays". A pledge (option S) would be an
*extra* on top of per-minute pay, not a replacement, so the per-minute promise still holds.

## Recommendations
1. **Keep pillar 4's core, but reword it:** "Bumbleina is never harmed, sad at you, or in debt. Absence is *felt*
   through what she has to share, never through damage." This keeps the Habitica lesson and makes room for options 2–4.
2. **Build option 2 + 3 first:** a reunion scene (a diary entry or a found trinket, one capped gift, never scaled by
   days away) and a small set of positive *wants* that wait forever and pay a bonus when granted. This is the main source
   of pull and the seed for later Sims-style needs.
3. **If stakes are wanted, add an opt-in, in-session pledge (option S),** with a grace window for short exits. The
   stake is a bonus bloom or shimmer chance, never something already owned. Molly can toggle it and compare focus
   minutes in the Habit Log for 2–3 weeks.
4. **At most, allow option 4 (reversible comic mess)**, capped so one session clears it all and framed as comedy
   ("she tried to bake while you were gone…"). Don't show sad faces or "missed you" pushes (option 5). Don't build
   anything that accumulates.
5. **Write all absence copy to point at the situation, not the self** (abstinence-violation effect, Silverman's
   self-attribution result). Never show "days missed". Show totals that only go up.
6. **Future needs system:** needs decay only in game time, or have a daily neutral floor. They are wants to fulfil,
   never red meters that build up while you're away.

---
Not checked: Pou / Talking Tom death rules, Pikmin Bloom, Stardew and Sims details (all `[memory]`). Finch help page
(403). Full texts of Silverman & Barasch, Tangney and Bloch & Lemish. No peer-reviewed study of Finch was found.
