#!/bin/zsh
# watch.sh SECONDS : wait (or until the round ends), then report score, waits and problems of the duo test
cd ${0:A:h}; for i in $(seq 1 $1); do sleep 1; [ $i -gt 5 ] && tail -1 ticks.txt 2>/dev/null | grep -q '"Lobbies"' && break; done
python3 report.py; echo "--- waits"; grep -hE "waiting" one.txt two.txt | cut -c1-240 | tail -${2:-6}
echo "--- problems"; grep -hE "timed out|blocked|no path|accept|gone|knocked|moves here|steady|controls" one.txt two.txt | sed -E 's/ at \[[^]]*\]//' | sort | uniq -c | sort -rn | head -12; echo "--- raft/fire"; grep -hE "raft|fire" one.txt two.txt | head -8; grep -c Error ../BepInEx/LogOutput.log
