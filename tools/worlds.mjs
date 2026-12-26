// worlds.mjs : the same pictures as the native build's `worlds`, as sums
import { load } from './host.mjs'; const h = await load();
for (const ch of [9, 11, 13, 15, 16, 18, 23, 25, 27, 30, 35, 36, 38, 41, 43]) { h.start(ch, 0, 24, 7); for (let i = 0; i < 420; i++) h.call('step', 16667, 200, 900, 0, i % 20 === 19 ? 16 : 0, 1, 0); h.call('render', 640, 360, 0, 360); let s = 0; for (const c of new Uint32Array(h.buf(), Number(h.x.picture(BigInt(h.w))), 640 * 360)) s = (Math.imul(s, 16777619) ^ c) >>> 0; console.log(ch, s.toString(16).padStart(8, '0')); }
