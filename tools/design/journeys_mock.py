"""#1462 journey screens, round 1: standalone SVG sketches (no game code). Mock px = 390x844, rendered at 1.5x.
Usage: python3 tools/design/journeys_mock.py OUTDIR REPO   (needs rsvg-convert; fonts from REPO/app/fonts)"""
import base64, math, os, random, subprocess, sys

OUT, ROOT = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
ART = os.path.join(ROOT, "app/art")
W, H = 390, 844
SILVER, SILVER_LO, ROSE, GOLD, CREAM, INK, SKY = "#e4defa", "#9c91d4", "#f6a8cc", "#ffd98a", "#fff6d8", "#3a2a5a", "#7ec0f0"
TITLE, BODY, HAND = "Mystery Quest", "Grandstander", "Schoolbell"


def png(rel):
    with open(os.path.join(ART, rel), "rb") as f:
        return "data:image/png;base64," + base64.b64encode(f.read()).decode()


def img(rel, x, y, w, h, extra=""):
    return f'<image href="{png(rel)}" x="{x}" y="{y}" width="{w}" height="{h}" preserveAspectRatio="xMidYMid meet" {extra}/>'


def t(x, y, s, size=14, font=BODY, fill=SILVER, anchor="middle", extra=""):
    return f'<text x="{x}" y="{y}" font-family="{font}" font-size="{size}" fill="{fill}" text-anchor="{anchor}" {extra}>{s}</text>'


def font_face(fam, fn):
    with open(os.path.join(ROOT, "app/fonts", fn), "rb") as f:
        return f"@font-face{{font-family:'{fam}';src:url(data:font/ttf;base64,{base64.b64encode(f.read()).decode()})}}"


DEFS = f"""<defs><style>{font_face(TITLE, "MysteryQuest-Regular.ttf")}{font_face(BODY, "Grandstander-Medium.ttf")}{font_face(HAND, "Schoolbell-Regular.ttf")}</style>
<linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#120d33"/><stop offset=".55" stop-color="#2a1c63"/><stop offset="1" stop-color="#1d1548"/></linearGradient>
<linearGradient id="plate" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#5a4596"/><stop offset="1" stop-color="#2f2268"/></linearGradient>
<linearGradient id="goldplate" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#7a5a3a"/><stop offset="1" stop-color="#3b2a4a"/></linearGradient>
<linearGradient id="paper" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#d9d0f2"/><stop offset="1" stop-color="#b3a6dc"/></linearGradient>
<radialGradient id="halo"><stop offset="0" stop-color="{GOLD}" stop-opacity=".55"/><stop offset="1" stop-color="{GOLD}" stop-opacity="0"/></radialGradient>
<radialGradient id="rosehalo"><stop offset="0" stop-color="{ROSE}" stop-opacity=".5"/><stop offset="1" stop-color="{ROSE}" stop-opacity="0"/></radialGradient>
<radialGradient id="mana"><stop offset="0" stop-color="#8f7ae0" stop-opacity=".45"/><stop offset="1" stop-color="#8f7ae0" stop-opacity="0"/></radialGradient>
<radialGradient id="moon" cx=".4" cy=".35"><stop offset="0" stop-color="#fffbe8"/><stop offset=".7" stop-color="#f4e6b0"/><stop offset="1" stop-color="#d8c27a"/></radialGradient>
<filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="2.2" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
<filter id="soft" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="6"/></filter>
</defs>"""


def sky(seed=3, n=110):
    random.seed(seed)
    dots = "".join(f'<circle cx="{random.uniform(0, W):.1f}" cy="{random.uniform(0, H):.1f}" r="{random.choice((.6, .8, 1, 1.2))}" fill="#fff" opacity="{random.uniform(.2, .65):.2f}"/>' for _ in range(n))
    return f'<rect width="{W}" height="{H}" fill="url(#sky)"/>{dots}'


def sparkle(x, y, r, op=.95, fill="#fff"):
    return (f'<path d="M{x},{y-r} L{x+r*.16},{y-r*.16} L{x+r},{y} L{x+r*.16},{y+r*.16} L{x},{y+r} L{x-r*.16},{y+r*.16} '
            f'L{x-r},{y} L{x-r*.16},{y-r*.16} Z" fill="{fill}" opacity="{op}"/>')


