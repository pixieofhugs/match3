"""Rough 2x2 layout guide for the four place icons: garden, kitchen / caves, barn. Usage: place_guide.py out.png"""
import sys
from PIL import Image, ImageDraw
W = 1024; im = Image.new("RGB", (W, W), "white"); d = ImageDraw.Draw(im)
O = (40, 30, 60)
def mound(cx, cy): d.ellipse((cx-200, cy-40, cx+200, cy+60), fill=(120, 190, 90), outline=O, width=8)
cx, cy = 256, 380; mound(cx, cy)  # garden: soil bed, sprouts, lantern
d.rounded_rectangle((cx-150, cy-70, cx+150, cy+10), 30, fill=(150, 95, 60), outline=O, width=8)
for i in range(4):
    x = cx-105+i*70; d.line((x, cy-60, x, cy-120), fill=(60, 140, 60), width=10)
    d.ellipse((x-35, cy-160, x, cy-120), fill=(110, 200, 90), outline=O, width=5); d.ellipse((x, cy-170, x+35, cy-130), fill=(110, 200, 90), outline=O, width=5)
d.line((cx+170, cy-10, cx+170, cy-210), fill=O, width=10); d.ellipse((cx+145, cy-260, cx+195, cy-200), fill=(255, 220, 120), outline=O, width=6)
cx, cy = 768, 380; mound(cx, cy)  # kitchen: cottage
d.rectangle((cx-130, cy-170, cx+130, cy), fill=(250, 235, 210), outline=O, width=8)
d.polygon([(cx-170, cy-160), (cx+170, cy-160), (cx, cy-300)], fill=(230, 120, 140), outline=O)
d.rectangle((cx+60, cy-290, cx+100, cy-200), fill=(200, 150, 130), outline=O, width=6)
d.rectangle((cx-90, cy-120, cx-20, cy-60), fill=(255, 220, 120), outline=O, width=6); d.rounded_rectangle((cx+20, cy-120, cx+90, cy), 20, fill=(170, 110, 80), outline=O, width=6)
cx, cy = 256, 880; mound(cx, cy)  # cave: rock mound, dark arch, crystal
d.pieslice((cx-180, cy-250, cx+180, cy+110), 180, 360, fill=(150, 140, 170), outline=O, width=8)
d.pieslice((cx-70, cy-140, cx+70, cy+60), 180, 360, fill=(40, 30, 70))
d.polygon([(cx+110, cy-20), (cx+130, cy-110), (cx+150, cy-20)], fill=(190, 140, 255), outline=O)
cx, cy = 768, 880; mound(cx, cy)  # barn
d.rectangle((cx-140, cy-180, cx+140, cy), fill=(220, 90, 90), outline=O, width=8)
d.polygon([(cx-170, cy-170), (cx+170, cy-170), (cx+90, cy-280), (cx-90, cy-280)], fill=(170, 60, 70), outline=O)
d.rectangle((cx-60, cy-110, cx+60, cy), fill=(250, 240, 230), outline=O, width=6)
d.line((cx-60, cy-110, cx+60, cy), fill=O, width=6); d.line((cx+60, cy-110, cx-60, cy), fill=O, width=6)
im.save(sys.argv[1])
