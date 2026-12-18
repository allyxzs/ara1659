#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (PIL), refletindo a UI escura."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NAME = "Sleep Science Tracker"; N = 1659; ACCENT = "#f87171"; HERO = "wheel"
METRICS = [['Sleep duration (h)', 7.5], ['90-min cycles', 5.0], ['Sleep debt vs 8 h (h)', 0.5]]; SCORE = 98.0
def font(sz, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf" % ("-Bold" if bold else "")
    try: return ImageFont.truetype(p, sz)
    except Exception: return ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def base(w,h):
    img = Image.new("RGB",(w,h),(7,11,20)); d = ImageDraw.Draw(img,"RGBA")
    for i in range(h):
        d.line([(0,i),(w,i)], fill=(7+int(10*i/h),11+int(12*i/h),20+int(22*i/h)))
    a = hx(ACCENT)
    d.ellipse([w*0.62,-h*0.55,w*1.25,h*0.35], fill=a+(46,))
    return img,d
def hero(d,x,y,w,h,t=0.0):
    a = hx(ACCENT)
    if HERO=="wheel":
        d.arc([x+40,y+10,x+w-40,y+h-10], start=210, end=210+int(240*(0.4+0.6*t)), fill=a, width=34)
        d.arc([x+40,y+10,x+w-40,y+h-10], start=90, end=205, fill=(51,65,85), width=34)
        d.text((x+w/2,y+h/2),"8h",font=font(64,True),fill=(241,245,249),anchor="mm")
    elif HERO=="bands":
        for i in range(5):
            yy=y+i*(h/5); d.rounded_rectangle([x+i*36,yy+6,x+w,yy+h/5-8],radius=22,fill=a+(110+i*36,))
            d.text((x+i*36+22,yy+h/10),f"Z{i+1}",font=font(30,True),fill=(8,47,58),anchor="lm")
    elif HERO in ("decay","sigmoid"):
        pts=[]
        for i in range(61):
            u=i/60
            v=(1-math.exp(-3.2*u)) if HERO=="sigmoid" else math.exp(-3.0*u)
            if HERO=="sigmoid": v=1/(1+math.exp(-9*(u-0.5)))
            pts.append((x+u*w, y+h-14-v*(h-40)))
        d.line(pts,fill=a,width=9,joint="curve")
        k=int(t*60); d.ellipse([pts[k][0]-13,pts[k][1]-13,pts[k][0]+13,pts[k][1]+13],fill=(255,255,255))
    elif HERO=="tags":
        for i,lab in enumerate(["TAG-01","SEALED","CHAIN","LAB","PHOTO","STORE"]):
            cx=x+(i%3)*(w/3); cy=y+(i//3)*(h/2)
            d.rounded_rectangle([cx+8,cy+14,cx+w/3-12,cy+h/2-16],radius=16,fill=(42,20,32),outline=a,width=3)
            d.text((cx+w/6,cy+h/4),lab,font=font(27,True),fill=(241,245,249),anchor="mm")
    elif HERO=="ruler":
        for i in range(13):
            xx=x+i*(w/12); tall=110 if i%4==0 else 56
            d.line([(xx,y+h-60),(xx,y+h-60-tall)],fill=a if i%4==0 else (226,232,240),width=5)
        d.line([(x,y+h-60),(x+w,y+h-60)],fill=a,width=7)
        d.text((x,y+h-34),"0        5,568        11,136        22,272 BP",font=font(26,True),fill=(203,213,225))
    elif HERO=="grid":
        for i in range(20):
            cx=x+(i%5)*(w/5); cy=y+(i//5)*(h/4)
            fill=a if i in (6,11,17) else (12,26,20)
            d.rounded_rectangle([cx+5,cy+5,cx+w/5-8,cy+h/4-8],radius=10,fill=fill,outline=(63,98,18),width=2)
            d.text((cx+w/10,cy+h/8),f"{chr(65+i//5)}{i%5+1}",font=font(26,True),fill=(5,46,22) if i in (6,11,17) else (167,243,208),anchor="mm")
    elif HERO=="herbarium":
        for i,lab in enumerate(["leaf","flower","fern"]):
            cx=x+i*(w/3)
            d.rounded_rectangle([cx+10,y+36-(18 if i==1 else 0),cx+w/3-14,y+h-36-(18 if i==1 else 0)],radius=16,fill=(255,247,237))
            d.ellipse([cx+w/6-42,y+h/2-72,cx+w/6+42,y+h/2+30],outline=hx(ACCENT),width=8)
            d.text((cx+w/6,y+h-74),lab,font=font(25,True),fill=(124,45,18),anchor="mm")
    elif HERO=="stairs":
        for i,lab in enumerate(["Kingdom","Phylum","Class","Order","Family","Genus","Species"]):
            yy=y+i*(h/7)
            d.rounded_rectangle([x+i*30,yy+3,x+w,yy+h/7-5],radius=9,fill=(12,42,61),outline=a,width=2)
            d.text((x+i*30+16,yy+h/14),lab,font=font(24,True),fill=(224,242,254),anchor="lm")
def frame(w,h,t=1.0):
    img,d = base(w,h); a=hx(ACCENT); s=w/1200
    d.text((56*s,44*s),f"ARA {N}",font=font(int(30*s),True),fill=a)
    d.text((56*s,86*s),NAME,font=font(int(52*s),True),fill=(241,245,249))
    for i,lab in enumerate(["EN","PT","ES"]):
        xx=w-300*s+i*84*s
        d.rounded_rectangle([xx,44*s,xx+72*s,92*s],radius=int(24*s),fill=a if i==0 else (30,41,59))
        d.text((xx+36*s,68*s),lab,font=font(int(25*s),True),fill=(11,16,32) if i==0 else (241,245,249),anchor="mm")
    d.rounded_rectangle([48*s,190*s,640*s,600*s],radius=int(28*s),fill=(255,255,255,18),outline=(255,255,255,52),width=2)
    hero(d,84*s,226*s,520*s,330*s,t)
    d.rounded_rectangle([676*s,190*s,1152*s,600*s],radius=int(28*s),fill=(255,255,255,18),outline=(255,255,255,52),width=2)
    d.text((716*s,226*s),"Score",font=font(int(30*s)),fill=(148,163,184))
    d.text((716*s,262*s),f"{SCORE*t:.1f}",font=font(int(104*s),True),fill=a)
    d.rounded_rectangle([716*s,392*s,1112*s,414*s],radius=max(1,int(6*s)),fill=(30,41,59))
    d.rounded_rectangle([716*s,392*s,716*s+396*s*min(1,SCORE*t/100),414*s],radius=max(1,int(6*s)),fill=a)
    for i,(lab,val) in enumerate(METRICS):
        yy=(452+i*48)*s
        d.text((716*s,yy),lab[:27],font=font(int(24*s)),fill=(203,213,225))
        d.text((1112*s,yy),f"{val:.2f}",font=font(int(26*s),True),fill=(241,245,249),anchor="ra")
    return img
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(1200,675,1.0).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(720,405,(i+1)/14) for i in range(14)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets ok")
if __name__=="__main__": main()
