#!/bin/zsh
# dump.sh KITCHEN...  start each kitchen and save 3 s of the raw feed (floor map, stations, orders) for study
D=${0:A:h:h}; cd $D; R=/Volumes/Portable-SSD/Overcooked2-Agent/recordings/dump; mkdir -p $R
for k in "$@"; do test-tools/game.sh stop; sleep 1; voice/.venv/bin/python test-tools/startround.py --level $k || continue; sleep 9
python3 - $R/$k.json <<'P'
import sys,json; sys.path.insert(0,"test-tools")
from feed import run
o=[m for _,m in run(3)]; e=[m for m in o if "entities" in m][-1]; e["nav"]=[m["nav"] for m in o if "nav" in m][-1]; json.dump(e,open(sys.argv[1],"w"))
P
test-tools/game.sh shot $R/$k.png
done; echo done
