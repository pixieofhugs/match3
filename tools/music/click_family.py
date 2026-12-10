"""Click family (#250): Molly's ui-tap click on top of a faint whoosh (the old open/back/close whooshes, lowpassed). She picked the -12 dB "faint" level for all three."""
import numpy as np, soundfile as sf
SR = 44100
def load(p):
    x, sr = sf.read(p); assert sr == SR, p
    return (x if x.ndim > 1 else np.stack([x, x], 1)) / np.abs(x).max()
def lowpass(x, hz):
    a = np.exp(-2 * np.pi * hz / SR); y = np.zeros_like(x)
    for i in range(1, len(x)): y[i] = (1 - a) * x[i] + a * y[i - 1]
    return y
click = load("click/3-first-low.wav")
for name in ["popup-open", "ui-back", "popup-close"]:
    w = lowpass(load(f"fam/now-{name}.wav"), 5000); w /= np.abs(w).max()
    for tag, db in [("faint", -12), ("present", -6)]:
        n = max(len(click), len(w)); out = np.zeros((n, 2))
        out[: len(w)] += 10 ** (db / 20) * w
        out[: len(click)] += click
        f = np.ones(n); f[-int(.12 * SR):] = np.linspace(1, 0, int(.12 * SR))
        out = out * f[:, None] / np.abs(out).max() * 10 ** (-3 / 20)
        sf.write(f"fam3/{name}-{tag}.wav", out, SR); print(name, tag, f"{n / SR:.2f}s")
