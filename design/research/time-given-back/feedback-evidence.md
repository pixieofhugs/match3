# Does showing phone-use data help people use the phone less? Evidence for #1657 "time given back"

Researched 2026-12-17. Tags:
- **[verified]**: I checked it this session against the paper's text or abstract.
- **[search-summary]**: it comes from abstracts or secondary pages that came up in search.
- **[memory]**: I recall it but did not re-check it. Confirm before quoting.

Strength ratings:
- **strong**: a meta-analysis, or a large randomised trial.
- **moderate**: a smaller randomised trial or a solid field study.
- **weak**: a small study, one with no control group, qualitative work, or a preprint.

## Bottom line

On its own, seeing your usage numbers does little or nothing to change use. Feedback helps when it is tied to a goal the person picked, and when it targets the use they themselves see as wasted. Effects are small to medium while the tool is running. They mostly fade once it stops, unless something builds a habit. Feedback that turns attention onto the self ("you are bad at this") can make performance worse.

## 1. Dashboards and self-monitoring alone

| Study | Design, n | Finding | Strength |
|---|---|---|---|
| Loid, Täht & Rozgonjuk 2020, *Computers in Human Behavior* 102:22–30, doi:10.1016/j.chb.2019.08.007 | Two-month experiment. A tracking app plus pop-up overuse notifications, three groups. | **Null.** Notifications did not reduce screen time, phone-checking frequency, or self-reported problematic use. [search-summary] | moderate |
| Zimmermann 2021, *J. Assoc. for Consumer Research*, doi:10.1086/714365 | Study 1: longitudinal field study, N=242. Study 2: online experiment, N=139. | Tracking made people more aware of their use but did not lead them to use the phone less. 48% said tracking had not changed their behaviour. People **prefer** tracking over blocking or nudges, even though they rate it as less effective. [search-summary] | moderate |
| Zimmermann & Sobolev (2021 conference paper; 2022/23 field experiment) | Randomised: tracking-only vs greyscale vs time limits | Tracking-only (the control group) did not reduce use. Greyscale did. [search-summary] | moderate |
| Monge Roffarello & De Russis 2019, CHI "The Race Towards Digital Wellbeing", doi:10.1145/3290605.3300616 | Review of 42 apps and 1,128 user reviews, plus a 3-week in-the-wild study, n=38 | Digital wellbeing apps are mostly self-monitoring, and that is "not sufficient" to change behaviour. [search-summary] | weak–moderate |
| Monge Roffarello & De Russis 2023, *ACM TOCHI* 30(4), doi:10.1145/3571810 | Systematic review and meta-analysis. 9 studies, 255 participants, baseline vs intervention. | Pooled Hedges' g = 0.47 (95% CI 0.27–0.68) on time spent: small to medium. Studies lasted 22.6 days on average. Studies with a withdrawal phase show use returning to near baseline once the tool is removed. Only self-perceived control persisted. The authors argue self-monitoring alone is not enough. [verified] | moderate (small pooled n, short studies, mostly mixed tools rather than feedback alone) |
| Lyngs et al. 2019, CHI "Self-Control in Cyberspace", doi:10.1145/3290605.3300361 | Review of 367 tools | Most tools rely on self-monitoring and blocking. Self-monitoring maps to only part of the dual-systems model. [memory] | weak (descriptive review) |
| Okeke et al. 2018, MobileHCI "Good Vibrations", doi:10.1145/3229434.3229463 | Randomised, n=50, 3 weeks (baseline, intervention, withdrawal) | Vibration once over a self-set Facebook limit: more than 20% less time, but no change in how often the app was opened. Use went back to baseline in the withdrawal week. [search-summary] | weak–moderate |

**Verdict:** feedback alone gives a near-zero effect (moderate evidence). The small to medium effects come from tools that combine feedback with a goal, friction, or a limit. They last only while the tool is active.

## 2. Self-monitoring with a self-set goal

