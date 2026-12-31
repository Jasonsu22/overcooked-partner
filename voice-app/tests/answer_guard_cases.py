import asyncio,os,sys,time; sys.path.insert(0,os.path.expanduser("~/Games/py-xiaozhi")); os.environ["XIAOZHI_GAME"]="1"; os.environ["KITCHEN_TRACE"]=os.devnull; # keep the live dashboard's log out of it
os.environ["XIAOZHI_DATA_DIR"]=os.path.expanduser("~/Games/py-xiaozhi-data")
from types import SimpleNamespace as N
from src.core.event_bus import EventBus,Events
from src.constants.constants import DeviceState as D
from src.mcp.tools import kitchen
import src.plugins.answer_guard as G
G.ANSWER_WITHIN,G.GRACE=0.6,0.2
SEEN=[]
async def case(name,want,run,status=None,opens=True):
    bus=EventBus(); said=[]; notes=[]; g=G.AnswerGuardPlugin(); st={"ok":False}; st.update(status or {})
    class C:
        _boost=N(last_voice=0.0)
        async def write_notification_pcm(s,a): said.append(next(k for k,v in g.clips.items() if v is a))
        async def clear_notification_queue(s): pass
    calls=[]
    async def auto(): calls.append(1); return opens
    async def ask(**a):
        if a.get("cmd")=="note": brought.append(a["text"]); SEEN.append(a["text"]); return {"ok":True}
        return dict(st)
    brought=[]
    kitchen.ask_chef=ask
    ctx=N(get_config=lambda:N(get_config=lambda k,d=None:d),is_audio_channel_opened=lambda:True,event_bus=bus,audio_config=N(OUTPUT_SAMPLE_RATE=24000),is_speaking=lambda:st.get('_sp',False),is_listening=lambda:False)
    async def al(m):
        if m.get("type")=="alert": notes.append(m["message"])
    bus.on(Events.SESSION_MESSAGE,al)
    starts=[]; cuts=[]
    async def cut(reason=None): cuts.append(1)
    async def ut(t,m): starts.append(time.monotonic()); await bus.emit(Events.INCOMING_JSON,{'type':'stt','text':t}); return True
    await g.setup(ctx,N(start_auto_conversation=auto,send_user_text=ut,abort_speaking=cut)); await g.start(); await bus.emit(Events.AUDIO_CODEC_CHANGED,C()); g.codec._boost.last_voice=0.0
    await g.on_device_state_changed(D.LISTENING)
    j=lambda **m: bus.emit(Events.INCOMING_JSON,m)
    await run(N(j=j,bus=bus,g=g,st=st,starts=starts,cuts=cuts,C=C,close=lambda:bus.emit(Events.AUDIO_CHANNEL_CLOSED)))
    got=(said,len(calls)); print("ok  " if got==want else "FAIL",name,got,"brings up:",brought,"in_round:",g.in_round,"" if got==want else f"expected {want}"); await g.stop(); return got==want
