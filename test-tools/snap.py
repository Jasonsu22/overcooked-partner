"""Picture of the live kitchen as text: map, what lies where, and who holds what."""
from feed import run
o=run(2.4); m=[m for _,m in o if "entities" in m][-1]; N=[m["nav"] for _,m in o if "nav" in m]; n=N[-1]; E={e["id"]:e for e in m["entities"]}
print(m["scene"],m.get("elapsed"),"score",m.get("score"),[o["name"] for o in m.get("orders") or []])
for c in m["chefs"]: print(c["player"],[round(x,1) for x in c["pos"]],"holds",c["carrying"])
R=[list(r) for r in n["rows"]]
def put(p,ch):
    a=round((p[0]-n["x0"])/.6); b=round((p[2]-n["z0"])/.6)
    if 0<=b<len(R) and 0<=a<len(R[0]): R[b][a]=ch
items=[]
for e in E.values():
    if e.get("gives"): put(e["pos"],e["gives"].replace("Sushi","")[0].lower())
    if e.get("chop_board"): put(e["pos"],"/")
    if e.get("heat"): put(e["pos"],"h")
    if e.get("serve"): put(e["pos"],"$")
    if e.get("sink") is not None: put(e["pos"],"~")
    if e.get("bin"): put(e["pos"],"b")
    if "Terminal" in e["name"]: put(e["pos"],"C")
    h=E.get(e.get("holds_id"))
    if h:
        items.append((round(e["pos"][0],1),round(e["pos"][2],1),h["name"],h.get("food"),"becomes "+str(h["becomes"]) if h.get("becomes") else "", f"cook {h['cook']:.0f}/{h['cook_time']:.0f}" if h.get("cook_step") else ""))
        if not e.get("heat") and not e.get("gives"): put(e["pos"],"P" if h.get("plate") else "D" if h.get("dirty") else "i")
for c in m["chefs"]: put(c["pos"],c["player"][0])
print("\n".join("".join(r) for r in reversed(R)))
for i in sorted(items): print("  ",*i)
