"""The isle, round 2 (Molly 2026-12-16: "things close to each other that make sense"): a homestead with depth. The
cut-open house at the bottom holds the indoor rooms, the garden is beside it, the barn up the hill, the caves far off
near the castle. Drawings are cut from real Map/House shots. No game code.
Usage: python3 tools/design/homestead_mock.py SHOTS_DIR   (reads SHOTS_DIR/cut/a-*.png)"""
import base64, os, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import store_mock as sm
from store_mock import t, sparkle, locket, SILVER, SILVER_LO, ROSE, GOLD, TITLE, BODY, W, H

OUT = os.path.abspath(sys.argv[1])
CUT = os.path.join(OUT, "cut")
AMBER, SKY = "#ffb45a", "#8fd0ff"


def cut(name, cx, cy, w, op=1.0):
    p = os.path.join(CUT, f"a-{name}.png")
    iw, ih = map(int, subprocess.run(["magick", "identify", "-format", "%w %h", p], capture_output=True, text=True).stdout.split())
    h = w * ih / iw
    href = "data:image/png;base64," + base64.b64encode(open(p, "rb").read()).decode()
    return f'<image href="{href}" x="{cx-w/2:.1f}" y="{cy-h/2:.1f}" width="{w}" height="{h:.1f}" opacity="{op}"/>'


def lit(d, col, w=2.0, op=1.0):
    return f'<path d="{d}" stroke="{col}" stroke-width="{w}" fill="none" stroke-linejoin="round" stroke-linecap="round" opacity="{op}" filter="url(#glow)"/>'


def label(x, y, name, status, col=SILVER_LO, size=13):
    return t(x, y, name, size, BODY, "#f4f0ff") + t(x, y + 15, status, 11, BODY, col)


def hills():
    s = lit("M0,262 Q70,226 150,250 T300,236 T390,248", SILVER, 1.2, .35)          # far
    s += lit("M0,452 Q90,410 200,438 T390,420", SILVER, 1.3, .5)                       # middle
    s += f'<path d="M0,452 Q90,410 200,438 T390,420 V844 H0 Z" fill="#2c2266" opacity=".35"/>'
    s += f'<path d="M0,262 Q70,226 150,250 T300,236 T390,248 V844 H0 Z" fill="#2c2266" opacity=".22"/>'
    s += lit("M0,806 H390", SILVER, 1.4, .6)                                           # the near ground
    return s


def room(x, y, w, h, icon, iw, name, status=None, col=SILVER_LO):
    s = f'<rect x="{x+4}" y="{y+4}" width="{w-8}" height="{h-8}" rx="10" fill="#2a2060" opacity=".55" stroke="{SILVER}" stroke-opacity=".35"/>'
    s += cut(icon, x + w / 2, y + h / 2 - 8, iw)
    s += t(x + w / 2, y + h - 12, name, 11, BODY, "#f4f0ff")
    if status:
        s = s.replace(t(x + w / 2, y + h - 12, name, 11, BODY, "#f4f0ff"), t(x + w / 2, y + h - 20, name, 11, BODY, "#f4f0ff") + t(x + w / 2, y + h - 8, status, 10, BODY, col))
    return s


def house():
    x0, x1, top, mid, bot = 18, 238, 604, 704, 806
    s = f'<rect x="{x0}" y="{top}" width="{x1-x0}" height="{bot-top}" fill="#1e1748" opacity=".7"/>'
    s += lit(f"M{x0},{bot} V{top} H{x1} V{bot}", ROSE)
    s += lit(f"M{x0-14},{top} L{(x0+x1)/2},{top-128} L{x1+14},{top} M{x0-14},{top} q-6,-8 -12,-2 M{x1+14},{top} q6,-8 12,-2", ROSE)
    s += lit(f"M{x1-50},{top-40} V{top-84} H{x1-34} V{top-24}", ROSE, 1.6)
    s += lit(f"M{x1-42},{top-92} q-6,-10 0,-18 q6,-8 0,-16", "#fff", 1.1, .7)
    s += sparkle((x0 + x1) / 2, top - 136, 7)
    s += lit(f"M{x0},{mid} H{x1} M{(x0+x1)/2},{top} V{bot}", SILVER, 1.2, .5)
    cx = (x0 + x1) / 2
    s += f'<circle cx="{cx}" cy="{top-52}" r="30" fill="#2a2060" opacity=".6" stroke="{SKY}" stroke-opacity=".6"/>' + cut("tubes", cx, top - 56, 40)
    s += t(cx, top - 10, "lab", 11, BODY, "#f4f0ff")
    s += room(x0, top, (x1 - x0) / 2, mid - top, "wardrobe", 34, "wardrobe")
    s += room(cx, top, (x1 - x0) / 2, mid - top, "record", 46, "records")
    s += room(cx, mid, (x1 - x0) / 2, bot - mid, "pot", 50, "kitchen", "dinner's ready", AMBER)
    s += room(x0, mid, (x1 - x0) / 2, bot - mid, "table", 56, "tea table")
    s += f'<circle cx="{cx+55}" cy="{mid+40}" r="36" fill="url(#halo)" opacity=".5"/>'
    return s


def homestead():
    s = sm.sky(21)
    s += locket(38, 44, 20, inner=f'<path d="M41,36 l-7,8 7,8" stroke="{SILVER}" stroke-width="2.4" fill="none" stroke-linecap="round"/>')
    s += t(195, 54, "the isle", 28, TITLE, "#f4f0ff")
    s += hills()
    # the road: out of the door, past the garden, up to the barn and the moth, on to the caves and the castle
    road = "M128,806 Q250,820 300,790 Q350,640 300,560 Q250,470 300,450 Q200,470 120,470 Q60,400 120,330 Q160,290 100,270 Q200,220 300,150"
    s += f'<path d="{road}" stroke="{GOLD}" stroke-opacity=".55" stroke-width="1.5" stroke-dasharray="1 7" stroke-linecap="round" fill="none"/>'
    # far: the castle and the caves, small and a little dim
    s += cut("castle", 304, 132, 54, .75)
    s += cut("caves", 96, 222, 82, .9) + label(96, 268, "caves", "ready to collect", AMBER, 12)
    # middle: the barn on the rise, the moth's cart on the road
    s += cut("barn", 296, 380, 86) + label(296, 436, "barn", "Pip's lantern is dark", SILVER_LO, 12.5)
    s += cut("cart", 104, 404, 84) + t(104, 452, "the moth tailor", 12, BODY, ROSE)
    # near: the house and the garden beside it
    s += house()
    s += cut("garden", 314, 718, 112) + label(314, 790, "garden", "plant a seed")
    return s


FC = os.path.join(OUT, "fonts.conf")
open(FC, "w").write(f'<?xml version="1.0"?><fontconfig><dir>{sm.ROOT}/app/fonts</dir><include ignore_missing="yes">/etc/fonts/fonts.conf</include></fontconfig>')
p = os.path.join(OUT, "homestead")
open(p + ".svg", "w").write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">{sm.DEFS}{homestead()}</svg>')
subprocess.run(["rsvg-convert", "-z", "1.5", "-o", p + ".png", p + ".svg"], check=True, env=dict(os.environ, FONTCONFIG_FILE=FC))
os.remove(p + ".svg")
os.remove(FC)
