Closes #1132

Child 1 of epic #1131.

## API for #1133 #1134 #1135 #1136 #1085 (`meta/src/wake.rs`)
- `wake::woken(&Save, Wake) -> bool`: hide a thing until true. Always true on old saves.
- `wake::due(&Save, Wake, day) -> bool`: the row's condition.
- `wake::take(&mut Save, Moment, day) -> Option<Wake>`: first due, unwoken wake allowed at this moment; marks it; at most one per call. `Wake::line()` is her line (None = silent).
- `Wake`: Moon, Garden, Feed, Journal, House, Ward. `Moment`: Main, FocusDone.
- `Save::fresh()` = `new()` with `ladder: true`. `Save::new()` stays ladder-free.

## What changed
- Save gains `ladder`, `woke`, `moon_day` (serde defaults, no version bump). v1_current fixture gets the two new keys; a pre-ladder fixture test proves all wakes done.
- `store::load` NotFound gives `Save::fresh()`. `SIGILS_BANK=n SIGILS_LADDER=1` does the same on desktop.
- `next_step` ignores Garden/Feed things until woken.
- main.rs calls `take` once when mode changes into Main or FocusDone (skipped on FocusDone while level-up news waits), writes the save, logs `wake`.
- Main shows the line in her thought bubble for 3 s.

## Not here
Locket glow and guide hand, the FocusDone cloud line, and Caves are for #1133/#1135/#1134, where the lockets get hidden. Until then a woken Ward line is marked but not shown.

## What to eyeball
- `SIGILS_BANK=50 SIGILS_LADDER=1`: Main after a first focus says nothing, then "i found seeds while we played!" on the next Main visit.
- Plain `SIGILS_BANK=50`: no change.
- next.rs guards read right.
