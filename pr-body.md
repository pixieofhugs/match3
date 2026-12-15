Closes #1138

The spare-sparks finale is now a show: leftover moves become clearers that fire with cascades.

- **Starfall:** one spark per leftover move flies from the moves orb (orb counts down) to a plain gem on a *clone* of the won board (`Finale` in app/src/main.rs). On landing it becomes a Row/Col clearer, alternating. 0.12 s apart, 12 conversions max; extra sparks land on an already-made clearer.
- **Fireworks:** after a 0.35 s hold the clearers fire one at a time in landing order (tracked through falls), through the existing Pop/Fall phases, so `clearer-fires`, bursts and cascades are the normal ones. Cascade-made clearers fire after, in board order. A 0.5 s rest, then Win.
- New `Game::finale_fire` in core/src/items.rs (wave + cascade, no `over()` check), with a core test that the original game is untouched.
- Pay is unchanged: credited before the finale. The finale never touches the save, goals, mana, seed count or gauge tally.
- Tap, 6 s total, or calm skips to the settled board. Spare 0 has no finale.

Shots: design/shots/1138/ (`tools/shotrun/finale_1138.sh`, level 3, 16 moves left).

Assumptions: fires are spaced by the Pop+Fall phases (about 0.8 s each), not a strict 0.22 s, since phases run in sequence; past 12 sparks there is no extra brighter glow, the spark just lands on a made clearer. The 6 s cap snaps any unfired clearers off silently.

## What to eyeball
- Sparks turning gems into clearers, count on the orb dropping
- Clearers going off one at a time with cascades; does it feel long enough, not too long?
- Tap skips straight to Win
- Win's mana/seed totals match `end ... moves_left=N`
