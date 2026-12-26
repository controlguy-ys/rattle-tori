// Plays the same 300 steps as the native build's main, and compares the whole memory with its dump.
import fs from 'node:fs'; import { load } from './host.mjs'; import { png } from './png.mjs';
const h = await load(); h.build(); h.call('start', 1, 0, 26, 1, 0, 0); for (let i = 0; i < 300; i++) h.call('step', 16667, 0, 1000, 0, i % 20 === 0 ? 17 : 0, 0, 0); h.call('look', 0, 900, -5200, 10, -12, 0); h.call('render', 640, 360, 0, 360);
const a = new Uint32Array(h.buf(), h.w, h.size >> 2), nb = fs.readFileSync('out/world.bin'), b = new Uint32Array(nb.buffer, nb.byteOffset, h.size >> 2), at = Number(h.x.picture(BigInt(h.w))) - h.w;
let n = 0, first = -1, px = 0; for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) { n++; if (first < 0) first = i; } for (let i = 0; i < 640 * 360; i++) if (a[(at >> 2) + i] !== b[(at >> 2) + i]) px++;
let s = 0; for (let i = 0; i < 640 * 360; i++) s = (Math.imul(s, 16777619) ^ a[(at >> 2) + i]) >>> 0; console.log('hash', s.toString(16), 'different words', n, 'first at byte', first * 4, 'different pixels', px);
png('out/native.png', 640, 360, nb.subarray(at, at + 640 * 360 * 4)); png('out/wasm.png', 640, 360, new Uint8Array(h.buf(), h.w + at, 640 * 360 * 4));
