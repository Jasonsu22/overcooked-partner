#!/bin/zsh
# raw Blender frames -> warmer, richer ones
cd ${0:A:h}; for p in title replay; do [ -d raw/$p ] || continue; mkdir -p graded/$p; ffmpeg -v error -framerate 30 -i raw/$p/%04d.jpg -vf "eq=saturation=1.28:contrast=1.07:gamma=1.0,colorbalance=rm=.03:bm=-.04:rh=.02:bh=-.03,vignette=PI/6.2" -q:v 2 -start_number 0 -y graded/$p/%04d.jpg; done; ls graded/replay | wc -l
