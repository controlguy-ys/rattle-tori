// kern.mjs JSON [PICTURE] : compares a kernel on the graphics card with the same kernel on the processor
import { open } from './drive.mjs'; import fs from 'node:fs'; const o = JSON.parse(process.argv[2] ?? '{}'); fs.copyFileSync('tools/kern.js', 'out/kern.js');
const p = await open('http://localhost:8791/v19/style.css', { port: o.port ?? 9381, w: o.w ?? 640, h: o.h ?? 360 }); await p.sleep(300);
p.eval(`import('/out/kern.js').then(m => m.run(${JSON.stringify(o)})).then(r => { window.done = r; }, e => { window.done = { fail: String(e.stack ?? e) }; })`); await p.until('!!window.done', 50000);
console.log(JSON.stringify(await p.eval('window.done')), p.logs.join('|')); if (process.argv[3]) await p.shot(process.argv[3]); await p.close();
