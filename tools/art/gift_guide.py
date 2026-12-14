"""#447 her heart gift, one 2x2 guide of four looks (the same parcel every tier; looks rotate for variety):
pink box with a cream bow / lavender box with gold star ribbon / mint round hatbox with a pink bow /
cream box in sky polka dots with a heart tag. Usage: gift_guide.py out.png"""
import sys, math
from PIL import Image, ImageDraw
O = (20, 15, 30)
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)
def bow(cx, cy, c, hi):
    for s in (-1, 1):
        d.ellipse((cx + s*78 - 62, cy - 52, cx + s*78 + 62, cy + 40), fill=c, outline=O, width=10)
        d.ellipse((cx + s*70 - 26, cy - 22, cx + s*70 + 26, cy + 14), fill=hi)
    for s in (-1, 1):
        d.polygon([(cx, cy + 10), (cx + s*40, cy + 110), (cx + s*12, cy + 96)], fill=c, outline=O, width=8)
    d.ellipse((cx - 30, cy - 30, cx + 30, cy + 30), fill=c, outline=O, width=10)
def star(cx, cy, r, c):
    d.polygon([(cx + (r if k % 2 == 0 else r*0.45)*math.cos(-math.pi/2 + k*math.pi/5), cy + (r if k % 2 == 0 else r*0.45)*math.sin(-math.pi/2 + k*math.pi/5)) for k in range(10)], fill=c, outline=O, width=5)
def box(ox, oy, body, lid, rib, bowc, bowhi):
    d.rounded_rectangle((ox+96, oy+230, ox+416, oy+460), 22, fill=body, outline=O, width=12)
    d.rounded_rectangle((ox+80, oy+176, ox+432, oy+244), 18, fill=lid, outline=O, width=12)
    d.rectangle((ox+232, oy+182, ox+280, oy+454), fill=rib); d.line((ox+232, oy+182, ox+232, oy+454), fill=O, width=6); d.line((ox+280, oy+182, ox+280, oy+454), fill=O, width=6)
    bow(ox+256, oy+150, bowc, bowhi)
# 1 pink box, cream ribbon and bow
box(0, 0, (250, 190, 210), (255, 210, 225), (255, 245, 225), (255, 245, 225), (255, 255, 255))
# 2 lavender box, gold ribbon, little gold stars on it
box(512, 0, (200, 180, 245), (215, 200, 250), (250, 205, 100), (250, 205, 100), (255, 235, 170))
for x, y in ((650, 300), (860, 320), (660, 410), (850, 410)): star(x, y, 30, (255, 225, 120))
# 3 mint round hatbox, pink bow
ox, oy = 0, 512
d.ellipse((ox+96, oy+410, ox+416, oy+470), fill=(170, 225, 200), outline=O, width=12)
d.rectangle((ox+102, oy+240, ox+410, oy+440), fill=(170, 225, 200)); d.line((ox+96, oy+240, ox+96, oy+440), fill=O, width=12); d.line((ox+416, oy+240, ox+416, oy+440), fill=O, width=12)
d.ellipse((ox+84, oy+200, ox+428, oy+270), fill=(195, 240, 215), outline=O, width=12)
d.rectangle((ox+96, oy+300, ox+416, oy+336), fill=(250, 180, 200)); d.line((ox+96, oy+300, ox+416, oy+300), fill=O, width=6); d.line((ox+96, oy+336, ox+416, oy+336), fill=O, width=6)
bow(ox+256, oy+210, (250, 180, 200), (255, 225, 235))
# 4 cream box, sky polka dots, sky ribbon, heart tag
box(512, 512, (255, 245, 225), (255, 250, 235), (160, 205, 245), (160, 205, 245), (215, 235, 255))
for x, y in ((660, 800), (850, 800), (700, 900), (860, 900), (650, 880)): d.ellipse((x-16, y-16, x+16, y+16), fill=(160, 205, 245))
im.save(sys.argv[1])
