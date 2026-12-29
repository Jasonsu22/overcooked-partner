#!/bin/zsh
# Voice play: opens Steam and the game if needed, enters a two-player sushi round, then listens.
D=${0:A:h}; PY="$D/voice/.venv/bin/python"
# one listener at a time, or two would steer the same chef
pkill -x chef-agent && { echo "Stopped the listener that was already running."; sleep 1 }
in_round() { "$PY" "$D/test-tools/feed.py" 0.3 2>/dev/null | grep -q '"elapsed"' }
if ! in_round; then
  if ! pgrep -f "^$D/Overcooked2.app/Contents/MacOS" >/dev/null; then
    echo "Opening the game..."; (nohup "$D/start.sh" > "$D/launch.log" 2>&1 &)
    for i in {1..100}; do "$PY" "$D/test-tools/feed.py" 0.1 >/dev/null 2>&1 && break; grep -q "not signed in" "$D/launch.log" && { cat "$D/launch.log"; exit 1 }; sleep 1; done
  fi
  echo "Starting a round..."
  "$PY" "$D/test-tools/startround.py" || echo "I could not get through the menus. Start a round yourself with split keyboard (press E, then split); I will keep listening."
fi
exec "$D/agent/target/release/chef-agent" play
