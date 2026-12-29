#!/bin/zsh
# game.sh pid | stop | shot FILE
G=${0:A:h:h}; P=$(pgrep -f "^$G/Overcooked2.app/Contents/MacOS")
case $1 in pid) echo $P;; stop) [ -n "$P" ] && kill $P; sleep 2;; shot) screencapture -x -o -l$(${0:A:h}/winid $P) $2 && sips -Z 900 $2 >/dev/null;; esac