def star(x, y, r, state):
    """a journey star: lit (gold, haloed), next (twinkling ring), dark (a faint dot)"""
    if state == "lit":
        return f'<circle cx="{x}" cy="{y}" r="{r*2.4}" fill="url(#halo)"/>' + sparkle(x, y, r * 1.3, 1, GOLD) + sparkle(x, y, r * .7, 1, "#fffdf2")
    if state == "next":
        return (f'<circle cx="{x}" cy="{y}" r="{r*1.25}" fill="none" stroke="{GOLD}" stroke-width="1" stroke-dasharray="2 2.4"/>'
                + sparkle(x, y, r * .9, .85))
    return sparkle(x, y, r * .75, .55)


def locket(x, y, r, sel=False, inner="", glow=False):
    rim = ROSE if sel else SILVER
    g = f'<circle cx="{x}" cy="{y}" r="{r*1.7}" fill="url(#{"rosehalo" if sel else "mana"})"/>' if (sel or glow) else ""
    return (f'{g}<circle cx="{x}" cy="{y}" r="{r}" fill="#2b2068" stroke="{rim}" stroke-width="2.4"/>'
            f'<circle cx="{x}" cy="{y}" r="{r-4}" fill="none" stroke="{rim}" stroke-opacity=".45" stroke-width="1"/>{inner}')


def back(title):
    return (locket(38, 44, 20, inner=f'<path d="M41,36 l-7,8 7,8" stroke="{SILVER}" stroke-width="2.4" fill="none" stroke-linecap="round"/>')
            + t(195, 54, title, 30, TITLE, "#f4f0ff"))


def plate(y, label, gold=False, x=20, w=350):
    rim = GOLD if gold else SILVER
    return (f'<rect x="{x}" y="{y}" width="{w}" height="58" rx="29" fill="url(#{"goldplate" if gold else "plate"})" stroke="{rim}" stroke-width="3"/>'
            f'<rect x="{x+7}" y="{y+7}" width="{w-14}" height="44" rx="22" fill="none" stroke="{rim}" stroke-opacity=".35"/>'
            + locket(x + 32, y + 29, 18, inner=sparkle(x + 32, y + 29, 10, 1, GOLD if gold else "#fff"))
            + t(x + w / 2 + 10, y + 38, label, 23, TITLE, "#fde8f3"))


def cloud(x, y, w, line, size=16):
    return (f'<rect x="{x-w/2}" y="{y-17}" width="{w}" height="32" rx="16" fill="#fff" stroke="{SILVER}" stroke-width="1.2"/>'
            f'<circle cx="{x-w/2+16}" cy="{y+21}" r="4" fill="#fff"/><circle cx="{x-w/2+9}" cy="{y+29}" r="2.5" fill="#fff"/>'
            + t(x, y + 5, line, size, HAND, INK))


def emoji(x, y, e, size=18, op=1):
    return f'<text x="{x}" y="{y+size*.35}" font-family="Noto Color Emoji" font-size="{size}" text-anchor="middle" opacity="{op}">{e}</text>'


# Each journey is a star-atlas figure: a smooth curve (its faint gold drawing) with stars set along it.
# A shape is f(u) -> (x, y) in 0..1 for u in 0..1; STEPS are the five step stars' u (vow, spell, charm, charm, charm),
# FILL the small in-between stars' u. Lines join every star in u order, so the figure reads as the curve.
def _drop(u):
    a = u * 2 * math.pi
    return .5 + .5 * math.sin(a) * math.sin(a / 2) ** 1.4, (1 - math.cos(a)) / 2


def _heart(u):
    a = u * 2 * math.pi
    x, y = 16 * math.sin(a) ** 3, 13 * math.cos(a) - 5 * math.cos(2 * a) - 2 * math.cos(3 * a) - math.cos(4 * a)
    return .5 + x / 34, .42 - y / 34


def _crescent(u):
    """a true crescent: the outer circle's left edge, then the bite (a second circle) back up"""
    d, r2 = .22, .42  # the bite's centre offset and radius; the outer circle is r .5 at (.5, .5)
    ix = (d * d + .25 - r2 * r2) / (2 * d)
    a1, a2 = math.atan2(math.sqrt(.25 - ix * ix), ix), math.atan2(math.sqrt(.25 - ix * ix), ix - d)
    if u < .6:
        a = a1 + u / .6 * (2 * math.pi - 2 * a1)
        x, y = .5 * math.cos(a), .5 * math.sin(a)
    else:
        a = (2 * math.pi - a2) - (u - .6) / .4 * (2 * math.pi - 2 * a2)
        x, y = d + r2 * math.cos(a), r2 * math.sin(a)
    c, sn = math.cos(-.35), math.sin(-.35)  # tipped a little, like a resting moon
    return .5 + x * c - y * sn, .5 - (x * sn + y * c)


