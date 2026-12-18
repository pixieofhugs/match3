# Phone-down journey (#1662): Pixel settings, detection, deep links

Researched 2026-12-17. Sources are marked by type:
**[AOSP]** frameworks/base `main` source, fetched 2026-12-17 (`Settings.java`, `NotificationManager.java`, `AutomaticZenRule.java`, `ZenDeviceEffects.java`).
**[DAC]** developer.android.com. **[Help]** support.google.com. **[2nd]** press reports, not confirmed by Google.

## Where Android is now (Pixel)

- Android 17 (API 37) stable went to Pixels on 2026-06-16, with the June Pixel Drop. Android 17 QPR1 came with the September 2026 Pixel Drop. [2nd: 9to5Google, Beebom, Tech Advisor] A QPR2 for December 2026 is expected but **unconfirmed**.
- Android 17's developer feature list has **no** new Digital Wellbeing, Modes, notification-batching or screen-time APIs for third-party apps. [DAC, `about/versions/17/features`, read 2026-12-17]
- Android 17 QPR1 adds **Pause Point**, a ~10 s pause before apps marked distracting, under Settings > Digital Wellbeing > Ways to disconnect. It is user-facing only. [2nd: Android Headlines, Digital Trends, Sept–Oct 2026] Google's docs at one point said "Pixel 11 series" only. [2nd: Android Authority] No API found.

## 1. Notification batching

| Feature | Pixel path | What it does | Batching? |
|---|---|---|---|
| Notification cooldown | Settings > Notifications > Notification cooldown ("Use notification cooldown"). Added in Android 16. [Help 6111294 via search; 2nd] | Lowers the sound and vibration of rapid repeat notifications. | No. Delivery stays immediate, only quieter. |
| Notification organizer | Settings > Notifications > Notification organizer. On by default. Pixel 9+ (not 9a/10a), English/German/Japanese, AU/CA/DE/JP/UK/US only. [Help 16691280] Rolled out with Android 16 QPR2, Dec 2025. [2nd] | AI sorts Promotions and News (on by default), plus Social and Suggested, into silent bundles. | Partly. It groups and silences, but has no schedule. |
| Notification summaries | Settings > Notifications > Notification summaries. Off by default. Pixel 9+. [Help 16691280] | AI summary of long chat threads. | No. |
| Modes (was Do Not Disturb; Android 15 QPR2+) | Settings > Modes > Do Not Disturb, or "Create your own mode". Each mode has a schedule, People / Apps / "Alarms & other interruptions", and More settings > Display settings. [Help android/9069335] | Holds back (silences) notifications during set windows. When the mode ends they are already in the shade. | **Closest built-in option.** Choose "Allow: none" plus a schedule that ends 3× a day. But it silences notifications; it does not deliver them as a batch. |
| Digital Wellbeing Focus mode | Settings > Digital Wellbeing (& parental controls) > Focus mode. Has "Set a schedule" and "Take a break". [Help android/9346420] | Pauses the chosen apps and their notifications. | No. It blocks apps, not notification delivery. |
| Per-app notifications off | Settings > Notifications > App notifications > app | Turns an app's notifications on or off, never on a schedule. | No. |

**Is there true scheduled-batch delivery (Fitz et al. 2019, three times a day) on a Pixel?** **No.** Nothing built in holds notifications and releases them at set times. The nearest options:
- **(a) A custom Mode** that blocks all apps, on a schedule with gaps (for example, off at 9:00, 13:00 and 18:00). That is a "check at batch times" habit, not batched delivery.
- **(b) Do it in an app.** A `NotificationListenerService`, which needs the user to grant "Notification read, reply & control", can call `snoozeNotification(key, durationMs)` (public since API 26). It can snooze each incoming notification until the next batch time, so it really batches. This is a big, privacy-heavy permission, and it would be a separate feature, not a settings step. [AOSP/DAC API, from memory, not re-fetched]

## 2. Grayscale

