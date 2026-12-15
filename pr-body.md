Part of #577

Wires the coop study (#1067, #1117) to `meta::research` and makes it the real Research screen.

- **Start:** the plate calls `Research::start` (6 sky, saved). On failure it shows a why-not line.
- **Progress:** drawn from the tube's saved minutes (`Save::settle` credits them). The in-memory sky, minutes and scroll state are gone. The trace animation is untouched.
- **Finish:** `credit` learns the blueprint once; the book locket and "build the coop" read the save.
- **Colour:** already sky (cost, tube, ring, gem, blueprint). Only the decorative petal jars stay rose, violet and sky.
- **Entry:** the House research spot was "soon". It now opens a new `Screen::Research` (route, Back, tour, tests).
- **Test hooks:** the "preview focus" plate shows only with SIGILS_BANK and SIGILS_RES=coop. New SIGILS_STUDY=n and SIGILS_POUR=n seed shots (test runs only).
- **Scope:** only the coop has art. Stall, Hive and CloudPen stay out of the picker.

Left for #577:
- The Barn's real footprint hook. "build the coop" still opens this screen's own footprint, since #448's Barn does not read `Research::learned`.
- The second tube sleeps at "moon 5" and is not yet wired to start studies.

Shots: `design/shots/577/` (0 min, 25 min, done). `tools/shotrun/research_577.sh` retakes them.

## What to eyeball
- House attic spot opens the study; Back returns to the House.
- Pour with under 6 sky says why; with 6 it spends them and the tube fills.
- Real focus minutes (not the preview) draw more blueprint on return.
- Done: pulse, "blueprints · 1", "build the coop".
