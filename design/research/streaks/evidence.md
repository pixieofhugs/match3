# Streaks and streak repair: what the evidence says

Research note, 2026-12-17. It covers a kind streak in Starshine Sigils that counts off-phone time (face-down breaks after a focus session), plus a way to repair a broken streak.

**How sure each claim is**
- `[V]` means I read it in the paper's own text: the full text, or the abstract plus results.
- `[S]` means I checked the bibliographic facts, but the findings come from abstracts or secondary write-ups.
- `[M]` means it comes from memory only and I did not re-check it this session. Check these before you quote them.

**Evidence strength:**
- **Strong** means several randomised studies or a large field RCT or meta-analysis that agree.
- **Moderate** means one good RCT, several lab studies, or field data that is only correlational.
- **Weak** means a single small study, qualitative work, company blog posts, or a conceptual paper.

---

## 1. Streaks

### Silverman & Barasch (2023) `[V]`, the main paper
Silverman, J., & Barasch, A. (2023). On or off track: How (broken) streaks affect consumer decisions. *Journal of Consumer Research*, 49(6), 1095–1117. https://doi.org/10.1093/jcr/ucac029. The data and preregistrations are at https://osf.io/kpjh9/.

The paper has seven main studies plus several supplementary ones. Studies 4–7 were preregistered, and every experiment had between 400 and 800 participants (MTurk).

- **Pilot (N=100):**
  - 59% had "gone out of their way" to keep a streak alive.
  - 27% had changed what they did offline to protect a logged streak.
  - They said they liked having their streaks highlighted (M=5.10/7) and did not feel bothered by it.
  - This is self-report only.
- **Study 1, field (N=980 employees on a 30-day 7,000-step challenge):**
  - People were more likely to hit the goal on days that would extend an intact streak than on days after a broken one.
  - The effect held after controlling for each person's overall hit rate.
  - The break term was larger than the intact term (b=−1.01 vs +0.25).
  - The data is correlational.
- **Study 2, exercise (N=601):** People saw an "X" in their log because of a fake glitch, even though they had done the exercise. Afterwards, 57.9% chose another strength exercise, against 66.2% of people whose streak was intact (OR=1.43).
- **Study 3, language (N=602):** 78.3% continued after an intact streak against 53.3% after a broken one. The effect needed the log to be visible: with no log, streaks did not matter.
- **Study 4 (N=601):** The mechanism is that people take on "keep the streak" as a goal of its own.
  - With no log, behaviour fell between the intact and broken groups.
  - So an intact streak lifts behaviour and a broken one lowers it, compared with showing no streak at all.
- **Study 6, self-blame (N=802):** The share who continued the target behaviour was:
  - 53.2% with an intact streak
  - 42.0% when the break came from an outside cause (a "quota" message)
  - 28.9% when the break was the participant's own fault
  - So self-blame roughly doubles the harm of a break.
  - 43% were willing to watch an ad to repair the streak (48% after an outside break, 39% after a self-caused one), and 45% would watch one to keep a streak going.
- **Study 7, repair (N=601):**
  - Continuation was 93.1% with an intact streak, 68.7% with a broken one, and **85.2% when the streak was broken but repairable** (they could fill in the miss by doing the behaviour again).
  - Repair recovered most of the drop but not all of it. The authors guess that a repaired streak feels less "authentic".
- **Streak length (supplementary S3a N=596, S3b N=507):** 3 vs 6 and 4 vs 20 in a row made no difference (p>.40). The streak goal seems to be on or off, not stronger for longer streaks. Nobody tested streaks of 100 or more.
- **The authors' own advice:**
  - Have the company take some of the blame for a break.
  - Offer a way to "fill in the miss".
  - Re-engage people whose streak broke.

**Strength: moderate–strong** for "a visible broken streak lowers next behaviour, self-blame makes it worse, and repair softens it." The caveats:
- The behaviours were short tasks within one session, not across days.
- The only cross-day data (the field study) is correlational.

