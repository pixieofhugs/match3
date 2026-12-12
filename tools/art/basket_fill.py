"""Basket states made from Molly's picked empty basket (her rule: one pick, edited into its other states).
Her egg (nest cropped off) is pasted inside: behind the basket's front (rim and bowl), in front of the handle.
Usage: basket_fill.py basket.png egg.png rim_y out_some.png out_full.png  (writes out_full-a/b/c.png)"""
import sys
from PIL import Image, ImageDraw
bp, ep, rim, some_out, full_out = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4], sys.argv[5]
basket = Image.open(bp).convert("RGBA"); egg = Image.open(ep).convert("RGBA")
# egg.png sits in a little straw nest from y~215 down: keep the shell above it and close the bottom with a drawn curve
shell = egg.crop((0, 0, egg.width, 213)); s = 4
low = Image.new("RGBA", (egg.width*s, 270*s), (0, 0, 0, 0))
ImageDraw.Draw(low).ellipse((55*s, 40*s, 258*s, 262*s), fill=(244, 234, 216, 255), outline=(30, 22, 35, 255), width=9*s)
egg = low.resize((egg.width, 270), Image.LANCZOS); egg.alpha_composite(shell); egg = egg.crop(egg.getbbox())
front = basket.copy(); front.paste((0, 0, 0, 0), (0, 0, basket.width, rim))  # rim and bowl only
def fill(spots, eh):
    """spots: (x, y, tilt) with (x, y) the bottom centre of an egg, back to front."""
    e0 = egg.resize((int(egg.width*eh/egg.height), eh), Image.LANCZOS)
    pad = eh*2; out = Image.new("RGBA", (basket.width, basket.height + pad), (0, 0, 0, 0))
    out.alpha_composite(basket, (0, pad))
    for x, y, tilt in spots:
        e = e0.rotate(tilt, expand=True, resample=Image.BICUBIC)
        out.alpha_composite(e, (int(x - e.width/2), int(pad + y - e.height)))
    out.alpha_composite(front, (0, pad))
    return out.crop(out.getbbox())
w = basket.width; r = rim
fill([(w*0.36, r+30, 0), (w*0.62, r+34, 0), (w*0.5, r+22, 0)], 80).save(some_out)
# full, three ways (round 1, a stacked pyramid, was rejected): a low packed heap / a few big eggs / a tilted natural pile
FULL = {"a": ([(w*(0.15+0.14*i), r+12, 0) for i in range(6)] + [(w*(0.22+0.14*i), r+30, 0) for i in range(5)], 70),
        "b": ([(w*0.3, r+18, -8), (w*0.5, r+12, 0), (w*0.7, r+18, 8), (w*0.2, r+40, -12), (w*0.4, r+38, 4), (w*0.6, r+38, -4), (w*0.8, r+40, 12)], 92),
        "c": ([(w*0.28, r+10, -20), (w*0.47, r+4, 10), (w*0.66, r+10, -6), (w*0.82, r+20, 25), (w*0.18, r+32, 15), (w*0.36, r+34, -10), (w*0.55, r+32, 18), (w*0.73, r+36, -15)], 78)}
for k, (spots, eh) in FULL.items(): fill(spots, eh).save(full_out.replace(".png", f"-{k}.png"))
