# Mock: Bumbleina's dish wish on Main. Cloud holds the dish; ingredient bubbles hang under it, one per ingredient,
# each showing its state: in the pantry (bright), growing (dim with a mint arc), not planted (ghost, dotted).
import sys, math
from PIL import Image, ImageDraw, ImageFilter, ImageEnhance
A = sys.argv[1]  # repo root
shot = Image.open(f"{A}/design/shots/866-recipes/clean-main.png").convert("RGBA")
W, H = shot.size

def art(p, h):
    im = Image.open(p).convert("RGBA"); bb = im.getbbox(); im = im.crop(bb)
    return im.resize((max(1, round(im.width * h / im.height)), h), Image.LANCZOS)

def glow(base, cx, cy, r, col, a):
    g = Image.new("RGBA", base.size, (0, 0, 0, 0)); d = ImageDraw.Draw(g)
    d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=col + (a,))
    return Image.alpha_composite(base, g.filter(ImageFilter.GaussianBlur(r * 0.45)))

def cloud(base, cx, cy, w, h):
    # a puffy cloud from overlapping circles, soft lavender edge
    m = Image.new("L", base.size, 0); d = ImageDraw.Draw(m)
    for (dx, dy, r) in [(-0.32, 0.1, 0.30), (0.0, -0.12, 0.38), (0.3, 0.05, 0.32), (-0.05, 0.18, 0.3), (0.42, 0.2, 0.22), (-0.45, 0.22, 0.2)]:
        x, y, rr = cx + dx * w, cy + dy * h * 1.4, r * h * 1.25
        d.ellipse([x - rr, y - rr, x + rr, y + rr], fill=255)
    m = m.filter(ImageFilter.GaussianBlur(2))
    edge = Image.new("RGBA", base.size, (200, 175, 255, 0)); edge.putalpha(m.filter(ImageFilter.GaussianBlur(9)).point(lambda v: int(v * 0.8)))
    base = Image.alpha_composite(base, edge)
    fill = Image.new("RGBA", base.size, (252, 247, 255, 0)); fill.putalpha(m)
    return Image.alpha_composite(base, fill)

def bubble(base, cx, cy, r, state, ing, frac=0.0):
    base = glow(base, cx, cy, r * 1.5, (210, 190, 255), 90 if state != "ghost" else 40)
    ov = Image.new("RGBA", base.size, (0, 0, 0, 0)); d = ImageDraw.Draw(ov)
    if state == "ghost":
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(60, 45, 110, 170))
        n = 28
        for i in range(n):
            if i % 2: continue
            a0, a1 = 360 * i / n, 360 * (i + 1) / n
            d.arc([cx - r, cy - r, cx + r, cy + r], a0, a1, fill=(230, 220, 255, 200), width=2)
    else:
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(252, 247, 255, 255), outline=(205, 185, 250, 255), width=2)
    base = Image.alpha_composite(base, ov)
    im = art(ing, int(r * 1.55))
    if state == "ghost":
        # just its silhouette, faint
        sil = Image.new("RGBA", im.size, (235, 225, 255, 0)); sil.putalpha(im.getchannel("A").point(lambda v: int(v * 0.35)))
        im = sil
    elif state == "growing":
        im = ImageEnhance.Color(im).enhance(0.35); a = im.getchannel("A").point(lambda v: int(v * 0.7)); im.putalpha(a)
    base.alpha_composite(im, (int(cx - im.width / 2), int(cy - im.height / 2 + 2)))
    d = ImageDraw.Draw(base)
    if state == "growing":
        d.arc([cx - r - 5, cy - r - 5, cx + r + 5, cy + r + 5], -90, -90 + 360 * frac, fill=(120, 230, 170, 255), width=4)
    if state == "have":
        # a tiny gold star on its rim: in the pantry
        sx, sy, s = cx + r * 0.72, cy - r * 0.72, 9
        pts = [(sx + (s if i % 2 == 0 else s * 0.4) * math.cos(math.pi / 4 * i - math.pi / 2), sy + (s if i % 2 == 0 else s * 0.4) * math.sin(math.pi / 4 * i - math.pi / 2)) for i in range(8)]
        d.polygon(pts, fill=(255, 214, 110, 255))
    return base

# erase today's empty cloud with the plate colour around it
shot = cloud(shot, 468, 400, 200, 100)
dish = art(f"{A}/app/art/kitchen/kale-salad.png", 78)
shot.alpha_composite(dish, (468 - dish.width // 2, 404 - dish.height // 2))
# the thought dots from her face to the cloud
d = ImageDraw.Draw(shot)
for (x, y, r) in [(332, 392, 5), (352, 380, 7)]:
    d.ellipse([x - r, y - r, x + r, y + r], fill=(252, 247, 255, 255))
# a dotted thread from the cloud down to each ingredient
ings = [("kale", "have", 0), ("edamame", "growing", 0.6), ("bok_choy", "ghost", 0)]
xs = [405, 472, 539]
for (name, st, fr), x in zip(ings, xs):
    for t in range(0, 6):
        y = 458 + t * 6
        d.ellipse([x - 1.5, y - 1.5, x + 1.5, y + 1.5], fill=(220, 205, 255, 200))
for (name, st, fr), x in zip(ings, xs):
    shot = bubble(shot, x, 525, 28, st, f"{A}/app/art/plants/{name}-bloom.png", fr)
shot.convert("RGB").save(f"{A}/design/shots/866-recipes/wish-main.png")
