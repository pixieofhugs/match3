"""The isle, round 3 (Molly 2026-12-16: "make the details look really good"): a homestead with depth. The cut-open house
at the bottom holds the indoor rooms, the garden beside it behind a little fence, the barn on the rise, the moth's cart
on the road, the caves in the far hills under the castle. Map/House drawings are cut from real shots. No game code.
Usage: python3 tools/design/homestead_mock.py SHOTS_DIR   (reads SHOTS_DIR/cut/a-*.png)"""
import base64, math, os, random, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import store_mock as sm
from store_mock import sparkle, locket, SILVER, SILVER_LO, ROSE, GOLD, TITLE, BODY, W, H

OUT = os.path.abspath(sys.argv[1])
CUT = os.path.join(OUT, "cut")
AMBER, SKY, MINT, VIOLET, SUN = "#ffb45a", "#8fd0ff", "#8fe3b0", "#c8a8ff", "#ffe08a"
NIGHT = "#1d1548"
GROUND = 790


def t(x, y, s, size=13, font=BODY, fill=SILVER, anchor="middle"):
    """text with a soft night halo, so nothing behind it (the road, a hill line) ever cuts through the letters"""
    return (f'<text x="{x}" y="{y}" font-family="{font}" font-size="{size}" fill="{fill}" text-anchor="{anchor}" '
            f'stroke="{NIGHT}" stroke-width="4" stroke-linejoin="round" paint-order="stroke">{s}</text>')


def cut(name, cx, cy, w, op=1.0):
    p = os.path.join(CUT, f"a-{name}.png")
    iw, ih = map(int, subprocess.run(["magick", "identify", "-format", "%w %h", p], capture_output=True, text=True).stdout.split())
    h = w * ih / iw
    href = "data:image/png;base64," + base64.b64encode(open(p, "rb").read()).decode()
    return f'<image href="{href}" x="{cx-w/2:.1f}" y="{cy-h/2:.1f}" width="{w}" height="{h:.1f}" opacity="{op}"/>'


def lit(d, col, w=2.0, op=1.0, glow=True):
    g = ' filter="url(#glow)"' if glow else ""
    return f'<path d="{d}" stroke="{col}" stroke-width="{w}" fill="none" stroke-linejoin="round" stroke-linecap="round" opacity="{op}"{g}/>'


def label(x, y, name, status, col=SILVER_LO, size=13):
    return t(x, y, name, size, BODY, "#f4f0ff") + t(x, y + 15, status, 11, BODY, col)


def tuft(x, y, col=MINT, k=1.0):
    return lit(f"M{x-4*k},{y} q1,-6 2,-7 M{x},{y} q0,-7 1,-9 M{x+4*k},{y} q-1,-5 -2,-6", col, 1.1, .6, False)


def sky_bits():
    s = f'<path d="M64,118 a20,20 0 1 0 14,34 a15,15 0 1 1 -14,-34" fill="#f3eaff" opacity=".9" filter="url(#glow)"/>'  # the moon
    random.seed(4)
    for _ in range(7):
        s += sparkle(random.uniform(150, 370), random.uniform(90, 200), random.uniform(2.5, 4.5), .7)
    return s


def hills():
    """three soft layers; only the crests carry a thin light rim, and only where nothing sits on them"""
    far = "M0,300 C60,268 130,262 190,286 C250,308 320,290 390,276 V844 H0 Z"
    mid = "M0,500 C70,470 150,468 210,486 C260,500 300,458 390,452 V844 H0 Z"
    near = f"M0,{GROUND-6} C120,{GROUND-20} 260,{GROUND-18} 390,{GROUND-8} V844 H0 Z"
    s = f'<path d="{far}" fill="#2b2263" opacity=".55"/><path d="{mid}" fill="#30266e" opacity=".6"/><path d="{near}" fill="#352a78" opacity=".7"/>'
    s += lit("M150,280 C200,292 250,306 320,290", SILVER, 1, .3, False) + lit("M0,500 C30,488 50,480 70,476", SILVER, 1, .35, False)
    s += lit("M150,476 C190,480 220,492 250,488", SILVER, 1, .35, False)
    for x, y in ((220, 300), (360, 286), (30, 296), (180, 484), (240, 492), (24, 790), (280, 786), (370, 784)):
        s += tuft(x, y)
    return s


