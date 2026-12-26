#!/bin/bash
# length.sh [--en] : plays every chapter to its end at a reader's pace and adds up the minutes
cd "$(dirname "$0")/.."; export FLAG=$1 T=out/len${1/--/_}; mkdir -p $T; rm -f $T/*
run() { timeout 560 node tools/bot.mjs $1 $FLAG > $T/$1.txt 2>&1; }; export -f run
ALL="$(seq 0 19) $(seq 22 32) $(seq 33 36) 43 37 38 39 44 40 41 42"
echo $ALL | tr ' ' '\n' | xargs -P 12 -I{} bash -c 'run {}'
for c in $ALL; do grep -q "total" $T/$c.txt || echo "chapter $c did not end: $(tail -n 1 $T/$c.txt | cut -c1-200)"; done
for c in $ALL; do echo "$c $(grep -o 'total [0-9.]* min, [0-9]* lines, fails [0-9]*' $T/$c.txt)"; done | awk '{t+=$3; l+=$5; f+=$8; printf "%s:%s ", $1, $3} END {print "\nminutes", t, "lines", l, "falls", f}'