def _sunrise(u):
    if u < .7:  # the sun's dome, left to right
        a = math.pi - u / .7 * math.pi
        return .5 + .4 * math.cos(a), .78 - .55 * math.sin(a)
    return 1 - (u - .7) / .3, .78  # the horizon home


def _spline(P, closed=True):
    """Catmull-Rom through the hand-placed points: the figure stays soft, never a polygon"""
    n = len(P)
    def f(u):
        m = n if closed else n - 1
        x = u * m
        i = min(int(x), m - 1)
        tt = x - i
        g = lambda k: P[k % n] if closed else P[max(0, min(n - 1, k))]
        p0, p1, p2, p3 = g(i - 1), g(i), g(i + 1), g(i + 2)
        return tuple(.5 * (2 * b + (-a + c) * tt + (2 * a - 5 * b + 4 * c - d) * tt * tt + (-a + 3 * b - 3 * c + d) * tt ** 3)
                     for a, b, c, d in zip(p0, p1, p2, p3))
    return f


# a sneaker from the side: heel, sole, toe, laces, ankle
_shoe = _spline([(.1, .1), (.3, .12), (.4, .36), (.6, .5), (.86, .58), (.99, .7), (.96, .85), (.55, .88), (.12, .88), (.04, .78), (.05, .42)])
# a teacup: rim, bowl, foot, and the handle's loop on the right
_cup = _spline([(.02, .3), (.06, .55), (.18, .78), (.38, .88), (.58, .78), (.7, .55), (.74, .3), (.38, .27)])

SHAPES = {  # name, curve, closed, step u's (in walking order, rising), small stars between each pair
    "body": ("listen to your body", _drop, True, (0, .22, .5, .66, .84), 2),
    "people": ("stay close", _heart, True, (0, .2, .5, .7, .86), 2),
    "night": ("soft nights", _crescent, True, (.02, .16, .3, .44, .58), 1, 5),
    "morning": ("gentle mornings", _sunrise, False, (0, .17, .35, .53, .7), 1),
    "move": ("move a little", _shoe, True, (0, .22, .42, .6, .8), 1),
    "rest": ("rest &amp; reset", _cup, True, (0, .2, .38, .56, .74), 1),
}
STEP_NAMES = {
    "body": ("vow", "setting-up spell", "water", "eat something", "stretch"),
    "night": ("vow", "setting-up spell", "tidy one thing", "lay out clothes", "phone down"),
    "people": ("vow", "setting-up spell", "text a friend", "say hi", "call someone"),
}


