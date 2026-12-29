"""小智's turns without the cloud, every 5 s: prints each shared plan that was carried out and what the chef did next. teamtest.py SECONDS"""
import json,os,socket,sys,time
end=time.time()+float(sys.argv[1]); LOG=os.path.expanduser("~/Games/Overcooked2-Mod/dash/chef.jsonl"); since=time.time()*1000
while time.time()<end:
    try: s=socket.create_connection(("127.0.0.1",48921),2); s.sendall(b'{"cmd":"turn"}\n'); s.makefile().readline(); s.close()
    except OSError: pass
    time.sleep(5)
R=[r for r in map(json.loads,open(LOG)) if r["t"]>since]; P=[r for r in R if r["kind"]=="plan"]; print("plans",sum(r["more"]["state"]=="new" for r in P),"done",sum(r["more"]["state"]=="done" for r in P),"nobody",sum(r["more"]["state"]=="nobody did it" for r in P))
for i,r in enumerate(R):
    if r["kind"]=="plan" and r["more"]["state"]=="done":
        w=r["more"]["what"].replace("Sushi",""); nxt=[f"{(x['t']-r['t'])/1000:.0f}s {x['text']}" for x in R[i:] if x["kind"]=="done" and x["t"]-r["t"]<34000 and w and w in x["text"] and ("plate" in x["text"] or "serve" in x["text"])][:2]; print("you:",r["more"]["you"],"| chef then:",r["more"]["then"],"| he did:",nxt or "nothing with it")
