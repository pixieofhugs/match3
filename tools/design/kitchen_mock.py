"""Kitchen round 1: one stove, every burner on it; a pantry shelf you swish from; the lid starts the cooking.
Standalone sketch over a real Kitchen shot (no game code). Mock px 390x844, rendered at 1.5x.
Usage: python3 tools/design/kitchen_mock.py SHOTS_DIR   (reads SHOTS_DIR/now-burners.png)"""
import math, os, random, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import store_mock as sm  # shared helpers: shard, sparkle, locket, plate, t, img, png, DEFS
from store_mock import t, img, sparkle, locket, plate, card, cloud, SILVER, SILVER_LO, ROSE, GOLD, CREAM, INK, TITLE, BODY, HAND, W, H

OUT = os.path.abspath(sys.argv[1])
BASE = os.path.join(OUT, "now-burners.png")
WALL, RANGE, RANGE_HI, WOOD = "#3b1f45", "#29244f", "#3a3470", "#c9a86a"
AMBER = "#ffb45a"
POTS = (102, 195, 288)        # burner centres
TOP = 434                     # stove-top line the pots sit on


def base():
    """the real shot, then paint over the old range, its pot and the row under the arch"""
    s = f'<image href="{sm.data(BASE)}" x="0" y="0" width="{W}" height="{H}" preserveAspectRatio="none"/>'
    s += f'<rect x="56" y="344" width="278" height="182" fill="{WALL}"/>'
    s += f'<rect x="0" y="532" width="{W}" height="{H-532}" fill="url(#sky)"/>'
    random.seed(9)
    s += "".join(f'<circle cx="{random.uniform(0, W):.0f}" cy="{random.uniform(540, H):.0f}" r=".9" fill="#fff" opacity=".5"/>' for _ in range(30))
    # the arch's own dotted sides and foot, redrawn where we painted
    for x in (52, 338):
        s += f'<path d="M{x},344 V528" stroke="{SILVER}" stroke-width="1.6"/>'
        s += "".join(f'<circle cx="{x}" cy="{y}" r="1.6" fill="#fff"/>' for y in range(352, 528, 22))
    s += f'<path d="M52,528 H338" stroke="{SILVER}" stroke-width="1.6"/>' + sparkle(52, 528, 6) + sparkle(338, 528, 6)
    return s


def stove(sleeping=2):
    s = (f'<rect x="64" y="{TOP}" width="262" height="88" rx="6" fill="{RANGE}" stroke="#4a4290" stroke-width="1.5"/>'
         f'<rect x="58" y="{TOP-6}" width="274" height="12" rx="4" fill="{WOOD}"/>')
    for i, x in enumerate(POTS):  # one knob per burner; a sleeping burner's knob is dark
        on = i != sleeping
        s += f'<circle cx="{x}" cy="{TOP+26}" r="7" fill="{"#e9c27a" if on else "#4a4290"}" stroke="#2a1f50"/><path d="M{x},{TOP+20} v7" stroke="#2a1f50" stroke-width="2"/>'
    s += f'<rect x="120" y="{TOP+40}" width="150" height="40" rx="10" fill="#1d1840" stroke="{WOOD}" stroke-width="2"/>'
    s += f'<path d="M140,{TOP+72} q55,-20 110,0" stroke="{AMBER}" stroke-opacity=".5" stroke-width="3" fill="none"/>'
    return s


def flames(x, frac, ready=False):
    """the burner's ring of 12 little flames lights one by one with focus minutes: state inside the stove"""
    s = f'<ellipse cx="{x}" cy="{TOP-2}" rx="38" ry="9" fill="#1b1638" stroke="#4a4290"/>'
    for k in range(12):
        a = math.pi * (k / 11)
        fx, fy = x - 34 * math.cos(a), TOP - 2 + 7 * math.sin(a) * (1 if k % 2 else -1) * 0
        fy = TOP + 3
        fx = x - 33 + 66 * k / 11
        lit = k < round(12 * frac)
        col = GOLD if ready else AMBER
        s += (f'<path d="M{fx:.1f},{fy} q-3,-5 0,-11 q3,6 0,11" fill="{col if lit else "#3a3470"}" opacity="{1 if lit else .8}"'
              + (' filter="url(#glow)"' if lit else "") + "/>")
    return s