### Other streak work
- **Weathers, D. (2023).** *Journal of the Academy of Marketing Science*. https://doi.org/10.1007/s11747-023-00944-4. `[S]`, from a Clemson news summary.
  - This is a conceptual paper. It defines a streak as fixed rules, credit to yourself, no gaps, and a count.
  - It separates streaks from habits: missing a habit costs little, but missing a streak ends it.
  - It notes that some people find streaks controlling, and that breaks discourage some people while motivating others.
  - **Weak** as evidence, but useful framing.
- **Curran, F., Larade, ..., Ozakinci, G., ..., Dombrowski, S. U. (2024).** "Look, over there! A streaker!" *Health Psychology and Behavioral Medicine*. Stirling, open access. https://dspace.stir.ac.uk/handle/1893/36418 `[S]`
  - This is qualitative interview research with N=21 run-streakers, whose streaks ran from 100 to more than 4,500 days.
  - It found automaticity, identity, self-regulation and social support.
  - **Many ran through injuries without recovering**, which is the streak's rigidity doing harm.
  - **Weak** (qualitative, self-selected), but it is the clearest peer-reviewed record of the downsides.
- **Yancey, K. P., & Settles, B. (2020).** A sleeping, recovering bandit algorithm for optimizing recurring notifications. *KDD '20*. https://doi.org/10.1145/3394486.3403351. PDF: https://research.duolingo.com/papers/yancey.kdd20.pdf `[S]`
  - This is about picking reminder wording, not streaks themselves.
  - The key idea is that a template's effect **wears off when it is repeated and recovers after a rest**.
  - The released dataset covers about 200M practice reminders over 35 days.
  - Relevance: rotate reminder wording and do not send the same one every day.
  - **Moderate** for that narrow claim.
- **Duolingo Streak Freeze:** `[S]`, company blog posts only.
  - Duolingo says allowing a second freeze raised daily active users by about 0.38%.
  - It says users with a 7-day streak are 2.4× as likely to return the next day.
  - It says it cut the lesson-goal requirement down to "one lesson keeps the streak".
  - None of this is peer-reviewed, and I found no published Duolingo paper on freezes.
  - **Weak** as science; at best directional.
- **Gubler, Larkin & Pierce (2016).** "The dirty laundry of employee award programs: Evidence from the field." *Management Science*. `[M]`, citation not checked; it is described inside Sharif & Shu 2021 `[V]`.
  - An attendance award, which works like a streak, **made previously punctual workers later once they had lost it for the period**.
  - **Moderate** (a single field study): a streak that can be lost can backfire after the loss.

## 2. After a lapse: "what-the-hell", relapse, and slack

- **What-the-hell / counter-regulation:** Herman, C. P., & Mack, D. (1975), *Journal of Personality*, 43, 647–660, and Polivy, J., & Herman, C. P. (1985), "Dieting and binging," *American Psychologist*, 40, 193–201. `[M]`
  - Dieters who believed they had already broken their diet then ate **more**.
  - Cochran, W., & Tesser, A. (1996), "The 'what the hell' effect," in Martin & Tesser (Eds.), *Striving and Feeling* (pp. 99–120), Erlbaum. `[M]` They showed the effect is stronger when a goal is framed as all-or-nothing (avoid failure) than as gradual progress. Silverman & Barasch cite this as why repair works.
  - **Moderate.** It is a classic effect, but the samples were small and some later replications of dieter counter-regulation are mixed.
- **Soman, D., & Cheema, A. (2004).** When goals are counterproductive: The effects of violation of a behavioral goal on subsequent performance. *JCR*, 31(1), 52–62. `[S]`
  - Two experiments showed that once a goal has been violated, later performance gets worse than with no goal at all.
  - The effect is worst for all-or-nothing goals.
  - **Moderate.**
- **Abstinence violation effect (lapse → relapse):** Marlatt, G. A., & Gordon, J. R. (1985), *Relapse Prevention*, Guilford, and Curry, S., Marlatt, G. A., & Gordon, J. R. (1987), *Journal of Consulting and Clinical Psychology*, 55(2), 145–149. `[M]`
  - A lapse becomes a relapse when people blame it on something internal, stable and global ("I'm just weak").
  - Treating it as specific and fixable ("today was unusual") protects against relapse.
  - **Moderate–strong.** It is core relapse-prevention theory and lines up with Silverman & Barasch's Study 6.
