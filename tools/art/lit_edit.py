"""Lit variants made by editing Molly's picked unlit prop (her rule: one picked asset, edited into its other states).
forge: the moon forge's purple turns to fire, yellow at the window's centre to red at the edge.
lantern: the glass turns warm and a flame is drawn inside. Usage: lit_edit.py forge|lantern in.png out.png"""
import sys, colorsys
from PIL import Image, ImageDraw
kind, src, out = sys.argv[1:4]
im = Image.open(src).convert("RGBA"); px = im.load(); w, h = im.size
O = (20, 15, 30, 255)
def lerp(a, b, t): return tuple(int(a[i] + (b[i]-a[i])*t) for i in range(3))
if kind == "forge":
    cx, cy, r = w*0.415, h*0.47, w*0.17  # the crescent window
    for y in range(h):
        for x in range(w):
            p = px[x, y]
            if p[3] < 100: continue
            hh, l, s = colorsys.rgb_to_hls(*[c/255 for c in p[:3]])
            if 0.62 < hh < 0.86 and s > 0.2 and l > 0.15:
                t = min(1, ((x-cx)**2 + (y-cy)**2)**0.5 / (r*1.6))
                c = lerp((255, 236, 130), (225, 60, 40), t)
                px[x, y] = lerp(lerp((0, 0, 0), c, 0.75), c, min(1, l*2.2)) + (p[3],)
else:
    for y in range(h):
        for x in range(w):
            p = px[x, y]
            if p[3] > 100 and min(p[:3]) > 190: px[x, y] = lerp((255, 214, 120), (255, 246, 210), (min(p[:3])-190)/65) + (p[3],)
    s = 4; f = Image.new("RGBA", (w*s, h*s), (0, 0, 0, 0)); d = ImageDraw.Draw(f)
    cx, by = w//2*s, int(h*0.66)*s
    def flame(k, c, wd):  # teardrop: a circle at the bottom and a point on top
        rr = int(w*0.23*k)*s
        d.polygon([(cx, by - int(rr*3.1)), (cx - rr, by - rr), (cx + rr, by - rr)], fill=c, outline=O, width=wd)
        d.ellipse((cx-rr, by-rr*2, cx+rr, by), fill=c, outline=O, width=wd)
        d.polygon([(cx, by - int(rr*3.1) + wd*2), (cx - rr + wd, by - rr), (cx + rr - wd, by - rr)], fill=c)
    flame(1.0, (250, 130, 50, 255), 6*s); flame(0.55, (255, 230, 120, 255), 0)
    d.rounded_rectangle((cx-10*s, by, cx+10*s, by+22*s), 4*s, fill=(250, 245, 235, 255), outline=O, width=4*s)  # wick candle stub
    im.alpha_composite(f.resize((w, h), Image.LANCZOS))
im.save(out)
