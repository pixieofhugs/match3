"""Rough 2x2 guide for #578's Main icons: house, map / map on a stand, house with research tower. Usage: housemap_guide.py out.png"""
import sys
from PIL import Image, ImageDraw
W = 1024; im = Image.new("RGB", (W, W), "white"); d = ImageDraw.Draw(im)
O = (40, 30, 60)
def mound(cx, cy): d.ellipse((cx-200, cy-40, cx+200, cy+60), fill=(120, 190, 90), outline=O, width=8)
def house(cx, cy, tower):
    d.rectangle((cx-130, cy-170, cx+130, cy), fill=(250, 235, 210), outline=O, width=8)
    d.polygon([(cx-170, cy-160), (cx+170, cy-160), (cx, cy-300)], fill=(230, 120, 140), outline=O)
    d.rectangle((cx-90, cy-120, cx-30, cy-60), fill=(255, 220, 120), outline=O, width=6)
    d.rounded_rectangle((cx+10, cy-110, cx+70, cy), 20, fill=(170, 110, 80), outline=O, width=6)
    if tower:  # a little round study tower with a pink-lit window
        d.rectangle((cx+90, cy-260, cx+170, cy), fill=(220, 210, 240), outline=O, width=8)
        d.polygon([(cx+75, cy-250), (cx+185, cy-250), (cx+130, cy-350)], fill=(170, 120, 200), outline=O)
        d.ellipse((cx+110, cy-210, cx+150, cy-170), fill=(255, 150, 200), outline=O, width=5)
    else:
        d.rectangle((cx+60, cy-290, cx+100, cy-200), fill=(200, 150, 130), outline=O, width=6)
def scroll_map(cx, cy, stand):
    if stand:
        d.line((cx, cy, cx, cy-150), fill=(150, 100, 70), width=18)
    top = cy-150 if stand else cy-40
    d.polygon([(cx-160, top-170), (cx+160, top-190), (cx+170, top), (cx-150, top+20)], fill=(245, 225, 180), outline=O)
    d.ellipse((cx-185, top-190, cx-135, top+30), fill=(225, 195, 140), outline=O, width=6)
    d.ellipse((cx+140, top-205, cx+190, top+15), fill=(225, 195, 140), outline=O, width=6)
    pts = [(cx-110, top-20), (cx-60, top-80), (cx, top-50), (cx+50, top-120), (cx+110, top-130)]
    for a, b in zip(pts, pts[1:]): d.line((a, b), fill=(200, 80, 90), width=6)
    d.ellipse((cx-130, top-50, cx-90, top-10), fill=(110, 200, 90), outline=O, width=4)
    d.polygon([(cx+20, top-60), (cx+40, top-100), (cx+60, top-60)], fill=(190, 140, 255), outline=O)
    d.rectangle((cx+90, top-160, cx+130, top-120), fill=(220, 90, 90), outline=O, width=4)
for (cx, cy), f in zip([(256, 380), (768, 380), (256, 880), (768, 880)],
                       [lambda x, y: house(x, y, False), lambda x, y: scroll_map(x, y, False),
                        lambda x, y: scroll_map(x, y, True), lambda x, y: house(x, y, True)]):
    mound(cx, cy); f(cx, cy)
im.save(sys.argv[1])
