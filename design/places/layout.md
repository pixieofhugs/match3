# Place screens: layout for the art (Garden, Kitchen, Barn, Caves)

Round 1 of the UI design pass. It answers the asset catalogue's "what I need placed" table (`design/art/circle-assets.md`, branch `design-assets`). Prototype: branch `design-places`, `app/src/screens/places_takes.rs`, run with `SIGILS_SCREEN=feed SIGILS_PLACE=garden|kitchen|barn|caves`. Shots: `design/shots/places/`. Nothing here is approved yet.

## One shape for all four places
Every place uses the same layout, so a player who learns one has learned all four. It also scales from 2 slots to about 10. Numbers are mockup px on the 390×844 phone (see `design/ui/README.md` for converting to game units).

| Part | Where (x, y, w, h) | What it is |
|---|---|---|
| Header | y 45 | the round back locket (#431) at x 40; the place name in Cinzel, centred; the place's own currency at the right (the sigil and its count) |
| **Hero arch** | 52, 100, 286 × 430 | the slot you picked, drawn big inside a lancet arch (silver and rose frame, star dots). This is the art's main canvas. |
| Name + line | y 552 / 570 | the slot's name, then one short line ("milk waiting", "blooms in 16 min") |
| **Picker row** | lockets at y 648, x = 46 + 74·i, radius 27 (31 when picked) | one round locket per slot, with a ring of focus minutes and a rose dot when it's ready, then sleeping slots ("lv 12"), then the row's end. It scrolls once there are more than 5. |
| Ribbon | 28, 736, 236 × 52 | the picked slot's one action |
| Store locket | centre 330, 762, radius 26 | where things go: the pantry or the herbarium |

The art the asset bot makes sits on this night plate. **Every slot's art is drawn twice:** big in the hero arch (about 170–200 px tall) and small in its locket (about 35 px). Please export at the hero size; the locket uses the same picture shrunk.

## Garden (#408)
- **Slots:** 3 plots at first (today's 3 pots). One more wakes at a time with XP ("lv 12" in the row), up to 6.
- **Hero:** the picked plot is a soil bed on a little cloud isle, centred on 195, y about 420, about 210 wide. The plant art already exists (`app/art/plants`). **Wanted:** the cloud-isle bed as one picture (soil top, grass rim, cloud underside), about 240 × 90.
- **The rain cloud** keeps its spot at the top of the arch (centre 205, 220): asleep over a bloom, raining mint over a growing plot. It's drawn in code (`pot_sheet::rain_cloud`), so it needs no art.
- **The seed tin** is the row's end. Tapping it opens planting (today's PotSheet seed packets). **Wanted:** a seed-tin icon about 60 × 60.
- **The way to the herbarium** is the store locket (the herbarium sigil, which exists).
- The harvest goes to the pantry. Round 2 puts two lockets bottom right: the herbarium (264, 766, r 21) and the pantry (338, 762, r 26); the ribbon narrows to 20, 736, 206 × 52.
- **The harvest moment** (round 2, 3.6 s): the rain cloud wakes for a happy shower, the plant stretches and hops twice, three little harvests pop out with a burst of leaves and a fan of blossoms, then sail into the pantry leaving a trail of leaves that twirl down. Then the bloom tucks down to a bud ("blooms again in 30 min"): the plant character stays; only its faceless harvest leaves. **Wanted:** the faceless harvest for each food plant (asset list item 8); the pumpkin in the shots is a code stand-in.
- The plant art brings its own soil disc, so the bed is only the cloud isle and its grass rim.

## Kitchen (#434)
- **Slots:** 2 burners, plus a 3rd that wakes later ("lv 14").
- **Hero** (picture slots in the shot):
  - the stove top, about 260 × 130, across the arch's bottom
  - the picked burner's cook pot on it, about 130 × 110, resting and bubbling (the steam is code)
  - a window with hanging herbs, top left, about 130 × 95
  - **her mirror** top right, about 92 × 118: **this is where Bumbleina cooks.** She only ever appears in her mirror (house rule), so she stirs and tastes from there.
- **The recipe book** is the row's end. **Wanted:** a book icon about 60 × 60.
- **The pantry** is the store locket. The pantry shelf (#430) opens from it, so it doesn't need to sit on this screen.

## Barn (#438, #448)
- **Slots:** 4 stalls at first, up to about 10. Each one is a locket in the row, with the animal's face, a ring of focus minutes and a dot when its basket is full. Sleeping slots show their arrival level.
- **Hero:** the picked animal's stall: a lantern hanging from the arch's top (centre 195, about 205) with its ring of focus minutes; the animal standing on straw (centre about 187, feet at y 490, about 165 tall); the basket front right (centre 304, 495).
  - **Wanted:** each animal about 170 × 170 (feet at the bottom centre); the stall's back wall and straw floor to fill the arch (or code does it); a lantern lit and unlit (about 36 × 44); a basket empty, some and full (about 50 × 30); the produce at about 26 × 40 (it gets bigger when it pops).
- **Where an arriving animal walks in:** the row ends in the open barn door, a moonlit meadow path behind it. On an arrival the new animal walks in through it, and its locket takes the next slot. **Wanted:** the door, ajar, about 50 × 66.
- **The pantry** is the store locket.

## Caves (#439)
- **Slots:** crystal nooks and mushroom nooks share one row. 3 + 3 at first (crystals first, then mushrooms); more wake with XP. The crystal and mushroom art exists.
- **Hero:** the picked nook on a rock shelf in the dark (shelf centre 195, about 470, about 240 × 50), with stalactites across the top of the arch. **Wanted:** the rock shelf as one picture, plus an optional cave back wall to fill the arch.
- **The moon forge** (melt into starshine) and **the charm bench** (set into a charm) are two lockets at the bottom right (centres 262 and 338, y 760). A grown crystal's ribbon, "use its magic", offers them. **Wanted:** both as icons about 60 × 60. Each opens its own small sheet; those are designed in a later round.

### Caves, round 2
- The forge and bench lockets are gone from the bottom. A grown crystal's ribbon, "use its magic", makes its three uses (outfit, moon forge, charm bench) bloom out of it as lockets inside the arch. The bottom right is the pantry (mushrooms), as on the Barn; the ribbon is back to 28, 736, 236 × 52.
- **The magic moment** (about 4 s, choosing the moon forge): the crystal hums (rings pulse out), the three uses bloom out of it, the forge is tapped and the others fold back, the crystal lifts and gives its magic as a wavy stream of liquid starlight up into the forge, the forge brims and bursts into starshine ("+12 starshine"), and the crystal pal settles back as a baby crystal. The pal isn't used up; only its magic is.
- Code draws the cave (walls, stalactites, a dripping pool, wall crystal clusters, spores, the mossy ledge). **Wanted later, optional:** icons for the outfit, moon forge and charm bench in place of the code ones.

## The milk moment (Barn, #438): "collecting should feel deeply joyful"
3.5 s, played when you tap "collect milk" or the full basket. Stand-in shapes are used until the cow and milk art lands. Beats:
1. **0.35–0.7 s, anticipation:** the cow squashes down a little, the lantern flares, and a ♪ rises.
2. **0.7 s, the pops:** each bottle in the basket pops up in turn (0.25 s apart), with an overshoot scale, a splash crown of milk droplets and a ring.
3. **0.8–1.6 s, happy hop:** two hops (a big one, then a small one), and a fan of hearts over its head.
4. **1.5–2.6 s, the flight:** the bottles sail up over the stall and down into the pantry locket, staggered 0.17 s apart, tilting as they fly. Each one leaves **a little milky way**: a band of stars sown along its path that lingers for 2.4 s and fades.
5. **2.25 s and on, landing:** the pantry gulps each bottle (it swells), a "+1" floats up, a ring of sparkles bursts, and the count ticks.
6. **2.9–3.5 s, reset:** the lantern's ring empties with a sweep, ready for the next focus.

Sound (for the sound agent): a soft moo at the squash; three rising pops on E, F#, A; a chime as each lands (B); a warm swell under the milky way.

Every animal gets the same moment with its own produce (an egg wobbles, honey drips, wool puffs). The milky way is the cow's alone.
