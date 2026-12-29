#!/bin/zsh
# Talk with the agent, without the game. Ctrl+C ends the chat and saves what it should remember in memory.json.
D=${0:A:h}; [[ "$1" == "--forget" ]] && { rm -f "$D/memory.json"; echo "Memory erased."; exit 0 }
exec "$D/.venv/bin/python" -I "$D/chat.py" "$@" 2> "$D/chat.log"
