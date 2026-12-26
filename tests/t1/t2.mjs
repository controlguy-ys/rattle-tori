import fs from 'node:fs';
const x = (await WebAssembly.instantiate(await WebAssembly.compile(fs.readFileSync('out/t2.wasm')), { env: { panic: i => { throw new Error('panic ' + i); } } })).exports;
const w = x.heapBase.value; x.memory.grow(4); x.run(BigInt(w), 1n); const v = new DataView(x.memory.buffer), n = Number(v.getBigUint64(w + 16384, true));
const want = fs.readFileSync('out/t2.txt', 'utf8').trim().split('\n').map(Number); let bad = {}; const F = new Float32Array(1), U = new Uint32Array(F.buffer), f = x => (U[0] = x, F[0]);
for (let i = 0; i < n; i++) { const g = v.getUint32(w + i * 4, true); if (g !== want[i]) (bad[i % 25] ??= []).push([f(g), f(want[i])]); } console.log(n, want.length); for (const k in bad) console.log(k, bad[k].length, JSON.stringify(bad[k].slice(0, 3)));
