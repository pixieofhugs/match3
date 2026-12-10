# Android platform features: what the current stack allows

Fact-finding for the save file, pomodoro, bell and usage-stats features. Sources are the crate sources in
`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/` (abbreviated `MQ` = miniquad-0.4.11,
`MAC` = macroquad-0.4.16, `CQA` = cargo-quad-apk-0.1.4), the locked versions in `Cargo.lock`, and
`~/Projects/finch-bridge`. **[unverified]** marks anything not read in source or not tested on the phone.

## What miniquad gives a Rust app on Android (applies to every question)
- miniquad does **not** use NativeActivity. It ships a Java `MainActivity` template (`MQ/java/MainActivity.java`)
  and `quad_native.QuadNative` (`MQ/java/QuadNative.java`); cargo-quad-apk fills in the package and library name.
- The Rust side can call into Java. All of this is public under `macroquad::miniquad::native::android`
  (`MAC/src/lib.rs:147` re-exports miniquad; `MQ/src/native.rs:97,103`):
  - `ACTIVITY: ndk_sys::jobject`, a global ref to the MainActivity (`MQ/src/native/android.rs:86`, set at :560)
  - `attach_jni_env() -> *mut JNIEnv` (:316). Cheap to call repeatedly on the same thread.
  - `ndk_sys` re-exported (:15)
  - `#[macro_export]` JNI helpers at the miniquad crate root: `call_object_method!`, `call_void_method!`,
    `call_int_method!`, `call_bool_method!`, `new_object!`, `get_utf_str!`, `new_global_ref!` (`MQ/src/native/android/ndk_utils.rs`).
    miniquad itself uses them this way: `call_void_method!(env, ACTIVITY, "showKeyboard", "(Z)V", ...)`.
- Java code calling back into Rust needs `#[no_mangle] extern "C" fn Java_<pkg>_<Class>_<method>`. miniquad avoids
  the per-app package name by putting its natives in the fixed `quad_native` package. An app class in its own fixed package would work the same way **[unverified]**.

## 1. Save file
- Neither macroquad nor miniquad exposes a writable directory. `miniquad::fs::load_file` on Android only reads APK
  assets through AssetManager (`MQ/src/fs.rs:52-61`, `android.rs:708`). macroquad has no data-dir helper (grepped).
- The fix is a JNI call of about 10 lines: `ACTIVITY.getFilesDir()` → `File.getAbsolutePath()` → `get_utf_str!`. After that, plain `std::fs` works.
  Internal storage needs no permission and is removed on uninstall (Android docs: developer.android.com/training/data-storage/app-specific).
- A shortcut that skips JNI: hardcode `/data/data/dev.pixie.starshinesigils/files`. For the primary user this is the same
  place as `/data/user/0/...` **[unverified on this phone]**. It breaks on secondary users or profiles.
- `adb install -r` (what `build-apk.sh` does) keeps app data. An uninstall wipes it.

## 2. Pomodoro that survives backgrounding or kill
- Lifecycle path: the Java `onResume`/`onPause`/`onDestroy` methods call `QuadNative.activityOnResume/Pause/Destroy`, which become
  `Message::Resume/Pause/Destroy` (`MQ/src/native/android.rs:565-585`). Those arrive at `EventHandler::window_restored_event`,
  `window_minimized_event` and `quit_requested_event` (`android.rs:234-247`; the doc comments are at `MQ/src/event.rs:212-228`).
  `onStop` is not forwarded (it is an empty override in the template).
- In macroquad, its own Stage consumes these events. It pauses and resumes audio on Android (`MAC/src/lib.rs:826-860`) and queues
  `WindowMinimized`/`WindowRestored` for subscribers. To receive them, call `macroquad::input::utils::register_input_subscriber()`
  once, then call `repeat_all_miniquad_input(&mut handler, id)` every frame with a struct that implements
  `miniquad::EventHandler` (`MAC/src/input.rs:235-251`, `MAC/src/lib.rs:300-301`). They come in on the next frame,
  not synchronously.
