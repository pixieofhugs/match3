"""Rough 2x2 layout guide for the four Barn animals: hen, cow / bee hive, cloud-sheep. Usage: animal_guide.py out.png"""
import sys
from PIL import Image, ImageDraw
W = 1024; im = Image.new("RGB", (W, W), "white"); d = ImageDraw.Draw(im)
O = (20, 15, 30)
def mound(cx, cy): d.ellipse((cx-210, cy-35, cx+210, cy+45), fill=(120, 185, 90), outline=O, width=12)
for m in ((256, 490), (768, 470), (256, 910), (768, 970)): mound(*m)
def eyes(cx, cy, gap=34): [d.ellipse((x-9, cy-12, x+9, cy+12), fill=O) for x in (cx-gap, cx+gap)]
def blush(cx, cy, gap=60): [d.ellipse((x-18, cy-8, x+18, cy+8), fill=(250, 170, 180)) for x in (cx-gap, cx+gap)]
cx, cy = 256, 280  # hen: round white body, red comb, yellow beak, little wing
d.ellipse((cx-150, cy-110, cx+150, cy+170), fill=(255, 250, 240), outline=O, width=14)
for i in range(3): d.ellipse((cx-45+i*30, cy-150, cx-5+i*30, cy-95), fill=(235, 80, 90), outline=O, width=5)
d.polygon([(cx-18, cy+20), (cx+18, cy+20), (cx, cy+50)], fill=(250, 190, 70), outline=O)
d.ellipse((cx+60, cy+40, cx+150, cy+120), fill=(240, 232, 220), outline=O, width=10)
eyes(cx, cy-10); blush(cx, cy+25, 75)
for x in (cx-40, cx+40): d.line((x, cy+165, x, cy+210), fill=(250, 170, 60), width=10)
cx, cy = 768, 290  # cow: round white body with spots, pink snout, tiny horns, ears
d.ellipse((cx-170, cy-130, cx+170, cy+170), fill=(252, 250, 245), outline=O, width=14)
d.ellipse((cx-150, cy-60, cx-70, cy+20), fill=(70, 60, 70)); d.ellipse((cx+80, cy+60, cx+150, cy+130), fill=(70, 60, 70))
for s in (-1, 1):
    d.polygon([(cx+s*60, cy-120), (cx+s*80, cy-175), (cx+s*100, cy-115)], fill=(250, 225, 150), outline=O)
    d.ellipse((cx+s*190-40, cy-90, cx+s*190+40, cy-50), fill=(250, 200, 200), outline=O, width=10)
d.ellipse((cx-70, cy+30, cx+70, cy+110), fill=(250, 190, 200), outline=O, width=10)
eyes(cx, cy-20, 50); blush(cx, cy+15, 95)
cx, cy = 256, 790  # bee hive: golden dome skep with a door, two round bees
for k in range(4): d.rounded_rectangle((cx-150+k*20, cy+60-k*55, cx+150-k*20, cy+120-k*55), 30, fill=(245, 175, 60), outline=O, width=12)
d.ellipse((cx-60, cy-200, cx+60, cy-120), fill=(245, 175, 60), outline=O, width=12)
d.pieslice((cx-35, cy+50, cx+35, cy+120), 180, 360, fill=(90, 60, 40))
for bx, by in ((cx+150, cy-180), (cx-160, cy-110)):
    d.ellipse((bx-25, by-45, bx+15, by-10), fill=(230, 240, 255), outline=O, width=4)
    d.ellipse((bx-40, by-25, bx+40, by+30), fill=(255, 215, 80), outline=O, width=10)
    d.line((bx-5, by-24, bx-5, by+29), fill=O, width=14); d.line((bx+18, by-18, bx+18, by+24), fill=O, width=14)
cx, cy = 768, 800  # cloud-sheep: puffy cloud body, small dark face, tiny legs
for ox, oy, r in ((-110, 0, 80), (110, 0, 80), (0, -70, 95), (-60, -50, 80), (60, -50, 80), (-50, 50, 80), (50, 50, 80)):
    d.ellipse((cx+ox-r, cy+oy-r, cx+ox+r, cy+oy+r), fill=(250, 250, 255), outline=O, width=12)
for ox, oy, r in ((-110, 0, 72), (110, 0, 72), (0, -70, 87), (-60, -50, 72), (60, -50, 72), (-50, 50, 72), (50, 50, 72), (0, 0, 90)):
    d.ellipse((cx+ox-r, cy+oy-r, cx+ox+r, cy+oy+r), fill=(250, 250, 255))
d.ellipse((cx-60, cy-30, cx+60, cy+70), fill=(110, 100, 120), outline=O, width=10)
eyes(cx, cy+15, 25); blush(cx, cy+45, 40)
for x in (cx-70, cx-25, cx+25, cx+70): d.line((x, cy+120, x, cy+170), fill=(110, 100, 120), width=14)
im.save(sys.argv[1])