def constellation(key, x, y, w, h, lit=0, mode="active", r=5, labels=False, lw=1.2):
    """mode: done (all gold), active (lit steps gold, next twinkles), open (faint, waiting to be picked)"""
    name, f, closed, steps, fill = SHAPES[key][:5]
    close_fill = SHAPES[key][5] if len(SHAPES[key]) > 5 else fill
    at = lambda u: (x + f(u)[0] * w, y + f(u)[1] * h)
    # the faint drawing behind the stars, like an old star atlas
    curve = [at(i / 120) for i in range(121 if not closed else 120)]
    d = "M" + " L".join(f"{a:.1f},{b:.1f}" for a, b in curve) + (" Z" if closed else "")
    ghost = {"done": .32, "active": .2, "open": .14}[mode]
    s = f'<path d="{d}" fill="{GOLD}" fill-opacity="{ghost*.35:.2f}" stroke="{GOLD}" stroke-opacity="{ghost:.2f}" stroke-width="3" filter="url(#soft)"/>'
    s += f'<path d="{d}" fill="none" stroke="{GOLD}" stroke-opacity="{ghost*.9:.2f}" stroke-width=".7"/>'
    if key == "morning":  # the sunrise's rays, drawing only
        for k in range(5):
            a = math.pi * (.15 + k * .175)
            s += f'<line x1="{x+w*(.5+.48*math.cos(a)):.1f}" y1="{y+h*(.78-.66*math.sin(a)):.1f}" x2="{x+w*(.5+.6*math.cos(a)):.1f}" y2="{y+h*(.78-.82*math.sin(a)):.1f}" stroke="{GOLD}" stroke-opacity="{ghost:.2f}" stroke-width="1.2" stroke-linecap="round"/>'
    if key == "rest":
        for k in range(3):
            sx = x + w * (.24 + k * .17)
            s += f'<path d="M{sx:.1f},{y+h*.24:.1f} q{-w*.06:.1f},{-h*.1:.1f} 0,{-h*.18:.1f} q{w*.06:.1f},{-h*.08:.1f} 0,{-h*.16:.1f}" stroke="{GOLD}" stroke-opacity="{ghost:.2f}" stroke-width="1.2" fill="none" stroke-linecap="round"/>'
        s += f'<ellipse cx="{x+w*.83:.1f}" cy="{y+h*.5:.1f}" rx="{w*.11:.1f}" ry="{h*.15:.1f}" fill="none" stroke="{GOLD}" stroke-opacity="{ghost*1.6:.2f}" stroke-width="2.2"/>'
        s += f'<circle cx="{x+w*.93:.1f}" cy="{y+h*.48:.1f}" r="1.6" fill="#fff" opacity=".8"/>'
        s += f'<path d="M{x+w*.02:.1f},{y+h*.95:.1f} Q{x+w*.42:.1f},{y+h*1.04:.1f} {x+w*.84:.1f},{y+h*.95:.1f}" stroke="{GOLD}" stroke-opacity="{ghost:.2f}" stroke-width="1.2" fill="none"/>'
    if key == "move":
        for k in range(3):
            lx, ly = x + w * (.42 + k * .13), y + h * (.4 + k * .065)
            s += f'<line x1="{lx-w*.04:.1f}" y1="{ly-h*.07:.1f}" x2="{lx+w*.04:.1f}" y2="{ly+h*.03:.1f}" stroke="{GOLD}" stroke-opacity="{ghost*1.4:.2f}" stroke-width="1.2" stroke-linecap="round"/>'
        s += f'<line x1="{x+w*.06:.1f}" y1="{y+h*.76:.1f}" x2="{x+w*.97:.1f}" y2="{y+h*.76:.1f}" stroke="{GOLD}" stroke-opacity="{ghost*1.2:.2f}" stroke-width="1"/>'
        for k in range(3):
            ly = y + h * (.5 + k * .12)
            s += f'<line x1="{x-w*(.22-k*.04):.1f}" y1="{ly:.1f}" x2="{x-w*.02:.1f}" y2="{ly:.1f}" stroke="{GOLD}" stroke-opacity="{ghost:.2f}" stroke-width="1.2" stroke-linecap="round"/>'
    # every star in walking order; a line lights once the step it leads to is walked
    ends = list(steps) + ([1.0] if closed else [steps[-1] + (1 - steps[-1]) * .999])
    pts = []
    for k, (u1, u2) in enumerate(zip(ends, ends[1:])):
        pts.append((u1, "step", k) if k < len(steps) else None)
        nf = close_fill if k == len(steps) - 1 and closed else fill
        pts += [(u1 + (u2 - u1) * (j + 1) / (nf + 1), "fill", None) for j in range(nf)]
    pts = [p for p in pts if p]
    if not closed:
        pts.append((1.0, "fill", None))
    col = GOLD if mode != "open" else "#d9d0ff"
    walked = lambda k: mode == "done" or (mode == "active" and k is not None and k < lit)
    reach = 1.0 if mode == "done" else (steps[lit - 1] if mode == "active" and lit > 0 else -1)
    seq = pts + ([(1.0, "fill", None)] if closed else [])
    for (u1, _, _), (u2, _, _) in zip(seq, seq[1:]):
        on = u2 <= reach + 1e-6
        (a_, b_), (c_, e_) = at(u1), at(u2)
        s += (f'<line x1="{a_:.1f}" y1="{b_:.1f}" x2="{c_:.1f}" y2="{e_:.1f}" stroke="{col}" stroke-width="{lw}" opacity="{.85 if on else .3}"'
              f'{"" if on else " stroke-dasharray=\"1.5 3.5\""}/>')
    random.seed(key)
    for u, kind, k in pts:
        px, py = at(u)
        if kind == "fill":
            s += f'<circle cx="{px:.1f}" cy="{py:.1f}" r="{random.uniform(1.1, 2.1):.1f}" fill="#fff" opacity="{.8 if mode != "open" else .45}"/>'
            continue
        st = "lit" if walked(k) else ("next" if mode == "active" and k == lit else "dark")
        s += star(px, py, r * (1.15 if k in (0, 4) else .9), st)
        if labels:
            left = f(u)[0] < .45
            s += t(px + (-1 if left else 1) * (r * 2 + 6), py + 4, f"{k+1} · {STEP_NAMES[key][k]}", 12, BODY,
                   GOLD if st == "lit" else (SILVER if st == "next" else SILVER_LO), "end" if left else "start")
    return s


