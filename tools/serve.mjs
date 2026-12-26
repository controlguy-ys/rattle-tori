// Serves web/ on this computer. With ?report=SECONDS the page posts its timing here, for tests.
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path';
const port = +(process.argv[2] ?? 8791), T = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.json': 'application/json' }, root = path.resolve(process.argv[3] ?? path.join(import.meta.dirname, '../web'));
http.createServer((q, r) => {
  const u = new URL(q.url, 'http://x');
  if (u.pathname === '/__log') { let b = ''; q.on('data', d => b += d).on('end', () => { console.log(b); r.end(); }); return; }
  // Tests also read what the build leaves in out/.
  const f = u.pathname.startsWith('/out/') ? path.resolve(root, '..' + u.pathname) : path.join(root, decodeURIComponent(u.pathname).replace(/\/$/, '/index.html')); if (!u.pathname.startsWith('/out/') && !f.startsWith(root) || !fs.existsSync(f)) { r.writeHead(404).end(); return; }
  r.writeHead(200, { 'content-type': T[path.extname(f)] ?? 'application/octet-stream', 'cache-control': 'no-store' });
  const wait = u.searchParams.get('report'); if (f.endsWith('index.html') && wait) {
    r.end(fs.readFileSync(f, 'utf8').replace('</body>', `<script>{ let up = 0; const go = document.getElementById('go'), iv = setInterval(() => { if (!go.disabled && !up) { up = performance.now(); clearInterval(iv); const ch = ${+(u.searchParams.get('ch') ?? -1)}; if (ch >= 0) { localStorage.setItem('tori.save', JSON.stringify({ chapter: ch, best: Math.max(ch, 1), shards: 0 })); } setTimeout(async () => { const s = window.__stats, a = s.size[3], t = performance.now(); await new Promise(r => setTimeout(r, 2000)); await fetch('/__log', { method: 'POST', body: JSON.stringify({ load: Math.round(up), size: s.size, ms: s.ms, fps: Math.round((s.size[3] - a) / (performance.now() - t) * 1000), q: location.search }) }); }, ${+wait * 1000}); } }, 20); }</script></body>`)); return;
  }
  fs.createReadStream(f).pipe(r);
}).listen(port, '127.0.0.1');
