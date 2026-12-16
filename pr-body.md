Closes #1317

Meditate, study and socialize replace water and breathe as starters (11, cap 12). Ids are explicit: stretch 2, walk 4, tidy 5, laundry 6, cook 7, read 8, make 9, work 10, meditate 11, study 12, socialize 13.

- Old saves keep water (1) and breathe (3) with history as plain deletable items; the 3 new starters are added past the cap. An item already on 11-13 moves to a free id, history and the running task following. `v1_ten_starters` is the old-layout fixture.
- `body_charm::defaults()` is its own list again; garland, journeys and break cues are untouched.
- New lines (start / end / care):
  - meditate: "let's sit still together~" / "mmm, so quiet and soft now" / "let your shoulders drop, i'm here"
  - study: "ooh, learning! i'll keep you company" / "look how much you took in" / "a tiny stretch, then back to it"
  - socialize: "a friend's voice, how lovely~" / "your heart's a little fuller now" / "take your time, i'm cheering quietly"

Deviation: a new save's garland still absorbs water and breathe as shown items (13, over the cap); a real first launch shows 12.

What to eyeball
- Gem colours (meditate 4, study 0, socialize 1).
- Is a full 12-item shelf on first launch right?
