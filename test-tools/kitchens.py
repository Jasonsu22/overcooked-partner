"""Every kitchen: latest and best score in the first 100 s, full games, star limits."""
import json,os,glob,re
V="/Volumes/Portable-SSD/Overcooked2-Agent/recordings/"; S={}
for l in open(os.path.expanduser("~/Games/Overcooked2-Mod/stars.txt")): S[l.split()[0]]=[int(x) for x in re.findall(r" star\d=(\d+)",l)]
def end(d):
    try: size=os.path.getsize(d+"/ticks.txt"); f=open(d+"/ticks.txt","rb"); f.seek(max(0,size-400000)); L=f.read().decode(errors="ignore").splitlines()[1:]
    except OSError: return None
    for l in reversed(L):
        try: m=json.loads(l); return m["score"],m["elapsed"]
        except (ValueError,KeyError): pass
R={}
for d in glob.glob(V+"*/*"):
    if not os.path.isdir(d): continue
    b=os.path.basename(d); k=re.match(r"(s_[A-Za-z0-9_]+?)(-(old|new)-\d+)?$",b); k=k and k.group(1)
    if k not in S: continue
    e=end(d)
    if not e or e[1]<60: continue
    r=R.setdefault(k,{"short":[],"full":[]}); (r["full"] if e[1]>125 else r["short"]).append((os.path.getmtime(d+"/ticks.txt"),round(e[0]),round(e[1]),"-old-" in b))
for d in glob.glob(V+"full-*"):
    k=os.path.basename(d)[5:]; e=end(d)
    if k in S and e: R.setdefault(k,{"short":[],"full":[]})["full"].append((os.path.getmtime(d),round(e[0]),round(e[1]),False))
for g in glob.glob(V+"full22/*"):
    e=end(g) if os.path.isdir(g) else None
    if e and e[1]>125: R.setdefault("s_balloon_2_2",{"short":[],"full":[]})["full"].append((os.path.getmtime(g),round(e[0]),round(e[1]),False))
def stars(v,s): return sum(v>=x for x in s)
rows=[]
for k,r in R.items():
    sh=sorted(r["short"]); fu=sorted(r["full"]); rows.append((stars(max([x[1] for x in fu] or [0]),S[k]) if fu else -1,sh[-1][1] if sh else -1,k,sh,fu))
for st,_,k,sh,fu in sorted(rows,reverse=True): print(f"{k:22} latest {sh[-1][1] if sh else '-':>5} best {max([x[1] for x in sh] or [0]):5} | full {[(x[1],x[2]) for x in fu]} | limits {S[k]} | short already {stars(max([x[1] for x in sh] or [0]),S[k])}*")
print(len(R),"played;",len(S),"in stars.txt; not played:",[k for k in S if k not in R])
