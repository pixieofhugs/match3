Closes #146

All five follow-ups from #136.

- `focus::ran_out(prev, now, ended)` is now a pure fn, and the clear rule is `screen::keep_ran_out`. Tests cover the Focusing → Done skip, End early, and clearing on FocusDone and BreakOver.
- `Clock` keeps the last tick time. A gap over 2s (`focus::backgrounded`) closes the open away span at that last tick (`Session::close_away`) before `look`, so backgrounded minutes pay. Tested.
- `break_over::due` returns None while `save.roll_due()`, so the sealed bonus can be tapped. Tested.
- Dev clock: `Clock.now` is real. The F key moves the session's `start` back instead, while not paused or ended, so pauses, `ended` and `away` are never in the future. The old start self-heal stays for saves from before this change. Desktop only.
- "focus-complete" plays when a transition to FocusDone happens with `ran_out` set, from any screen. End early doesn't set it, so it stays quiet.

`bros check`: PASS (cargo test, clippy).

## What to eyeball
- Phone: start a focus, open the Herbarium, lock or background the phone for a few minutes, come back. Those minutes should pay, not wander.
- Phone: let focus run out while on Main or the Herbarium; the chime plays and totals show. Tap End early; no chime.
- Desktop: press F during a focus, pause, relaunch at 1x. The timer is sane and the pause isn't in the future.
- Finish a session with an unbroken seal and a break that ends: the seal is tappable, not hidden by the card.
