#!/bin/zsh
# survey.sh SECONDS KITCHEN...   Both chefs play each kitchen from its start; one line per kitchen goes to the results file. Recordings go to the portable disk.
D=${0:A:h}; cd $D; S=$1; shift; R=/Volumes/Portable-SSD/Overcooked2-Agent/recordings/survey; mkdir -p $R || exit 1
for k in "$@"; do
  F=$(df -m /System/Volumes/Data | awk 'END{print $4}'); [ $F -lt 3000 ] && { echo "stopped: only $F MB free on the Mac"; break; }
  pgrep -f '^[^ ]*zsh [^ ]*together\.sh|^[^ ]*[Pp]ython[^ ]* ([^ ]+ )?[^ ]*main\.py --mode tui' >/dev/null && { echo "stopped: someone is playing"; break; }
  test-tools/game.sh stop; sleep 1
  ./duo.sh $S $k > test-tools/duo.txt 2>&1 || { echo "$k: did not start: $(tail -1 test-tools/duo.txt | cut -c1-120)"; continue; }
  mkdir -p $R/$k; cp test-tools/{one,two,ticks,duo}.txt $R/$k/; python3 test-tools/oneline.py $R/$k
done
test-tools/game.sh stop; echo "survey done"
