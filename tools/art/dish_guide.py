"""Rough 3x2 layout guide for one dish sheet (1216x832). Usage: dish_guide.py out.png 1|2
Sheet 1: pumpkin soup, strawberry shortcake, honey peach tart / corn chowder, tomato omelette, mushroom stew.
Sheet 2: bok choy noodle bowl, kale edamame salad, blueberry pancakes / watermelon cherry punch, dragonfruit smoothie bowl, glowcap jelly."""
import sys
from PIL import Image, ImageDraw
W, H = 1216, 832; im = Image.new("RGB", (W, H), "white"); d = ImageDraw.Draw(im)
O = (20, 15, 30)
def bowl(cx, cy, soup, rim=(255, 250, 245)):
    d.chord((cx-150, cy-90, cx+150, cy+130), 0, 180, fill=rim, outline=O, width=12)
    d.ellipse((cx-150, cy-50, cx+150, cy+30), fill=rim, outline=O, width=12)
    d.ellipse((cx-130, cy-40, cx+130, cy+20), fill=soup)
def plate(cx, cy): d.ellipse((cx-170, cy+40, cx+170, cy+130), fill=(255, 250, 245), outline=O, width=12)
cells = [(203, 230), (608, 230), (1013, 230), (203, 640), (608, 640), (1013, 640)]
def dot(cx, cy, r, c): d.ellipse((cx-r, cy-r, cx+r, cy+r), fill=c, outline=O, width=6)
if sys.argv[2] == "1":
    x, y = cells[0]; bowl(x, y, (245, 150, 50)); dot(x+20, y-15, 14, (250, 245, 235))  # pumpkin soup, cream swirl
    x, y = cells[1]; plate(x, y)  # shortcake slice
    d.polygon([(x-110, y+70), (x+110, y+70), (x+110, y-40), (x-110, y+10)], fill=(255, 235, 200), outline=O)
    d.rectangle((x-110, y+10, x+110, y+25), fill=(240, 120, 140)); dot(x+50, y-70, 32, (235, 60, 80))
    x, y = cells[2]; plate(x, y); d.ellipse((x-140, y-20, x+140, y+90), fill=(230, 175, 100), outline=O, width=12)  # peach tart
    for k in range(5): dot(x-90+k*45, y+30, 24, (255, 170, 120))
    x, y = cells[3]; bowl(x, y, (250, 225, 120)); dot(x-30, y-10, 10, (250, 210, 60)); dot(x+30, y, 10, (250, 210, 60))  # corn chowder
    x, y = cells[4]; plate(x, y); d.chord((x-130, y-40, x+130, y+110), 180, 360, fill=(255, 220, 90), outline=O, width=12)  # omelette
    dot(x, y+20, 22, (230, 60, 60))
    x, y = cells[5]; bowl(x, y, (150, 95, 60)); dot(x-40, y-15, 22, (235, 225, 210)); dot(x+40, y-10, 20, (240, 170, 60))  # mushroom stew
else:
    x, y = cells[0]; bowl(x, y, (250, 235, 190)); dot(x-50, y-20, 26, (130, 200, 110)); dot(x+50, y-15, 22, (255, 210, 80))  # noodle bowl
    x, y = cells[1]; bowl(x, y, (90, 160, 80)); [dot(x-60+k*40, y-15, 14, (160, 220, 110)) for k in range(4)]  # kale salad
    x, y = cells[2]; plate(x, y)  # pancake stack
    for k in range(3): d.ellipse((x-120, y+20-k*40, x+120, y+70-k*40), fill=(240, 190, 110), outline=O, width=10)
    [dot(x-40+k*40, y-70, 16, (90, 110, 210)) for k in range(3)]
    x, y = cells[3]; d.rounded_rectangle((x-80, y-110, x+80, y+130), 30, fill=(250, 140, 150), outline=O, width=12)  # punch glass
    d.chord((x+40, y-170, x+160, y-50), 90, 270, fill=(120, 200, 100), outline=O, width=8); dot(x-40, y-130, 22, (210, 30, 60))
    x, y = cells[4]; bowl(x, y, (240, 90, 160)); dot(x-40, y-15, 20, (255, 255, 255)); dot(x+40, y-10, 18, (255, 210, 80))  # smoothie bowl
    x, y = cells[5]; plate(x, y); d.rounded_rectangle((x-100, y-100, x+100, y+80), 60, fill=(150, 230, 170), outline=O, width=12)  # glowcap jelly
im.save(sys.argv[1])
