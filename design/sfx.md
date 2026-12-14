# Sound effects

> Drafted 2026-12-09 from `PRODUCT.md`, `design/levels.md`, `design/ui-flows.md`. Made with `tools/music/sfx_gen.py` (Stable Audio 3), normalized before use.
> **In the game (2026-12-09):** every clip in `app/audio/`, played by name through `app/src/sfx.rs`. Molly picked the music, swap-back, match pop, cascade step (folded into the climbing pop), land, reshuffle and the first four praise steps by ear; everything else was an RNG pick from 4 takes, to be judged in play.
> Picks for sounds with no feature yet (blockers, satchel, garden, Bumbleina care, bonus envelope…) wait on the desktop in `~/Projects/sigils-audio/picks/`; `picks.txt` there says which take each one is. Prompt lessons: name ~5 instruments and their roles (never "BGM"), no celesta/glockenspiel/music box, and clean single-tone SFX prompts; `tools/music/rerender.py` keeps a take's song and re-renders it cleaner.
> **v1** = needed for the v1 scope; **later** = waits for its feature.
> Sounds that fire often get 2–4 variants picked at random, marked ×N.

**Sound palette:** celesta, music box, glockenspiel, harp, soft chimes, glassy crystal, cork/wood plunks, airy whooshes. Cozy and round, never harsh. Bad news sounds soft and neutral, never like a failure buzzer (pillar 4).

## Board: core play (v1)
| Sound | When |
|---|---|
| swap ×2 | legal swap (built) |
| swap back ×2 | illegal swap bounces back |
| match pop ×4 | a match of 3 clears; pitch rises with each cascade wave |
| cascade step | each extra wave (or reuse the match pop, pitched up) |
| land / settle ×3 | pieces drop into place after a refill (very quiet) |
| reshuffle | no moves left, the board reshuffles itself |
| praise ladder ×5 | sweet · lovely · wonderful · magical · iconic: one rising chime per step |

## Power pieces (v1)
| Sound | When |
|---|---|
| power made: clearer ×3 / bomb / star | each one forms. The clearer is three single soft harp plucks, Molly's pick by ear (2026-12-10): the old "zippy charge up" was grating. Prompt: "one single soft harp pluck, one note, slow gentle ringing decay…", negative "glissando, arpeggio, many notes, fast notes"; a glissando crammed too many pitches into a second. |
| row/col clearer fires | a streak across the board |
| bomb fires | a soft, sparkly boom |
| star fires | a glittering burst that sweeps one colour |
| combo: clearer+clearer, clearer+bomb, bomb+bomb, star+any, star+star | bigger mixes of the above (5 sounds) |

## Blockers (by first level)
| Sound | Element | When |
|---|---|---|
| cloud puff | gloom cloud (11) | hit, layer lost |
| cloud clear | gloom / thick / storm cloud (11, 24, 25) | last layer gone |
| frost crack / frost shatter | frost, deep frost (17, 43) | layer lost / cleared |
| star seed collect | star seed (30) | reaches the bottom |
| star seed drop-in | star seed (30) | a new one spawns at the top |
| ribbon snip | hex ribbon (37) | ribbon cleared |
| jar fill ×3 | mana jar (49) | a charge added (rising pitch 1→6) |
| jar burst | mana jar (49) | 6 charges |
| stone clink / stone break | hex stone (56) | a match beside it (no effect) / a blast breaks it |
| bramble snip / bramble grow | hex bramble (64) | cleared / spreads to a gem |
| tower hit ×2 | invader tower (73) | each of 8 hits |
| wizard poof | invader tower (73) | tower falls, wizard flees |
| goal tick | any goal | the goal counter goes down by one |
| goal done | any goal | that goal is complete |

## Satchel: magic items (v1, unlock from level 10)
| Sound | When |
|---|---|
| item picked | a pre-level slot is filled |
| comet charm / bomb charm / star charm | the piece appears at level start (can reuse "power made") |
| moon pin | tap a cell |
| fairy swap | a free swap |
| shooting star | clears a row |
| teacup twirl | shuffle |

