# Fitbit heart-rate active minutes in Starshine Sigils: technical findings

Researched 2026-12-17. Primary sources unless marked **[secondary]** or **[unconfirmed]**. Most Google doc pages show no "last updated" date; for those, the date given is the access date (2026-12-17) plus any date written in the page text.

---

## 1. Google Fit, the Fitbit Web API and the Fitbit to Google move

**Google Fit APIs (Android and REST)**
- "The Google Fit APIs, including the Google Fit REST API, will be deprecated in 2026." New sign-ups have been closed since **May 1, 2024**. After the migration period, "Google Fit APIs will no longer be available for use." Google offers no replacement for the Fit REST API; it points developers to Health Connect or the Google Health API.
  https://developer.android.com/health-and-fitness/guides/health-connect/migrate/migration-faq (accessed 2026-12-17)
- **[unconfirmed]** I found no exact shutdown day on the English page. A localised (Hindi) page says the APIs work only "until the end of 2026". Either way, do not build on Fit.

**Fitbit Web API: replaced by the Google Health API**
- The Fitbit Web API "is now called the Google Health API".
- **Sept 30, 2026**: support ended.
- **Nov 2, 2026**: "The Fitbit Web API and Fitbit OAuth endpoints were turned off and no longer function." They now return HTTP 410 Gone.
- Auth moved from Fitbit OAuth to **Google OAuth 2.0**. "All Google Health API scopes are categorized as Restricted, necessitating a privacy and security review for access."
- Two release channels: `v4` is stable; `v4beta` is "not recommended" for production.
  https://developers.google.com/health/about (accessed 2026-12-17)
- The dates conflict between sources. The Google Health help page says "Starting October 30, 2026, Fitbit Web APIs will no longer be supported." The page above says Nov 2, 2026. Both dates have passed, so the legacy API is gone either way.
  https://support.google.com/googlehealth/answer/14236613 (accessed 2026-12-17)

**Fitbit app and account changes**
- "On May 19, 2026, the Fitbit app became the Google Health app." A Google Account is now required. Fitbit Premium became Google Health Premium.
  https://support.google.com/googlehealth/answer/17068213 (accessed 2026-12-17)
- The Google blog post announcing the app is dated 2026-05-07: https://blog.google/products-and-platforms/products/google-health/google-health-app/
- **[secondary]** Legacy Fitbit-account login has since been removed (Android Authority, 2026): https://androidauthority.com/google-health-fitbit-login-3710482
- For this design: the phone-side app that writes to Health Connect is now the **Google Health app**, not "Fitbit".

## 2. Health Connect record types that could stand for heart-rate active minutes

Source: https://developer.android.com/health-and-fitness/guides/health-connect/plan/data-types (accessed 2026-12-17)

| Record | What it is | Fit for AZM |
|---|---|---|
| `HeartRateRecord` | A series of BPM samples. Aggregates: BPM_AVG/MAX/MIN, MEASUREMENTS_COUNT. Permission `READ_HEART_RATE`. | **Raw input.** You can derive AZM from it if the samples are dense enough (see 3). |
| `RestingHeartRateRecord` | An instantaneous resting BPM value. | Needed for heart rate reserve (HRR) zones. |
| `ExerciseSessionRecord` | A workout interval with a type. `READ_EXERCISE`. | Use it to window heart rate reads. It is not proof of effort on its own. |
| `ActivityIntensityRecord` | Interval tagged MODERATE or VIGOROUS. `INTENSITY_MINUTES_TOTAL` = "weighted intensity minutes". Added in connect-client **1.2.0-alpha06**; check with `FEATURE_ACTIVITY_INTENSITY`. | **The closest thing to AZM in Health Connect.** However, the Google Health app does not list it as a type it writes (see 3). https://developer.android.com/reference/kotlin/androidx/health/connect/client/records/ActivityIntensityRecord |
| `ActiveCaloriesBurnedRecord` / `TotalCaloriesBurnedRecord` | Energy over an interval. | Not heart-rate minutes, and calories are easy to game. |

- **Health Connect has no Active Zone Minutes record and no heart-rate-zone record.**
- The docs never say whether vigorous minutes count double in `INTENSITY_MINUTES_TOTAL`. Treat that as **[unconfirmed]**.

## 3. What the Google Health (ex-Fitbit) app writes to Health Connect

