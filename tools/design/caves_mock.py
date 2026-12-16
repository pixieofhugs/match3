"""Caves round 1: one cave showing every nook (crystals on the ledge, mushrooms on the moss), a tray to swish from, and a
grown crystal you lift to the moon forge or the charm bench. Standalone sketch over a real Caves shot (no game code).
Usage: python3 tools/design/caves_mock.py SHOTS_DIR   (reads SHOTS_DIR/now-empty.png)"""
import base64, os, random, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import store_mock as sm
from store_mock import t, img, sparkle, locket, plate, cloud, shard, SILVER, SILVER_LO, ROSE, GOLD, CREAM, INK, TITLE, BODY, HAND, W, H

OUT = os.path.abspath(sys.argv[1])
BASE = os.path.join(OUT, "now-empty.png")
VIOLET, MINT = "#b48cff", "#8fe3b0"
X3 = (118, 195, 272)
LEDGE, FLOOR = 372, 478


def data(p):
    return "data:image/png;base64," + base64.b64encode(open(p, "rb").read()).decode()


def base():
    s = f'<image href="{data(BASE)}" x="0" y="0" width="{W}" height="{H}" preserveAspectRatio="none"/>'
    s += ('<linearGradient id="cave" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2a2150" stop-opacity="0"/>'
          '<stop offset=".12" stop-color="#2a2150"/><stop offset="1" stop-color="#211a44"/></linearGradient>')
    s += f'<rect x="56" y="190" width="278" height="336" fill="url(#cave)"/>'
    s += f'<rect x="0" y="532" width="{W}" height="{H-532}" fill="url(#sky)"/>'
    random.seed(5)
    s += "".join(f'<circle cx="{random.uniform(70, 320):.0f}" cy="{random.uniform(210, 520):.0f}" r="1.3" fill="{MINT}" opacity="{random.uniform(.3, .7):.2f}"/>' for _ in range(16))
    for x in (52, 338):
        s += f'<path d="M{x},300 V528" stroke="{SILVER}" stroke-width="1.6"/>' + "".join(f'<circle cx="{x}" cy="{y}" r="1.6" fill="#fff"/>' for y in range(306, 528, 22))
    s += f'<path d="M52,528 H338" stroke="{SILVER}" stroke-width="1.6"/>' + sparkle(52, 528, 6) + sparkle(338, 528, 6)
    return s


def forge(lit=0.0, label=False):
    """the moon forge, high on the left wall: a crescent crucible on a stone stand"""
    x, y = 104, 252
    s = f'<circle cx="{x}" cy="{y}" r="{34 + 14*lit}" fill="url(#halo)" opacity="{.35 + .65*lit}"/>'
    s += f'<path d="M{x-18},{y+22} h36 l-6,14 h-24 z" fill="#3a3070" stroke="{SILVER_LO}"/>'
    s += f'<path d="M{x+8},{y-24} a22,22 0 1 0 0,44 a17,17 0 1 1 0,-44" fill="{GOLD}" fill-opacity="{.45 + .5*lit}" stroke="{CREAM}" stroke-width="1.4"/>'
    if label:
        s += t(x, y + 54, "moon forge", 12, BODY, CREAM) + shard(x - 14, y + 70, 5) + t(x - 6, y + 74, "+30", 12, BODY, GOLD, "start")
    return s


def bench(lit=0.0, label=False):
    """the charm bench, on the right wall: a little stone shelf with three charm moulds"""
    x, y = 286, 262
    s = f'<circle cx="{x}" cy="{y}" r="{30 + 14*lit}" fill="url(#rosehalo)" opacity="{.3 + .7*lit}"/>'
    s += f'<rect x="{x-32}" y="{y+6}" width="64" height="10" rx="3" fill="#3a3070" stroke="{SILVER_LO}"/><path d="M{x-26},{y+16} v16 M{x+26},{y+16} v16" stroke="{SILVER_LO}" stroke-width="3"/>'
    for i, sh in enumerate(("M0,-7 l6,7 -6,7 -6,-7z", "M0,-6 a6,6 0 1 1 -.1,0", "M-6,6 L0,-7 L6,6 z")):
        s += f'<path d="{sh}" transform="translate({x-20+i*20},{y-2})" fill="none" stroke="{ROSE}" stroke-opacity="{.5 + .5*lit}" stroke-width="1.6"/>'
    if label:
        s += t(x, y + 50, "a charm", 12, BODY, CREAM)
    return s


