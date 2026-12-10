"""Key check (design/audio-keys.md): is each clip pitched or noise, and which pitch classes dominate. Safe notes are E, F#, A, B.
Usage: keycheck.py "<glob>" [...]   (needs librosa)"""
import sys, glob, numpy as np, librosa
NAMES = "C C# D D# E F F# G G# A A# B".split()
SAFE = {"E", "F#", "A", "B"}
for f in sorted(sum([glob.glob(p) for p in sys.argv[1:]], [])):
    if "/music" in f: continue
    y, sr = librosa.load(f, sr=22050, mono=True)
    if len(y) < 2048: y = np.pad(y, (0, 2048 - len(y)))
    flat = float(np.mean(librosa.feature.spectral_flatness(y=y)))          # ~0 tonal, ~1 noise
    C = librosa.feature.chroma_cqt(y=y, sr=sr).mean(1); C /= C.max()
    top = [NAMES[i] for i in np.argsort(C)[::-1] if C[i] > 0.6][:4]
    kind = "tonal" if flat < 0.02 and C.std() > 0.2 else "noisy/mixed"
    bad = [n for n in top if n not in SAFE] if kind == "tonal" else []
    print(f"{f.split('/')[-1]:28} {kind:12} flat {flat:.3f}  notes {' '.join(top)}" + (f"  OFF-KEY: {' '.join(bad)}" if bad else ""))
