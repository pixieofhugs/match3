"""2x2 redo guide + inpaint mask: omelette / noodle bowl, kale salad / dragonfruit bowl.
The three bowls are Molly's approved pumpkin-soup bowl pasted as is; the mask covers only what's in them,
so every bowl matches. Usage: dish_redo_guide.py app/art/kitchen out-init.png out-mask.png"""
import sys
from PIL import Image, ImageDraw
K, init_out, mask_out = sys.argv[1:4]
O = (20, 15, 30)
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)
mask = Image.new("L", (1024, 1024), 0); m = ImageDraw.Draw(mask)
def dot(cx, cy, r, c, w=6): d.ellipse((cx-r, cy-r, cx+r, cy+r), fill=c, outline=O, width=w)
bowl = Image.open(f"{K}/pumpkin-soup.png").convert("RGBA")
bowl = bowl.resize((420, round(bowl.height*420/bowl.width)))
def put_bowl(qx, qy):
    """Paste the house bowl in a quadrant; return the rim's centre y. Mask everything above the rim band."""
    x, y = qx + 46, qy + 470 - bowl.height
    im.paste(bowl, (x, y), bowl)
    rim = y + round(bowl.height*0.18)
    m.rectangle((qx+8, qy+8, qx+504, y + round(bowl.height*0.32)), fill=255)
    return qx + 256, rim

# top left: folded half-moon omelette, tomato peeking out of the fold, cherry tomatoes, parsley
cx, cy = 256, 300
d.ellipse((cx-200, cy+40, cx+200, cy+140), fill=(255, 250, 245), outline=O, width=12)
d.chord((cx-180, cy-30, cx+180, cy+130), 180, 360, fill=(255, 210, 70), outline=O, width=12)  # flat, low: a tall one turns into a dome
d.rectangle((cx-170, cy+40, cx+170, cy+60), fill=(255, 210, 70), outline=O, width=8)
d.line((cx-140, cy+10, cx+60, cy-15), fill=(200, 40, 40), width=10)
d.polygon([(cx-150, cy+45), (cx-90, cy+70), (cx-20, cy+50), (cx+50, cy+75), (cx+150, cy+48), (cx+150, cy+60), (cx-150, cy+60)], fill=(225, 60, 55), outline=O)  # tomato filling at the fold
dot(cx+150, cy+90, 22, (235, 60, 60)); dot(cx+105, cy+105, 20, (235, 60, 60))
dot(cx-40, cy-50, 12, (90, 170, 70)); dot(cx-15, cy-55, 10, (90, 170, 70))
m.rectangle((8, 8, 504, 504), fill=255)

# top right: noodle bowl: broth, wavy noodles, soft egg halves, bok choy, enoki, green onion
cx, rim = put_bowl(512, 0)
d.ellipse((cx-190, rim-45, cx+190, rim+35), fill=(245, 210, 150), outline=O, width=10)
d.chord((cx-170, rim-110, cx+170, rim+40), 180, 360, fill=(250, 220, 110), outline=O, width=10)  # heaped noodles
for j in range(3):
    for k in range(7): d.arc((cx-150+k*42, rim-80+j*22, cx-108+k*42, rim-50+j*22), 0, 180, fill=(200, 150, 40), width=6)
for x in (cx-90, cx-20):
    dot(x, rim-40, 34, (255, 255, 250)); dot(x, rim-40, 15, (250, 160, 40), 0)
d.ellipse((cx+40, rim-100, cx+150, rim-20), fill=(110, 190, 80), outline=O, width=8)
d.rectangle((cx+80, rim-60, cx+110, rim-10), fill=(235, 245, 220), outline=O, width=6)
for k in range(4): d.line((cx-160+k*14, rim-90, cx-150+k*14, rim-20), fill=(250, 245, 230), width=8); dot(cx-160+k*14, rim-92, 8, (250, 240, 215), 3)
for k in range(5): dot(cx-40+k*28, rim+5, 8, (140, 210, 90), 4)

# bottom left: kale salad: big ruffled dark kale leaves, edamame pods, carrot ribbons
cx, rim = put_bowl(0, 512)
for ox, oy, r in ((-120, -40, 70), (-40, -80, 80), (60, -70, 75), (140, -30, 65), (20, -20, 70)):
    d.ellipse((cx+ox-r, rim+oy-r*0.7, cx+ox+r, rim+oy+r*0.7), fill=(40, 110, 60), outline=O, width=8)
    for k in range(5): d.arc((cx+ox-r+k*r*0.4-15, rim+oy-r*0.7-10, cx+ox-r+k*r*0.4+15, rim+oy-r*0.7+20), 180, 360, fill=O, width=5)
for ox, oy in ((-70, -40), (90, -60), (10, -110)):
    d.rounded_rectangle((cx+ox-40, rim+oy-14, cx+ox+40, rim+oy+14), 14, fill=(140, 200, 90), outline=O, width=6)
    for k in (-20, 0, 20): d.ellipse((cx+ox+k-9, rim+oy-8, cx+ox+k+9, rim+oy+8), fill=(170, 225, 110))
for k in range(3): d.line((cx-140+k*30, rim-20, cx-100+k*30, rim-60), fill=(250, 150, 50), width=10)

# bottom right: dragonfruit smoothie bowl: pink smoothie, rows of toppings
cx, rim = put_bowl(512, 512)
d.ellipse((cx-190, rim-45, cx+190, rim+35), fill=(235, 70, 150), outline=O, width=10)
for x in (cx-110, cx-50):
    dot(x, rim-30, 36, (250, 250, 250), 7); [dot(x-14+i*10, rim-34+(i % 2)*10, 3, O, 0) for i in range(4)]
    d.arc((x-36, rim-66, x+36, rim+6), 0, 360, fill=(235, 70, 150), width=6)
for k in range(4): dot(cx+10+k*22, rim-60+k*6, 11, (70, 80, 170), 4)
for k in range(3): dot(cx+40+k*35, rim-5, 20, (255, 235, 170), 5)
for k in range(8): dot(cx+120+(k % 3)*12, rim-40+k*6, 6, (200, 150, 80), 2)
dot(cx+150, rim-60, 24, (130, 200, 80))

im.save(init_out); mask.save(mask_out)
