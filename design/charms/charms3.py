import math, random
S = "/tmp/claude-1000/-home-pixieofhugs-Projects-match3/52cbea57-6ccc-4bab-b8c8-99f1f4e4fa5c/scratchpad/mock"
rnd = random.Random(3)
W, H = 608, 1300
o = []; a = o.append
F = 'font-family="Grandstander, sans-serif"'; T = 'font-family="Mystery Quest, serif"'; HW = 'font-family="Schoolbell, cursive"'
a(f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}">')
a('''<defs>
<radialGradient id="bg" cx="50%" cy="58%" r="75%"><stop offset="0" stop-color="#3d2788"/><stop offset=".55" stop-color="#21154f"/><stop offset="1" stop-color="#0f0a28"/></radialGradient>
<radialGradient id="halo" r="50%"><stop offset="0" stop-color="#ffe9b0" stop-opacity=".7"/><stop offset=".4" stop-color="#c9a0ff" stop-opacity=".25"/><stop offset="1" stop-color="#c9a0ff" stop-opacity="0"/></radialGradient>
<linearGradient id="liq" x1="0" y1="1" x2="0" y2="0"><stop offset="0" stop-color="#3a5bd0"/><stop offset=".55" stop-color="#8f7bff"/><stop offset=".85" stop-color="#ffd98a"/><stop offset="1" stop-color="#fff3cc"/></linearGradient>
<radialGradient id="glass" cx="38%" cy="30%" r="75%"><stop offset="0" stop-color="#5a4aa8"/><stop offset="1" stop-color="#140e36"/></radialGradient>
<filter id="blur"><feGaussianBlur stdDeviation="6"/></filter>
<filter id="blur2"><feGaussianBlur stdDeviation="2.2"/></filter>
</defs>''')
a(f'<rect width="{W}" height="{H}" fill="url(#bg)"/>')
for i in range(170):
    x, y = rnd.random() * W, rnd.random() * H
    a(f'<circle cx="{x:.0f}" cy="{y:.0f}" r="{rnd.random()*1.3+.3:.1f}" fill="#fff" opacity="{rnd.random()*.7+.15:.2f}"/>')

def star(x, y, s, c="#fff3c4", op=1):
    return f'<path d="M{x},{y-s} Q{x+s*.16},{y-s*.16} {x+s},{y} Q{x+s*.16},{y+s*.16} {x},{y+s} Q{x-s*.16},{y+s*.16} {x-s},{y} Q{x-s*.16},{y-s*.16} {x},{y-s}Z" fill="{c}" opacity="{op}"/>'

