"""Level-up storyboard on a FocusDone shot: the moon line's moon waxes full, rises and swells over a soft scrim,
blooms with a ring of light and the new number, then wanes to a new thin crescent and settles back on its line."""
import math, random, sys
from PIL import Image, ImageDraw, ImageFilter, ImageFont
S = 2
base = Image.open("/tmp/claude-1000/-home-pixieofhugs-Projects-match3/ca084e74-8ce4-425f-95e1-bcfff7d39d4a/scratchpad/597/done.png").convert("RGBA"); W, H = base.size
TITLE = "/home/pixieofhugs/Projects/match3/.claude/worktrees/design-597/app/fonts/MysteryQuest-Regular.ttf"; BODY = "/home/pixieofhugs/Projects/match3/.claude/worktrees/design-597/app/fonts/Grandstander-Medium.ttf"
NIGHT, CORE, LAMP, EDGE = (24, 26, 60), (255, 250, 225), (255, 222, 140), (235, 190, 110)

def moon(d, cx, cy, r, f):
    """f = 0 new .. 1 full, lit from the right, like ui::moon."""
    d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=NIGHT + (255,), outline=(200, 190, 240, 160), width=max(2, r // 18))
    if f <= 0: return
    pts = []
    for j in range(61):
        y = -math.cos(math.pi * j / 60); w = math.sqrt(max(0, 1 - y * y))
        pts.append((cx + r * w, cy + r * y))
    for j in range(60, -1, -1):
        y = -math.cos(math.pi * j / 60); w = math.sqrt(max(0, 1 - y * y))
        pts.append((cx + r * w * (1 - 2 * f), cy + r * y))
    lit = Image.new("RGBA", d.im.size, (0, 0, 0, 0)) if False else None
    d.polygon(pts, fill=LAMP + (255,))

def halo(im, cx, cy, r, a):
    g = Image.new("RGBA", im.size, (0, 0, 0, 0)); ImageDraw.Draw(g).ellipse((cx - r, cy - r, cx + r, cy + r), fill=LAMP + (a,))
    return Image.alpha_composite(im, g.filter(ImageFilter.GaussianBlur(r // 3)))

def full_face(im, cx, cy, r):
    """A full moon with a warm core, lighter where the light sits."""
    lay = Image.new("RGBA", im.size, (0, 0, 0, 0)); d = ImageDraw.Draw(lay)
    for k in range(r, 0, -1):
        t = k / r; c = tuple(round(a + (b - a) * t ** 1.5) for a, b in zip(CORE, EDGE))
        d.ellipse((cx - k - r * 0.1 * (1 - t), cy - k - r * 0.15 * (1 - t), cx + k - r * 0.1 * (1 - t), cy + k - r * 0.15 * (1 - t)), fill=c + (255,))
    d.ellipse((cx - r, cy - r, cx + r, cy + r), outline=(255, 245, 220, 255), width=max(2, r // 20))
    return Image.alpha_composite(im, lay)

def scrim(im, a):
    return Image.alpha_composite(im, Image.new("RGBA", im.size, (14, 10, 40, a)))

def cover_line(im, txt):
    d = ImageDraw.Draw(im)
    d.rectangle((150 * S, 482 * S, 470 * S, 514 * S), fill=im.getpixel((140 * S, 498 * S)))
    if txt: d.text((200 * S, 498 * S), txt, font=ImageFont.truetype(BODY, 15 * S), fill=LAMP + (255,), anchor="lm")

def frame(n):
    im = base.resize((W * S, H * S), Image.LANCZOS)
    LX, LY = 177 * S, 498 * S
    if n == 1:                    # the session's focus pours in: the little moon waxes to full
        cover_line(im, "moon 3 · full!"); im = halo(im, LX, LY, 26 * S, 200); im = full_face(im, LX, LY, 9 * S)
    elif n == 2:                  # it lifts off its line and swells, the screen dims behind it
        cover_line(im, ""); im = scrim(im, 120)
        cx, cy, r = 304 * S, 400 * S, 62 * S
        im = halo(im, cx, cy, int(r * 1.8), 170); im = full_face(im, cx, cy, r)
        d = ImageDraw.Draw(im)
        for k in range(7):        # a faint trail back down to where it rose from
            t = k / 7; d.ellipse((LX + (cx - LX) * t - 3 * S, LY + (cy - LY) * t - 3 * S, LX + (cx - LX) * t + 3 * S, LY + (cy - LY) * t + 3 * S), fill=LAMP + (int(200 * t),))
    elif n == 3:                  # the bloom: a ring of light rolls out, silver motes, the new number in the moon
        cover_line(im, ""); im = scrim(im, 150)
        cx, cy, r = 304 * S, 380 * S, 92 * S
        ring = Image.new("RGBA", im.size, (0, 0, 0, 0)); rd = ImageDraw.Draw(ring)
        rd.ellipse((cx - 170 * S, cy - 170 * S, cx + 170 * S, cy + 170 * S), outline=CORE + (200,), width=5 * S)
        rd.ellipse((cx - 135 * S, cy - 135 * S, cx + 135 * S, cy + 135 * S), outline=LAMP + (110,), width=3 * S)
        im = Image.alpha_composite(im, ring.filter(ImageFilter.GaussianBlur(3 * S))); im = Image.alpha_composite(im, ring)
        im = halo(im, cx, cy, int(r * 1.9), 210); im = full_face(im, cx, cy, r)
        d = ImageDraw.Draw(im); random.seed(4)
        for _ in range(26):
            a = random.uniform(0, 2 * math.pi); rr = random.uniform(110, 200) * S; s = random.choice((2, 3, 4)) * S
            x, y = cx + rr * math.cos(a), cy + rr * math.sin(a)
            d.polygon([(x, y - 2.5 * s), (x + s * 0.7, y), (x, y + 2.5 * s), (x - s * 0.7, y)], fill=(235, 235, 255, 230))
        d.text((cx, cy + 4 * S), "4", font=ImageFont.truetype(TITLE, 96 * S), fill=(120, 90, 170, 255), anchor="mm")
        d.text((cx, cy + 150 * S), "moon 4!", font=ImageFont.truetype(TITLE, 40 * S), fill=CORE + (255,), anchor="mm")
    else:                         # it wanes to a new thin crescent, sinks home, the line counts on and her cloud says what woke
        cover_line(im, "moon 4 · full in 100 focused min")
        im = halo(im, LX, LY, 18 * S, 90); d = ImageDraw.Draw(im); moon(d, LX, LY, 9 * S, 0.12)
    return im.resize((W, H), Image.LANCZOS).convert("RGB")

lab = ["1  the little moon fills", "2  it rises and swells", "3  full moon: the new number", "4  a new crescent settles home"]
font = ImageFont.truetype(BODY, 20)
tiles = []
for i in range(4):
    t = frame(i + 1).resize((380, 675), Image.LANCZOS)
    c = Image.new("RGB", (380, 712), "white"); c.paste(t, (0, 0)); ImageDraw.Draw(c).text((190, 694), lab[i], font=font, fill="black", anchor="mm")
    tiles.append(c)
sheet = Image.new("RGB", (380 * 4 + 30, 712), "white")
for i, t in enumerate(tiles): sheet.paste(t, (i * 390, 0))
sheet.save("/tmp/claude-1000/-home-pixieofhugs-Projects-match3/ca084e74-8ce4-425f-95e1-bcfff7d39d4a/scratchpad/597/levelup-sheet.png")
