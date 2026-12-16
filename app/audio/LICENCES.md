# Audio licences

Molly selected the clips. Most were generated on the desktop with ComfyUI (`tools/music/`).

| Files | Model | Licence |
|---|---|---|
| `music-*.ogg` | ACE-Step 1.5 XL (sft) | MIT |
| `pour-mana.ogg` | Stable Audio Open 1.0 | Stability AI Community License: free under $1M/yr revenue |
| `win-stinger.ogg`, `level-start.ogg`, `focus-start.ogg`, `plant-not-ready.ogg` | MuseScore General soundfont, rendered by `tools/music/stinger_render.py`, `levelstart.py`, `focusstart.py`, `notready.py` | MIT (notice below) |
| `power-made-bomb.ogg` | Locally synthesized E-to-A wind chime | Original synthesis, no third-party samples |
| `pet-*.ogg` | Locally synthesized animal calls and plant chime | Original synthesis, no third-party samples |
| every other `.ogg` | Stable Audio 3 small SFX | Stability AI Community License: free under $1M/yr revenue |

The seven music loops use restored masters of the original lossless picks. The boss loop (`music-hard.ogg`) also includes five locally synthesized answers to its lead melody.

The sound effects use 45 remasters (`power-made-bomb.ogg` was replaced by the synthesized chime, see its row): 38 from matching lossless takes and seven from the previously shipped effects. `bomb-fires.ogg` and the `combo-*-bomb.ogg` files also carry locally synthesized low harmonics.

Encoded at 44.1 kHz (quad-snd resamples anything else badly at load). `pop-1`…`pop-4` are `pop-0` pitched up a whole tone per step with ffmpeg `asetrate`.

The MuseScore General clips use samples from MuseScore_General.sf2: FluidR3 (original version) by Frank Wen, Copyright (c) 2000-02; mono conversion (FluidR3Mono) by Michael Cowgill, Copyright (c) 2014-17; adaptation for MuseScore_General.sf2 by S. Christian Collins, Copyright (c) 2018-19. Shared under the MIT licence.
