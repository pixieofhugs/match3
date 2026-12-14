# Mock: the dish wish uses Main's tall right strip (x 400-585, y 230-600): the cloud with the dish at the top,
# the ingredients hanging below it like charms on one thread, so 1 to 4 ingredients never clip the edge.
import sys
sys.path.insert(0, __file__.rsplit("/", 1)[0])
from wishlib import *
A = sys.argv[1]
n = int(sys.argv[2]) if len(sys.argv) > 2 else 3
shot = Image.open(f"{A}/design/shots/866-recipes/clean-main.png").convert("RGBA")
cx, cy = 488, 318
shot = cloud(shot, cx, cy, 165, 92)
dish = art(f"{A}/app/art/kitchen/{'kale-salad' if n == 3 else 'pancakes'}.png", 70)
shot.alpha_composite(dish, (cx - dish.width // 2, cy - dish.height // 2))
d = ImageDraw.Draw(shot)
for (x, y, r) in [(352, 378, 5), (376, 360, 7)]:
    d.ellipse([x - r, y - r, x + r, y + r], fill=(252, 247, 255, 255))
ings = {3: [("plants/kale-bloom", "have", 0), ("plants/edamame-bloom", "growing", 0.6), ("plants/bok_choy-bloom", "ghost", 0)],
        4: [("barn/egg", "have", 0), ("barn/milk", "have", 0), ("plants/cherry-bloom", "growing", 0.3), ("barn/honey", "ghost", 0)]}[n]
gap = 60 if n <= 3 else 54
ys = [cy + 92 + i * gap for i in range(n)]
# one thread, swaying a little: each bead sits a few px off the line, alternating
xs = [cx + (6 if i % 2 else -6) for i in range(n)]
pts = [(cx, cy + 48)] + list(zip(xs, ys))
for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
    for t in range(1, 8):
        u = t / 8; x = x0 + (x1 - x0) * u; y = y0 + (y1 - y0) * u
        d.ellipse([x - 1.5, y - 1.5, x + 1.5, y + 1.5], fill=(220, 205, 255, 200))
for (name, st, fr), x, y in zip(ings, xs, ys):
    shot = bubble(shot, x, y, 25, st, f"{A}/app/art/{name}.png", fr)
shot.convert("RGB").save(f"{A}/design/shots/866-recipes/wish-hang-{n}.png")
