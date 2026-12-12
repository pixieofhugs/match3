"""Basket states made from Molly's picked empty basket (her rule: one pick, edited into its other states).
Her egg (nest cropped off) is pasted inside: behind the basket's front (rim and bowl), in front of the handle.
Usage: basket_fill.py basket.png egg.png rim_y out_some.png out_full.png"""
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
    e = egg.resize((int(egg.width*eh/egg.height), eh), Image.LANCZOS)
    pad = eh; out = Image.new("RGBA", (basket.width, basket.height + pad), (0, 0, 0, 0))
    out.alpha_composite(basket, (0, pad))
    for x, y in spots: out.alpha_composite(e, (int(x - e.width/2), int(pad + y - eh)))  # (x, y) = bottom centre of the egg
    out.alpha_composite(front, (0, pad))
    return out.crop(out.getbbox())
w = basket.width
fill([(w*0.36, rim+30), (w*0.62, rim+34), (w*0.5, rim+22)], 80).save(some_out)
fill([(w*0.2, rim+36), (w*0.4, rim+34), (w*0.6, rim+34), (w*0.8, rim+36), (w*0.3, rim+2), (w*0.5, rim-2), (w*0.7, rim+2), (w*0.4, rim-30), (w*0.6, rim-30)], 80).save(full_out)
