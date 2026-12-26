#!/bin/bash
# check.sh : compares the WebAssembly of three small programs and of the game with the untouched compiler's x86-64
cd "$(dirname "$0")"; T="timeout 40"
node tools/score.mjs || exit 1
( $T node backend/ir2wasm.mjs out/t1.ir out/t1.wasm >/dev/null && echo "t1 $($T node tests/t1/run.mjs | tr '\n' ' ')" ) &
( $T node backend/ir2wasm.mjs out/t2.ir out/t2.wasm >/dev/null && echo "t2 $($T node tests/t1/t2.mjs)" ) &
( $T node backend/ir2wasm.mjs out/t3.ir out/t3.wasm >/dev/null && $T bash run.sh native.sh t3 tests/t1/main3.rs >/dev/null; echo "t3 $($T node tests/t1/t3.mjs | head -1)" ) &
( $T node backend/ir2wasm.mjs out/isekai.ir out/isekai.wasm --names | head -${1:-6} && $T bash run.sh native.sh isekai src/main.rs dump && $T node tools/diff.mjs | head -3 ) &
wait
# One picture of each world of the second part, by both compilers.
( timeout 60 bash run.sh native.sh isekai src/main.rs worlds > /dev/null 2>&1 ) & ( timeout 60 node tools/worlds.mjs > out/worlds_wasm.txt ) & wait; cmp out/worlds_wasm.txt out/isekai.txt && echo 'new worlds: same pictures'
