// look.mjs CHAPTER STEPS VIEW.. : a view is x,y,z,yaw,pitch,mood in hundredths, or `play` for the game's own camera
import { load } from './host.mjs'; import { png } from './png.mjs';
const h = await load(), [ch, steps, ...views] = process.argv.slice(2); let t = performance.now(); h.build(); console.log('build', (performance.now() - t).toFixed(0), 'ms, world', (h.size / 1e6).toFixed(1), 'MB');
h.call('start', +ch, 0, 26, 7, 0, 0); for (let i = 0; i < +steps; i++) h.call('step', 16667, 0, 0, 0, i % 30 === 29 ? 16 : 0, 0, 0);
const W = 1280, H = 720; let k = 0;
for (const v of views) { if (v !== 'play') h.call('look', ...v.split(',').map(Number)); t = performance.now(); h.call('render', W, H, 0, H); console.log(v, 'render', (performance.now() - t).toFixed(0), 'ms, tris', h.call('stats', 0), 'verts', h.call('stats', 1)); png(`out/look${k++}.png`, W, H, new Uint8Array(h.buf(), h.x.picture(BigInt(h.w)) !== undefined ? Number(h.x.picture(BigInt(h.w))) : 0, W * H * 4)); }
console.log([...Array(14).keys()].map(i => h.call('stats', i)).join(' '), '| pc', h.hud()[24], '| line', h.text(0), h.text(1));
