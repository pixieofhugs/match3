"""Sauteed mushrooms: house bowl anchor TL (unmasked), three little pans of browned mushroom slices, herbs, steam heart."""
from PIL import Image, ImageDraw
import math, random
random.seed(11)
O=(20,15,30)
bowl=Image.open('k/pumpkin-soup.png').convert('RGBA'); bowl=bowl.resize((400,round(bowl.height*400/bowl.width)))
im=Image.new('RGB',(1024,1024),'white'); d=ImageDraw.Draw(im); im.paste(bowl,(56,480-bowl.height),bowl)
mask=Image.new('L',(1024,1024),0); m=ImageDraw.Draw(mask)
def heart(cx,cy,s,c=(255,190,215)):
    pts=[(cx+s*math.sin(t)**3, cy-s*(13*math.cos(t)-5*math.cos(2*t)-2*math.cos(3*t)-math.cos(4*t))/16) for t in [i*2*math.pi/120 for i in range(120)]]
    d.polygon(pts,fill=c,outline=O,width=7)
def curl(x0,y0,h):
    pts=[(x0+28*math.sin(i/59*5.5)*(1-i/59*0.4), y0-i/59*h) for i in range(60)]
    d.line(pts,fill=O,width=20,joint="curve"); d.line(pts,fill=(245,240,255),width=10,joint="curve"); heart(pts[-1][0],pts[-1][1]-26,30)
def slice_(x,y,r,a):
    """A mushroom slice: half-moon cap with a stem, browned."""
    pts=[]
    for i in range(21):
        t=math.pi+i*math.pi/20; pts.append((x+r*math.cos(t),y+r*0.8*math.sin(t)))
    pts+=[(x+r*0.35,y),(x+r*0.3,y+r*0.7),(x-r*0.3,y+r*0.7),(x-r*0.35,y)]
    c,s=math.cos(a),math.sin(a)
    pts=[(x+(px-x)*c-(py-y)*s, y+(px-x)*s+(py-y)*c) for px,py in pts]
    d.polygon(pts,fill=(205,150,95),outline=O,width=7)
    d.line((x - r*0.8*math.cos(a), y - r*0.8*math.sin(a) - 4, x + r*0.8*math.cos(a), y + r*0.8*math.sin(a) - 4), fill=(240,215,170), width=5)  # pale gill line
def pan(qx,qy,body,handle):
    cx,cy=qx+240,qy+300
    if handle=='long':
        d.rounded_rectangle((cx+185,cy+10,cx+300,cy+45),16,fill=(225,180,120),outline=O,width=10)
    else:
        for hx in (cx-215,cx+215): d.rounded_rectangle((hx-30,cy+5,hx+30,cy+35),12,fill=body,outline=O,width=9)
    d.ellipse((cx-200,cy-110,cx+200,cy+170),fill=body,outline=O,width=12)          # pan seen from above, deep
    d.ellipse((cx-170,cy-85,cx+170,cy+140),fill=(150,100,70),outline=O,width=6)     # buttery floor
    spots=[(-95,-30),(5,-45),(100,-25),(-60,45),(45,40),(-5,100),(120,75),(-120,95)]
    for x,y in spots: slice_(cx+x,cy+y,46,random.uniform(-0.6,0.6))
    for k in range(4): d.ellipse((cx-90+k*60,cy+12+(k%2)*30,cx-82+k*60,cy+20+(k%2)*30),fill=(90,170,70))
    curl(cx-10,cy-120,110)
    m.rectangle((qx+8,qy+8,qx+504,qy+504),fill=255)
pan(512,0,(190,175,225),'long')
pan(0,512,(250,240,225),'two')
pan(512,512,(240,170,170),'long')
im.save('sm-init.png'); mask.save('sm-mask.png')
