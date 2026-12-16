"""#597 take B v2: the sky keeps time. One gold four-point sparkle per 5 focused minutes; a pink dawn rising from
the bottom with play (full height at 2 h). Usage: mockb.py main.png outdir"""
import math, random, sys
from PIL import Image, ImageDraw, ImageFilter
src, out = sys.argv[1:3]
S = 2
base = Image.open(src).convert("RGB"); W, H = base.size
GOLD, GOLD_HI = (255, 205, 100), (255, 244, 205)

def keep_clear(x, y):
    """Sky spots only: not on Bumbleina, the path's clouds, the castle, the journal or the lockets."""
    boxes = [(150, 230, 400, 560), (380, 380, 560, 460), (430, 500, 530, 650), (40, 60, 160, 640),
             (60, 20, 230, 90), (420, 20, 540, 190), (60, 640, 560, 1010)]
    return not any(a - 14 <= x <= c + 14 and b - 14 <= y <= d + 14 for a, b, c, d in boxes)

random.seed(21)
SPOTS = []
while len(SPOTS) < 40:
    x, y = random.randint(16, W - 16), random.randint(16, 1040)
    if keep_clear(x, y) and all((x - a) ** 2 + (y - b) ** 2 > 40 ** 2 for a, b, _ in SPOTS):
        SPOTS.append((x, y, random.choice((2.5, 3, 3.5, 4))))

def sparkle(d, x, y, r):
    """A soft little star, just warmer and a touch bigger than the sky's own dots."""
    x, y, r = x * S, y * S, r * S
    d.ellipse((x - r, y - r, x + r, y + r), fill=(255, 236, 200, 225)); return
    pts = []
    for i in range(8):
        a = i * math.pi / 4 - math.pi / 2
        rr = r if i % 2 == 0 else r * 0.28
        pts.append((x + rr * math.cos(a), y + rr * math.sin(a)))
    d.polygon(pts, fill=GOLD + (255,))
    d.ellipse((x - r * 0.18, y - r * 0.18, x + r * 0.18, y + r * 0.18), fill=GOLD_HI + (255,))

def frame(focused, played, stars=True):
    im = base.resize((W * S, H * S), Image.LANCZOS).convert("RGBA")
    strip = (H - 1028) * S                                                  # strip gone: mirror the sky above it down
    im.paste(im.crop((0, 1004 * S, W * S, 1012 * S)).resize((W * S, strip), Image.BICUBIC), (0, 1028 * S))
    im.paste(im.crop((0, 1004 * S, W * S, 1012 * S)).resize((W * S, 16 * S), Image.BICUBIC), (0, 1012 * S))
    dawn = Image.new("RGBA", im.size, (0, 0, 0, 0)); dd = ImageDraw.Draw(dawn)
    h = int(min(played, 120) / 120 * 620 * S)
    for i in range(h):
        t = i / max(h, 1)
        lo, hi = (255, 175, 140), (235, 135, 200)                           # peach at the horizon, easing into pink
        e = t * t * (3 - 2 * t)
        c = tuple(round(a + (b - a) * e) for a, b in zip(lo, hi))
        dd.line((0, H * S - i, W * S, H * S - i), fill=c + (round(150 * (1 - e) ** 1.6),))
    dawn = dawn.filter(ImageFilter.GaussianBlur(6 * S))
    im = Image.alpha_composite(im, dawn)
    lay = Image.new("RGBA", im.size, (0, 0, 0, 0)); d = ImageDraw.Draw(lay)
    for x, y, r in SPOTS[: focused // 5 if stars else 0]: sparkle(d, x, y, r)
    im = Image.alpha_composite(im, lay.filter(ImageFilter.GaussianBlur(3 * S)))
    im = Image.alpha_composite(im, lay)
    return im.resize((W, H), Image.LANCZOS).convert("RGB")

for f, p in ((0, 0), (50, 34), (150, 120)):
    frame(f, p).save(f"{out}/b3-soft-{f}-{p}.png")
    frame(f, p, False).save(f"{out}/b3-none-{f}-{p}.png")