def pot(x, fill=None, steam=None, ghost=None, ready=False, lid="on"):
    s = ""
    if ready:
        s += f'<circle cx="{x}" cy="{TOP-40}" r="60" fill="url(#halo)"/>'
    body = f"M{x-34},{TOP-56} h68 l-4,46 q-30,12 -60,0 z"
    s += (f'<path d="{body}" fill="#c87a4e" stroke="#7a3f2a" stroke-width="2"/>'
          f'<ellipse cx="{x}" cy="{TOP-56}" rx="34" ry="7" fill="#e3a070" stroke="#7a3f2a" stroke-width="2"/>'
          f'<path d="M{x-34},{TOP-50} q-10,0 -10,8 M{x+34},{TOP-50} q10,0 10,8" stroke="#7a3f2a" stroke-width="3" fill="none"/>'
          f'<path d="M{x-24},{TOP-46} v28" stroke="#fff" stroke-opacity=".25" stroke-width="3"/>')
    if fill:  # ingredients bobbing in the open pot
        s += f'<ellipse cx="{x}" cy="{TOP-56}" rx="30" ry="5.5" fill="#f3c98a"/>'
        for j, art in enumerate(fill):
            s += img(art, x - 30 + j * 22, TOP - 86, 32, 32)
    if steam:
        for j in range(3):
            s += f'<path d="M{x-12+j*12},{TOP-66} q-8,-14 0,-26 q8,-12 0,-24" stroke="#fff" stroke-opacity=".35" stroke-width="3" fill="none"/>'
    if ghost:  # the recipe the mix makes, a dashed ghost in the steam (gold "?" when it's new)
        art, new = ghost
        if new:
            s += f'<circle cx="{x}" cy="{TOP-118}" r="22" fill="none" stroke="{GOLD}" stroke-dasharray="3 3" stroke-width="1.6"/>' + t(x, TOP - 110, "?", 24, TITLE, GOLD)
        else:
            s += f'<g opacity=".55">{img(art, x - 26, TOP - 144, 52, 52)}</g>'
    if ready:
        s += img(steam if isinstance(steam, str) else "kitchen/pumpkin-soup.png", x - 26, TOP - 120, 52, 52) + sparkle(x + 26, TOP - 112, 6)
    if lid == "hover":  # the lid waits above an open pot: tap it (or swish it down) to cook
        s += (f'<ellipse cx="{x}" cy="{TOP-96}" rx="44" ry="26" fill="url(#rosehalo)"/>'
              f'<path d="M{x-36},{TOP-88} q36,-24 72,0 z" fill="#d88a5a" stroke="#7a3f2a" stroke-width="2"/>'
              f'<circle cx="{x}" cy="{TOP-110}" r="5" fill="{GOLD}" stroke="#7a3f2a"/>' + sparkle(x + 30, TOP - 104, 6) + sparkle(x - 34, TOP - 92, 4))
    elif lid == "on":
        s += (f'<path d="M{x-36},{TOP-56} q36,-24 72,0 z" fill="#d88a5a" stroke="#7a3f2a" stroke-width="2"/>'
              f'<circle cx="{x}" cy="{TOP-70}" r="5" fill="{GOLD}" stroke="#7a3f2a"/>')
    return s


def sleeping_burner(x, lv=5):
    return (f'<ellipse cx="{x}" cy="{TOP-2}" rx="38" ry="9" fill="#1b1638" stroke="#4a4290" stroke-dasharray="3 3"/>'
            f'<path d="M{x+4},{TOP-46} a14,14 0 1 0 0,26 a10,10 0 1 1 0,-26" fill="#d9d4f5" opacity=".6"/>'
            + t(x, TOP - 58, f"level {lv}", 11.5, BODY, SILVER_LO))


SHELF = [("plants/pumpkin-bloom.png", 2), ("plants/corn-bloom.png", 3), ("barn/milk.png", 1), ("plants/tomato-bloom.png", 1),
         ("barn/egg.png", 2), ("plants/kale-bloom.png", 1)]


def shelf(items=SHELF, lifted=None, wish=1):
    s = f'<path d="M14,652 H300" stroke="{WOOD}" stroke-width="4" stroke-linecap="round"/><path d="M14,657 H300" stroke="#7a5a3a" stroke-width="2"/>'
    for i, (art, n) in enumerate(items[:6]):
        x = 36 + i * 48
        if i == lifted:
            s += f'<ellipse cx="{x}" cy="648" rx="16" ry="4" fill="#000" opacity=".25"/>'
            continue
        s += img(art, x - 22, 606, 44, 44)
        s += f'<circle cx="{x+16}" cy="{642}" r="8" fill="#2b2068" stroke="{SILVER}"/>' + t(x + 16, 646, str(n), 10.5, BODY, "#fff")
        if i == wish:  # her wish (#866): a little heart on what she's craving
            s += f'<path d="M{x-14},{602} c-4,-5 -10,0 -5,5 l5,5 5,-5 c5,-5 -1,-10 -5,-5" fill="{ROSE}"/>'
    s += "".join(f'<circle cx="{180 + k*12}" cy="674" r="3" fill="{ROSE if k == 0 else "#5a4f96"}"/>' for k in range(2)) if items else ""
    s += locket(328, 630, 20, inner=f'<rect x="318" y="620" width="20" height="22" rx="3" fill="#8a3f7a" stroke="{SILVER}"/><path d="M322,624 h12" stroke="{CREAM}"/>')
    s += t(328, 666, "recipes", 11, BODY, SILVER_LO)
    s += locket(366, 630, 17, inner=f'<circle cx="366" cy="632" r="9" fill="#c87a4e" stroke="{SILVER}"/>')
    s += t(366, 666, "pantry", 11, BODY, SILVER_LO)
    return s


