// Times balanced strips in a few places of the real game, as `N` workers would draw them.
import { load } from './host.mjs'; const h = await load(); h.build(); const N = +(process.argv[2] ?? 8), W = 1280, H = 720;
for (const [ch, steps, look] of [[1, 900], [2, 200], [4, 300], [5, 300], [1, 5, [-800, 1500, -6400, 0, -10, 2]]]) {
  h.call('start', ch, 0, 24, 7, 0, 0); for (let i = 0; i < steps; i++) h.call('step', 16667, 0, 800, 0, i % 9 === 8 ? 16 : 0, 0, 0); if (look) h.call('look', ...look);
  let cut = Array.from({ length: N + 1 }, (_, i) => Math.round(i * H / N)), ms = [], t0 = performance.now(); h.call('render', W, H, 0, H); h.call('render', W, H, 0, H); t0 = performance.now(); h.call('render', W, H, 0, H); const whole = performance.now() - t0;
  for (let it = 0; it < 14; it++) { ms = []; for (let i = 0; i < N; i++) { const t = performance.now(); h.call('render', W, H, cut[i], cut[i + 1]); ms.push(performance.now() - t); } const mean = ms.reduce((a, b) => a + b) / N; let hs = ms.map((m, i) => Math.max(6, (cut[i + 1] - cut[i]) * (mean / m) ** .6)); const s = hs.reduce((a, b) => a + b); let y = 0; if (it < 13) cut = [0, ...hs.map(v => Math.round(y += v * H / s))]; }
  console.log(`ch${ch} whole ${whole.toFixed(0)} ms, ${N} strips: slowest ${Math.max(...ms).toFixed(1)} mean ${(ms.reduce((a, b) => a + b) / N).toFixed(1)} heights ${cut.slice(1).map((c, i) => c - cut[i]).join(' ')}`);
}
