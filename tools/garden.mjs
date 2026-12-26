// garden.mjs : stores pictures of the garden of light for gallery.mjs, at some hours of its day
import { load } from './host.mjs'; import fs from 'node:fs'; fs.mkdirSync('out/snap', { recursive: true }); const h = await load(); h.start(21, 0, 24, 7);
for (let t = 0; t < 150; t += 1 / 60) { h.call('step', 16667, 0, 0, 0, 0, 0, 0); if (Math.floor(t / 15) !== Math.floor((t - 1 / 60) / 15)) fs.writeFileSync(`out/snap/21_${String(Math.round(t)).padStart(3, '0')}_6.bin`, new Uint8Array(h.buf(), h.call('frame', 0), h.call('frame', 1))); }
const u = h.hud(); console.log('at', u[32], u[33], u[34], 'goal', h.text(2), 'lamps');
