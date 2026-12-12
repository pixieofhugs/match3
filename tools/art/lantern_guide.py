"""Batch 16 redo: cuter lanterns, one 2x2 guide (1024x1024) per kind. Molly asked for rounder paper lanterns and cuter star
lanterns. paper = chubby near-spheres in pastels with ribs, small caps and a tassel; star = puffy star with rounded tips,
warm glow, a bow and a tassel. No faces (props). Usage: lantern_guide.py paper|star out.png"""
import sys, math
from PIL import Image, ImageDraw, ImageFilter
kind, out = sys.argv[1:3]
O = (20, 15, 30)
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)

def tassel(cx, y, c):
    d.line((cx, y, cx, y+30), fill=O, width=6)
    d.polygon([(cx-14, y+30), (cx+14, y+30), (cx+20, y+85), (cx-20, y+85)], fill=c, outline=O, width=6)

def bow(cx, y, c):
    for s in (-1, 1): d.polygon([(cx, y), (cx+s*45, y-25), (cx+s*45, y+25)], fill=c, outline=O, width=6)
    d.ellipse((cx-12, y-12, cx+12, y+12), fill=c, outline=O, width=6)

def paper(cx, cy, body, rib, w, h):
    d.line((cx, cy-h//2-110, cx, cy-h//2-20), fill=O, width=8)
    d.rounded_rectangle((cx-45, cy-h//2-30, cx+45, cy-h//2+5), 10, fill=(150, 100, 80), outline=O, width=8)
    d.ellipse((cx-w//2, cy-h//2, cx+w//2, cy+h//2), fill=body, outline=O, width=12)
    for k in (-2, -1, 1, 2):  # vertical ribs bowing out, so it reads as a round ball
        rx = abs(k)*w//6
        d.arc((cx-rx, cy-h//2+6, cx+rx, cy+h//2-6), 90 if k < 0 else 270, 270 if k < 0 else 90, fill=rib, width=6)
    d.ellipse((cx-w//2+40, cy-h//2+40, cx-w//2+90, cy-h//2+75), fill=(255, 250, 240))  # shine
    d.rounded_rectangle((cx-45, cy+h//2-5, cx+45, cy+h//2+25), 10, fill=(150, 100, 80), outline=O, width=8)
    tassel(cx, cy+h//2+25, rib)

def star(cx, cy, r, body, glow, ribbon):
    d.line((cx, cy-r-120, cx, cy-r+10), fill=O, width=8); bow(cx, cy-r+5, ribbon)
    s = 4; m = Image.new("L", (1024*s, 1024*s), 0)  # puffy: fat star, then blur+threshold to round every tip
    pts = [(cx*s + (r if k % 2 == 0 else r*0.55)*s*math.cos(-math.pi/2 + k*math.pi/5),
            cy*s + (r if k % 2 == 0 else r*0.55)*s*math.sin(-math.pi/2 + k*math.pi/5)) for k in range(10)]
    ImageDraw.Draw(m).polygon(pts, fill=255)
    m = m.filter(ImageFilter.GaussianBlur(13*s)).point(lambda v: 255 if v > 110 else 0).resize((1024, 1024), Image.LANCZOS)
    edge = m.filter(ImageFilter.MaxFilter(13))
    im.paste(O, (0, 0), edge); im.paste(body, (0, 0), m)
    d.ellipse((cx-r*0.38, cy-r*0.3, cx+r*0.38, cy+r*0.4), fill=glow)  # warm glow in the middle
    d.ellipse((cx-r*0.5, cy-r*0.55, cx-r*0.3, cy-r*0.38), fill=(255, 252, 240))  # shine
    tassel(cx, cy+int(r*0.78), ribbon)

if kind == "paper":
    for (qx, qy), body, rib, w, h in (((0, 0), (255, 190, 140), (235, 130, 90), 330, 290), ((512, 0), (255, 195, 210), (235, 120, 150), 300, 300),
                                     ((0, 512), (255, 225, 160), (230, 160, 70), 340, 280), ((512, 512), (215, 200, 250), (150, 120, 210), 310, 290)):
        paper(qx+256, qy+245, body, rib, w, h)
else:
    for (qx, qy), body, glow, ribbon in (((0, 0), (255, 225, 140), (255, 245, 200), (245, 130, 160)), ((512, 0), (255, 205, 215), (255, 240, 235), (180, 140, 230)),
                                        ((0, 512), (255, 235, 170), (255, 250, 220), (130, 190, 240)), ((512, 512), (225, 215, 255), (250, 245, 255), (245, 170, 90))):
        star(qx+256, qy+270, 155, body, glow, ribbon)
im.save(out)
