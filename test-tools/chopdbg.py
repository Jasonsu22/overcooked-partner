import socket,json,time
s=socket.create_connection(("127.0.0.1",48920)); f=s.makefile(); ents={}; T=time.time(); last=None; phase=0; t0=None
def send(x): s.sendall(x.encode())
while time.time()-T<14:
    m=json.loads(f.readline())
    if "entities" in m: ents={e["id"]:e for e in m["entities"]}
    if not m["chefs"]: print("no round",m["scene"]); break
    c=[c for c in m["chefs"] if c["player"]=="One"][0]
    b=[e for e in ents.values() if e.get("chop_board")]
    near=min(b,key=lambda e:abs(e["pos"][0]-c["pos"][0])+abs(e["pos"][2]-c["pos"][2])) if b else None
    item=ents.get(near["holds_id"]) if near and near.get("holds_id") else None
    st=(c["use_id"],c["pickup_id"],c["carrying"],item and item["name"],item and item.get("chop"),item and item.get("becomes"),c["active"])
    if st!=last: print(f"{time.time()-T:5.2f} use {st[0]} pick {st[1]} carry {st[2]} | board {near and near['id']} {st[3]} chop {st[4]} becomes {st[5]} active {st[6]} pos {c['pos']} face {c['facing']}"); last=st
    if near and item:
        dx=near["pos"][0]-c["pos"][0]; dz=near["pos"][2]-c["pos"][2]; l=(dx*dx+dz*dz)**.5
        el=time.time()-T
        if c["use_id"]!=near["id"] and phase==0: send(f"One {dx/l:.2f} {-dz/l:.2f} 0 0 0\n")
        else:
            if phase==0: phase=1; t0=el; print(f"{el:5.2f} lit, pressing use")
            on=1 if (el-t0)%3<0.12 else 0
            send(f"One 0 0 0 {on} 0\n")
