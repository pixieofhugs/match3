import sys,math,subprocess as sp
sys.path.insert(0,".")
from art import *
A=sys.argv[1]; F=f"{A}/app/fonts/Grandstander-Medium.ttf"; MQ=f"{A}/app/fonts/MysteryQuest-Regular.ttf"
GOLD="#ffd98a"; CREAM="#fff6d8"; DEEP="#e8a64a"
def s4(cx,cy,r,k=0.28):
    p=[]
    for i in range(8):
        a=i*math.pi/4-math.pi/2; rr=r if i%2==0 else r*k
        p.append((cx+rr*math.cos(a),cy+rr*math.sin(a)))
    return "M"+" L".join(f"{x:.2f},{y:.2f}" for x,y in p)+" Z"
HALO='<defs><radialGradient id="halo"><stop offset="0" stop-color="#ffd98a" stop-opacity=".45"/><stop offset="1" stop-color="#ffd98a" stop-opacity="0"/></radialGradient></defs>'
def grad(id,a,b): return f'<defs><radialGradient id="{id}" cx="40%" cy="35%" r="70%"><stop offset="0" stop-color="{a}"/><stop offset="1" stop-color="{b}"/></radialGradient></defs>'
def pearl(cx,cy,r):   # A: a bead of starshine, a star caught inside
    return grad("gp",CREAM,DEEP)+f'<circle cx="{cx}" cy="{cy}" r="{r*1.5}" fill="url(#halo)"/><circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#gp)" stroke="#fffdfa" stroke-width="{max(1,r*.06)}"/>'+f'<path d="{s4(cx,cy,r*.62)}" fill="#fffdfa"/>'
def drop(cx,cy,r):    # B: a drop, like mana, but gold with a star
    d=f"M{cx},{cy-r*1.25} Q{cx+r*1.05},{cy-r*0.1} {cx+r*0.8},{cy+r*0.45} Q{cx},{cy+r*1.35} {cx-r*0.8},{cy+r*0.45} Q{cx-r*1.05},{cy-r*0.1} {cx},{cy-r*1.25} Z"
    return grad("gd",CREAM,DEEP)+f'<path d="{d}" fill="url(#gd)" stroke="#fffdfa" stroke-width="{max(1,r*.06)}"/><path d="{s4(cx,cy+r*.2,r*.5)}" fill="#fffdfa"/>'
def coin(cx,cy,r):    # C: a little star coin
    b=grad("gc",CREAM,DEEP)+f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#gc)" stroke="#fffdfa" stroke-width="{max(1,r*.06)}"/><circle cx="{cx}" cy="{cy}" r="{r*.78}" fill="none" stroke="#b9772e" stroke-width="{max(.8,r*.05)}" stroke-dasharray="{r*.05} {r*.12}"/>'
    p=[(cx+(r*.55 if i%2==0 else r*.24)*math.sin(i*math.pi/5), cy-(r*.55 if i%2==0 else r*.24)*math.cos(i*math.pi/5)) for i in range(10)]
    return b+'<path d="M'+" L".join(f"{x:.2f},{y:.2f}" for x,y in p)+' Z" fill="#fffdfa" stroke="#b9772e" stroke-width="'+str(max(.6,r*.03))+'"/>'
def shard(cx,cy,r):   # D: a star shard, a crystal melted into a faceted star
    b=f'<circle cx="{cx}" cy="{cy}" r="{r*1.4}" fill="url(#halo)"/><path d="{s4(cx,cy,r*1.15,.42)}" fill="{GOLD}" stroke="#fffdfa" stroke-width="{max(1,r*.06)}"/>'
    for i in range(4):
        a=i*math.pi/2-math.pi/2; a2=a+math.pi/4
        b+=f'<path d="M{cx},{cy} L{cx+r*1.15*math.cos(a)},{cy+r*1.15*math.sin(a)} L{cx+r*.48*math.cos(a2)},{cy+r*.48*math.sin(a2)} Z" fill="{CREAM}" opacity=".85"/>'
    return b
fns=[("A  star pearl",pearl),("B  starshine drop",drop),("C  star coin",coin),("D  star shard",shard)]
W,H=1000,560; b=HALO+f'<rect width="{W}" height="{H}" fill="#1a1446"/>'
for i,(n,f) in enumerate(fns):
    cx=125+i*250
    b+=f(cx,200,70)
    # chip size, as in the header (r 11) and the price tag (r 8)
    b+=f'<rect x="{cx-70}" y="{360}" width="140" height="48" rx="24" fill="#231a5c" stroke="#d9d6f5" stroke-width="2"/>'+f(cx-34,384,12)
    b+=f(cx-20,470,8)
open("coins.svg","w").write(svg(W,H,b)); sp.run(["rsvg-convert","coins.svg","-o","coins-bg.png"],check=True)
a=["magick","coins-bg.png","-font",MQ,"-pointsize","40","-fill","#fffdfa","-gravity","north","-annotate","+0+24","what one starshine looks like","-gravity","northwest","-font",F]
for i,(n,f) in enumerate(fns):
    cx=125+i*250
    a+=["-pointsize","24","-fill","#ffd98a","-annotate",f"+{cx-80}+300",n,"-pointsize","24","-fill","#fffdfa","-annotate",f"+{cx-14}+369","340","-pointsize","20","-fill","#ece6ff","-annotate",f"+{cx-6}+458","120"]
a+=["-pointsize","18","-fill","#a9a3d8","-annotate","+40+520","big · in the header chip · on a price tag"]
a.append("coins.png"); sp.run(a,check=True)
