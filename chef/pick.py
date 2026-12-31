"""Picks the chef's next move with the Qwen model on this Mac. JSON lines: {"id":n,"kitchen":text,"moves":[...]} -> {"id":n,"pick":i,"ms":t}. Nothing leaves the Mac."""
import copy,glob,json,os,sys,time
out=sys.stdout; sys.stdout=sys.stderr
import mlx.core as mx
mx.set_cache_limit(256*1024*1024) # every kitchen text has another length: without a limit the freed buffers pile up (17 GB in one evening)
from mlx_lm import load
from mlx_lm.models.cache import make_prompt_cache
HEAD=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"head.txt"),encoding="utf-8").read()
m,tok=load(sorted(glob.glob(os.path.expanduser("~/.cache/huggingface/hub/models--mlx-community--Qwen3.5-4B-MLX-4bit/snapshots/*")))[0])
def text(body): return tok.apply_chat_template([{"role":"user","content":HEAD+"\n"+body}],add_generation_prompt=True,enable_thinking=False,tokenize=False)
MARK="@@"; pre,post=text(MARK).split(MARK); enc=lambda s: tok.encode(s,add_special_tokens=False)
base=make_prompt_cache(m); m(mx.array(enc(pre))[None],cache=base); mx.eval([c.state for c in base])
L=[enc(x)[0] for x in "ABCDEF"]
def pick(kitchen,moves):
    body=kitchen+"\nMoves:\n"+"\n".join(f"{'ABCDEF'[i]} {x}" for i,x in enumerate(moves)); c=copy.deepcopy(base)
    y=m(mx.array(enc(body+post))[None],cache=c)[0,-1]; s=[y[L[i]].item() for i in range(len(moves))]; del c,y; mx.clear_cache(); return s.index(max(s))
pick("Orders: Sushi","serve it|wash plates".split("|"))
print(json.dumps({"ready":True}),file=out,flush=True)
for line in sys.stdin:
    try:
        q=json.loads(line); t=time.time(); print(json.dumps({"id":q["id"],"pick":pick(q["kitchen"],q["moves"][:6]),"ms":round((time.time()-t)*1000)}),file=out,flush=True)
    except Exception as e: print("pick:",e,file=sys.stderr,flush=True)
