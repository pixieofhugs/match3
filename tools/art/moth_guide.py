"""2x2 init + mask for the moon-moth, round 3 (Molly: "moth should be cuter").
Anchor top left = her smiling star-bunny cut-out (no beak, so the moth stops growing one, which the hen anchor caused).
Three chubby ball-shaped moths, like the pals: round fluffy body, a ruff, big ROUND wings with crescent moons, tiny feet.
Usage: moth_guide.py star-bunny.png out-init.png out-mask.png"""
import sys
from PIL import Image, ImageDraw
bunny_p, init_out, mask_out = sys.argv[1:4]
O = (20, 15, 30)
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)
b = Image.open(bunny_p).convert("RGBA"); b.thumbnail((470, 470)); im.paste(b, ((512-b.width)//2, 500-b.height), b)
mask = Image.new("L", (1024, 1024), 255); ImageDraw.Draw(mask).rectangle((0, 0, 511, 511), fill=0)
def ell(cx, cy, rx, ry, c, w=12): d.ellipse((cx-rx, cy-ry, cx+rx, cy+ry), fill=c, outline=O, width=w)

def moth(qx, qy, wing, body, spot=(255, 235, 140)):
    cx = qx + 256
    ell(cx, qy+470, 210, 40, (120, 185, 90))  # grass mound
    for s in (-1, 1):
        ell(cx+s*150, qy+200, 105, 95, wing)   # big round upper wing
        ell(cx+s*130, qy+330, 70, 62, wing)    # small round lower wing
        d.chord((cx+s*160-28, qy+170, cx+s*160+28, qy+226), 90 if s < 0 else 270, 270 if s < 0 else 90, fill=spot, outline=O, width=5)  # crescent moon
        d.line((cx+s*30, qy+175, cx+s*70, qy+105), fill=O, width=8)
        ell(cx+s*75, qy+95, 26, 16, (255, 245, 230), 6)  # feathery antenna tip
        ell(cx+s*45, qy+440, 22, 14, body, 8)  # stubby feet
    ell(cx, qy+300, 130, 140, body)  # round fluffy body
    for k in range(7): ell(cx-90+k*30, qy+215 + (k % 2)*8, 24, 20, (255, 252, 245), 6)  # fluffy ruff
    for x in (cx-38, cx+38): d.ellipse((x-10, qy+270, x+10, qy+296), fill=O)  # dot eyes
    for x in (cx-75, cx+75): d.ellipse((x-20, qy+300, x+20, qy+316), fill=(250, 170, 180))  # blush
    d.arc((cx-14, qy+296, cx+14, qy+318), 20, 160, fill=O, width=5)  # smile
moth(512, 0, (200, 240, 220), (250, 245, 235))    # mint wings, cream body
moth(0, 512, (220, 205, 250), (250, 245, 235))    # lavender wings
moth(512, 512, (190, 225, 250), (255, 240, 225))  # pale moon-blue wings, peachy body
im.save(init_out); mask.save(mask_out)