- **Harkin et al. 2016**, *Psychological Bulletin* 142(2):198–229, doi:10.1037/bul0000025. Meta-analysis of 138 randomised studies, N=19,951 (health goals, not phones). [verified]
  - Interventions that prompted progress monitoring improved goal attainment: d+ = 0.40 (95% CI 0.32–0.48).
  - How often people monitored mediated the effect.
  - Effects were larger when progress was **physically recorded** or **reported publicly**.
  - Strength: **strong** for the general principle. Note that it is monitoring *progress toward a goal*, not raw stats.
- **Hiniker et al. 2016**, CHI "MyTime", doi:10.1145/2858036.2858403. Deployment with n=23 over 2 weeks, no control group. [verified from the paper]
  - Users set their own goals per app.
  - Time on apps users themselves rated "poor use of time" fell **21%**. Apps rated "good use" did not change.
  - 79% of survey respondents wanted to cut back in some way. 21% wanted a change that did not mean cutting back.
  - Strength: **weak**. But it is the closest analogue to user-chosen "wander apps".
- **Lyngs et al. 2020**, CHI "I Just Want to Hack Myself…", doi:10.1145/3313831.3376672. Randomised, n=58 students, 6 weeks. [search-summary]
  - Goal reminders on Facebook cut scrolling, number of visits, visit length and time on site.
  - Participants often found the reminders **annoying**.
  - Strength: moderate.
- **Allcott, Gentzkow & Song 2022**, *AER* 112(7):2424–63, doi:10.1257/aer.20210867. Randomised trial, n>2,000 (US Android users, 6 apps: Facebook, Instagram, Twitter, Snapchat, browser, YouTube). [verified abstract; effect sizes from search-summary or memory]
  - Self-set per-app limits cut use of the 6 apps by about **22 min/day (~17%)** [search-summary].
  - Temporary payments to cut use had **persistent** effects after the payments ended, which points to habit formation [verified abstract]. Size of the post-bonus persistence: [memory] roughly a third to half of the in-period cut.
  - People are largely unaware of habit formation and only partly aware of their own self-control problems [verified].
  - The control group still had the Phone Dashboard usage information. So the information alone was the baseline, and limits beat it [memory: check the design section].
  - Strength: **strong**.
- **Allcott, Braghieri, Eichmeyer & Gentzkow 2020**, *AER* "The Welfare Effects of Social Media", doi:10.1257/aer.20190658. Randomised, n≈2,700. [memory]
  - Four weeks of Facebook deactivation raised subjective wellbeing a little (~0.09 SD).
  - Facebook use stayed lower after deactivation ended.
  - Strength: strong.

**Verdict:** a goal plus progress monitoring works better than monitoring alone (strong in general, moderate for phones). A goal that is **specific to the apps the user regrets** works better than a total-screen-time goal (weak but consistent).

## 3. Accuracy of self-estimates

- **Parry et al. 2021**, *Nature Human Behaviour* 5:1535–1547, doi:10.1038/s41562-021-01117-5. Pre-registered meta-analysis of 106 effect sizes. [verified abstract]
  - Self-reports correlate only **moderately** with logs (pooled r ≈ 0.38 [memory]) and are rarely accurate.
  - Measures of "problematic use" correlate even more weakly with logs.
  - Strength: **strong**.
- **Ellis, Davidson, Shaw & Geyer 2019**, *IJHCS* 130:86–92, doi:10.1016/j.ijhcs.2019.05.004. Compared against Apple Screen Time logs: minutes, pickups, notifications. [search-summary]
  - Addiction scales predict logged behaviour poorly.
  - Single estimates do somewhat better.
  - Strength: moderate.
- **Andrews, Ellis, Shaw & Piwek 2015**, *PLoS ONE*, doi:10.1371/journal.pone.0139004. [memory]
  - People underestimate how often they check the phone (about 85 checks/day logged) more than they underestimate total time.
  - Strength: moderate.
- **Does seeing the true number help?** No direct trial found. Zimmermann 2021 suggests awareness goes up but behaviour does not change. "Surprise" is not shown to be a lever.

## 4. Emotional effects and framing

