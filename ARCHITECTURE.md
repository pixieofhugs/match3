# Architecture

> The product decisions live in `PRODUCT.md`. This file covers how the code is laid out and why.

## Layout
```
Cargo.toml          workspace
core/               coven-core: board rules. No dependencies, no rendering, no I/O.
  src/lib.rs        Cell, Rng (splitmix64), Game (deal, swap, cascade, gravity), win_rate bot
  src/level.rs      level text format: parse + to_text
  examples/winrate  prints the bot win rate for level files
levels/NNNN.txt     one level per file, hand-edited or saved by the editor, committed to git
meta/               coven-meta: move bank + versioned save struct (serde). Pure: no I/O, no clock.
app/                starshinesigils: macroquad binary, play mode, plus a desktop-only editor (E)
  src/lib.rs        Android only: includes main.rs so the crate builds as a cdylib
  src/log.rs        play log (events.log on the device), its upload, and the stats screen's numbers
  src/store.rs      the save file: save.json in platform::files_dir(), temp file + rename
  src/platform.rs   phone calls (files_dir, schedule_bell, cancel_bell) via JNI into MainActivity; desktop stand-ins
  src/screen.rs     the `Screen` enum, `next()` (the pure route table) and `route()` (adds the play lock and bonus-roll checks), tested
  src/screens/      one module per Focus, Home, Care and First-run screen (FocusSetup … Onboard)
  src/jewel.rs      piece art: procedural sigils (glowing shape, star edges, rune inside), stardust, idle clocks
app/fonts/          Mystery Quest (Display), Grandstander (Body), and her three handwritings Schoolbell, Hi Melody, Gochi Hand (Voice, #647); SIL OFL (Schoolbell: Apache 2.0) with licences beside them, all compiled into the binary
app/audio/          music and sound effects (ACE-Step, Stable Audio 3; LICENCES.md beside them), compiled in; played by name through app/src/sfx.rs
design/             art and content notes: sigils.md (current pieces), runes-v1.md (earlier outline runes), plants.md (plant table), ui/ (screen spec, mockups and reference PNGs; see ui/README.md)
tools/receiver/     homeserver play-log receiver (stdlib Python + SQLite) and its systemd unit
play.sh             rebuild + launch desktop (the Omarchy launcher entry runs this)
android/            Gradle project that hosts the Rust .so (miniquad's MainActivity + QuadNative, copied)
build-android.sh    cross-compiles the .so, builds the APK with Gradle, installs it on the connected phone
```

