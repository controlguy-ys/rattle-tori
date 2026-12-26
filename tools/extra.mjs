// extra.mjs : tries what the auto-player does not: petting, resting, planting, the journal's pages, help options
import { load } from './host.mjs'; const h = await load(); let t = 0; const step = (n = 1, mx = 0, mz = 0, held = 0, down = 0) => { for (let i = 0; i < n; i++) h.call('step', 16667, mx * 1000, mz * 1000, held, i ? 0 : down, 0, 0); };
const u = i => h.hud()[i], ok = (what, yes, note = '') => { console.log(yes ? 'ok  ' : 'BAD ', what, note); if (!yes) process.exitCode = 1; };
const skip = (n) => { for (let i = 0; i < n; i++) step(1, 0, 0, 0, i % 12 === 0 ? 16 : 0); };
const go = (x, z, secs = 30) => { for (let i = 0; i < secs * 60; i++) { const dx = x - u(32), dz = z - u(34), d = Math.hypot(dx, dz); if (d < 1) return true; const a = u(39), f = [Math.sin(a), Math.cos(a)], m = [dx / d, dz / d]; step(1, m[0] * f[1] - m[1] * f[0], m[0] * f[0] + m[1] * f[1], 0, i % 40 === 20 ? 1 : 0); } return false; };
h.start(20, 0, 0, 7, false); skip(120); ok('free roam starts', u(14) === 20 && u(23) === 0, `at ${u(32).toFixed(0)},${u(34).toFixed(0)}`);
go(7, 121); for (let i = 0; i < 5; i++) step(60);
h.call('start', 20, 0, 0, 7, 0, 0); skip(120); const beds = []; ok('to the beds', go(0, 172, 40)); for (let i = 0; i < 400 && u(1) < 3; i++) { step(20); }
// Seeds first: the marker does not help here, so walk a ring around the plaza.
for (const [x, z] of [[-14, 168], [13, 171], [0, 172], [0, 186], [0, 172]]) go(x, z, 20); ok('has seeds', u(1) >= 3, 'seeds ' + u(1)); const had = u(1); go(-8, 177, 20); step(5); const verb = h.text(7); step(1, 0, 0, 0, 2); step(20); ok('plants', u(54) > 0 && u(1) === had - 3, `${verb}, bits ${u(54)}, seeds ${had} -> ${u(1)}`);
h.call('start', 22, 0, 0, 7, 0, 0); skip(900); ok('no page crash', true); const page = (k, i) => { h.call('page', k, i); return h.text(10); };
ok('journal: 32 scraps', Array.from({ length: 32 }, (_, i) => page(0, i)).every(s => s.length > 8) && new Set(Array.from({ length: 32 }, (_, i) => page(0, i))).size === 32); ok('journal: 16 creatures', new Set(Array.from({ length: 16 }, (_, i) => page(1, i))).size === 16, page(1, 3) + ' / ' + page(2, 3));
// A creature near the start of the lake.
h.start(23, 0, 0, 7, false); skip(1500); let pets = 0; for (const [x, z] of [[4, 40], [-3, 66]]) { go(x, z + 0.8, 30); for (let i = 0; i < 30 && !(u(53) > pets); i++) { step(10, 0, 0, 0, /쓰다/.test(h.text(7)) ? 2 : 0); go(x + Math.sin(i), z + Math.cos(i), 1); } ok('petted at ' + x + ',' + z, u(53) > pets, 'bits ' + u(53)); pets = u(53); }
h.call('start', 23, 0, 0, 7, pets, 0); skip(1500); ok('kept after loading', u(53) === pets); step(30); step(1, 0, 0, 0, 128); step(120); ok('sits down', u(58) === 1, 'cam ' + u(39).toFixed(2)); step(400); ok('light comes back', u(0) > 99); step(10, 0, 1); ok('gets up', u(58) === 0);
h.call('assist', 1); ok('scraps in two numbers', (h.call('start', 23, 0xffffffff | 0, 0, 7, 0, 0), skip(60), u(21) === 0xffffff && u(55) === 0xff), u(21) + ' ' + u(55));