- **Emergency reserves:**
  - **Sharif, M. A., & Shu, S. B. (2017).** The benefits of emergency reserves: Greater preference and persistence for goals that have slack with a cost. *Journal of Marketing Research*, 54(3), 495–509. `[S]`
    - People prefer goals that come with a few emergency skips that cost a little to use, and they do better with them than with easy goals or hard goals.
    - The small cost keeps the skips scarce, so the goal stays challenging.
  - **Sharif & Shu (2021).** Nudging persistence after failure through emergency reserves. *Organizational Behavior and Human Decision Processes*, 163, 17–29. `[V]`. It has one field study and four lab studies.
    - **Field study (N=273 who finished the baseline; 28 dropped):**
      - The goal was the step goal on 7 of 7 days, with 2 emergency skips per week (Reserve-Weekly) or 8 per month (Reserve-Monthly).
      - These were compared with Hard (7 of 7) and Easy (5 of 7).
      - People with reserves hit the goal up to 40% more days per week (4.00 vs 2.83 Hard, 3.11 Easy).
      - The chance of succeeding the day **after a miss** was 0.55 Reserve-Weekly, 0.48 Reserve-Monthly, 0.37 Hard and 0.44 Easy.
      - **The benefit only appeared when people actually applied a reserve to the miss.** Having reserves they did not use helped no more than the plain goals did.
    - **Mechanism:** a used reserve still **looks like progress** on the chart, which keeps people committed.
  - **Strength: moderate–strong** (a field RCT plus preregistered lab studies). Duolingo cites this work for its Freeze.
- **Flexible vs rigid routines:** Beshears, J., Lee, H. N., Milkman, K. L., Mislavsky, R., & Wisdom, J. (2021). Creating exercise habits using incentives: The trade-off between flexibility and routinization. *Management Science*, 67(7), 4139–4171. https://doi.org/10.1287/mnsc.2020.3706 `[S]`
  - N=2,508 in a field RCT.
  - People paid to exercise at **any** time each day made more gym visits than people paid only within a fixed 2-hour window they had chosen.
  - The fixed-time group's attendance dropped further after the incentives ended.
  - **Strong.** Flexibility beat rigidity, with no habit benefit from the fixed window.
- **Coming back after a miss (megastudy):** Milkman, K. L., et al. (2021). Megastudies improve the impact of applied behavioural science. *Nature*, 600, 478–483. `[S]`, abstract read.
  - N=61,293 24 Hour Fitness members and 54 interventions.
  - **The top-performing intervention gave micro-rewards for returning to the gym after a missed workout.**
  - The effective interventions raised weekly visits by 9–27%.
  - Secondary reports say a "don't miss twice in a row" message also helped `[S]`.
  - **Strong** (a huge RCT), though it measured only the 4-week intervention period.

## 3. Fresh start effect

- **Dai, H., Milkman, K. L., & Riis, J. (2014).** The fresh start effect: Temporal landmarks motivate aspirational behavior. *Management Science*, 60(10), 2563–2582. https://doi.org/10.1287/mnsc.2014.1901 `[S]`
  - Three archival field studies: Google searches for "diet", gym visits at a university, and stickK commitment contracts.
  - All three rise after landmarks: a new week, month, year or semester, birthdays and holidays.
  - **Moderate.** The data is correlational, but later field experiments that framed dates as fresh starts support it `[M]` (Beshears, Dai, Milkman & Benartzi 2021, *OBHDP*, on retirement savings).
- **The dark side:** Koo, M., Dai, H., Mai, K. M., & Song, C. E. (2020). Anticipated temporal landmarks undermine motivation for continued goal pursuit. *OBHDP*, 161, 142–157. https://doi.org/10.1016/j.obhdp.2020.06.002 `[S]`
  - When a fresh start is coming up, people slack on a goal they are **already** pursuing ("I'll restart Monday").
  - Reminding them of the routine things they already do for the goal reduces this.
  - **Moderate.**
- **What this means for restarts:**
  - A broken streak can be framed as a new chapter. "Day 1 of a new run" is better than "0".
  - The new chapter should begin **right away**, not at the next Monday or the 1st of the month.
  - Do not advertise upcoming reset dates to someone whose streak is still alive.

