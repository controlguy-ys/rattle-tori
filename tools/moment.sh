#!/bin/bash
# moment.sh NAME CHAPTER SOUND,COUNT,GAP[,SKIP] [SLOT] : plays up to a moment, stores a series of pictures and draws them with ray tracing on one sheet
cd "$(dirname "$0")/.."; export SNAP=out/moment/$1; rm -rf $SNAP out/moment/$1.d; mkdir -p $SNAP
timeout 100 node tools/bot.mjs $2 --fast --after=$3 | grep stored || { echo "$1: never came"; exit 1; }
timeout 100 node tools/gallery.mjs out/moment/$1.d "$(printf %02d $2)_" --slot=${4:-0} --frames=14 --size=${SIZE:-960x540} > out/moment/$1.txt 2>&1
timeout 60 node tools/sheet.mjs out/moment/$1.jpg 4 480 out/moment/$1.d/*.jpg; grep -v bin out/moment/$1.txt | head -5; echo "out/moment/$1.jpg"
