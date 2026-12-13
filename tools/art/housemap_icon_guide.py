"""Guide for #578's House and Map locket icons, no ground (bible §2: trim painted ground). Left half: the house,
right half: the map scroll. Usage: housemap_icon_guide.py out.png  (1024x512)"""
import sys
from PIL import Image, ImageDraw
im = Image.new("RGB", (1024, 512), "white"); d = ImageDraw.Draw(im); O = (40, 30, 60)
cx, by = 256, 440  # house: cottage + study tower with a star window, warm lit windows
d.rectangle((cx-150, by-190, cx+90, by), fill=(250, 235, 210), outline=O, width=10)
d.polygon([(cx-185, by-180), (cx+120, by-180), (cx-30, by-330)], fill=(235, 125, 155), outline=O)
d.rectangle((cx+90, by-280, cx+175, by), fill=(215, 200, 240), outline=O, width=10)
d.polygon([(cx+75, by-275), (cx+190, by-275), (cx+132, by-400)], fill=(160, 110, 200), outline=O)
d.ellipse((cx+112, by-215, cx+152, by-175), fill=(255, 225, 120), outline=O, width=6)
d.rectangle((cx-115, by-140, cx-55, by-80), fill=(255, 210, 110), outline=O, width=7)
d.rounded_rectangle((cx-20, by-120, cx+45, by), 28, fill=(170, 110, 80), outline=O, width=7)
d.rectangle((cx-100, by-320, cx-60, by-240), fill=(190, 140, 120), outline=O, width=7)
cx, cy = 768, 260  # map: an unrolled scroll, red dotted path, tiny garden, barn and cave doodles, a star
d.polygon([(cx-190, cy-130), (cx+190, cy-150), (cx+195, cy+130), (cx-185, cy+150)], fill=(248, 228, 185), outline=O)
for x0 in (cx-215, cx+165):
    d.rounded_rectangle((x0, cy-175, x0+50, cy+175), 22, fill=(225, 190, 135), outline=O, width=8)
pts = [(cx-120, cy+80), (cx-60, cy+20), (cx+10, cy+60), (cx+60, cy-20), (cx+120, cy-70)]
for a, b in zip(pts, pts[1:]):
    for t in range(6):
        x = a[0]+(b[0]-a[0])*t/6; y = a[1]+(b[1]-a[1])*t/6; d.ellipse((x-7, y-7, x+7, y+7), fill=(215, 70, 90))
d.rectangle((cx-150, cy+60, cx-90, cy+100), fill=(150, 100, 70), outline=O, width=5)  # garden bed
d.rectangle((cx+20, cy+20, cx+80, cy+75), fill=(220, 90, 90), outline=O, width=5)  # barn
d.pieslice((cx-80, cy-90, cx+0, cy+10), 180, 360, fill=(170, 130, 220), outline=O, width=5)  # cave
d.polygon([(cx+130, cy-110), (cx+142, cy-80), (cx+172, cy-78), (cx+148, cy-60), (cx+156, cy-30), (cx+130, cy-48), (cx+104, cy-30), (cx+112, cy-60), (cx+88, cy-78), (cx+118, cy-80)], fill=(255, 215, 90), outline=O)
im.save(sys.argv[1])
