// Draws a strip of the picture. The first worker also builds the world.
let x, base, size, still, frame;
const big = v => BigInt(Math.trunc(v));
const call = (name, ...a) => Number(x[name](big(base), ...a.map(big)) ?? 0n);

onmessage = async ({ data: m }) => {
  if (m.kind === 'start') {
    const inst = await WebAssembly.instantiate(m.module, { env: { panic: i => { throw new Error('rattle panic ' + i); } } });
    x = inst.exports;
    base = Math.ceil(x.heapBase.value / 4096) * 4096;
    size = Number(x.size());
    x.memory.grow(Math.ceil((base + size - x.memory.buffer.byteLength) / 65536) + 1);
    still = [call('still', 0) >>> 0, call('still', 1)];
    frame = [call('frame', 0) >>> 0, call('frame', 1)];
    postMessage({ kind: 'ready' });
  } else if (m.kind === 'build') {
    if (m.rays && !m.pocket) call('fine', 1);
    // Ray tracing has no use for the drawn shadows, except on a phone, nor drawing for the trees of rays.
    for (let s = 0; ;) { s = call('build', s, m.realm); if (m.rays && !m.pocket && s === 5) s = 6; if (!m.rays && s === 6) s = 0; postMessage({ kind: 'progress', step: s || 6 }); if (!s) break; }
    const copy = x.memory.buffer.slice(still[0], still[0] + still[1]);
    postMessage({ kind: 'still', copy }, [copy]);
  } else if (m.kind === 'still') {
    new Uint8Array(x.memory.buffer, still[0], still[1]).set(new Uint8Array(m.copy));
    postMessage({ kind: 'filled' });
  } else if (m.kind === 'draw') {
    const t = performance.now(), { w, h, top, bottom } = m, bytes = (bottom - top) * w * 4;
    new Uint8Array(x.memory.buffer, frame[0], frame[1]).set(new Uint8Array(m.frame));
    call('render', w, h, top, bottom);
    const out = m.out && m.out.byteLength >= bytes ? m.out : new ArrayBuffer(bytes);
    new Uint8Array(out).set(new Uint8Array(x.memory.buffer, Number(x.picture(big(base))) + top * w * 4, bytes));
    postMessage({ kind: 'drawn', out, bytes, frame: m.frame, ms: performance.now() - t, w, h, top }, [out, m.frame]);
  }
};
