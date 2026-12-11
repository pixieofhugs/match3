"""Layout guides for the Feed takes, 1024x1024, shapes small with wide margins so outputs cut out cleanly."""
import sys
from PIL import Image, ImageDraw
O = (60, 40, 90)
def new():
    im = Image.new("RGB", (1024, 1024), "white"); return im, ImageDraw.Draw(im)
out = sys.argv[1]
# A: a three-tier porcelain tea stand, empty plates, a gold handle loop on top
im, d = new()
d.line((512, 230, 512, 790), fill=(230, 200, 120), width=14)
d.ellipse((482, 190, 542, 250), outline=(230, 200, 120), width=12)
for y, w in [(370, 230), (560, 330), (760, 430)]:
    d.ellipse((512 - w // 2, y - 30, 512 + w // 2, y + 30), fill=(250, 246, 255), outline=O, width=8)
    d.ellipse((512 - w // 2 + 20, y - 22, 512 + w // 2 - 20, y + 14), fill=(235, 225, 250))
d.ellipse((452, 800, 572, 840), fill=(230, 200, 120), outline=O, width=6)
im.save(f"{out}/guide-stand.png")
# B: an open picnic bento box, lid tilted behind, three empty compartments, a ribbon tie
im, d = new()
d.rounded_rectangle((232, 300, 792, 520), 40, fill=(225, 200, 240), outline=O, width=8)
d.rounded_rectangle((212, 500, 812, 800), 50, fill=(250, 220, 235), outline=O, width=10)
for x in (232, 432, 612):
    d.rounded_rectangle((x + 10, 530, x + 170, 770), 30, fill=(255, 250, 252), outline=O, width=6)
im.save(f"{out}/guide-bento.png")
# C: a little moon kitchen: a round lilac pot with a moon lid on a tiny candle stove
im, d = new()
d.ellipse((322, 380, 702, 740), fill=(200, 180, 240), outline=O, width=10)
d.ellipse((352, 350, 672, 430), fill=(230, 215, 250), outline=O, width=8)
d.ellipse((470, 290, 554, 370), fill=(255, 230, 150), outline=O, width=6)
d.rounded_rectangle((382, 730, 642, 820), 20, fill=(150, 130, 200), outline=O, width=8)
d.polygon([(512, 740), (492, 790), (532, 790)], fill=(255, 190, 110))
im.save(f"{out}/guide-pot.png")
# produce: 2x2 quadrants, one food in each, small and centred
im, d = new()
cs = [((256, 256), (230, 60, 80)), ((768, 256), (255, 150, 60)), ((256, 768), (150, 210, 120)), ((768, 768), (110, 110, 220))]
for (x, y), c in cs:
    d.ellipse((x - 110, y - 100, x + 110, y + 110), fill=c, outline=O, width=8)
    d.ellipse((x - 20, y - 150, x + 40, y - 95), fill=(110, 190, 90), outline=O, width=6)
im.save(f"{out}/guide-produce.png")
