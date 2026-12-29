"""Send spoken words straight to the chef (no XiaoZhi) and report what came of it: say.py "切一下黄瓜吧" ..."""
import json,socket,sys,time
def ask(**a):
    s=socket.create_connection(("127.0.0.1",48921),3); s.sendall((json.dumps(a)+"\n").encode()); return json.loads(s.makefile().readline())
for w in sys.argv[1:]:
    hold="+" in w; w=w.replace("+",""); t=time.time(); a=ask(cmd="heard",text=w); print(w,"->",a.get("did") or a,flush=True)
    if hold: time.sleep(.8); continue # "+": say the next thing while he is still at it
    while time.time()-t<18:
        time.sleep(.15); d=ask(cmd="status")
        if d["waiting_requests"]==0 and "request" not in d["chef_is"]: break
    print("   ",d["last_request"],f"{time.time()-t:.1f}s",flush=True)
