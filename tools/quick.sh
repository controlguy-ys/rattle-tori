#!/bin/bash
# quick.sh : builds the desktop edition only and puts it into the page, for looking at pictures
cd "$(dirname "$0")/.."; bash build.sh > out/b.txt 2>&1; grep -q "^rc 0" out/b.txt || { cut -c1-300 out/b.txt | head -40; exit 1; }
node backend/ir2wasm.mjs out/isekai.ir out/lean.wasm --lean | head -1 | cut -c1-90; cp out/lean.wasm web/v19/isekai.wasm; cp out/kernels.json web/v19/kernels.json
