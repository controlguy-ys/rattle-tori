// shots.mjs CHAPTER WARMUP W H "x,y,z,yaw,pitch,mood,kinds" ... renders each view in its own process share and joins them in a sheet
import { load } from './host.mjs'; import { png } from './png.mjs';
const h = await load(); h.build(); const [ch, steps, W, H, ...views] = process.argv.slice(2); const w = +W, hh = +H, cols = Math.min(2, views.length), rows = Math.ceil(views.length / cols);
const out = new Uint8Array(cols * w * rows * hh * 4); h.call('start', +ch, 0, 26, 7, 0, 0); for (let i = 0; i < +steps; i++) h.call('step', 16667, 0, 0, 0, i % 12 === 11 ? 16 : 0, 0, 0);
views.forEach((v, k) => { if (v !== 'play') h.call('look', ...v.split(',').map(Number)); h.call('render', w, hh, 0, hh); const src = new Uint8Array(h.buf(), Number(h.x.picture(BigInt(h.w))), w * hh * 4); const ox = (k % cols) * w, oy = (k / cols | 0) * hh; for (let y = 0; y < hh; y++) out.set(src.subarray(y * w * 4, (y + 1) * w * 4), ((oy + y) * cols * w + ox) * 4); });
png('out/shots.png', cols * w, rows * hh, out); console.log('pc', h.hud()[24], h.text(0), h.text(1));
