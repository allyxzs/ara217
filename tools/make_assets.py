#!/usr/bin/env python3
"""Gera print.png e demo.gif do ARA 217 com PIL (assets vendored)."""
import os
from PIL import Image, ImageDraw, ImageFont
RAIZ=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
def fonte(n,bold=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p,n)
BG=(18, 16, 46); PANEL=(38, 34, 92); ACC=(163, 230, 53); ACC2=(129, 140, 248); TXT=(238,242,255); MUT=(165,175,200)
ROWS=[('Clara — meta batida', 1.0), ('Ana — 270 de 300 min', 0.9), ('Bruno — 210 de 300 min', 0.7), ('Diego — apoio mútuo', 0.4)]
def quadro(W,H,prog,titulo_extra=""):
    im=Image.new("RGB",(W,H),BG); d=ImageDraw.Draw(im,"RGBA")
    for i in range(90):
        d.line([(0,i*H//90),(W,i*H//90)],fill=(ACC[0],ACC[1],ACC[2],10+i//3))
    d.rounded_rectangle([36,30,W-36,104],24,fill=PANEL+(235,),outline=ACC+(160,),width=2)
    d.ellipse([58,48,96,86],fill=ACC); d.text((112,44),"ARA 217",font=fonte(30,True),fill=TXT)
    d.text((112,78),"Grupos de Estudo",font=fonte(19),fill=MUT)
    for i,t in enumerate(["Visão","Detalhes","Demo local"]):
        x=W-430+i*140; d.rounded_rectangle([x,52,x+122,88],18,fill=ACC if i==0 else (255,255,255,28))
        d.text((x+16,61),t,font=fonte(16,True),fill=(10,12,24) if i==0 else TXT)
    # herói
    d.rounded_rectangle([36,126,int(W*0.46),H-36],28,fill=PANEL+(240,),outline=ACC2+(150,),width=2)
    d.text((64,150),"POMODORO COLETIVO",font=fonte(20,True),fill=ACC2)
    cx,cy,r=int(W*0.46)//2+18,(126+H-36)//2+16,min(150,H//4)
    d.ellipse([cx-r,cy-r,cx+r,cy+r],outline=(255,255,255,50),width=22)
    d.arc([cx-r,cy-r,cx+r,cy+r],-90,-90+int(360*prog),fill=ACC,width=22)
    pct=f"{int(prog*100)}%"
    d.text((cx-58,cy-34),pct,font=fonte(56,True),fill=TXT)
    d.text((cx-70,cy+34),titulo_extra or "progresso da demo",font=fonte(17),fill=MUT)
    # linhas
    x0=int(W*0.46)+64; y=140
    for i,(rot,frac) in enumerate(ROWS):
        hh=(H-190)//len(ROWS)-14
        d.rounded_rectangle([x0,y,W-36,y+hh],20,fill=PANEL+(235,),outline=(255,255,255,45))
        d.text((x0+22,y+12),rot,font=fonte(19,True),fill=TXT)
        bw=W-36-x0-44; d.rounded_rectangle([x0+22,y+hh-30,x0+22+bw,y+hh-16],7,fill=(255,255,255,35))
        d.rounded_rectangle([x0+22,y+hh-30,x0+22+int(bw*frac*prog),y+hh-16],7,fill=ACC if i%2==0 else ACC2)
        y+=hh+14
    return im
def main():
    os.makedirs(os.path.join(RAIZ,"assets"),exist_ok=True)
    quadro(1200,750,0.78).save(os.path.join(RAIZ,"assets","print.png"))
    frames=[quadro(800,500,0.08+0.07*i) for i in range(13)]
    frames[0].save(os.path.join(RAIZ,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets gerados: print.png, demo.gif")
if __name__=="__main__": main()
