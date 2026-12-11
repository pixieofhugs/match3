"""Rough layout guides for the way home: four cloud isles (2x2) and the castle on its cloud bank. Usage: sky_guide.py outdir"""
import sys
from PIL import Image, ImageDraw
O = (40, 30, 60)
def puff(d, cx, cy, s, fill):
    for dx, dy, r in [(-0.55, 0.1, 0.42), (0, -0.15, 0.55), (0.55, 0.1, 0.42), (-0.25, 0.25, 0.4), (0.3, 0.25, 0.4)]:
        d.ellipse((cx+(dx-r)*s, cy+(dy-r)*s, cx+(dx+r)*s, cy+(dy+r)*s), fill=fill, outline=O, width=8)
    for dx, dy, r in [(-0.55, 0.1, 0.38), (0, -0.15, 0.51), (0.55, 0.1, 0.38), (-0.25, 0.25, 0.36), (0.3, 0.25, 0.36)]:
        d.ellipse((cx+(dx-r)*s, cy+(dy-r)*s, cx+(dx+r)*s, cy+(dy+r)*s), fill=fill)
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)
for i, (cx, cy) in enumerate([(256, 280), (768, 280), (256, 790), (768, 790)]):
    puff(d, cx, cy + 40, 190, (245, 240, 255))
    # each isle's little detail: a star lantern, a tuft of flowers, a sleeping crescent, a tiny sign post
    if i == 0: d.line((cx+40, cy-30, cx+40, cy-120), fill=O, width=8); d.ellipse((cx+18, cy-160, cx+62, cy-116), fill=(255, 220, 120), outline=O, width=6)
    if i == 1: [d.ellipse((cx+x-22, cy-70, cx+x+22, cy-26), fill=(255, 170, 200), outline=O, width=5) for x in (-40, 0, 40)]
    if i == 2: d.pieslice((cx-45, cy-150, cx+45, cy-60), 60, 300, fill=(255, 240, 170), outline=O, width=6)
    if i == 3: d.rectangle((cx-8, cy-120, cx+8, cy-30), fill=(200, 150, 120), outline=O, width=5); d.rectangle((cx-50, cy-130, cx+50, cy-92), fill=(240, 210, 170), outline=O, width=5)
im.save(f"{sys.argv[1]}/isle-guide.png")
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)
puff(d, 512, 760, 430, (245, 240, 255))
for cx, w, top in [(410, 100, 440), (614, 100, 440), (512, 140, 320)]:
    d.rectangle((cx-w//2, top, cx+w//2, 700), fill=(235, 225, 255), outline=O, width=8)
    d.polygon([(cx-w//2-20, top), (cx+w//2+20, top), (cx, top-120)], fill=(230, 150, 200), outline=O)
    d.rectangle((cx-18, top+70, cx+18, top+120), fill=(255, 220, 120), outline=O, width=5)
d.rounded_rectangle((477, 600, 547, 700), 50, fill=(170, 120, 200), outline=O, width=6)
d.line((512, 200, 512, 140), fill=O, width=6); d.polygon([(512, 140), (570, 155), (512, 170)], fill=(240, 120, 160), outline=O)
im.save(f"{sys.argv[1]}/castle-guide.png")