Source: the Google Health help page on Health Connect: https://support.google.com/googlehealth/answer/14506680 (accessed 2026-12-17). The help-centre answer 14236613 gave the same read/write table.

- **Writes, fitness:** "Steps, Speed, Step cadence, VO2 max, Floors, Distance, Elevation gained, Exercise, Exercise route, Total calories burned"
- **Writes, vitals:** "Skin temperature, Blood glucose, Heart rate, Heart rate variability, Respiratory rate, Resting heart rate"
- **Not written:** Active Zone Minutes, activity intensity, active calories. So **AZM is not shared to Health Connect.** The game would have to derive AZM from `HeartRateRecord`, or get it from the cloud API (section 4).
- **Heart rate sample density in Health Connect [unconfirmed / secondary]:** No primary source gives it. Users on a Fitbit Community thread (thread 5661084, about 2024; it now redirects to the Google Health community, so I could not read it) report that heart rate reaches Health Connect only sparsely, "every 30 minutes to a couple of hours", not at full device resolution. 2026 threads also report exercise not syncing to Health Connect (community.fitbit.com thread 5824599, 2026-04-14), and an Android Authority story covers missing vitals after Google Health 5.12 (Nov 2026): https://androidauthority.com/google-health-missing-vitals-fitbit-3733781
  **This must be tested on Molly's Pixel before anything depends on it.** If heart rate is sparse, a game cannot derive AZM from Health Connect.
- **Latency (tracker to cloud):** "With the Google Health app open and in Bluetooth range, sync runs about every 15 minutes."
  https://developers.google.com/health/data-types (accessed 2026-12-17)
  **[unconfirmed]** No source says how soon the app then writes that data to Health Connect.

**Fitbit's official AZM rule**
- Each minute in the moderate (fat burn) zone earns 1 AZM. Each minute in the vigorous (cardio) or peak zone earns 2 AZM. Swimming earns 1 per minute. The default goal is 150 AZM a week.
  https://support.google.com/fitbit/answer/14236509 (accessed 2026-12-17)
- **Zones on Pixel Watch and newer Fitbits, as % of heart rate reserve:**
  - Light: below 40%
  - Moderate: 40–59%
  - Vigorous: 60–84%
  - Peak: 85% and above
- Heart rate reserve = max HR − resting HR. Zone bound = (% × HRR) + resting HR. Max HR uses the "common formula of 220 − age".
- Worked example (made-up numbers: age 40, resting HR 60): moderate 108–131, vigorous 132–161, peak 162+ bpm.
- Older devices use % of max HR instead: fat burn 50–69%, cardio 70–84%, peak 85%+.
  https://support.google.com/googlehealth/answer/14237938 (accessed 2026-12-17)
- **A Karvonen re-implementation is possible.** It needs age (or max HR), `RestingHeartRateRecord`, and per-minute heart rate. **[unconfirmed]** It will not match Fitbit's numbers exactly: Fitbit says its zones "adjust as your fitness level … change[s]", and the help pages do not say how a minute is classed (average vs. any sample).

## 4. The cloud alternative: Google Health API (successor to the Fitbit Web API)

- **Data types:** Active Zone Minutes is an Interval type at **1-minute resolution**. Operations: list, reconcile, rollup, dailyRollup. Scope `.activity_and_fitness.readonly`. Webhooks are supported.
- Related types: Heart Rate (1-second samples; rollups limited to 14 days), Time in Heart Rate Zone (1-minute), Daily Heart Rate Zones.
- Data appears only after the tracker syncs, about every 15 minutes with the app open.
  https://developers.google.com/health/data-types (accessed 2026-12-17)
- AZM reference: https://developers.google.com/health/reference/rest/v4beta/ActiveZoneMinutesRollupValue
- **OAuth for a personal app:**
  - Set the consent-screen user type to External and add Molly's personal Google account as a test user. Workspace accounts cannot link health data.
  - Unverified apps are capped at **100 users**, "for both testing and production purposes".
  - While the consent screen is in Testing status, refresh tokens "expire after 7 days", so Molly would have to re-consent weekly.
  - Going past 100 users needs a third-party security review.
  https://developers.google.com/health/setup (accessed 2026-12-17)
