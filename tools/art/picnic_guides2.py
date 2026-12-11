"""Picnic parts at the food sheet's scale (~0.26 game px per source px): the stand big on its own, teapot/cups/basket
on one sheet, the blanket as a plain shape. 1024x1024 each."""
import sys
from PIL import Image, ImageDraw
O = (60, 40, 90); G = (230, 200, 120); out = sys.argv[1]
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)
d.line((512, 130, 512, 880), fill=G, width=16); d.ellipse((480, 80, 544, 144), outline=G, width=12)
for y, w in [(330, 330), (590, 470), (850, 620)]:
    d.ellipse((512 - w // 2, y - 34, 512 + w // 2, y + 34), fill=(252, 248, 255), outline=O, width=9)
d.ellipse((440, 900, 584, 950), fill=G, outline=O, width=7)
im.save(f"{out}/guide-stand2.png")
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)
d.ellipse((560, 140, 860, 400), fill=(235, 225, 250), outline=O, width=9)          # teapot
d.polygon([(560, 260), (470, 200), (490, 300)], fill=(235, 225, 250), outline=O)
d.ellipse((680, 90, 740, 150), fill=(255, 230, 150), outline=O, width=6)
for x in (600, 820):                                                                 # two cups on saucers
    d.ellipse((x - 95, 760, x + 95, 810), fill=(245, 240, 252), outline=O, width=7)
    d.chord((x - 70, 640, x + 70, 790), 0, 180, fill=(245, 240, 252), outline=O, width=7)
    d.ellipse((x - 70, 690, x + 70, 730), fill=(200, 170, 230), outline=O, width=6)
d.rounded_rectangle((90, 480, 420, 760), 40, fill=(225, 190, 140), outline=O, width=9)  # basket
d.arc((140, 320, 370, 600), 180, 360, fill=O, width=14)
im.save(f"{out}/guide-props.png")
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)
d.polygon([(220, 330), (804, 330), (990, 790), (34, 790)], fill=(250, 205, 225), outline=O, width=9)
im.save(f"{out}/guide-blanket.png")
