"""Focus-start, zen round: shakuhachi, koto, and a synthesized singing bowl over take 4's breath swell."""
import numpy as np, soundfile as sf
from stinger_render import render, hall, norm, SR
from rain import fit
SECS = 3.6
CHORD = [(0.0, 48, 3.0), (0.0, 55, 3.0), (0.0, 64, 3.0)]
def bowl(f0=196.0, secs=SECS, at=0.05):
    # singing bowl: inharmonic partials, each a close pair that beats slowly, soft mallet attack, long decay
    t = np.arange(int(secs * SR)) / SR
    x = np.zeros_like(t)
    for ratio, amp, dec in [(1, 1, 3.0), (2.76, .5, 2.2), (5.4, .22, 1.4), (8.9, .08, .8)]:
        f = f0 * ratio
        x += amp * (np.sin(2 * np.pi * f * t) + np.sin(2 * np.pi * (f + 1.3) * t)) * np.exp(-t / dec)
    x *= np.minimum(1, t / 0.012)
    x = np.roll(x, int(at * SR)); x[: int(at * SR)] = 0
    return np.stack([x, np.roll(x, 40)], 1)
breath = render([(49, CHORD, 80)], SECS)                                                     # take 4's string swell
T = {
    "fz-1-shakuhachi": fit(breath, SECS) * .7 + fit(render([(77, [(0.3, 67, 2.2)], 85)], SECS), SECS),   # 77 = shakuhachi
    "fz-2-koto": fit(render([(107, [(0.05, 55, 2.5), (0.45, 62, 2.5)], 90), (89, CHORD, 50)], SECS), SECS),  # 107 = koto
    "fz-3-bowl": bowl(),
    "fz-4-bowl-breath": fit(breath, SECS) * .5 / max(1e-9, np.abs(breath).max()) + .6 * bowl() / np.abs(bowl()).max(),
}
if __name__ == "__main__":
    for k, x in T.items():
        sf.write(f"{k}.wav", norm(hall(fit(x, SECS), rt=2.0, wet=.2)), SR); print(k)
