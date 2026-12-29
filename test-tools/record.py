"""Record the live round about 5 times a second for report.py and waits.py: record.py SECONDS FILE. Ends early when the round does."""
import json,socket,sys,time
end=time.time()+float(sys.argv[1]); f=socket.create_connection(("127.0.0.1",48920)).makefile(); last=0; ents=[]; seen=0
with open(sys.argv[2],"w") as o:
    for l in f:
        if time.time()>end: break
        try: m=json.loads(l)
        except ValueError: continue
        if "entities" in m: ents=m["entities"]
        if m.get("elapsed") is None or not m.get("chefs"): continue
        if m["elapsed"]<seen-5: break # a new round
        seen=max(seen,m["elapsed"])
        if time.time()-last<.2: continue
        last=time.time(); m["entities"]=ents; o.write(json.dumps(m)+"\n"); o.flush()
