import sys,math,subprocess as sp
sys.path.insert(0,".")
from art import *
A=sys.argv[1]; F=f"{A}/app/fonts/Grandstander-Medium.ttf"
n=[0]
def lbl(text,size,col,font=F):
    n[0]+=1; f=f"t{n[0]}.png"
    sp.run(["magick","-background","none","-font",font,"-pointsize",str(size),"-fill",col,f"label:{text}","-trim","+repage",f],check=True)
    w,h=map(int,sp.run(["magick","identify","-format","%w %h",f],capture_output=True,text=True).stdout.split()); return f,w,h
def at(text,size,col,cx,cy):
    f,w,h=lbl(text,size,col); return [f,"-geometry",f"+{cx-w//2}+{cy-h//2}","-composite"]
def overlay(name,body):
    open(name+".svg","w").write(svg(720,1280,'<defs><radialGradient id="glow" cx="45%" cy="40%" r="60%"><stop offset="0" stop-color="#fffbe8"/><stop offset=".55" stop-color="#ffd98a"/><stop offset="1" stop-color="#c9a8ff"/></radialGradient><radialGradient id="halo"><stop offset="0" stop-color="#ffd98a" stop-opacity=".5"/><stop offset="1" stop-color="#ffd98a" stop-opacity="0"/></radialGradient></defs>'+body))
    sp.run(["rsvg-convert",name+".svg","-o",name+".png"],check=True); return name+".png"
def ring(cx,cy,r,frac):
    a0=-math.pi/2; a1=a0+frac*2*math.pi
    big=1 if frac>0.5 else 0
    return (f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="none" stroke="#ece6ff" stroke-opacity=".25" stroke-width="4"/>'
            +lit(f"M{cx+r*math.cos(a0):.1f},{cy+r*math.sin(a0):.1f} A{r},{r} 0 {big} 1 {cx+r*math.cos(a1):.1f},{cy+r*math.sin(a1):.1f}",LAMP,3.2))
def moon(cx,cy,r,f):
    # waxing: lit from the right; f=0 new, 0.5 half, 1 full
    dark=f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="#2a2266" stroke="#ece6ff" stroke-opacity=".35" stroke-width="1.5"/>'
    halo=f'<circle cx="{cx}" cy="{cy}" r="{r*(1.4+0.6*f)}" fill="url(#halo)" opacity="{0.3+0.7*f}"/>'
    if f>=0.999: return halo+dark+f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#glow)"/>'
    rx=abs(1-2*f)*r; sweep=0 if f<0.5 else 1
    d=f"M{cx},{cy-r} A{r},{r} 0 0 1 {cx},{cy+r} A{rx:.2f},{r} 0 0 {sweep} {cx},{cy-r} Z"
    return halo+dark+f'<path d="{d}" fill="url(#glow)"/>'
def orb(cx,cy,r): return f'<circle cx="{cx}" cy="{cy}" r="{r*2}" fill="url(#halo)"/><circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#glow)"/>'
# 1. Main: the locket shows her glow, not a number; a ring fills toward the next thing that wakes
o=overlay("o-main",f'<circle cx="130" cy="64" r="36" fill="#1d1652"/>'+f'<circle cx="130" cy="64" r="41" fill="#1d1652"/>'+moon(130,64,27,0.62)+'<circle cx="156" cy="90" r="15" fill="#3b2f86" stroke="#ffd98a" stroke-width="2"/>')
sp.run(["magick","main.png",o,"-composite"]+at("5",18,"#ffd98a",156,90)+["g-main.png"],check=True)
# 1b. Main, tapped: a little cloud says what the glow is growing toward
o=overlay("o-main2",f'<circle cx="130" cy="64" r="36" fill="#1d1652"/>'+f'<circle cx="130" cy="64" r="41" fill="#1d1652"/>'+moon(130,64,27,0.62)+'<circle cx="156" cy="90" r="15" fill="#3b2f86" stroke="#ffd98a" stroke-width="2"/>'
          +'<path d="M120,112 L132,100 L144,112" fill="#fffdfa"/><rect x="40" y="110" width="400" height="84" rx="34" fill="#fffdfa" stroke="#e9dcff" stroke-width="3"/>')
a=["magick","main.png",o,"-composite"]+at("5",18,"#ffd98a",156,90)+at("moon 5",24,"#7a4a8a",240,136)+at("full in 40 more focus minutes",17,"#9a7aa8",240,170)+["g-main2.png"]
sp.run(a,check=True)
# 2. FocusDone: no XP word; the level-up card when no place woke
o=overlay("o-fd",'<rect x="352" y="731" width="276" height="90" rx="20" fill="#fbf3ff"/>'+moon(386,762,11,1.0)
          +'<rect x="330" y="864" width="270" height="36" rx="18" fill="#ec6f9c"/>')
a=["magick","fd1c.png",o,"-composite"]+at("25 min focused · her moon waxed",19,"#d7d0f0",360,651)+at("moon 6!",26,"#7a4a8a",500,762)+at("& dragonfruit seeds",20,"#7a4a8a",500,796)+at("yay!",22,"#fffdfa",465,882)+["g-fd.png"]
sp.run(a,check=True)
# 3. Caves: "level" means only the puzzle stage; her glow speaks in focus minutes
o=overlay('o-cv','')
a=["magick","cavesc.png",o,"-composite"]+at("napping till level 10",20,"#d7d0f0",350,881)
for x,t in zip([133,250,360,471,583],["level 10","level 10","level 10","moon 6","moon 6"]): a+=at(t,17,"#d7d0f0" if "level" in t else "#ffd98a",x,1047)
a+=["g-caves.png"]; sp.run(a,check=True)
# 3b. a mushroom nook picked: its plaque line
o=overlay('o-cv2','')
a=["magick","cavesc2.png",o,"-composite"]+at("napping till moon 6 · 40 more focus minutes",19,"#d7d0f0",360,881)
for x,t in zip([133,250,360,471,583],["level 10","level 10","level 10","moon 6","moon 6"]): a+=at(t,17,"#d7d0f0" if "level" in t else "#ffd98a",x,1047)
a+=["g-caves2.png"]; sp.run(a,check=True)
