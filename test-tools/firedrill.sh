#!/bin/zsh
# firedrill.sh KITCHEN [cook seconds] : let them cook, freeze both until something burns, then see how fast they put it out
G=${0:A:h:h}; T=${0:A:h}; A="$G/agent/target/release/chef-agent"; PY="$G/voice/.venv/bin/python"; pkill -x chef-agent; pkill -f duo.sh
"$PY" $T/startround.py --fresh --level $1 || exit 1
go() { "$A" play --no-voice --as-one >> $T/one.txt 2>&1 & "$A" play --no-voice >> $T/two.txt 2>&1 & }
rm -f $T/one.txt $T/two.txt; go; sleep ${2:-20}; pkill -x chef-agent; echo "frozen after ${2:-20}s"
"$PY" - $T <<'P'
import sys,time; sys.path.insert(0,sys.argv[1])
from feed import run
t=time.time()
while time.time()-t<45:
    e=[m for _,m in run(.4) if "entities" in m]
    if e and any(x.get("fire") for x in e[-1]["entities"]): print("fire at",round(e[-1]["elapsed"]),"s:",[x["name"] for x in e[-1]["entities"] if x.get("fire")]); break
else: print("nothing caught fire")
P
echo "--- released" | tee -a $T/one.txt >> $T/two.txt; go
"$PY" - $T <<'P'
import sys,time; sys.path.insert(0,sys.argv[1])
from feed import run
t=time.time(); most=0
while time.time()-t<45:
    e=[m for _,m in run(.4) if "entities" in m]
    if not e: continue
    n=sum(bool(x.get("fire")) for x in e[-1]["entities"]); most=max(most,n)
    if n==0: print(f"all fires out after {time.time()-t:.1f} s (most burning at once: {most})"); break
else: print("still burning after 45 s:",n,"things")
P
pkill -x chef-agent; for f in one two; do echo "== $f"; sed -n '/released/,$p' $T/$f.txt | head -22; done
