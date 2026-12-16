# Art needed for level elements and the satchel

> For the art pipeline. The rules for each element are in `design/levels.md`; this file lists only what has to be drawn.
> Order of need: the level each element first appears on (so build top to bottom).

## Status (2026-12-09)
Everything below except the robo-wizard (part 2, level 101+) is now **drawn in code** in `app/src/blockers.rs`, in the sigils' style. On desktop, press **A** from Main or the board to see the gallery, or launch it directly with `SIGILS_BANK=50 SIGILS_GALLERY=1 ./play.sh`. `SIGILS_EDIT=n` (with `SIGILS_BANK=n`) opens the editor on level n, which draws the elements on the real board.
- **Still needed from the art pipeline:** the robo-wizard (anime, part 2), and the intro and unlock card layouts (they need UI mockups first).
- **Break and use effects** are drawn in code too, in `app/src/effects.rs`: one `Fx` per row of the tables below, each a pure function of its progress so play fires it from a cascade `Step`. Press **F** in the gallery to switch to effects, or launch the effects page with `SIGILS_BANK=50 SIGILS_GALLERY=fx ./play.sh`. For screenshots, add `SIGILS_FX_T=0.5` before `./play.sh` to pin the clock at half a second. The fleeing tower wizard (part 2) is a code-drawn stand-in until the anime design exists. Sound is separate.
- Treat the sizes below as targets only if a code-drawn piece is ever replaced with painted art.

## Shared rules
- **Style:** matches the sigils (`design/sigils.md`): glowing, starry and soft on the night-sky plate. Cute and magical, never scary; the part-2 villains are robo-wizards, but chibi and comic. UI chrome follows Silver Moon Vanity (`design/ui/README.md`).
- **Sizes:** one board cell is about 60×60 pt on the phone. Deliver cell art at **256×256**, towers at **512×512**, HUD goal icons at **128×128**, intro-card art at **768×768**. All transparent PNG, centred with about 8% padding.
- **Tinted in code:** where a row says "tint", deliver one greyscale or white layer and the game colours it with the six gem colours.
- **Maybe code-drawn:** rows marked ⚙ could be procedural, like the sigils. Try code first and draw only if it looks flat.
- **Every element** needs four things: board sprite(s), a **HUD goal icon**, an **intro card** illustration (the card that opens its first level), and its **break effect**. The effect can be a particle sheet (6–8 frames, 256×256) or sprites for code to animate.

## Board elements

| Lvl | Element | Board sprites | Break / motion | Notes |
|---|---|---|---|---|
| 11 | **Gloom cloud** (1 layer) | 1: grey-lilac puff with a sleepy grumpy face | puff burst into star sparkles | must read as "blocks a cell", not as a piece |
| 17 | **Frost** ⚙ | drawn in light: pale rime feathers grow in from each corner of the tile, drawn *under* the piece | the feathers crack into slivers, then sparkle away | tiles side by side, so frozen neighbours' feathers must meet in a star |
| 24 | **Thick cloud / storm cloud** | 2: thick cloud (2 layers), storm cloud (3 layers, tiny lightning) | each hit shows the next layer down | 3 sprites in all with the gloom cloud; layer count must read at a glance |
| 30 | **Star seed** | 1: a seed drawn in light with a little star sprout; it wakes and grows as it falls | the awake seed pops, then a "collected" sparkle + fly-to-HUD trail | a piece, so the same size as gems; must not look like a gem colour |
| 37 | **Hex chain** ⚙ (the hex ribbon) | 1: a ring of orchid light links round the rune with a crest padlock at the bottom and a glint running round it, drawn *over* a gem | the padlock springs open and drops, and the links scatter outward and fade | sits over any of the 6 gems, so it needs to read on all of them |
| 43 | **Deep frost** ⚙ | 1: thicker frost layer (2) | cracks to normal frost | pair with the frost tile |
| 49 | **Mana jar** | a glass jar drawn in light, a rune on its front that lights as it fills (fill 0–6, in the mana colour) | the rune lights fully and pops; a flash, slivers of glass and mana sparkles in the jar's colour | one drawing for all 6 colours |
| 56 | **Hex stone** | 1: a dark rune-carved stone with a star-knot crest | splits and crumbles into sparkles | must look "too hard to match against"; not crystal-like, since purple mana grows magic crystals in the meta |
| 64 | **Hex bramble** | 1: a plum thorny vine lit along its back in orchid light, thorns tipped with stars, a pulsing bud in the middle; 1 growth sprite | the plum/orchid snip: a silver flash, then leaves and thorns spin off; it grows by whipping a vine into the next cell | the growth step must be easy to notice |
| 73 | **Invader tower** (2×2, part 2: 101+) | 3: whole, cracked, crumbling | collapses; a **chibi robo-wizard** pops out and flees with a poof | the first time the robo-wizards appear on screen (part 2, 101+): needs a wizard character design first (see below) |

## Character
- **Robo-wizard (chibi, part 2, 101+):** cute and comic villain, for the tower collapse and the intro cards. It needs 2–3 poses: smug, startled and fleeing. The design must be original (PRODUCT §4, IP caution). Make local concept art first, for Molly to pick from.

## Satchel magic items
Each one needs a **slot icon** (128×128, sits in a 48 pt round slot), a **use effect**, and an **unlock card** (768×768, the "new magic item!" moment).

| Unlocks | Item | Icon | Use effect |
|---|---|---|---|
| 10 | Comet charm | a little comet charm on a ribbon | drops onto the board and turns into a Row/Col clearer |
| 12 | Moon pin | a crescent-moon hat pin | taps the cell, ✨ pop |
| 16 | Bomb charm | a round star-bomb charm | drops onto the board and turns into a Bomb |
| 21 | Fairy swap | two tiny fairy hands or wings | the two pieces twirl and trade places |
| 26 | Star charm | a rainbow star charm | drops onto the board and turns into a Star |
| 32 | Shooting star | a shooting star with a tail | streaks across one row |
| 42 | Teacup twirl | a teacup with a swirl of tea | the board swirls like stirred tea |

## UI pieces (need a mockup in `design/ui/` before they're drawn)
- **Intro card** for a new element or item: art + one line + a pointing hand.
- **Pointing hand / wand cursor** for the intro's first move (could reuse the Focus star wand).
- **Goal chips** for blocker goals in the Board HUD and on LevelStart (use the HUD icons above with a count).
- **Hard tag** already exists in the LevelStart mockup.

## Count
- 10 elements → 14 board sprites, plus 6 fill steps if the jar fill isn't drawn in code
- 10 HUD icons
- 10 intro cards
- 10 break effects
- 7 items → 7 icons, 7 effects, 7 unlock cards
- 1 robo-wizard character, 3 poses (part 2)
- 3 UI mockups
