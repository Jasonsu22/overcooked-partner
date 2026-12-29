import json,math
from PIL import Image,ImageDraw
log=json.load(open("log.json")); rows=json.load(open("rows.json")); X0,X1,Y0,Y1=0,1100,56,674
ents=[m for _,m in log if "entities" in m]
def near(t): return min(log,key=lambda r:abs(r[0]-t))[1]
ims=[]
for tag,keys,end,at in rows:
    cap=(at[-1]+0.3+0.06+0.4) if at else end-0.5
    m=near(cap); im=Image.open(f"{tag}-after.png").convert("RGB"); d=ImageDraw.Draw(im)
    P=lambda s:(X0+s[0]*(X1-X0),Y0+s[1]*(Y1-Y0))
    for c in m["chefs"]:
        x,y=P(c["screen"]); col="cyan" if c["player"]=="One" else "yellow"
        d.ellipse([x-9,y-9,x+9,y+9],outline=col,width=3); d.line([x-14,y,x+14,y],fill=col); d.line([x,y-14,x,y+14],fill=col); d.text((x+12,y-16),c["player"],fill=col)
    if tag=="v0":
        for e in ents[0]["entities"]:
            if "gives" in e or e.get("chop_board") or e.get("serve") or "cook" in e:
                x,y=P(e["screen"]); d.rectangle([x-4,y-4,x+4,y+4],outline="lime",width=2); d.text((x+6,y-6),e.get("gives") or ("chop" if e.get("chop_board") else "serve" if e.get("serve") else "pot"),fill="lime")
    ims.append(im)
W=ims[0].width; H=ims[0].height; out=Image.new("RGB",(W,H+3*450))
ims[0].save("ov0.png")
g=Image.new("RGB",(1100,2*((Y1-Y0)//2)))
for i,im in enumerate(ims[1:5]):
    g.paste(im.crop((0,Y0,1100,Y1)).resize((550,(Y1-Y0)//2)),((i%2)*550,(i//2)*((Y1-Y0)//2)))
g.save("ov1.png")
print("key event -> first movement seen in feed (includes up to 33 ms feed interval)")
for (tag,keys,_,at),who in zip(rows[1:],["One","Two","One","One"]):
    pos=lambda m:next(c["pos"] for c in m["chefs"] if c["player"]==who)
    b=pos([r for r in log if r[0]<=at[0]][-1][1]); mv=next((r[0] for r in log if r[0]>at[0] and math.dist(pos(r[1]),b)>0.02),None)
    print(tag,keys,who,None if mv is None else f"{(mv-at[0])*1000:.0f} ms")