- **Rate limits:** 300 requests a minute per user (5 QPS standard). Unverified apps: a 250 QPS total cap (100 users × 2.5 QPS). Per project: 86.4M a day.
  https://developers.google.com/health/rate-limits (accessed 2026-12-17)
- The old "intraday access for personal apps" rule from the Fitbit Web API no longer applies, because that API is off. In the Google Health API, minute-level AZM and second-level heart rate come with the normal restricted scope. **[unconfirmed]** whether any separate intraday approval still exists. I found none.
- **Cost for this game:** it needs a browser OAuth flow and a network call, which means a server or an on-device token store. It also needs the weekly re-consent unless the app is verified.

## 5. Health Connect permissions

Sources:
- Get started: https://developer.android.com/health-and-fitness/guides/health-connect/develop/get-started
- Read data: https://developer.android.com/health-and-fitness/guides/health-connect/develop/read-data
- Sync data: https://developer.android.com/health-and-fitness/guides/health-connect/develop/sync-data

All accessed 2026-12-17.

- **Platform:**
  - On Android 14 (API 34) and later, Health Connect is a framework module ("no setup necessary").
  - On Android 13 and lower it is a Play Store APK. The Health Connect app itself needs Android 9+.
  - The SDK supports API 26+.
  - Jetpack `connect-client` 1.1.0+ needs **compileSdk 36 and AGP 8.9.1+**. The game's `android/build.gradle` is currently compileSdk 35 with AGP 8.7.3.
- **Consent screen:**
  - Comes from `PermissionController.createRequestPermissionResultContract()`.
  - Shows a per-data-type toggle and a **privacy policy** link.
  - The app must declare an activity for `androidx.health.ACTION_SHOW_PERMISSIONS_RATIONALE` (Android 13 and lower). On Android 14+ it must also declare an `activity-alias` for `android.intent.action.VIEW_PERMISSION_USAGE` with category `android.intent.category.HEALTH_PERMISSIONS`, guarded by `START_VIEW_PERMISSION_USAGE`.
  - That activity must show the same privacy policy as the Play listing.
- **History:**
  - "By default, all applications can read data from Health Connect for up to 30 days prior to when any permission was first granted."
  - Reading older data needs `PERMISSION_READ_HEALTH_DATA_HISTORY` (`android.permission.health.READ_HEALTH_DATA_HISTORY`).
  - On Android 14+, an app can read its own data with no time limit.
- **Background:**
  - "Apps can only read data from Health Connect while they are in the foreground."
  - Reading in the background needs `READ_HEALTH_DATA_IN_BACKGROUND`, gated by `FEATURE_READ_HEALTH_DATA_IN_BACKGROUND`. Google's example uses WorkManager every 1 hour.
  - "Your app can't get notified of new data": it has to check on each foreground start and poll periodically.
- **Incremental sync:**
  - Call `getChangesToken(ChangesTokenRequest(recordTypes))`, then call `getChanges(token)` in a loop while `hasMore`.
  - "An unused Changes token expires within 30 days."
  - Google recommends one token per data type.
  - The framework equivalents are `getChangeLogToken` and `getChangeLogs`.
- **Rate limiting:** exists (`IllegalStateException` on quota). Google advises using aggregate calls and paging (pageSize 1000).

## 6. Play Store

- **Before publishing on Play:**
  1. Complete the Data safety section.
  2. Fill in the **Health apps** declaration form (Play Console → App content).
  3. Give a justification for each data type.
  4. Post the privacy policy on the store listing, identical to the in-app rationale page.
  - The declaration "may be reviewed again" with each new version, and access is allow-listed per package name.
  - If a public Play app never declared access, users get a "can't access Health Connect" dialog.
  https://developer.android.com/health-and-fitness/guides/health-connect/publish/declare-access (accessed 2026-12-17)
- **Games and rewards are allowed:** the Health Connect policy lists approved use cases "fitness and wellness, rewards, fitness coaching, corporate wellness, medical care, health research, and games".
  - Banned uses: ads (including personalised), data brokers, credit or lending decisions, and more.
  - Use must be limited to the approved use case.
  - The app must request only the minimum data it needs.
  https://support.google.com/googleplay/android-developer/answer/9888170 (accessed 2026-12-17)
- For "health-integrated games": "The primary purpose must remain gaming; the app should not function as an unregulated medical tool."
  https://support.google.com/googleplay/android-developer/answer/12991134 (accessed 2026-12-17)
