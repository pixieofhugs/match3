"""Confounding Concoction guide: 2x2, the house bowl top left as the style anchor (unmasked), three
open vessels holding a swirly two-tone brew that hasn't quite mixed, bubbles, and steam that curls
into a question-mark loop ending in a heart. No lids anywhere: the player's real ingredients get
layered on the brew's surface. Usage: conc_guide.py <dir with pumpkin-soup.png> init.png mask.png"""
import math, sys
from PIL import Image, ImageDraw
K, init_out, mask_out = sys.argv[1:4]
O = (20, 15, 30)
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)
mask = Image.new("L", (1024, 1024), 0); m = ImageDraw.Draw(mask)
bowl = Image.open(f"{K}/pumpkin-soup.png").convert("RGBA")
bowl = bowl.resize((400, round(bowl.height * 400 / bowl.width)))
im.paste(bowl, (56, 480 - bowl.height), bowl)          # anchor, unmasked

def heart(cx, cy, s, c=(255, 190, 215)):
    pts = [(cx + s * math.sin(t) ** 3, cy - s * (13 * math.cos(t) - 5 * math.cos(2 * t) - 2 * math.cos(3 * t) - math.cos(4 * t)) / 16)
           for t in [i * 2 * math.pi / 120 for i in range(120)]]
    d.polygon(pts, fill=c, outline=O, width=7)

def curl(x0, y0, h):
    """Steam rising in a question-mark curl from (x0, y0) up h px, a heart at the top."""
    pts = []
    for i in range(60):
        t = i / 59
        pts.append((x0 + 38 * math.sin(t * 5.5) * (1 - t * 0.4), y0 - t * h))
    d.line(pts, fill=O, width=22, joint="curve"); d.line(pts, fill=(245, 240, 255), width=12, joint="curve")
    heart(pts[-1][0], pts[-1][1] - 30, 38)

def brew(cx, cy, w, rim):
    """Open mouth: rim ellipse, then a brew of two colours swirled but not mixed, plus bubbles."""
    d.ellipse((cx - w, cy - 44, cx + w, cy + 34), fill=rim, outline=O, width=10)
    d.ellipse((cx - w + 22, cy - 32, cx + w - 22, cy + 24), fill=(200, 160, 240), outline=O, width=6)   # lavender
    for k, c in enumerate(((255, 190, 130), (160, 230, 200), (255, 190, 130))):                        # swirl arms that haven't mixed
        f = 0.85 - k * 0.22
        d.arc((cx - w * f, cy - 30 * f - 4, cx + w * f, cy + 22 * f), k * 130, k * 130 + 200, fill=c, width=18)
    d.ellipse((cx - 34, cy - 14, cx + 34, cy + 8), fill=(160, 230, 200), outline=O, width=5)            # a mint eddy in the middle
    for bx, by, r in ((-w * 0.55, -40, 16), (w * 0.35, -46, 12), (w * 0.1, -70, 9), (-w * 0.2, -60, 7)):
        d.ellipse((cx + bx - r, cy + by - r, cx + bx + r, cy + by + r), fill=(250, 245, 255), outline=O, width=5)

# top right: a round little cauldron on three stubby feet
qx, qy = 512, 0
cx, cy = qx + 256, qy + 330
d.ellipse((cx - 185, cy - 60, cx + 185, cy + 170), fill=(120, 110, 170), outline=O, width=12)
for fx in (-110, 0, 110): d.rounded_rectangle((cx + fx - 22, cy + 150, cx + fx + 22, cy + 195), 14, fill=(120, 110, 170), outline=O, width=9)
brew(cx, cy - 40, 175, (150, 140, 200))
curl(cx - 20, cy - 95, 120)
m.rectangle((qx + 8, qy + 8, qx + 504, qy + 504), fill=255)

# bottom left: the house bowl with the brew in it and a wooden spoon leaning out
qx, qy = 0, 512
x, y = qx + 56, qy + 480 - bowl.height
im.paste(bowl, (x, y), bowl)
rim = y + round(bowl.height * 0.18)
cx = qx + 256
brew(cx, rim + 4, 186, (245, 238, 225))
d.line((cx + 70, rim - 20, cx + 190, rim - 210), fill=O, width=30)
d.line((cx + 70, rim - 20, cx + 190, rim - 210), fill=(225, 180, 120), width=18)
d.ellipse((cx + 165, rim - 265, cx + 225, rim - 195), fill=(225, 180, 120), outline=O, width=8)
curl(cx - 60, rim - 55, 130)
m.rectangle((qx + 8, qy + 8, qx + 504, y + round(bowl.height * 0.32)), fill=255)

# bottom right: a round glass flask-mug, the brew showing through the glass in layers
qx, qy = 512, 512
cx, cy = qx + 240, qy + 335
d.ellipse((cx - 160, cy - 110, cx + 160, cy + 160), fill=(230, 240, 255), outline=O, width=12)
d.chord((cx - 150, cy - 40, cx + 150, cy + 150), 0, 180, fill=(200, 160, 240))
d.chord((cx - 140, cy + 20, cx + 140, cy + 148), 0, 180, fill=(255, 190, 130))
d.ellipse((cx - 160, cy - 110, cx + 160, cy + 160), outline=O, width=12)
d.arc((cx + 120, cy - 40, cx + 220, cy + 90), 270, 90, fill=O, width=16)                               # handle
brew(cx, cy - 105, 110, (210, 225, 250))
curl(cx, cy - 160, 95)
m.rectangle((qx + 8, qy + 8, qx + 504, qy + 504), fill=255)

im.save(init_out); mask.save(mask_out)