## 4. Habit formation

- **Lally, P., van Jaarsveld, C. H. M., Potts, H. W. W., & Wardle, J. (2010).** How are habits formed: Modelling habit formation in the real world. *European Journal of Social Psychology*, 40, 998–1009. https://doi.org/10.1002/ejsp.674 `[S]` for the design and the 66-day median; `[M]` for the quote.
  - 96 participants did one behaviour a day, tied to a daily cue, for 84 days.
  - Automaticity rose along a curve that flattened over time.
  - The median time to plateau was 66 days, with a range of 18 to an extrapolated 254.
  - The abstract says, as I remember it: "**Missing one opportunity to perform the behaviour did not materially affect the habit formation process.**"
  - **Moderate** (small N, and only about half the participants fitted the model well `[M]`).
- **Buyalskaya, A., Ho, H., Milkman, K. L., Li, X., Duckworth, A. L., & Camerer, C. (2023).** What can machine learning teach us about habit formation? Evidence from exercise and hygiene. *PNAS*, 120(17), e2216115120. `[S]`
  - More than 12M gym check-ins and more than 40M hospital hand-washing events.
  - Gym habits take **months** to form and hand-washing takes **weeks**.
  - **Days since the last visit** was a key predictor for about 76% of gym-goers.
  - Time of day mattered less than expected, and more predictable gym-goers responded less to nudges.
  - **Strong** (huge data), although it is observational.
- **Consistency vs frequency:** `[M]`
  - Habit theory (Wood & Neal 2007, *Psychological Review*; Gardner, Lally & Wardle 2012, *British Journal of General Practice*) holds that repeating a behaviour **in a stable context, after the same cue**, is what builds automaticity, not an unbroken chain.
  - Lally's result and Beshears 2021 both say occasional gaps and flexible timing do not hurt.
  - Buyalskaya says **long** gaps do hurt.
- **Does a consecutive-day count help or hurt automaticity?**
  - No study tests this directly.
  - The indirect evidence says the count helps **motivation** (Silverman & Barasch) but is not needed for **habit** (Lally).
  - Its all-or-nothing reset adds the risk of a what-the-hell collapse (§2) that habit formation itself does not have.
  - Weathers (2023) draws the same contrast.
  - **This is unsettled.** See the open questions.

## 5. Goal gradient and endowed progress

- **Kivetz, R., Urminsky, O., & Zheng, Y. (2006).** The goal-gradient hypothesis resurrected. *Journal of Marketing Research*, 43(1), 39–58. `[M]`
  - People bought coffee more often as a loyalty card got closer to the free reward. Web raters did the same.
  - Effort **dropped back after the reward was earned**, which the authors call "post-reward resetting".
  - **Strong** (field and lab, replicated).
- **Nunes, J. C., & Drèze, X. (2006).** The endowed progress effect. *JCR*, 32(4), 504–512. `[M]`
  - Car-wash cards needing 8 stamps were handed out either blank or as a 10-stamp card with 2 already filled in.
  - About 34% completed the pre-stamped card against about 19% for the blank one (roughly 300 cards).
  - **Moderate** (one field study plus lab work).
- **Relevance:**
  - Show **the next milestone** and how close it is, not just the total.
  - Expect a drop after each milestone, so put the next goal in view straight away.
  - A repair that **keeps the past days and counts them** gives the endowed-progress feeling. Sharif & Shu's mechanism (a used reserve still shows as progress) is the same idea.
  - A new streak can start pre-filled, for example counting the break that triggered it as day 1.

## 6. Loss vs gain framing

- **Patel, M. S., Asch, D. A., Rosin, R., et al. (2016).** Framing financial incentives to increase physical activity among overweight and obese adults: A randomized, controlled trial. *Annals of Internal Medicine*, 164(6), 385–394. PubMed 26881417. `[S]`
  - N=281 over 13 weeks, with a 7,000-step goal.
  - The share of days the goal was met:
    - 0.30 for the control group
    - 0.35 for the gain frame
    - 0.36 for the lottery
    - **0.45 for the loss frame** (money given up front and taken back on missed days)
  - Only the loss frame was significant.
  - **No group kept the gain after the incentive ended.**
  - **Moderate.**
