import sys,math,subprocess as sp
sys.path.insert(0,".")
from art import *
A=sys.argv[1]; F=f"{A}/app/fonts/Grandstander-Medium.ttf"; MQ=f"{A}/app/fonts/MysteryQuest-Regular.ttf"
def arc(cx,cy,r,a0,a1,ry=None):
    ry=ry or r; x0,y0=cx+r*math.cos(a0),cy+ry*math.sin(a0); x1,y1=cx+r*math.cos(a1),cy+ry*math.sin(a1)
    big=1 if abs(a1-a0)>math.pi else 0; sw=1 if a1>a0 else 0
    return f"M{x0:.2f},{y0:.2f} A{r},{ry} 0 {big} {sw} {x1:.2f},{y1:.2f}"
def circ(cx,cy,r): return arc(cx,cy,r,0,math.pi*0.999)+" "+arc(cx,cy,r,math.pi,2*math.pi*0.999).replace("M","L",1)
def star(cx,cy,r,n=5):
    p=[(cx+(r if k%2==0 else r*0.45)*math.sin(k*math.pi/n), cy-(r if k%2==0 else r*0.45)*math.cos(k*math.pi/n)) for k in range(2*n)]
    return "M"+" L".join(f"{x:.2f},{y:.2f}" for x,y in p)+" Z"
def spark(cx,cy,r): return f"M{cx},{cy-r} L{cx},{cy+r} M{cx-r},{cy} L{cx+r},{cy}"
# each rune: (name, role, [(path, gold?)]) in a -16..16 box
R=[
("moth's lullaby","home",[("M-6,-13 A13,13 0 1 0 12,6 A10,10 0 0 1 -6,-13 Z",0),("M2,-2 Q-3,-8 -2,-2 Q-3,4 2,-1 Q7,4 6,-2 Q7,-8 2,-2 M1,-5 L-1,-9 M3,-5 L5,-9",1)]),
("comet trail","levels",[(circ(8,-8,4),1),("M4,-5 Q-4,3 -14,12 M6,-3 Q0,6 -8,14 M2,-7 Q-8,-2 -14,2",0)]),
("dewdrop chimes","focus",[("M-10,-14 L10,-14 M-7,-14 L-7,0 M0,-14 L0,6 M7,-14 L7,-4",0),("M0,8 Q4,13 0,15 Q-4,13 0,8 Z",1)]),
("tea for two","home",[("M-11,-2 L11,-2 Q10,12 0,12 Q-10,12 -11,-2 Z M11,1 Q16,2 14,6 Q12,8 9,7 M-13,14 L13,14",0),("M-3,-6 Q-6,-10 -3,-14 M3,-6 Q0,-10 3,-14",1)]),
("candle hour","home",[("M-5,-4 L5,-4 L5,14 L-5,14 Z M-9,14 L9,14",0),("M0,-6 Q-5,-11 0,-16 Q5,-11 0,-6 Z",1)]),
("cat nap","home",[(arc(0,3,12,0.05*math.pi,1.95*math.pi,9)+" M-9,-3 L-11,-11 L-5,-6 M-3,-6 L1,-12 L1,-4",0),("M6,-12 L10,-12 L6,-8 L10,-8",1)]),
("tide shell","focus",[("M0,8 L-13,-4 Q-12,-11 -6,-12 Q0,-15 6,-12 Q12,-11 13,-4 Z M0,8 L-6,-12 M0,8 L0,-14 M0,8 L6,-12 M-3,8 L3,8 L2,11 L-2,11 Z",0),("M-15,14 Q-10,10 -5,14 Q0,18 5,14 Q10,10 15,14",1)]),
("leaf walk","home",[("M-10,10 Q-14,-10 10,-13 Q12,8 -10,10 Z M-10,10 L4,-4 M-4,4 L-5,-3 M-1,1 L4,0 M2,-2 L1,-8",0),("M-10,10 Q-13,13 -15,15",1)]),
("snow globe","home",[(circ(0,-2,12)+" M-9,12 L9,12 L7,7 M-7,7 L-9,12",0),(spark(-4,-5,3)+" "+spark(5,1,2.5)+" "+spark(2,-9,2),1)]),
("firefly meadow","levels",[("M-14,14 Q-10,4 -8,14 M-4,14 Q-2,2 2,14 M6,14 Q10,6 12,14",0),(circ(-8,-6,1.6)+" "+circ(4,-11,1.6)+" "+circ(10,-2,1.6)+" "+circ(-2,-1,1.6),1)]),
("wind bell","focus",[("M0,-15 L0,-11 M-8,6 Q-8,-11 0,-11 Q8,-11 8,6 L11,9 L-11,9 L-8,6",0),(circ(0,12,2.5)+" M12,-6 Q16,-8 15,-12",1)]),
("storybook","home",[("M0,-8 Q-7,-13 -14,-10 L-14,10 Q-7,7 0,12 Q7,7 14,10 L14,-10 Q7,-13 0,-8 Z M0,-8 L0,12",0),(spark(0,-15,3),1)]),
("first light","focus",[("M-15,12 L-5,-2 L0,4 L6,-6 L15,12 Z",0),(arc(6,-6,0.1,0,1)+" "+arc(-6,-10,4,math.pi,2*math.pi)+" M-12,-10 L0,-10",1)]),
("star harp","levels",[("M-10,14 L-10,-12 Q2,-16 12,10 L-10,14 M-5,-12 L-5,12 M0,-11 L0,12 M5,-6 L5,11",0),(star(10,-11,4),1)]),
("heart sprout","home",[("M0,14 L0,2 M0,6 Q-8,6 -9,-2 Q-1,-2 0,6",0),("M0,-3 Q-6,-8 -3,-12 Q0,-14 0,-10 Q0,-14 3,-12 Q6,-8 0,-3 Z",1)]),
("aurora","focus",[("M-15,-4 Q-7,-14 0,-6 Q7,2 15,-8 M-15,4 Q-7,-6 0,2 Q7,10 15,0 M-15,12 Q-7,2 0,10 Q7,18 15,8",0),(spark(10,-14,2.5),1)]),
("paper boat","levels",[("M-13,4 L13,4 L8,10 L-8,10 Z M-6,4 L0,-12 L7,4 M0,-12 L0,4",0),("M-16,14 Q-11,11 -6,14 Q-1,17 4,14 Q9,11 14,14",1)]),
("stargazer","levels",[("M-12,6 L8,-6 L10,-2 L-10,10 Z M-1,5 L-6,15 M-1,5 L4,15",0),(star(12,-12,4),1)]),
("sky key","levels",[(circ(-7,0,6)+" M-1,0 L14,0 L14,5 M9,0 L9,4",0),(spark(-7,0,2),1)]),
("feather drift","focus",[("M10,-14 Q-10,-8 -10,12 Q8,8 10,-14 Z M10,-14 L-13,15",0),(spark(-11,-10,2.5)+" "+circ(-5,-14,1.4),1)]),
]
assert len(R)==20 and len({n for n,_,_ in R})==20
COL={"home":"#ffb870","levels":"#c9a8ff","focus":"#9fd0ff"}
def dark(c,k=.6):
    r,g,b=(int(c[i:i+2],16) for i in (1,3,5)); return '#%02x%02x%02x'%(int(r*k),int(g*k),int(b*k))