def ledge():
    s = f'<path d="M64,{LEDGE+6} q40,-14 131,-10 q90,4 131,10 l-6,22 q-60,10 -125,8 q-70,-2 -125,-8 z" fill="#3b3070" stroke="{SILVER_LO}" stroke-width="1.4"/>'
    for x in X3:  # a crevice for each crystal
        s += f'<ellipse cx="{x}" cy="{LEDGE+2}" rx="20" ry="5" fill="#1a1538"/>'
    return s


def moss():
    s = f'<path d="M58,{FLOOR+18} q60,-24 137,-20 q80,2 137,20 v30 h-274 z" fill="#2b3f4a" stroke="{MINT}" stroke-opacity=".5" stroke-width="1.4"/>'
    s += f'<ellipse cx="300" cy="{FLOOR+40}" rx="24" ry="5" fill="#2f4f9a" stroke="#9fd0ff" stroke-opacity=".5"/>'  # the drip pool
    return s


def crystal(x, art, ready=False, lifted=False):
    y = LEDGE if not lifted else 300
    s = f'<circle cx="{x}" cy="{y-26}" r="40" fill="url(#halo)"/>' + sparkle(x + 22, y - 50, 6) if ready else ""
    if art:
        s += img(art, x - 26, y - 56, 52, 56)
    return s


def mushroom(x, art, ready=False):
    s = (f'<circle cx="{x}" cy="{FLOOR-10}" r="34" fill="url(#halo)"/>' + sparkle(x - 20, FLOOR - 38, 5)) if ready else ""
    return s + img(art, x - 24, FLOOR - 42, 48, 48)


def asleep(x, y, lv):
    return (f'<ellipse cx="{x}" cy="{y}" rx="20" ry="5" fill="none" stroke="{SILVER_LO}" stroke-dasharray="3 3"/>'
            f'<path d="M{x+4},{y-34} a12,12 0 1 0 0,22 a9,9 0 1 1 0,-22" fill="#d9d4f5" opacity=".6"/>' + t(x, y - 40, f"level {lv}", 11, BODY, SILVER_LO))


def flask(n, x=34, dim=False):
    """violet mana in a little flask: swish it up into an empty crevice to start a crystal"""
    op = .35 if dim else 1
    return (f'<g opacity="{op}"><path d="M{x-6},606 h12 v10 l12,18 q4,14 -10,16 h-16 q-14,-2 -10,-16 l12,-18 z" fill="{VIOLET}" fill-opacity="{.15 + .6*min(n, 18)/18:.2f}" stroke="{SILVER}" stroke-width="1.6"/>'
            f'<rect x="{x-8}" y="601" width="16" height="6" rx="2" fill="#c9b78f"/>{sparkle(x+4, 632, 4)}</g>'
            )


SPORES = [("mushrooms/glowcap-bloom.png", 2), ("mushrooms/morel-bloom.png", 1), ("mushrooms/enoki-bloom.png", 3)]


def tray(n_mana=18, spores=SPORES, dim=False):
    s = f'<rect x="336" y="30" width="40" height="28" fill="#1a1233"/>' + t(352, 51, str(n_mana), 17, BODY, "#f4f0ff", "start") + f'<path d="M14,652 H300" stroke="#c9a86a" stroke-width="4" stroke-linecap="round"/>' + flask(n_mana, dim=dim)
    for i, (art, n) in enumerate(spores):
        x = 92 + i * 56
        s += (f'<rect x="{x-20}" y="598" width="40" height="50" rx="4" fill="url(#paper)" stroke="#e0c99c"/>'
              + img(art, x - 15, 602, 30, 30) + t(x, 644, "spores", 9, HAND, INK)
              + f'<circle cx="{x+18}" cy="642" r="8" fill="#2b2068" stroke="{SILVER}"/>' + t(x + 18, 646, str(n), 10.5, BODY, "#fff"))
    s += locket(350, 630, 20, inner=f'<circle cx="350" cy="632" r="9" fill="#c87a4e" stroke="{SILVER}"/>') + t(350, 666, "pantry", 11, BODY, SILVER_LO)
    return s


