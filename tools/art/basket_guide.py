"""Barn egg basket, empty, 2x2 guide (1024x1024). Round 1's handles floated above the baskets; here each handle's ends sit
on the rim, tall like an Easter basket, with a black outline on both edges. Molly picks one empty basket; the "some eggs" and "full" states are then made by pasting her egg onto it.
Variants: plain wicker / wicker with a pink gingham liner / squat round / tall oval. Usage: basket_guide.py out.png"""
import sys
from PIL import Image, ImageDraw
O = (20, 15, 30)
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)

def basket(cx, top, w, h, liner):
    hw = w//2
    hy = int(w*0.85)  # tall Easter-basket handle (Molly: room for the veggies), outlined on both edges
    d.arc((cx-hw+20, top-hy, cx+hw-20, top+hy), 180, 360, fill=O, width=36)  # PIL arcs grow inward, so inset the fill
    d.arc((cx-hw+28, top-hy+8, cx+hw-28, top+hy-8), 180, 360, fill=(200, 145, 85), width=20)
    d.chord((cx-hw, top-h, cx+hw, top+h), 0, 180, fill=(215, 160, 95), outline=O, width=12)  # bowl
    for j in range(1, 3):  # weave rows
        y = top + j*h//4
        d.arc((cx-hw+15, y-h//5, cx+hw-15, y+h//5), 20, 160, fill=(170, 115, 60), width=7)
    for j in range(-3, 4): d.line((cx+j*w//8, top+12, cx+j*w//10, top+h-18), fill=(185, 130, 70), width=5)
    if liner:  # gingham cloth folded over the rim
        for s in (-1, 1): d.polygon([(cx+s*hw, top-6), (cx+s*(hw-80), top-6), (cx+s*(hw-50), top+70)], fill=(250, 200, 210), outline=O, width=8)
    d.rounded_rectangle((cx-hw-10, top-22, cx+hw+10, top+18), 18, fill=(230, 180, 110), outline=O, width=12)  # rim
    for j in range(-hw+20, hw-10, 34): d.line((cx+j, top-14, cx+j+16, top+10), fill=(190, 135, 75), width=5)

basket(256, 380, 340, 110, False); basket(768, 380, 340, 110, True)
basket(256, 892, 380, 90, False); basket(768, 870, 300, 130, True)
im.save(sys.argv[1])