- Whether frames keep running while the app is in the background is **[unverified]**. The loop at `android.rs:490-515` keeps
  calling `frame()`, but the surface is destroyed. Android can also kill the process without calling `onDestroy`.
  So write the save on every timer change, not only on pause.
- Design this implies: store the start time as Unix epoch time (`SystemTime::now()` or `miniquad::date::now()`) in the
  save, then recompute the remaining time at launch and on restore. The core crate rule still holds: the clock is read in `app`, never in `core`.

## 3. Timer-done bell while the game is in the background
cargo-quad-apk **does** allow custom Java, with limits.
- **`quad.toml`** next to any `Cargo.toml` in the resolved package set (`CQA/src/ops/build/util.rs:234-340`). Workspace
  members are included, so `app/quad.toml` should be picked up **[unverified; no crate on this machine uses one]**. The keys are:
  - `main_activity_inject`: a file with `//% IMPORTS`, `//% MAIN_ACTIVITY_BODY`, `//% MAIN_ACTIVITY_ON_CREATE`,
    `ON_RESUME`, `ON_PAUSE` and `ON_ACTIVITY_RESULT` sections, spliced into MainActivity (`CQA/src/ops/build/preprocessor.rs`)
  - `java_files`: extra `.java` classes. Paths must start with `java/` (`build.rs:162-170`). The strings
    `TARGET_PACKAGE_NAME` and `LIBRARY_NAME` are substituted.
  - `comptime_jar_files` / `runtime_jar_files`: jars for javac and dx
  - `java_services`: each one becomes `<service android:name=".." android:enabled="true">` in the manifest
- **The manifest is fixed text** (`CQA/src/ops/build.rs:541-563`). Through `[package.metadata.android]` it accepts only
  `[[permission]]` (name, max_sdk_version), `[[feature]]`, `application_attributes`, `activity_attributes`, `res`, `icon`
  and `assets` (`CQA/src/config.rs:495-513`). There is **no `<receiver>`, `<provider>`, `<queries>`, service intent-filter or
  meta-data**, apart from the services above.
- **Java is limited to the 1.7 language level, compiled against `android.jar` 30** (`CQA/src/ops/build.rs:236-262`). That means no lambdas, no Kotlin
  and no AndroidX, only plain framework APIs.
- A workable shape within these limits **[unverified, not built]**:
  - Add an injected `public void scheduleBell(long atMs)` on MainActivity. It calls
    `AlarmManager.setExactAndAllowWhileIdle` (or `setAlarmClock`) with `PendingIntent.getService` or `getForegroundService`
    for a `BellService` listed in `java_services`. That service creates a NotificationChannel and posts the
    notification, which plays the channel sound, then stops itself. Add a `cancelBell()` method too.
  - Rust calls `call_void_method!(env, ACTIVITY, "scheduleBell", "(J)V", at_ms)`.
  - You can't use a BroadcastReceiver because the manifest can't declare one. A dynamically registered receiver dies with the process.
  - Android 8+ restricts starting a background service. Whether an alarm's PendingIntent is exempt is **[unverified]**.
    `getForegroundService` plus `startForeground` within 5 s is the documented route. It needs the `FOREGROUND_SERVICE`
    permission (API 28+). Declaring a `foregroundServiceType` is only required at targetSdk 34+.
- Because targetSdk is 30:
  - `SCHEDULE_EXACT_ALARM` is not needed (it applies from targetSdk 31).
  - On Android 13+, an app targeting 32 or lower gets the notification-permission prompt automatically when it creates
    its first channel (developer.android.com/develop/ui/views/notifications/notification-permission).
  - The phone's Android version is **[unverified]**.
- Effort: about 60-100 lines of Java 7, plus 2 permissions and the JNI calls. The risk is the untested `quad.toml` path and debugging with
  javac 1.7 and dx.
