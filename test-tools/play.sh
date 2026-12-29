#!/bin/zsh
# play.sh <pid|hid> <tag> steps... : focus Overcooked, send only if frontmost, capture before/after
D=${0:A:h}; P=$(pgrep -f "Overcooked2-Mod/Overcooked2.app/Contents/MacOS") || { echo "game not running"; exit 1 }
osascript -e "tell application \"System Events\" to set frontmost of (first process whose unix id is $P) to true"
sleep 0.6
F=$(lsappinfo info -only pid $(lsappinfo front) | grep -oE 'pid = [0-9]+' | grep -oE '[0-9]+')
[[ "$F" == "$P" ]] || { echo "front pid $F, game $P: nothing sent"; exit 2 }
M=$1; T=$2; shift 2; W=$($D/winid $P)
screencapture -x -o -l$W $D/$T-before.png; $D/ockey $P $M "$@"; sleep ${AFTER:-0.4}; lsappinfo info -only pid $(lsappinfo front) | grep -q "pid = $P " || { echo "lost focus, stopping"; exit 3; }; screencapture -x -o -l$W $D/$T-after.png
for f in before after; do sips -Z 1100 $D/$T-$f.png >/dev/null; done; echo "ok window $W"