# ---------------------------------------------------------------- screens

def a_sky():
    """The Charms page's sky opened up: every journey you can walk, each drawn as the thing it's about."""
    s = sky(3) + back("the night sky") + t(195, 82, "one path at a time", 13, BODY, SILVER_LO)
    s += f'<ellipse cx="195" cy="470" rx="260" ry="150" fill="url(#mana)" opacity=".5"/>'
    rows = (("body", 40, 120, 110, 120, "done", 5), ("people", 220, 125, 130, 115, "active", 2),
            ("night", 52, 330, 105, 140, "open", 0), ("morning", 215, 350, 140, 100, "open", 0))
    for key, x, y, w, h, mode, lit in rows:
        s += constellation(key, x, y, w, h, lit, mode, r=5.5 if mode != "open" else 4.5)
        nm = SHAPES[key][0]
        sub = {"done": "learned by heart ✦", "active": "on our path · 2 of 5", "open": "tap to look closer"}[mode]
        cx, ly = x + w / 2, y + h + 34
        s += t(cx, ly, nm, 19, HAND, GOLD if mode != "open" else "#d9d0ff") + t(cx, ly + 18, sub, 11.5, BODY, SILVER_LO if mode == "open" else ROSE)
    # the one "next" hint (#1131 rule 1): no locked constellations drawn, just a wisp
    s += f'<path d="M290,560 q20,-14 40,-4 q18,10 34,-6" stroke="#cfc6ff" stroke-opacity=".3" stroke-dasharray="1 5" fill="none"/>'
    s += t(325, 590, "at level 6, more stars ✦", 11.5, BODY, SILVER_LO)
    # her, lying on her tummy on a crescent moon, pointing up
    s += (f'<path d="M70,760 a95,95 0 0 0 190,0 a80,70 0 0 1 -190,0 z" fill="url(#moon)" opacity=".95"/>'
          f'<path d="M70,760 a95,95 0 0 0 190,0" fill="none" stroke="#fff6cf" stroke-width="1.2" opacity=".7"/>')
    s += img("bumbleina/chibi/focus-setup-girl.png", 112, 618, 110, 150)
    s += cloud(268, 640, 190, "which stars shall we follow?", 15)
    s += sparkle(48, 700, 6) + sparkle(352, 760, 5) + sparkle(330, 700, 3.5)
    return s


def b_card():
    """Tapping a faint constellation: it swims up big, each star labelled with what it'll ask of you."""
    s = sky(5) + f'<rect width="{W}" height="{H}" fill="#0b0720" opacity=".55"/>'
    s += f'<rect x="18" y="96" width="354" height="700" rx="26" fill="#1f1650" fill-opacity=".94" stroke="#c9b8ff" stroke-width="2.4"/>'
    s += f'<rect x="18" y="96" width="354" height="700" rx="26" fill="none" stroke="#c9b8ff" stroke-opacity=".16" stroke-width="10"/>'
    for cx, cy in ((24, 102), (366, 102), (24, 790), (366, 790)):
        s += sparkle(cx, cy, 8)
    s += t(195, 150, "soft nights", 34, TITLE, "#fbf3ff") + t(195, 178, "wind down for sleep", 16, HAND, ROSE)
    s += f'<circle cx="190" cy="350" r="150" fill="url(#mana)" opacity=".7"/>'
    s += constellation("night", 150, 215, 135, 300, 0, "active", r=7, labels=True, lw=1.4)
    # what you'll get, as tiny charm tokens
    s += t(195, 588, "it brings three charms", 13, BODY, SILVER_LO)
    for i, (e, n) in enumerate((("🧺", "tidy one thing"), ("👕", "lay out clothes"), ("📵", "phone down"))):
        x = 85 + i * 110
        s += locket(x, 628, 22, inner=emoji(x, 628, e, 20)) + t(x, 668, n, 11.5, BODY, SILVER)
    s += t(195, 700, "about 2 weeks · missed days wait for you", 12.5, BODY, SILVER_LO)
    s += plate(720, "begin this path", gold=True, x=40, w=310)
    s += t(195, 820, "not yet", 14, BODY, SILVER_LO)
    return s


