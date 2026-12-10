"""Level-start takes: a rising 'here we go' that stops on an open note (G), in the win stinger's family."""
import numpy as np, soundfile as sf
from stinger_render import render, hall, norm, SR
from rain import plip, fit
RISE = [(0.02, 60, .5), (0.12, 64, .5), (0.22, 67, .5), (0.32, 72, .6), (0.44, 74, 1.4)]   # C E G C' → D: hangs open
RISE2 = [(0.02, 67, .3), (0.10, 72, .3), (0.18, 76, .4), (0.30, 79, 1.4)]                  # G C E → G: bright, expectant
SWELL = [(0.0, 55, 1.0), (0.0, 62, 1.0), (0.0, 67, 1.0)]                                    # G sus chord under the strings
def plip_rise():
    x = np.zeros(int(1.6 * SR))
    for t, f in [(0.02, 523), (0.11, 659), (0.20, 784), (0.30, 1047), (0.42, 1175)]:
        p = plip(f / 2); i = int(t * SR); x[i:i + len(p)] += p
    return np.stack([x, x], 1)
T = {
    "ls-1-harp-rise": render([(46, RISE, 95)], 1.6),
    "ls-2-marimba-harp": render([(12, RISE2, 95), (46, RISE2, 70)], 1.6),
    "ls-3-swell-pluck": fit(render([(49, SWELL, 75), (46, [(0.85, 79, 1.0), (0.85, 74, 1.0)], 100)], 1.8), 1.8),
    "ls-4-plips-rise": plip_rise(),
}
if __name__ == "__main__":
    for k, x in T.items():
        sf.write(f"{k}.wav", norm(hall(fit(x, 1.8), rt=1.0, wet=.18)), SR); print(k)
