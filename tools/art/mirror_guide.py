"""Rough layout guide for Bumbleina's mirror frame: a pointed chapel-window arch, a thick frame band, a moon crest
on the tip, a bow at the foot, plain white glass inside. 832x1216. Usage: mirror_guide.py out.png"""
import sys
from PIL import Image, ImageDraw
W, H = 832, 1216; O = (40, 30, 60)
def lancet(x0, y0, w, h):
    x1, tip = x0 + w, (x0 + w / 2, y0); sh, top = y0 + w * 0.62, y0 + w * 0.07
    bez = lambda a, b, c, d, u: tuple(a[k]*(1-u)**3 + b[k]*3*u*(1-u)**2 + c[k]*3*u*u*(1-u) + d[k]*u**3 for k in (0, 1))
    pts = [bez((x0, sh), (x0, y0 + w*0.2), (tip[0] - w*0.18, top), tip, i/24) for i in range(25)]
    pts += [bez(tip, (tip[0] + w*0.18, top), (x1, y0 + w*0.2), (x1, sh), i/24) for i in range(1, 25)]
    return pts + [(x1, y0 + h), (x0, y0 + h)]
im = Image.new("RGB", (W, H), "white"); d = ImageDraw.Draw(im)
d.polygon(lancet(150, 170, 532, 930), fill=(205, 195, 235), outline=O, width=10)   # the frame band
d.polygon(lancet(200, 245, 432, 830), fill=(255, 255, 255), outline=O, width=8)   # the glass
d.ellipse((356, 70, 476, 190), fill=(255, 236, 170), outline=O, width=8)           # moon crest
d.ellipse((392, 60, 492, 160), fill=(205, 195, 235))
for x in (120, 712):                                                               # little stars at the shoulders
    d.regular_polygon((x, 520, 34), 4, rotation=45, fill=(255, 236, 170), outline=O)
d.polygon([(416, 1095), (300, 1040), (300, 1160)], fill=(240, 140, 180), outline=O)   # bow
d.polygon([(416, 1095), (532, 1040), (532, 1160)], fill=(240, 140, 180), outline=O)
d.ellipse((386, 1065, 446, 1125), fill=(250, 170, 200), outline=O, width=6)
# pearls along the band's middle, and gems where the arch meets the sides
band = lancet(175, 207, 482, 880)
for i in range(0, len(band) - 2, 2):
    x, y = band[i]; d.ellipse((x-11, y-11, x+11, y+11), fill=(250, 245, 255), outline=O, width=4)
for y in range(560, 1080, 52):
    for x in (175, 657):
        d.ellipse((x-11, y-11, x+11, y+11), fill=(250, 245, 255), outline=O, width=4)
for (x, y), c in [((175, 520), (190, 140, 255)), ((657, 520), (190, 140, 255)), ((416, 232), (255, 140, 190))]:
    d.regular_polygon((x, y, 24), 6, fill=c, outline=O)
im.save(sys.argv[1])
