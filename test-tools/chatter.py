"""What 小智 has to talk about, live: chatter.py SECONDS"""
import json,socket,sys,time
end=time.time()+float(sys.argv[1]); last=None; tell=0
while time.time()<end:
    try: s=socket.create_connection(("127.0.0.1",48921),2); s.sendall(b'{"cmd":"chat"}\n'); d=json.loads(s.makefile().readline()); s.close()
    except (OSError,ValueError) as e: print("no chef:",e); time.sleep(1); continue
    if d["event_id"]!=last: last=d["event_id"]; print("EVENT",d["event"],flush=True)
    if time.time()-tell>7: tell=time.time(); print("  doing:",d["doing"][:70],"| did:",d["just_did"][-2:],"| ask:",d["ask_player"],flush=True)
    time.sleep(1)
