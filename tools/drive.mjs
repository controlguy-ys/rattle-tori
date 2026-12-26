// Drives a headless Chrome of its own over the DevTools protocol: real keys, clicks and pictures.
import { spawn } from 'node:child_process'; import fs from 'node:fs'; import path from 'node:path';
export async function open(url, { w = 1280, h = 720, mobile = false, port = 9333, keep = false } = {}) {
  const dir = path.resolve('out/drive' + port); if (!keep) fs.rmSync(dir, { recursive: true, force: true });
  const p = spawn(process.env.CHROME ?? 'C:/Program Files/Google/Chrome/Application/chrome.exe', ['--headless=new', `--remote-debugging-port=${port}`, `--user-data-dir=${dir}`, '--no-first-run', '--autoplay-policy=no-user-gesture-required', `--window-size=${w},${h}`, ...(process.env.GPU_FLAGS ?? '').split(' ').filter(Boolean), 'about:blank'], { stdio: 'ignore' });
  let list; for (let i = 0; i < 60; i++) { await new Promise(r => setTimeout(r, 150)); try { list = await (await fetch(`http://127.0.0.1:${port}/json`)).json(); if (list.find(t => t.type === 'page')) break; } catch { /* not up yet */ } }
  const ws = new WebSocket(list.find(t => t.type === 'page').webSocketDebuggerUrl); await new Promise(r => ws.onopen = r); let id = 0; const wait = new Map(), logs = [];
  ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id) { wait.get(m.id)?.(m); wait.delete(m.id); } else if (m.method === 'Runtime.exceptionThrown') logs.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text); else if (m.method === 'Runtime.consoleAPICalled') logs.push(m.params.args.map(a => a.value ?? a.description).join(' ')); };
  const send = (method, params = {}) => new Promise(r => { wait.set(++id, m => r(m.result ?? m)); ws.send(JSON.stringify({ id, method, params })); setTimeout(() => r({}), 6000).unref(); });
  await send('Runtime.enable'); await send('Page.enable'); await send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile }); if (mobile) await send('Emulation.setTouchEmulationEnabled', { enabled: true, maxTouchPoints: 5 });
  await send('Page.navigate', { url });
  const CODES = { ' ': ['Space', 32], Enter: ['Enter', 13], Shift: ['ShiftLeft', 16], Escape: ['Escape', 27] }; const FULL = { ArrowLeft: ['ArrowLeft', 37], ArrowUp: ['ArrowUp', 38], ArrowRight: ['ArrowRight', 39], ArrowDown: ['ArrowDown', 40], Space: [' ', 32], ShiftLeft: ['Shift', 16], Enter: ['Enter', 13] }; const info = k => { const c = FULL[k] ?? (/^Key[A-Z]$/.test(k) ? [k[3].toLowerCase(), k.charCodeAt(3)] : /^Digit\d$/.test(k) ? [k[5], k.charCodeAt(5)] : null); if (c) return { key: c[0], code: k, windowsVirtualKeyCode: c[1] }; const [code, vk] = CODES[k] ?? ['Key' + k.toUpperCase(), k.toUpperCase().charCodeAt(0)]; return { key: k, code, windowsVirtualKeyCode: vk }; };
  const page = {
    send, logs, sleep: ms => new Promise(r => setTimeout(r, ms)), eval: async s => (await send('Runtime.evaluate', { expression: s, awaitPromise: true, returnByValue: true })).result?.value,
    down: k => send('Input.dispatchKeyEvent', { type: 'keyDown', ...info(k) }), up: k => send('Input.dispatchKeyEvent', { type: 'keyUp', ...info(k) }), tap: async (k, ms = 60) => { await page.down(k); await page.sleep(ms); await page.up(k); },
    click: async (x, y) => { for (const type of ['mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 }); }, touch: (type, pts) => send('Input.dispatchTouchEvent', { type, touchPoints: pts }),
    shot: async f => fs.writeFileSync(f, Buffer.from((await send('Page.captureScreenshot', { format: 'jpeg', quality: 82 })).data, 'base64')), until: async (s, ms = 20000) => { const t = Date.now(); while (Date.now() - t < ms) { if (await page.eval(s)) return true; await page.sleep(120); } return false; },
    close: async () => { ws.send(JSON.stringify({ id: ++id, method: 'Browser.close' })); await new Promise(r => setTimeout(r, 500)); p.kill(); process.exit(0); },
  }; return page;
}
