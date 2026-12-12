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

def tomato_slice(cx, cy, r):
    """A tomato round seen from above: red rim, lighter flesh, seed pockets."""
    ell(cx, cy, r, r*0.75, (225, 50, 45), 5); ell(cx, cy, r*0.72, r*0.52, (245, 110, 90), 0)
    for ox in (-0.35, 0, 0.35): ell(cx + ox*r, cy, r*0.14, r*0.2, (250, 200, 120), 0)
def pan(cx, cy):
    d.rounded_rectangle((cx+150, cy-10, cx+250, cy+20), 12, fill=(110, 80, 70), outline=O, width=8)
    ell(cx, cy, 180, 120, (80, 80, 95), 12)
# tomato omelette (recipe: tomato + egg). Top left: folded in the pan, tomato slices spilling from the fold
cx, cy = 256, 280; pan(cx, cy)
ell(cx, cy-5, 150, 95, (255, 215, 90), 0)
for ox, oy in ((-90, 20), (-30, 35), (30, 35), (90, 20)): tomato_slice(cx+ox, cy+oy, 30)
d.chord((cx-150, cy-100, cx+150, cy+60), 180, 360, fill=YEL, outline=O, width=10)
d.line((cx-150, cy-20, cx+150, cy-20), fill=O, width=10)
ell(cx-40, cy-55, 9, 6, (90, 170, 70), 3)
m.rectangle((8, 8, 504, 504), fill=255)
# top right: open omelette in the pan, tomato slices and diced tomato on top, a little chive
cx, cy = 768, 280; pan(cx, cy)
ell(cx, cy-5, 150, 95, YEL, 8)
for ox, oy in ((-60, -30), (40, -40), (-10, 25), (80, 25)): tomato_slice(cx+ox, cy+oy, 30)
for ox, oy in ((-95, 20), (100, -10), (30, 55)): d.rectangle((cx+ox-8, cy+oy-8, cx+ox+8, cy+oy+8), fill=(225, 55, 50), outline=O, width=3)
for ox, oy in ((-30, -55), (20, 5), (-80, -10)): ell(cx+ox, cy+oy, 8, 4, (90, 170, 70), 2)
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
