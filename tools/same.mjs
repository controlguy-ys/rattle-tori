import { load } from './host.mjs';
const h = await load(); h.call('test_world'); h.call('paint'); h.call('test_view', 0, 0, 300, -4000, 0, 0, 1); h.call('render', 640, 360, 0, 1, 16);
const p = new Uint32Array(h.buf(), h.call('picture'), 640 * 360); let s = 0; for (const c of p) s = (Math.imul(s, 16777619) ^ c) >>> 0; console.log('wasm', s.toString(16));
