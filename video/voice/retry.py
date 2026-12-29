"""retry.py VOICE KEY TEXT...   several spellings of one line; keeps the first that the recogniser reads back with the name right"""
import sys,json,subprocess,shutil,os
v,k,*T=sys.argv[1:]; L=json.load(open("lines.json"))
for n,t in enumerate(T):
    L[k]=t; json.dump(L,open("lines.json","w"),ensure_ascii=False,indent=1); o=subprocess.run([sys.executable,"speak.py",v,k],capture_output=True,text=True).stdout; said=[l for l in o.splitlines() if l.startswith(k+" |")][-1]; print(n,said,flush=True); shutil.copy(f"{v}/{k}.wav",f"{v}/{k}-{n}.wav")
    if any(w in said.lower() for w in ("xiao zhi","xiaozhi","小智")): print("keep",n); break
