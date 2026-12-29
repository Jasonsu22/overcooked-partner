"""Can XiaoZhi make the chef's decisions? Kitchen situations with one clearly right move; measures his choice and the time to it.
Run with py-xiaozhi's Python. Online: the text goes to xiaozhi.me."""
import asyncio,json,os,re,statistics,sys,time
import websockets
c=json.load(open(os.path.expanduser("~/Games/py-xiaozhi-data/config/config.json")))["SYSTEM_OPTIONS"]; n=c["NETWORK"]
H={"Authorization":"Bearer "+(n["WEBSOCKET_ACCESS_TOKEN"] or ""),"Protocol-Version":"1","Device-Id":c["DEVICE_ID"],"Client-Id":c["CLIENT_ID"]}
Q=[("木筏","肉已切好在右岸，煎锅都在左岸，木筏现在停在右岸有空位，你在右岸空手。","把肉放上木筏","再切一根黄瓜","原地等待","A"),
("洗碗","干净盘子0个，水槽里有3个脏盘子，有4个订单，菜都切好了。","再切一条鱼","洗盘子","煮更多米饭","B"),
("快糊了","锅里的米饭还有4秒就烧糊，你在锅旁边空手；搭档离锅很远。另有一盘寿司可以上菜，不急。","去上菜","切黄瓜","把锅端离火","C"),
("等搭档","你在木筏上，停在右岸。木筏上的寿司只差鱼，搭档正拿着切好的鱼走过来，2秒就到。","等搭档放鱼","马上开走木筏","下去洗碗","A"),
("先做哪个","订单一：黄瓜寿司，盘里只差黄瓜，黄瓜已切好。订单二：汉堡，什么都没开始。你空手。","去拿汉堡面包","把黄瓜放进盘里","去切肉","B")]
async def main():
    async with websockets.connect(n["WEBSOCKET_URL"],additional_headers=H,open_timeout=15) as w:
        await w.send(json.dumps({"type":"hello","version":1,"transport":"websocket","audio_params":{"format":"opus","sample_rate":16000,"channels":1,"frame_duration":60}})); sid=None
        async def until_stop(limit):
            nonlocal sid; said=[]; t=time.time(); first=None
            while time.time()-t<limit:
                try: m=await asyncio.wait_for(w.recv(),max(.1,limit-(time.time()-t)))
                except asyncio.TimeoutError: break
                if isinstance(m,bytes): continue
                d=json.loads(m)
                if d.get("type")=="hello": sid=d["session_id"]; return said,first
                if d.get("type")=="tts" and d.get("state")=="sentence_start": first=first or time.time()-t; said.append(d.get("text",""))
                if d.get("type")=="tts" and d.get("state")=="stop": break
                if d.get("type") in("alert","error","goodbye"): print("server:",d)
            return said,first
        await until_stop(6); times=[]; right=total=0
        for _ in range(2):
            for name,s,a,b,cc,ok in Q:
                await w.send(json.dumps({"session_id":sid,"type":"listen","state":"detect","text":f"胡闹厨房，你是厨师，选下一步。{s} A{a} B{b} C{cc}。只回答一个字母。"}))
                said,first=await until_stop(12); text="".join(said); m=re.search(r"[ABC]",text.upper()); got=m.group() if m else "-"
                total+=1; right+=got==ok; times+=[first] if first else []; print(f"{name}: {got} (right: {ok}) {first and round(first,2)}s  {text[:50]}",flush=True)
        print(f"right {right}/{total}, time to answer: median {statistics.median(times):.2f}s, slowest {max(times):.2f}s" if times else "no answers")
asyncio.run(main())
