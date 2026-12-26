// Runs Shadow::fill of t3 in an interpreter of the IR and compares each register with the traced wasm.
import fs from 'node:fs';
const B = new DataView(new ArrayBuffer(16)), f32 = v => (B.setUint32(0, Number(v & 0xffffffffn)), B.getFloat32(0)), b32 = x => (B.setFloat32(0, x), BigInt(B.getUint32(0)));
const text = fs.readFileSync('out/t3.ir', 'latin1').split('\n'); const id = text.find(l => l.startsWith('def function') && l.includes('impl-Shadow::fill')).split(' ')[2];
const s = text.findIndex(l => l.startsWith('fn ' + id)), e = text.indexOf('end', s), blocks = []; let params;
for (const l of text.slice(s, e)) { const t = l.split(' '); if (t[0] === 'params') params = t.slice(1); else if (t[0] === 'block') blocks.push([]); else if (blocks.length) blocks.at(-1).push(t); }
const trace = []; const x = (await WebAssembly.instantiate(await WebAssembly.compile(fs.readFileSync('out/t3t.wasm')), { env: { panic: i => { throw new Error('panic ' + i); }, trace: (r, v) => { if (trace.length < 400) trace.push([r, BigInt.asUintN(64, v)]); } } })).exports;
const w = x.heapBase.value; x.memory.grow(330); x.run(BigInt(w), 1n);
const P = [[-38.730186, 16.115, 113.334], [-36.976, 21.881, 117.847], [-37.267, 20.007, 115.693]], R = {}; const v = new DataView(x.memory.buffer), W = i => BigInt(v.getUint32(w + i * 4, true));
params.forEach((p, i) => R[p] = i === 0 ? 0n : (i & 1) ? W(1100 + ((i - 1) >> 1) * 3) | W(1101 + ((i - 1) >> 1) * 3) << 32n : W(1102 + ((i - 1) >> 1) * 3));
// The debug output overwrites the first two, so take them from the numbers above.
R[params[1]] = b32(P[0][0]) | b32(P[0][1]) << 32n;
const M = 0xffffffffffffffffn, m32 = 0xffffffffn, val = t => t[0] === 'r' ? R[t] : BigInt(t), S = (x, n) => BigInt.asIntN(n, x);
const F = { add: (a, b) => a + b, sub: (a, b) => a - b, mul: (a, b) => a * b, div: (a, b) => a / b, floor: (a, b) => Math.floor(b), sqrt: (a, b) => Math.sqrt(b) };
const cmp = t => { if (t[0] === 'int') { const n = +t[2], u = y => BigInt.asUintN(n, y), a = u(val(t[3])), b = u(val(t[4])); return { eq: a === b, ne: a !== b, ult: a < b, ule: a <= b, ugt: a > b, uge: a >= b, slt: S(a, n) < S(b, n), sgt: S(a, n) > S(b, n), sle: S(a, n) <= S(b, n), sge: S(a, n) >= S(b, n) }[t[1]]; } const a = f32(val(t[3])), b = f32(val(t[4])); return { lt: a < b, le: a <= b, eq: a === b, ne: a !== b }[t[1]]; };
let b = 0, k = 0; const lanes = g => (a, b) => { let r = 0n; for (const h of [0n, 32n]) r |= g(a >> h & m32, b >> h & m32) << h; return r; };
run: for (;;) for (const t of blocks[b]) {
  let d, y; const o = t[0];
  if (o === 'mov') [d, y] = [t[1], val(t[2])]; else if (o === 'fbin') [d, y] = [t[3], b32(F[t[1]](f32(val(t[4])), f32(val(t[5]))))];
  else if (o === 'lanes') { const [q, z] = t[1].split('_'), a = val(t[4]), c = val(t[5]); d = t[3];
    y = q === 'lowest' ? b32(F[z](f32(a), f32(c))) | (a & ~m32 & M) : q === 'each' ? (z === 'and' ? a & c : z === 'or' ? a | c : a ^ c) : q === 'vector' ? c & ~a & M : lanes((a, c) => q === 'fmin' ? (f32(a) < f32(c) ? a : c) : q === 'fmax' ? (f32(a) > f32(c) ? a : c) : q === 'floattest' ? (({ lt: f32(a) < f32(c), ne: f32(a) !== f32(c) })[z] ? m32 : 0n) : b32(F[z](f32(a), f32(c))))(a, c); }
  else if (o === 'bin') { const n = +t[2], a = BigInt.asUintN(n, val(t[4])), c = BigInt.asUintN(n, val(t[5])); d = t[3]; y = BigInt.asUintN(n, { add: a + c, sub: a - c, mul: a * c, and: a & c, or: a | c, xor: a ^ c, shl: a << (c % BigInt(n)), shr: a >> (c % BigInt(n)), sar: S(a, n) >> (c % BigInt(n)) }[t[1]]); }
  else if (o === 'itof') [d, y] = [t[3], b32(Number(S(val(t[4]), +t[2])))]; else if (o === 'ftoi') [d, y] = [t[3], BigInt.asUintN(32, BigInt(Math.trunc(f32(val(t[4])))))];
  else if (o === 'sext') [d, y] = [t[3], BigInt.asUintN(+t[2], S(val(t[4]), +t[1]))]; else if (o === 'zext') [d, y] = [t[2], BigInt.asUintN(+t[1], val(t[3]))];
  else if (o === 'select') [d, y] = [t[1], cmp(t.slice(4)) ? val(t[2]) : val(t[3])]; else if (o === 'jump') { b = +t[1]; break; } else if (o === 'branch') { b = cmp(t.slice(3)) ? +t[1] : +t[2]; break; } else break run;
  R[d] = y; const g = trace[k++]; if (!g) { console.log('trace ended'); break run; } const fa = f32(g[1]), fb = f32(y), low = (g[1] & m32) === (y & m32) || Math.abs(fa - fb) < 2e-3 * (1 + Math.abs(fb));
  if ('r' + g[0] !== d || !low) { console.log('step', k, 'block', b, t.join(' '), '\n  want', d, y.toString(16), f32(y), '\n  wasm', 'r' + g[0], g[1].toString(16), f32(g[1]), '\n  inputs', t.slice(3).filter(q => q[0] === 'r').map(q => q + '=' + R[q]?.toString(16) + ' ' + f32(R[q] ?? 0n)).join(', ')); break run; }
}
