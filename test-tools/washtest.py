import json,socket,time
def ask(**a):
    s=socket.create_connection(("127.0.0.1",48921),3); s.sendall((json.dumps(a)+"\n").encode()); return json.loads(s.makefile().readline())
t=time.time(); n=0; ask(cmd="strategy",leave="wash") # keep him off the plates so that some pile up
while time.time()-t<50 and n<2:
    k=ask(cmd="chat"); d=k.get("kitchen",""); dirty=int(d.split("dirty ")[1].split(".")[0]) if "dirty " in d else 0
    if dirty>0 and k["in_round"]:
        n+=1; busy=k["doing"]; t0=time.time(); a=ask(cmd="heard",text="哎，碗好像又不够了，你洗个碗吧"); seen=None
        while time.time()-t0<16:
            s=ask(cmd="status"); c=s["chef_is"]
            if c!=seen: seen=c; print(f"  {time.time()-t0:.1f}s {c}")
            if s["last_request"].endswith("wash done") and time.time()-t0>1: break
            time.sleep(.1)
        print("he was:",busy,"| asked with",dirty,"dirty |",a.get("did") or a,"|",s["last_request"],f"{time.time()-t0:.1f}s"); break
    time.sleep(.5)
ask(cmd="strategy",leave="none")
