"""Rough guides for #578's Map and House screens, built from the real place/research art so the img2img result
keeps them. Usage: housemap_scene_guide.py <art dir> <out dir>   (writes map-guide.png, house-guide.png, 832x1216)"""
import sys
from PIL import Image, ImageDraw
art, out = sys.argv[1], sys.argv[2]
O = (40, 30, 60)
def paste(im, f, cx, by, w):
    p = Image.open(f).convert("RGBA"); p = p.resize((w, int(p.height * w / p.width)))
    im.alpha_composite(p, (cx - w // 2, by - p.height))
# map: a cloud isle at night, three places on it joined by a dotted path, mist at the top for later places
im = Image.new("RGBA", (832, 1216), (38, 30, 80, 255)); d = ImageDraw.Draw(im)
for x, y in [(80, 90), (700, 160), (420, 60), (150, 300), (760, 420)]: d.ellipse((x-4, y-4, x+4, y+4), fill=(250, 240, 200))
d.ellipse((600, 70, 720, 190), fill=(255, 240, 180), outline=O, width=6)
d.ellipse((40, 300, 790, 1150), fill=(240, 240, 255), outline=O, width=8)  # cloud
d.ellipse((70, 280, 760, 1060), fill=(120, 190, 100), outline=O, width=8)  # meadow
d.ellipse((230, 230, 600, 430), fill=(200, 200, 230))  # mist, unexplored
pts = [(250, 940), (420, 860), (590, 760), (430, 650), (250, 560), (400, 420)]
for a, b in zip(pts, pts[1:]):
    for t in range(0, 10):
        x = a[0] + (b[0] - a[0]) * t / 10; y = a[1] + (b[1] - a[1]) * t / 10; d.ellipse((x-9, y-6, x+9, y+6), fill=(235, 220, 180), outline=O, width=2)
paste(im, f"{art}/places/garden.png", 250, 1000, 260)
paste(im, f"{art}/places/barn.png", 600, 820, 240)
paste(im, f"{art}/places/caves.png", 240, 620, 240)
im.convert("RGB").save(f"{out}/map-guide.png")
# house: a cutaway two-storey cottage, study upstairs (desk, tubes), kitchen downstairs (hearth, pot)
im = Image.new("RGBA", (832, 1216), (38, 30, 80, 255)); d = ImageDraw.Draw(im)
d.polygon([(60, 400), (772, 400), (416, 90)], fill=(230, 120, 150), outline=O)
d.rectangle((600, 150, 670, 300), fill=(200, 150, 130), outline=O, width=6)
d.ellipse((376, 230, 456, 310), fill=(255, 230, 160), outline=O, width=6)
d.rectangle((100, 400, 732, 1120), fill=(250, 235, 210), outline=O, width=10)
d.rectangle((125, 420, 707, 740), fill=(200, 180, 235))  # study wall, lilac
d.rectangle((125, 770, 707, 1100), fill=(250, 215, 170))  # kitchen wall, warm
d.rectangle((100, 740, 732, 770), fill=(170, 110, 80), outline=O, width=6)  # floor
paste(im, f"{art}/research/desk.png", 300, 740, 300)
paste(im, f"{art}/research/rack.png", 580, 740, 200)
d.rounded_rectangle((450, 860, 690, 1100), 30, fill=(170, 110, 90), outline=O, width=8)  # hearth
d.ellipse((500, 920, 640, 1060), fill=(255, 170, 70))
paste(im, f"{art}/kitchen/pumpkin-soup.png", 570, 1060, 160)
d.rectangle((150, 960, 400, 1000), fill=(180, 130, 90), outline=O, width=6)  # counter
for x in (180, 260, 340): d.ellipse((x-25, 900, x+25, 960), fill=(240, 200, 120), outline=O, width=4)  # jars
im.convert("RGB").save(f"{out}/house-guide.png")