## Level flow (v1)
| Sound | When |
|---|---|
| level start | popup opens, "play". Marimba + harp rising G C E → G; MuseScore General render, `tools/music/levelstart.py` take 2 (#268) |
| last 5 moves warning | soft tick, once |
| bank empty | board pauses: a soft "go focus" chime, never alarming |
| win stinger | level won (short jingle, 2–3 s). Real-instrument re-render, `tools/music/stinger_render.py` mix 3: harp + marimba + slow strings (#251) |
| moves refund tally | unused moves counting into the bank (tick ×N, rising) |
| out of moves | a gentle, neutral sigh-chime (no "fail" sound) |
| reward reveal: seed + mana | the rewards appear |
| hard level badge | the hard tag on the start popup |

## Focus / pomodoro (v1)
| Sound | When |
|---|---|
| session start | the wand lights the spell circle. Breathy flute C5 over low harp and warm pad; `tools/music/focusstart.py` take 3 (#268) |
| star node lights | each minute (25 nodes): very soft, can be muted |
| session complete | big shimmering bell |
| bonus envelope open | sealed bonus roll opens; 4 versions for +5 / +10 / +20 / +40 |
| first session of the day | extra +10 flourish |
| break over | gentle bell, the break ends |
| wandered minutes | neutral, quiet note (no buzz) |
| match-3 locked tap | tapping Play during focus |

## Garden (v1)
| Sound | When |
|---|---|
| plant seed | seed drops into a teacup pot |
| pour mana | liquid magic pour, becomes a bud. Stable Audio Open foley, `water2.json` w2-pour-open take 3; plays on "Plant & Pour" in place of the button tick (#253) |
| plant not ready | tapping a bud that hasn't bloomed. Harp "uh-uh" G5 → E5, `tools/music/notready.py` take 2 (#264) |
| bud ready | a bud is waiting for the next session |
| bloom reveal | the big plant reveal |
| shimmer bloom | the rare variant: a bigger, glassier version of the bloom |
| rare seed packet: dewy / starlit / moonkissed | the seed reveal before planting (3 rising versions) |
| new herbarium entry | the first bloom of a species |
| harvest | pick the bloom into food |
| pot unlocked | a new pot (XP level-up) |
| crystal grow | purple mana grows a crystal (later: crystals have no job yet) |

## Bumbleina (v1)
| Sound | When |
|---|---|
| feed / nom ×3 | she eats garden food |
| energy pearl fills | one pearl on the string lights |
| energy full + gift | meter full, she brings a surprise |
| talk blip ×3 | her text appears (soft chirps, not a voice) |
| daily question dot | the red ? appears |
| answer sent / +1 seed | daily question answered |
| want granted | a want is fulfilled |
| reunion | coming back after 3+ days: diary/trinket reveal |
| tap reaction ×2 | poke her in the mirror. One clip bundled so far: `tap-reaction` (#254) |

## UI, everywhere (v1)
| Sound | When |
|---|---|
| tap | any button. **Picked by ear 2026-12-10 (#250):** one click (first click of the old double, down 2 semitones); skipped when back, popup open or popup close plays for the same press |
| back / close | leaving a screen or popup. **Picked 2026-12-10:** that click over the old whoosh, lowpass 5 kHz, whoosh 12 dB under; ui-back and popup-close |
| popup open / close | sheets and popups. **Picked 2026-12-10:** same recipe as back; Stable Audio 3 derived, licence unchanged; made by tools/music/click_family.py |
| toggle on / off | settings switches |
| tab switch | segmented control |
| XP gain / level up | player XP ring fills / new level |
| kingdom progress bead | the invaders are pushed back a step |
| locked | tapping something locked |
| creation: confirm | finishing Bumbleina's creation |
| starter gift | the 60-move welcome gift |

## Later
- Outfits / wardrobe: try on, buy.
- Friends arriving.
- Pledge sessions: pledge made, bonus bloom.
- Habits paying out.

## Music (for reference; not FX)
Built (ACE-Step, MIT; picked by ear):
| file | where |
|---|---|
| `music-home` | home rotation 1: Title B (#261) |
| `music-home-2` | home rotation 2: Night Garden take 1, seed 1201 (#299) |
| `music-board` | board rotation 1, and its popups; E major (#339) |
| `music-board-3` | board rotation 3: Dreamy Keys 1, seed 1601, E major, 92 BPM (#339) |
| `music-hard` | boards of `hard` levels, from their level-start screen to the end; boss track, B minor, ~1:45, `hard-levels.json` idx 0 (seed 1701), sampler seed 2014, rearranged by `rearrange.py` (#308) |
| `music-focus` | `FocusRun` only, volume 0.45: Drift take 4, seed 1104, no drums (#298) |
| `music-board-4` | board: synthcello_v1, seed 2101, G major, 100 BPM (more-bgm.json) |
| `music-board-5` | board: synthcello_v2, seed 2102, G major, 100 BPM (more-bgm.json) |
| `music-board-6` | board: cloudquest_v2, seed 3302, D major, 120 BPM (more-bgm-bold.json; v1 was out) |
| `music-board-7` | board: moonfunk_v2, seed 3202, B minor, 98 BPM (more-bgm-bold.json) |
| `music-board-8` | board: starcascade_v1, seed 3101, E major, 112 BPM (more-bgm-bold.json) |
| `music-board-9` | board: starcascade_v2, seed 3102, E major, 112 BPM (more-bgm-bold.json) |
| `music-hard-2` | hard rotation 2, boss: board-moonfunk_v1, seed 3201, B minor, 98 BPM; two dead stops spliced out (more-bgm-bold.json) |
| `music-focus-2` | focus: shop-cloudkingdom_v1, seed 2801, G major, 88 BPM (more-bgm.json) |
| `music-focus-3` | focus: focus-strings_v2, seed 2402, E major, 60 BPM (more-bgm.json) |
| `music-home-choir` | home: focus-choir_v1, seed 2501, A major, 62 BPM (more-bgm.json) |
| `music-home-storybook-1` | home: board-storybook_v1, seed 2201, D major, 96 BPM (more-bgm.json) |
| `music-home-storybook-2` | home: board-storybook_v2, seed 2202, D major, 96 BPM (more-bgm.json) |
| `music-home-cloudkingdom` | home: shop-cloudkingdom_v2, seed 2802, G major, 88 BPM (more-bgm.json) |
| `music-home-rainyday-1` | home: shop-rainyday_v1, seed 2701, C# minor, 72 BPM (more-bgm.json) |
| `music-home-rainyday-2` | home: shop-rainyday_v2, seed 2702, C# minor, 72 BPM (more-bgm.json) |
| `music-home-starrynight-1` | home: shop-starrynight_v1, seed 2601, E major, 76 BPM (more-bgm.json) |
| `music-home-starrynight-2` | home: shop-starrynight_v2, seed 2602, E major, 76 BPM (more-bgm.json) |
| `music-home-fairyball` | home: shop-fairyball_v2, seed 3502, A major, 132 BPM (more-bgm-bold.json) |

Board, focus, home and hard each rotate in order (hard rotates two boss tracks): home each time the home music starts, boards one per new level. Job JSONs are in `tools/music/jobs/`; `loop.py` TRACKS carries the same job names and seeds. Still needed: break, level 100 fortress, creation / first run.
