// How well strips scale over threads.
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads'; import { load } from './host.mjs';
if (isMainThread) {
  for (const N of [1, 4, 8, 14]) {
    const cut = Array.from({ length: N + 1 }, (_, i) => Math.round(i * 576 / N)); const ws = Array.from({ length: N }, (_, i) => new Worker(new URL(import.meta.url), { workerData: [cut[i], cut[i + 1]] })); await Promise.all(ws.map(w => new Promise(r => w.once('message', r))));
    const all = []; for (let k = 0; k < 40; k++) { const t = performance.now(); const ms = await Promise.all(ws.map(w => new Promise(r => { w.once('message', r); w.postMessage(1); }))); if (k > 15) all.push([performance.now() - t, Math.max(...ms), ms.reduce((a, b) => a + b)]); }
    const avg = j => (all.reduce((a, b) => a + b[j], 0) / all.length).toFixed(1); console.log(`${N} threads: round trip ${avg(0)} slowest ${avg(1)} sum ${avg(2)}`); ws.forEach(w => w.terminate());
  }
} else { const h = await load(); h.build(); h.call('start', 2, 0, 24, 7, 0, 0); for (let i = 0; i < 100; i++) h.call('step', 16667, 0, 800, 0, 0, 0, 0); parentPort.postMessage(0); parentPort.on('message', () => { const t = performance.now(); h.call('render', 1024, 576, ...workerData); parentPort.postMessage(performance.now() - t); }); }