def road():
    """stepping stones of light: the side door, the garden gate, up to the barn and the cart, the caves, the castle"""
    d = ("M240,782 C262,786 268,790 286,786 "                 # door to the garden gate
         "C384,776 384,640 344,530 C330,500 306,488 280,488 "  # up past the garden to the barn's rise
         "C220,476 170,476 130,474 "                           # along the rise to the cart
         "C50,472 22,440 22,390 C22,340 32,306 50,292 C86,280 122,282 156,286 "    # up into the far hills by the caves
         "C230,270 270,220 296,176")                           # and on up to the castle
    return star_path(d)


def star_path(d, gap=15.0):
    """little gold stars laid along the road, every `gap` px, a big and a small in turn (thin stars, never the fat starshine shard)"""
    nums = [float(v) for v in d.replace("M", " ").replace("C", " ").replace(",", " ").split()]
    pts = list(zip(nums[0::2], nums[1::2]))
    samples, p0 = [], pts[0]
    for i in range(1, len(pts), 3):
        c1, c2, p1 = pts[i:i + 3]
        for k in range(0, 60):
            u = k / 60
            samples.append(tuple((1-u)**3*a + 3*(1-u)**2*u*b + 3*(1-u)*u*u*c + u**3*e for a, b, c, e in zip(p0, c1, c2, p1)))
        p0 = p1
    samples.append(p0)
    out, run, last = "", 0.0, samples[0]
    n = 0
    for q in samples[1:]:
        run += math.dist(last, q)
        last = q
        if run >= gap:
            run = 0.0
            r = 4.2 if n % 2 == 0 else 2.8
            x, y = q
            out += (f'<path d="M{x:.1f},{y-r:.1f} L{x+r*.22:.1f},{y-r*.22:.1f} L{x+r:.1f},{y:.1f} L{x+r*.22:.1f},{y+r*.22:.1f} '
                    f'L{x:.1f},{y+r:.1f} L{x-r*.22:.1f},{y+r*.22:.1f} L{x-r:.1f},{y:.1f} L{x-r*.22:.1f},{y-r*.22:.1f} Z" '
                    f'fill="{GOLD}" opacity="{.9 if n % 2 == 0 else .6}"/>')
            n += 1
    return f'<g filter="url(#glow)">{out}</g>'


def room(x, y, w, h, icon, iw, name, status=None, col=SILVER_LO, glow=False):
    """an arched window into a room, like the House's own"""
    ax, aw, top = x + 8, w - 16, y + 10
    s = ""
    if glow:
        s += f'<circle cx="{x+w/2}" cy="{y+h/2-8}" r="34" fill="url(#halo)" opacity=".75"/>'
    s += f'<path d="M{ax},{y+h-6} V{top+16} a{aw/2},16 0 0 1 {aw},0 V{y+h-6} Z" fill="#241b58" fill-opacity=".7" stroke="{SILVER}" stroke-opacity=".4"/>'
    s += cut(icon, x + w / 2, y + h / 2 - (6 if status else 2), iw)
    if status:
        s += t(x + w / 2, y + h - 20, name, 11, BODY, "#f4f0ff") + t(x + w / 2, y + h - 8, status, 9.5, BODY, col)
    else:
        s += t(x + w / 2, y + h - 12, name, 11, BODY, "#f4f0ff")
    return s


def house():
    x0, x1, top, bot = 16, 236, 614, GROUND
    mid = (top + bot) / 2
    cx = (x0 + x1) / 2
    peak = top - 104
    s = f'<rect x="{x0}" y="{top}" width="{x1-x0}" height="{bot-top}" fill="#1e1748"/>'
    s += f'<path d="M{x0-12},{top} L{cx},{peak} L{x1+12},{top} Z" fill="#1e1748"/>'
    # the chimney stands behind the roof: drawn first, its foot hidden by the roof fill
    s = (f'<path d="M{x1-58},{top-30} V{peak+18} H{x1-40} V{top-12}" fill="#1e1748"/>' + lit(f"M{x1-58},{peak+52} V{peak+18} H{x1-40} V{peak+66}", ROSE, 1.8)) + s
    # dinner's ready: the smoke curls into a heart (#578's chimney idea)
    s += lit(f"M{x1-49},{peak+14} q-6,-6 0,-12", "#fff", 1.2, .7)
    s += f'<path d="M{x1-49},{peak-6} c-3,-5 -9,-1 -5,4 l5,5 5,-5 c4,-5 -2,-9 -5,-4" fill="{AMBER}" opacity=".9" filter="url(#glow)"/>'
    s += lit(f"M{x0},{bot} V{top} H{x1} V{bot}", ROSE)
    s += lit(f"M{x0-12},{top} L{cx},{peak} L{x1+12},{top} M{x0-12},{top} q-5,-7 -11,-2 M{x1+12},{top} q5,-7 11,-2", ROSE)
    s += lit(f"M{x0},{mid} H{x1} M{cx},{top} V{bot}", SILVER, 1.1, .45, False)
    # the attic: a round window with the lab's test tubes, glowing sky-blue
    s += f'<circle cx="{cx}" cy="{top-38}" r="25" fill="#241b58" stroke="{SKY}" stroke-opacity=".7" stroke-width="1.4"/>'
    s += lit(f"M{cx-25},{top-38} H{cx+25} M{cx},{top-63} V{top-13}", SKY, .8, .35, False) + cut("tubes", cx, top - 38, 34)
    s += t(cx + 44, top - 34, "lab", 11, BODY, "#f4f0ff", "start")
    w = (x1 - x0) / 2
    s += room(x0, top, w, mid - top, "wardrobe", 32, "wardrobe")
    s += room(cx, top, w, mid - top, "record", 42, "records")
    s += room(x0, mid, w, bot - mid, "table", 52, "tea table")
    s += room(cx, mid, w, bot - mid, "pot", 46, "kitchen", "dinner's ready", AMBER, glow=True)
    # a side door toward the garden, with a doorstep star
    s += lit(f"M{x1},{bot} V{bot-30} a9,9 0 0 1 9,-9 h2", ROSE, 1.4)
    return s


