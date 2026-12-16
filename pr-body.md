Closes #1317

Meditate, study and socialize replace water and breathe on the starter shelf (11 starters, cap still 12).

- Starters have explicit ids: stretch 2, walk 4, tidy 5, laundry 6, cook 7, read 8, make 9, work 10, meditate 11, study 12, socialize 13. Glyphs Meditate, Journal, Phone.
- Old saves: water (1) and breathe (3) stay with their history as plain, deletable items. The 3 new starters are added past the cap. An item already sitting on 11-13 moves to a free id, history and the running task following it. New fixture `v1_ten_starters` is the old layout; `v1_current` is the new one.
- `body_charm::defaults()` is its own list again (water sky 4, stretch sun 2, breathe amber 1, walk mint 3). Garland, journeys and break cues are untouched.
- task_lines: water/breathe sets dropped (generic now). New lines (start / end / care):
  - meditate: "let's sit still together~" / "mmm, so quiet and soft now" / "let your shoulders drop, i'm here"
  - study: "ooh, learning! i'll keep you company" / "look how much you took in" / "a tiny stretch, then back to it"
  - socialize: "a friend's voice, how lovely~" / "your heart's a little fuller now" / "take your time, i'm cheering quietly"

Gems (builder's pick): meditate sky, study rose-ish 0, socialize 1 (amber).

Note: a new save's garland still absorbs water and breathe as shown plain items, so it shows 13 items (over the cap, add refused until she hides one). A real first launch (water only) shows 12.

What to eyeball
- The three gem colours on the shelf.
- A first-launch save: is a full shelf (12) right, or should the garland's water hide?
- The socialize lines read like a friend call, in her voice.