| Source of grayscale | Pixel path | Can the game read it? |
|---|---|---|
| Accessibility color correction → Grayscale | Settings > Accessibility > Color and motion > Color correction > Grayscale, plus the Color correction Quick Settings tile. Menu labels from memory, **unconfirmed** for A16/17. | **Yes.** `Settings.Secure.getInt(cr, "accessibility_display_daltonizer_enabled", 0) == 1` **and** `Settings.Secure.getInt(cr, "accessibility_display_daltonizer", -1) == 0`, where 0 is `DALTONIZER_SIMULATE_MONOCHROMACY`. Both keys are `@hide` but annotated **`@Readable`** with no `maxTargetSdk` on `main` [AOSP Settings.java ~L9200-9222]. Since Android 12 (S), reading a `@hide` key that is **not** `@Readable` throws `SecurityException("…From S+, settings keys annotated with @hide are restricted to system_server and system apps only, unless they are annotated with @Readable")` [AOSP ~L3636]. These keys pass that check. Pass the key as a string literal. That is a ContentResolver query, not reflection, so the non-SDK (greylist) rules do not apply. `ContentObserver` on `Settings.Secure.getUriFor(key)` can tick the step live. |
| Bedtime mode "Screen options at bedtime" > Grayscale | Settings > Digital Wellbeing & parental controls > Bedtime mode > Customize > Screen options at bedtime > Grayscale (Android 13+) [Help 7169926]. On Android 15 QPR2+ Bedtime is also listed under Settings > Modes > Bedtime [Help 9069335]. | **No.** Mode device effects go through the hidden `ColorDisplayManager` saturation path, not the daltonizer keys. There is no public getter for the active device effects (`NotificationManager` has only the setter `setManualZenRuleDeviceEffects`, which is system-only) [AOSP]. `getCurrentInterruptionFilter()` only shows that *some* filtering mode is active. |
| Any Mode > More settings > Display settings (grayscale, dim wallpaper, dark theme, suppress always-on display) | Settings > Modes > [mode] > Display settings [Help 9069335; 2nd: Android Central] | **No** for modes other apps own. **Yes** for a mode the game owns (see §3). |

## 3. Bedtime, Focus mode, app timers, and the game's own mode

- `NotificationManager.getCurrentInterruptionFilter()` is public and needs **no permission**. It returns `INTERRUPTION_FILTER_ALL` when nothing filters. Otherwise PRIORITY / ALARMS / NONE, the merged result of every active mode (DND, Bedtime, user modes). Changes arrive by the `ACTION_INTERRUPTION_FILTER_CHANGED` broadcast (context-registered receiver). It **cannot say which mode** is on. `getConsolidatedNotificationPolicy()` (no permission) returns the merged policy. [AOSP NotificationManager ~L1376, ~L2998]
- `getAutomaticZenRules()` / `getAutomaticZenRule(id)` return **only rules the caller owns**, and need policy access. The game cannot see the Bedtime or Focus modes. [AOSP ~L1425-1459]
- **Bedtime as a mode:** `AutomaticZenRule.TYPE_BEDTIME`: "Only the 'Wellbeing' app may own rules of this type." [AOSP AutomaticZenRule L73-78] The Wearable-only `Settings.Global.Wearable.BEDTIME_MODE` is `@Readable`, but it is a watch key, not the phone's Bedtime state.
- **Focus mode** suspends packages. A third-party app cannot query that for other packages. No public intent or API. **Not detectable.** (`PackageManager.isPackageSuspended()` only reports the app itself.)
- **App timers:** set in Digital Wellbeing. `UsageStatsManager.registerAppUsageLimitObserver` is `@SystemApi`. **Not detectable.** The game's existing UsageStats access can *measure* use of distracting apps, which is a better outcome check anyway.
- **Can the game make its own "Phone down" mode? Yes, on Android 15+ (API 35).**
  - It needs `<uses-permission android:name="android.permission.ACCESS_NOTIFICATION_POLICY"/>` plus a user grant at `Settings.ACTION_NOTIFICATION_POLICY_ACCESS_SETTINGS` (public). Check the grant with `isNotificationPolicyAccessGranted()`.
  - Build `AutomaticZenRule.Builder(name, conditionId)` with `.setType(TYPE_SCHEDULE_TIME or TYPE_OTHER)`, `.setOwner` or `.setConfigurationActivity`, `.setZenPolicy(...)`, `.setDeviceEffects(ZenDeviceEffects.Builder().setShouldDisplayGrayscale(true).setShouldDimWallpaper(true).setShouldUseNightMode(true).setShouldSuppressAmbientDisplay(true).build())`. Those four effects are the **only public** ones [DAC ZenDeviceEffects.Builder, API 35]. The rest (disable touch, tap-to-wake, and so on) are `@hide` [AOSP].
  - `addAutomaticZenRule()` → id. Turn it on or off with `setAutomaticZenRuleState(id, Condition(..., STATE_TRUE/FALSE))`. The game must drive the schedule itself, for example with AlarmManager. Read the state with `getAutomaticZenRuleState(id)` (public, API 35); listen for `ACTION_AUTOMATIC_ZEN_RULE_STATUS_CHANGED`.
  - The user can override "this time", and app updates are then ignored until the states agree. When `areAutomaticZenRulesUserManaged()` is true (phones with Modes UI), `updateAutomaticZenRule` "may fail", so the app should send the user to `ACTION_AUTOMATIC_ZEN_RULE_SETTINGS` + `EXTRA_AUTOMATIC_ZEN_RULE_ID` [AOSP ~L1395-1415, Settings ~L2097-2120].
  - Apps targeting API 35+ calling `setInterruptionFilter()` no longer change global DND. It turns on an app-owned implicit mode instead [AOSP ~L3010].
  - The mode appears in Settings > Modes under the game's name, and the user can edit it.
  - **This gives a self-ticking grayscale + quiet step.** The game knows its own rule is active. **Unconfirmed:** whether `getAutomaticZenRule(id)` shows user edits to the effects (for example, the user turning grayscale off), so don't promise grayscale. Promise "Phone-down mode on".

