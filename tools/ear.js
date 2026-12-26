// The part of listen.mjs that runs in the page: renders a theme, a sound or a mix offline and measures it.
window.ear = (() => {
  const SR = 48000, KW = [[1.53512485958697, -2.69169618940638, 1.19839281085285, -1.69065929318241, .73248077421585], [1, -2, 1, -1.99004745483398, .99007225036621]];
  const biquad = (x, [b0, b1, b2, a1, a2]) => { const y = new Float32Array(x.length); let x1 = 0, x2 = 0, y1 = 0, y2 = 0; for (let i = 0; i < x.length; i++) { const v = b0 * x[i] + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2; x2 = x1; x1 = x[i]; y2 = y1; y1 = v; y[i] = v; } return y; };
  const lufs = p => p > 0 ? -.691 + 10 * Math.log10(p) : -120, db = p => p > 0 ? 10 * Math.log10(p) : -120;
  // Integrated loudness as in BS.1770: 400 ms blocks every 100 ms with both gates. Also the loudest and softest 3 s.
  function loudness(ch) {
    const k = ch.map(c => biquad(biquad(c, KW[0]), KW[1])), hop = SR / 10, n = Math.floor(k[0].length / hop), e = new Float64Array(n);
    for (const c of k) for (let i = 0; i < n; i++) { let s = 0; for (let j = i * hop; j < (i + 1) * hop; j++) s += c[j] * c[j]; e[i] += s / hop; }
    const blocks = w => { const r = []; for (let i = 0; i + w <= n; i++) { let s = 0; for (let j = 0; j < w; j++) s += e[i + j]; r.push(s / w); } return r; }, mean = a => a.reduce((s, v) => s + v, 0) / (a.length || 1);
    let b = blocks(4).filter(p => lufs(p) > -70); const gate = lufs(mean(b)) - 10; b = b.filter(p => lufs(p) > gate);
    const st = blocks(Math.min(30, n)).map(lufs); return { lufs: lufs(mean(b)), loud: Math.max(...st), soft: Math.min(...st), top: Math.max(...blocks(Math.min(4, n)).map(lufs)) };
  }
  function fft(re, im) { const n = re.length; for (let i = 1, j = 0; i < n; i++) { let b = n >> 1; for (; j & b; b >>= 1) j ^= b; j ^= b; if (i < j) { [re[i], re[j]] = [re[j], re[i]]; [im[i], im[j]] = [im[j], im[i]]; } } for (let l = 2; l <= n; l <<= 1) { const a = -2 * Math.PI / l; for (let k = 0; k < l / 2; k++) { const c = Math.cos(a * k), s = Math.sin(a * k); for (let i = k; i < n; i += l) { const j = i + l / 2, x = re[j] * c - im[j] * s, y = re[j] * s + im[j] * c; re[j] = re[i] - x; im[j] = im[i] - y; re[i] += x; im[i] += y; } } } }
  // Shares of energy per band in dB, and on request a picture (log frequency upwards, time to the right).
  function spectrum(x, pic) {
    const N = 4096, win = Float64Array.from({ length: N }, (_, i) => .5 - .5 * Math.cos(2 * Math.PI * i / N)), hop = pic ? Math.max(256, Math.floor(x.length / 900)) : 2048, H = 260, edge = [0, 60, 250, 500, 2000, 6000, SR / 2], e = new Float64Array(6), cols = []; let cen = 0, all = 0;
    for (let at = 0; at + N <= x.length; at += hop) {
      const re = new Float64Array(N), im = new Float64Array(N), p = new Float64Array(N / 2); for (let i = 0; i < N; i++) re[i] = x[at + i] * win[i]; fft(re, im);
      for (let i = 1; i < N / 2; i++) { p[i] = re[i] ** 2 + im[i] ** 2; const f = i * SR / N; for (let b = 0; b < 6; b++) if (f >= edge[b] && f < edge[b + 1]) e[b] += p[i]; cen += f * p[i]; all += p[i]; }
      if (pic) { const col = new Uint8Array(H); for (let y = 0; y < H; y++) { const f0 = 40 * 400 ** (y / H), f1 = 40 * 400 ** ((y + 1) / H), a = Math.max(1, Math.floor(f0 * N / SR)), b = Math.max(a + 1, Math.ceil(f1 * N / SR)); let m = 0; for (let i = a; i < b && i < N / 2; i++) m = Math.max(m, p[i]); col[y] = Math.max(0, Math.min(255, (10 * Math.log10(m / 1e6 + 1e-12) + 85) * 3)); } cols.push(col); }
    }
    const tot = all || 1; return { bands: [...e].map(v => +(10 * Math.log10(v / tot + 1e-9)).toFixed(1)), centre: Math.round(cen / tot), pic: pic ? { w: cols.length, h: H, d: btoa(cols.map(c => String.fromCharCode(...c)).join('')) } : undefined };
  }
  function measure(buf, opt) {
    const ch = [buf.getChannelData(0), buf.getChannelData(1)], dc = [0, 0]; let peak = 0, nan = 0, clip = 0, sq = 0, quiet = 0, longest = 0, last = 0, peakAt = 0;
    ch.forEach((c, k) => { for (let i = 0; i < c.length; i++) { const v = c[i]; if (!Number.isFinite(v)) { nan++; continue; } const a = Math.abs(v); if (a > peak) { peak = a; peakAt = i / SR; } if (a >= .999) clip++; sq += v * v; dc[k] += v; if (a > .001 && i > last) last = i; } });
    const w = SR / 20; for (let i = 0; i + w < ch[0].length; i += w) { let m = 0; for (let j = i; j < i + w; j++) m = Math.max(m, Math.abs(ch[0][j]), Math.abs(ch[1][j])); if (m < .001) { quiet += .05; longest = Math.max(longest, quiet); } else quiet = 0; }
    const mono = ch[0].map((v, i) => (v + ch[1][i]) / 2); let mm = 0, side = 0; for (let i = 0; i < mono.length; i++) { mm += mono[i] ** 2; side += ((ch[0][i] - ch[1][i]) / 2) ** 2; }
    return { peak: db(peak * peak), peakAt, clip, nan, rms: db(sq / ch[0].length / 2), dc: Math.max(...dc.map(v => Math.abs(v / ch[0].length))), silence: longest, end: last / SR, width: db(side / (mm || 1)), ...loudness(ch), ...spectrum(mono, opt.pic) };
  }
  // opt: { url, kind: theme | sound | bed | none, id, secs, pic, list: [[seconds, code]], music, fx, starts, env }
  // The module's own timers are caught and fired from inside the offline clock, so this is the scheduling the game uses.
  async function render(opt) {
    const real = { AC: window.AudioContext, si: window.setInterval, ci: window.clearInterval, rnd: Math.random }, ticks = new Map(); let seed = opt.seed ?? 7, nt = 0;
    const m = await import(opt.url + '?' + (opt.stamp ?? 0)), ac = new OfflineAudioContext(2, Math.ceil(SR * opt.secs), SR), log = [];
    for (const k of ['createOscillator', 'createBufferSource']) { const make = ac[k].bind(ac); ac[k] = () => { const n = make(), e = { a: 0, b: Infinity }, st = n.start.bind(n), sp = n.stop.bind(n); if (n.frequency) { const set = n.frequency.setValueAtTime.bind(n.frequency); n.frequency.setValueAtTime = (v, t) => { e.f ??= v; return set(v, t); }; } n.start = (t = 0, ...r) => { e.a = t; e.f ??= n.frequency?.value; log.push(e); st(t, ...r); }; n.stop = (t = ac.currentTime) => { e.b = t; sp(t); }; return n; }; }
    window.AudioContext = function () { return ac; }; window.setInterval = f => { ticks.set(++nt, f); return nt; }; window.clearInterval = i => ticks.delete(i); Math.random = () => { seed = (seed * 1103515245 + 12345) % 2147483648; return seed / 2147483648; };
    try {
      // Only the melodies, or only what lies under them.
      let whole; if (opt.only) { const S = m.score(opt.id), k = new Set(S.lines.map(l => l.k.replace(/\d$/, ''))); whole = S.ev; S.ev = S.ev.filter(e => k.has(e[1]) === (opt.only === 'tune')); ticks.done = () => S.ev = whole; }
      const a = m.makeAudio(ac); await (a.ready ?? 0); const at = (opt.list ?? []).map(([t, code]) => ({ t, f: new Function('audio', code) })), step = .12; if (opt.music !== undefined) a.volume(opt.music, opt.fx);
      if (opt.kind === 'theme') a.theme(opt.id); else if (opt.kind === 'sound') a.sound(opt.id); else if (opt.kind === 'bed') a.ambience(opt.id);
      const go = now => { while (at.length && at[0].t <= now + 1e-6) at.shift().f(a); for (const f of [...ticks.values()]) f(); }; go(0);
      for (let t = step; t < opt.secs; t += step) { const q = Math.ceil(t * SR / 128) * 128 / SR; if (q < opt.secs) ac.suspend(q).then(() => { go(q); ac.resume(); }); }
      const t0 = performance.now(), buf = await ac.startRendering(), cost = (performance.now() - t0) / opt.secs / 10, r = measure(buf, opt), v = log.filter(e => e.b !== Infinity && e.a < opt.secs), per = new Array(Math.ceil(opt.secs)).fill(0);
      for (const e of v) per[Math.floor(e.a)]++; let live = 0, most = 0, area = 0; for (const [, d] of v.flatMap(e => [[e.a, 1], [e.b, -1]]).sort((p, q) => p[0] - q[0] || p[1] - q[1])) { live += d; most = Math.max(most, live); } for (const e of v) area += Math.min(e.b, opt.secs) - e.a;
      Object.assign(r, { voices: v.length / opt.secs, busiest: Math.max(...per), most, live: area / opt.secs, cost }); if (opt.starts) r.starts = v.map(e => [+e.a.toFixed(3), Math.round((e.f ?? 0) * 10) / 10]);
      if (opt.env) { const L = buf.getChannelData(0), R = buf.getChannelData(1), w = SR * opt.env; r.env = []; for (let i = 0; i + w <= L.length; i += w) { let s = 0; for (let j = i; j < i + w; j++) s += L[j] ** 2 + R[j] ** 2; r.env.push(+db(s / w / 2).toFixed(1)); } }
      if (opt.wav) { const q = new Int16Array(buf.length * 2); for (let c = 0; c < 2; c++) { const d = buf.getChannelData(c); for (let i = 0; i < d.length; i++) q[i * 2 + c] = Math.max(-1, Math.min(1, d[i])) * 32767; } window.lastWav = q; }
      return r;
    } finally { ticks.done?.(); window.AudioContext = real.AC; window.setInterval = real.si; window.clearInterval = real.ci; Math.random = real.rnd; }
  }
  return { start(key, opt) { window.heard ??= {}; delete heard[key]; render(opt).then(r => heard[key] = r, e => heard[key] = { error: String(e?.stack ?? e) }); } };
})();
