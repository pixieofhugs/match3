"""Batch 8, harvest ingredient icons: each garden bloom (app/art/plants, mushrooms) set in a little woven basket, face removed.
Food has no faces, so the face is found (dark eye blobs + blush inside the body) and masked for repainting; the basket is
masked too; the rest of the bloom stays pixel-exact, so each icon matches its plant in the garden.
Writes 3 sheets of 6 (3x2 on 1216x832) and their masks. Usage: harvest_guide.py app/art out_prefix [solo]
solo (Molly's round-2 pick: the veggie on its own, no basket): the bloom is cut off above its dirt mound, and the mask is
the face plus the bottom band, so the model closes off the cut edge into a whole veggie."""
import sys
from PIL import Image, ImageDraw, ImageFilter
A, pre = sys.argv[1:3]; solo = sys.argv[3:] == ["solo"]
O = (20, 15, 30)
ITEMS = [("plants", n) for n in ("pumpkin", "strawberry", "peach", "corn", "tomato", "bok_choy", "kale", "edamame",
                                 "blueberry", "watermelon", "cherry", "dragonfruit")] + \
        [("mushrooms", n) for n in ("button", "chanterelle", "enoki", "glowcap", "morel", "toadstool")]

def face_box(im):
    """Centre and radius of the face: interior dark blobs (eyes, mouth) and blush, away from the outline."""
    a = im.getchannel("A").filter(ImageFilter.MinFilter(31))  # interior: 15px in from the silhouette
    w, h = im.size; px = im.load(); ap = a.load(); pts = []
    for y in range(0, h, 2):
        for x in range(int(w*0.15), int(w*0.85), 2):
            if ap[x, y] < 255: continue
            r, g, b, _ = px[x, y]
            if r*0.3 + g*0.59 + b*0.11 < 75 or (r > 225 and 140 < g < 195 and 150 < b < 205 and r - b > 30):
                pts.append((x, y))
    if not pts: return None
    xs = sorted(p[0] for p in pts); ys = sorted(p[1] for p in pts)
    cx, cy = xs[len(xs)//2], ys[len(ys)//2]  # median ignores a few stray dark texture marks
    near = [p for p in pts if abs(p[0]-cx) < w*0.3 and abs(p[1]-cy) < h*0.2]
    rx = max(abs(p[0]-cx) for p in near) + 22; ry = max(abs(p[1]-cy) for p in near) + 18
    return cx, cy, min(rx, w*0.4), min(ry, h*0.25)

def mound_top(im):
    """First row (from the top) where dirt brown is a quarter of the opaque pixels: the top of the mound."""
    w, h = im.size; px = im.load()
    for y in range(h//2, h):
        op = [px[x, y] for x in range(w) if px[x, y][3] > 200]
        if op and sum(1 for r, g, b, a in op if r > g > b and r < 170 and r - b > 30) > len(op)/4: return y
    return h

for s in range(3):
    im = Image.new("RGB", (1216, 832), "white"); d = ImageDraw.Draw(im)
    mask = Image.new("L", (1216, 832), 0); m = ImageDraw.Draw(mask)
    for k, (kind, name) in enumerate(ITEMS[s*6:(s+1)*6]):
        qx, qy = (k % 3)*405, (k // 3)*416
        b = Image.open(f"{A}/{kind}/{name}-bloom.png").convert("RGBA")
        if solo:
            b = b.crop((0, 0, b.width, mound_top(b))); b = b.crop(b.getbbox())
            b.thumbnail((300, 300)); bx, by = qx + (405 - b.width)//2, qy + (416 - b.height)//2 - 45
        else:
            b = b.crop((0, 0, b.width, int(b.height*0.8)))  # drop most of the dirt mound; the basket rim hides the rest
            b.thumbnail((300, 280)); bx, by = qx + (405 - b.width)//2, qy + 250 - b.height
        f = face_box(b)
        im.paste(b, (bx, by), b)
        if f:
            cx, cy, rx, ry = f
            m.ellipse((bx+cx-rx, by+cy-ry, bx+cx+rx, by+cy+ry), fill=255)
        if solo:  # let the model close off the cut bottom
            m.rectangle((bx-20, by + int(b.height*0.75), bx + b.width + 20, by + b.height + 100), fill=255); continue
        # woven basket in front of the bloom's base
        cx = qx + 202
        d.chord((cx-150, qy+190, cx+150, qy+380), 0, 180, fill=(215, 160, 95), outline=O, width=12)
        d.rounded_rectangle((cx-165, qy+230, cx+165, qy+275), 18, fill=(230, 180, 110), outline=O, width=12)
        for j in range(5): d.line((cx-120+j*60, qy+290, cx-100+j*60, qy+365), fill=(180, 125, 70), width=6)
        m.rectangle((qx+20, qy+225, qx+385, qy+400), fill=255)
    im.save(f"{pre}-{s+1}.png"); mask.save(f"{pre}-{s+1}-mask.png")
