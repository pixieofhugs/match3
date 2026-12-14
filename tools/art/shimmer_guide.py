"""2x2 init for batch 13, shimmer animals: Molly's picked hen, cow, hive, sheep (app/art/barn) with a pastel opal tint
on their light areas (outlines kept), a gold star mark and sparkles, matching her SK2 shimmer chick.
Usage: shimmer_guide.py app/art/barn out.png pink|mint"""
import sys, math
from PIL import Image, ImageDraw, ImageChops
B, out, way = sys.argv[1:4]
O = (20, 15, 30)
TINTS = {"pink": ((255, 190, 220), (215, 195, 255)), "mint": ((190, 245, 225), (255, 235, 170))}
c1, c2 = TINTS[way]
def star(d, cx, cy, r, c=(255, 215, 80), w=4):
    pts = [(cx + (r if k % 2 == 0 else r*0.45)*math.cos(-math.pi/2 + k*math.pi/5),
            cy + (r if k % 2 == 0 else r*0.45)*math.sin(-math.pi/2 + k*math.pi/5)) for k in range(10)]
    d.polygon(pts, fill=c, outline=O, width=w)
def sparkle(d, cx, cy, r, c=(255, 225, 120)):
    d.polygon([(cx, cy-r), (cx+r*0.25, cy-r*0.25), (cx+r, cy), (cx+r*0.25, cy+r*0.25), (cx, cy+r), (cx-r*0.25, cy+r*0.25), (cx-r, cy), (cx-r*0.25, cy-r*0.25)], fill=c)
def opal(p):
    im = Image.open(p).convert("RGBA"); w, h = im.size
    grad = Image.linear_gradient("L").resize((w, h)).rotate(45, expand=False)
    tint = Image.composite(Image.new("RGB", (w, h), c2), Image.new("RGB", (w, h), c1), grad)
    rgb = im.convert("RGB"); light = rgb.convert("L").point(lambda v: 0 if v < 120 else min(255, (v-120)*3))
    mixed = Image.blend(rgb, ImageChops.multiply(rgb, tint), 0.85)
    out = Image.composite(mixed, rgb, light); out.putalpha(im.getchannel("A")); return out
canvas = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(canvas)
# star spot on each animal, as a fraction of the cut-out (forehead / chest)
for (name, sx, sy), (qx, qy) in zip((("hen", 0.5, 0.22), ("cow", 0.5, 0.25), ("hive", 0.5, 0.45), ("sheep", 0.5, 0.3)),
                                    ((0, 0), (512, 0), (0, 512), (512, 512))):
    a = opal(f"{B}/{name}.png"); a.thumbnail((470, 470))
    x, y = qx + (512 - a.width)//2, qy + (512 - a.height)//2
    canvas.paste(a, (x, y), a)
    star(d, x + a.width*sx, y + a.height*sy, 22)
    for ox, oy, r in ((40, 60, 18), (450, 90, 14), (60, 300, 12), (460, 260, 16)): sparkle(d, qx+ox, qy+oy, r)
canvas.save(out)
