# Screens, flows and UI assets

Build spec, reference PNGs and mockup source: `design/ui/README.md`. Design canvas (Molly's review copy): https://claude.ai/artifact/M2TTSw9Wo4TswKhrjxncrz. Product rules: `PRODUCT.md` §5–6.

## Look: "Silver Moon Vanity" (chosen 2026-12-09)
A fusion of three of the canvas's style options: a soft sticker world (Focus Friend feel), a celestial gold atlas (Genshin feel) and a magical-girl compact (90s magical-girl feel). Its colours come from the match-3 board.
- **Plate:** night purple, with beaded silver frames (a solid line plus a dotted inner line) and a soft lavender glow.
- **Sparkles:** the board's curved four-point sparkles sit at frame corners and twinkle.
- **Accents:** the six gem shapes and colours, used everywhere (rose circle, amber square, sun triangle, mint hexagon, sky diamond, violet pentagon). Moves are the sun triangle and seeds are the mint hexagon.
- **Type:** Cinzel Decorative for titles and button words, Pacifico for Bumbleina's voice, Fredoka for the body.
- **Objects with character:**
  - Play is a silver compact mirror with the six gems on its lid and a rose ribbon.
  - Focus is a silver star wand.
  - Pots are silver teacups glowing in their mana colour.
  - Energy is a string of pearls, and progress is beads on a silver chain.
  - Bumbleina stands in an arched moon mirror.
- **New pages:** start from the UI kit (`design/ui/screens/Kit.png`, source `design/ui/mockups/Kit.dc.html`).

## Screens
| Row | Screens |
|---|---|
| Home | Garden (hub), pot sheet (seed → mana), bloom reveal, feed |
| Focus | Pick a session, running (spell circle), done (bonus roll + blooms) |
| Play | Level start, board + HUD, pause, bank empty, level out of moves, win |
| Care | Herbarium, journal / daily question, settings, reunion |
| First run | Create Bumbleina, 60-move starter gift → level 1 |

## Core flows (genre standard, adapted)
- **Play loop:** garden › Play › level-start popup › board › win (rewards › next level / plant seed) or lose (try again / garden).
- **Bank empty:** the board pauses and never fails › "go focus" › focus › the level resumes where it was.
- **Focus loop:** garden › Focus › running (Play locked) › done (bonus roll, buds bloom) › Play on the break.
- **Garden loop:** tap pot › seed › mana › bud › bloom reveal › harvest (food) › feed › full energy gift.
- **Daily:** red-dot ? on Bumbleina › question › +1 seed. After 3+ days away, the reunion screen replaces home once.

## Gaps in today's build
- Main, the play row (LevelStart, Board, Pause, Win, OutOfMoves) and Settings are built (#42). Pots, energy, the wish, the daily question, kingdom beads, herbarium, journal, wardrobe and focus are drawn empty or "soon" and don't respond to taps yet (#43, #5).

## Open questions
- On a loss, should the game offer "+5 moves from your bank"? (Drawn, inert.)
- Does leaving a level mid-way keep the board? For now it does: Back to garden from Pause or BankEmpty keeps it, and only Restart, Try again or Next level deal a new one.

## UI assets to make (game kind, not anime)
- **Buttons:** primary / secondary pill (normal, pressed, disabled), round icon button, close, back, segmented control, toggle.
- **Panels:** popup frame + ribbon title, bottom sheet, speech bubble, toast, scrim.
- **Counters:** move and seed chips, level badge with XP ring, moves medallion (built), kingdom / energy / goal bars (goal bar built).
- **Rewards:** seed packet × 4 rarities, mana drop × 6, praise lettering, sunburst (built), sealed bonus envelope.
- **Garden:** pot states (empty, seeded, bud, ready, locked), herbarium cell states (unknown, found, shimmer), garden backdrop, kingdom map strip.
- **Focus:** spell circle (25 star nodes, woven {25/7} constellation, mana orb), lit / unlit star, moon-phase stepper.
- **Icons (line):** settings, back, close, pause, play, focus, restart, music, sound, buzz, herbarium, journal, wardrobe, lock, energy, seed, move, gift.
- **Tags:** notification dot, NEW, hard level, the 4 rarity tags, soon.