def c_vow(fill=.62):
    """The vow: hold the star, and the promise writes itself in her handwriting while you hold."""
    s = sky(7) + back("a promise")
    s += constellation("night", 135, 96, 120, 170, 0, "active", r=4.5, lw=1)
    vow, done = "i'll let the day end", 13  # letters written so far
    # her paper: the vow in ink, the nib sparkling where the ink is up to
    s += f'<g transform="rotate(-2 195 360)"><rect x="46" y="300" width="298" height="120" rx="10" fill="#c9b8ff" opacity=".35" filter="url(#soft)"/><rect x="46" y="300" width="298" height="120" rx="10" fill="url(#paper)" opacity=".93"/>'
    s += f'<path d="M46,330 h298 M46,360 h298 M46,390 h298" stroke="#8f80c4" stroke-opacity=".45" stroke-width=".8"/>'
    s += t(195, 345, "tonight and after,", 18, HAND, "#6a5a9a")
    s += t(68, 382, vow[:done], 30, HAND, INK, "start") + t(68, 382, vow, 30, HAND, INK, "start", 'opacity=".1"')
    s += sparkle(248, 362, 9, 1, GOLD) + sparkle(258, 352, 4) + "</g>"
    # the hold star: a gold ring fills round it; the closer to full, the brighter
    cx, cy, R = 195, 560, 70
    a = -math.pi / 2 + fill * 2 * math.pi
    ex, ey = cx + R * math.cos(a), cy + R * math.sin(a)
    s += f'<circle cx="{cx}" cy="{cy}" r="{R*1.8}" fill="url(#halo)" opacity="{.4+fill*.6:.2f}"/>'
    s += f'<circle cx="{cx}" cy="{cy}" r="{R}" fill="#241a5a" stroke="#5a4a8a" stroke-width="6"/>'
    s += f'<path d="M{cx},{cy-R} A{R},{R} 0 {1 if fill > .5 else 0} 1 {ex:.1f},{ey:.1f}" stroke="{GOLD}" stroke-width="6" fill="none" stroke-linecap="round" filter="url(#glow)"/>'
    s += sparkle(cx, cy, 34, 1, GOLD) + sparkle(cx, cy, 17, 1, "#fffdf2") + sparkle(ex, ey, 9)
    # a fingertip on it
    s += f'<ellipse cx="{cx+8}" cy="{cy+50}" rx="22" ry="30" fill="#ffe0d2" opacity=".18"/>'
    s += t(195, 670, "keep holding…", 17, HAND, GOLD)
    s += img("bumbleina/chibi/reunion-girl.png", 260, 660, 110, 150)
    s += cloud(150, 728, 200, "i'll hold the other end ✨", 15)
    return s


def d_spell():
    """The very first journey's setting-up spell: three little jobs, and the last one is flipping her over."""
    s = sky(11) + back("setting-up spell")
    s += constellation("body", 150, 80, 90, 100, 1, "active", r=4, lw=1)
    # the spell circle, small: ten stars, three lit
    cx, cy, R = 195, 262, 62
    s += f'<circle cx="{cx}" cy="{cy}" r="{R+18}" fill="url(#mana)"/>'
    s += f'<circle cx="{cx}" cy="{cy}" r="{R}" fill="#1f1650" stroke="{SILVER}" stroke-width="2"/>'
    for i in range(10):
        a = -math.pi / 2 + i * math.pi / 5
        x, y = cx + (R + 12) * math.cos(a), cy + (R + 12) * math.sin(a)
        s += sparkle(x, y, 6, 1, GOLD) if i < 3 else f'<circle cx="{x:.1f}" cy="{y:.1f}" r="2" fill="#fff" opacity=".45"/>'
    s += t(cx, cy + 10, "7:12", 34, TITLE, "#fbf3ff") + t(cx, cy + 32, "10 min", 12, BODY, SILVER_LO)
    # the little jobs, on a slip of paper pinned with a star
    s += f'<g transform="rotate(1.5 195 470)"><rect x="40" y="370" width="310" height="196" rx="8" fill="#c9b8ff" opacity=".35" filter="url(#soft)"/><rect x="40" y="370" width="310" height="196" rx="8" fill="url(#paper)" opacity=".93"/>'
    s += sparkle(195, 372, 10, 1, GOLD) + t(195, 404, "little jobs, just once", 19, HAND, "#5a4a8a")
    jobs = (("💧", "fill a water bottle, keep it near", True), ("🍎", "a snack where you can see it", True), ("📱", "turn me face-down", False))
    for i, (e, n, done) in enumerate(jobs):
        y = 438 + i * 42
        moon = (f'<circle cx="70" cy="{y}" r="11" fill="url(#moon)"/>' + sparkle(70, y, 5, 1, "#fff")) if done else \
               f'<circle cx="70" cy="{y}" r="11" fill="none" stroke="#6a5a9a" stroke-width="1.6"/><path d="M66,{y-10} a11,11 0 0 0 0,20 a8,9 0 0 1 0,-20" fill="#d9cdea"/>'
        s += moon + emoji(98, y, e, 16) + t(116, y + 6, n, 16, HAND, INK if not done else "#6a5a9a", "start",
                                             'text-decoration="line-through"' if done else "")
    s += f'<path d="M320,522 q8,-8 0,-16 m0,16 q-8,8 0,16" stroke="{ROSE}" stroke-width="2" fill="none"/>'  # a little flip arrow
    s += "</g>"
    # a ticked job's star mote, flying up to the constellation's second star
    s += f'<path d="M110,478 C60,380 90,190 175,150" stroke="{GOLD}" stroke-opacity=".5" stroke-width="1" stroke-dasharray="1 4" fill="none"/>'
    for k, (x, y) in enumerate(((96, 420), (82, 330), (104, 240))):
        s += sparkle(x, y, 3 + k * 1.5, .5 + k * .2, GOLD)
    s += img("bumbleina/chibi/focus-run-girl.png", 40, 600, 120, 170)
    s += cloud(250, 640, 210, "turn me over, i'll keep time ✨", 15)
    s += f'<g opacity=".9">{locket(165, 790, 22, inner=t(165, 795, "❚❚", 12))}{locket(225, 790, 22, inner=t(225, 795, "✓", 16))}</g>'
    return s


