"""How far does a throw go? Chef 2 picks from the nearest crate and throws; prints where it lands. Needs a running round and no chef program."""
import json,socket,time,math,sys
s=socket.create_connection(("127.0.0.1",48920)); f=s.makefile(); ents=[]; st={}
def nxt():
    global ents,st
    st=json.loads(f.readline()); ents=st.get("entities",ents); return st
def me(): return next(c for c in st["chefs"] if c["player"]=="Two")
def pad(x,z,p=0,u=0): s.sendall(f"Two {x:.3f} {-z:.3f} {p} {u} 0\n".encode())
while not ents: nxt()
for dx,dz in ((1,0),(-1,0),(0,1),(0,-1)):
    c=me(); crates=sorted((e for e in ents if e.get("gives")),key=lambda e:math.hypot(e["pos"][0]-c["pos"][0],e["pos"][2]-c["pos"][2])); t=time.time()
    while time.time()-t<6 and not me()["carrying"]:
        nxt(); c=me(); g=crates[0]["pos"]; x,z=g[0]-c["pos"][0],g[2]-c["pos"][2]; l=math.hypot(x,z) or 1; pad(x/l,z/l,1 if c.get("pickup_id")==crates[0]["id"] and int(time.time()*6)%2 else 0)
    if not me()["carrying"]: print("could not pick up from",crates[0]["name"],me()["pos"]); continue
    what=me()["carrying"]; iid=me()["carry_id"]; t=time.time()
    while time.time()-t<.3: nxt(); pad(0,0)
    a=me()["pos"]; t=time.time()
    while time.time()-t<.6: nxt(); pad(dx,dz,0,1)
    t=time.time(); track=[]
    while time.time()-t<2:
        nxt(); pad(0,0); i=next((e for e in ents if e["id"]==iid),None)
        if i: track.append([round(v,1) for v in i["pos"]])
    print("threw" if not me()["carrying"] else "still holding",what,"direction",(dx,dz),"from",[round(v,1) for v in a],"rests at",track[-1] if track else None,"distance",round(math.hypot(track[-1][0]-a[0],track[-1][2]-a[2]),1) if track else None,flush=True)