s=asyncio.sleep
async def normal(t): await t.j(type="stt",text="你好"); await t.j(type="tts",state="start"); await t.j(type="tts",state="sentence_start",text="你好呀"); await t.j(type="tts",state="stop"); await s(1)
async def nothing(t): await t.j(type="stt",text="你好"); await s(1)
async def toolonly(t): await t.j(type="stt",text="拿鱼"); await t.j(type="tts",state="start"); await t.j(type="tts",state="sentence_start",text="% kitchen.fetch..."); t.g.chef_answered("tool",{"ok":True,"did":"fetching"}); await t.j(type="tts",state="stop"); await s(.5)
async def toolthenspeech(t): await t.j(type="stt",text="拿鱼"); await t.j(type="tts",state="start"); await t.j(type="tts",state="sentence_start",text="% kitchen.fetch..."); await t.j(type="tts",state="stop"); await s(.1); await t.j(type="tts",state="start"); await t.j(type="tts",state="sentence_start",text="好嘞"); await s(.8)
async def talkover(t): await t.j(type="stt",text="一"); await t.j(type="tts",state="start"); await t.j(type="stt",text="二"); await t.j(type="tts",state="stop"); await s(.3); await t.j(type="tts",state="start"); await t.j(type="tts",state="sentence_start",text="好"); await s(.8)
async def falsepromise(t): await t.j(type="stt",text="拿番茄"); t.g.chef_answered("speech",{"ok":False,"why":"no tomato"}); await t.j(type="tts",state="start"); await t.j(type="tts",state="sentence_start",text="马上到"); await t.j(type="tts",state="stop"); await s(.3)
async def honest(t): await t.j(type="stt",text="拿番茄"); t.g.chef_answered("speech",{"ok":False,"why":"no tomato"}); t.g.chef_answered("tool",{"ok":False,"why":"no tomato"}); await t.j(type="tts",state="start"); await t.j(type="tts",state="sentence_start",text="没有番茄哦"); await t.j(type="tts",state="stop"); await s(.3)
async def quietclose(t): await s(.7); await t.g.on_device_state_changed(D.IDLE); await t.close(); await s(1)
async def midclose(t): await t.j(type="stt",text="你好"); await t.close(); await s(1)
async def bye(t): await t.j(type="stt",text="拜拜"); await t.j(type="tts",state="start"); await t.j(type="tts",state="sentence_start",text="拜拜"); await t.close(); await s(1)
async def pressed_r(t): await t.g.on_device_state_changed(D.IDLE); await s(.8); await t.close(); await s(1)
async def button(t): await t.j(type="stt",text="你好"); await t.bus.emit(Events.UI_ABORT_REQUEST); await s(1)
async def chefails(t): await s(.7); t.st["last_request"]="failed: hands full"; await s(1.2)
async def chefstop(t): await s(.7); t.st["last_request"]="failed: stopped"; await s(1.2)
async def cheftwice(t): await s(.7); t.st["requests_failed"]=1; await s(.7); t.st["requests_failed"]=2; await s(.8)
R={"ok":True,"in_round":True,"last_request":""}

G.OVER_AFTER,G.OVER_ANYWAY=.3,.6
G.prefs.patience=lambda: 1.0 # the player's own setting must not change the timing here
G.QUIET_FIRST,G.CHAT_AFTER,G.CHAT_POLL,G.NOISE_AFTER,G.SMALL_NEWS_AFTER=.8,(2.0,2.2),.2,3.0,1.5
import numpy as np
from src.audio_processing.voice_boost import VoiceBoost
C0={"ok":True,"in_round":True,"last_request":"","event":None,"event_id":0}
async def answer(t): await t.j(type="tts",state="start"); await t.j(type="tts",state="sentence_start",text="我在切黄瓜"); await t.j(type="tts",state="stop")
def n(t,want): assert len(t.starts)==want,f"{len(t.starts)} starts, expected {want}"
async def quiet(t): await s(1.6); n(t,0); await s(1.2); n(t,1); await answer(t); await s(1.5); n(t,1); await s(1.5); n(t,2)
async def event(t): await s(1); n(t,0); t.st.update(event="fire",event_id=1); await s(.7); n(t,1); await answer(t); await s(1); n(t,1)
async def jasontalks(t):
    for i in range(14): t.g.codec._boost.last_voice=time.monotonic(); t.st.update(event="fire",event_id=1); await s(.2)
    n(t,0); await s(.4); n(t,0); await s(1); n(t,1)
async def music(t): # the menu music comes back as notes: no answer, and his own turn comes just as soon
    await s(1); await t.j(type="stt",text="\u266a\u266a\u3002"); await s(.1); assert len(t.cuts)==1 and t.g.turn is None; await s(1.6); n(t,1)
async def hespeaks(t): t.st["_sp"]=True; await s(2.8); n(t,0); t.st["_sp"]=False; await s(1); n(t,0); await s(1.8); n(t,1)
async def pending(t): await t.j(type="stt",text="拿鱼"); await s(.4); n(t,0)
async def hush(t): await t.j(type="stt",text="安静一点"); await answer(t); await s(3.2); n(t,0); await t.j(type="stt",text="陪我聊聊天"); await answer(t); await s(3); n(t,1)
async def notround(t): t.st["in_round"]=False; await s(1.6); n(t,0); await s(1.4); n(t,1); await answer(t); await s(2.5); n(t,1); await s(3); n(t,2)
async def alone(t):
    G.BETWEEN_ROUNDS=1; t.st["in_round"]=False; await s(3); n(t,1); await answer(t); await s(6); n(t,1); await t.j(type="stt",text="还在吗"); await answer(t); await s(3.2); n(t,2); G.BETWEEN_ROUNDS=4