def e_end():
    """The last star lights: the dots join into the picture they always were, and it stays in your sky."""
    s = sky(13, 150) + f'<circle cx="195" cy="300" r="230" fill="url(#halo)" opacity=".35"/>'
    s += t(195, 70, "soft nights", 36, TITLE, "#fbf3ff") + t(195, 100, "learned by heart", 17, HAND, GOLD)
    s += constellation("night", 95, 140, 200, 300, 5, "done", r=8, lw=2.2)
    # the picture fills in, faint, inside the lines: a crescent moon with a nightcap
    s += emoji(250, 170, "🌟", 22) + sparkle(110, 150, 6) + sparkle(300, 330, 5) + sparkle(80, 420, 4)
    s += img("bumbleina/chibi/bloom-girl.png", 135, 470, 120, 165)
    s += cloud(195, 470, 230, "we did it! it's ours forever ✨", 15)
    s += t(195, 668, "your three charms stay on your garland", 13, BODY, SILVER)
    s += plate(712, "lovely!", gold=True, x=50, w=290)
    s += t(195, 806, "pick our next stars ✦", 14, BODY, ROSE)
    return s


def f_mood():
    """FocusSetup, top: an opt-in 'how are you?' as three little moons. Sad lifts 'text a friend' to the top."""
    s = sky(17) + back("focus") + t(195, 100, "how's your moon today?", 17, HAND, "#d9d0ff")
    faces = (("okay", 92, "full"), ("tired", 195, "sleepy"), ("sad", 298, "rain"))
    for name, x, kind in faces:
        sel = kind == "rain"
        y = 150
        s += f'<circle cx="{x}" cy="{y}" r="40" fill="url(#{"rosehalo" if sel else "mana"})"/>'
        if kind == "full":
            s += f'<circle cx="{x}" cy="{y}" r="24" fill="url(#moon)"/>' + t(x, y + 6, "◡", 14, BODY, "#8a6a3a")
            s += f'<circle cx="{x-8}" cy="{y-4}" r="2" fill="#8a6a3a"/><circle cx="{x+8}" cy="{y-4}" r="2" fill="#8a6a3a"/>'
        elif kind == "sleepy":  # a crescent in a nightcap, eyes shut
            s += f'<path d="M{x+6},{y-24} a24,24 0 1 0 0,48 a18,22 0 0 1 0,-48z" fill="url(#moon)"/>'
            s += f'<path d="M{x-2},{y-26} l18,-14 l6,18 z" fill="#8f7ae0"/><circle cx="{x+16}" cy="{y-40}" r="3.5" fill="#fff"/>'
            s += f'<path d="M{x-14},{y-2} q4,3 8,0" stroke="#8a6a3a" stroke-width="1.6" fill="none"/>' + t(x + 26, y - 8, "z", 13, HAND, SILVER)
        else:  # a moon peeking under a tiny rain cloud
            s += f'<circle cx="{x}" cy="{y+6}" r="20" fill="url(#moon)"/>'
            s += f'<circle cx="{x-7}" cy="{y+8}" r="1.8" fill="#8a6a3a"/><circle cx="{x+7}" cy="{y+8}" r="1.8" fill="#8a6a3a"/>'
            s += f'<path d="M{x-5},{y+19} q5,-4 10,0" stroke="#8a6a3a" stroke-width="1.5" fill="none"/><path d="M{x+9},{y+11} q1,4 0,5" stroke="{SKY}" stroke-width="1.6" fill="none"/>'
            s += f'<ellipse cx="{x}" cy="{y-16}" rx="24" ry="11" fill="#c9c0ee"/><circle cx="{x-10}" cy="{y-22}" r="9" fill="#c9c0ee"/><circle cx="{x+8}" cy="{y-24}" r="11" fill="#c9c0ee"/>'
            for dx in (-12, 0, 12):
                s += f'<path d="M{x+dx},{y-4} l-2,6" stroke="{SKY}" stroke-width="1.6" stroke-linecap="round"/>'
        if sel:
            s += f'<circle cx="{x}" cy="{y}" r="34" fill="none" stroke="{ROSE}" stroke-width="2"/>'
        s += t(x, y + 54, name, 13, BODY, ROSE if sel else SILVER_LO)
    s += img("bumbleina/chibi/focus-setup-girl.png", 34, 236, 110, 150)
    s += cloud(250, 270, 220, "aw. i'm right here with you 💗", 15)
    # the spell dial (as today), condensed
    s += f'<circle cx="195" cy="480" r="80" fill="#1f1650" stroke="{SILVER}" stroke-width="2"/>' + t(195, 490, "25", 44, TITLE, "#fbf3ff") + t(195, 514, "min", 12, BODY, SILVER_LO)
    # this session's break list: people charms rise to the top, with a rose glow
    s += t(195, 604, "on our break", 13, BODY, SILVER_LO)
    for i, (e, n, lift) in enumerate((("💬", "text a friend", True), ("👋", "say hi", True), ("💧", "water", False), ("🤸", "stretch", False))):
        x = 75 + i * 80
        s += locket(x, 646, 24, sel=lift, inner=emoji(x, 646, e, 20)) + t(x, 688, n, 11.5, BODY, ROSE if lift else SILVER)
        if lift:
            s += f'<path d="M{x+20},{632} l5,-8 l5,8" stroke="{ROSE}" stroke-width="1.6" fill="none"/>'
    s += plate(722, "begin")
    return s


