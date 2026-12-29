#!/bin/zsh
# CHEF_LLM=1 lets the local model choose chef 2's moves among similar ones, CHEF_LLM=lead among everything possible.
# Test: two copies of the planner play both chefs for a while, no voice.  ./duo.sh [seconds] [kitchen]
D=${0:A:h}; A="$D/agent/target/release/chef-agent"; pkill -x chef-agent; rm -f "$D/test-tools/ticks.txt"
"$D/voice/.venv/bin/python" "$D/test-tools/startround.py" --fresh ${2:+--level} $2 || exit 1
env -u CHEF_LLM "$A" play --no-voice --as-one > "$D/test-tools/one.txt" 2>&1 & O=$!; "$A" play --no-voice > "$D/test-tools/two.txt" 2>&1 & T=$!
python3 "$D/test-tools/record.py" ${1:-80} "$D/test-tools/ticks.txt"
kill $O $T 2>/dev/null; wait 2>/dev/null; exit 0
