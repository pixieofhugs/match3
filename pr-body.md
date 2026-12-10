Follow-ups from #39 and #78, checked against master.

Done:
- `tools/art/split_hair.py`: deleted the unused `near_purple` and fixed the stale "lines count only where they outline hair" comment.
- `meta/src/sim.rs`: the `seed | 1` at line 80 is gone, and line 102 already used `seed * 2 + 1`. The play-roll seed (line 103) still collapsed pairs, because `| 1` after the multiply merges seeds. It is now `(seed * 2 + 1) * golden`, which is odd and bijective, so every seed gets its own sequence.

Skipped (already shipped or settled):
- #39 ARCHITECTURE.md: the Rig screen is already in the Screen list (line 37) and in the app line (line 14).
- #78 level model: owner decided to keep it (25 moves, 70% win, a quarter refunded), so the model is unchanged.

`bros check`: PASS.

Closes #39
Closes #78

What to eyeball:
- The sim headline numbers shift slightly, since play rolls now use different sequences. Check they are still near the old ones.
- `split_hair.py` was not run (no art tools); the change only removes a dead line and a comment.
