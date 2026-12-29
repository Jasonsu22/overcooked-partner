import json,re,sys,collections
D=sys.argv[1]; L=[]
for l in open(D+"/ticks.txt"):
    try: L.append(json.loads(l))
    except ValueError: pass
if not L: print(D.split("/")[-1],"no recording"); raise SystemExit
out=[]
for p in("One","Two"):
    k=was=0; still=0; prev=None
    for m in L:
        c=next((c for c in m["chefs"] if c["player"]==p),None)
        if not c: continue
        k+=c["respawning"] and not was; was=c["respawning"]
        if prev and m["elapsed"]-prev[0]<3 and abs(c["pos"][0]-prev[1][0])+abs(c["pos"][2]-prev[1][2])<.08: still+=m["elapsed"]-prev[0]
        prev=(m["elapsed"],c["pos"])
    out.append((k,round(still)))
E=[e for m in L[-3:] for e in m["entities"]]; bad=collections.Counter()
for f in("one.txt","two.txt"):
    for x in re.findall(r"^        (?!model:)(.*)$",open(D+"/"+f).read(),re.M): bad[re.sub(r"[\d.\-]+|\(.*?\)|\[.*?\]","",x)[:60].strip()]+=1
fires=sum(1 for a,b in zip(L,L[1:]) if any(e.get("fire") for e in b["entities"]) and not any(e.get("fire") for e in a["entities"]))
orders=sorted({o["name"] for m in L for o in m["orders"]})
print(f"{L[0]['scene']}: score {max(m['score'] for m in L)} (last {L[-1]['score']}) at {L[-1]['elapsed']:.0f}s | fell/hit {out[0][0]}+{out[1][0]} | still {out[0][1]}+{out[1][1]}s | fires {fires} | orders {orders[:4]} | trouble {bad.most_common(3)}",flush=True)