- **Kluger & DeNisi 1996**, *Psychological Bulletin* 119(2):254–284. 607 effect sizes, n=23,663. [verified via search; the one-third figure is from the authors' own summary]
  - Feedback improves performance on average (d = .41).
  - In **more than a third** of cases it made performance **worse**.
  - Feedback that draws attention to the self, rather than the task, lowers its effect.
  - Strength: **strong**. The main reason to avoid "you failed" messages and comparisons to other people.
- **Schultz, Nolan, Cialdini, Goldstein & Griskevicius 2007**, *Psychological Science* 18(5):429–434. Field experiment on household energy. [search-summary]
  - Telling people the norm (what others do) made below-average users **increase** use: the "boomerang" effect.
  - A smiley-face approval removed the boomerang.
  - Strength: moderate–strong. Supports comparing to the player's own baseline, not to other people.
- **Karlin, Zinger & Ford 2015**, *Psychological Bulletin* 141(6):1205–1227. 42 studies. [search-summary]
  - Energy feedback works overall: r = .071, small but real, with wide spread.
  - Frequency, duration and comparison type moderate the effect.
  - Strength: strong (other domain).
- **Gallagher & Updegraff 2012**, *Annals of Behavioral Medicine* 43:101–116, doi:10.1007/s12160-011-9308-7. [search-summary]
  - Gain-framed messages beat loss-framed ones for prevention behaviour, but only slightly (corrected r = .075).
  - Later critiques call the framing hypothesis weak.
  - Strength: moderate. Framing it as "time given back" is defensible but not a big lever.
- **Prasad & Quinones 2020** (HCII; survey, n=230) and **2021** (WellComp; 38 students). [search-summary]
  - Restriction-only screen-time tools "trigger negative emotions" and are often unsustainable.
  - Personal goals are favoured over restriction.
  - Strength: weak.
- **Fan et al.** (Monash): reflecting on whether one's screen time was "legitimate" induced **shame**. The shame raised study effort, but through guilt-based ("introjected") motivation. [search-summary] Evidence that shame "works" short-term. Self-determination theory (Ryan & Deci [memory]) predicts that guilt-based motivation is fragile. Strength: weak.
- **Schoetensack et al.**, 150 interviews across Europe: meaningless, uncontrolled digital free time brings guilt and regret, which then keep the use going. [search-summary] Strength: weak.
- **Lukoff et al. 2018**, *IMWUT* 2(1):22, doi:10.1145/3191754. n=45, 2 weeks, 86k sessions. [search-summary]
  - Habitual use feels less meaningful than intentional use, and brings a loss of autonomy.
  - Messaging close people feels meaningful, even inside "social" apps.
  - Strength: moderate.
- **Reactance** (Brehm): goal reminders were "annoying" (Lyngs 2020). No phone-specific reactance trial found.

## 5. Which metric matters

- **Total screen time vs wellbeing:** Orben & Przybylski 2019, *Nature Human Behaviour* 3:173–182, doi:10.1038/s41562-018-0506-1. Specification-curve analysis, n=355,358 adolescents. [verified abstract]
  - At most **0.4%** of the variance in wellbeing.
  - Strength: strong. Total time is a weak target.
- **Checking habits:** Oulasvirta et al. 2012, *Personal and Ubiquitous Computing* 16:105–114, doi:10.1007/s00779-011-0412-2. [search-summary]
  - Brief, repeated checking is triggered by context (boredom, commuting) and pulls in other use.
  - Users describe it as an annoyance, not an addiction.
  - Strength: moderate.
- **Pickups vs time and stress:** Aalto University, about 7 months, ~277–300 adults. [news + preprint: weak]
  - Frequent short checks relate more to stress than total time does.
- **Regretted vs other use:** MyTime (21% cut on poor-use apps, good-use apps unchanged) and Lukoff 2018 support measuring the apps the user **chose**, not the total. Okeke 2018 shows time can fall while opens do not, so time and pickups are separate targets.
- **Night use / sleep:** an active-nudging RCT (PMC12310694; Frontiers 2025) reports less screen time and better sleep quality. [search-summary] Weak–moderate.

## 6. Cadence (daily vs weekly)

- No phone study compares daily and weekly summaries head to head. **Not settled.**
- Harkin 2016: more frequent monitoring mediates the effect. That argues for frequency, but for monitoring the user does themselves, not pushed reports.
- Karlin 2015 lists frequency as a moderator. I did not get the direction from the full text [search-summary].
- Loid 2020: frequent pop-up notifications gave a null result.
- Prasad 2020: overuse warnings feel bad.
- So daily pushes have evidence of not working and of annoying people. A weekly reflective summary is a reasonable default, but it is untested.

## Design rules for #1657

1. **Never ship the dashboard as the intervention.** Stats alone do not change use (Loid 2020; Zimmermann 2021; Monge Roffarello 2019/2023). The letter must sit next to something that acts: the player's own goal, face-down off-phone time (#1659), and the game's forced breaks.
2. **Let the player pick the goal and the "wander apps".** Self-set, app-specific targets cut regretted use (about 21%) without touching valued use (Hiniker 2016). Monitoring progress toward a goal gives d≈0.40 (Harkin 2016). Do not include messaging apps by default (Lukoff 2018).
3. **Compare only to the player's own 4-week baseline. Never to other people.** Norm comparisons cause boomerang effects (Schultz 2007). Self-focused feedback can backfire (Kluger & DeNisi 1996).
4. **Celebrate only gains. Keep the stars permanent. Respond to a bad week with silence or one soft line.** Feedback hurts performance in more than a third of cases, especially when it is about the self. Shame does motivate short-term, but the motivation is guilt-based and fragile (Kluger & DeNisi 1996; Fan et al.; Prasad 2020/21). Positive approval removes the boomerang (Schultz 2007).
5. **"Time given back" framing is fine, but do not expect it to do the heavy lifting.** The gain-frame advantage is tiny (Gallagher & Updegraff 2012, r≈.075).
6. **Weekly, not daily pushes.** Frequent overuse notifications did nothing (Loid 2020) and annoy people (Lyngs 2020). Let the player look at the sky whenever they like, since self-initiated monitoring is what helps (Harkin 2016). Weekly cadence is a default, not proven.
7. **Prefer pickups and longest unbroken stretch over total screen time.** Total time explains about 0.4% of wellbeing (Orben & Przybylski 2019). Checking is the habit loop (Oulasvirta 2012). Opens and time move independently (Okeke 2018). Use total time only when it is the goal the player chose.
8. **Make the record physical and kept.** Recorded progress beats unrecorded (Harkin 2016). The never-removed stars fit this. Optional sharing (a partner or a friend) may help further, since public reporting helped in Harkin; that should be opt-in only.
9. **Plan for fade and build habit.** Effects decay after tools stop (Monge Roffarello 2023; Okeke 2018). Temporary incentives that build habits persist (Allcott 2022). Keep paying mana for off-phone time while habits form, and keep the letter going after the novelty wears off.
10. **Do not claim precision.** UsageStats is the truth here; self-reports are not (Parry 2021). Show modest, rounded numbers ("about an hour back") so noise between weeks does not read as failure.

## What the evidence doesn't settle

- Whether feedback **inside a game** the player enjoys acts differently from feedback in a utility dashboard. There are no studies.
- Daily vs weekly cadence for phone feedback: no head-to-head trial.
- Whether a gain frame ("time given back") beats neutral reporting for **phone** use specifically. The general framing effect is tiny and contested.
- Long-term effects (more than 3 months). Nearly all phone studies last 2–6 weeks.
- Whether cutting wander-app time improves wellbeing. Facebook deactivation gives a small gain (Allcott 2020, memory). Other studies find no wellbeing change from cutting use (Zimmermann & Sobolev friction RCT, n=112).
- Whether the 4-week baseline is biased. People may already be cutting back when they install the game (selection), and the baseline will regress to the mean. Expect some "improvement" that is not caused by the game.
- Effects on players who are already anxious or depressed. Prasad 2020 hints that warnings may hurt them. There is no trial.
- Whether the game's own play time just replaces wander-app time. The design must decide whether game time counts (the evidence cannot).

## Not checked

- Full texts of Loid 2020, Zimmermann 2021, Allcott 2022 (NBER returned 403), Karlin 2015 moderators, Andrews 2015, Lyngs 2019.
- Numbers tagged [memory] or [search-summary] should be confirmed before being quoted in the issue.
