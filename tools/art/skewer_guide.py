from PIL import Image, ImageDraw
import math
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
def stick(p,q): d.line((p,q),fill=O,width=22); d.line((p,q),fill=(225,185,125),width=12)
def mush(x,y,r,col):
    d.rounded_rectangle((x-r*0.42,y-r*0.05,x+r*0.42,y+r*0.8),r*0.22,fill=(250,240,220),outline=O,width=8)
    d.chord((x-r,y-r*0.95,x+r,y+r*0.55),180,360,fill=col,outline=O,width=9)
    d.line((x-r+8,y-r*0.2,x+r-8,y-r*0.2),fill=O,width=8)
    for k in (-0.45,0.1): d.line((x+k*r-12,y-r*0.62,x+k*r+12,y-r*0.5),fill=(110,60,35),width=7)
def skewer(qx,qy,ang,cols,plate):
    cx,cy=qx+256,qy+330
    pc=(150,200,120) if plate=='leaf' else (250,245,235)
    d.ellipse((cx-225,cy-10,cx+225,cy+110),fill=pc,outline=O,width=12)
    dx,dy=math.cos(ang),math.sin(ang)
    P=lambda t:(cx+t*dx,cy+t*dy)
    stick(P(-245),P(245))
    for k,c in enumerate(cols): x,y=P(-195+k*130); mush(x,y-8,56,c)
    for t in (-130,0,130): stick(P(t-10),P(t+10))      # stick visible in each gap
    for t in (-240,240): stick(P(t-12),P(t+12))         # and at both ends
    curl(cx+30,cy-110,100)
    m.rectangle((qx+8,qy+8,qx+504,qy+504),fill=255)
BR=(185,120,75); TAN=(225,175,120); PNK=(240,150,170)
skewer(512,0,-0.28,[BR,TAN,BR,TAN],'leaf')
skewer(0,512,-0.28,[BR,BR,BR,BR],'plate')
skewer(512,512,-0.12,[TAN,PNK,BR,TAN],'leaf')
im.save('ms-init.png'); mask.save('ms-mask.png')
