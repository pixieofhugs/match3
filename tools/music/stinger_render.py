"""Win stinger: the old take's notes, re-rendered through MuseScore General (MIT) with real-instrument presets.
Needs tinysoundfont, numpy, soundfile and the .sf2 next to it. Molly picked mix 3 (harp-marimba-strings) for app/audio/win-stinger.ogg."""
import numpy as np, soundfile as sf, tinysoundfont as tsf
SR = 44100
SF2 = "MuseScore_General.sf2"  # MIT, ftp.osuosl.org/pub/musescore/soundfont/MuseScore_General/
# (time s, midi note, length s) transcribed from app/audio/win-stinger.ogg: C D E G G E C' run over C4, then a C chord ringing.
RUN = [(0.02, 72, .12), (0.14, 74, .10), (0.24, 76, .26), (0.50, 79, .10), (0.60, 79, .28), (0.88, 76, .12), (1.00, 84, 2.8)]
CHORD = [(1.00, n, 2.8) for n in (60, 64, 67, 76)]   # C4 E4 G4 E5 under the top C6
BASS = [(0.02, 48, 3.8)]                             # held C3
# GM presets (0-based): 46 harp, 12 marimba, 73 flute, 48 strings, 24 nylon guitar, 75 pan flute, 49 slow strings
MIXES = {
    "harp-flute":        [(46, RUN + CHORD, 100), (73, RUN, 80)],
    "marimba-strings":   [(12, RUN, 110), (49, CHORD + BASS, 70)],
    "harp-marimba-strings": [(46, RUN + CHORD, 95), (12, RUN, 80), (49, CHORD + BASS, 60)],
    "guitar-panflute-strings": [(24, RUN + CHORD, 105), (75, RUN, 70), (49, BASS + CHORD, 55)],
}
def render(parts, secs=4.2):
    s = tsf.Synth(samplerate=SR); sfid = s.sfload(SF2)
    ev = []
    for ch, (prog, notes, vel) in enumerate(parts):
        s.program_select(ch, sfid, 0, prog)
        for t, n, d in notes: ev += [(t, 1, ch, n, vel), (t + d, 0, ch, n, 0)]
    out, now = [], 0.0
    for t, on, ch, n, vel in sorted(ev) + [(secs, 0, 0, 0, 0)]:
        k = int((t - now) * SR)
        if k > 0: out.append(np.frombuffer(s.generate(k), np.float32).reshape(-1, 2).copy()); now += k / SR
        (s.noteon(ch, n, vel) if on else s.noteoff(ch, n))
    return np.concatenate(out)
def hall(x, rt=1.6, wet=0.22, seed=0):
    # shortcut: synthetic noise-tail reverb, fine for a 4s stinger; use a real IR if it sounds cheap.
    n = int(rt * SR); env = np.exp(-6.9 * np.arange(n) / n)
    ir = np.random.default_rng(seed).standard_normal((n, 2)) * env[:, None]; ir /= np.abs(ir).sum(0) ** .5 * 8
    wetx = np.stack([np.convolve(x[:, c], ir[:, c])[: len(x)] for c in (0, 1)], 1)
    return x + wet * wetx
def norm(x, peak_db=-3):
    fade = np.ones(len(x)); fade[-int(.4 * SR):] = np.linspace(1, 0, int(.4 * SR))
    x = x * fade[:, None]; return x / np.abs(x).max() * 10 ** (peak_db / 20)
if __name__ == "__main__":
    import os; os.makedirs("takes", exist_ok=True)
    for i, (name, parts) in enumerate(MIXES.items(), 1):
        sf.write(f"takes/{i}-{name}.wav", norm(hall(render(parts))), SR); print(i, name)
