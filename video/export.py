"""One stretch of a recorded round, reduced to what the video needs."""
import json,re,sys
D="/Volumes/Portable-SSD/Overcooked2-Agent/recordings/ab/s_sushi_1_2-1-1/"; T0,T1=109.6,130.2
L=[json.loads(l) for l in open(D+"ticks.txt") if l.startswith("{")]
def parts(f):
    if f is None: return []
    if isinstance(f,str): return [f]
    if "cook" in f: return [("Cooked" if f.get("state")=="Cooked" else "Raw")+"Rice"] if f.get("of") else []
    return [p for x in f.get("of",[]) for p in parts(x)]
def kind(name,food):
    if not name: return None
    n=name.lower()
    if "pot" in n: return {"k":"pot","p":parts(food)}
    if "dirty" in n: return {"k":"dirty","p":[]}
    if "cleanplate" in n: return {"k":"clean","p":[]}
    if "plate" in n: return {"k":"plate","p":parts(food)}
    if "extinguisher" in n: return {"k":"ext","p":[]}
    if "chopped" in n and "fish" in n: return {"k":"fishcut","p":[]}
    if "fish" in n: return {"k":"fish","p":[]}
    if "rice" in n: return {"k":"rice","p":[]}
    if "seaweed" in n: return {"k":"seaweed","p":[]}
    return {"k":"other","p":[],"n":name}
st=[]
for e in [m for m in L if m.get("entities")][5]["entities"]:
    n=e["name"].lower()
    k="hob" if e.get("heat") else "board" if e.get("chop_board") else "serve" if e.get("serve") else "return" if "plate_return" in n else "sink" if e.get("sink") is not None else "bin" if e.get("bin") else "crate" if e.get("gives") else "counter" if n.startswith("countertop") else None
    if k: st.append({"id":e["id"],"k":k,"x":e["pos"][0],"z":e["pos"][2],"g":e.get("gives")})
fr=[]; 
for m in L:
    if not(T0-.5<=m["elapsed"]<=T1+.5): continue
    E={e["id"]:e for e in m["entities"]}; it=[]
    for s in st:
        h=E.get(s["id"],{}).get("holds_id"); i=E.get(h)
        if i: q=kind(i["name"],i.get("food")); q.update(s=s["id"],c=round(i.get("cook",0)/12,3) if i.get("cook") else 0,ch=i.get("chop") or 0); it.append(q)
    fr.append({"t":round(m["elapsed"]-T0,3),"score":m["score"],"orders":len(m["orders"]),"chefs":{c["player"]:{"p":[c["pos"][0],c["pos"][2]],"f":[c["facing"][0],c["facing"][2]],"c":kind(c.get("carrying"),c.get("carry_food"))} for c in m["chefs"]},"items":it})
def say(w):
    w=re.sub(r" for Sushi_Fish| ahead","",w)
    for a,b in [("plate up Pot[SushiRice]","plate for the rice"),("Pot[SushiRice] onto the plate","rice onto the plate"),("ChoppedSushiFish onto the plate","fish onto the plate"),("Seaweed onto the plate","seaweed onto the plate"),("SushiFish to chop","get a fish to chop"),("SushiFish to the board","fish to the board"),("chop SushiFish","chop the fish"),("SushiRice to cook","get rice to cook"),("cook SushiRice","rice into the pot"),("get a plate","get a clean plate"),("serve Sushi_Fish","serve the sushi"),("put plate down","set the plate down"),("save food from burning","save the rice"),("take dirty plates","take dirty plates"),("put ChoppedSushiFish","set the fish down"),("dirty plates to the sink","dirty plates to the sink")]:
        if w.startswith(a): return b
    return {"SushiFish":"get the chopped fish","Seaweed":"get seaweed","chop":"chop the fish","serve":"serve the sushi","clear a board":"clear a board"}.get(w,w)
mv={}
for p,f in(("One","one.txt"),("Two","two.txt")):
    o=[]; model=False
    for l in open(D+f):
        if "model:" in l and "(rules" in l: model=True
        m=re.match(r"\[ *(\d+)s\] (.*)",l)
        if m:
            t=int(m[1])-T0
            if -2<=t<=T1-T0 and "waiting" not in m[2]: o.append({"t":t,"w":say(m[2]),"q":model})
            model=False
    mv[p]=o
json.dump({"stations":st,"frames":fr,"moves":mv},open(sys.argv[1],"w"),ensure_ascii=False)
print(len(st),"stations",len(fr),"frames"); print({x["k"]+str(x["p"]) for f in fr for x in f["items"]}); print({json.dumps(c["c"]) for f in fr for c in f["chefs"].values()}); print([(x["t"],x["w"],x["q"]) for x in mv["Two"]]); print([(x["t"],x["w"]) for x in mv["One"]]); print([(f["t"],f["score"]) for f,g in zip(fr[1:],fr) if f["score"]!=g["score"]])