## 4. Home-screen layout

**Not detectable.** There is no public API for a launcher's layout. Pixel Launcher's workspace database is private to it. An app can only learn *which* launcher is default (`resolveActivity(Intent(ACTION_MAIN).addCategory(CATEGORY_HOME))`) and can open `Settings.ACTION_HOME_SETTINGS` (public) [AOSP], which only picks the launcher. This rests on absence of an API (nothing found), not on a doc that says so. Substitute: honour-system tick, or measure fewer launches of the moved apps through UsageStats over the next days.

## 5. Deep links

"Public" means a documented `Settings.ACTION_*` constant (stable). "Hidden" means the string exists in AOSP and works on Pixel today, but is `@hide` and can change. Always wrap in `resolveActivity` / try-catch, with fallback to `Settings.ACTION_SETTINGS`.

| Screen | Intent | Status |
|---|---|---|
| Modes list | `android.settings.ZEN_MODE_SETTINGS` | Hidden [AOSP L2156]. That it lands on the Modes list on A15 QPR2+ is **unconfirmed**. Public alternative: `Settings.ACTION_ZEN_MODE_PRIORITY_SETTINGS` (DND priority page). `ACTION_CONDITION_PROVIDER_SETTINGS` (public) is "automatic rule listing". |
| The game's own mode | `Settings.ACTION_AUTOMATIC_ZEN_RULE_SETTINGS` + `EXTRA_AUTOMATIC_ZEN_RULE_ID` | Public, API 35. Works for rules the caller owns, and only if `areAutomaticZenRulesUserManaged()`. |
| Grant DND / mode access | `Settings.ACTION_NOTIFICATION_POLICY_ACCESS_SETTINGS` | Public. Opens the list, not the app's page (the per-app detail page is `@SystemApi`). |
| Accessibility (grayscale) | `Settings.ACTION_ACCESSIBILITY_SETTINGS` | Public. Deeper: `com.android.settings.ACCESSIBILITY_COLOR_SPACE_SETTINGS` (`ACTION_COLOR_CORRECTION_SETTINGS`, hidden [AOSP L520]) or `android.settings.ACCESSIBILITY_COLOR_MOTION_SETTINGS` (hidden). |
| Bedtime mode | `android.settings.BEDTIME_SETTINGS` with the explicit Wellbeing package (`com.google.android.apps.wellbeing` on Pixel) | `@SystemApi` [AOSP L2942]. Third-party launch **unconfirmed**. Fallback: Modes list (Bedtime is a mode there). |
| Focus mode / app timers / Pause Point | none public | Digital Wellbeing activities are private to Google's app. Point to Settings > Digital Wellbeing by text. |
| Notifications page (cooldown, organizer, summaries) | `android.settings.NOTIFICATION_SETTINGS` | Hidden. There is no dedicated intent for cooldown, organizer or summaries. `ACTION_NOTIFICATION_ASSISTANT_SETTINGS` is public, but its target on Pixel is **unconfirmed**. |
| One app's notifications | `Settings.ACTION_APP_NOTIFICATION_SETTINGS` + `EXTRA_APP_PACKAGE` | Public, stable. |
| Notification history | `android.settings.NOTIFICATION_HISTORY` | Hidden. |
| Dark theme / Night Light | `android.settings.DARK_THEME_SETTINGS` (hidden), `Settings.ACTION_NIGHT_DISPLAY_SETTINGS` (public) | — |
| Default launcher | `Settings.ACTION_HOME_SETTINGS` | Public. |

Notification cooldown state: `Settings.System.NOTIFICATION_COOLDOWN_ENABLED` ("notification_cooldown_enabled") is `@hide` and **not** `@Readable` [AOSP L5710]. Reading it throws `SecurityException` for targetSdk ≥ 31. **Not detectable.** Organizer and summaries are Pixel/ASI-side. No readable key found.

## 6. New Android 16/17 wellbeing APIs for third-party apps

None found. The relevant third-party surface is still the **Android 15 (API 35) Modes API**: `AutomaticZenRule.setType`, `ZenDeviceEffects`, `getAutomaticZenRuleState`, `ACTION_AUTOMATIC_ZEN_RULE_SETTINGS`, `areAutomaticZenRulesUserManaged`. Android 16 bundling, cooldown and summaries, and Android 17 Pause Point, are user-facing only. [DAC A17 features; AOSP main]

## Summary table

