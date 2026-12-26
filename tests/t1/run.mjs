import fs from 'node:fs';
const m = await WebAssembly.compile(fs.readFileSync('out/t1.wasm')); const traps = JSON.parse(fs.readFileSync('out/t1.wasm.traps.json'));
const x = (await WebAssembly.instantiate(m, { env: { panic: i => { throw new Error('panic ' + traps[i]); } } })).exports;
x.memory.grow(4); const w = x.heapBase.value; const v = new DataView(x.memory.buffer);
v.setBigUint64(w + 32768, 4000n, true);
const s = x.fill(BigInt(w), 77n, 0x3f000000n); const f = o => v.getFloat32(w + 32776 + o, true);
console.log(String(BigInt.asUintN(32,BigInt(s))), f(0), f(4), f(8)); for (let i = 0; i < 9; i++) { const b = new DataView(new ArrayBuffer(8)); b.setFloat32(0, 17.75); const r = x.misc(BigInt(w), BigInt(i), BigInt(b.getUint32(0))); b.setUint32(0, Number(BigInt.asUintN(32, r))); console.log(b.getFloat32(0)); };
