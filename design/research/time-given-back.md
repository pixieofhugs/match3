# Time given back and the phone-down journey: does showing phone time help, and what can a Pixel do?

**Date:** 2026-12-17 · **Issues:** #1657 (time given back), #1662 (phone-down journey) · **Type:** research for design. No decisions are made here.

Both issues already hold a first round of research: #1662's evidence table, and #1657's notes on UsageStats history. This pass fills two gaps:
1. Does *showing* someone their phone time change anything?
2. Which Android settings can the journey really point at, and can the game tell when they're on?

**Source write-ups** next to this file. Each claim in them has a source and a tag saying how much to trust it:
- `time-given-back/feedback-evidence.md`: the studies, 10 design rules, and what's unsettled. Some figures come from abstracts or memory and are tagged that way; check them before quoting.
- `time-given-back/android-settings.md`: what each setting is called, whether the game can detect it, deep links, and the AOSP sources. None of it was tried on a device yet.

---

## Part 1: does showing phone time help? (#1657)

**Numbers alone do nothing.**
- Loid 2020 (a two-month randomised study): tracking and overuse pop-ups had no effect on screen time or how often people checked.
- Zimmermann 2021 (n=242): people became more aware of their use, but didn't use the phone less.
- **A "time back" page on its own is not the intervention.**

**Numbers tied to the player's own goal and apps do help, modestly.**
- MyTime, Hiniker 2016: use of the apps people had rated a "poor use of time" fell 21%, while apps they valued didn't change. That's the closest match to the wander-apps idea. (Small, no control group.)
- Allcott, Gentzkow & Song 2022 (n>2,000): self-set limits cut about 22 minutes a day.
- Harkin 2016 (138 trials, not about phones): tracking progress toward a goal helps, d=0.40, more when the progress is recorded.
- Monge Roffarello & De Russis 2023 (meta-analysis): feedback combined with limits or friction has a small-to-medium effect (g=0.47), and **use goes back near the old level once the tool is removed.** That backs #1662's "keep the guard on afterwards".

**Tone decides whether it backfires.**
- Kluger & DeNisi 1996: feedback made performance worse in over a third of cases, mostly when it pointed at the person rather than the task.
- Schultz 2007: comparing people to others pushed light users up. A smiley-face approval stopped that.
- Gain framing ("time given back") beats loss framing only slightly. It's right for the game's tone, but it isn't what makes the feature work.

**Which number to show**
- Total screen time explains at most 0.4% of wellbeing (Orben & Przybylski 2019).
- Checking habits (Oulasvirta 2012), pickups, and the longest stretch off the phone are better targets.
- Time and app opens move independently (Okeke 2018), so one number can't tell the whole story.

**How often:** no head-to-head study compares daily with weekly. Frequent pop-ups did nothing, and goal reminders annoyed people (Lyngs 2020). A **weekly** letter is a reasonable default.

### Rules for #1657
1. **The page backs up the real tools** (the goal, the spell guard, face-down time, breaks). It is never the whole feature.
2. **The player picks the goal and the wander apps.** Leave messaging apps out by default; texting a friend isn't the problem.
3. **Compare only against her own "before",** never against other people or averages.
4. **Gains only:** permanent stars, and silence or one soft line on a bad week. (This matches #1657's lean.)
5. **Lead with pickups or the longest stretch off** when the goal is about checking. Lead with wander-app hours when the goal is less scrolling. Let the goal choose the number, as Molly's goal table on #1657 already does.
6. **A weekly letter, no daily pushes.** The sky can be looked at any time.
7. **Round the numbers** ("about 6 hours back"), so normal noise doesn't read as failure.
8. **Expect the effect to fade.** Keep paying off-phone time while the habit forms.

### An honesty catch in the "before"
- The 4 weeks before install will **flatter the game**. People who install a get-off-your-phone game are often already cutting back, and unusually heavy weeks drift back down by themselves.
- The letter shouldn't say "the game gave you 6 hours". Say "6 hours back since we met", which is true without claiming the credit.
- Optional, more honest: measure against the baseline's *quietest* week, not its average.

---

## Part 2: what a Pixel can do (#1662)

### The big find: the game can make its own "phone down" mode
- On **Android 15 and later**, any app can create its own Do Not Disturb mode (`AutomaticZenRule`) with display effects: **grayscale**, dim wallpaper, dark theme.
- The app turns the mode on and off itself (`setAutomaticZenRuleState`) and can read whether it's on.
- It needs one grant from the player: notification-policy access, a single settings screen.
- **What this means:**
  - **Off-phone time (#1659) could switch the phone itself into "phone down"**: grey and quiet, for exactly as long as off-phone time lasts. Break time switches it back.
  - The setting-up spell's job becomes **"let me quiet your phone during off-phone time"**: one grant, and the game does the rest. No menu hunting, and the step ticks itself.
- Caveat: the player can edit the mode in Settings, and it isn't confirmed that the game sees those edits. So the step should promise "phone down mode on", not "grayscale on".

### Each journey step, checked

| #1662 step | Pixel reality (Android 16/17) | Game can tell it's on? | Opens the screen? | Suggested step |
|---|---|---|---|---|
| **Spell guard + wander apps** | the game's own | yes | yes | keep as is |
| **Notifications in 3 batches** | **no Pixel feature batches notifications.** Notification cooldown and the AI summaries (Pixel 9+ only) are the closest, and neither can be detected | no | settings only (hidden link) | **replace** with the game's own phone-down mode, which holds notifications during off-phone time. Real batching (Fitz 2019) would need a notification-listener permission, a separate, heavier feature |
| **Grayscale hour** | Accessibility › Colour correction › Grayscale (exact labels unconfirmed), or the Quick Settings tile | **yes**: the settings are readable, and the step can tick live | yes (Accessibility) | keep as a charm, auto-ticked. Or let the phone-down mode do it during off-phone time |
| **Wander apps off the first screen** | home-screen layout | **no** (no API) | home-app picker only | keep as an honour-system tap. Or check later: wander-app opens falling counts as evidence |
| **Phone in another room** | — | no (face-down and accelerometer can't tell the room) | — | keep as a tap. It's the strongest and last step on purpose |
| *(Bedtime, Focus mode, app timers)* | Digital Wellbeing | **no**. Only "some filter is on" is visible, not which one | no public link | don't build steps around them |

**Nothing new for apps in Android 16/17.** Android 17 (stable June 2026) and its September update added "Pause Point" under Digital Wellbeing, but that's for users only, with no app API (press sources). The modes system from Android 15 is still the tool.

---

## Questions for Molly
1. **Phone-down mode:** should off-phone time switch the phone into the game's own grey, quiet mode (Android 15+, one grant)? *Lean: yes. It's the strongest setup job and it ticks itself.*
2. **Replace "notifications in 3 batches"** with that mode, since a Pixel can't batch? (Real batching would be a separate, bigger feature.)
3. **The headline number follows her goal** (pickups, longest stretch off, or wander hours)? *Lean: yes, as on #1657's goal table.*
4. **Letter wording:** "6 hours back since we met", not "the game gave you"? Baseline against the average week or the quietest week?
5. **Messaging apps** left out of wander apps by default?

## Not checked
- None of the Android findings have been tried on her Pixel. First check: create a mode with grayscale, toggle it from the game, then edit it in Settings and see what the game reads back.
- Exact Accessibility menu labels on Android 16/17, and where the hidden Modes and Bedtime links land.
- Allcott's after-payment effect, Parry's r≈0.38, and several older papers come from abstracts or memory, tagged in `feedback-evidence.md`.
- No study tests any of this inside a game the player enjoys, or for longer than 3 months.
