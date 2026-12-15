# Design bible: Starshine Sigils

This is the look of the game in one place. Read it before designing, drawing or building any screen, popup, asset or animation. It outranks `design/ui/screens/Kit.png`, which is stale (pearls, pills, line icons). Where a screen spec in `design/ui/README.md` disagrees with this file, this file wins and the spec gets fixed.

Epic: #590. Decisions are Molly's, from 2026-12-11 unless dated otherwise. Evidence shots: `design/shots/design-bible/`. Audit page (private to Molly): https://claude.ai/artifact/TgSkUgd7ChRtuWzR14yvFb

Status marks: **decided** (build it), **open** (needs a mock and Molly's pick before anyone builds it).

## 1. What the game feels like

A cozy night sky where magic is quietly happening. Cute and kind, never generic, never app-like. The bar is Persona 5's care for menus (choreography, idle screens that are still lovely) in the game's own motifs: stars, sigils, constellations, the moon. Borrow principles, never another game's look.

Design each screen from what is literally happening in it (watering, cooking, opening), and its sound and lore. Don't copy a component onto a screen just because it worked somewhere else.

## 2. Art style: moonlit line (decided)

Molly, on seeing the Kitchen mock: "This is the correct art style."

![the set at screen size](shots/design-bible/small.jpg)
![the Kitchen, relit, with chibi Bumbleina](shots/design-bible/kitchen-k1.jpg)

- **Chibi everything.** Pals, food, places and Bumbleina are round, chibi and cute. Shape language is round. Food has no faces; animals and garden pals do.
- **The line is light, not ink.** The outline is a light line in the colour of the mana the thing belongs to, with a white core and a soft halo: mint for plants, violet for stones, sun for the Barn, amber for the Kitchen, rose for Bumbleina. It uses the same recipe as the board's star border (`star_path`).
- **Eyes stay ink.** So do dark areas deeper than an outline, like a black bow or shoes.
- **Shadows lean night violet,** never grey or black.
- **The moon lights from the top left:** a soft rim light on every object.
- **No painted ground** under anything. Nothing is drawn outside its frame. The one exception is a plant's soil mound, which is the pot's soil (`design/plants.md`). For pals and other art that arrive with painted ground, trim it with `tools/art/trim_mound.py`.
- **Lantern is a state, not a style.** When something is ready (a bloom to harvest, a charged crystal, a dinner just cooked), it glows from inside. The glow carries meaning (#592).
- **Code-drawn props follow the same rule.** Pots, stoves, jars and stalls take a light line in the place's mana colour, not the dark `OUTLINE` (#591).
- **Small sizes:** at locket size (about 50px) the line needs double weight, or the locket relies on the lantern state (#591).

### Pipeline
1. Generate on the desktop ComfyUI (Animagine XL 4.0, `tools/art/comfy_gen.py`). Use a thick, clean dark outline, flat colours, soft cel shading, a simple white background, solo, and no props. Put `pot, bowl, food, props, multiple views` in the negative prompt. The word "sticker" drifts into busy sheets, so don't use it.
2. Cut out by flood fill from the corners, then keep the largest piece.
3. Relight: `tools/art/relight.py --png in.png GEMHEX out.png line|lantern`, or `tools/art/relight_all.sh` for the place sets.
4. Molly picks from a before/after contact sheet. Her eye picks the art.
5. Everything on one screen is one set: one style suffix, near one source-to-screen scale, and related items on one sheet.

### Bumbleina (decided; her remake is its own session)
- **Small chibi with little bee wings.** Molly does this in a separate session.
- **Palette that holds the glow (#593):** mid-tone lavender hair with purple shadows, rose fills, one dark band low on the figure (hem, shoes), and white only in small accents. "Deep" or "dark purple" in a prompt overshoots to near-black hair.
- **She does the page's activity (#599).** She is not always in her mirror: she stirs at the stove, waters in the Garden, eats at Tea time. She speaks in her cloud wherever she stands. The looking glass stays as an object (her wardrobe, her home), not her only frame. Whether Main keeps the glass is **open**.
- **Animation:** animate her parts, never bounce the whole figure.
- **Cute, not sexy.** Her pronouns and title come from Create.

## 3. Colour

Every colour has one job. Name new colours by job in `app/src/ui/theme.rs`.

| Colour | Job |
|---|---|
| Night plate, violet | The world: the ground every screen sits on |
| The six gems | Their fixed meanings: moves = the little sky mana orb, seeds/plants = mint, love = rose, focus = sky, locked/soon and stones = violet, amber = Kitchen |
| Silver | **The default** for titles, UI text and frames (decided) |
| Gold | **Earned only:** moves gained, gifts, lit stars, reward stamps (decided, #596) |
| Rose ring | Selected (decided, #596) |
| Pink | The main action. Ribbon or its replacement is **open** (#595) |

## 4. Type

- **Display:** Mystery Quest, the world naming things: titles, the main plates, ribbons, section labels, reward names, big numbers. A name, never a sentence. Sizes 32 · 24 · 18, and 13 for short labels (#647).
- **Body:** Grandstander 500, the game talking: everything else on the dark UI. Sizes 17 · 15 · 13; 13 is the minimum (#647).
- **Voice:** her handwriting, the player's pick in Create (Schoolbell, the default; Hi Melody; Gochi Hand). Only on paper or in her cloud, never on the dark UI or a button. Sizes 20 · 15 (#647).
- **At most 2 faces and 3 sizes on one card or popup.** Every `.px()` snaps to its face's sizes, and `fit` steps down them.
- **Case:** lowercase for all UI words, except proper names (pets, her name, the player's name) and Display titles, which keep their case (#598). `app/tests/ui_words_lowercase.rs` guards it; proper names go in `app/tests/lowercase.allow`.
- **One line of small print at most,** in the house `Caption` style (13), and never an underlined link. Today's minutes live in the scene, not a footer (#597).

## 5. Components

| Piece | Rule | Status |
|---|---|---|
| Header | Back locket left, centred Display (Mystery Quest) title, optional counter right: the places' header on every full screen. Close (X) only on popups over the board | decided (#594) |
| Back button | The blue gem `RoundButton::back`, one everywhere | decided (#594) |
| Main action | The ribbon is the best so far. Ideas: a lit ribbon (unlit, not dimmed, when unavailable), a spell plate in the mana colour, a cast seal. Never a pill. Never a dimmed button | open (#595) |
| Spell circle | One piece with states: Dial, Charging, Unlit, Lit/Cast, Door (Main's Play) | decided (#600) |
| Board HUD | Keeps the goal runes; redrawn to evoke the spell circle | open, mock first (#600) |
| Ready / notifications | Lantern glow in place; one `notify_dot` on Main's place, not one on every locket | open (#592) |
| Lockets, charms, garland | Lockets for picks and places; hanging charms only where something really hangs | existing |
| Cream paper | Only for handwritten things: diary, herbarium, recipe book | existing |
| Cloud bubble | Bumbleina speaks only in her cloud, never in a boxed bubble | existing |
| Place hero | The thing in the window does its own main action when tapped; the ribbon labels it and is the fallback. It presses down to 0.96 for about 80 ms, and a tap with nothing to do wiggles it and says why (#701) | decided |
| Herbarium tabs | Bookmark ribbons in gem colours | decided (#604) |

## 6. Sparkles and stars (decided, #601)

A four-point sparkle means one of three things: **magic is happening**, **something was just earned**, or **you are here**.

- **Always keep:** the sky's starfield, the frame's star studs, lit spell stars, `notify_dot`'s glint, the earned bursts, Main's wish-star and the awake-place marker, and sparkles that are glyphs.
- **Drop:** loose sparkles by clouds, cards and charms, and the frame-corner sparkles on everything but a screen's one hero frame.

## 7. Layout

- **Stage Bumbleina by the moment.** Don't stack mirror, cloud, circle and ribbon centred on every screen (#599).
- **One hero per screen,** bigger and heavier than the rest. Secondary things recede.
- **Tap targets** are at least 48 mockup px.
- **Motion has a job** (a press landed, something arrived, something was earned). One orchestrated entrance beats many scattered effects.

## 8. Slop check: run before showing Molly any screen

A design session checks every item and fixes the fails before posting shots.

1. **One art set?** Line colour and weight, light direction, palette and scale match on the whole screen.
2. **Every colour doing its one job?** No gold that isn't earned, no stray pink.
3. **Every sparkle means something?** (section 6)
4. **Is the layout the same centred stack as another screen?** Stage it from what's happening.
5. **Any template patterns?** Step dots, segmented controls, settings-style cards, pills, generic sunbursts, words written inside an empty picture slot.
6. **Small print** in anything but the `Caption` style (12), or underlined links?
7. **A real empty state** that names the next action in her voice or in the scene?
8. **Copy:** would Bumbleina say it out loud? No generic app copy, no guilt, no "days missed".
9. **AI-art tells:** halos or fringes on cutouts, melted details, extra fingers, pseudo-text, the same pose everywhere, ornament that means nothing.
10. **Shared parts:** does it use the shared parts (`ui/`, `screens/parts.rs`), not a private copy?

## 9. Still to design
- The main button (#595)
- Notifications and lantern (#592)
- The board HUD mock (#600)
- Today's minutes in Main's scene (#597)
- Bloom (#602) and Create (#603)
- Whether Main keeps the looking glass (#599)
- Bumbleina's small chibi with bee wings (Molly's own session; #593)