def svg(body, name):
    doc = f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">{sm.DEFS}{body}</svg>'
    p = os.path.join(OUT, name)
    open(p + ".svg", "w").write(doc)
    subprocess.run(["rsvg-convert", "-z", "1.5", "-o", p + ".png", p + ".svg"], check=True, env=dict(os.environ, FONTCONFIG_FILE=FC))
    os.remove(p + ".svg")


def line(s, y=556):
    return t(195, y, s, 14, BODY, SILVER)


# 1. setting a pot: soup cooking on 1, corn + milk in pot 2 under its hovering lid, burner 3 asleep
def k_set():
    s = base() + stove()
    s += flames(POTS[0], .58) + pot(POTS[0], steam=True)
    s += flames(POTS[1], 0) + pot(POTS[1], fill=("plants/corn-bloom.png", "barn/milk.png"), ghost=("kitchen/corn-chowder.png", False), lid="hover")
    s += sleeping_burner(POTS[2])
    s += line("corn chowder · 10 min")
    s += shelf()
    return s


# 2. a swish: a pumpkin flies up off the shelf into the open pot
def k_swish():
    s = base() + stove()
    s += flames(POTS[0], .58) + pot(POTS[0], steam=True)
    s += flames(POTS[1], 0) + pot(POTS[1], fill=("plants/corn-bloom.png", "barn/milk.png"), ghost=None, lid="hover")
    s += sleeping_burner(POTS[2])
    s += f'<path d="M36,620 Q60,500 180,{TOP-70}" stroke="{CREAM}" stroke-width="3" stroke-dasharray="1 7" stroke-linecap="round" fill="none" filter="url(#glow)"/>'
    s += img("plants/pumpkin-bloom.png", 104, 470, 40, 40) + sparkle(150, 470, 6)
    s += f'<path d="M30,690 q4,-30 6,-60" stroke="#fff" stroke-opacity=".6" stroke-width="10" stroke-linecap="round" fill="none"/>'
    s += line("? ? ?  · something new")
    s += shelf(lifted=0)
    return s


# 3. tap the lid: it settles, the burner catches, the first flame lights
def k_lid():
    s = base() + stove()
    s += flames(POTS[0], .58) + pot(POTS[0], steam=True)
    s += f'<circle cx="{POTS[1]}" cy="{TOP}" r="46" fill="url(#halo)"/>' + flames(POTS[1], 1 / 12) + pot(POTS[1], lid="on")
    s += sparkle(POTS[1] - 40, TOP - 64, 7) + sparkle(POTS[1] + 42, TOP - 54, 5)
    s += sleeping_burner(POTS[2])
    s += line("cooking · focus to finish")
    s += shelf(items=SHELF[:1] + SHELF[3:], wish=-1)
    s += plate(712, "focus")
    return s


# 4. ready: two pots glow like lanterns; one sweep across collects both into the pantry
def k_ready():
    s = base() + stove()
    s += flames(POTS[0], 1, True) + pot(POTS[0], steam="kitchen/pumpkin-soup.png", ready=True, lid="none")
    s += flames(POTS[1], 1, True) + pot(POTS[1], steam="kitchen/corn-chowder.png", ready=True, lid="none")
    s += sleeping_burner(POTS[2])
    s += f'<path d="M70,{TOP-90} Q195,{TOP-120} 250,{TOP-80}" stroke="#fff" stroke-opacity=".7" stroke-width="12" stroke-linecap="round" fill="none"/>'
    s += f'<path d="M300,250 Q350,420 366,620" stroke="{CREAM}" stroke-width="2" stroke-dasharray="1 6" stroke-linecap="round" fill="none"/>'
    s += cloud(120, 250, 130, "i made dinner!")
    s += line("")
    s += shelf(items=SHELF[:1] + SHELF[3:], wish=-1)
    return s


# 5. nothing to cook with: the biggest button goes to the garden (#1276)
def k_empty():
    s = base() + stove()
    s += flames(POTS[0], 0) + pot(POTS[0], lid="hover")
    s += flames(POTS[1], 0) + pot(POTS[1], lid="on")
    s += sleeping_burner(POTS[2])
    s += shelf(items=[])
    s += f'<path d="M14,652 H300" stroke="{WOOD}" stroke-width="4"/>' + t(150, 630, "the pantry's bare", 14, HAND, SILVER_LO)
    s += plate(712, "to the garden")
    return s


sm.data = lambda p: "data:image/png;base64," + __import__("base64").b64encode(open(p, "rb").read()).decode()
FC = os.path.join(OUT, "fonts.conf")
open(FC, "w").write(f'<?xml version="1.0"?><fontconfig><dir>{sm.ROOT}/app/fonts</dir><include ignore_missing="yes">/etc/fonts/fonts.conf</include></fontconfig>')
for fn, name in ((k_set, "k1-set"), (k_swish, "k2-swish"), (k_lid, "k3-lid"), (k_ready, "k4-ready"), (k_empty, "k5-empty")):
    svg(fn(), name)
os.remove(FC)