- **BE FIT: Patel, M. S., Benjamin, E. J., Volpp, K. G., et al. (2017).** *JAMA Internal Medicine*, 177(11), 1586–1593. `[S]`
  - N=200 adults in 94 families from the Framingham study, 12 weeks plus 12 weeks of follow-up.
  - Points were given up front and 10 were lost per missed day.
  - **Each member had 5 "lifelines" for days they were sick or could not be active.**
  - Daily steps rose by about 1,700 compared with control.
  - **Moderate.** Even the leading loss-framed design built in repair days.
- **Halpern, S. D., et al. (2015).** Randomized trial of four financial-incentive programs for smoking cessation. *New England Journal of Medicine*, 372, 2108–2117. https://doi.org/10.1056/NEJMoa1414293 `[S]`
  - N=2,538.
  - **90% accepted reward-based programs, but only 13.7% accepted deposit-based (loss) programs.**
  - Under intention-to-treat, rewards won (15.7% vs 10.2% abstinent).
  - Among those who accepted, deposits worked better.
  - **Strong.** Loss framing works on the people who sign up but pushes most people away.
- **Anxiety and dropout from loss-framed streaks:**
  - **I found no RCT that measures anxiety caused by streak loss-framing.**
  - The best indirect evidence is:
    - the low uptake in Halpern
    - the effects fading after incentives end (Patel 2016)
    - the 59% who "go out of their way" for streaks and the 27% who change offline behaviour for them (Silverman & Barasch pilot)
    - the injured run-streakers (Curran 2024)
    - the attendance-award backfire (Gubler 2016)
  - **Weak and indirect.** The worry is reasonable, but it has not been measured.

## 7. Ethics and wellbeing

- **Snapstreaks: van Essen, E., & Van Ouytsel, J. (2023).** Snapchat streaks: How are these forms of gamified interactions associated with problematic smartphone use and fear of missing out among early adolescents? *Telematics and Informatics Reports*, 11, 100087. `[S]`, abstract only.
  - N=2,483 Belgian early adolescents, mean age 13.5.
  - Girls kept streaks more and for longer.
  - Fear of missing out, problematic phone use and low social-media self-control were linked with streaking, but **only weakly**.
  - The study is cross-sectional.
  - **Weak–moderate.** Note that this is a **social** streak where breaking it lets a friend down, which is different from a solo, kind streak.
- **Bits of Freedom (2026, NGO report, not peer-reviewed):** `[S]`
  - 86% of the young people surveyed keep Snapstreaks.
  - 51% would feel bad if the other person broke one.
  - Most said streaks did not change their screen time, but some felt pressure and used the app more than they wanted.
  - **Weak.**
- **Dark game patterns: Zagal, J. P., Björk, S., & Lewis, C. (2013).** Dark patterns in the design of games. *Proceedings of Foundations of Digital Games* (FDG 2013), 39–46. `[S]`
  - It names **"playing by appointment"**, a time-based dark pattern in which the game dictates when you must come back.
  - A daily streak is the standard example.
  - Deterding, Stenros & Montola (DiGRA 2020) criticise the "dark pattern" framing and say intent and the player's consent matter.
  - **Weak.** These are conceptual taxonomies.
- **Attention-capture designs and digital wellbeing tools:** `[M]`
  - Monge Roffarello, A., & De Russis, L. (2023), "Towards understanding the dark patterns that steal our attention," *CHI EA* and CHI 2023 work on "attention capture damaging patterns", lists features that pull you back and override your intentions. Reminders sent to recapture you are on that list.
  - Lyngs, U., et al. (2019), "Self-control in cyberspace," *CHI '19*, reviews 367 digital self-control tools. It finds most tools block or track, and few support the person's own goals.
  - **Weak–moderate.**
