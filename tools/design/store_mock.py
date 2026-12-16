"""#1256 store mocks, round 1: standalone SVG sketches (no game code). Mock px = 390x844, rendered at 1.5x.
Usage: python3 tools/design/store_mock.py OUTDIR   (needs rsvg-convert; fonts come from app/fonts)"""
import base64, math, os, random, subprocess, sys

OUT = os.path.abspath(sys.argv[1])
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
ART = os.path.join(ROOT, "app/art")
W, H = 390, 844
SILVER, SILVER_LO, ROSE, GOLD, CREAM, INK = "#e4defa", "#9c91d4", "#f6a8cc", "#ffd98a", "#fff6d8", "#3a2a5a"
TITLE, BODY, HAND = "Mystery Quest", "Grandstander", "Schoolbell"


def png(rel):
    with open(os.path.join(ART, rel), "rb") as f:
        return "data:image/png;base64," + base64.b64encode(f.read()).decode()


def img(rel, x, y, w, h, extra=""):
    return f'<image href="{png(rel)}" x="{x}" y="{y}" width="{w}" height="{h}" preserveAspectRatio="xMidYMid meet" {extra}/>'


def t(x, y, s, size=14, font=BODY, fill=SILVER, anchor="middle", extra=""):
    return f'<text x="{x}" y="{y}" font-family="{font}" font-size="{size}" fill="{fill}" text-anchor="{anchor}" {extra}>{s}</text>'


DEFS = f"""<defs>
<linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#191341"/><stop offset=".55" stop-color="#2a1c63"/><stop offset="1" stop-color="#1d1548"/></linearGradient>
<linearGradient id="plate" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#5a4596"/><stop offset="1" stop-color="#2f2268"/></linearGradient>
<linearGradient id="paper" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fffaf0"/><stop offset="1" stop-color="#f6e9cf"/></linearGradient>
<linearGradient id="water" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#3b5fb0"/><stop offset="1" stop-color="#1b2466"/></linearGradient>
<radialGradient id="halo"><stop offset="0" stop-color="{GOLD}" stop-opacity=".55"/><stop offset="1" stop-color="{GOLD}" stop-opacity="0"/></radialGradient>
<radialGradient id="rosehalo"><stop offset="0" stop-color="{ROSE}" stop-opacity=".5"/><stop offset="1" stop-color="{ROSE}" stop-opacity="0"/></radialGradient>
<radialGradient id="mana"><stop offset="0" stop-color="#8f7ae0" stop-opacity=".45"/><stop offset="1" stop-color="#8f7ae0" stop-opacity="0"/></radialGradient>
<filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="2.2" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
<filter id="soft" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="6"/></filter>
<filter id="dark"><feColorMatrix type="matrix" values="0 0 0 0 .13  0 0 0 0 .1  0 0 0 0 .3  0 0 0 .92 0"/></filter>
</defs>"""


def sky(seed=3):
    random.seed(seed)
    dots = "".join(f'<circle cx="{random.uniform(0, W):.1f}" cy="{random.uniform(0, H):.1f}" r="{random.choice((.6, .8, 1, 1.2))}" fill="#fff" opacity="{random.uniform(.25, .7):.2f}"/>' for _ in range(90))
    return f'<rect width="{W}" height="{H}" fill="url(#sky)"/>{dots}'


def sparkle(x, y, r, op=.95):
    """thin white cross: a sparkle, never starshine (#601)"""
    return (f'<path d="M{x},{y-r} L{x+r*.16},{y-r*.16} L{x+r},{y} L{x+r*.16},{y+r*.16} L{x},{y+r} L{x-r*.16},{y+r*.16} '
            f'L{x-r},{y} L{x-r*.16},{y-r*.16} Z" fill="#fff" opacity="{op}"/>')


def shard(x, y, r, halo=False):
    """#444 star shard: fat four-point gold star, cream facets, thin rim"""
    ri = r * .42
    pts = []
    for i in range(8):
        a = -math.pi / 2 + i * math.pi / 4
        rr = r if i % 2 == 0 else ri
        pts.append((x + rr * math.cos(a), y + rr * math.sin(a)))
    p = " ".join(f"{a:.2f},{b:.2f}" for a, b in pts)
    fac = "".join(f'<polygon points="{x},{y} {pts[i][0]:.2f},{pts[i][1]:.2f} {pts[(i+1)%8][0]:.2f},{pts[(i+1)%8][1]:.2f}" fill="{CREAM}"/>' for i in (0, 2, 4, 6))
    h = f'<circle cx="{x}" cy="{y}" r="{r*2.2}" fill="url(#halo)"/>' if halo else ""
    return f'{h}<polygon points="{p}" fill="{GOLD}" stroke="#fffdfa" stroke-width="{max(.6, r*.08):.2f}"/>{fac}'


def locket(x, y, r, sel=False, inner="", glow=False):
    rim = ROSE if sel else SILVER
    g = f'<circle cx="{x}" cy="{y}" r="{r*1.7}" fill="url(#{"rosehalo" if sel else "mana"})"/>' if (sel or glow) else ""
    return (f'{g}<circle cx="{x}" cy="{y}" r="{r}" fill="#2b2068" stroke="{rim}" stroke-width="2.4"/>'
            f'<circle cx="{x}" cy="{y}" r="{r-4}" fill="none" stroke="{rim}" stroke-opacity=".45" stroke-width="1"/>{inner}')


