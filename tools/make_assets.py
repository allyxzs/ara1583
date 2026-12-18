#!/usr/bin/env python3
"""Generate print.png + demo.gif (PIL only)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACCENT="#4ade80"; NAME="ARA 1583 — Public Transport Rights"; UI="bus stop rights board"; VARIANT="bus"
def font(sz,bold=True):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p,sz)
    return ImageFont.load_default()
def hexrgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
def frame(t=0):
    img=Image.new("RGB",(1200,675),(7,13,24)); d=ImageDraw.Draw(img,"RGBA"); a=hexrgb(ACCENT)
    for i in range(675): d.line([(0,i),(1200,i)],fill=(7+int(10*i/675),13+int(14*i/675),24+int(22*i/675)))
    d.ellipse([880,-220,1420,320],fill=a+(52,))
    d.text((64,56),NAME,font=font(46),fill=(241,245,249))
    d.text((64,122),UI+" · EN / PT / ES · 127.0.0.1:15830",font=font(26,False),fill=(148,163,184))
    # hero object per variant
    cx,cy=300,400
    if VARIANT=="dial":
        d.ellipse([cx-150,cy-150,cx+150,cy+150],outline=a,width=14)
        ang=math.radians(-120+ (t%12)/11*240)
        d.line([(cx,cy),(cx+120*math.cos(ang),cy+120*math.sin(ang))],fill=a,width=12)
        d.ellipse([cx-16,cy-16,cx+16,cy+16],fill=a)
    elif VARIANT=="bus":
        d.rounded_rectangle([cx-130,cy-190,cx+130,cy-40],28,fill=a)
        d.text((cx-58,cy-150),"BUS",font=font(52),fill=(8,17,31))
        d.rectangle([cx-8,cy-40,cx+8,cy+170],fill=a)
        x=cx-220+ (t%12)*36
        d.rounded_rectangle([x,cy+90,x+170,cy+170],18,outline=a,width=8)
    elif VARIANT=="suitcase":
        d.rounded_rectangle([cx-190,cy-110,cx+190,cy+130],36,outline=a,width=12)
        for x in (cx-80,cx+80): d.line([(x,cy-110),(x,cy+130)],fill=a,width=10)
        for i,lab in enumerate(["HOTEL","TOUR","PKG"]):
            x=cx-150+i*120; y=cy-30+int(10*math.sin(t/2+i))
            d.rounded_rectangle([x,y,x+104,y+44],22,fill=a); d.text((x+14,y+9),lab,font=font(22),fill=(8,17,31))
    elif VARIANT=="ticket":
        x=cx-230+(t%12)*8
        d.rounded_rectangle([x,cy-90,x+460,cy+90],22,outline=a,width=10)
        for y in range(cy-80,cy+90,28): d.line([(x+340,y),(x+340,y+14)],fill=a,width=6)
        d.text((x+36,cy-34),"ADMIT · REFUND?",font=font(36),fill=(241,245,249))
    elif VARIANT=="gym":
        y=cy-int(46*abs(math.sin(t/2.2)))
        d.line([(cx-240,y),(cx+240,y)],fill=a,width=14)
        for dx,h in [(-210,190),(-165,140),(165,140),(210,190)]:
            d.rounded_rectangle([cx+dx-16,y-h//2,cx+dx+16,y+h//2],10,fill=a)
    else:
        d.rounded_rectangle([cx-230,cy-150,cx+230,cy+150],12,fill=(13,33,56),outline=(59,47,35),width=16)
        for i in range(4):
            w=int((340-i*50)*min(1,(t+3)/10))
            d.line([(cx-180,cy-90+i*56),(cx-180+w,cy-90+i*56)],fill=a,width=9)
    # stat cards + bars
    vals=[0.82,0.55,0.95,0.4,0.7]
    for i,v in enumerate(vals):
        x=620+i*104; h=int(210*v*(0.75+0.25*math.sin(t/2+i)))
        d.rounded_rectangle([x,560-h,x+72,560],14,fill=a+(225,))
    d.text((620,586),"demo · local · private",font=font(24,False),fill=(148,163,184))
    return img
os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
frame(8).save(os.path.join(ROOT,"assets","print.png"))
frames=[frame(t) for t in range(18)]
frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=110,loop=0)
print("wrote assets/print.png assets/demo.gif")
