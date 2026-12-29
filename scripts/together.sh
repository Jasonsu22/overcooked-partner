#!/bin/zsh
# together.sh [--rules] [kitchen]    --rules: without the local model
# Play with XiaoZhi: opens the game, starts a round, puts him on chef 2, then opens the voice chat. q + Return ends the chat and his chef.
D=${0:A:h}; PY="$D/voice/.venv/bin/python"
if [[ $1 == --rules ]]; then shift; else export CHEF_LLM=1; fi # Qwen on this Mac picks among the moves the rules allow (about 3 GB of memory)
pkill -f "chef-agent remote" && sleep 1
if pgrep -x chef-agent >/dev/null; then echo "A chef test is already using the game. Wait until it ends, or stop it with:  pkill -x chef-agent"; exit 1; fi
"$PY" "$D/test-tools/startround.py" ${1:+--level} $1 || echo "I could not start a round. Once the game is open, say 开始游戏."
"$D/agent/target/release/chef-agent" remote > "$D/together.log" 2>&1 & CHEF=$!
trap 'kill $CHEF 2>/dev/null' EXIT INT TERM
nc -z 127.0.0.1 48930 2>/dev/null || (nohup python3 "$D/dash/serve.py" > "$D/dash/serve.log" 2>&1 &)
echo "Dashboard: http://127.0.0.1:48930"
XIAOZHI_GAME=1 "$HOME/Games/xiaozhi.sh"