- **Rewards and autonomy (self-determination theory):** `[M]`
  - **Deci, Koestner & Ryan (1999)**, *Psychological Bulletin*, 125, 627–668, a meta-analysis of 128 studies:
    - **Expected rewards that depend on doing the task undermine intrinsic motivation.**
    - Unexpected rewards and informational positive feedback do not undermine it.
    - **Strong.**
  - Ryan, Rigby & Przybylski (2006), *Motivation and Emotion*, 30, 347–363: games satisfy needs for autonomy, competence and relatedness, and enjoyment follows from that. **Moderate.**
  - Hanus & Fox (2015), *Computers & Education*, 80, 152–161: in a class of about 80 students, badges and leaderboards **lowered** intrinsic motivation and satisfaction over a semester. **Weak–moderate.**
- **The behaviour being rewarded is good for her:** `[M]`
  - Albulescu, P., et al. (2022), "Give me a break!", *PLoS ONE*, is a meta-analysis of about 22 studies. Micro-breaks raise vigour and lower fatigue. **Moderate.**
  - Dwyer, Kushlev & Dunn (2018), *Journal of Experimental Social Psychology*, about 300 participants: having phones out at a meal lowered enjoyment. **Moderate.**
  - Ward et al. (2017) on "brain drain" (the mere presence of a phone hurts thinking) is **contested**: replications failed. Do not cite it.

**What makes a streak healthier,** taken from the sections above:
- It is solo, not social.
- It forgives misses through built-in slack.
- It rewards the healthy act (the off-phone break), not time on the app.
- It never uses loss-framed or guilt-framed messages.
- It makes no demands on when you come back.
- The player can turn it off.
- It rewards coming back after a miss.

## 8. Variable vs fixed rewards for milestones

- **Shen, L., Fishbach, A., & Hsee, C. K. (2015).** The motivating-uncertainty effect: Uncertainty increases resource investment in the process of reward pursuit. *JCR*, 41(5), 1301–1315. https://doi.org/10.1086/679418 `[S]`
  - Four experiments, in the lab and the field.
  - People worked harder for an uncertain reward ($1 or $2) than for a certain $2.
  - The proposed reason is the excitement of finding out.
  - **Moderate.**
- **Shen, L., Hsee, C. K., & Talloen, J. H. (2019).** The fun and function of uncertainty: Uncertain incentives reinforce repetition decisions. *JCR*, 46(1), 69–81. `[S]`, from secondary coverage.
  - Uncertain incentives made people **less** likely to start a task but **more** likely to repeat it once they had started.
  - **Moderate.**
- **Deci et al. (1999), §7:** **unexpected** rewards do not undermine intrinsic motivation, but expected contingent ones do.
- **Risk:** variable-ratio rewards are the slot-machine schedule. `[M]` Zendle & Cairns (2018), *PLoS ONE*, N≈7,400: loot-box spending is linked to problem gambling. **Moderate**, correlational.
  - So use variable rewards **only for surprise and delight**, and never for anything bought or gated behind the streak.
  - This matters more given the game's purpose of reducing compulsive phone use.
- **No study compares fixed and variable streak-milestone rewards directly.**

---

## Design rules the evidence supports