def card(x, y, w, h, sel=False, fill="#271d63"):
    rim = ROSE if sel else SILVER
    s = (f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="14" fill="{fill}" fill-opacity=".85" stroke="{rim}" stroke-width="2.2"/>'
         f'<rect x="{x+5}" y="{y+5}" width="{w-10}" height="{h-10}" rx="10" fill="none" stroke="{rim}" stroke-opacity=".4" stroke-width="1"/>')
    for cx, cy in ((x, y), (x + w, y), (x, y + h), (x + w, y + h)):
        s += sparkle(cx, cy, 7)
    if sel:
        s = f'<rect x="{x-6}" y="{y-6}" width="{w+12}" height="{h+12}" rx="18" fill="{ROSE}" opacity=".18" filter="url(#soft)"/>' + s
    return s


def plate(y, label, tag=None, emblem="star"):
    s = (f'<rect x="20" y="{y}" width="350" height="58" rx="29" fill="url(#plate)" stroke="{SILVER}" stroke-width="3"/>'
         f'<rect x="27" y="{y+7}" width="336" height="44" rx="22" fill="none" stroke="{SILVER}" stroke-opacity=".35"/>'
         + locket(52, y + 29, 18, inner=shard(52, y + 29, 9) if emblem == "shard" else sparkle(52, y + 29, 10))
         + t(205, y + 37, label, 22, TITLE, "#fde8f3"))
    if tag:  # pretend price: a cream handwritten tag on a thread off the plate's end
        s += (f'<path d="M352,{y+48} q4,14 -4,24" stroke="{SILVER}" stroke-width="1" fill="none"/>'
              f'<g transform="rotate(-8 330 {y+80})"><rect x="300" y="{y+70}" width="62" height="22" rx="4" fill="url(#paper)"/>'
              f'<circle cx="355" cy="{y+81}" r="2" fill="#c9b78f"/>{t(327, y+86, tag, 14, HAND, INK)}</g>')
    return s


ROOMS = ("dress up", "charms", "well", "starlight")


def room_icon(i, x, y, c):
    st = f'stroke="{c}" stroke-width="1.8" fill="none" stroke-linecap="round" stroke-linejoin="round"'
    if i == 0:  # hanger
        return f'<path d="M{x},{y-6} a4,4 0 1 1 4,-4 M{x},{y-6} v3 l-11,8 h22 z" {st}/>'
    if i == 1:  # a charm on its ring
        return f'<circle cx="{x}" cy="{y-8}" r="3" {st}/><path d="M{x},{y-5} l7,6 -7,9 -7,-9 z" {st}/>'
    if i == 2:  # well
        return (f'<path d="M{x-8},{y-9} h16 M{x-6},{y-9} v8 M{x+6},{y-9} v8 M{x},{y-9} v4" {st}/>'
                f'<ellipse cx="{x}" cy="{y}" rx="9" ry="3" {st}/><path d="M{x-9},{y} v7 q9,5 18,0 v-7" {st}/>')
    return (f'<path d="M{x-10},{y+7} Q{x-2},{y-6} {x+10},{y-6}" stroke="{c}" stroke-width="1.2" fill="none" stroke-dasharray="2 2"/>'
            + sparkle(x - 10, y + 7, 4.5) + sparkle(x, y - 2, 5.5) + sparkle(x + 10, y - 6, 4.5))


def header(purse="160", room=0):
    s = (locket(38, 44, 20, inner=f'<path d="M41,36 l-7,8 7,8" stroke="{SILVER}" stroke-width="2.4" fill="none" stroke-linecap="round"/>')
         + t(195, 52, "the shop", 28, TITLE, "#f4f0ff")
         + f'<rect x="300" y="30" width="78" height="30" rx="15" fill="#2b2068" stroke="{SILVER}" stroke-opacity=".6"/>'
         + shard(318, 45, 9) + t(366, 51, purse, 16, BODY, GOLD, "end"))
    for i, name in enumerate(ROOMS):
        x = 69 + i * 84
        s += locket(x, 104, 21, sel=i == room, inner=room_icon(i, x, 106, ROSE if i == room else SILVER))
        s += t(x, 140, name, 11.5, BODY, ROSE if i == room else SILVER_LO)
    return s


def svg(body, name):
    doc = f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">{DEFS}{body}</svg>'
    p = os.path.join(OUT, name)
    with open(p + ".svg", "w") as f:
        f.write(doc)
    env = dict(os.environ, FONTCONFIG_FILE=FC)
    subprocess.run(["rsvg-convert", "-z", "1.5", "-o", p + ".png", p + ".svg"], check=True, env=env)
    os.remove(p + ".svg")


def record(x, y, r, rune="#f6a8cc"):
    g = "".join(f'<circle cx="{x}" cy="{y}" r="{r*k:.1f}" fill="none" stroke="#5a4a8a" stroke-width=".8"/>' for k in (.55, .7, .85))
    return (f'<circle cx="{x}" cy="{y}" r="{r}" fill="#171033" stroke="{SILVER}" stroke-width="1.6"/>{g}'
            f'<circle cx="{x}" cy="{y}" r="{r*.34}" fill="{rune}"/>{sparkle(x, y, r*.22)}')