def scene(cr, mu, forge_lit=0, bench_lit=0, labels=False):
    s = base() + forge(forge_lit, labels) + bench(bench_lit, labels) + ledge() + moss()
    for x, c in zip(X3, cr):
        s += asleep(x, LEDGE + 2, 8) if c == "asleep" else crystal(x, *c) if c else ""
    for x, m in zip(X3, mu):
        s += asleep(x, FLOOR + 6, 6) if m == "asleep" else mushroom(x, *m) if m else ""
    return s


CR = [("crystals/amethyst-bud.png",), (None,), ("crystals/opal-bloom.png", True)]
MU = [("mushrooms/glowcap-bloom.png", True), ("mushrooms/chanterelle-bud.png",), "asleep"]


def c_all():
    return scene(CR, MU) + tray()


def c_pour():
    s = scene(CR, MU) + tray(8)
    s += f'<path d="M40,600 Q70,440 195,{LEDGE-6}" stroke="{VIOLET}" stroke-width="4" stroke-dasharray="2 6" stroke-linecap="round" fill="none" filter="url(#glow)"/>'
    s += f'<circle cx="195" cy="{LEDGE-8}" r="18" fill="{VIOLET}" opacity=".35" filter="url(#soft)"/>' + sparkle(195, LEDGE - 12, 8)
    s += f'<path d="M30,700 q4,-30 6,-60" stroke="#fff" stroke-opacity=".6" stroke-width="10" stroke-linecap="round" fill="none"/>'
    return s + t(195, 556, "a crystal starts · −10 violet", 14, BODY, SILVER)


def c_lift():
    cr = [CR[0], CR[1], None]
    s = scene(cr, MU, .9, .9, True) + crystal(195, "crystals/opal-bloom.png", True, True)
    s += f'<path d="M180,280 Q140,240 126,252" stroke="{CREAM}" stroke-dasharray="1 5" stroke-width="2" stroke-linecap="round" fill="none"/>'
    s += f'<path d="M212,282 Q250,250 262,260" stroke="{ROSE}" stroke-dasharray="1 5" stroke-width="2" stroke-linecap="round" fill="none"/>'
    s += f'<ellipse cx="272" cy="{LEDGE+2}" rx="20" ry="5" fill="none" stroke="{GOLD}" stroke-dasharray="2 3"/>'
    return s + tray() + t(195, 556, "opal · swish it to the forge or the bench", 14, BODY, SILVER)


def c_sweep():
    mu = [("mushrooms/glowcap-bloom.png", True), ("mushrooms/chanterelle-bloom.png", True), "asleep"]
    s = scene(CR, mu)
    s += f'<path d="M80,{FLOOR-30} Q160,{FLOOR-60} 232,{FLOOR-26}" stroke="#fff" stroke-opacity=".7" stroke-width="12" stroke-linecap="round" fill="none"/>'
    s += f'<path d="M240,{FLOOR-40} Q330,520 350,612" stroke="{CREAM}" stroke-width="2" stroke-dasharray="1 6" stroke-linecap="round" fill="none"/>'
    s += img("mushrooms/chanterelle-bloom.png", 318, 548, 30, 30)
    return s + tray()


def c_empty():
    cr = [None, None, ("crystals/opal-bloom.png", True)]
    s = scene([("crystals/amethyst-bud.png",), None, None], [None, None, "asleep"]) + tray(0, [], dim=True)
    s += t(180, 630, "no spores yet", 14, HAND, SILVER_LO)
    return s + plate(700, "play")


FC = os.path.join(OUT, "fonts.conf")
open(FC, "w").write(f'<?xml version="1.0"?><fontconfig><dir>{sm.ROOT}/app/fonts</dir><include ignore_missing="yes">/etc/fonts/fonts.conf</include></fontconfig>')
for fn, name in ((c_all, "c1-cave"), (c_pour, "c2-pour"), (c_lift, "c3-lift"), (c_sweep, "c4-sweep"), (c_empty, "c5-empty")):
    p = os.path.join(OUT, name)
    open(p + ".svg", "w").write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">{sm.DEFS}<defs/>{fn()}</svg>')
    subprocess.run(["rsvg-convert", "-z", "1.5", "-o", p + ".png", p + ".svg"], check=True, env=dict(os.environ, FONTCONFIG_FILE=FC))
    os.remove(p + ".svg")
os.remove(FC)
