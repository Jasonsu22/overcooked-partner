"""Tonight's real conversation, played back faster through the real safety net: how often would the second voice speak now?"""
import asyncio,json,os,sys,time
os.environ["XIAOZHI_GAME"]="1"; os.environ["KITCHEN_PORT"]="48999"; sys.path.insert(0,os.path.expanduser("~/Games/py-xiaozhi"))
from types import SimpleNamespace as N
import src.plugins.answer_guard as G
from src.mcp.tools import kitchen
X=14.0
if len(sys.argv)>1: G.GRACE=float(sys.argv[1])
for k in("ANSWER_WITHIN","GRACE","QUIET_FIRST","CHAT_POLL","SMALL_NEWS_AFTER","NOISE_AFTER"): setattr(G,k,getattr(G,k)/X)
G.CHAT_AFTER=(999,999)
R=[json.loads(l) for l in open(os.path.expanduser("~/Games/Overcooked2-Mod/dash/voice.jsonl"))]; R=[r for r in R if r["kind"] in("said","speaks")]
clips=[]; notes=[]
async def main():
    g=G.AnswerGuardPlugin(); g._ctx=N(is_speaking=lambda:False,event_bus=N(emit=lambda *a,**k:asyncio.sleep(0))); g._started=True; g.in_round=True
    async def say(clip,note): clips.append((clip,note))
    async def ask(**a):
        if a.get("cmd")=="note": notes.append(a["text"])
        return {"ok":True}
    g.say=say; kitchen.ask_chef=ask; t0=R[0]["t"]; began=time.monotonic()
    for i,r in enumerate(R):
        await asyncio.sleep(max(0,(r["t"]-t0)/1000/X-(time.monotonic()-began)))
        if r["kind"]=="said":
            await g.on_json({"type":"stt","text":r["text"]}); await g.on_json({"type":"tts","state":"start"})
            if i and R[i-1]["kind"]=="speaks" and r["t"]-R[i-1]["t"]<2500: await g.on_json({"type":"tts","state":"stop"}) # cut off: the server ends the turn at once
        else:
            await g.on_json({"type":"tts","state":"sentence_start","text":r["text"]})
            if i+1==len(R) or R[i+1]["kind"]=="said": await g.on_json({"type":"tts","state":"stop"})
    await asyncio.sleep(1); print(len([r for r in R if r["kind"]=="said"]),"sentences of yours | second voice:",len(clips),clips[:3],"| he picks it up himself:",len(notes),notes[:4])
asyncio.run(main())
