# Android builds through a Gradle/Kotlin wrapper, not cargo-quad-apk

The game needs phone features that a bare macroquad app can't reach comfortably: a timer bell while the app is closed, app-usage stats to spot wandered minutes, and a writable save directory. cargo-quad-apk could inject Java through `quad.toml`, but only Java 7, with a fixed manifest and an untested path, and it would keep the fragile 2022 toolchain (Java 8, build-tools 30, target SDK 30, Cargo.lock v3, the crate-name rule). We chose a small Gradle/Kotlin project that hosts the Rust `.so` and copies miniquad's `MainActivity`/`quad_native.QuadNative` as they are. Kotlin does only platform work (bell, usage log, files dir); all game logic stays in Rust. Facts behind this: `research/android-platform.md`.

## Considered options
- **Stay on cargo-quad-apk + JNI:** least work up front, but every limit above stays.
- **Finch Bridge owns focus timing:** it already reads usage stats, but Android 11 package visibility likely blocks handing results to the game, and it breaks "all in one app".

## Consequences
- Upgrading miniquad means re-syncing the copied `MainActivity.java`.
