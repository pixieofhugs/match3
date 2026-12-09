# Sigils, v4 (star-edged shapes with staves inside) — current design

Each piece: a solid glowing shape (the colour cue) whose edges are a constellation (stars at the corners,
smaller stars mid-edge on 3–4 sided shapes, the circle keeps a round line), with a starlight sigil inside.
No idle bouncing: bounce is reserved for hints. Idle motion is a slow sway, twinkles and the light swell.
Code: `app/src/jewel.rs` (`RUNES`, `End`). Earlier outline-only runes: `runes-v1.md`.

## What makes them read as magic (from rune research)
- **Stave modifiers.** Icelandic staves (galdrastafir) are built from a centre with arms that end in
  "modifiers": forks, small rings, crossbars. Ours: `Fork`, `Bud`, `Bar` at line ends.
- **Bindrunes.** Staves grew out of bindrunes (runes merged on one stem), so a sigil = a few
  strokes sharing a heart star.
- **Growth runes as sources:** Algiz (branching, a sprout), Dagaz (dawn), Ingwaz (seed), Berkana (birch, birth).
  Meanings are modern reconstructions; we use them for feel, not accuracy.
- **Spell circle.** A slow-turning ring of dots inside the rim, like a circle drawn on the ground.
- **Life.** Now and then a swell of light runs from the heart outward to the tips (sap rising),
  and single stars twinkle. Both on uneven per-piece clocks.

## The six
| colour | shape | sigil |
|---|---|---|
| rose | circle | filled crescent moon cradling a ringed seed star |
| amber | square | Dagaz (dawn): bowtie between two staves, ringed heart |
| sun | triangle | Algiz seedling: forked roots, three budding shoots |
| mint | hexagon | six-armed bloom, arms alternately forked and budded |
| sky | diamond | compass stave: barred top and bottom, forked sides, ringed heart |
| violet | pentagon | pentagram |

## Sources
- https://en.wikipedia.org/wiki/Icelandic_magical_staves
- https://galdrastafir.com
- https://www.scribd.com/doc/316936023/Understanding-the-Galdrabok (terminal forks; secondary)
- https://norse-mythology.org/runes/the-meanings-of-the-runes/