| Setting | Pixel menu path | Can the game detect it? | Can it deep-link there? | Best substitute for the journey step |
|---|---|---|---|---|
| Notification batching (Fitz 3×/day) | No such feature. Nearest: Settings > Modes > Create your own mode (schedule, allow no apps) | Only "some mode filtering" (`getCurrentInterruptionFilter`), no permission | Modes list: hidden intent only | **Game creates its own "Phone down" mode** (API 35) with a schedule the game drives. It ticks itself through `getAutomaticZenRuleState`. Full batching = NotificationListener + `snoozeNotification` (separate feature) |
| Notification cooldown | Settings > Notifications > Notification cooldown | No (`@hide`, not `@Readable`) | Notifications page, hidden intent | Honour-system tick, with a "Take me there" button |
| Notification organizer / summaries | Settings > Notifications > Notification organizer / Notification summaries (Pixel 9+, region- and language-limited) | No | Notifications page, hidden intent | Optional honour tick. Hide on unsupported phones (can't detect, so word it as "if you see it") |
| Modes / DND schedule | Settings > Modes > [mode] > Set a schedule | Merged filter only. Own rules: full state | Own mode: public `ACTION_AUTOMATIC_ZEN_RULE_SETTINGS`. Others: hidden | The game-owned mode |
| Grayscale (accessibility) | Settings > Accessibility > Color and motion > Color correction > Grayscale, or QS tile | **Yes**: Secure `accessibility_display_daltonizer_enabled`=1 and `accessibility_display_daltonizer`=0 (`@Readable`) | `ACTION_ACCESSIBILITY_SETTINGS` (public). Colour-correction page hidden | **Auto-tick on these keys.** But it is all-day grayscale. For "grayscale at set times", use the game mode's `setShouldDisplayGrayscale(true)` |
| Grayscale (Bedtime / Mode display) | Digital Wellbeing > Bedtime mode > Customize > Screen options at bedtime > Grayscale; or Modes > [mode] > Display settings | No (unless it is the game's own mode) | Bedtime: `@SystemApi`, unconfirmed | Game-owned mode with grayscale effect |
| Bedtime mode | Settings > Digital Wellbeing & parental controls > Bedtime mode (also Settings > Modes > Bedtime) | Only indirectly (filter ≠ ALL at night). Can't name it | Unconfirmed (`BEDTIME_SETTINGS` is `@SystemApi`) | Honour tick, or game-owned mode on her bedtime schedule |
| Focus mode (Digital Wellbeing) | Settings > Digital Wellbeing > Focus mode (Set a schedule) | No | No public intent | Honour tick. Check results through UsageStats (fewer opens of the chosen apps) |
| App timers | Settings > Digital Wellbeing > Dashboard > app > App timer | No (`@SystemApi` observer) | No | UsageStats measurement of the same apps |
| Pause Point (A17 QPR1) | Settings > Digital Wellbeing > Ways to disconnect [2nd] | No | No | Honour tick. Mention only if present |
| Apps off the home screen | Launcher long-press > Remove | No (no layout API) | Only `ACTION_HOME_SETTINGS` (launcher picker) | Honour tick, then UsageStats launch counts over the next days |

**Design takeaway:** the only setup steps that can **tick themselves** are (1) accessibility grayscale (readable Secure keys) and (2) a **"Phone down" mode the game creates** (`ACCESS_NOTIFICATION_POLICY` grant, which itself is checkable via `isNotificationPolicyAccessGranted()`). Everything else is honour-system, optionally checked afterwards with the UsageStats access the game already has.

## Sources
- AOSP frameworks/base main: https://android.googlesource.com/platform/frameworks/base/+/refs/heads/main/core/java/android/provider/Settings.java , …/app/NotificationManager.java , …/app/AutomaticZenRule.java , …/service/notification/ZenDeviceEffects.java (fetched 2026-12-17)
- https://developer.android.com/reference/android/service/notification/ZenDeviceEffects.Builder
- https://developer.android.com/about/versions/17/features
- https://support.google.com/pixelphone/answer/16691280 (AI summaries / Notification organizer)
- https://support.google.com/pixelphone/answer/7169926 (Bedtime grayscale, dark theme)
- https://support.google.com/android/answer/9069335 (Modes)
- https://support.google.com/android/answer/9346420 (Digital Wellbeing / Focus mode)
- [2nd] https://www.androidcentral.com/apps-software/android-os/how-enable-notification-cooldown ; https://www.androidauthority.com/google-pixel-notification-organizer-rolling-out-3623913/ ; https://www.androidcentral.com/apps-software/android-os/how-set-up-and-use-modes ; https://9to5google.com/2026/06/16/google-android-17-pixel-launch/ ; https://www.androidheadlines.com/?p=1312847 (Pause Point path); https://androidauthority.com/android-17-qpr1-rollout-3711654