def rune(i,cx,cy,s,w=1.6):
    return f'<g transform="translate({cx},{cy}) scale({s})">'+"".join(lit(p,LAMP if g else LINE,w/s*1.0 if False else w) for p,g in R[i][2])+'</g>'
def sleeve(i,cx,cy,s=120):
    col=COL[R[i][1]]; x0,y0=cx-s/2,cy-s/2
    b=f'<defs><linearGradient id="sg{i}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{col}"/><stop offset="1" stop-color="{dark(col)}"/></linearGradient></defs>'
    b+=f'<circle cx="{cx+22}" cy="{cy}" r="{s*0.44}" fill="#15112f" stroke="#ece6ff" stroke-opacity=".6"/>'
    b+=f'<rect x="{x0}" y="{y0}" width="{s}" height="{s}" rx="10" fill="url(#sg{i})" stroke="#ece6ff" stroke-width="1.6"/>'
    b+="".join(f'<circle cx="{x0+9+k*(s-18)/12:.1f}" cy="{y0+9}" r="1.3" fill="#fff" opacity=".7"/><circle cx="{x0+9+k*(s-18)/12:.1f}" cy="{y0+s-9}" r="1.3" fill="#fff" opacity=".7"/>' for k in range(13))
    b+=f'<rect x="{x0-6}" y="{y0+s*0.38}" width="10" height="{s*0.24}" rx="4" fill="#ff9ab3"/>'
    b+=f'<rect x="{x0+s*0.16}" y="{y0+s*0.16}" width="{s*0.68}" height="{s*0.68}" rx="8" fill="#1b1648"/>'
    return b+rune(i,cx,cy,2.1,1.0)
W,H=1000,1060
body=f'<rect width="{W}" height="{H}" fill="#1a1446"/>'
for i in range(20):
    cx=110+(i%5)*195; cy=150+(i//5)*240
    body+=sleeve(i,cx-10,cy)
open("runes.svg","w").write(svg(W,H,body)); sp.run(["rsvg-convert","runes.svg","-o","runes-bg.png"],check=True)
a=["magick","runes-bg.png","-font",MQ,"-pointsize","40","-fill","#fffdfa","-gravity","north","-annotate","+0+18","twenty record runes","-gravity","northwest","-font",F]
import subprocess
for i,(n,role,_) in enumerate(R):
    cx=110+(i%5)*195; cy=150+(i//5)*240
    for txt,y,sz,col in ((n,cy+78,20,"#fffdfa"),("for "+role,cy+104,16,COL[role])):
        w=int(subprocess.run(["magick","-font",F,"-pointsize",str(sz),f"label:{txt}","-format","%w","info:"],capture_output=True,text=True).stdout)
        a+=["-pointsize",str(sz),"-fill",col,"-annotate",f"+{cx-w//2}+{y}",txt]
a.append("runes.png"); sp.run(a,check=True)
# small sizes: on the spinning record label in the player, and on the tiny stack discs
W2,H2=1000,330
b=f'<rect width="{W2}" height="{H2}" fill="#1a1446"/>'
for k,i in enumerate([0,1,2,13,16]):
    cx=110+k*195; cy=140; col=COL[R[i][1]]
    b+=f'<circle cx="{cx}" cy="{cy}" r="100" fill="#15112f" stroke="#ece6ff" stroke-opacity=".7" stroke-width="2"/>'
    b+="".join(f'<circle cx="{cx}" cy="{cy}" r="{100*g}" fill="none" stroke="#ece6ff" stroke-opacity=".2"/>' for g in (.85,.72,.6))
    b+=f'<circle cx="{cx}" cy="{cy}" r="38" fill="{dark(col,.32)}" stroke="{col}" stroke-width="2"/>'+rune(i,cx,cy,1.9,0.9)
    b+=f'<circle cx="{cx}" cy="{cy+120}" r="24" fill="{dark(col,.32)}" stroke="{col}" stroke-width="1.5"/>'+rune(i,cx,cy+120,1.1,0.7)
open("runes-small.svg","w").write(svg(W2,H2,b)); sp.run(["rsvg-convert","runes-small.svg","-o","runes-small.png"],check=True)
