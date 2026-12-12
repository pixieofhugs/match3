# Critic log: predictions vs Molly's verdicts

## Round 1, 2026-12-11 (six sheets, blind)
Predictions: `predictions-2026-12-11.md` (Claude vision subagent, in-context with `decisions.md`; no local VLM on the desktop yet).
Molly judges **without** reading the predictions; then fill in the table below.

Spot-checks before she judged (Claude, the generating session):
- **Wrong:** the critic said button, chanterelle, enoki and morel "all came out as the same spotted toadstool cap". They're distinct, and each matches its garden pal (`app/art/mushrooms/*-bloom.png`), which is the canon. Cause: it judged against real mushrooms, not the house designs. **Fix for the brief:** show it the source bloom for each harvest icon.
- **Right, and a real bug:** the "white dome under every cow, clipped sheep tops" on the made sheet. The guide's extra wool puffs crossed the 512 cell line. The sheet was re-cropped (cow 512x490, sheep from y=490).
- **Its candidate rule 10 (style):** flat vector, icon-like or pixel-art output that doesn't match the soft-shaded sticker look. It flagged this for the props, decor and charm-bench sheets. Worth testing against her verdict.

| Sheet | Critic top picks | Molly's picks | Agreement |
|---|---|---|---|
| shimmer | hen2, cow2, hive4, sheep1 | | |
| made | hen5, cow2, hive4, sheep4 | | |
| harvest | 7 of 18 usable | | |
| perfect | OV | | |
| props | potlid3, potbubble2, apron2, lanternoff2, lanternon1, bench2, benchcharms2; redo stove, stall, baskets, forge | | |
| decor | vane6, curtain4, paperlantern4, starlantern6 | | |