def g_all():
    """All six figures side by side, every star lit, to judge the shapes."""
    s = sky(19) + t(195, 56, "all six paths", 30, TITLE, "#f4f0ff")
    for i, key in enumerate(("body", "people", "night", "morning", "move", "rest")):
        cx, cy = 100 + (i % 2) * 190, 110 + (i // 2) * 240
        s += constellation(key, cx - 60, cy + 10, 120, 140 if key not in ("morning", "move") else 110, 5, "done", r=5)
        s += t(cx, cy + 190, SHAPES[key][0], 19, HAND, GOLD)
    return s


if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    FC = os.path.join(OUT, "fonts.conf")
    with open(FC, "w") as f:
        f.write(f'<?xml version="1.0"?><fontconfig><dir>{ROOT}/app/fonts</dir><include ignore_missing="yes">/etc/fonts/fonts.conf</include></fontconfig>')
    env = dict(os.environ, FONTCONFIG_FILE=FC)
    for fn, name in ((a_sky, "1-night-sky"), (b_card, "2-journey-card"), (c_vow, "3-vow-hold"),
                     (d_spell, "4-setting-up-spell"), (e_end, "5-the-ending"), (f_mood, "6-mood-moons"), (g_all, "7-all-six")):
        p = os.path.join(OUT, name)
        with open(p + ".svg", "w") as f:
            f.write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">{DEFS}{fn()}</svg>')
        with open(p + ".html", "w") as f:
            f.write(f'<html><body style="margin:0;background:#120d33"><img src="{name}.svg" style="width:{W}px;height:{H}px;display:block"></body></html>')
        subprocess.run(["chromium", "--headless", "--disable-gpu", "--hide-scrollbars", f"--window-size={W},{H}", "--force-device-scale-factor=1.5",
                        "--allow-file-access-from-files", f"--screenshot={p}.png", "file://" + p + ".html"], check=True, env=env, capture_output=True)
        os.remove(p + ".svg"); os.remove(p + ".html")
    os.remove(FC)
