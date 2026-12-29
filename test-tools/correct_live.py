"""In a running round with `chef-agent remote`: ask for one thing, change our mind while he is on the way, and see what really arrives."""
import json,socket,sys,time
from feed import run
def ask(**a):
    s=socket.create_connection(("127.0.0.1",48921),3); s.sendall((json.dumps(a)+"\n").encode()); return json.loads(s.makefile().readline())
def counters(word):
    m=[m for _,m in run(.35) if "entities" in m][-1]; return sum(1 for e in m["entities"] if word in (e.get("holds") or "").lower() and "counter" in e["name"].lower())
def settle(t,limit=14):
    while time.time()-t<limit:
        d=ask(cmd="status")
        if d["waiting_requests"]==0 and "request" not in d["chef_is"]: break
        time.sleep(.1)
    return ask(cmd="status")["last_request"],round(time.time()-t,1)
print("crates:",ask(cmd="status")["crates"])
for first,fix,delay in json.loads(sys.argv[1]):
    a=ask(cmd="heard",text=first); time.sleep(delay); mid=ask(cmd="status"); t=time.time(); b=ask(cmd="heard",text=fix); print(first,"->",a.get("did") or a,"|",mid["chef_is"][:60],"|",fix,"->",b.get("did") or b,"|",*settle(t),"s",flush=True); time.sleep(1)
