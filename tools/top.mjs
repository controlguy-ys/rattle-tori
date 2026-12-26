import fs from 'node:fs'; const f = fs.readdirSync('out/prof').map(x => 'out/prof/' + x)[0]; const p = JSON.parse(fs.readFileSync(f));
const self = new Map(), dt = p.timeDeltas, by = new Map(p.nodes.map(n => [n.id, n])); p.samples.forEach((s, i) => { const n = by.get(s).callFrame.functionName; self.set(n, (self.get(n) ?? 0) + dt[i]); });
[...self].sort((a, b) => b[1] - a[1]).slice(0, 16).forEach(([n, t]) => console.log((t / 1000).toFixed(0).padStart(7), 'ms', n));
