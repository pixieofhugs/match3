"""Cut each music track to a seamless loop (#355). Needs ffmpeg and numpy; originals come from the desktop.
Usage: python loop.py [name ...]   (default: all; rewrites app/audio/<name>.ogg, then run seam.py)
The generated songs have an intro and an outro, so looping them drains to silence. This keeps the body
(median -6 dB to median -6 dB), snaps it to whole bars, and crossfades the song's own outro into the head
with an equal-power curve, so the last sample flows straight into the first.
Originals: the picked flacs in desktop:~/Projects/sigils-audio/picks/ (copied to the temp dir, or read from
tools/music/picks/ if you drop one there). Re-encoded like the game's files: 44.1 kHz stereo Vorbis q5."""
import os, subprocess, sys, tempfile
import numpy as np
from seam import SR, levels, measure

HERE = os.path.dirname(os.path.abspath(__file__))
AUDIO = os.path.join(HERE, "../../app/audio")
DESK = "desktop:Projects/sigils-audio/picks/"
XFADE = 2.0  # seconds
# name: (original flac in the desktop's picks/, BPM of its gen job, dB the game's old file sat vs the flac)
# BPMs: focus.json (drift 64, garden 70), board4.json 100, board-alts.json 96 / 92, hard-build.json 104,
# title-and-alts.json title-a 84. music-home is title A (picks.txt says B, but the game's file matches A).
TRACKS = {
    "music-home":    ("music-title-a", 84, 0.0),
    "music-home-2":  ("music-garden-alt", 70, 0.0),
    "music-board":   ("music-board", 100, -0.7),
    "music-board-3": ("music-board-3", 92, 0.0),
    "music-hard":    ("music-hard", 104, 0.0),
    "music-focus":   ("music-focus", 64, 0.0),
    # more-bgm.json (2026-12-13), as rendered; each comment is its job name (tools/music/jobs/) and seed
    "music-board-4": ("music-board-4", 100, 0.0),  # music-board-synthcello_v1, seed 2101
    "music-board-5": ("music-board-5", 100, 0.0),  # music-board-synthcello_v2, seed 2102
    "music-focus-2": ("music-focus-2", 88, 0.0),  # music-shop-cloudkingdom_v1, seed 2801
    "music-focus-3": ("music-strings-calm", 60, 0.0),  # music-focus-strings_v2, seed 2402
    "music-home-choir":       ("music-choir", 62, 0.0),  # music-focus-choir_v1, seed 2501
    "music-home-storybook-1": ("music-shop-storybook-1", 96, 0.0),  # music-board-storybook_v1, seed 2201
    "music-home-storybook-2": ("music-shop-storybook-2", 96, 0.0),  # music-board-storybook_v2, seed 2202
    "music-home-cloudkingdom": ("music-shop-cloudkingdom-2", 88, 0.0),  # music-shop-cloudkingdom_v2, seed 2802
    "music-home-rainyday-1":  ("music-shop-rainyday-1", 72, 0.0),  # music-shop-rainyday_v1, seed 2701
    "music-home-rainyday-2":  ("music-shop-rainyday-2", 72, 0.0),  # music-shop-rainyday_v2, seed 2702
    "music-home-starrynight-1": ("music-shop-starrynight-1", 76, 0.0),  # music-shop-starrynight_v1, seed 2601
    "music-home-starrynight-2": ("music-shop-starrynight-2", 76, 0.0),  # music-shop-starrynight_v2, seed 2602
    # more-bgm-bold.json (2026-12-13), as rendered
    "music-board-6": ("music-board-6", 120, 0.0),  # music-board-cloudquest_v2, seed 3302
    "music-board-7": ("music-board-7", 98, 0.0),  # music-board-moonfunk_v2, seed 3202
    "music-board-8": ("music-board-8", 112, 0.0),  # music-board-starcascade_v1, seed 3101
    "music-board-9": ("music-board-9", 112, 0.0),  # music-board-starcascade_v2, seed 3102
    "music-hard-2":  ("music-hard-2-spliced", 98, 0.0),  # music-board-moonfunk_v1, seed 3201; the take stopped dead twice, spliced (see picks.txt)
    "music-home-fairyball": ("music-shop-fairyball-2", 132, 0.0),  # music-shop-fairyball_v2, seed 3502
}

def decode(path):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", path, "-ar", str(SR), "-ac", "2", "-f", "f32le", "-"],
                         capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.float32).reshape(-1, 2)

def cut(x, bpm, flat=False):
    """x: (n, 2) float. Returns (loop body, passed): whole bars, outro crossfaded into the head; passed is False if no cut met the seam budget."""
    bar = 4 * 60 / bpm * SR
    xf = int(XFADE * SR)
    db = levels(x.mean(1), 0.5)
    ok = np.flatnonzero(db >= np.median(db) - 6)
    s0, e0 = ok[0] * 0.5 * SR, (ok[-1] + 1) * 0.5 * SR
    best = None
    for ds in range(-2, 21):  # nearby bar choices; longest cut with a smooth seam
        for dn in range(-20, 3):
            s = int(round((round(s0 / bar) + ds) * bar))
            n = round((e0 - s0) / bar) + dn
            e = int(round(s + n * bar))
            if s < 0 or n < 4 or e + xf > len(x):
                continue
            y = x[s:e].copy()
            t = np.linspace(0, np.pi / 2, xf)[:, None]  # equal power: outro continuation out, head in
            y[:xf] = x[e:e + xf] * np.cos(t) + x[s:s + xf] * np.sin(t)
            h, tl, f, l, dips = measure(y.mean(1), dip=5.5)  # margin: encoding moves windows a little
            score = max(h, tl, abs(f), abs(l), abs(f - l)) + (dips if flat else 0)
            ok_ = score <= 2.5 and not (flat and dips)  # margin under seam.py's 3 dB; of the passing cuts keep the longest
            key = (ok_, len(y) if ok_ else -score)
            if best is None or key > best[0]:
                best = (key, y)
    return best[1], best[0][0]

def encode(y, out):
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(SR), "-ac", "2", "-i", "-",
                    "-c:a", "libvorbis", "-q:a", "5", "-ar", str(SR), out], input=y.astype(np.float32).tobytes(), check=True)

if __name__ == "__main__":
    for name in sys.argv[1:] or TRACKS:
        src, bpm, gain = TRACKS[name]
        flac = os.path.join(HERE, "picks", src + ".flac")
        if not os.path.exists(flac):
            flac = os.path.join(tempfile.gettempdir(), src + ".flac")
            if not os.path.exists(flac):
                subprocess.run(["scp", "-q", f"{DESK}{src}.flac", flac], check=True)
        x = decode(flac) * 10 ** (gain / 20)
        y, passed = cut(x, bpm, flat="focus" in name)
        if not passed:
            print(f"FAIL {name}")
            sys.exit(1)
        encode(y, os.path.join(AUDIO, name + ".ogg"))
        print(f"{name}: {len(x) / SR:.2f}s -> {len(y) / SR:.2f}s ({len(y) / (4 * 60 / bpm * SR):.0f} bars at {bpm} BPM)")
