"""Can the language model on this Mac make the chef's decisions? Same situations as xiaozhi_decides.py, order of the answers rotated."""
import re,statistics,sys,time
from mlx_lm import load,generate
src=open(sys.argv[1]).read(); ns={}; exec("Q="+src.split("Q=",1)[1].split("async def main",1)[0],ns)
for name in sys.argv[2:]:
    m,tok=load(name); times=[]; right=total=0; miss=[]
    for warm in (1,0):
        for title,s,*opts,ok in ns["Q"]:
            good=opts["ABC".index(ok)]
            for r in range(3):
                o=opts[r:]+opts[:r]; p=f"你是《胡闹厨房》的厨师，选最好的下一步。\n情况：{s}\nA {o[0]}\nB {o[1]}\nC {o[2]}\n只回答一个字母。"
                x=tok.apply_chat_template([{"role":"user","content":p}],add_generation_prompt=True,enable_thinking=False)
                t=time.time(); a=generate(m,tok,x,max_tokens=3); d=time.time()-t
                if warm: break
                g=re.search("[ABC]",a); hit=bool(g) and o["ABC".index(g.group())]==good; total+=1; right+=hit; times.append(d)
                if not hit: miss.append(title)
            if warm: break
    print(name.split("--")[-1].split("/")[0],f"right {right}/{total}, median {statistics.median(times)*1000:.0f} ms, slowest {max(times)*1000:.0f} ms, missed: {miss}",flush=True)
