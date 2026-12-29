"""Where time goes in a raft round: standing still by side, and by the last thing each chef said. waits.py [folder]"""
import json,os,re,sys,collections
D=sys.argv[1] if len(sys.argv)>1 else os.path.dirname(os.path.abspath(__file__))
L=[]
for l in open(D+"/ticks.txt"):
    try: m=json.loads(l)
    except Exception: continue
    if m.get("elapsed") is not None and m.get("chefs"): L.append(m)
def raft(m): return next((e["pos"][0] for e in m.get("entities",[]) if "ControlTerminal" in e["name"]),None)
for p,f in(("One","one.txt"),("Two","two.txt")):
    said=[(int(a),b) for a,b in re.findall(r"^\[\s*(\d+)s\] (.*)$",open(D+"/"+f).read(),re.M)]
    by=collections.Counter(); prev=None; spans=[]; walk=0
    for m in L:
        c=next((c for c in m["chefs"] if c["player"]==p),None)
        if not c: continue
        if prev:
            dt=m["elapsed"]-prev[0]; still=abs(c["pos"][0]-prev[1][0])+abs(c["pos"][2]-prev[1][2])<.08
            if 0<dt<6 and still:
                w=[b for a,b in said if a<=prev[0]+.5]; w=w[-1] if w else "-"; w="WAITING" if w.startswith("waiting") else re.sub(r"\d+","N",w).split(" for ")[0][:32]
                by[w]+=dt
                if spans and spans[-1][3]==w and prev[0]-spans[-1][1]<.1: spans[-1][1]=m["elapsed"]
                else: spans.append([prev[0],m["elapsed"],round(c["pos"][0],1),w,raft(m),c["carrying"]])
        prev=(m["elapsed"],c["pos"])
    print(p,"still",round(sum(by.values())),"s |",[(k,round(v)) for k,v in by.most_common(8)])
    for s in sorted(spans,key=lambda s:s[0]-s[1])[:9]: print("   %3d-%3d s at x=%s raft x=%s holding %s: %s"%(s[0],s[1],s[2],s[4],s[5],s[3]))
x=[(m["elapsed"],raft(m)) for m in L if raft(m) is not None]; side=None; trips=[]
for t,v in x:
    s="L" if v<8.5 else "R" if v>13 else None
    if s and s!=side: trips.append((round(t),s)); side=s
print("raft sides",trips)
