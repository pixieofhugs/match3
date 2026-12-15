# Audio keys: making every sound effect fit every track

Read this before generating music or any pitched sound effect. Molly asked for it on 2026-12-10: the game's sound effects must sound good over all of its music.

## The rule

**Music** is only in a key that contains E, F#, A and B:

| Allowed (1–4 sharps) | Not allowed |
|---|---|
| G major, D major, A major, E major | C major, F major, B♭ major, any flat key |
| E minor, B minor, F# minor, C# minor | A minor, D minor, G minor |

**Pitched sound effects** (chimes, stingers, jingles, tuned pops, plucked notes) use only **E, F#, A, B**, in any octave. Those four notes belong to every allowed key, so an effect built from them can't clash with any track. Together they form a soft, open, "suspended" sound (E–A–B, E–F#–B), which suits a magical game. A lingering or last note should be E, A or B. F# is best as a passing note.

**Unpitched effects** (whooshes, clicks, pours, rustles, poofs, cracks) are exempt. Noise has no key. Keep a "click" or "pop" noisy enough that no clear note rings out of it. If one does ring, retune it (see below).

This is standard game-audio practice: tonal UI and reward sounds get tuned to the music's key, and noise doesn't need to be. Games with music that changes key either retune effects live (Sky: Children of the Light) or mark key changes in the music (Peggle Blast). A shared set of safe notes gets the same result with no code.

## Why these keys

Shipped and picked music, 2026-12-10:

| Track | Key | Fits the rule |
|---|---|---|
| board (`music-board.ogg`) | E major | yes |
| home, Title B (#261) | G major | yes |
| home alternates, Night Garden 1 and 3 (#299) | A major | yes |
| focus, Drift 4 (#298) | D major | yes |
| home spare, Title A | D major | yes |

Every key in this table already has E, F#, A and B, so the rule changes no music Molly has picked.

## Effects that break the rule today

Measured with `tools/music/keycheck.py` (pitch classes from chroma, and spectral flatness to tell pitched sounds from noise):

| Effect | Notes now | Clashes with | Fix |
|---|---|---|---|
| `pop-0`…`pop-4` (match pops, the most frequent sound) | G A B C# D# (whole-tone climb) | G in E major; C#, D# in G/D major | Re-pitch the ladder onto safe notes: E, F#, A, B, then E an octave up |
| `win-stinger` (#251 pick) | C D E G → C over a C chord | C and G clash with D/A/E major | Re-render with `stinger_render.py` on safe notes, e.g. E F# A B B A → E' over an E–B–E chord. Ask Molly first: she picked this melody |
| `level-start` (#268 pick) | G C E → G | C, G | Re-render with `levelstart.py`: E A B → E' (or B A E → B) |
| `focus-start` (#268 pick) | flute C over C/G | C, G | Re-render with `focusstart.py`: flute B over a low E–B harp and pad |
| `plant-not-ready` (#264 pick) | G → E | G | Re-render with `notready.py`: A → E or B → A |
| `out-of-moves` | C D# D F | most keys | Regenerate as a soft E–B or A–E fall |
| `bank-empty`, `praise-sweet`, `praise-lovely`, `praise-wonderful`, `focus-complete`, `want-granted`, `reward-reveal`, `bonus-*`, `goal-done` | mostly G, C, D, with some F | partly | Retune each to the nearest safe note (below) |

The soundfont-rendered effects are easy to move: their notes are MIDI numbers at the top of each script in `tools/music/`.

## How to make or fix a pitched effect

- **Rendered (soundfont):** write the notes yourself from E, F#, A, B. MIDI numbers: E4 64, F#4 66, A4 69, B4 71, E5 76, F#5 78, A5 81, B5 83, E6 88. Molly's picks show this route beats text-to-audio for anything melodic.
- **Generated (Stable Audio):** you can't set the pitch in a prompt. Generate, run `keycheck.py`, then shift the strongest note to the nearest safe note: `rubberband -q -p <semitones> in.wav out.wav`, keeping shifts within ±3 semitones so it still sounds natural.
- **Music (ACE-Step):** always set `"key"` in the job to an allowed key. Hard/boss levels get the minor ones (E minor, B minor, F# minor) for a darker, more intense colour. The job key is a strong hint, not a guarantee, so check a pick with `keycheck.py` before handing it off.

## Checking

`tools/music/keycheck.py "<glob>"` prints each clip's pitched-or-noise verdict and its strongest pitch classes. A pitched clip passes when its main notes are only E, F#, A and B. For music, check that its scale has all four.

## Other notes for music bots

- **Keep arrangements sparse.** ACE-Step pops and crackles on busy, bright parts like fast plucks, claps and glassy arpeggios: all 12 renders of one busy prompt failed. Give each track one moving part and keep everything else sustained. Score renders for clipping and jumps before playing them to Molly (`score.py` in the session scratchpad; the logic is clipped samples, sample-to-sample jumps, and the share of energy above 12 kHz).
- **Same seeds, same audio.** A same-seed re-render is bit-identical, even when another job shares the GPU. To fix a damaged render, keep the job seed and change only the sampler seed (`rerender.py`).
- **Steady whines** (narrow tones at a fixed pitch for the whole track) can be notched out with ffmpeg `equalizer=f=<hz>:t=h:w=50:g=-30`. Find them by tracking narrow spectral peaks over time, not just in the average spectrum.
- Molly's taste: synths woven with flute and marimba, ethereal, no celesta, glockenspiel, music box or polka. Effects are single sounds, never doubles.

Sources: [Audiokinetic, "Tuning your game: music theory for sound design"](https://audiokinetic.com/en/blog/tuning-your-game-music-theory-for-sound-design) · [Audiokinetic, "Peggle Blast: peg hits and the music system"](https://blog.audiokinetic.com/en/peggle-blast-peg-hits-and-the-music-system) · [Sky: Children of the Light music scale guide](https://sky-children-of-the-light.fandom.com/wiki/Music_Scale_Guide) · [html5gamedevs, producing tones that match music](https://www.html5gamedevs.com/topic/9411-producing-tones-that-match-music-in-js-ingame/) · [Game Developer, the soundscape of Suara](https://www.gamedeveloper.com/audio/the-soundscape-of-suara-an-audio-reactive-action-game)