async def overnoise(t): # music on the results screen all the time
    async def hum():
        while True: t.g.codec._boost.last_voice=time.monotonic(); await s(.1)
    h=asyncio.ensure_future(hum()); await s(.6); t.st.update(in_round=False,event='the round is over, final score 480',event_id=1); await s(1.6); h.cancel(); n(t,1)
async def micoff(t): await t.g.on_device_state_changed(D.IDLE); await s(3); n(t,0)
async def noise(t):
    e=time.monotonic()+6.5
    while time.monotonic()<e: t.g.codec._boost.last_voice=time.monotonic(); await s(.1)
    assert t.starts
async def silentcloud(t): await s(7.5); assert len(t.starts)==2,len(t.starts)
async def dish(t): await s(.5); t.st.update(event='served Sushi_Fish, +60',event_id=1); await s(.6); n(t,0); await s(.8); n(t,1)
async def over(t): await s(.5); t.st.update(in_round=False,event='the round is over, score 480',event_id=1); await s(.9); n(t,1); await answer(t); t.st['event']=None; await s(1.5); n(t,1)
async def oldchef(t): t.st.clear(); t.st.update(ok=False,why="unknown command"); await s(3); n(t,0)
R={"ok":True,"in_round":True,"last_request":""}
async def main():
    old=[("normal answer",([],0),normal),("cloud sends nothing",([],0),nothing),("tool call, no speech",([],0),toolonly),("tool call, then speech",([],0),toolthenspeech),("talking over him",([],0),talkover),("promised, but not in this kitchen",([],0),falsepromise),("refused and said so",([],0),honest),("server hangs up in a quiet round",([],1),quietclose,R),("server hangs up, nobody playing",([],0),quietclose),("connection drops mid-question",(["lost"],1),midclose),("player said bye",([],0),bye,R),("player switched the mic off",([],0),pressed_r,R),("player interrupts with x",([],0),button),("chef fails a request",([],0),chefails,R),("chef was told to stop",([],0),chefstop,R),("same failure twice",([],0),cheftwice,{**R,"last_request":"failed: x","requests_failed":0})]
    new=[("speaks up when quiet, then again",quiet),("speaks up for news, once",event),("never while Jason talks, then does",jasontalks),("never while he talks himself",hespeaks),("music is nobody talking",music),("not while an answer is due",pending),("hush and back",hush),("between rounds too, less and less",notround),("not with the mic off",micoff),("steady noise does not mute him",noise),("two silent starts, then he waits",silentcloud),("a served dish can wait",dish),("tells the result after the round, once",over),("chef without the chat command",oldchef),("between rounds: not to an empty room",alone),("the end of a round, in spite of music",overnoise)]
    r=[]; part=sys.argv[1]
    if part=="old":
        G.CHAT_AFTER=(99,99)
        for a in old: r.append(await case(*a))
    else:
        for name,f in (new[int(sys.argv[2])::3] if len(sys.argv)>2 else new):
            try: r.append(await case(name,([],0) if f is not pending else ([],0),f,C0))
            except AssertionError as e: print("FAIL",name,e); r.append(False)
    if part=="old":
        G.CHAT_AFTER=(99,99)
        async def inround(f,t): t.g.in_round=True; await f(t)
        import functools
        for name,f,want in [("in a round: cloud silent",nothing,["no answer yet"]),("in a round: promised, not here",falsepromise,["request failed: no tomato"]),("in a round: talked over",talkover,[]),("in a round: normal",normal,[])]:
            got=[]; SEEN.clear(); ok=await case(name,([],0),functools.partial(inround,f),R); ok=ok and SEEN==want; print("   brought up",SEEN,"wanted",want,"ok" if SEEN==want else "FAIL"); r.append(ok)
    print(f"{sum(r)}/{len(r)}")
asyncio.run(main())
