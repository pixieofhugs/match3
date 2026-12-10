"""Rain-chime pour takes: pentatonic 'raindrop' notes via MuseScore General (MIT), plus synthesized water-drop plips."""
import numpy as np, soundfile as sf
from stinger_render import render, hall, norm, SR
PENTA = [84, 86, 88, 91, 93, 96]          # C6 D6 E6 G6 A6 C7
def drops(seed, n=8, span=1.5):
    r = np.random.default_rng(seed)
    t = np.sort(span * r.random(n) ** 1.6)  # bunched at the start, thinning out like the last drops
    t[0] = 0.02
    return [(float(a), int(r.choice(PENTA)), 0.6) for a in t]
def plip(f0, dur=0.09):
    # water drop: sine whose pitch sweeps up fast, with a quick decay
    t = np.arange(int(dur * SR)) / SR
    f = f0 * (1 + 1.2 * (1 - np.exp(-t / 0.012)))
    return np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-t / 0.025) * np.minimum(1, t / 0.001)
def plips(notes, secs=2.4):
    x = np.zeros(int(secs * SR))
    for t, n, _ in notes:
        p = plip(440 * 2 ** ((n - 12 - 69) / 12)); i = int(t * SR); x[i:i + len(p)] += p[: len(x) - i]
    return np.stack([x, x], 1)
def fit(x, secs=2.4):
    return np.pad(x, ((0, max(0, int(secs * SR) - len(x))), (0, 0)))[: int(secs * SR)]
if __name__ == "__main__":
    d = drops(11)
    TAKES = {
        "1-harp-rain": render([(46, d, 90)], 2.4),
        "2-marimba-rain": render([(12, d, 95)], 2.4),
        "3-plips": plips(drops(12, n=9)),
        "4-plips-harp": fit(0.8 * plips(drops(12, n=9))) + fit(render([(46, [(0.02, 72, 1.5), (0.02, 79, 1.5)], 55)], 2.4)),
    }
    for k, x in TAKES.items():
        sf.write(f"{k}.wav", norm(hall(fit(x), rt=1.2, wet=0.18)), SR); print(k)
