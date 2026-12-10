Follow-ups from the reviews of #170 and #174. Each decision is recorded on its issue.

Closes #176
Closes #178

**#176**
- The full-energy gift pool filters by rarity only (starlit 3 : moonkissed 1) at every level. `seed_open` is dropped, so a level-1 save gets starlit or better, as PRODUCT.md says. `gift` no longer takes a level. The old per-level test is now a level-1 save fed 40 gifts.
- `design/ui/README.md` Feed row now reads "Feed stays open; close → Main". No code change.

**#178**
- `Save::from_json` seeds `reached = wins.min(KINGDOM_LEVELS)` when `progress` exists with no `reached` key, so it runs once. Meta can't see the level files, so `KINGDOM_LEVELS = 100` is a const in `xp.rs` with a `shortcut:` note.
- `Save::can_answer(day)` is the predicate `answer` uses. Main's `ask` and the Journal's answered/open branch use it. The answered box is empty if the clock is set back.
- The Journal keeps the draft, and skips the write, when `answer` returns None.
- Item 3 is #181, and is not in this PR.

`bros check`: PASS. New tests cover the gift at level 1, the `reached` seed, and `can_answer`.

**What to eyeball**
- Set the clock back a day: Main offers no question, and the Journal shows the answered box with no text and no Answer button.
- Level-1 save, full energy: the gift is Pumpkin or Glowcap.
- Open an old save (`progress.wins` set, no `reached`): the kingdom beads match wins, capped at 100.
- Feed still stays open after feeding.
