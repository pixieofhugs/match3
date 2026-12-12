"""2x2 init + mask for the duck and moon-moth redo. Molly's picked hen sits top left as the style anchor (unmasked).
TR yellow duck, BL moon-moth, BR white farm duck. Round 1 failed because a plain yellow ball read as a lemon
and a legless moth grew a stalk, so these guides draw a duck silhouette (head on body, tail, flat bill, webbed feet)
and a moth sitting on fuzzy legs.
Usage: duck_moth_guide.py hen-sheet.png out-init.png out-mask.png"""
import sys
from PIL import Image, ImageDraw
hen_src, init_out, mask_out = sys.argv[1:4]
O = (20, 15, 30)
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)
im.paste(Image.open(hen_src).convert("RGB").crop((0, 0, 512, 512)), (0, 0))
mask = Image.new("L", (1024, 1024), 0); ImageDraw.Draw(mask).rectangle((512, 0, 1023, 1023), fill=255)
ImageDraw.Draw(mask).rectangle((0, 512, 511, 1023), fill=255)
def ell(b, c, w=12): d.ellipse(b, fill=c, outline=O, width=w)
def mound(cx, cy): ell((cx-210, cy-35, cx+210, cy+45), (120, 185, 90))
def face(cx, cy, gap=30):
    for x in (cx-gap, cx+gap): d.ellipse((x-9, cy-12, x+9, cy+12), fill=O)
    for x in (cx-gap-28, cx+gap+28): d.ellipse((x-16, cy+12, x+16, cy+26), fill=(250, 170, 180))

def duck(qx, qy, body, bill=(250, 160, 50)):
    cx = qx + 256; mound(cx, qy + 470)
    for x in (cx-55, cx+35):  # webbed feet
        d.polygon([(x-30, qy+455), (x+30, qy+455), (x, qy+425)], fill=bill, outline=O, width=6)
    d.polygon([(cx+120, qy+330), (cx+200, qy+250), (cx+170, qy+350)], fill=body, outline=O, width=10)  # upturned tail
    ell((cx-160, qy+260, cx+170, qy+440), body)  # plump body
    d.chord((cx-20, qy+300, cx+120, qy+400), 180, 360, fill=body, outline=O, width=8)  # wing
    ell((cx-140, qy+90, cx+40, qy+270), body)  # round head
    ell((cx-205, qy+190, cx-95, qy+235), bill, 10)  # wide flat bill
    face(cx-55, qy+170, 32)
duck(512, 0, (255, 225, 90))
duck(512, 512, (252, 250, 245))

# moon-moth: fluffy body sitting on the mound on little fuzzy legs, four wings with tails, feathery antennae
cx, qy = 256, 512; mound(cx, qy + 470)
MINT, SPOT = (200, 240, 220), (255, 235, 140)
for s in (-1, 1):
    d.polygon([(cx+s*40, qy+260), (cx+s*200, qy+120), (cx+s*230, qy+250), (cx+s*60, qy+320)], fill=MINT, outline=O, width=10)  # forewing
    d.polygon([(cx+s*40, qy+320), (cx+s*170, qy+330), (cx+s*190, qy+450), (cx+s*60, qy+360)], fill=MINT, outline=O, width=10)  # hindwing with tail
    ell((cx+s*150-22, qy+200-22, cx+s*150+22, qy+200+22), SPOT, 6)  # moon spot
    d.line((cx+s*20, qy+165, cx+s*70, qy+70), fill=O, width=8); ell((cx+s*70-22, qy+50, cx+s*70+22, qy+90), (240, 225, 200), 6)  # antenna
    for k in (0, 1): d.line((cx+s*(20+k*22), qy+400, cx+s*(28+k*26), qy+445), fill=(240, 230, 215), width=14)  # fuzzy legs
ell((cx-70, qy+150, cx+70, qy+420), (245, 238, 225))  # fluffy body
ell((cx-85, qy+270, cx+85, qy+320), (255, 250, 240), 8)  # fluffy collar
face(cx, qy + 220, 26)
im.save(init_out); mask.save(mask_out)
