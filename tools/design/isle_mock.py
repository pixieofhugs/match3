"""One isle with every place on it (Molly 2026-12-16: "Map and house are too far from each other"). The Map's and the
House's own light-line drawings, cut from real shots, set on one ring round the moth's cart. No game code.
Usage: python3 tools/design/isle_mock.py SHOTS_DIR   (reads SHOTS_DIR/cut/a-*.png)"""
import base64, math, os, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import store_mock as sm
from store_mock import t, sparkle, locket, SILVER, SILVER_LO, ROSE, GOLD, CREAM, TITLE, BODY, W, H

OUT = os.path.abspath(sys.argv[1])
CUT = os.path.join(OUT, "cut")
AMBER, SKY, MINT, VIOLET, SUN = "#ffb45a", "#8fd0ff", "#8fe3b0", "#c8a8ff", "#ffe08a"
C, R = (195, 470), 134
RY = 168


def cut(name, cx, cy, w):
    p = os.path.join(CUT, f"a-{name}.png")
    iw, ih = map(int, subprocess.run(["magick", "identify", "-format", "%w %h", p], capture_output=True, text=True).stdout.split())
    h = w * ih / iw
    href = "data:image/png;base64," + base64.b64encode(open(p, "rb").read()).decode()
    return f'<image href="{href}" x="{cx-w/2:.1f}" y="{cy-h/2:.1f}" width="{w}" height="{h:.1f}"/>'


def lit(d, col, w=2.2):
    return f'<path d="{d}" stroke="{col}" stroke-width="{w}" fill="none" stroke-linejoin="round" stroke-linecap="round" filter="url(#glow)"/>'


def kitchen(x, y):
    """a little amber kitchen: a cottage with a chimney and its smoke, the House's pot-on-flame in its window"""
    s = f'<circle cx="{x}" cy="{y}" r="44" fill="url(#halo)" opacity=".6"/>'
    s += lit(f"M{x-34},{y+30} V{y-6} L{x},{y-34} L{x+34},{y-6} V{y+30} Z", AMBER)
    s += lit(f"M{x+16},{y-20} V{y-40} H{x+26} V{y-12}", AMBER, 1.8)
    s += lit(f"M{x+21},{y-46} q-6,-8 0,-14 q6,-6 0,-12", "#fff", 1.2)
    return s + cut("pot", x, y + 6, 48)


def lab(x, y):
    """the lab: a sky-blue stargazer's tower with a dome and a telescope, the House's test tubes in its window"""
    s = f'<circle cx="{x}" cy="{y}" r="42" fill="{SKY}" opacity=".12" filter="url(#soft)"/>'
    s += lit(f"M{x-24},{y+32} V{y-8} H{x+24} V{y+32} Z", SKY)
    s += lit(f"M{x-28},{y-8} A28,26 0 0 1 {x+28},{y-8}", SKY)
    s += lit(f"M{x+6},{y-26} L{x+30},{y-44}", SKY, 3)
    return s + cut("tubes", x, y + 12, 30) + sparkle(x + 34, y - 48, 5)


def cottage(x, y):
    """her cottage: the House's witch-hat roof and door, small; inside are her rooms (wardrobe, records, tea table)"""
    s = lit(f"M{x-30},{y+30} V{y-2} H{x+30} V{y+30} Z", ROSE)
    s += lit(f"M{x-40},{y-2} L{x},{y-46} L{x+40},{y-2} M{x-40},{y-2} q-4,-6 -8,-2 M{x+40},{y-2} q4,-6 8,-2", ROSE)
    s += lit(f"M{x-8},{y+30} V{y+14} a8,8 0 0 1 16,0 V{y+30}", "#fff", 1.6)
    s += f'<path d="M{x},{y-14} c-4,-6 -11,-1 -6,5 l6,6 6,-6 c5,-6 -2,-11 -6,-5" fill="{ROSE}" filter="url(#glow)"/>'
    return s + sparkle(x, y - 52, 6)


SPOTS = [  # angle (deg, 0 = right, y down), name, status, status colour, draw
    (90, "home", "tea time", SILVER_LO, cottage),
    (150, "kitchen", "dinner's ready", AMBER, kitchen),
    (210, "garden", "plant a seed", SILVER_LO, lambda x, y: cut("garden", x, y, 96)),
    (270, "lab", "all quiet", SILVER_LO, lab),
    (330, "caves", "ready to collect", AMBER, lambda x, y: cut("caves", x, y, 104)),
    (30, "barn", "Pip's lantern is dark", SILVER_LO, lambda x, y: cut("barn", x, y, 92)),
]


def isle():
    s = sm.sky(14)
    s += locket(38, 44, 20, inner=f'<path d="M41,36 l-7,8 7,8" stroke="{SILVER}" stroke-width="2.4" fill="none" stroke-linecap="round"/>')
    s += t(195, 54, "the isle", 28, TITLE, "#f4f0ff")
    # the way home: from the ring's top up to the castle
    s += cut("castle", 195, 126, 78)
    s += f'<path d="M195,160 Q170,220 195,{C[1]-RY-50}" stroke="{GOLD}" stroke-opacity=".6" stroke-width="1.4" stroke-dasharray="1 6" stroke-linecap="round" fill="none"/>'
    # the isle itself: a soft cloud ground and a dotted star ring linking every place
    s += f'<ellipse cx="{C[0]}" cy="{C[1]+10}" rx="186" ry="196" fill="#3a2d78" opacity=".28" filter="url(#soft)"/>'
    s += f'<ellipse cx="{C[0]}" cy="{C[1]}" rx="{R}" ry="{RY}" fill="none" stroke="{SILVER}" stroke-opacity=".45" stroke-width="1.4" stroke-dasharray="1 7" stroke-linecap="round"/>'
    for a in range(0, 360, 60):
        x, y = C[0] + R * math.cos(math.radians(a + 30)), C[1] + RY * math.sin(math.radians(a + 30))
        s += sparkle(x, y, 4, .7)
    s += cut("cart", C[0], C[1] - 6, 96) + t(C[0], C[1] + 50, "the moth tailor", 12.5, BODY, ROSE)
    for ang, name, status, col, draw in SPOTS:
        x = C[0] + R * math.cos(math.radians(ang))
        y = C[1] + RY * math.sin(math.radians(ang)) - 14
        s += draw(x, y)
        s += t(x, y + 58, name, 13.5, BODY, "#f4f0ff") + t(x, y + 74, status, 11.5, BODY, col)
    return s


FC = os.path.join(OUT, "fonts.conf")
open(FC, "w").write(f'<?xml version="1.0"?><fontconfig><dir>{sm.ROOT}/app/fonts</dir><include ignore_missing="yes">/etc/fonts/fonts.conf</include></fontconfig>')
p = os.path.join(OUT, "isle")
open(p + ".svg", "w").write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">{sm.DEFS}{isle()}</svg>')
subprocess.run(["rsvg-convert", "-z", "1.5", "-o", p + ".png", p + ".svg"], check=True, env=dict(os.environ, FONTCONFIG_FILE=FC))
os.remove(p + ".svg")
os.remove(FC)
