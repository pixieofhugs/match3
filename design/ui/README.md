# UI spec: Silver Moon Vanity

This is the contract for every screen the game draws. A screen is **done** when it matches its PNG in `screens/`, every button in its mockup exists and goes where the routing table below says, and it shows only real game state.

## What to read, in order of authority

1. `PRODUCT.md` §5–6 for the rules a screen must obey. When a mockup and PRODUCT disagree, PRODUCT wins.
2. `screens/<Name>.png` for the target look. Open it before writing any drawing code.
3. `mockups/<Name>.dc.html` for exact numbers: sizes, gaps, radii, copy and colours. `mockups/vanity.css` defines the shared classes the mockups use.
4. `screens/Kit.png` and `mockups/Kit.dc.html` for every reusable piece, with its class name.
5. `design/ui-flows.md` for the flows between screens and the known gaps.

## Translating to macroquad

- **Units.** Mockups are a 390×844 phone. The game's unit `u` is `min(w, h·0.5625) / 540`, so 1 mockup px = `540/390·u` ≈ `1.385·u`. Lay a screen out in mockup px and multiply.
- **Fonts.** These are in `app/fonts/`:
  - `CinzelDecorative-Bold.ttf` for titles, primary-button words and ribbon text.
  - `Pacifico.ttf` for anything Bumbleina says and for flourishes.
  - `Fredoka-SemiBold.ttf` for everything else (body text is SemiBold 600 everywhere, never Light).
- **Colours.**
  - **The six gems** come in a fixed order (rose, amber, sun, mint, sky, violet), each with its own shape: rose circle, amber square, sun triangle, mint hexagon, sky diamond, violet pentagon. In code, use `GEMS`, `LIGHT` and `SHAPES` from `app/src/jewel.rs`; the mockups' hex values (`#f07fae`, `#f0a050`, `#f2d36b`, `#6fcf97`, `#7ec0f0`, `#b58cf0`) only approximate them.
  - **What the gems mean:** moves are always the sun triangle, seeds the mint hexagon, energy and love rose, focus sky, and locked or "soon" violet.
  - **Plate:** a radial gradient `#33206e` → `#1e1448` → `#120b2c` → `#0b0720`, centred 36% down, with a sparse starfield.
  - **Silver** `#e8e3ff`, **frame outline** `#160d33`, **labels** `#c9c0ee`, **Bumbleina's text** `#ffd0e3`, **primary pink** `#f7a0c6` → `#f07fae` → `#c94b85`.
