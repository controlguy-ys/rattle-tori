#!/bin/bash
# soak2.sh LANES "PORT FROM TO" .. : the same as soak.sh for some pieces only
cd "$(dirname "$0")/.."; export SITE=${SITE:-http://localhost:8793/}; n=$1; shift
one() { TOUCH=1 EAR=1 MAX=1500000 timeout 1600 node tools/pageplay.mjs $1 $2 $3 844 390 > out/soak/$2_$3.txt 2>&1; node tools/shut.mjs $1; }; export -f one
printf "%s\n" "$@" | xargs -P $n -L1 bash -c 'one $0 $1 $2'
