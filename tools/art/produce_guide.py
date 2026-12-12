"""Rough 2x2 layout guide for Barn produce: egg, milk / honey, cloud-wool. Usage: produce_guide.py out.png [golden]
With "golden", the same shapes in gold, cream, moon-silver and star colours (batch 3), so both sheets match."""
import sys
from PIL import Image, ImageDraw
W = 1024; im = Image.new("RGB", (W, W), "white"); d = ImageDraw.Draw(im)
O = (20, 15, 30)
gold = len(sys.argv) > 2
egg, milk, honey, wool = ((250, 205, 70), (255, 240, 200), (200, 200, 240), (255, 235, 160)) if gold else \
                         ((255, 245, 230), (255, 255, 255), (245, 165, 40), (235, 240, 255))
cx, cy = 256, 256  # egg, in a little straw nest
d.ellipse((cx-150, cy+50, cx+150, cy+150), fill=(220, 175, 100), outline=O, width=12)
d.ellipse((cx-100, cy-150, cx+100, cy+110), fill=egg, outline=O, width=14)
d.ellipse((cx-60, cy-110, cx-25, cy-50), fill="white")
cx, cy = 768, 256  # milk: glass bottle with a paper cap
d.rounded_rectangle((cx-95, cy-60, cx+95, cy+170), 40, fill=milk, outline=O, width=14)
d.rectangle((cx-50, cy-150, cx+50, cy-50), fill=milk, outline=O, width=14)
d.ellipse((cx-65, cy-185, cx+65, cy-135), fill=(250, 170, 190) if not gold else (250, 205, 70), outline=O, width=12)
d.rounded_rectangle((cx-70, cy+20, cx+70, cy+100), 20, fill=(200, 225, 255), outline=O, width=8)
cx, cy = 256, 768  # honey: round jar, cloth lid tied with string, a drip
d.rounded_rectangle((cx-130, cy-90, cx+130, cy+170), 70, fill=honey, outline=O, width=14)
d.polygon([(cx-150, cy-80), (cx+150, cy-80), (cx+120, cy-150), (cx-120, cy-150)], fill=(250, 235, 210), outline=O)
d.line((cx-140, cy-85, cx+140, cy-85), fill=(200, 80, 90), width=12)
d.ellipse((cx-80, cy-40, cx-40, cy+40), fill=(255, 230, 160))
cx, cy = 768, 768  # cloud-wool: a puffy cloud skein tied with a ribbon
for ox, oy, r in ((-100, 0, 85), (100, 0, 85), (0, -60, 100), (0, 60, 90)):
    d.ellipse((cx+ox-r, cy+oy-r, cx+ox+r, cy+oy+r), fill=wool, outline=O, width=12)
for ox, oy, r in ((-100, 0, 77), (100, 0, 77), (0, -60, 92), (0, 60, 82), (0, 0, 100)):
    d.ellipse((cx+ox-r, cy+oy-r, cx+ox+r, cy+oy+r), fill=wool)
d.rectangle((cx-25, cy-150, cx+25, cy+140), fill=(180, 160, 230), outline=O, width=10)
im.save(sys.argv[1])
