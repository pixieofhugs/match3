# Screens, flows and UI assets

Build spec, reference PNGs and mockup source: `design/ui/README.md`. Design canvas (Molly's review copy): https://claude.ai/artifact/M2TTSw9Wo4TswKhrjxncrz. Product rules: `PRODUCT.md` §5–6.

## Look: "Silver Moon Vanity" (chosen 2026-12-09)
A fusion of three of the canvas's style options: a soft sticker world (Focus Friend feel), a celestial gold atlas (Genshin feel) and a magical-girl compact (90s magical-girl feel). Its colours come from the match-3 board.
- **Plate:** night purple, with beaded silver frames (a solid line plus a dotted inner line) and a soft lavender glow.
- **Sparkles:** the board's curved four-point sparkles sit at frame corners and twinkle.
- **Accents:** the six gem shapes and colours, used everywhere (rose circle, amber square, sun triangle, mint hexagon, sky diamond, violet pentagon). Moves are the little mana orb (the board's moves orb, small) and seeds are the mint hexagon.
- **Type** (#647): Mystery Quest for titles and the main plates, Grandstander for the body, her chosen handwriting (Schoolbell by default) for her voice on paper and in her cloud.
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
- Main, the play row (LevelStart, Board, Pause, Win, OutOfMoves) and Settings are built (#42).
- Every other screen in the routing table exists and is reachable by tap (#43), as an empty or "soon" shell where its feature isn't built: focus pay and the running session (#5), creation (#8), seeds and pots (#9), blooms (#10), feed and energy (#11), reunion (#15). Their action buttons (Plant & Pour, Harvest, Feed, Break the seal, Pause) are dimmed and inert.
- No game state reaches Reunion yet; on desktop, `SIGILS_SCREEN=reunion|create` (or most screens' lowercase names, and the first-launch beats `sky|fall|hatch|name|who|breathe|cast`: `SIGILS_END=win|lose` (with `SIGILS_BANK=n`) opens the level's end, the S key Stats, and `bankempty` wants `SIGILS_BANK`) opens it. The wish and the wardrobe still do nothing. Desktop, with `SIGILS_BANK=n`: `SIGILS_JOURNAL=n` writes n made-up journal pages, `SIGILS_DRAFT=text` leaves a draft on today's page, `SIGILS_ANSWERED=text` writes it back, and `SIGILS_DAY=n` moves the day on (to reach a day Bumbleina brings an old answer back up).

## Open questions
- Does leaving a level mid-way keep the board? For now it does: leaving Pause or BankEmpty keeps the board; every level-end exit deals a new one.

## UI assets to make (game kind, not anime)
- **Buttons:** primary / secondary pill (normal, pressed, disabled), round icon button, close, back, segmented control, toggle.
- **Panels:** popup frame + ribbon title, bottom sheet, speech bubble, toast, scrim.
- **Counters:** move and seed chips, level badge with XP ring, moves medallion (built), kingdom / energy / goal bars (goal bar built).
- **Rewards:** seed packet × 4 rarities, mana drop × 6, praise lettering, sunburst (built), sealed bonus envelope.
- **Garden:** pot states (empty, seeded, bud, ready, locked), herbarium cell states (unknown, found, shimmer), garden backdrop, kingdom map strip.
- **Focus:** spell circle (25 star nodes, woven {25/7} constellation, mana orb), lit / unlit star, moon-phase stepper.
- **Icons (line):** settings, back, close, pause, play, focus, restart, music, sound, buzz, herbarium, journal, wardrobe, lock, energy, seed, move, gift.
- **Tags:** notification dot, NEW, hard level, the 4 rarity tags, soon.
