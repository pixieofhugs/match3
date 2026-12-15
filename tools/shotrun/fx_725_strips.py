#!/usr/bin/env python3
"""Cuts frame strips (7 frames, start to finish) out of fx_725.sh's raw gallery shots (#725).
Usage: fx_725_strips.py <raw-dir> <out-prefix>. Needs ImageMagick. Mirrors screens::gallery::fx's layout at 540x960."""
import subprocess, sys, glob, os
raw, prefix = sys.argv[1], sys.argv[2]
# (name, secs, cell index) in gallery order; the twirl has its own board rect
fx = [("cloud hit", .45), ("cloud break", .8), ("frost crack", .45), ("frost break", .8), ("star seed", .9), ("hex chain", .9),
      ("jar glug", .45), ("jar burst", .8), ("hex stone", .8), ("bramble snip", .9), ("bramble grows", .9), ("tower", 1.6),
      ("comet charm", .9), ("bomb charm", .9), ("star charm", .9), ("moon pin", .45), ("fairy swap", .9)]
ts = sorted(float(os.path.basename(f)[:-4]) for f in glob.glob(raw + "/*.png") if not os.path.basename(f).startswith("row"))
def pick(k, secs, want):
    per = secs + .6
    best = min(ts, key=lambda t: abs(((t + .37 * k) % per) / secs - want))
    return best
def crop(t, x, y, w, h):
    return ["(", f"{raw}/{t:.2f}.png", "-resize", "540x960!", "-crop", f"{w}x{h}+{int(x)}+{int(y)}", "+repage", ")"]
rows = []
for k, (name, secs) in enumerate(fx):
    cx, cy = 270 + (k % 4) * 104 - 156, 140 + (k // 4) * 104
    big = 100 if name in ("hex stone", "tower", "star seed") or "charm" in name else 80
    frames = []
    for want in [0.04, 0.2, 0.36, 0.52, 0.68, 0.84, 0.97]:
        t = pick(k, secs, want)
        frames += crop(t, cx - big, cy - big, 2 * big, 2 * big)
    out = f"{raw}/row{k}.png"
    subprocess.run(["magick"] + frames + ["+append", "-resize", "x130", out], check=True)
    rows.append((name, out))
# the twirl: its board rect
frames = []
for want in [0.04, 0.2, 0.36, 0.52, 0.68, 0.84, 0.97]:
    t = pick(0, 1.4, want)
    frames += crop(t, 94, 718, 352, 204)
subprocess.run(["magick"] + frames + ["+append", "-resize", "x130", f"{raw}/row99.png"], check=True)
rows.append(("teacup twirl", f"{raw}/row99.png"))
def sheet(rs, dest):
    args = []
    for name, f in rs:
        args += ["(", f, "-background", "#1a1432", "-gravity", "NorthWest", "-fill", "#c9c0ee", "-pointsize", "14", "-annotate", "+4+4", name, ")"]
    subprocess.run(["magick"] + args + ["-background", "#1a1432", "-append", "-quality", "88", dest], check=True)
sheet(rows[:9], prefix + "-1.jpg")
sheet(rows[9:], prefix + "-2.jpg")