## Rules that hold everywhere
- **Games are built from modules** (`docs/adr/0003-game-modules.md`): one or more earners, a puzzle, a meta and a skin on a shared kernel and shell. Until the split wave (#454), new code follows its rules inside today's crates: no skin words outside content tables and `app`, no new dependency between focus, match-3 and the circle, and saves that always load.
- **A PR that changes the save layout adds a fixture** under `meta/tests/saves/<era>/save.json` (made-up values only) and a check in `meta/tests/saves.rs`, so every shipped save keeps loading (ADR 0003 rule 8).
- Power pieces follow the genre standard: 4 in a line makes a Row/Col clearer (perpendicular to the match), an L or T makes a Bomb (3x3), 5 in a line makes a Star (swap with anything: clears that colour). Power pieces caught in any clear go off too. Swapping two power pieces combines them (line+line cross, line+bomb 3 rows+3 cols, bomb+bomb 5x5, Star+power converts that colour, Star+Star clears the board). All in `core`, tested there.
- **`core` is pure and deterministic.** The same level, seed and swaps always give the same board. That makes the bot, the tests and future replay files all possible. Never call the system clock or a global RNG in `core`.
- **The renderer only animates.** `Game::swap` returns `Vec<Step>`, one per cascade wave (`cleared`, then `falls` as (from, to), then `spawned`). The app plays these back and then draws `game.cells`. Game logic never lives in `app`.
- **Cells are row-major indices** (`i = y * w + x`) everywhere.
- **Gravity passes through holes.** Gems drop to the lowest open slot in their column, ignoring holes, so every part of a shaped board refills.
- **App screens:** the `Screen` enum in `app/src/screen.rs`: Main (the garden, the start screen), LevelStart, Play, Pause, Win, OutOfMoves, BankEmpty, Settings, Stats, Edit (desktop only), plus a module in `screens/` each for FocusSetup, FocusRun, FocusDone, Feed, Herbarium, Journal, Reunion, Create and Onboard (first launch), and since #406 Main, LevelStart, the board and its HUD, Pause, Win, OutOfMoves, BankEmpty, Settings, Edit and the gallery too. `main.rs` keeps the loop, routing, saving, audio and test hooks; the house frame (`Mock`, `sv`, `star_edge`) is `ui/frame.rs` and goal art `ui/goal.rs`.

## Level format
```
// comment
moves 20
colors 5            // 3-6, taken from: red orange yellow green blue purple
hard                // optional: labelled hard on the level start screen
goal red 12         // one or more goals: a colour and a count (at most 3 colours)...
goal clouds         // ...or a blocker: clouds frost ribbons jars stones brambles towers (clear them all)
goal seeds 3        // ...or star seeds brought down (needs a count)
// grid: . cell  # hole  1 2 3 gloom cloud layers  * star seed  & hex ribbon
//       r o y g b p mana jar of that colour  x hex stone  v bramble  T tower (2x2)
grid
#..1..#
..*&...
// frost (optional, same size as grid): . none  1 frost  2 deep frost  # hole
frost
#..11.#
.......
```
Element rules and the level-by-level plan: `design/levels.md`. `core` plays every blocker (`core/src/blockers.rs`; `Step` reports their hits, `Step.seeds` the seeds collected at the lowest open cell of their column, at most 2 live, and `Step.grew` a bramble growing after a move that cut none).
This is plain text, on purpose: it diffs cleanly in git and needs no extra library to read. `parse` rejects bad files and reports the line number.

## Difficulty
`win_rate(level, runs)`: a greedy bot plays `runs` games with different seeds and returns the fraction it wins. It's a rough, repeatable number, not a model of a human player. Calibrate it against your own play: if you find a level hard and the bot wins 60%, then "hard" means about 60%.

Run it with `cargo run --release --example winrate -- levels/*.txt`.

## Running it
- Desktop: `cargo run -p starshinesigils` (or `./play.sh`). Test keys work only in a test run (`SIGILS_BANK=n`, a memory-only save): **G** gives 10 moves, **K** previews the plants then the crystals (`SIGILS_PLANTS=1|2`), `SIGILS_BANK=n` starts with n (no save file), **P** sprinkles one of each power piece, **W** wins the level, **L** loses it. Press **E** to toggle the editor: click cells to make holes, and use the buttons for size, moves, colors and goals. **save** writes `levels/NNNN.txt`; **play** tests the level. The bot win rate shows at the top.
- Play log: every open, level start, swap and level end is appended to `events.log` (`app/src/log.rs`). On the phone a three-finger tap shows the stats screen (S on desktop). Uploads exist only in a build made with `SIGILS_RECEIVER=host:port` set (`build-android.sh` defaults it to the homeserver; `SIGILS_RECEIVER=` turns them off; desktop and CI builds set nothing, so have none). Every 5 minutes such a phone sends new lines to the receiver on the homeserver (`tools/receiver/`, over Tailscale), which keeps them in `~/sigils-receiver/events.db` (query with `ssh homeserver sqlite3 …` or DuckDB). Production moves to PostHog (`docs/adr/0002`). Desktop logs stay in `~/.local/share/starshinesigils/events.log`.
- Phone: `./build-android.sh` builds the debug APK and runs `adb install -r` (`--no-install` skips that). The levels are packed into the APK as assets, loaded `0001.txt`, `0002.txt`, … until one is missing (so don't skip numbers).

## Android build
`build-android.sh` does two steps: `cargo build --release --target aarch64-linux-android --lib` makes `libstarshinesigils.so` (copied to the gitignored `android/jniLibs/arm64-v8a/`, outside `build/` so `gradlew clean` keeps it), then `android/gradlew assembleDebug` packs it with the levels (assets) into a debug APK. Gradle is a plain Android application project with no Kotlin yet (ADR 0001).
- **Why a `lib.rs`:** miniquad's Java calls a `quad_main` symbol in the `.so`. `app/src/lib.rs` includes `main.rs` at the crate root on Android only (CI checks it with `cargo check --target aarch64-linux-android`), and `main.rs` exports `quad_main` there. Desktop is unchanged: `main.rs` is still the binary.
- **Java glue:** `android/src/main/java/quad_native/QuadNative.java` and `.../dev/pixie/starshinesigils/MainActivity.java` are copied from miniquad 0.4.11 (`java/` in the crate). Only the two placeholders (`TARGET_PACKAGE_NAME`, `LIBRARY_NAME`) were filled in, plus our bell methods (`scheduleBell`, `cancelBell`, `bellIntent`, each taking which bell), the two `BellReceiver.appInFront` lines in `onResume`/`onPause`, and the volume-key pass-through (top of `onKey`, `setVolumeControlStream` in `onCreate`), and `ResizingLayout.onApplyWindowInsets` padding by systemBars only, ignoring the IME (#640). After a miniquad upgrade, re-copy them and put those back.
- **Rust to Java:** `app/src/platform.rs` uses miniquad's own JNI plumbing: `attach_jni_env()`, the `ACTIVITY` global ref, and the `ndk_utils` call macros (the same path miniquad's clipboard takes). No extra crate, no native methods to register. `files_dir()` calls `getFilesDir().getAbsolutePath()` straight on the Activity; the bell calls our `MainActivity.scheduleBell(long ms, int which)` / `cancelBell(int which)`.
- **Save on the phone:** `save.json` in the app's internal files folder (`/data/user/0/dev.pixie.starshinesigils/files`, beside `events.log`). It survives app kills and reboots; `pm clear` or an uninstall wipes it.
- **The bells:** `focus_run::Clock::tick` works out when the two bells should ring (`Session::bells`: the focus's end and the break's end, while running and not paused; each its own alarm) and calls `schedule_bell`/`cancel_bell` only when that changes. So starting or resuming sets it; pausing, ending early or finishing cancels it; and each launch mid-focus sets it again (alarms don't survive a reboot or a force-stop). `scheduleBell` uses `setExactAndAllowWhileIdle(RTC_WAKEUP)`, not `setAlarmClock`: both need the exact-alarm permission, and `setAlarmClock` also puts an alarm icon in the status bar. The alarm fires `BellReceiver`, which creates the "Focus bell" channel and posts the notification, unless the game is on screen (it shows the finish itself).
- **Notification permission:** `POST_NOTIFICATIONS` is a runtime prompt on 13+. `scheduleBell` asks once ever (a `SharedPreferences` flag), the first time a focus starts, never at launch. Denied means no notification; the alarm still runs.
- **Location (weather nudge, #1473):** `ACCESS_COARSE_LOCATION` is a runtime prompt, asked only after Bumbleina's one yes / not now line (or Settings' "weather peek"). One Open-Meteo call a day off the render thread, coordinates rounded to 2 decimals and never stored; only the day's nice / not verdict is saved.
- **Testing the bell without waiting:** `am force-stop` cancels the app's alarms, so close the app with Home then `adb shell am kill dev.pixie.starshinesigils` (or swipe it away). To shorten a running focus, edit `start` in the save with `adb shell run-as dev.pixie.starshinesigils` while the app is closed, then relaunch so the bell is set again.
- **One-time setup on this machine:** user-level `rustup` in `~/.cargo/bin` with target `aarch64-linux-android`; NDK r25c at `~/Android/Sdk/ndk/25.2.9519653` (only its clang linker is used); SDK platform 35 and build-tools 36.0.0 in `~/Android/Sdk`; JDK 21 (system). The Gradle wrapper (8.10.2, AGP 8.7.3) downloads Gradle itself.
- **16 KB pages:** the script links with `max-page-size=16384`. Without it, Android 15+ phones show a "not 16 KB compatible" dialog on every launch.
- **Signing:** debug key only. The first install of this build replaced the old cargo-quad-apk app, which had a different key (uninstalled first).
- **Keystore backups:** `~/.android/debug.keystore` is backed up in the Vital-Records vault (`Android Keys/match3-android-debug.keystore`) and on the homeserver (`~/backups/android/match3-android-debug.keystore`).
- **Settings:** `minSdk 26`, `compileSdk`/`targetSdk 35`, arm64 only, package `dev.pixie.starshinesigils`.
- **Android Auto Backup** includes only the committed game save, `files/save.json`. Android 8–11 use `res/xml/backup_rules.xml`. On Android 12 and later, `res/xml/data_extraction_rules.xml` sets the same single-file policy for cloud backup and Android device-to-device transfer. This excludes `events.log`, its rotated copy and upload watermark, temporary save files, and device-local preferences. Physical backup and restore verification is tracked in #518. [Android Auto Backup rules](https://developer.android.com/identity/data/autobackup)

### The phone (for the bell, issue #16)
Pixel 47051FDAS0049C runs Android 17 (SDK 37). Checked by installing a build that declared both permissions:
- `USE_EXACT_ALARM` is **granted at install**, no prompt. It is meant for alarm and calendar apps, which a focus timer bell plausibly is. Play review may question it; sideloading doesn't.
- `SCHEDULE_EXACT_ALARM` is **not** granted at install (apps targeting 33+). It needs the user to switch on "Alarms & reminders" in Settings, via an `ACTION_REQUEST_SCHEDULE_EXACT_ALARM` intent.
- So declare `USE_EXACT_ALARM` and skip the permission screen (done; `scheduleBell` falls back to an inexact alarm if exact ones are ever revoked).
- Android 17's notification classifier filed the bell under the collapsed, low-importance "Suggested" bundle until it was tagged `CATEGORY_ALARM` (what clock-app timers use). With it, it posts at high importance on its own.

## Planned: the meta (decided 2026-12-09, not built yet)
Product rules: `PRODUCT.md` §5–6. Words: `GLOSSARY.md`.
- **`meta/` crate:** move bank, focus sessions, garden, Bumbleina, XP, rewards. It's pure and deterministic like `core`: the current time is passed in, randomness is seeded, and there's no I/O. A headless **month simulation** (for example, 3 pomodoros a day for 30 days) is the tool for tuning the economy.
- **Time:** a focus session is stored as timestamps (start, length, paused). Earned minutes are recalculated from the clock at launch and on resume, so Android killing the app loses nothing.
- **Save:** one JSON file (`serde`, allowed in `meta`, never in `core`) with a version number at the top. It's written after every change by writing a temp file then renaming it.
- **Run in progress:** `Save::run` (#633) keeps the level being played as seed + palette + opening pieces + move list. On launch `Play::resume` deals it again and replays the moves (core is deterministic); a run it can't replay (under 3 distinct colours, a bad gem or cell) is dropped. It is written in the same save write as the bank draw or satchel spend, and cleared in `pay_end` and on every NewPlay/NewLevel deal.
- **Content:** the plant table is a Rust constant in `meta` (`design/plants.md` is its source), so a typo is a compile error. The daily questions and Bumbleina's lines live in one plain text file in the assets. Levels stay as text files.
- **Copy:** every line uses placeholders (`{name}`, `{they}`, `{them}`, `{their}`, `{title}`, plus verb agreement). One fill-in function in `meta` handles them, unit-tested on the three pronoun presets and a custom set.
- **Desktop dev clock:** a dev key (F) speeds up the focus session's active time 60× by moving its start back, so timers, blooms and reunions can be tested in seconds. `Clock.now` stays real, so play stretches run at 1×. Desktop has no usage stats, so every minute pays.
- **Android: a Gradle/Kotlin wrapper** replaces cargo-quad-apk (`docs/adr/0001-gradle-wrapper-for-android.md`). Kotlin owns the phone, Rust owns the game. Rust calls a few JNI functions, each with a desktop stand-in:
  - `files_dir()`: where the save goes (desktop: `~/.local/share/starshinesigils`)
  - `schedule_bell(at, brk)` / `cancel_bell(brk)`: an exact alarm, then a notification
  - `foreground_log(from, to)`: which apps were in front, as text Rust parses (port Finch Bridge's `BridgeService` logic)
  - `open_usage_settings()`: the focus screen asks once, on screen; until access is granted, every minute pays

  Check which Android version the phone runs and whether exact alarms need a permission prompt when building the wrapper.

**Build order:**
1. **Wrapper spike:** today's game builds through Gradle and runs on the phone, with no new features. Uninstall the old app once first (different signing key; there's no save yet).
2. **`meta` crate** and the month simulation.
3. **Desktop screens:** creation, garden home, focus with the dev clock, and play wired to the move bank.
4. **Phone features:** bell, usage log, the usage-access card; then playtesting.

## Not built yet (on purpose)
Blockers, the shuffle animation, the garden home screen, the pomodoro timer, character creation. Each gets added when a level or screen actually needs it.
