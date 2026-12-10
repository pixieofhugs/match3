"""Focus-start takes: calm, settling, falling to rest (the opposite of level-start's rise)."""
import numpy as np, soundfile as sf
from stinger_render import render, hall, norm, SR
from rain import plip, fit
SETTLE = [(0.02, 79, .8), (0.30, 76, .8), (0.58, 74, .8), (0.90, 72, 2.0)]                   # G E D → C: settling home
CHORD = [(0.0, 48, 2.6), (0.0, 55, 2.6), (0.0, 64, 2.6)]                                      # open C chord
T = {
    "fs-1-marimba-settle": render([(12, SETTLE, 90)], 2.8),
    "fs-2-harp-settle-pad": render([(46, SETTLE, 85), (89, CHORD, 55)], 2.8),                # 89 = warm pad
    "fs-3-flute-breath": render([(73, [(0.05, 72, 1.6)], 75), (46, [(0.05, 48, 2.4), (0.05, 55, 2.4)], 80), (89, CHORD, 45)], 2.8),
    "fs-4-strings-breath": render([(49, CHORD, 80), (46, [(1.0, 60, 1.6)], 85)], 2.8),
}
if __name__ == "__main__":
    for k, x in T.items():
        n = len(x); env = np.minimum(1, np.arange(n) / (0.04 * SR))[:, None]
        sf.write(f"{k}.wav", norm(hall(fit(x * env, 2.8), rt=1.6, wet=.22)), SR); print(k)
