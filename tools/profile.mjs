import { load } from './host.mjs'; const h = await load(); h.call('build', 0);
const line = (a, b, n) => { let s = ''; for (let i = 0; i <= n; i++) { const x = a[0] + (b[0] - a[0]) * i / n, z = a[1] + (b[1] - a[1]) * i / n; const g = h.call('ground', x * 100, z * 100) / 100; s += `(${x.toFixed(1)},${z.toFixed(1)})${g < -900 ? '--' : g.toFixed(1)} `; } console.log(s); };
for (const l of process.argv.slice(2)) { const [a, b, c, d, n] = l.split(',').map(Number); console.log('#', l); line([a, b], [c, d], n); }
