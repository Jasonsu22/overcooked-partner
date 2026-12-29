import subprocess,threading,time,json,re,sys
from feed import run
from PIL import Image,ImageDraw
t0=time.time()
while True:
    d=run(0.25)[-1][1]
    if d["chefs"] and d.get("elapsed",0)>0.3 and not d["paused"]: break
    if time.time()-t0>45: sys.exit("no running round: "+json.dumps(d)[:300])
    time.sleep(0.3)
print("scene",d["scene"],"chefs",len(d["chefs"]))
log=[]; T=threading.Thread(target=lambda:log.extend(run(16))); T.start(); time.sleep(.3)
steps=[("v0",["wait:10"]),("v1",["d:350"]),("v2",["left:350"]),("v3",["a+down:300"]),("v4",["s+up:300"])]
rows=[]
for tag,keys in steps:
    r=subprocess.run(["./playmod.sh","hid",tag]+keys,capture_output=True,text=True); print(tag,keys,r.stdout.strip().replace("\n"," | "))
    if r.returncode: break
    rows.append((tag,keys,time.time(),[float(x) for x in re.findall(r"at=([\d.]+)",r.stdout)]))
T.join(); json.dump(log,open("log.json","w")); json.dump(rows,open("rows.json","w"))
dt=[b[0]-a[0] for a,b in zip(log,log[1:])]; print(f"feed: {len(log)} msgs, {len(log)/(log[-1][0]-log[0][0]):.1f}/s, max gap {max(dt)*1000:.0f}ms")