def charm(kind, x, y, r):
    if kind == "comet":
        return (f'<path d="M{x-r*2.2},{y+r*1.3} Q{x-r},{y+r*.4} {x},{y}" stroke="#bfe6ff" stroke-width="{r*.7}" stroke-linecap="round" opacity=".55" fill="none"/>'
                f'<circle cx="{x}" cy="{y}" r="{r}" fill="#9fd8ff" stroke="#fff" stroke-width="1.4"/>' + sparkle(x - r * .3, y - r * .3, r * .5))
    if kind == "rainbow":
        cs = ("#ff9fb8", "#ffd98a", "#a8f0c0", "#9fd0ff", "#c9a8ff")
        return "".join(f'<circle cx="{x}" cy="{y}" r="{r*(1-i*.18):.1f}" fill="{c}"/>' for i, c in enumerate(cs)) + f'<circle cx="{x}" cy="{y}" r="{r}" fill="none" stroke="#fff" stroke-width="1.4"/>'
    pts = " ".join(f"{x + (r if i % 2 == 0 else r*.5)*math.cos(-math.pi/2+i*math.pi/5):.1f},{y + (r if i % 2 == 0 else r*.5)*math.sin(-math.pi/2+i*math.pi/5):.1f}" for i in range(10))
    return f'<polygon points="{pts}" fill="#ffb3d1" stroke="#fff" stroke-width="1.4" stroke-linejoin="round"/>' + sparkle(x, y, r * .45)


def tab_icon(i, x, y, c):
    st = f'stroke="{c}" stroke-width="1.5" fill="none" stroke-linejoin="round" stroke-linecap="round"'
    return (f'<path d="M{x-3},{y-8} l-3,3 2,3 -4,10 h16 l-4,-10 2,-3 -3,-3 q-3,3 -6,0" {st}/>',            # a dress
            f'<path d="M{x},{y} l-8,-5 v10 z M{x},{y} l8,-5 v10 z" {st}/><circle cx="{x}" cy="{y}" r="2" fill="{c}"/>',  # a bow
            f'<path d="M{x-4},{y+6} v-12 l9,-2 v11" {st}/><circle cx="{x-6}" cy="{y+6}" r="2.5" fill="{c}"/><circle cx="{x+3}" cy="{y+4}" r="2.5" fill="{c}"/>',
            f'<path d="M{x},{y-10} v3" {st}/><path d="M{x-6},{y-7} h12 l-2,12 h-8 z" {st}/><path d="M{x},{y+5} v3" {st}/>',  # a lantern
            f'<rect x="{x-7}" y="{y-3}" width="14" height="10" {st}/><path d="M{x-8},{y-6} h16 v3 h-16 z M{x},{y-6} v13 M{x},{y-6} q-6,-6 -6,0 M{x},{y-6} q6,-6 6,0" {st}/>')[i]


# --- A. dress up · sets: the founder's pack ("first light") on the stage -------------------------------------------
def frame_sets():
    s = sky() + header(room=0)
    s += f'<circle cx="195" cy="300" r="150" fill="url(#mana)"/>'
    s += f'<ellipse cx="195" cy="390" rx="118" ry="20" fill="#3a2d78" stroke="{SILVER}" stroke-width="2"/><ellipse cx="195" cy="390" rx="92" ry="13" fill="none" stroke="{SILVER}" stroke-opacity=".5"/>'
    s += img("bumbleina/chibi/main-girl.png", 128, 178, 134, 200)
    s += f'<path d="M318,160 v36" stroke="{SILVER}" stroke-width="1"/>' + img("decor/star-lantern.png", 292, 190, 52, 90)
    s += record(84, 320, 34) + sparkle(110, 286, 6)
    s += t(195, 438, "first light", 26, TITLE, "#f4f0ff")
    s += t(195, 460, "or light each piece with starshine", 12.5, BODY, SILVER_LO)
    tabs = ("outfits", "hair", "music", "decor", "sets")
    for i, name in enumerate(tabs):
        x = 55 + i * 70
        s += locket(x, 494, 17, sel=i == 4, inner=tab_icon(i, x, 494, ROSE if i == 4 else SILVER))
        s += t(x, 525, name, 11.5, BODY, ROSE if i == 4 else SILVER_LO)
    sets = (("first light", "$0.99", ("bumbleina/chibi/main-girl.png", "decor/star-lantern.png"), "#f6a8cc", True),
            ("rainy day", "$0.99", ("bumbleina/chibi/garden-girl.png", "decor/paper-lantern.png"), "#9fd0ff", False),
            ("tea party", "$0.99", ("bumbleina/chibi/feed-girl.png", "decor/curtains.png"), "#a8f0c0", False))
    for i, (nm, pr, (a, b), rune, sel) in enumerate(sets):
        x = 16 + i * 122
        s += card(x, 544, 114, 150, sel)
        s += img(a, x + 8, 556, 58, 78) + img(b, x + 66, 566, 38, 58) + record(x + 74, 626, 13, rune)
        s += t(x + 57, 660, nm, 13, BODY, "#f4f0ff") + t(x + 57, 680, pr, 13, BODY, GOLD)
        if sel:
            s += f'<g transform="rotate(6 {x+96} 552)"><rect x="{x+70}" y="540" width="48" height="18" rx="3" fill="url(#paper)"/>{t(x+94, 553, "just once", 11, HAND, INK)}</g>'
    s += plate(726, "get it · $0.99", "pretend")
    return s


