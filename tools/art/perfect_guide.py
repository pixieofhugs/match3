"""Batch 7, the perfect-dish look. Two ways, to compare:
1. overlay: one hand-drawn layer (gold sparkles + a soft gold rim glint) laid over any dish, so "perfect" costs no new pictures.
2. init: a 2x2 of four of Molly's picked dishes on white, for an img2img "garnished, sparkling" redo.
Usage: perfect_guide.py app/art/kitchen out_prefix   -> <pre>-overlay-back.png, -overlay-front.png (512x512), -overlay-demo.png, <pre>-init.png"""
import sys
from PIL import Image, ImageChops, ImageDraw, ImageFilter
K, pre = sys.argv[1:3]
O = (20, 15, 30)
DISHES = ("pumpkin-soup", "shortcake", "pancakes", "noodle-bowl")

def sparkle(d, cx, cy, r, c=(255, 215, 90)):
    d.polygon([(cx, cy-r), (cx+r*0.22, cy-r*0.22), (cx+r, cy), (cx+r*0.22, cy+r*0.22), (cx, cy+r), (cx-r*0.22, cy+r*0.22), (cx-r, cy), (cx-r*0.22, cy-r*0.22)], fill=c, outline=O, width=3)
SPOTS = ((90, 120, 30), (420, 100, 24), (450, 300, 18), (60, 330, 16), (260, 60, 20), (380, 420, 14))
def layers(size=512):
    """Back layer (soft warm glow, goes behind the dish) and front layer (gold sparkles, go over it)."""
    back = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    ImageDraw.Draw(back).ellipse((60, 140, size-60, size-80), fill=(255, 220, 120, 110))
    back = back.filter(ImageFilter.GaussianBlur(40))
    # the blur reached the layer edge (a hard square); radial_gradient is 181 at edge midpoints, so fade to 0 by 178
    fade = Image.radial_gradient("L").resize((size, size)).point(lambda v: max(0, min(255, int((178 - v) * 255 / 55))))
    back.putalpha(ImageChops.multiply(back.getchannel("A"), fade))
    front = Image.new("RGBA", (size, size), (0, 0, 0, 0)); d = ImageDraw.Draw(front)
    for x, y, r in SPOTS: sparkle(d, x, y, r)
    return back, front
back, front = layers(); back.save(f"{pre}-overlay-back.png"); front.save(f"{pre}-overlay-front.png")
demo = Image.new("RGBA", (2048, 512), (122, 170, 153, 255))  # plain, perfect, plain, perfect
for i, n in enumerate(("pumpkin-soup", "dragonfruit-bowl")):
    dish = Image.open(f"{K}/{n}.png").convert("RGBA"); dish.thumbnail((380, 380))
    at = ((512-dish.width)//2, (512-dish.height)//2 + 40)
    plain = Image.new("RGBA", (512, 512), (0, 0, 0, 0)); plain.alpha_composite(dish, at)
    perfect = back.copy(); perfect.alpha_composite(dish, at); perfect.alpha_composite(front)
    demo.alpha_composite(plain, (i*1024, 0)); demo.alpha_composite(perfect, (i*1024 + 512, 0))
demo.convert("RGB").save(f"{pre}-overlay-demo.png")
init = Image.new("RGB", (1024, 1024), "white")
for i, n in enumerate(DISHES):
    dish = Image.open(f"{K}/{n}.png").convert("RGBA"); dish.thumbnail((420, 420))
    init.paste(dish, ((i % 2)*512 + (512-dish.width)//2, (i // 2)*512 + 300 - dish.height//2), dish)
init.save(f"{pre}-init.png")
