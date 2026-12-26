import fs from 'node:fs'; import { load } from './host.mjs'; import { png } from './png.mjs';
const h = await load(); h.call('test_world'); h.call('paint'); const nb = fs.readFileSync('out/world.bin');
// find the shadow map: search the start of the first differing region
const a = new Uint16Array(h.buf(), h.w, h.size >> 1), b = new Uint16Array(nb.buffer, nb.byteOffset, h.size >> 1);
let s = 27710836 >> 1; const S = 3072; const lo = s - (S * S);
let best = null; let i0 = Infinity, i1 = 0, n = 0, gt = 0, lt = 0, z = 0; for (let i = lo; i < s + S * S; i++) if (a[i] !== b[i]) { i0 = Math.min(i0, i); i1 = Math.max(i1, i); n++; if (a[i] === 0) z++; else if (a[i] > b[i]) gt++; else lt++; }
console.log({ n, z, gt, lt, i0, i1 });
let shown = 0; for (let i = i0; i <= i1 && shown < 12; i++) if (a[i] !== b[i] && a[i]) { console.log(i - i0, a[i], b[i]); shown++; }
const rows = new Map(); for (let i = i0; i <= i1; i++) if (a[i] !== b[i]) { const r = (i - i0) / S | 0; rows.set(r, (rows.get(r) ?? 0) + 1); } console.log([...rows].slice(0, 20).join(' '));
