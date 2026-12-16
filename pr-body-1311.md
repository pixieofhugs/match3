Closes #1311

Barn lantern follow-ups from wave 1301.

- `lantern_at`: front-row drop 110 -> 80. The glass now hangs between the back baskets' feet and the front animals' heads (about back foot +25 mock px). The issue said "foot -70", but that is above the back baskets, so I measured from the shot instead. No posts needed.
- `tapped_at`: `a_lantern_ring_does_not_steal_the_back_animal_s_flank` now also taps each back basket's left and right rim (basket_at +/- 19*sc). They pass with no radius change, because the lantern is now about 35 px lower than the basket. The old "hangs lower" assert is now "hangs between back feet and front heads".
- `design/shots/followups-1265/four.png` reshot with `tools/shotrun/barn_stage_1263.sh` (SIGILS_BANK=50, hidden special workspace). I looked at it: the front lanterns now sit just over the Hums and Nimbus, under the back baskets, so they read as the front row's. Nimbus's ring still brushes Clover's name tag a little.
- `bed_plots` stagger: already done by #1323 (`place::rows` shares the stagger out via `mean`). Nothing to do.

`cargo test` and `cargo clippy --workspace -D warnings` pass.

**What to eyeball**
- Four animals in the Barn: do the lower lanterns read as the front row's?
- Tap the right edge of Pip's and Clover's baskets: collects theirs, not the lantern's stall.
- Does Nimbus's lantern ring crowd Clover's name tag too much?