a(f'<circle cx="58" cy="56" r="25" fill="#2b3f86" stroke="#cdd8ff" stroke-width="3"/><text x="58" y="65" {F} font-size="26" fill="#fff" text-anchor="middle">‹</text>')
a(f'<text x="304" y="68" {T} font-size="36" fill="#fff" text-anchor="middle">her magic</text>')
a(f'<circle cx="550" cy="56" r="22" fill="#2a2063" stroke="#bfa9f2" stroke-width="2"/><text x="550" y="63" font-size="18" text-anchor="middle" fill="#fff">✎</text>')
# journey constellation
js = [(70, 250), (120, 200), (185, 168), (255, 150), (330, 146), (400, 158), (462, 182), (515, 215), (548, 258)]
for i in range(len(js) - 1):
    (x1, y1), (x2, y2) = js[i], js[i + 1]
    lit = i < 5
    a(f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{"#ffe7a0" if lit else "#7c6cc0"}" stroke-width="{2.2 if lit else 1.4}" stroke-dasharray="{"0" if lit else "3 5"}" opacity="{.9 if lit else .7}"/>')
for i, (x, y) in enumerate(js):
    if i < 6:
        a(f'<circle cx="{x}" cy="{y}" r="18" fill="url(#halo)"/>' + star(x, y, 11))
    elif i == 6:
        a(f'<circle cx="{x}" cy="{y}" r="22" fill="url(#halo)" opacity=".8"/><circle cx="{x}" cy="{y}" r="13" fill="none" stroke="#ffe7a0" stroke-width="2" stroke-dasharray="3 3"/>' + star(x, y, 7, "#ffe7a0", .9))
    else:
        a(star(x, y, 6, "#a99be0", .7))
a(f'<text x="304" y="112" {HW} font-size="20" fill="#ffe7a0" text-anchor="middle">✦ the gentle morning ✦</text>')
a(f'<text x="462" y="216" {HW} font-size="14" fill="#f3e9ff" text-anchor="middle">water when you wake</text>')

CX, CY, R = 304, 730, 88
RI = 150            # inner ring: charms
RX, RY = 236, 300   # outer ring: tasks
a(f'<circle cx="{CX}" cy="{CY}" r="{R+150}" fill="url(#halo)"/>')
a(f'<circle cx="{CX}" cy="{CY}" r="{RI}" fill="none" stroke="#d9ccff" stroke-width="1.5" stroke-dasharray="2 7" opacity=".35"/>')
a(f'<ellipse cx="{CX}" cy="{CY}" rx="{RX}" ry="{RY}" fill="none" stroke="#d9ccff" stroke-width="1.5" stroke-dasharray="2 7" opacity=".22"/>')
items_in = [("💧", "water", 11, "#7fd0ff"), ("🤸", "stretch", 6, "#ff9fc7"), ("🌬", "breathe", 4, "#bfe6ff"), ("👣", "walk", 3, "#c7f5b0")]
items_out = [("🎮", "game", 190, "#c79bff"), ("🧹", "tidy", 50, "#ffd27a"), ("🧺", "laundry", 30, "#9fd8ff"), ("🍲", "cook", 40, "#ffb37a"), ("📖", "read", 0, "#b6f0a8"), ("🖌", "make", 0, "#ffc0e8"), ("💻", "work", 0, "#a9b8ff")]
locs = []
for k, it in enumerate(items_in):
    ang = math.radians(-45 + k * 90)
    locs.append((CX + RI * math.cos(ang), CY + RI * math.sin(ang), it, 30))
for k, it in enumerate(items_out):
    ang = math.radians(-90 + k * 360 / 7)
    locs.append((CX + RX * math.cos(ang), CY + RY * math.sin(ang), it, 40))
for x, y, (ic, nm, m, col), rad in locs:
    if not m:
        continue
    w = min(14, 2 + m / 12)
    mx, my = (x + CX) / 2 + (CY - y) * .18, (y + CY) / 2 + (x - CX) * .18
    a(f'<path d="M{x:.0f},{y:.0f} Q{mx:.0f},{my:.0f} {CX},{CY}" stroke="{col}" stroke-width="{w:.1f}" fill="none" opacity=".4" filter="url(#blur2)" stroke-linecap="round"/>')
    for t in (0.3, 0.55, 0.78):
        px = (1-t)**2*x + 2*(1-t)*t*mx + t*t*CX; py = (1-t)**2*y + 2*(1-t)*t*my + t*t*CY
        a(star(round(px), round(py), 4 + int(w / 4), "#fff6d8", .9))
# her orb
a(f'<circle cx="{CX}" cy="{CY}" r="{R+15}" fill="#cbbcf7"/><circle cx="{CX}" cy="{CY}" r="{R+10}" fill="#8f7ad6"/><circle cx="{CX}" cy="{CY}" r="{R+5}" fill="#e9e0ff" opacity=".6"/>')
a(f'<circle cx="{CX}" cy="{CY}" r="{R}" fill="url(#glass)"/>')
lvl = 0.66; top = CY + R - 2 * R * lvl
a(f'<clipPath id="oc"><circle cx="{CX}" cy="{CY}" r="{R-2}"/></clipPath>')
wave = " ".join(f"L{CX-R+i*6},{top+4*math.sin(i/2.0):.1f}" for i in range(0, 31))
a(f'<path clip-path="url(#oc)" d="M{CX-R},{CY+R} {wave} L{CX+R},{CY+R}Z" fill="url(#liq)" opacity=".95"/>')
for i in range(22):
    x = CX + (rnd.random() - .5) * 1.6 * R; y = top + rnd.random() * (CY + R - top)
    if (x - CX)**2 + (y - CY)**2 < (R - 8)**2:
        a(star(round(x), round(y), rnd.choice([3, 4, 5]), "#fff8e0", .85))
a(f'<path d="M{CX-R*.62},{CY-R*.45} A{R*.8},{R*.8} 0 0 1 {CX-R*.05},{CY-R*.82}" stroke="#fff" stroke-width="5" fill="none" opacity=".4" stroke-linecap="round"/>')
a(f'<text x="{CX}" y="{CY+18}" {T} font-size="30" fill="#fff" text-anchor="middle">66%</text>' if False else '')
a(f'<text x="{CX}" y="{CY+44}" {HW} font-size="15" fill="#fff" text-anchor="middle">so full of light!</text>')
# Bumbleina floats above her orb, hugging it
a(f'<image href="file://{S}/bee2.png" x="{CX-78}" y="{CY-R-168}" width="156" height="193"/>')
for x, y, (ic, nm, m, col), rad in locs:
    if m:
        a(f'<circle cx="{x:.0f}" cy="{y:.0f}" r="{rad+16+min(m,120)/8:.0f}" fill="{col}" opacity=".3" filter="url(#blur)"/>')
    a(f'<circle cx="{x:.0f}" cy="{y:.0f}" r="{rad+4}" fill="#e3d9ff"/><circle cx="{x:.0f}" cy="{y:.0f}" r="{rad+1.5}" fill="{col if m else "#7a6cbc"}"/><circle cx="{x:.0f}" cy="{y:.0f}" r="{rad-1}" fill="url(#glass)"/>')
    if m:
        f = min(1, m / 90); hy = y + rad - 2 * rad * max(f, .15)
        a(f'<clipPath id="l{nm}"><circle cx="{x:.0f}" cy="{y:.0f}" r="{rad-2}"/></clipPath><rect clip-path="url(#l{nm})" x="{x-rad:.0f}" y="{hy:.0f}" width="{2*rad}" height="{2*rad}" fill="{col}" opacity=".55"/>')
        r2 = random.Random(nm)
        for _ in range(min(10, m // 6 + 1)):
            ang = r2.random() * 6.28; d = r2.random()**.5 * (rad - 8)
            a(star(round(x + d * math.cos(ang)), round(y + d * math.sin(ang)), r2.choice([3, 4, 5]), "#fffbe6", .95))
    a(f'<text x="{x:.0f}" y="{y+rad*.33:.0f}" font-size="{rad*.85:.0f}" text-anchor="middle" fill="#fff">{ic}</text>')
    a(f'<text x="{x:.0f}" y="{y+rad+21:.0f}" {HW} font-size="{16 if rad>32 else 14}" fill="{"#fff6d8" if m else "#c9bdf2"}" text-anchor="middle">{nm}</text>')
    if not m:
        a(star(round(x + rad * .72), round(y - rad * .72), 5, "#d9ccff", .85))
a(f'<text x="304" y="1255" {HW} font-size="18" fill="#d9ccff" text-anchor="middle">tap a charm to see its sparkles ✨</text>')
a('</svg>')
open(f"{S}/charms3.svg", "w").write("\n".join(o))
