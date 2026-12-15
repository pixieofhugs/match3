# Local patches to miniquad 0.4.11

This is miniquad 0.4.11 from crates.io, wired in with `[patch.crates-io]` in the root `Cargo.toml`.
The first commit that added it is the untouched crate, so `git diff` against that commit shows every change.

## Android stops spinning with no surface (#997)

`src/native/android.rs`: `frame()` clears `update_requested` whether or not a surface exists.
Upstream cleared it only when it drew. The game's `next_frame()` requests the next frame on every visible frame, so after `SurfaceDestroyed` the flag stayed set, `blocking_event_loop` never blocked, and the event loop spun in the background.
Resume still draws: macroquad's `window_restored_event` and `resize_event` (sent after `surfaceChanged`) both request a frame.

`src/lib.rs`: `#![allow(warnings)]`, so upstream's own warnings stay quiet as they did from crates.io (not for upstream).

Upstream status: not yet offered; Molly's call.

To upgrade miniquad, copy the new version over this folder and re-apply the patch above, or drop it if upstream has fixed this.
