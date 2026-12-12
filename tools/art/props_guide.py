"""Batches 9-11, props, as three 2x2 guides (1024x1024). Assumption: drawn at the same scale as the dishes, because the
screens' layouts (which set prop sizes) aren't settled yet; rescale once the UI pass gives sizes.
kitchen: pot resting (lid on) / pot bubbling (lid off, steam) / stove with 3 burners / apron on a hook
barn:    stall (half door) / lantern unlit / lantern lit / basket empty (some + full are on the basket sheet)
basket:  basket empty / some eggs / full of eggs / caves charm bench
caves:   moon forge (small furnace with a crescent window) / moon forge lit / charm bench / charm bench with charms
Usage: props_guide.py out_prefix"""
import sys
from PIL import Image, ImageDraw
pre = sys.argv[1]
O = (20, 15, 30)
def new(): im = Image.new("RGB", (1024, 1024), "white"); return im, ImageDraw.Draw(im)
def ell(d, cx, cy, rx, ry, c, w=12): d.ellipse((cx-rx, cy-ry, cx+rx, cy+ry), fill=c, outline=O, width=w)
def rect(d, b, c, w=12, r=20): d.rounded_rectangle(b, r, fill=c, outline=O, width=w)

def pot(d, cx, cy, lid):
    rect(d, (cx-150, cy-60, cx+150, cy+130), (70, 70, 85), r=40)
    for s in (-1, 1): rect(d, (cx+s*150-(30 if s > 0 else 0)+(0 if s > 0 else -30), cy-30, cx+s*150+(30 if s > 0 else 0)+(0 if s < 0 else 0), cy+10), (70, 70, 85), r=10)
    if lid: ell(d, cx, cy-70, 160, 35, (95, 95, 110)); ell(d, cx, cy-110, 25, 15, (95, 95, 110), 8)
    else:
        ell(d, cx, cy-60, 150, 32, (245, 170, 70))
        for x, y, r in ((-60, -70, 16), (20, -75, 12), (70, -62, 14)): ell(d, cx+x, cy+y, r, r, (255, 210, 130), 6)
        for x in (-50, 10, 70): d.arc((cx+x-20, cy-200, cx+x+20, cy-100), 100, 260, fill=(200, 210, 230), width=10)
im, d = new()
pot(d, 256, 280, True); pot(d, 768, 280, False)
rect(d, (60, 640, 452, 960), (90, 85, 100))  # stove, seen from the front-top
for x in (150, 256, 362): ell(d, x, 700, 45, 22, (60, 55, 65), 8); ell(d, x, 700, 25, 12, (240, 110, 60), 0)
rect(d, (100, 780, 412, 930), (120, 115, 130), r=12)
d.ellipse((740, 590, 790, 640), fill=(160, 120, 80), outline=O, width=8)  # hook
d.polygon([(700, 640), (830, 640), (900, 960), (630, 960)], fill=(250, 190, 200), outline=O, width=12)  # apron
d.line((715, 640, 765, 610), fill=O, width=8); d.line((815, 640, 765, 610), fill=O, width=8)
rect(d, (700, 780, 830, 850), (255, 225, 230), w=8, r=10)
im.save(f"{pre}-kitchen.png")

im, d = new()
rect(d, (40, 80, 470, 470), (200, 140, 90), r=10)  # stall: plank wall + half door
for x in range(80, 470, 60): d.line((x, 90, x, 460), fill=(160, 105, 65), width=8)
rect(d, (140, 260, 370, 470), (215, 160, 105), r=6); d.line((140, 260, 370, 470), fill=O, width=10); d.line((370, 260, 140, 470), fill=O, width=10)
for qx, lit in ((512, False), (0, True)):  # lanterns: unlit top right, lit bottom left
    cx, cy = qx + 256, (240 if qx else 752)
    d.arc((cx-60, cy-220, cx+60, cy-100), 180, 360, fill=O, width=10)
    rect(d, (cx-90, cy-160, cx+90, cy-120), (120, 90, 70), r=10)
    rect(d, (cx-80, cy-120, cx+80, cy+120), (255, 210, 110) if lit else (210, 225, 235), r=30)
    rect(d, (cx-90, cy+110, cx+90, cy+150), (120, 90, 70), r=10)
    if lit: ell(d, cx, cy, 30, 45, (255, 140, 50), 6)
    else: d.line((cx, cy+40, cx, cy-10), fill=O, width=8)
cx, cy = 768, 760; d.chord((cx-180, cy-120, cx+180, cy+200), 0, 180, fill=(215, 160, 95), outline=O, width=12)  # empty basket
ell(d, cx, cy+40, 180, 40, (180, 125, 70)); d.arc((cx-150, cy-150, cx+150, cy+120), 200, 340, fill=(160, 110, 60), width=18)
im.save(f"{pre}-barn.png")

im, d = new()
for i, n in enumerate((0, 3, 8)):  # baskets: empty, some, full
    qx, qy = (i % 2)*512, (i // 2)*512; cx, cy = qx+256, qy+300
    d.arc((cx-150, cy-200, cx+150, cy+80), 200, 340, fill=(160, 110, 60), width=18)
    for k in range(n): ell(d, cx-110+(k % 4)*70, cy+20-(k // 4)*45, 32, 42, (255, 245, 230), 8)
    d.chord((cx-180, cy-60, cx+180, cy+200), 0, 180, fill=(215, 160, 95), outline=O, width=12)
    ell(d, cx, cy+70, 180, 30, (230, 180, 110), 10)
# charm bench, bottom right: little wooden workbench with crystals and a charm
rect(d, (560, 700, 990, 760), (190, 130, 85), r=10)
for x in (590, 950): rect(d, (x-20, 760, x+20, 960), (170, 115, 75), r=6)
for x, c in ((640, (200, 170, 250)), (720, (150, 220, 240))): d.polygon([(x, 700), (x-25, 650), (x, 600), (x+25, 650)], fill=c, outline=O, width=6)
ell(d, 860, 670, 40, 30, (255, 215, 90), 8)
im.save(f"{pre}-basket.png")

im, d = new()
for qx, lit in ((0, False), (512, True)):  # moon forge: stone furnace with a crescent window, anvil beside
    cx, cy = qx + 256, 300
    d.chord((cx-170, cy-200, cx+170, cy+250), 180, 360, fill=(110, 105, 140), outline=O, width=12)
    rect(d, (cx-170, cy, cx+170, cy+180), (110, 105, 140), r=10)
    ell(d, cx, cy-20, 70, 70, (60, 40, 90) if not lit else (210, 180, 255))
    ell(d, cx+30, cy-35, 55, 55, (110, 105, 140), 0)  # bite out of the circle: a crescent
    rect(d, (cx+110, cy+120, cx+230, cy+170), (80, 80, 95), r=8)
im.paste(Image.open(f"{pre}-basket.png").crop((512, 512, 1024, 1024)), (0, 512))
d = ImageDraw.Draw(im)
rect(d, (560, 700, 990, 760), (190, 130, 85), r=10)  # charm bench with finished charms on it
for x in (590, 950): rect(d, (x-20, 760, x+20, 960), (170, 115, 75), r=6)
for x, c in ((630, (255, 215, 90)), (730, (200, 170, 250)), (830, (150, 220, 240)), (920, (250, 180, 200))): ell(d, x, 670, 32, 26, c, 8)
im.save(f"{pre}-caves.png")
