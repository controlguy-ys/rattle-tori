import fs from 'node:fs';
export async function load(name = process.env.WASM ?? "isekai") {
  const mod = await WebAssembly.compile(fs.readFileSync(`out/${name}.wasm`)), traps = JSON.parse(fs.readFileSync(`out/${name}.wasm.traps.json`));
  const x = (await WebAssembly.instantiate(mod, { env: { panic: i => { throw new Error('panic: ' + traps[i]); } } })).exports;
  const w = Math.ceil(x.heapBase.value / 4096) * 4096, size = Number(x.size());
  x.memory.grow(Math.ceil((w + size - x.memory.buffer.byteLength) / 65536) + 1);
  const call = (n, ...a) => Number(BigInt.asIntN(32, x[n](BigInt(w), ...a.map(v => BigInt(Math.trunc(v)))) ?? 0n));
  const buf = () => x.memory.buffer;
  const h = { x, w, size, call, buf };
  h.build = (paint = true, realm = 0) => { for (let s = 0; ;) { if (!paint && s === 2) { call('build', 6, realm); break; } s = call('build', s, realm); if (!s) break; } h.realm = realm; };
  // Starts a chapter in the world where it takes place.
  h.start = (chapter, shards = 0, grass = 0, seed = 7, paint = true) => { const r = call('realm', chapter); if (h.realm !== r) h.build(paint, r); call('start', chapter, shards, grass, seed, 0, 0); };
  h.turn = (paint = true) => { const want = h.hud()[48]; if (want && want - 1 !== h.realm) h.build(paint, want - 1); };
  h.hud = () => new Float32Array(buf(), call('game', 1), 64);
  h.queue = () => [...new Uint32Array(buf(), call('game', 2), 32).slice(0, call('game', 3))];
  const dec = new TextDecoder();
  h.text = i => { const t = new BigUint64Array(buf(), call('game', 0) + i * 24, 3); return dec.decode(new Uint8Array(buf(), Number(t[0]), Number(t[1]))); };
  return h;
}
