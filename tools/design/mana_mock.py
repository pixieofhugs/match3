"""The mana crown: the six-dot pouch (#1247) moves into the board's spell circle. Six rune sockets ring the circle; each
fills with its colour toward the next mana, and every whole mana earned this level becomes a star on the crown's thread.
Standalone sketch over real board shots (no game code). Usage: python3 tools/design/mana_mock.py SHOTS_DIR"""
import base64, math, os, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import store_mock as sm
from store_mock import sparkle, SILVER, W, H

OUT = os.path.abspath(sys.argv[1])
CUT = os.path.join(OUT, "cut")
GEMS = ["#ff6f91", "#ff8a3d", "#ffe85c", "#6fdc8c", "#6cb8ff", "#b98cff"]   # jewel::GEMS
RUNES = ["rose", "amber", "sun", "green", "sky", "purple"]
OLD = (195.0, 180.0)
LIFT = 40.0
C, R, RY, SR = (195.0, 180.0 - LIFT), 112.0, 88.0, 15.0   # an oval: wide enough to clear side goals, short enough to clear the board
ANG = [-60 + 60 * i for i in range(6)]         # a full ring in Main's Play-locket order: rose top right, then clockwise


def data(p):
    return "data:image/png;base64," + base64.b64encode(open(p, "rb").read()).decode()


def at(a):
    return C[0] + R * math.cos(math.radians(a)), C[1] + RY * math.sin(math.radians(a))


def patch(y=209):
    """the old pouch's two rows of dots, painted out"""
    return ('<linearGradient id="pg" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#21164e"/><stop offset="1" stop-color="#281a5a"/></linearGradient>'
            f'<rect x="0" y="{y}" width="100" height="{252-y}" fill="url(#pg)"/>')


def thread(stars):
    """the crown's thread: arcs between the sockets, each colour's whole mana as small stars after its socket"""
    s = ""
    for i in range(6):
        a0, a1 = ANG[i] + 10, ANG[i] + 50
        x0, y0 = at(a0)
        x1, y1 = at(a1)
        s += f'<path d="M{x0:.1f},{y0:.1f} A{R},{RY} 0 0 1 {x1:.1f},{y1:.1f}" stroke="{SILVER}" stroke-opacity=".45" stroke-width="1.1" fill="none"/>'
    for i, n in enumerate(stars):
        for k in range(n):
            a = ANG[i] + 13 + k * 5.5
            x, y = at(a)
            r = 3.6 if k == n - 1 else 3.0
            s += f'<g filter="url(#glow)">{sparkle(x, y, r)}</g>'.replace('fill="#fff"', f'fill="{GEMS[i]}"')
    return s


def socket(i, fill, flare=False):
    x, y = at(ANG[i])
    col = GEMS[i]
    cid = f"clip{i}{int(fill*100)}{int(flare)}"
    s = f'<clipPath id="{cid}"><circle cx="{x:.1f}" cy="{y:.1f}" r="{SR-2.5}"/></clipPath>'
    if flare:
        s += f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{SR*2.6}" fill="{col}" opacity=".35" filter="url(#soft)"/>'
        s += f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{SR+7}" fill="none" stroke="{col}" stroke-width="1.6" opacity=".8"/>'
    s += f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{SR}" fill="#1a1244" stroke="{SILVER}" stroke-width="1.4"/>'
    h = 2 * (SR - 2.5) * fill
    # the mana rises inside the socket like a little potion: state shown inside the object
    s += f'<rect x="{x-SR:.1f}" y="{y+SR-2.5-h:.1f}" width="{2*SR}" height="{h+1:.1f}" fill="{col}" opacity=".8" clip-path="url(#{cid})"/>'
    s += f'<path d="M{x-SR+3:.1f},{y+SR-2.5-h:.1f} q{SR/2-1.5:.1f},-2 {SR-3:.1f},0 t{SR-3:.1f},0" stroke="#fff" stroke-opacity=".6" stroke-width=".8" fill="none" clip-path="url(#{cid})"/>' if 0 < fill < 1 else ""
    s += f'<image href="{data(os.path.join(CUT, f"c-{RUNES[i]}.png"))}" x="{x-SR+4.5:.1f}" y="{y-SR+4.5:.1f}" width="{2*SR-9}" height="{2*SR-9}"/>'
    return s


def crown(fills, stars, flare=None):
    return thread(stars) + "".join(socket(i, f, flare == i) for i, f in enumerate(fills))


def dust(to, frm, col, n=9):
    """a match's mana dust arcing up from the board into its socket"""
    x1, y1 = at(ANG[to])
    s = ""
    for k in range(n):
        u = k / (n - 1)
        x = frm[0] + (x1 - frm[0]) * u + math.sin(u * math.pi) * 34
        y = frm[1] + (y1 - frm[1]) * u - math.sin(u * math.pi) * 20
        s += f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{1.4 + 1.6*u:.1f}" fill="{col}" opacity="{.35 + .6*u:.2f}" filter="url(#glow)"/>'
    return s


def frame(base, body, name, py=209):
    img = f'href="{data(os.path.join(OUT, base))}" x="0" y="0" width="{W}" height="{H}" preserveAspectRatio="none"'
    s = f'<image {img}/>' + patch(py)
    # the spell circle lifts LIFT px: paint its old place with night sky, then lay the circle back down, feathered
    s += ('<linearGradient id="sk" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#1f154a"/><stop offset="1" stop-color="#2a1b5d"/></linearGradient>'
          f'<rect x="92" y="80" width="206" height="171" fill="url(#sk)"/>'
          f'<radialGradient id="fe"><stop offset=".9" stop-color="#fff"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>'
          f'<mask id="m"><circle cx="{OLD[0]}" cy="{OLD[1]}" r="96" fill="url(#fe)"/><linearGradient id="cut" x1="0" y1="226" x2="0" y2="248" gradientUnits="userSpaceOnUse"><stop offset="0" stop-opacity="0"/><stop offset="1" stop-opacity="1"/></linearGradient><rect x="0" y="226" width="{W}" height="60" fill="url(#cut)"/></mask>'
          f'<image {img} mask="url(#m)" transform="translate(0,{-LIFT})"/>')
    s += body
    p = os.path.join(OUT, name)
    open(p + ".svg", "w").write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">{sm.DEFS}{s}</svg>')
    subprocess.run(["rsvg-convert", "-z", "1.5", "-o", p + ".png", p + ".svg"], check=True, env=dict(os.environ, FONTCONFIG_FILE=FC))
    os.remove(p + ".svg")


FC = os.path.join(OUT, "fonts.conf")
open(FC, "w").write(f'<?xml version="1.0"?><fontconfig><dir>{sm.ROOT}/app/fonts</dir><include ignore_missing="yes">/etc/fonts/fonts.conf</include></fontconfig>')
MID = ([.4, .15, .7, .85, .3, 0], [2, 0, 1, 3, 1, 0])
frame("now-board2.png", crown(*MID), "m1-crown")                                                  # mid-level, three goals
frame("now-board2.png", crown([.4, .15, .7, 1, .3, 0], [2, 0, 1, 4, 1, 0], flare=3)
      + dust(3, (220, 330), GEMS[3]) + dust(3, (150, 372), GEMS[3], 7), "m2-fill")                 # a green match fills it: flare, a 4th star
frame("now-board.png", crown([.2, .6, .1, .5, .9, 0], [1, 0, 0, 1, 2, 0]), "m3-two-goals", 218)          # level 12: two side goals
os.remove(FC)
