// atlas.mjs CHAPTER STEPS WxH VIEW.. : views as x,y,z,yaw,pitch,mood in hundredths, or `play`; `@N` runs N more steps
import { load } from './host.mjs'; import { png } from './png.mjs';
const h = await load(), [ch, steps, size, ...views] = process.argv.slice(2), [w, H] = size.split('x').map(Number); let t = performance.now(); h.start(+ch, 0, 24, 7); console.log('build', (performance.now() - t).toFixed(0), 'ms');
const run = n => { for (let i = 0; i < n; i++) { h.call('step', 16667, 0, 0, 0, i % 20 === 19 ? 16 : 0, 0, 0); h.turn(); } }; run(+steps);
const real = views.filter(v => v[0] !== '@'), cols = Math.min(2, real.length), rows = Math.ceil(real.length / cols), out = new Uint8Array(cols * w * rows * H * 4); let k = 0;
for (const v of views) {
  if (v[0] === '@') { run(+v.slice(1)); continue; } if (v !== 'play') h.call('look', ...v.split(',').map(Number)); t = performance.now(); h.call('render', w, H, 0, H); const ms = performance.now() - t;
  const src = new Uint8Array(h.buf(), Number(h.x.picture(BigInt(h.w))), w * H * 4), ox = (k % cols) * w, oy = (k / cols | 0) * H; for (let y = 0; y < H; y++) out.set(src.subarray(y * w * 4, (y + 1) * w * 4), ((oy + y) * cols * w + ox) * 4); k++; console.log(v, ms.toFixed(0), 'ms, tris', h.call('stats', 0), 'inst', h.call('stats', 12), 'spr', h.call('stats', 13));
}
png(`out/atlas${ch}.png`, cols * w, rows * H, out); console.log('meshes', h.call('stats', 9), h.call('stats', 2), h.call('stats', 3), 'land', h.call('stats', 4), h.call('stats', 5), h.call('stats', 6), h.call('stats', 7), 'chunks', h.call('stats', 10), 'props', h.call('stats', 8), 'solids', h.call('stats', 11));