1. **Count the off-phone break, not time on the screen.** The streak should reward the healthy act. A streak goal is on or off and does not grow with length (Silverman & Barasch 2023, S3a/b), so a long count adds nothing that needs more phone time. This also avoids "playing by appointment" (Zagal et al. 2013).
2. **Build slack in from day one.** Give a few "rest stars" per week, about 2 of 7 or a monthly pool, and **apply them automatically to misses** so they show as progress on the chart. The benefit came only when a reserve was actually applied (Sharif & Shu 2021, field RCT N=273; Sharif & Shu 2017). BE FIT's 5 lifelines are the same idea (Patel 2017).
3. **Offer repair by doing the behaviour, not by paying.** Let a miss be filled in by taking an extra break soon after, as in Silverman & Barasch Study 7, where repair recovered most of the drop (85% vs 69%). Do not use ads or premium currency to repair, because that turns a wellbeing feature into a shop.
4. **Never blame the player for a break.** Self-blamed breaks did the most damage (29% vs 42% continued; Silverman & Barasch Study 6). Internal, global blame is what turns a lapse into a relapse (Marlatt & Gordon 1985). Copy should share responsibility or treat the gap as life ("Bumbleina kept your lantern warm"), never "You broke your streak."
5. **Avoid all-or-nothing resets.** Keep a lifetime total of breaks or a "garden" that never shrinks, alongside the current run, so a miss never wipes out progress. All-or-nothing goals cause the what-the-hell collapse (Cochran & Tesser 1996; Soman & Cheema 2004; Gubler et al. 2016).
6. **Reward coming back more than not missing.** In the 61k-person megastudy, the best intervention was micro-rewards for returning after a missed workout (Milkman et al. 2021). Make the day after a miss the warmest day.
7. **Restart right away as a fresh chapter.** Frame the first break after a gap as "Day 1 of a new run" with a landmark, such as a new lantern colour (Dai, Milkman & Riis 2014). Do not wait for the next Monday and do not advertise upcoming reset dates, because upcoming landmarks make people slack now (Koo et al. 2020).
8. **Allow flexible timing.** Any break at any time of day counts. Flexible incentives beat fixed time windows and built habits at least as well (Beshears et al. 2021, N=2,508). Occasional misses do not hurt habit formation (Lally et al. 2010).
9. **Make the next milestone the visible goal, and start new runs with some progress already filled in.** Effort rises near a goal and drops after a reward (Kivetz et al. 2006); pre-filled progress raises completion (Nunes & Drèze 2006).
10. **Use gain framing only.** Loss framing works on volunteers but 86% of people refused it (Halpern 2015). Its effects faded once incentives ended (Patel 2016). No study clears it of causing anxiety, and it does not fit the "kind, never guilt" tone.
11. **Make surprises unexpected, and never variable for anything that matters.** Unexpected rewards do not undermine intrinsic motivation, but expected contingent ones do (Deci et al. 1999). Uncertainty raises repetition (Shen et al. 2015), but slot-machine schedules are the opposite of this game's purpose (Zendle & Cairns 2018).
12. **Keep the streak solo, give the player a way to hide it, and rotate the reminder wording.** Social streak pressure is where the anxiety data comes from (van Essen & Van Ouytsel 2023). Reminder effects wear off when the same template repeats (Yancey & Settles 2020). Pull messages count as attention capture (Monge Roffarello & De Russis 2023).

## Open questions the evidence doesn't settle

- **Does a consecutive-day count help or hurt automaticity in the long run?** The evidence points both ways: streaks raise motivation, habits don't need unbroken runs, and long gaps hurt. No RCT compares a streak, a count with slack, and no count on long-term habit strength.
- **How do very long streaks behave?** No one has tested streaks of 100 days or more. Do they become a source of anxiety, a source of pride, or something people get tired of?
- **Is a repaired streak "worth less"?** In Silverman & Barasch, repair did not close the gap fully. Would self-repair by doing the behaviour score better than repair by spending a freeze? Untested.
- **How many reserves, and with what cost?** Sharif & Shu tested 2 a week and 8 a month. The 2017 paper argues for a small cost, but what counts as a small cost in a game without nudging people toward spending?
- **Do streak mechanics raise anxiety or dropout in adults using a solo wellbeing app?** There are no direct measures. The Snapstreak data is from teens, social, cross-sectional and weak.
- **Do streaks about an offline behaviour work differently?** Every study here logged a behaviour done in, or tracked by, the app. A streak for putting the phone down is untested.
- **Does the effect last after the streak?** Loss and gain incentives both faded once they ended (Patel 2016). Whether a streak's motivation survives switching the streak off, which a "for me" mode might want, is unknown.
- **Duolingo's freeze numbers** (+0.38% daily active users, 21% less churn) are not peer-reviewed. Treat them as anecdotes.

### Not checked in this session
- I did not open the full texts of: Kivetz 2006, Nunes & Drèze 2006, Deci 1999, Lally 2010 (including the exact quote), Polivy & Herman, Cochran & Tesser, Marlatt & Gordon, Gubler 2016, Hanus & Fox, Albulescu 2022, Zendle & Cairns, or Monge Roffarello. All of these are marked `[M]`.
- For Silverman & Barasch and Sharif & Shu (2021) I read the accepted-manuscript text.
