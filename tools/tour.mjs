// tour.mjs PORT W H OUT CH.. : starts chapters in the real page one after another, takes a picture of each, and reports errors and speed
import { open } from './drive.mjs'; const [port, w, h, out, ...list] = process.argv.slice(2), p = await open('http://localhost:8791/' + (process.env.Q ?? ''), { port: +port, w: +w, h: +h, keep: true, mobile: !!process.env.MOBILE }), ready = "document.getElementById('go')?.disabled === false";
if (!await p.until(ready, 60000)) console.log('not ready', p.logs.slice(0, 3));
for (const ch of list) {
  await p.send('Page.navigate', { url: 'http://localhost:8791/v18/style.css' }); await p.sleep(500); await p.eval(`localStorage.setItem('tori.save', JSON.stringify({ chapter: ${ch}, best: 20, shards: 0xffffff, shards2: 7, pets: 777, flowers: 31, time: 9000, three: true })); 1`); await p.send('Page.navigate', { url: 'http://localhost:8791/' + (process.env.Q ?? '') }); await p.sleep(900); await p.until(ready, 60000); await p.eval("document.getElementById('go').click()"); const t = Date.now(), ok = await p.until("!document.getElementById('hud').hidden && !document.getElementById('loading').classList.contains('on')", 40000), took = Date.now() - t;
  await p.sleep(+(process.env.WAIT ?? 7000)); for (let i = 0; i < +(process.env.LINES ?? 0); i++) { await p.tap('Enter'); await p.sleep(700); }
  const f0 = await p.eval('__stats.size[3]'), t0 = Date.now(); await p.sleep(2000); const f1 = await p.eval('__stats.size[3]'), fps = (f1 - f0) / (Date.now() - t0) * 1000; await p.shot(`${out}_${ch}.jpg`);
  console.log('ch', ch, ok ? `loaded in ${took} ms` : 'NOT LOADED', fps.toFixed(0) + ' fps', JSON.stringify(await p.eval('__stats.size')), 'hud', await p.eval('[__hud()[14], __hud()[50], __hud()[56]].join()'));
}
const bad = p.logs.filter(l => /rror|panic|undefined/.test(l) && !/warning: code/.test(l)); console.log(bad.length ? 'LOG ' + bad.slice(0, 5).join('\n').slice(0, 1500) : 'no errors'); await p.close();
