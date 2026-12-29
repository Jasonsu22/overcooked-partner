#!/bin/zsh
# ab.sh ROUNDS KITCHEN:SECONDS...   Rules alone, model between similar moves, model leading: full rounds, chef 2 differs, chef 1 always on rules. Results: portable disk, ab-results.txt
D=${0:A:h}; cd $D; N=$1; shift; R=/Volumes/Portable-SSD/Overcooked2-Agent/recordings/ab; mkdir -p $R || exit 1
for n in $(seq 1 $N); do for ks in "$@"; do k=${ks%%:*}; s=${ks##*:}; for m in rules 1 lead; do
  ps axo command | grep -qE "[m]ain.py --mode tui|[t]ogether.sh" && { echo "stopped: someone is playing"; exit 0; }
  [ $(df -m /System/Volumes/Data | awk 'END{print $4}') -lt 3000 ] && { echo "stopped: disk nearly full"; exit 1; }
  test-tools/game.sh stop; sleep 1; if [ $m = rules ]; then env -u CHEF_LLM ./duo.sh $s $k > test-tools/duo.txt 2>&1; else CHEF_LLM=$m ./duo.sh $s $k > test-tools/duo.txt 2>&1; fi || { echo "$k $m did not start"; continue; }
  o=$R/$k-$m-$n; mkdir -p $o; cp test-tools/{one,two,ticks,duo}.txt $o/; echo "$m | $(python3 test-tools/oneline.py $o | cut -c1-150)" | tee -a $R/ab-results.txt
done; done; done; test-tools/game.sh stop; echo "comparison done"
