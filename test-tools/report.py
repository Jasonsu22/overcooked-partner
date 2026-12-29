"""Score, knock-outs and standing-still time of the last duo.sh run."""
import json,os
L=[]
for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"ticks.txt")):
    try: m=json.loads(l)
    except Exception: continue
    if m.get("elapsed") is not None and m["chefs"]: L.append(m)
if not L: raise SystemExit("no round recorded")
print(L[-1]["scene"],"recorded",round(L[-1]["elapsed"]),"s, best score",max(m["score"] for m in L),"last",L[-1]["score"]); print("score over time",[(round(m["elapsed"]),m["score"]) for m in L[::12]])
for p in("One","Two"):
    runs=[];start=None;prev=None;k=0;was=False
    for m in L:
        c=[c for c in m["chefs"] if c["player"]==p]
        if not c: continue
        c=c[0]; k+=c["respawning"] and not was; was=c["respawning"]; same=prev and abs(c["pos"][0]-prev["pos"][0])+abs(c["pos"][2]-prev["pos"][2])<0.08
        if same and start is None: start=(m["elapsed"],c)
        if not same and start: runs.append((round(start[0]),round(m["elapsed"]-start[0],1),start[1]["carrying"],bool(start[1].get("use_id")))); start=None
        prev=c
    print(p,"knocked out",k,"| still",round(sum(r[1] for r in runs)),"s, longest (at, seconds, holding, at a work spot):",sorted(runs,key=lambda r:-r[1])[:6])