- A cheaper partial option: in `onPause`, post an ongoing notification with `setUsesChronometer(true)` +
  `setChronometerCountDown(true)` (API 24). The user sees the countdown, but **no sound plays at zero**.

## 4. UsageStatsManager from Rust
- **How finch-bridge does it** (`finch-bridge/app/src/main/java/dev/pixie/finchbridge/BridgeService.kt`):
  - Permission: `PACKAGE_USAGE_STATS` with `tools:ignore="ProtectedPermissions"` (`AndroidManifest.xml:13`), granted by
    `adb shell appops set dev.pixie.finchbridge GET_USAGE_STATS allow` (the manifest comment) or under Settings → Usage access.
  - Check: `AppOpsManager.unsafeCheckOpNoThrow(OPSTR_GET_USAGE_STATS, myUid, packageName) == MODE_ALLOWED` (:171-172).
  - API: `UsageStatsManager.queryEvents(start, end)`, iterated with `getNextEvent(e)`. It keeps `ACTIVITY_RESUMED`,
    `ACTIVITY_PAUSED` and `ACTIVITY_STOPPED`, keyed by `package/className`. STOPPED also ends a session, because leaving through Recents can log
    STOPPED with no PAUSED (:183-193).
  - Interval logic, `FinchScreen.usedMs` (`FinchScreen.kt:75-85`): RESUMED opens a session for that key and PAUSED/STOPPED closes it. A close with
    no open, for a key seen for the first time, counts from the window start. Sessions still open count up to now.
  - `resumedSince()` (:221-225) is a simpler variant that lists the packages with an ACTIVITY_RESUMED in the window.
- **From Rust in this setup:** it is feasible.
  - Pure JNI works, but each step is a JNI call: getSystemService("usagestats") → queryEvents → `new UsageEvents.Event` → loop
    with getNextEvent/getEventType/getPackageName/getTimeStamp. That is roughly 80-120 lines of unsafe Rust.
  - Simpler: an injected Java method `String usageLog(long start, long end)` returns lines of `type pkg ts`. Rust makes one
    `call_object_method!` and parses the lines. That is about 25 lines of Java plus 15 of Rust, and the `usedMs` logic ports directly.
- Manifest: add `[[package.metadata.android.permission]] name = "android.permission.PACKAGE_USAGE_STATS"`. The template can't emit
  `tools:ignore`. That attribute only silences lint, and cargo-quad-apk runs no lint **[unverified]**.
- API levels:
  - `ACTIVITY_RESUMED`/`PAUSED`/`STOPPED` are API 29 names. RESUMED and PAUSED have the same values as `MOVE_TO_FOREGROUND`/`BACKGROUND`.
    Use the literal ints 1, 2 and 23, which compile against android-30.
  - `unsafeCheckOpNoThrow` is API 29, but minSdk is 26. Use `checkOpNoThrow` or guard on `SDK_INT`.
- The grant flow can be adb (as for finch-bridge) or `startActivity(new Intent(Settings.ACTION_USAGE_ACCESS_SETTINGS))` from the injected Java.

## 5. A Gradle/Kotlin wrapper hosting the .so
- **What the wrapper must replicate** (the contract is in `MQ/java/*.java` and `MQ/src/native/android.rs`):
  - `quad_native.QuadNative`, copied verbatim. The JNI symbols are `Java_quad_1native_QuadNative_*` (`android.rs:554-680`).
  - A MainActivity:
    - It calls `System.loadLibrary("<lib>")` and creates a SurfaceView whose holder callbacks, touch and keys go to `QuadNative`.
    - It calls `QuadNative.activityOnCreate(this)` after `setContentView`, and forwards onResume, onPause and onDestroy.
    - It provides the methods Rust calls by name: `setFullScreen(Z)V`, `showKeyboard(Z)V`, `getClipboardText`, `setClipboardText`.
    - `getAssets()` is used for asset loading, so the levels go into `src/main/assets/`.
  - The easiest route is to copy `MainActivity.java` (about 370 lines, already Java) as is. Gradle builds Java and Kotlin together.
  - Rust side:
    - A `cdylib` target exporting `#[no_mangle] pub extern "C" fn quad_main()` that calls `main()`. That is all `MQ/src/native/android/mod_inject.rs` does.
      cargo-quad-apk injects it and also flips `bin` to `cdylib` (`CQA/src/ops/build/compile.rs:163,225-232`).
    - The result is copied to `src/main/jniLibs/arm64-v8a/`, for example via `cargo-ndk` or `cargo build --target aarch64-linux-android` with an NDK linker.
    - Keep the `bin` target for desktop.
