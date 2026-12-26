#!/bin/bash
# soak.sh LANES : plays the whole story in the real page by touch alone (KEYS=1: by keyboard alone), in pieces side by side, and listens to it
cd "$(dirname "$0")/.."; mkdir -p out/soak; rm -f out/soak/*; export SITE=${SITE:-http://localhost:8793/}
one() { if [ -n "$KEYS" ]; then S="1280 720"; else export TOUCH=1; S="844 390"; fi; EAR=1 MAX=1500000 timeout 1600 node tools/pageplay.mjs $1 $2 $3 $S > out/soak/$2_$3.txt 2>&1; node tools/shut.mjs $1; }; export -f one
printf "%s\n" "9661 0 3" "9662 3 5" "9663 5 8" "9664 8 10" "9665 10 12" "9666 12 14" "9667 14 16" "9668 16 18" "9669 18 22" "9670 22 24" "9671 24 26" "9672 26 28" "9673 28 30" "9674 30 31" "9675 31 33" "9676 33 35" "9677 35 43" "9678 43 38" "9679 38 44" "9680 44 41" "9681 41 20" | xargs -P ${1:-5} -L1 bash -c 'one $0 $1 $2'
for f in out/soak/*.txt; do echo "$(basename $f) $(head -1 $f | cut -c1-260)"; done
