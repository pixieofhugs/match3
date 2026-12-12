"""Bumbleina's kitchen apron, cuter (Molly: "make the aprons cuter"), 2x2 guide (1024x1024), each hanging on a little hook.
Rounded bib, ruffled hem, a big bow at the waist, a pocket with a motif: pink + heart / cream + strawberry /
mint gingham + flower / lavender + star. Usage: apron_guide.py out.png"""
import sys, math
from PIL import Image, ImageDraw
O = (20, 15, 30)
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)

def apron(cx, top, body, trim, motif):
    d.ellipse((cx-18, top-40, cx+18, top-4), fill=(160, 120, 80), outline=O, width=7)  # hook
    d.line((cx-70, top+70, cx, top-10, cx+70, top+70), fill=O, width=9)  # neck strap
    d.rounded_rectangle((cx-85, top+60, cx+85, top+190), 40, fill=body, outline=O, width=10)  # rounded bib
    d.polygon([(cx-90, top+180), (cx+90, top+180), (cx+150, top+400), (cx-150, top+400)], fill=body, outline=O, width=10)  # skirt
    for k in range(-150, 150, 50): d.ellipse((cx+k, top+378, cx+k+50, top+425), fill=trim, outline=O, width=7)  # ruffled hem
    d.polygon([(cx-150, top+400), (cx+150, top+400), (cx+138, top+380), (cx-138, top+380)], fill=body)
    if motif == "gingham":
        for k in range(-80, 90, 40): d.line((cx+k, top+200, cx+k*1.4, top+375), fill=trim, width=10)
    for s in (-1, 1): d.polygon([(cx, top+185), (cx+s*80, top+150), (cx+s*80, top+220)], fill=trim, outline=O, width=8)  # waist bow
    d.ellipse((cx-20, top+165, cx+20, top+205), fill=trim, outline=O, width=8)
    for s in (-1, 1): d.polygon([(cx+s*10, top+200), (cx+s*45, top+290), (cx+s*15, top+280)], fill=trim, outline=O, width=7)
    px, py = cx+30, top+270  # pocket with a motif
    d.rounded_rectangle((px-50, py, px+50, py+80), 20, fill=trim, outline=O, width=8)
    mx, my = px, py+40
    if motif == "heart":
        d.ellipse((mx-22, my-20, mx+2, my+4), fill=(240, 90, 120)); d.ellipse((mx-2, my-20, mx+22, my+4), fill=(240, 90, 120))
        d.polygon([(mx-22, my-6), (mx+22, my-6), (mx, my+20)], fill=(240, 90, 120))
    elif motif == "strawberry":
        d.ellipse((mx-18, my-16, mx+18, my+22), fill=(235, 70, 80), outline=O, width=4); d.polygon([(mx-14, my-16), (mx+14, my-16), (mx, my-28)], fill=(90, 170, 80))
    elif motif == "gingham":
        for a in range(5): r = math.radians(a*72); d.ellipse((mx+20*math.cos(r)-11, my+20*math.sin(r)-11, mx+20*math.cos(r)+11, my+20*math.sin(r)+11), fill=(255, 255, 255), outline=O, width=3)
        d.ellipse((mx-9, my-9, mx+9, my+9), fill=(255, 210, 90))
    else:
        d.polygon([(mx + (22 if k % 2 == 0 else 10)*math.cos(-math.pi/2 + k*math.pi/5), my + (22 if k % 2 == 0 else 10)*math.sin(-math.pi/2 + k*math.pi/5)) for k in range(10)], fill=(255, 215, 90), outline=O, width=3)

apron(256, 70, (255, 190, 205), (255, 235, 240), "heart")
apron(768, 70, (255, 245, 230), (250, 175, 185), "strawberry")
apron(256, 582, (190, 235, 210), (150, 210, 180), "gingham")
apron(768, 582, (215, 200, 250), (250, 240, 255), "star")
im.save(sys.argv[1])