- **What it fixes:**
  - It drops Java 8, the build-tools-30/`dx` symlink SDK, targetSdk 30, the `Cargo.lock` v3 pin and the crate name ==
    package suffix rule (the library name becomes whatever `loadLibrary` says).
  - The NDK r25c binutils symlinks are probably no longer needed with a current NDK, and the `libunwind` RUSTFLAGS may not be either **[unverified]**.
  - The manifest becomes free-form: receivers, `<queries>`, providers. Kotlin and AndroidX become available.
- **What stays:** the rustup Android target and an NDK. The miniquad Java template must be re-synced by hand when miniquad is upgraded.
- **Already on this machine:** finch-bridge builds with AGP 9.5.2 (`finch-bridge/build.gradle.kts`), compileSdk/targetSdk 37,
  JDK 21 and SDK platforms 35 and 37.0. A wrapper can reuse that toolchain.
- **Effort:** roughly half a day to a day to reach parity, plus one-off debugging of NDK linking **[estimate]**. After that, the alarm and usage code is ordinary Kotlin.
- **Risk:** the first build may hit link errors (ndk-sys libraries such as log, android, EGL, GLESv3, plus whatever macroquad's audio backend needs). Whether audio
  needs `libc++_shared.so` is **[unverified]**.

## Option comparison (effort and risk only)
| | (A) cargo-quad-apk + JNI | (B) Gradle/Kotlin wrapper | (C) finch-bridge owns focus/usage |
|---|---|---|---|
| Save file | JNI getFilesDir, small | Same Rust code; or pass the path from Kotlin | Same as A or B |
| Pomodoro recompute | Rust + lifecycle subscriber | Same | Bridge times it; the game only reads results |
| Background bell | Java 7 inject + `java_services`, no receivers; untested `quad.toml` path | Plain Kotlin AlarmManager + receiver | Bridge already posts notifications; it would need its own timer UI or a Focus Friend tie-in |
| Usage stats | Injected Java + JNI; new grant for the game | Kotlin, port `usedMs` directly; new grant | **Already granted and coded**: usage access, `usedMs`, and Focus Friend focus seconds via `FocusListener.kt` (SharedPreferences `focus-sec-<day>`) |
| Toolchain | Keeps the fragile 2022 stack | Replaces it with the stack finch-bridge uses | Doesn't change the game's toolchain |
| Effort | Low-medium (about 150 lines Java+Rust) | Medium (about 1 day up front, then easy) | Medium: bridge-side export plus the game-side read |
| Main risk | quad.toml/inject untested; Java 7, dx, targetSdk 30 limits; background-start rules for the service | Initial NDK link and packaging debugging; template drift on miniquad upgrades | **Cross-app handoff**: the game targets API 30, so package visibility applies, and A cannot add `<queries>` or a `<provider>` to the game manifest. Reading a bridge ContentProvider or explicit intent from the game is therefore **[unverified/likely blocked under A]**. Scoped storage blocks a simple shared file. Workable without that: a network round-trip (the bridge already writes the Habit Log sheet; the game would need INTERNET and an HTTP crate), or doing C together with B. |

Not checked: the phone's Android version, whether frames run while paused, and anything built or run on a device.
