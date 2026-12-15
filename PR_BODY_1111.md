Part of #1111

Adds `pub const NEVER: f64 = -9.0;` in `ui/state.rs` and swaps the "never happened" timestamps in the listed files.

**Swapped (3):** `onboard.rs` `swapped` and `breathed`; `parts.rs` shelf `seen`. All are used as `now - x`, so I kept the const rather than `Option<f64>`.

**Left alone:**
- `reunion.rs:12` `TAPPED` is `f32` and really means "never". Kept the f32/f64 split as asked, so it stays `-9.0`.
- Every `-9.0` in `runes.rs`, `ui/icon.rs`, `records.rs`, `house_map.rs` and the `parts.rs` bar offsets is a path coordinate, not a timestamp.

No behaviour change. `cargo test -q` and `cargo clippy --workspace -q -- -D warnings` pass.

**Files still left** (other open PRs touch them): `main.rs`, barn, caves, `focus_setup`, garden, kitchen, `control.rs`, `focus_done`, plus the `reunion.rs` f32 case.

## What to eyeball
- `NEVER` doc comment and placement in `ui/state.rs`.
- Agree that `reunion.rs` `f32` stays a literal for now.
- The three swaps read the same as before (`onboard.rs:28`, `parts.rs:506`).
