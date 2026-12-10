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
app/                starshinesigils: macroquad binary, play mode + editor mode (desktop only, press E)
  src/jewel.rs      piece art: procedural sigils (glowing shape, star edges, rune inside), stardust, idle clocks
app/fonts/          Fredoka (SIL OFL, licence beside it), compiled into the binary
design/             art direction notes: sigils.md (current pieces), runes-v1.md (earlier outline runes)
play.sh             rebuild + launch desktop (the Omarchy launcher entry runs this)
build-apk.sh        builds the Android APK and installs it on the connected phone
```

## Rules that hold everywhere
- Power pieces follow the genre standard: 4 in a line makes a Row/Col clearer (perpendicular to the match), an L or T makes a Bomb (3x3), 5 in a line makes a Star (swap with anything: clears that colour). Power pieces caught in any clear go off too. Swapping two power pieces combines them (line+line cross, line+bomb 3 rows+3 cols, bomb+bomb 5x5, Star+power converts that colour, Star+Star clears the board). All in `core`, tested there.
- **`core` is pure and deterministic.** The same level, seed and swaps always give the same board. That makes the bot, the tests and future replay files all possible. Never call the system clock or a global RNG in `core`.
- **The renderer only animates.** `Game::swap` returns `Vec<Step>`, one per cascade wave (`cleared`, then `falls` as (from, to), then `spawned`). The app plays these back and then draws `game.cells`. Game logic never lives in `app`.
- **Cells are row-major indices** (`i = y * w + x`) everywhere.
- **Gravity passes through holes.** Gems drop to the lowest open slot in their column, ignoring holes, so every part of a shaped board refills.

## Level format
```
// comment
moves 20
colors 5            // 3-6, taken from: red orange yellow green blue purple
goal red 12         // one or more
grid
#.....#             // . = cell, # = hole
.......
```
This is plain text, on purpose: it diffs cleanly in git and needs no extra library to read. `parse` rejects bad files and reports the line number.

## Difficulty
`win_rate(level, runs)`: a greedy bot plays `runs` games with different seeds and returns the fraction it wins. It's a rough, repeatable number, not a model of a human player. Calibrate it against your own play: if you find a level hard and the bot wins 60%, then "hard" means about 60%.

Run it with `cargo run --release --example winrate -- levels/*.txt`.

## Running it
- Desktop: `cargo run -p starshinesigils` (or `./play.sh`). Test keys: **P** sprinkles one of each power piece, **W** wins the level, **L** loses it. Press **E** to toggle the editor: click cells to make holes, and use the buttons for size, moves, colors and goals. **save** writes `levels/NNNN.txt`; **play** tests the level. The bot win rate shows at the top.
- Phone: `./build-apk.sh` builds the APK and runs `adb install`. The levels are packed into the APK as assets, loaded `0001.txt`, `0002.txt`, … until one is missing (so don't skip numbers).

## Android build (why `build-apk.sh` looks odd)
`cargo-quad-apk` 0.1.4 expects a 2022 toolchain. Each item below is set up once on this machine:
- user-level `rustup` in `~/.cargo/bin` (target `aarch64-linux-android`), alongside Arch's `rust` package
- NDK r25c, with symlinks inside its `llvm/prebuilt/.../bin`: `aarch64-linux-android-ar` → `llvm-ar`, `-readelf` → `llvm-readelf`, `-ld` → `ld.lld`. `RUSTFLAGS -L` points at the NDK's `libunwind.a`.
- Java 8 (Temurin, in `~/.local/share/jdk8`), because it reads `rt.jar` and runs `javac -source 1.7`
- `~/Android/quad-sdk`: a symlink view of the SDK holding only build-tools 30.0.3 (the last with `dx`), because the packager always picks the newest build-tools. Builds against platform 30 (target SDK 30), since old `aapt` can't read newer platforms.
- `Cargo.lock` is kept at format v3, because the packager bundles Cargo 0.62.
- The crate name must equal the last part of `package_name` (`starshinesigils`), or the app crashes on launch with `UnsatisfiedLinkError`.

If this toolchain ever breaks for good, the alternative is `cargo-apk` or a Gradle wrapper around the `.so`.

## Not built yet (on purpose)
Specials (rockets, bombs, color bomb), blockers, the shuffle animation, merge meta, mana/Habit Log adapter, save files. Each gets added when a level or screen actually needs it.