- **Pieces.** `vanity.css` has the exact values for each.
  - **Panel frame (`.sv`):** the board's star border round the dark panel fill, replacing the mockups' silver double ring and dotted line (#221). Along the rounded outline: an 8px lavender halo at 16%, a 2.4px lavender (`#c9b8ff`) line and a 1px white core at 75%. Star dots sit about every 40px and twinkle into sparkles on uneven clocks. A sparkle sits in each rounded corner (inset radius × 0.29), sized by the panel's short side; panels under 60px tall get none, and on a screen of stacked groups (Settings, Apps) only the first group has them. Turned cards (the wish) get the same border, turned. Code: `sv`, `sv_calm` and `star_edge` in `app/src/main.rs`.
  - **Speech bubbles:** Bumbleina's bubbles are the borderless cloud drawn by `cloud()` in `app/src/screens/mod.rs` (mock: `mockups/SpeechBubbleB.dc.html`, no `.sv` border).
  - **Sparkle:** the four-point path `M12 0C13 8 16 11 24 12C16 13 13 16 12 24C11 16 8 13 0 12C8 11 11 8 12 0Z`, white with a lavender glow. It sits on a frame corner and twinkles at opacity .45↔1 over 2.6s.
  - **Primary button:** on screens it is a pink pill with a white stroke, the dark-and-silver double ring and a 5px dark lip underneath, its text in Cinzel and a shimmer sweeping across every 3.6s. The in-game popups (LevelStart, Pause, BankEmpty, OutOfMoves, Win) use the pink ribbon on a soft glow instead, with a sparkle drifting along it every 3.2s (`ribbon_btn`), and no pills.
  - **Secondary button:** same shape, but a dark fill with a silver stroke.
  - **Icon button:** Close and Back are the gem locket (`locket_btn`, gem 4, no label, hit circle r+10, #431).
  - **UI icons use the sigil set** (#218): moves, seeds, energy, focus, locked, herbarium, journal, wardrobe, gift, feed, settings, pause and play are each a gem shape in its colour with one white glyph, drawn by `icons::sigil_icon` in `app/src/icons.rs`. Use it for any of these instead of a gem or a line icon. Close and back are the gem locket (see Icon button); music, sound and buzz stay as line icons. Preview the set with `SIGILS_GALLERY=icons`.
  - **Ribbon:** a pink banner with notched ends (7% notches), the title in Cinzel, and a text shadow 2px down in `#7a1e4a`.
  - **Counters:** the teacup pot is `.cup`: a rim you see into, a gold band, a shine, a curved handle and a silver saucer, with a soft glow in its mana colour (mint for plants, violet for crystals). Five states: empty (a star in the rim), seeded (soil and a seed), growing (the plant sprite in the soil, the rim's front lip over its mound, a sprout at least 60% of the rim wide), bloomed (the plant plus two sparkles) and locked (dimmed violet, a padlock, no glow). Drawn in code by `pot_sheet::cup`; her energy is a heart of ten stars (`star_heart`), progress is the way home (`way_home`: ten cloud isles up the left of Main's sky to the castle) or the cloud road on Win, and the board's moves are the mana in the level's spell orb (#393).
- **Motion is part of the look:** sparkles twinkle, primary buttons shimmer, the starter-gift rays turn once every 60s, and badges bob 3px. Bumbleina is animated part by part (see `design/bumbleina-rig.md`).
- **Picture slots** (dashed boxes labelled "Bumbleina …" or "plant art") mark where art goes. Fill them with the rig or a plant sprite, never with the label.
- **Tap targets** are at least 48 mockup px.

## Screens and routing

The Target column is the screen that tap opens. "Back" means returning to the screen that opened this one.

| Screen | Shows | Taps → target |
|---|---|---|
| Main | Hub (#398). Level locket, moves bank, settings gear; the way home over her mirror; her wish cloud; today's question as a cream page tucked into the mirror's frame with a rose `notify_dot`; the four places on a stone lane (Garden awake, Kitchen lv 8, Caves lv 15 and Barn lv 25 asleep); the Focus, Play and Feed lockets (`locket_btn`) on the vanity top, a `notify_dot` on Focus while a seal waits. Shots: `design/shots/main-build/` | Play locket → LevelStart · Bumbleina's mirror → "my wardrobe is still being sewn" · question page → Journal · wish → step card · Garden → Garden · sleeping places → "no one lives here yet · lv N" · Focus → FocusSetup (the seal dot → FocusDone) · Feed → Feed · the way home → its popover · settings → Settings |
| Garden | Every garden activity (#408), on the shape the places share (`screens/place.rs`: header with the green mana, hero arch in the house star frame, name plaque, picker of gem lockets, ribbon, pantry locket). The picked plot is a cloud isle in a night garden (far isles and the way home's castle, fireflies, the rain cloud asleep over a bloom or an empty plot, raining over a growing one). One locket per plot with its stage and a green arc of focus minutes toward the bloom (a `notify_dot` once it has bloomed), a sleeping plot ("lv N", the level that adds the next pot), then the seed tin ("seeds · N"). Ribbon: harvest on a bloom, water it (1 green mana, +5 minutes, once a growth) on a growing plant, plant a seed on an empty plot, hidden otherwise. Harvest plays a 3.6 s moment and the plant drops back to a sprout that blooms again after 25 focused minutes. Shots: `design/shots/garden-build/` | back → Main · picker locket → picks that plot · sleeping plot → "this plot wakes at lv N" · seed tin and "plant a seed" → PotSheet · herbarium locket → Herbarium · pantry locket → Feed · PotSheet and Herbarium close back to the Garden when it opened them |
| PotSheet | Plant a seed, full screen: a happy rain cloud rains the picked mana into her teacup (asleep and grey when it can't pour), six raindrop mana sockets, the seed packets standing in her seed tin | close (the only way out) → Main · Water it! → Main |
| Bloom | A rare bud glows in its teacup until you tap to help it bloom; then the bloom in its teacup with a "new!" sticker, her mirror and cloud, shimmer roll. Empty: says why, "Plant a seed" (or "win a level to find seeds") | Harvest → Feed · "leave it in the cup" → Main · "keep it on the shelf" (shimmer only) → Main · Plant a seed → PotSheet · back to the garden → Main |
| Feed | Tea table under Bumbleina's mirror: her cloud, her wish as a tag, her heart of stars with the gift, food in porcelain bowls on lace runners, a Feed/Give ribbon. Feeding plays a moment: the spoonful, "mm!", its light to the next star; a full heart's parcel opens on the seed she made | Feed stays open; close → Main |
| FocusSetup | No mockup (#394 shots). Back charm, Bumbleina's centred mirror and cloud, the spell as a dial (a full turn is an hour, 5–60 min, one waiting star a minute; opens on the last length, 25 the first time), the wax seal, break moons (minutes / 5, at least 1), the ward of app lockets, the usage-access card until it is granted (it says every minute pays until then, and opens Android settings), Begin ribbon. No pay rows: FocusDone shows the bonuses | drag the dial → minutes · back charm → Main · Begin → FocusRun · ward → Apps · "your seal is waiting" (only while a seal is unbroken and the card is gone; Begin pays the seal either way) → FocusDone · usage-access card → Android settings |
| Apps | Block-list: "While you focus" apps by name (the package's readable part when the phone gives none) with a gem socket you light and remove, "Recently used" apps to add, a closing line from Bumbleina | back → FocusSetup or Settings |
| FocusRun | Spell circle: 25 stars lit by minutes, mana orb, timer, moves earned. Play is locked. While the game is in front, only this screen pays | End early or done (from any screen) → FocusDone · peek → Main (session keeps running) · "bell is off · turn on" (only while notifications are off) → Android notification settings |
| FocusDone | Finished spell with wax seal (full sessions only), one total + breakdown + bank, break moons, Bumbleina's mirror and cloud | cloud (only when buds bloomed) → Bloom · seal → reveal roll · Play ribbon → LevelStart · garden charm → Main · focus again charm → FocusSetup |
| BreakOver | No mockup (#376 shot). Once the break runs out and no level is mid-play: her cloud "break's done! shall we focus?" over her centred mirror, a fresh unlit spell | Focus again ribbon → FocusSetup · one more level locket → LevelStart (the card returns when that level ends) |
| StopNudge | Popup over Win/OutOfMoves after NUDGE_SECS of play in a stretch, never while a card (BreakOver) is due, "I'm getting sleepy, let's go look at the garden?" | Garden → Main · one more → the Win/OutOfMoves popup |
| LevelStart | Popup over the dimmed board, no card: level heading, gold hard chip, the spell circle with the level's moves inside, each goal's art and ×n, satchel charms on a garland (picking one glows its power piece on the board behind; unpicking removes it) | Cast! → Board (the charms fly from the garland to their cells) · close → Main |
| Board | The level's spell (#393): goal sockets on its rim, each lighting its arc as she gathers its runes, with a "left" tag (✓ when done), and the moves as the mana in its orb (rose throb at 5 or fewer). The moon pause button and "Level N" on the left, the bank's sun sigil and count on the right. 7×7 board whose top moons glint as their column drops new runes (only columns that can drop get one), praise, and the satchel as a velvet pouch with stitched pockets (locked ones show a padlock). Spare height splits above the spell and below the satchel. Code: `draw_hud` in `app/src/main.rs` | pause → Pause · on goals met → Win · on level moves spent → OutOfMoves · on bank empty → BankEmpty |
| ElementIntro | First turn of a level that brings in a new element (`design/levels.md` § Schedule): board dimmed except the first useful swap, a pointing hand on it, and a card over the satchel with the element's art, name, rule and Bumbleina's line | Any legal swap → hides the card and the hand (no button), then Board |
| ItemUnlock | Popup before LevelStart on an item's unlock level (`design/levels.md` § Satchel): the item on turning rays, its effect, "never costs a move", 3 free-use tokens | Into the satchel, a coin or any tap on the card → LevelStart (the coins fly to the item's slot; Cast sleeps 0.4 s) |
| Pause | Popup, no card: the moon with drifting sparkles, "paused", the music/sounds/buzz sound charms, a garland with start over and garden | Resume → Board · Restart → LevelStart · Back to garden → Main |
| BankEmpty | Popup, no card: Bumbleina's mirror and cloud ("out of moves! focus with me?"), "go focus", "the board waits right here", the 25 min payout, Focus together ribbon, a garden charm | Focus together → FocusSetup · garden → Main (board kept) |
| OutOfMoves | The spell lit as far as the goals got, under three sleepy gloom clouds; "So close!" (only from 80% of the goals, else "Let's try again"), goal progress, moves kept, Bumbleina's "that's okay!" | Try again → LevelStart · garden charm → Main |
| Win | The Constellation entrance (#359): 14 lights rise off the board onto the frame's star border, which threads round them with no fill, then each result stamps in; the exit is the popups' (frame un-threads, a star shoots off). The spell drawing itself and going off ("spell cast!"), what it made flying into sockets (the seed as its own sprout in a rarity-coloured ring, top two mana, moves back to the bank), the cloud road, Bumbleina waving; two lockets: "plant {species}" (the sprout, mint) and "garden" (the castle, rose) | Next level → LevelStart · plant locket → PotSheet · garden locket → Main (next visit starts the next level) |
| Herbarium | A cream specimen book: category bookmark ribbons, six taped specimens (pressed in colour once found, a pencilled "?" until then, a gold sparkle for a shimmer), the picked one written on the page | back → Main |
| Journal | Her diary page (Reunion's cream paper, #395): her question in her ink, your answer on the ruled lines (tap anywhere there to write), the +1 seed pressed into the corner, her thanks written under once answered; earlier pages on the same paper, scrolling | back, Write back (ribbon, shown only once there's a draft, never dimmed) or "not today" → Main |
| Settings | Sound, focus, Bumbleina, about | back → Main · Name, pronouns, title → Create · Distraction apps → Apps · Usage access → Android settings |
| Reunion | Shown once after 3+ days away: her cloud "you're back!" over her centred mirror, her diary page, the gift and trinket hanging from a garland; only totals that went up, never days missed | To the garden ribbon → Main |
| Create | First run: name, pronouns, title, outfit | Meet → StarterGift |
| StarterGift | Her mirror and cloud, the 60-move gift as a whole lit spell, "1 minute of focus = 1 move" | Let's play! ribbon → LevelStart |

## Rules that are easy to get wrong

- **Bumbleina's pronouns and title come from Create.** Never hard-code "she" or "Princess" outside the Create defaults.
- **Never guilt.** No streaks lost, no "days missed", no failure wording when the move bank is empty.
- **The mockups' numbers are placeholders** (142 moves, level 13 and so on). Bind each one to game state.

## Changing the look

Edit `mockups/*.dc.html` or `vanity.css`, then run `node tools/ui/render.mjs [Name …]` to refresh `screens/*.png`. It needs `chromium` and network access for Google Fonts. Molly reviews the look on the design canvas, https://claude.ai/artifact/M2TTSw9Wo4TswKhrjxncrz, so push mockup changes back there too, and treat the files here as the build copy.

To check a built screen, take a screenshot of the game at a phone aspect ratio and set it beside `screens/<Name>.png`. SIGILS_BANK runs are silent (#273); never call pactl.
