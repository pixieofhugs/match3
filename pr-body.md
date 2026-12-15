Closes #1137

Onboarding Cast beat: the big orb is the play button.

- The spell circle's orb is a tap target that fires `Event::OpenLevel`. The small rose play locket is gone.
- While it waits the orb breathes (scale 1.0 to 1.04, 2 s period) with a soft pulse on the cream rays.
- After 1.5 s on the beat the guide hand taps it, same hand as the Breathe beat.
- `say::GO` ("cast our first spell") is now a white Body label under the circle at the old whisper height.
- The rate line is cut, and `say::RATE` is deleted (nothing else used it).

Notes
- The tap uses `control::tap(rect, None).tapped`. `control::tapped(` would grow `app/tests/raw_taps.allow` for onboard.rs, which may only shrink, so I did not touch the allow file.
- The shot (`design/shots/1137/cast.png`) shows the "your moves are waiting" variant, because the SIGILS_BANK save counts as already gifted. The fresh-save "60 moves" text is not shown; the orb, label and hand are the same.
- The "1.5 s idle" is time since the beat opened, not since the last touch.
- `cargo test -q` and clippy `-D warnings` pass.

What to eyeball
- Tapping anywhere on the orb opens level 1 (fresh save dir, so the 60 moves shows).
- No small button at the bottom and no "1 minute of focus = 1 move".
- The breath and ray pulse are soft, not jumpy.
- The hand appears after about 1.5 s and does not hide the move count.
- The label sits well under the circle.