- The April 15, 2026 policy announcement bans using health data to decide employment or insurance eligibility **[from search summary; page not opened]**: https://support.google.com/googleplay/android-developer/answer/16926792
- **Sideload, debug and internal testing: [unconfirmed]**
  - The declaration-access page says the "can't access" block hits apps "published in the Play store and released to the public".
  - A search snippet from the older request-access page said it "doesn't restrict or prevent you from developing, integrating, and testing your app since the Health Connect data types are accessible in your local environment". That page now redirects, so I could not verify the quote.
  - No primary source covers internal-testing tracks.
  - **[secondary]** One GrapheneOS forum report says a sideloaded release-signed app never got the permission screen; it is unresolved: https://discuss.grapheneos.org/d/26322-sideloaded-app-fails-to-launch-health-connect-permission
  - Expectation: the current adb/sideload install on the Pixel should work. Verify on the phone first.

## 7. Calling Health Connect from the Rust game

- The game already has a Gradle Android shell. `android/src/main/java/.../MainActivity.java` extends plain `Activity` and is reached from Rust over JNI. It already calls UsageStats, sensors and location this way, so a Health Connect shim follows the same pattern.
- **Option A, Jetpack `connect-client`:** its API is Kotlin `suspend` functions, so it needs a small Kotlin shim that exposes blocking or callback methods to Java/JNI. Its permission contract is an `ActivityResultContract`, which needs `ComponentActivity`, not plain `Activity`. It also needs the compileSdk 36 / AGP 8.9.1 bump.
- **Option B, the framework API** `android.health.connect.HealthConnectManager` (Android 14+, U Extensions 7):
  - Plain Java with `Executor` and `OutcomeReceiver` callbacks: `readRecords`, `aggregate`, `getChangeLogToken`, `getChangeLogs`. No Kotlin needed.
  - Fine for a Pixel-only prototype.
  - **[unconfirmed]** On Android 14+, health permissions are requested via the standard `Activity.requestPermissions()` with the `android.permission.health.*` strings. This is from memory, not checked.
  https://developer.android.com/reference/android/health/connect/HealthConnectManager (accessed 2026-12-17)

---

## Facts that limit the design

1. **Health Connect has no Active Zone Minutes.** The Google Health (ex-Fitbit) app does not write AZM, activity intensity or active calories. The game must either compute AZM itself from `HeartRateRecord` + `RestingHeartRateRecord` + age, or use the cloud Google Health API.
2. **Heart rate density in Health Connect is unproven.** Users report sparse Fitbit heart rate in Health Connect (one value every 30 min to 2 h) [secondary]. If that holds on Molly's Pixel, derived AZM is impossible and the cloud API is the only route. **Spike this first:** read one day of HeartRateRecord samples on the phone and count them.
3. **The reward cannot be instant.** The tracker syncs to the app about every 15 min, and only while the app is open and in Bluetooth range. Health Connect has no push notification, and background reads need an extra permission plus polling (about hourly in Google's example). Design for "magic arrives later" (on next open), not a live meter.
4. **A derived AZM will not equal Fitbit's own number.** Zones are % of heart rate reserve (40/60/85%) and Fitbit adapts them over time. The game's number will drift from what the Google Health app shows, so avoid showing both side by side.
5. **The cloud route is costly for one person.** It means Google OAuth with restricted scopes. Unverified apps have a 100-user cap and Testing-mode refresh tokens expire after 7 days (weekly re-consent). It also needs a network/token store. A commercial release would need a security review.
6. **The 30-day lookback starts at first grant.** History beyond that needs the extra history permission. Changes tokens die after 30 days unused, so a returning lapsed player needs a re-read-and-dedupe fallback.
7. **Play release needs paperwork.** That means the Health apps declaration, Data safety section, a privacy policy page shown from the in-app rationale activity, and minimum-data justification. Games and rewards are approved use cases. Ads use of the data is banned. Sideload and debug use is probably unaffected (unconfirmed).
8. **Build cost.** It needs a JNI shim in the existing Java MainActivity. Either use the framework API (Android 14+, plain Java) or bump to compileSdk 36 / AGP 8.9.1 with a Kotlin shim and ComponentActivity for Jetpack.
