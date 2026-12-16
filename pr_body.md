Part of #1265

DONE
- (#1268) `line` doc reworded; `show`/PICK doc says what it does (making `show` set PICK only for shimmer is a behaviour change, left)
- (#1289) tray test: dish_want case added
- (#1275) garden `plot_at`: front box cut only inside back boxes' x spans (local fn); bed test samples up = 100
- (#1282) pet hearts start at the plant's drawn middle for its stage
- (#1275) barn lantern hit-test 16 px, flank test added
- (#1275) homecoming stall_back: bale + dust back (BALE_STRAW, EMBER restored); icon_shapes.allow barn.rs 23 -> 26
- (#1275) front-row lanterns hang 110 (was 150) in a two-row barn
- (#1275) `tap_act(Stall) -> Act`, `queue_at` tested (two collects 0.08 s apart)
- (#1286) herbarium barn ribbon lock level + "the barn wakes at moon N"

STALE
- (#1243) shimmer reduced-motion: already inside `shimmer`, no per-caller check left

SKIP
- (#1268) bed_plots stagger: lives in `place::rows` (place.rs, shared with the barn, not mine)

Shots: design/shots/followups-1265/ (four.png, home.png, garden.png). No 4-plot SIGILS_POTS shot, since the stagger is skipped.

What to eyeball
- four.png: front lanterns now hang at the back row's foot level, over the back baskets. Better or worse than before?
- home.png: bale at right, dust only when lit.
