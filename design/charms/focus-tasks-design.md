# Focus on what you're doing: tasks + "her magic" Charms page (grilled with Molly 2026-12-15)

Status: design SETTLED (every question answered). Molly loved the page mock ("YES That's what we are talking about!").
NOT FILED YET: the last step was to confirm the split below and then file detailed ready-for-agent issues.
Mocks: .bug-bot/mocks/focus-task-setup-and-sheet.png (Focus setup + sheet), .bug-bot/mocks/charms-her-magic-page.png (Charms page; source charms3.py).
Builder must make it shiny and magical like the focus screen, not a settings sheet or dashboard.

## Decisions
- Purpose: all three. Setting an intention, Bumbleina talking about the task, and a record. A weekly "you did all these good things" recap is a SEPARATE future feature that reads the record.
- Optional: "just focus" is the default. The chip remembers the last pick.
- Every task pays the same.
- Every player (not only the personal mode).
- ONE shared list (charms and tasks are the same items). Any item can be the focus task or a charm. Starter shelf for new saves (10): water, stretch, breathe, walk, tidy, laundry, cook, read, make, work. Existing saves get the 6 new items added. Cap 12. Add your own, rename, hide; starter items can't be deleted. The edit card has name, icon, a "moving" toggle and hide.
- Icons: check the existing Glyph set for a good match first, otherwise draw new vector glyphs in the same line style.
- Record: every session stores its task + minutes paid + day, forever. A ticked charm = 1 minute of that item. Sessions and ticks go into one per-item history. Pay is unchanged.
- Focus setup:
  - A "we're doing" chip under the spell. The chip AND the charm garland ("along the way") both open the shelf sheet.
  - In the sheet: LONG HOLD (gold ring fills ~0.5 s, sparkle + buzz) makes an item the focus. SHORT TAP attaches or removes it as a charm (blue tick). A 5th charm shakes the item and Bumbleina says "4 is plenty! ✨" (limit 4). A pencil button = edit mode (items wiggle, a tap opens the edit card). It closes with a swipe down or the "done" plate.
  - Picking a task jumps the minutes (animated) to that task's remembered length. Moving tasks (tidy, laundry, cook, or any marked moving) skip face-down. The focus task is hidden from that session's charm row.
- Tutorial: shown, not told, the first time the sheet opens. A ghost hand holds "tidy" ("hold: our focus"), then taps "water" ("tap: along the way"). It plays once and can be skipped. The two captions stay as tiny labels for ~3 opens.
- Bumbleina: written lines per preset task (start, end, and about 1 in 3 mid-session care lines). Custom tasks get generic lines only. She NEVER says player-typed text (screenshot risk).
- FocusRun: the task icon + name inside the orb under the minutes. Charms unchanged.
- "Done!" early finish: later, not now.
- Ladder: the task chip and the Charms locket wake together after the 3rd full session, at the next Main visit after the Ward. Line: "your charms live here now ✨".
- Main: a Charms locket REPLACES Feed.
- Charms page "her magic" (mock 3):
  - Her magic orb in the centre with Bumbleina floating on it. Its fill is this week's light.
  - The inner ring holds the quick charms; the outer ellipse holds the tasks.
  - Each item that has minutes pours a coloured light stream (wider = more) into the orb.
  - Lockets fill with colour and stars and glow. Unused items "rest" with a twinkle and are never greyed out.
  - The journey (#1085) is a constellation across the top sky: walked stars lit, the next one twinkling with its step text.
  - Minutes show only on tap (a card for the last 7 days). The window is the last 7 days; no streaks, goals or comparisons.
  - Ticking a charm here outside a focus logs it and walks journeys, but pays NO mana.
  - Animate it: the streams flow, the orb surface waves, the lockets breathe.
- Feed moves into the House: a table in the kitchen. The House wakes at the FIRST HARVEST with only that table ("come eat with me! ✨"). Cooking and research wake at their current points.

## Proposed issue split (Molly hadn't confirmed yet)
1. Epic: focus on what you're doing
2. Shared shelf + session task + history record (meta, migration)
3. Feed to the kitchen table; House wakes at first harvest
4. Focus setup chip + sheet + tutorial (needs 2)
5. Bumbleina task lines + task in the FocusRun orb (needs 2)
6. "her magic" Charms page + Main Charms locket (needs 2, 3)
