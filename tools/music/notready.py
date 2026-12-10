"""'Not ready yet' plant-tap takes: two soft notes, a falling plip pair, a jelly wobble."""
import numpy as np, soundfile as sf
from stinger_render import render, hall, norm, SR
from rain import plip, fit
UHUH = [(0.02, 79, .12), (0.16, 76, .3)]          # G5 then E5: a gentle "uh-uh"
def plips2():
    x = np.zeros(int(.8 * SR))
    for t, f in [(0.02, 880), (0.15, 660)]:
        p = plip(f); i = int(t * SR); x[i:i + len(p)] += p
    return np.stack([x, x], 1)
def wobble(f0=520, dur=0.45):
    t = np.arange(int(dur * SR)) / SR
    f = f0 * (1 + 0.12 * np.sin(2 * np.pi * 14 * t) * np.exp(-t / 0.15)) * (1 - 0.15 * t / dur)
    x = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-t / 0.12) * np.minimum(1, t / 0.004)
    x += 0.25 * np.sin(2 * 2 * np.pi * np.cumsum(f) / SR) * np.exp(-t / 0.06)
    return np.stack([x, x], 1)
T = {"nr-1-marimba": render([(12, UHUH, 100)], .8), "nr-2-harp": render([(46, UHUH, 95)], .8),
     "nr-3-plips": plips2(), "nr-4-wobble": wobble()}
for k, x in T.items():
    sf.write(f"{k}.wav", norm(hall(fit(x, .8), rt=.6, wet=.12)), SR); print(k)
