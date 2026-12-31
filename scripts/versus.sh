#!/bin/zsh
# versus.sh ROUNDS SECONDS "OLD PARTS" KITCHEN...   Old and new behaviour take turns in the same kitchens (CHEF_OLD, see agent/src/skills.rs). Results: recordings/versus on the portable disk.
D=${0:A:h}; cd $D; N=$1; S=$2; P=$3; shift 3; R=/Volumes/Portable-SSD/Overcooked2-Agent/recordings/versus; mkdir -p $R || exit 1
for i in $(seq 1 $N); do for k in "$@"; do for v in old new; do
  F=$(df -m /System/Volumes/Data | awk 'END{print $4}'); [ $F -lt 3000 ] && { echo "stopped: only $F MB free on the Mac"; exit 1; }
  pgrep -f '^[^ ]*zsh [^ ]*together\.sh|^[^ ]*[Pp]ython[^ ]* ([^ ]+ )?[^ ]*main\.py --mode tui' >/dev/null && { echo "stopped: someone is playing"; exit 1; }
  test-tools/game.sh stop; sleep 1; O=; [ $v = old ] && O=$P
  CHEF_OLD=$O ./duo.sh $S $k > test-tools/duo.txt 2>&1 || { echo "$k $v $i: did not start: $(tail -1 test-tools/duo.txt | cut -c1-120)"; continue; }
  T=$R/$k-$v-$i; mkdir -p $T; cp test-tools/{one,two,ticks,duo}.txt $T/; echo "$v $i | $(python3 test-tools/oneline.py $T)"
done; done; done
test-tools/game.sh stop; echo "versus done"
