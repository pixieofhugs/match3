"""tapmap.py DIR NAME: draws NAME.tsv's ghost taps over NAME.png as NAME-map.png.
green = changed screen, blue = sound or picker only, gold = bubble, red = nothing at all."""
import subprocess, sys

d, name = sys.argv[1], sys.argv[2]
W, H = map(int, subprocess.check_output(["magick", "identify", "-format", "%w %h", f"{d}/{name}.png"]).split())
m = min(W / 390, H / 844)
ox, oy = (W - 390 * m) / 2, (H - 844 * m) / 2
rows = [l.rstrip("\n").split("\t") for l in open(f"{d}/{name}.tsv")]
draw = []
for r in rows:
    x, y = float(r[0]), float(r[1])
    if x < 0:
        continue
    moved, sound, bubble, _saved, picked = (r[i] == "1" for i in range(2, 7))
    col = "#3c3" if moved else "#fc3" if bubble else "#39f" if (sound or picked) else "#f33"
    px, py = ox + x * m, oy + y * m
    draw += ["-fill", col, "-stroke", "black", "-draw", f"circle {px:.0f},{py:.0f} {px + 7:.0f},{py:.0f}"]
subprocess.run(["magick", f"{d}/{name}.png", "-fill", "#0006", "-draw", f"rectangle 0,0 {W},{H}", *draw, "-resize", "50%", f"{d}/{name}-map.png"], check=True)
print(name, sum(1 for r in rows if float(r[0]) >= 0 and all(r[i] == "0" for i in (2, 3, 4, 6))), "silent of", len(rows) - 1)
