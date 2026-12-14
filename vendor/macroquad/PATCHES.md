# Local patches to macroquad 0.4.16

This is macroquad 0.4.16 from crates.io, wired in with `[patch.crates-io]` in the root `Cargo.toml`.
The first commit that added it is the untouched crate, so `git diff` against that commit shows every change.

## Font atlas uploads only what changed (#314)

`src/text/atlas.rs`: `cache_sprite` grows a dirty rect around each new glyph. `texture()` uploads that rect with miniquad's `texture_update_part`.
It uploads the whole atlas only when the atlas grows.
Upstream re-uploaded the whole atlas (1-16 MB) for each string that had a new glyph, so a pop-up's first frame could push 70 MB to the GPU.

`src/text/atlas.rs`: a glyph that fits the row only without its 2 px gap now starts a new row.
Upstream grew the whole atlas instead (a 4-64 MB upload), and since regrowing re-packs glyphs in hash order, how big the atlas got changed from run to run.

`src/lib.rs`: `#![allow(warnings)]`, so upstream's own warnings stay quiet as they did from crates.io (not for upstream).

## `Font::has_glyph` (#842)

`src/text.rs`: `has_glyph(c)` asks fontdue whether the face has a glyph for `c`, so the game can draw a missing letter in another face.
Not offered upstream.

Upstream status of the atlas change: not yet offered; Molly's call.

To upgrade macroquad, copy the new version over this folder and re-apply the patch above, or drop it if upstream has fixed this.
