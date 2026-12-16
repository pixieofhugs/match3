"""Improvised-dish vessels: house bowl anchor top left (unmasked); fruit cup, veggie soup, mushroom skewer
in the other quarters (masked). Each leaves its top open for the player's real ingredients and shares the
improvised family's steam curl ending in a heart. Usage: improv_guide.py <dir with pumpkin-soup.png> init mask"""
import math, sys
from PIL import Image, ImageDraw
K, init_out, mask_out = sys.argv[1:4]
O = (20, 15, 30)
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)
mask = Image.new("L", (1024, 1024), 0); m = ImageDraw.Draw(mask)
bowl = Image.open(f"{K}/pumpkin-soup.png").convert("RGBA")
bowl = bowl.resize((400, round(bowl.height * 400 / bowl.width)))
im.paste(bowl, (56, 480 - bowl.height), bowl)

def heart(cx, cy, s, c=(255, 190, 215)):
    pts = [(cx + s * math.sin(t) ** 3, cy - s * (13 * math.cos(t) - 5 * math.cos(2 * t) - 2 * math.cos(3 * t) - math.cos(4 * t)) / 16)
           for t in [i * 2 * math.pi / 120 for i in range(120)]]
    d.polygon(pts, fill=c, outline=O, width=7)

def curl(x0, y0, h):
    pts = [(x0 + 32 * math.sin(i / 59 * 5.5) * (1 - i / 59 * 0.4), y0 - i / 59 * h) for i in range(60)]
    d.line(pts, fill=O, width=20, joint="curve"); d.line(pts, fill=(245, 240, 255), width=10, joint="curve")
    heart(pts[-1][0], pts[-1][1] - 26, 32)

# top right: fruit cup: a footed glass cup, a pillow of cream on top, a mint leaf
qx, qy = 512, 0
cx = qx + 256
d.polygon([(cx - 150, 210), (cx + 150, 210), (cx + 110, 380), (cx - 110, 380)], fill=(225, 240, 255), outline=O, width=12)
d.rectangle((cx - 16, 380, cx + 16, 430), fill=(225, 240, 255), outline=O, width=10)
d.ellipse((cx - 80, 420, cx + 80, 460), fill=(225, 240, 255), outline=O, width=10)
d.polygon([(cx - 140, 250), (cx + 140, 250), (cx + 112, 370), (cx - 112, 370)], fill=(255, 220, 230))  # pink yogurt through the glass
d.polygon([(cx - 150, 210), (cx + 150, 210), (cx + 110, 380), (cx - 110, 380)], outline=O, width=12)
d.ellipse((cx - 160, 180, cx + 160, 240), fill=(240, 245, 255), outline=O, width=10)
for ox, oy, r in ((-80, 190, 50), (0, 175, 60), (85, 190, 48)):
    d.chord((cx + ox - r, oy - r, cx + ox + r, oy + r), 180, 360, fill=(255, 252, 245), outline=O, width=8)  # cream
heart(cx + 120, 95, 34); heart(cx + 165, 60, 20)  # cold: a floating heart, no steam
m.rectangle((qx + 8, qy + 8, qx + 504, qy + 504), fill=255)

# bottom left: veggie soup: the house bowl, green broth, steam
qx, qy = 0, 512
x, y = qx + 56, qy + 480 - bowl.height
im.paste(bowl, (x, y), bowl)
rim = y + round(bowl.height * 0.18)
cx = qx + 256
d.ellipse((cx - 160, rim - 22, cx + 160, rim + 26), fill=(150, 200, 110), outline=O, width=6)
for ox in (-90, 20, 100): d.ellipse((cx + ox - 10, rim - 2, cx + ox + 10, rim + 12), fill=(250, 245, 200))  # little oil dots
curl(cx - 40, rim - 40, 110)
m.rectangle((qx + 8, qy + 8, qx + 504, y + round(bowl.height * 0.32)), fill=255)

# bottom right: mushroom skewer: a bare wooden skewer laid across a leaf plate, a drizzle
qx, qy = 512, 512
cx, cy = qx + 250, qy + 370
d.ellipse((cx - 200, cy - 60, cx + 200, cy + 60), fill=(150, 200, 120), outline=O, width=12)          # leaf plate
d.line((cx - 170, cy, cx + 170, cy), fill=(110, 160, 90), width=6)
d.line((cx - 190, cy - 20, cx + 200, cy - 70), fill=O, width=24)
d.line((cx - 190, cy - 20, cx + 200, cy - 70), fill=(225, 185, 125), width=14)                          # skewer
for k in range(5): d.ellipse((cx - 120 + k * 60, cy + 10 - k * 6, cx - 100 + k * 60, cy + 26 - k * 6), fill=(200, 120, 60))  # drizzle
curl(cx - 20, cy - 80, 120)
m.rectangle((qx + 8, qy + 8, qx + 504, qy + 504), fill=255)

im.save(init_out); mask.save(mask_out)
