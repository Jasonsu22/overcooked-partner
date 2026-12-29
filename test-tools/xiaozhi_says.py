"""Say (type) things to the real XiaoZhi during a round; print his reply, the tools he calls, and what the chef then does.
Run with py-xiaozhi's Python:  xiaozhi_says.py "你负责洗碗" "你在干嘛？"   Needs `chef-agent remote` and a running round. Online: the text goes to xiaozhi.me."""
import asyncio,inspect,json,os,sys,time
os.environ["XIAOZHI_GAME"]="1"; os.environ.setdefault("XIAOZHI_DATA_DIR",os.path.expanduser("~/Games/py-xiaozhi-data")); sys.path.insert(0,os.path.expanduser("~/Games/py-xiaozhi"))
import websockets
from src.mcp.mcp_server import McpServer
from src.mcp.tools import kitchen
c=json.load(open(os.path.expanduser("~/Games/py-xiaozhi-data/config/config.json")))["SYSTEM_OPTIONS"]; n=c["NETWORK"]
H={"Authorization":"Bearer "+(n["WEBSOCKET_ACCESS_TOKEN"] or ""),"Protocol-Version":"1","Device-Id":c["DEVICE_ID"],"Client-Id":c["CLIENT_ID"]}
WATCH=float(os.environ.get("WATCH","9")) # seconds to watch the chef after each sentence
async def chef(**ask):
    try:
        r,w=await asyncio.open_connection("127.0.0.1",48921); w.write((json.dumps(ask)+"\n").encode()); await w.drain(); a=json.loads(await r.readline()); w.close(); return a
    except (OSError,ValueError): return {}
async def main():
    srv=McpServer(); staged=[]; kitchen.register_kitchen_tools(staged.append); srv.add_tools_atomic(staged)
    async with websockets.connect(n["WEBSOCKET_URL"],additional_headers=H,open_timeout=15) as w:
        t=time.time(); sid=None
        await w.send(json.dumps({"type":"hello","version":1,"features":{"mcp":True},"transport":"websocket","audio_params":{"format":"opus","sample_rate":16000,"channels":1,"frame_duration":60}}))
        async def back(m):
            await w.send(json.dumps({"session_id":sid,"type":"mcp","payload":json.loads(m) if isinstance(m,str) else m})); return True
        srv.set_send_callback(back)
        async def pump(limit,until=False):
            nonlocal sid; said=[]; end=time.time()+limit
            while time.time()<end:
                try: m=await asyncio.wait_for(w.recv(),max(.1,end-time.time()))
                except asyncio.TimeoutError: break
                if isinstance(m,bytes): continue
                d=json.loads(m); k=d.get("type")
                if k=="hello": sid=d["session_id"]
                elif k=="mcp":
                    p=d["payload"]
                    if p.get("method")=="tools/call": print(f"  {time.time()-t:.1f}s calls {p['params']['name']} {json.dumps(p['params'].get('arguments'),ensure_ascii=False)}")
                    r=srv.parse_message(p) if hasattr(srv,"parse_message") else srv.handle_message(p)
                    if inspect.isawaitable(r): await r
                elif k=="tts" and d.get("state")=="sentence_start": said.append(d.get("text",""))
                elif k=="tts" and d.get("state")=="stop" and until: break
                elif k in("alert","error","goodbye"): print("  server:",d)
            return said
        await pump(4)
        for q in sys.argv[1:]:
            print("You:",q); t=time.time(); doing=[]
            async def watch():
                last=None
                while True:
                    s=await chef(cmd="status"); a=s.get("chef_is")
                    if a and a!=last: doing.append(f"{time.time()-t:.1f}s {a}"); last=a
                    await asyncio.sleep(.15)
            job=asyncio.create_task(watch())
            await w.send(json.dumps({"session_id":sid,"type":"listen","state":"detect","text":q}))
            said=await pump(14,True); print("XiaoZhi:"," ".join(said) or "(nothing)",f" (finished at {time.time()-t:.1f}s)")
            await asyncio.sleep(max(0,WATCH-(time.time()-t))); job.cancel(); print("  chef:"," | ".join(doing) or "(no status)")
asyncio.run(main())
