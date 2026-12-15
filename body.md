Closes #1135

The first break now sends her off the screen: no "play with me?", and the lockets wait for the seal (option A from the issue).

- Copy: "break time! / back to your body?" and, for an early finish, "that's okay! / stretch with me?". Bloom and level-up lines unchanged.
- While the seal is uncast, all three lockets are dimmed (new `Locket::dim`: no glow or ring, face veiled). A tap on one pulses the seal and shows the guide hand for 2 s; it goes nowhere. Cloud taps still work.
- While the garden hasn't woken (#1132), the big centre is play and the "garden" locket isn't drawn. Old saves are unaffected.
- The post-cast cue screen is untouched. The early-finish line may never show on screen; I added no path for it.
- Shots: `tools/shotrun/break_1135.sh`, in `design/shots/1135/` (ladder and old save; before, nudge, after).

Tests: `cloud_says` tests updated; `cargo test` and clippy pass.

Overlap: #1158 and #1159 also edit focus_done.rs; expect a small rebase around the lockets block.

What to eyeball:
- ladder-before.png: the lockets read as dim and unreachable, and there is no garden locket.
- ladder-nudge.png: the seal pulses after tapping a dim locket.
- old-before.png: garden locket drawn but dimmed.
- ladder-after.png and old-after.png: lockets lit after the cast.
- The labels under dim lockets stay bright. Is that fine?