def fence(x0, x1, y, col=MINT):
    s = lit(f"M{x0},{y-10} H{x1} M{x0},{y-18} H{x1}", col, 1.1, .7, False)
    for x in range(int(x0), int(x1) + 1, 9):
        s += lit(f"M{x},{y} V{y-22} l2,-3 2,3 V{y}", col, 1, .75, False)
    return s


def homestead():
    s = sm.sky(21) + sky_bits()
    s += locket(38, 44, 20, inner=f'<path d="M41,36 l-7,8 7,8" stroke="{SILVER}" stroke-width="2.4" fill="none" stroke-linecap="round"/>')
    s += t(195, 54, "the isle", 28, TITLE, "#f4f0ff")
    s += hills() + road()
    # far: the castle on its cloud at the road's end; the caves set into the far hills
    s += f'<ellipse cx="300" cy="170" rx="44" ry="9" fill="#fff" opacity=".07"/>' + cut("castle", 300, 142, 62, .9)
    s += f'<circle cx="92" cy="262" r="46" fill="{VIOLET}" opacity=".12" filter="url(#soft)"/>' + cut("caves", 92, 258, 92)
    s += sparkle(40, 280, 3.5, .8) + sparkle(146, 248, 3, .8)
    s += label(92, 312, "caves", "ready to collect", AMBER, 12.5)
    # middle: the barn on the rise with a bit of fence and hay; the moth's cart on the road
    s += cut("barn", 304, 430, 90) + fence(352, 384, 482, SUN)
    s += lit("M246,492 q0,-12 12,-12 q12,0 12,12 z", SUN, 1, .7, False) + lit("M250,486 h16 M252,481 h12", SUN, .8, .5, False)
    s += label(304, 504, "barn", "Pip's lantern is dark", SILVER_LO, 12.5)
    s += cut("cart", 84, 436, 84) + t(84, 488, "the moth tailor", 12, BODY, ROSE)
    # near: the house, a little fence to the garden gate, the garden beside it
    s += house()
    s += fence(246, 262, GROUND)
    s += cut("garden", 318, GROUND - 50, 108)
    random.seed(7)
    for _ in range(5):
        s += f'<circle cx="{random.uniform(272, 370):.0f}" cy="{random.uniform(700, 770):.0f}" r="1.5" fill="{MINT}" opacity=".8" filter="url(#glow)"/>'
    s += label(318, GROUND + 18, "garden", "plant a seed", SILVER_LO, 12.5)
    return s


FC = os.path.join(OUT, "fonts.conf")
open(FC, "w").write(f'<?xml version="1.0"?><fontconfig><dir>{sm.ROOT}/app/fonts</dir><include ignore_missing="yes">/etc/fonts/fonts.conf</include></fontconfig>')
p = os.path.join(OUT, "homestead")
open(p + ".svg", "w").write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">{sm.DEFS}{homestead()}</svg>')
subprocess.run(["rsvg-convert", "-z", "1.5", "-o", p + ".png", p + ".svg"], check=True, env=dict(os.environ, FONTCONFIG_FILE=FC))
os.remove(p + ".svg")
os.remove(FC)