# --- B. the purse opens: starshine jars on a shelf ----------------------------------------------------------------------
def jar(x, y, w, h, n, seed):
    random.seed(seed)
    neck = w * .5
    s = f'<ellipse cx="{x}" cy="{y+h*.55}" rx="{w*.9}" ry="{h*.6}" fill="url(#halo)"/>'
    body = f'M{x-neck/2},{y} v{h*.14} q{-(w-neck)/2},{h*.06} {-(w-neck)/2},{h*.22} v{h*.52} q0,{h*.12} {w*.12},{h*.12} h{w*.76} q{w*.12},0 {w*.12},{-h*.12} v{-h*.52} q0,{-h*.16} {-(w-neck)/2},{-h*.22} v{-h*.14} z'
    s += f'<path d="{body}" fill="#3a2f7a" fill-opacity=".55" stroke="{SILVER}" stroke-width="2"/>'
    for _ in range(n):
        s += shard(x + random.uniform(-w * .36, w * .36), y + h * random.uniform(.5, .9), random.uniform(3.5, 6.5))
    s += f'<rect x="{x-neck/2-3}" y="{y-6}" width="{neck+6}" height="8" rx="3" fill="#c9b78f" stroke="{SILVER}" stroke-width="1"/>'
    s += f'<path d="M{x-w*.34},{y+h*.42} q-3,{h*.2} 0,{h*.36}" stroke="#fff" stroke-opacity=".5" stroke-width="2" fill="none"/>'
    return s


