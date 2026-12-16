Part of #1265

DONE
- #1286 luck.rs odds_lines: handmade folded into the rare line (rare + handmade), pity line now says "a grown crystal always comes within 60 gifts"; two tests updated (16% / 8%).
- #1287 fixture meta/tests/saves/v1_bowl25 (pre-#1287 v1_current, 46 dishes) + load/round-trip test.
- #1287 controls_only_in_kit: added `wander::blocked(l, g, 0, 1)` (skipped) and `control::tapped(r)` (counted); expect 5.
- #1288 text_401.sh: SIGILS_SCREEN=cast.
- #1258/#1272 stop_nudge `shows` doc reworded (parenthetical on `card` dropped).
- #1272 bank_empty test: minutes = 25 before the second take, asserts it stays 25.

STALE (already on master)
- #1258 OutOfMoves/OpenFocus route test (screen.rs:504); `(Win, Garden, _)` arm is already gone.
- #1258 break_over module doc already says play or focus once.
- #1270 want(10) -> take_want test (bank_empty) exists; screen.rs OpenFocus doc already says "focus plates"; PRODUCT.md already says 10 XP.
- #1267 xp.rs: non-zero lost/par_run round-trip, par x3 and won(7) clears lost all exist.
- #1243 dev.rs SIGILS_SEEN doc already reworded.

SKIP
- #1258 ladder-save nudge test: `shows` never reads the save; the change lives in frame.rs/main.rs.
- #1243 the same claim at main.rs (not my file).

What to eyeball: the odds sheet wording (a gift is now "N% a grown crystal", handmade no longer named); deleting the pity-line mention of "something they made".
