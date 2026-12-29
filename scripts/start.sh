#!/bin/zsh
# Start this modded copy. The game needs Steam signed in, or it hangs on the title page.
cd ${0:A:h}; LOG="$HOME/Library/Application Support/Steam/logs/connection_log.txt"
signed_in() { pgrep -x steam_osx >/dev/null && tail -400 "$LOG" 2>/dev/null | grep -oE '\] \[(Logged On|Logged Off|Logging On|Connecting)' | tail -1 | grep -q "Logged On" }
if ! signed_in; then
  echo "Opening Steam..."; open -g -a Steam
  for i in {1..60}; do signed_in && break; sleep 1; done
  signed_in || { echo "Steam is not signed in. Sign in to Steam, then run this again."; exit 1; }
  sleep 4 # let Steam finish starting its game service
fi
SteamAppId=728880 SteamGameId=728880 exec ./run_bepinex.sh -logFile "$PWD/player.log" -screen-fullscreen 0 -screen-width 1440 -screen-height 900 # half the Retina size: much lighter, above all while recording
