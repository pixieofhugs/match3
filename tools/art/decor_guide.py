"""Batch 16 decor (low priority), one 2x2 guide: weathervane with a star / pink gingham kitchen curtains /
paper lantern / star-shaped lantern. Barn paint waits for the barn background (batch 14). Usage: decor_guide.py out.png"""
import sys, math
from PIL import Image, ImageDraw
O = (20, 15, 30)
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)
def star(cx, cy, r, c):
    d.polygon([(cx + (r if k % 2 == 0 else r*0.45)*math.cos(-math.pi/2 + k*math.pi/5), cy + (r if k % 2 == 0 else r*0.45)*math.sin(-math.pi/2 + k*math.pi/5)) for k in range(10)], fill=c, outline=O, width=8)
d.line((256, 120, 256, 470), fill=O, width=14); d.line((150, 330, 362, 330), fill=O, width=10)  # weathervane
d.polygon([(256, 200), (400, 230), (256, 260)], fill=(200, 160, 90), outline=O, width=8); star(200, 230, 45, (255, 215, 90))
d.rounded_rectangle((180, 450, 332, 490), 12, fill=(130, 110, 100), outline=O, width=10)
d.rounded_rectangle((560, 90, 980, 120), 12, fill=(160, 115, 75), outline=O, width=10)  # curtain rod + two panels
for x0, x1 in ((580, 760), (780, 960)):
    d.polygon([(x0, 120), (x1, 120), (x1-40, 450), (x0+20, 450)], fill=(250, 200, 210), outline=O, width=10)
    for k in range(4): d.line((x0+20+k*45, 130, x0+30+k*40, 440), fill=(240, 160, 180), width=12)
d.line((256, 560, 256, 620), fill=O, width=8); d.ellipse((136, 620, 376, 900), fill=(255, 190, 120), outline=O, width=12)  # paper lantern
for k in range(3): d.arc((136, 640+k*60, 376, 700+k*60), 0, 180, fill=(220, 140, 80), width=6)
d.line((768, 560, 768, 640), fill=O, width=8); star(768, 780, 150, (255, 225, 140))  # star lantern
im.save(sys.argv[1])