def frame_purse():
    s = sky() + header(room=0)
    s += f'<rect width="{W}" height="{H}" fill="#0d0a24" opacity=".6"/>'
    s += card(18, 150, 354, 560, fill="#241a5c")
    s += f'<path d="M339,62 L339,150" stroke="{GOLD}" stroke-opacity=".5" stroke-dasharray="2 4"/>'
    s += t(195, 196, "starshine", 26, TITLE, "#f4f0ff")
    s += shard(195, 228, 9, halo=True)
    packs = (("a pinch", 80, "$0.99", 6), ("a vial", 450, "$0.99", 12), ("a jar", 950, "$0.99", 20), ("a lantern", 2000, "$0.99", 32))
    for i, (nm, n, pr, k) in enumerate(packs):
        cx, base = (110, 280)[i % 2], (392, 600)[i // 2]
        sz = (.7, .85, 1.0, 1.15)[i]
        w, h = 74 * sz, 110 * sz
        s += f'<path d="M{cx-70},{base+2} h140" stroke="{SILVER}" stroke-width="2.4"/>' + jar(cx, base - h, w, h, k, i)
        s += f'<path d="M{cx+w*.25},{base-h-2} q14,10 12,26" stroke="{SILVER}" stroke-width="1" fill="none"/>'
        s += f'<g transform="rotate(-7 {cx+46} {base-h+34})"><rect x="{cx+22}" y="{base-h+22}" width="50" height="22" rx="4" fill="url(#paper)"/>{t(cx+47, base-h+38, pr, 14, HAND, INK)}</g>'
        s += t(cx, base + 26, nm, 14, BODY, "#f4f0ff") + shard(cx - 22, base + 44, 6) + t(cx - 12, base + 49, str(n), 14, BODY, GOLD, "start")
    s += t(195, 688, "melt crystals in the caves for more", 12, BODY, SILVER_LO)
    return s


# --- C. the pretend checkout: cream paper, hold to buy --------------------------------------------------------------
def frame_checkout():
    s = sky() + header(room=0) + f'<rect width="{W}" height="{H}" fill="#0d0a24" opacity=".72"/>'
    s += f'<g transform="rotate(-1.5 195 470)"><rect x="40" y="250" width="310" height="380" rx="10" fill="url(#paper)" stroke="#e8d7b0" stroke-width="2"/>'
    s += f'<path d="M40,276 h310 M40,604 h310" stroke="#e0c99c" stroke-dasharray="3 5"/>'
    s += t(195, 312, "a jar of starshine", 24, TITLE, INK)
    s += jar(195, 352, 90, 132, 22, 7)
    s += shard(168, 520, 9) + t(184, 527, "950", 22, BODY, "#b07a1a", "start")
    s += t(195, 572, "$0.99", 34, HAND, INK)
    s += t(195, 596, "pretend · no real money moves", 12, BODY, "#8a7a9a") + "</g>"
    s += locket(330, 240, 16, inner=f'<path d="M324,234 l12,12 M336,234 l-12,12" stroke="{SILVER}" stroke-width="2"/>')
    s += plate(670, "hold to buy")
    s += f'<circle cx="52" cy="699" r="22" fill="none" stroke="{ROSE}" stroke-width="3.5" stroke-dasharray="{2*math.pi*22*.62:.1f} 200" transform="rotate(-90 52 699)" filter="url(#glow)"/>'
    return s


# --- D. thank you: she pops up, shards pour into the purse ----------------------------------------------------------
def frame_thanks():
    s = sky() + header(purse="742", room=0) + f'<rect width="{W}" height="{H}" fill="#0d0a24" opacity=".5"/>'
    s += f'<circle cx="195" cy="470" r="170" fill="{CREAM}" opacity=".14" filter="url(#soft)"/><circle cx="195" cy="470" r="120" fill="none" stroke="{GOLD}" stroke-width="2.5" opacity=".7"/>'
    s += img("bumbleina/chibi/focus-done-girl.png", 120, 380, 150, 200)
    s += (f'<path d="M110,330 q-6,-40 40,-44 q16,-30 56,-18 q40,-16 60,14 q40,2 30,40 q10,30 -30,34 h-120 q-40,-4 -36,-26 z" fill="#fff" stroke="{SILVER}" stroke-width="1.5"/>'
          + t(195, 330, "thank you!!", 24, HAND, INK))
    random.seed(4)
    for i in range(12):  # shards arc from the jar's spot up into the purse
        k = i / 11
        x = 195 + (318 - 195) * k + math.sin(k * math.pi) * 60
        y = 520 + (45 - 520) * k
        s += shard(x, y, 6 + 6 * (1 - abs(k - .5) * 2), halo=i % 3 == 0)
    s += t(366, 22, "+950", 14, BODY, GOLD, "end")
    return s


# --- E. starlight: the season's constellation, a silver thread and a gold thread --------------------------------------
def frame_pass():
    s = sky(8) + header(room=3)
    s += t(195, 182, "winter's hare", 24, TITLE, "#f4f0ff")
    nodes = [(195, 700), (120, 630), (210, 560), (285, 485), (190, 410), (110, 335), (200, 262)]
    lit = 3.55  # path lit up to between node 3 and 4 by focus minutes
    d = "M" + " L".join(f"{x},{y}" for x, y in nodes)
    s += f'<path d="{d}" stroke="#4a3f86" stroke-width="7" fill="none" stroke-linejoin="round"/>'
    part = nodes[:int(lit) + 1]
    a, b = nodes[int(lit)], nodes[int(lit) + 1]
    f = lit - int(lit)
    tip = (a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f)
    dl = "M" + " L".join(f"{x},{y}" for x, y in part) + f" L{tip[0]:.1f},{tip[1]:.1f}"
    s += f'<path d="{dl}" stroke="{CREAM}" stroke-width="5" fill="none" stroke-linejoin="round" filter="url(#glow)"/>'
    s += f'<circle cx="{tip[0]:.1f}" cy="{tip[1]:.1f}" r="16" fill="url(#rosehalo)"/>' + sparkle(tip[0], tip[1], 9)
    free = [("shard", "60"), ("charm", ""), ("record", ""), ("shard", "60"), ("charm", ""), ("lantern", ""), ("shard", "120")]
    gold = [("gift", ""), ("shard", "150"), ("outfit", ""), ("record", ""), ("shard", "150"), ("gift", ""), ("outfit", "")]
    for i, (x, y) in enumerate(nodes):
        on = i <= lit
        s += f'<circle cx="{x}" cy="{y}" r="8" fill="{CREAM if on else "#5a4f96"}" stroke="#fff" stroke-width="1.5"/>'
        for side, (kind, n), col in ((-1, free[i], SILVER), (1, gold[i], GOLD)):
            lx = x + side * 46
            got = on and side == -1
            s += f'<path d="M{x+side*8},{y} L{lx-side*16},{y}" stroke="{col}" stroke-opacity="{.9 if on else .35}" stroke-width="1.5" stroke-dasharray="{"none" if side == -1 else "3 3"}"/>'
            s += f'<circle cx="{lx}" cy="{y}" r="16" fill="#2b2068" stroke="{col}" stroke-width="2" opacity="{1 if on or side == -1 else .8}"/>'
            if kind == "shard": s += shard(lx, y, 8)
            elif kind == "charm": s += charm("comet", lx + 2, y + 2, 6)
            elif kind == "record": s += record(lx, y, 10)
            elif kind == "lantern": s += img("decor/star-lantern.png", lx - 9, y - 14, 18, 28)
            elif kind == "gift": s += img("luck/gift-lavender.png", lx - 11, y - 11, 22, 22)
            elif kind == "outfit": s += img("bumbleina/chibi/bloom-girl.png", lx - 12, y - 15, 24, 30)
            if got: s += f'<circle cx="{lx+11}" cy="{y-11}" r="5" fill="#8fe3b0"/>'
            if side == 1: s += f'<circle cx="{lx}" cy="{y}" r="16" fill="#120c30" opacity=".35"/>'
    s += t(195, 728, "12 more focus minutes", 12.5, HAND, SILVER_LO)
    s += plate(742, "light the gold · $0.99", "pretend")
    return s


# --- F. the wishing well: drop a shard, a wish rises ----------------------------------------------------------------
def frame_well():
    s = sky(11) + header(room=2)
    odds = (("a record", "70%", "rec"), ("decor", "22%", "lan"), ("an outfit", "7%", "out"), ("her rarest", "1%", "rare"))
    s += f'<path d="M24,170 Q195,212 366,170" stroke="{SILVER}" stroke-width="1.4" fill="none"/>'
    for i, (nm, pc, k) in enumerate(odds):
        x = 63 + i * 88
        y = 170 + 42 * math.sin(math.pi * (x - 24) / 342) * .5 + 20
        s += f'<path d="M{x},{y-34} v14" stroke="{SILVER}" stroke-width="1"/>' + locket(x, y, 19, glow=k == "rare")
        if k == "rec": s += record(x, y, 11)
        elif k == "lan": s += img("decor/star-lantern.png", x - 9, y - 14, 18, 28)
        elif k == "out": s += img("bumbleina/chibi/bloom-girl.png", x - 12, y - 15, 24, 30)
        else: s += f'<g filter="url(#dark)">{img("bumbleina/chibi/main-girl.png", x - 12, y - 15, 24, 30)}</g>' + sparkle(x + 9, y - 10, 5)
        s += t(x, y + 34, pc, 13, BODY, GOLD if k == "rare" else "#f4f0ff") + t(x, y + 49, nm, 11, BODY, SILVER_LO)
    # a wish rising: a bubble of light with a still-dark silhouette inside
    s += f'<circle cx="195" cy="360" r="62" fill="url(#rosehalo)"/><circle cx="195" cy="360" r="46" fill="#fff" fill-opacity=".06" stroke="#fff" stroke-opacity=".7" stroke-width="1.5"/>'
    s += f'<path d="M168,334 q8,-10 18,-12" stroke="#fff" stroke-opacity=".8" stroke-width="2" fill="none"/>'
    s += f'<g filter="url(#dark)">{img("decor/paper-lantern.png", 176, 326, 38, 62)}</g>' + sparkle(222, 330, 6) + sparkle(160, 392, 4)
    for i in range(5):
        s += f'<circle cx="{195 + (i-2)*7}" cy="{430 + i*12}" r="{2.2 - i*.25}" fill="#fff" opacity="{.8 - i*.12}"/>'
    # the well, drawn in light
    st = f'stroke="{SILVER}" stroke-width="2.2" fill="none" stroke-linejoin="round" stroke-linecap="round" filter="url(#glow)"'
    s += f'<ellipse cx="195" cy="530" rx="96" ry="22" fill="url(#water)" stroke="{SILVER}" stroke-width="2.2"/>'
    s += f'<ellipse cx="195" cy="530" rx="64" ry="12" fill="none" stroke="#fff" stroke-opacity=".35"/><ellipse cx="195" cy="530" rx="34" ry="6" fill="none" stroke="#fff" stroke-opacity=".5"/>'
    s += f'<path d="M218,528 a8,8 0 1 0 6,-10 a6,6 0 1 1 -6,10" fill="{CREAM}" opacity=".85"/>'
    s += f'<path d="M99,530 v78 q96,34 192,0 v-78" {st}/>'
    for yy in (556, 582):
        s += f'<path d="M99,{yy} q96,30 192,0" stroke="{SILVER}" stroke-opacity=".45" stroke-width="1.4" fill="none"/>'
    for xx in (135, 175, 215, 255):
        s += f'<path d="M{xx},{545+abs(195-xx)*.05} v22" stroke="{SILVER}" stroke-opacity=".3" stroke-width="1.2"/>'
    s += f'<path d="M108,528 v-96 M282,528 v-96 M86,440 L195,392 L304,440" {st}/>'
    s += f'<path d="M150,436 h90" {st}/><path d="M195,436 v40" stroke="{SILVER}" stroke-width="1"/>'
    s += shard(195, 486, 7, halo=True)
    s += plate(690, "wish · 100", emblem="shard") + t(195, 776, "a wish you already own melts back into starshine", 11.5, BODY, SILVER_LO)
    return s


# --- G. charms: this week's three hooks; a bought one leaves a sleeping moon ----------------------------------------
def frame_charms():
    s = sky(5) + header(room=1)
    s += t(195, 190, "this week", 22, TITLE, "#f4f0ff")
    s += f'<path d="M20,230 Q195,290 370,230" stroke="{SILVER}" stroke-width="1.6" fill="none"/>' + sparkle(20, 230, 6) + sparkle(370, 230, 6)
    items = (("comet", "×2", 40, False), ("rainbow", "×1", 60, True), ("star", "×3", 50, False))
    for i, (k, cnt, price, sold) in enumerate(items):
        x = 85 + i * 110
        y0 = 230 + 60 * math.sin(math.pi * (x - 20) / 350) * .9
        s += f'<path d="M{x},{y0} v{60 if not sold else 40}" stroke="{SILVER}" stroke-width="1.2"/>'
        if sold:
            cx, cy = x, y0 + 62
            s += f'<path d="M{cx+6},{cy-18} a20,20 0 1 0 0,36 a15,15 0 1 1 0,-36" fill="#d9d4f5" opacity=".55"/>'
            s += f'<circle cx="{cx+14}" cy="{cy-12}" r="1.6" fill="#fff"/>'
            continue
        y = y0 + 110
        s += card(x - 46, y - 46, 92, 132, sel=i == 0)
        offs = [(-14, -12), (12, 4), (-6, 18)][:int(cnt[1])]
        for ox, oy in offs:
            s += charm(k, x + ox, y + oy - 6, 13)
        s += t(x + 30, y - 22, cnt, 13, BODY, "#f4f0ff") + shard(x - 12, y + 62, 6) + t(x - 2, y + 67, str(price), 14, BODY, GOLD, "start")
    s += t(195, 560, "the shelf fills again each monday", 12, HAND, SILVER_LO)
    s += locket(338, 640, 24, glow=True, inner=f'<path d="M332,630 q6,-8 12,0" stroke="{SILVER}" stroke-width="1.4" fill="none"/><rect x="326" y="630" width="24" height="20" rx="6" fill="#7a4fa0" stroke="{SILVER}" stroke-width="1.4"/><path d="M326,632 q12,12 24,0" fill="#9a6fc0" stroke="{SILVER}" stroke-width="1.2"/>' + shard(338, 640, 3.5))
    s += t(338, 680, "satchel", 11.5, BODY, SILVER_LO)
    s += plate(730, "light it · 40", emblem="shard")
    return s


# ===== round 2: the shop is the moth tailor's cart (#913), and buying stitches the constellation (#445) ==============
def canopy(y):
    d = f"M0,{y}" + "".join(f" q{12.2},{12} {24.4},0" for _ in range(16))
    return f'<rect x="0" y="{y-8}" width="{W}" height="8" fill="#e98bb5" opacity=".35"/><path d="{d}" fill="none" stroke="{ROSE}" stroke-width="2.2"/>'


def lantern(x, y, sprite, price, on=False, owned=False, dark=False):
    g = f'<circle cx="{x}" cy="{y+40}" r="52" fill="url(#halo)"/>' if on else ""
    rim = GOLD if on else "#c9a86a"
    body = f"M{x-22},{y+6} h44 l8,14 v44 l-8,14 h-44 l-8,-14 v-44 z"
    s = (g + f'<path d="M{x},{y-22} v28" stroke="{SILVER}" stroke-width="1"/>'
         f'<path d="{body}" fill="#3b2a5e" fill-opacity=".8" stroke="{rim}" stroke-width="{2.4 if on else 1.6}"/>'
         f'<path d="M{x-14},{y+2} h28 M{x-14},{y+82} h28" stroke="{rim}" stroke-width="3" stroke-linecap="round"/>')
    pic = img(sprite, x - 25, y + 10, 50, 66)
    s += f'<g filter="url(#dark)">{pic}</g>' if dark else pic
    if owned:
        s += t(x, y + 104, "yours", 13, BODY, "#8fe3b0")
    else:
        s += shard(x - 16, y + 99, 6) + t(x - 6, y + 104, str(price), 13.5, BODY, GOLD, "start")
    return s


def tag(x, y, word, on=False):
    w = len(word) * 6.6 + 16
    return (f'<path d="M{x},{y-14} v10" stroke="{SILVER}" stroke-width="1"/>'
            f'<rect x="{x-w/2}" y="{y-4}" width="{w}" height="20" rx="10" fill="#2b2068" stroke="{GOLD if on else SILVER_LO}" stroke-width="{1.8 if on else 1}"/>'
            + t(x, y + 10, word, 11.5, BODY, GOLD if on else SILVER))


def cloud(x, y, w, line):
    return (f'<rect x="{x-w/2}" y="{y-16}" width="{w}" height="30" rx="15" fill="#fff" stroke="{SILVER}" stroke-width="1.2"/>'
            f'<circle cx="{x+w/2-10}" cy="{y+20}" r="4" fill="#fff"/><circle cx="{x+w/2-2}" cy="{y+28}" r="2.5" fill="#fff"/>'
            + t(x, y + 5, line, 15, HAND, INK))


def cart_room(purse="160"):
    s = sky(2) + header(purse, 0).replace("the shop", "the moth tailor")
    s += canopy(160)
    for i, w in enumerate(("outfits", "hair", "records", "decor", "sets")):
        s += tag(47 + i * 74, 188, w, i == 0)
    return s


STAGE = (120, 380, 150, 210)  # her box on the dotted cloud


def her(sprite, dark=False):
    x, y, w, h = STAGE
    s = f'<path d="M110,600 q85,22 170,0" stroke="{SILVER}" stroke-dasharray="2 5" stroke-width="2" fill="none"/>'
    pic = img(sprite, x, y, w, h)
    return s + (f'<g filter="url(#dark)" opacity=".95">{pic}</g>' if dark else pic)


def moth(line=None):
    s = img("barn/moth-tailor.png", 280, 410, 104, 134)
    if line:
        s += cloud(300, 384, len(line) * 7.4 + 26, line)
    return s


def lanterns(on=1, owned=(0,), dark=False):
    sprites = ("main-girl", "garden-girl", "reunion-girl", "bloom-girl")
    prices = (90, 120, 140, 110)
    return "".join(lantern(60 + i * 90, 232, f"bumbleina/chibi/{sp}.png", prices[i], on == i, i in owned, dark and i not in owned)
                   for i, sp in enumerate(sprites))


def panel(name, line, plate_label=None):
    s = card(18, 640, 354, 92) + t(195, 674, name, 24, TITLE, "#f4f0ff") + t(195, 698, line, 12.5, BODY, SILVER_LO)
    return s + (plate(752, plate_label, emblem="shard") if plate_label else "")


def frame_try():
    s = cart_room() + lanterns(on=1) + her("bumbleina/chibi/garden-girl.png") + moth("oh, that suits you!")
    s += f'<rect x="160" y="362" width="70" height="20" rx="10" fill="none" stroke="{GOLD}" stroke-width="1.4"/>' + t(195, 376, "trying on", 12, BODY, GOLD)
    return s + panel("garden frock", "comfy for garden days", "buy · 120")


STARS = [(196, 398), (172, 424), (222, 426), (190, 468), (140, 470), (240, 478), (186, 520), (160, 572), (214, 574)]
LINKS = [(0, 1), (0, 2), (1, 3), (2, 3), (3, 4), (3, 5), (3, 6), (6, 7), (6, 8)]


def frame_stitch():
    """0.1-1.4 s: shards leave the purse for his spool; the thread winds round her and stitches her constellation"""
    s = cart_room("40") + lanterns(on=1) + her("bumbleina/chibi/garden-girl.png", dark=True) + moth()
    for i in range(6):
        k = i / 5
        s += shard(318 + (318 - 318) * k - 10 * math.sin(k * math.pi), 45 + (440 - 45) * k, 5 + 2 * math.sin(k * math.pi))
    # the thread: off his spool, spiralling round her
    d = "M300,462 C260,440 250,600 195,600 C120,600 110,520 150,500 C200,470 260,520 240,450 C225,400 170,390 160,430"
    s += f'<path d="{d}" stroke="{CREAM}" stroke-width="2.4" fill="none" filter="url(#glow)" opacity=".95"/>'
    for a, b in LINKS[:6]:
        s += f'<path d="M{STARS[a][0]},{STARS[a][1]} L{STARS[b][0]},{STARS[b][1]}" stroke="#fff" stroke-opacity=".75" stroke-width="1.3"/>'
    for i, (x, y) in enumerate(STARS):
        s += f'<circle cx="{x}" cy="{y}" r="{5 if i < 7 else 3}" fill="#fff" filter="url(#glow)" opacity="{1 if i < 7 else .45}"/>'
    return s + panel("garden frock", "", None).replace(t(195, 698, "", 12.5, BODY, SILVER_LO), "")


def frame_burst():
    s = cart_room("40") + lanterns(on=1, owned=(0, 1))
    s += f'<circle cx="195" cy="490" r="150" fill="{CREAM}" opacity=".22" filter="url(#soft)"/><circle cx="195" cy="490" r="118" fill="none" stroke="{GOLD}" stroke-width="2.5" opacity=".75"/>'
    s += her("bumbleina/chibi/garden-girl.png") + moth()
    for x, y in STARS:  # the constellation fades as she becomes the real thing
        s += f'<circle cx="{x}" cy="{y}" r="2.5" fill="#fff" opacity=".35"/>'
    s += cloud(110, 392, 92, "i love it!")
    return s + panel("garden frock!", "spun from moonlight, just for you")


def frame_pour():
    """a pretend jar, bought: the cork pops and shards pour into the purse, like the moon forge's pour (#444)"""
    s = cart_room("1030") + f'<rect width="{W}" height="{H}" fill="#0d0a24" opacity=".45"/>'
    s += jar(160, 430, 100, 150, 8, 7)
    s += f'<rect x="196" y="392" width="34" height="12" rx="4" fill="#c9b78f" transform="rotate(28 213 398)"/>'
    for i in range(10):
        k = i / 9
        x = 165 + (318 - 165) * k + math.sin(k * math.pi) * 30
        y = 420 + (45 - 420) * k - math.sin(k * math.pi) * 40
        s += f'<circle cx="{x:.1f}" cy="{y:.1f}" r="6" fill="{CREAM}" opacity=".18"/>' + shard(x, y, 5 + 3 * math.sin(k * math.pi))
    for dx, dy in ((-50, 0), (40, 30), (-30, 60), (60, -20)):
        s += shard(160 + dx, 520 + dy, 5)
    s += t(366, 82, "+950", 15, BODY, GOLD, "end")
    s += img("barn/moth-tailor.png", 266, 470, 112, 145) + cloud(296, 446, 150, "thank you kindly!")
    return s



if __name__ == "__main__":
    FC = os.path.join(OUT, "fonts.conf")
    with open(FC, "w") as f:
        f.write(f'<?xml version="1.0"?><fontconfig><dir>{ROOT}/app/fonts</dir><include ignore_missing="yes">/etc/fonts/fonts.conf</include></fontconfig>')
    for fn, name in ((frame_sets, "a-sets"), (frame_purse, "b-purse"), (frame_checkout, "c-checkout"), (frame_thanks, "d-thanks"),
                     (frame_pass, "e-starlight"), (frame_well, "f-well"), (frame_charms, "g-charms"),
                     (frame_try, "h-try"), (frame_stitch, "i-stitch"), (frame_burst, "j-burst"), (frame_pour, "k-pour")):
        svg(fn(), name)
    os.remove(FC)
