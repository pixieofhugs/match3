"""2x2 init for batch 4, the "made something" stills for the animator: Molly's picked animals (app/art/barn) with their product.
Hen beside her egg, cow beside a milk pail, bees at the hive door, sheep fluffed up extra big.
Usage: made_guide.py app/art/barn out.png"""
import sys
from PIL import Image, ImageDraw
B, out = sys.argv[1:3]
O = (20, 15, 30)
canvas = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(canvas)
def put(name, box_w, x, y):
    a = Image.open(f"{B}/{name}.png").convert("RGBA"); a.thumbnail((box_w, box_w)); canvas.paste(a, (x, y + box_w - a.height), a); return a
def ell(b, c, w=10): d.ellipse(b, fill=c, outline=O, width=w)
put("hen", 360, 20, 120); put("egg", 150, 340, 330)  # hen + egg
put("cow", 360, 512+10, 130)  # cow + pail
d.polygon([(870, 340), (990, 340), (975, 470), (885, 470)], fill=(190, 200, 215), outline=O, width=10)
ell((870, 320, 990, 360), (255, 255, 255)); d.arc((875, 280, 985, 400), 200, 340, fill=O, width=8)
hive = put("hive", 420, 40, 560)  # bees gathered at the door
for bx, by in ((250, 900), (330, 870), (170, 880)):
    ell((bx-26, by-22, bx+26, by+22), (255, 215, 80), 8); d.line((bx-6, by-20, bx-6, by+20), fill=O, width=10); ell((bx-18, by-45, bx+6, by-20), (230, 240, 255), 4)
sheep = Image.open(f"{B}/sheep.png").convert("RGBA")  # fluffed up: wool puffs out past the body
for ox, oy, r in ((620, 640, 70), (900, 640, 70), (760, 560, 80), (650, 760, 65), (880, 760, 65)): ell((ox-r, oy-r, ox+r, oy+r), (250, 250, 255), 10)
sheep.thumbnail((440, 440)); canvas.paste(sheep, (512+36, 512+50), sheep)
canvas.save(out)
