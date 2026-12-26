import fs from 'node:fs';
const x = (await WebAssembly.instantiate(await WebAssembly.compile(fs.readFileSync('out/t3.wasm')), { env: { panic: i => { throw new Error('panic ' + i); } } })).exports;
const w = x.heapBase.value; x.memory.grow(330); x.run(BigInt(w), 1n); const v = new Uint32Array(x.memory.buffer, w, 1140), want = fs.readFileSync('out/t3.txt', 'utf8').trim().split('\n').map(Number);
let first = -1; for (let i = 0; i < 300; i++) if (v[i] !== want[i]) { first = i; break; } console.log('first difference at triangle', first);

const show = a => [a[999], ...a.slice(1000, 1042)].join(' '); console.log(show([...v])); console.log(show(want));
const F=new Float32Array(1),U=new Uint32Array(F.buffer),f=x=>(U[0]=x,+F[0].toFixed(3)); for (const [a,n] of [[1100,9],[1110,9],[1120,12]]) { console.log('wasm  ',[...v].slice(a,a+n).map(f).join(' ')); console.log('native',want.slice(a,a+n).map(f).join(' ')); }
