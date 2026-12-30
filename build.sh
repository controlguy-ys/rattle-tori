#!/bin/bash
# Rattle source -> IR -> WebAssembly for the processor and WGSL for the graphics card. With `web`, also puts them into the page.
cd "$(dirname "$0")"; bash run.sh rb.sh isekai src/main.rs 60 2>&1 | grep -v '^note' ; [ ${PIPESTATUS[0]} = 0 ] || exit 1
node backend/ir2wasm.mjs out/isekai.ir out/isekai.wasm --names | grep -v 'three divide' &
node backend/ir2wgsl.mjs out/isekai.ir out/kernels.json | cut -c1-90 &
[ "$1" = web ] && { node backend/ir2wasm.mjs out/isekai.ir out/lean.wasm --lean | head -1; cp out/lean.wasm web/v19/isekai.wasm; }
wait; [ "$1" = web ] && cp out/kernels.json web/v19/kernels.json; true
[ "$1" = web ] && { bash tools/pocket.sh && cp out/pocket.wasm out/pocket.json web/v19/; }; true
