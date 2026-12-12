"""2x2 guide + mask, round 2 of redos: rolled-omelette slices / omelette in a pan, top-down /
two dragonfruit bowls with toppings laid flat in neat rows (Molly: "not stacked or put together in a realistic way").
Bowls are her approved pumpkin-soup bowl; the mask covers only the smoothie surface.
Usage: dish_redo2_guide.py app/art/kitchen out-init.png out-mask.png"""
import sys
from PIL import Image, ImageChops, ImageDraw
K, init_out, mask_out = sys.argv[1:4]
O = (20, 15, 30)
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)
mask = Image.new("L", (1024, 1024), 0); m = ImageDraw.Draw(mask)
def ell(cx, cy, rx, ry, c, w=6): d.ellipse((cx-rx, cy-ry, cx+rx, cy+ry), fill=c, outline=O, width=w)
YEL = (255, 210, 70)

# top left: tamagoyaki: three thick rolled-omelette slices on a plate, spiral layers showing, cherry tomatoes
cx, cy = 256, 300
ell(cx, cy+90, 210, 55, (255, 250, 245), 12)
for k, x in enumerate((cx-110, cx, cx+110)):
    d.rounded_rectangle((x-50, cy-30, x+50, cy+90), 18, fill=YEL, outline=O, width=10)
    for r in (34, 20): d.arc((x-r, cy+30-r, x+r, cy+30+r), 200, 520, fill=(235, 170, 40), width=6)
ell(cx+170, cy+90, 22, 22, (235, 60, 60)); ell(cx-175, cy+95, 20, 20, (235, 60, 60))
ell(cx+140, cy+110, 14, 9, (90, 170, 70), 4)
m.rectangle((8, 8, 504, 504), fill=255)

# top right: round open omelette in a small pan, seen from above at a tilt, tomato pieces and herbs on top
cx, cy = 768, 280
d.rounded_rectangle((cx+150, cy-10, cx+250, cy+20), 12, fill=(110, 80, 70), outline=O, width=8)  # handle
ell(cx, cy, 180, 120, (80, 80, 95), 12)
ell(cx, cy-5, 150, 95, YEL, 8)
for ox, oy in ((-70, -20), (10, -50), (60, 20), (-20, 40), (90, -30)): ell(cx+ox, cy+oy, 18, 13, (225, 55, 55), 5)
for ox, oy in ((-40, -50), (40, 10), (-80, 30)): ell(cx+ox, cy+oy, 9, 6, (90, 170, 70), 3)
m.rectangle((520, 8, 1016, 504), fill=255)

bowl = Image.open(f"{K}/pumpkin-soup.png").convert("RGBA")
bowl = bowl.resize((420, round(bowl.height*420/bowl.width)))
def put_bowl(qx, qy):
    x, y = qx + 46, qy + 470 - bowl.height
    im.paste(bowl, (x, y), bowl)
    m.rectangle((qx+8, y - 70, qx+504, y + round(bowl.height*0.32)), fill=255)
    return qx + 256, y + round(bowl.height*0.18)
def surface(cx, rim): ell(cx, rim-15, 195, 60, (235, 70, 150), 10)
def bands(cx, rim, order):
    """Cover the smoothie surface in packed vertical bands, like a real smoothie bowl, clipped to the surface."""
    surface(cx, rim)
    layer = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0)); L = ImageDraw.Draw(layer)
    x0, w = cx - 190, 380 // len(order)
    for b, kind in enumerate(order):
        bx = x0 + b*w
        for row in range(6):
            y = rim - 70 + row*18
            for col in range(3):
                x = bx + 12 + col*(w//3) + (row % 2)*8
                if kind == "dragon": L.chord((x-26, y-16, x+26, y+16), 180, 360, fill=(250, 250, 250), outline=O, width=4); [L.point((x-8+i*8, y-6), fill=O) for i in range(3)]
                elif kind == "banana": L.ellipse((x-20, y-12, x+20, y+12), fill=(255, 240, 180), outline=O, width=4)
                elif kind == "granola": L.ellipse((x-10, y-7, x+10, y+7), fill=(205, 150, 80), outline=O, width=2); L.ellipse((x+4, y-2, x+16, y+8), fill=(225, 175, 100), outline=O, width=2)
                elif kind == "berry": L.ellipse((x-12, y-11, x+12, y+11), fill=(60, 70, 160), outline=O, width=3)
    clip = Image.new("L", (1024, 1024), 0); ImageDraw.Draw(clip).ellipse((cx-180, rim-70, cx+180, rim+38), fill=255)
    im.paste(layer, (0, 0), ImageChops.multiply(layer.getchannel("A"), clip))

cx, rim = put_bowl(0, 512); bands(cx, rim, ("dragon", "banana", "granola", "berry"))
cx, rim = put_bowl(512, 512); bands(cx, rim, ("berry", "dragon", "banana"))
ell(cx+120, rim-30, 26, 17, (130, 200, 80), 4)

im.save(init_out); mask.save(mask_out)
