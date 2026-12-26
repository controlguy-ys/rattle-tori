#!/bin/bash
# leap.sh : at every new goal first runs off in one direction for a while, and then still has to finish the chapter
cd "$(dirname "$0")/.."; mkdir -p out/leap; rm -f out/leap/*
run() { DIR=$2 timeout 500 node tools/bot.mjs $1 --fast "--leap=*" > out/leap/$1_$2.txt 2>&1; }; export -f run
for c in $(seq 1 19) $(seq 22 32) $(seq 33 36) 43 37 38 39 44 40 41 42; do for d in ${@:-back left right on}; do echo "$c $d"; done; done | xargs -P 12 -L1 bash -c 'run $0 $1'
echo "finished $(grep -l total out/leap/*.txt | wc -l) of $(ls out/leap | wc -l)"; for f in $(grep -L total out/leap/*.txt); do echo "$f $(grep -h -o 'STUCK.*' $f | cut -c1-240)"; done
