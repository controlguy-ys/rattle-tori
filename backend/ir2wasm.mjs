// Translates the IR that the patched Rattle compiler prints into a WebAssembly module.
// node ir2wasm.mjs IN.ir OUT.wasm [--names]
// Every function whose name is CRATE::api_NAME is exported as NAME.
import fs from 'node:fs';
import { read } from './ir.mjs';

const [,, input, output, ...flags] = process.argv;
const { funcs, defs, names } = read(input);

// ---------------------------------------------------------------- reachability
const problems = new Map();
const problem = (what, where) => { if (!problems.has(what)) problems.set(what, new Set()); problems.get(what).add(where); };
const PANIC = /^(core|std|alloc)::(panicking|panic|option::(unwrap|expect)_failed|result::unwrap_failed|cell::panic|slice::index::slice_|str::slice_error|process::abort|alloc::handle_alloc_error)|::panic(_|$)|begin_panic/;
const order = [], seen = new Set(), dataSeen = new Map(), dataOrder = [];
// The kernels of the graphics card are only wanted in tests.
const roots = [...names].filter(([id, n]) => /^[^:]+::api_\w+$/.test(n) && funcs.has(id) && !(flags.includes('--lean') && /::api_[kvfs]_/.test(n)));
const isTrap = id => PANIC.test(names.get(id) ?? '') || !funcs.has(id);
function reachData(kind, id) {
  const key = kind + id; if (dataSeen.has(key)) return;
  const d = defs.get(key); dataSeen.set(key, d); dataOrder.push(key);
  if (!d || !d.bytes) return;
  for (const p of d.ptrs) if (p.kind !== 'function') reachData(p.kind, p.id);
}
{
  const work = roots.map(r => r[0]);
  while (work.length) {
    const id = work.pop(); if (seen.has(id)) continue; seen.add(id); order.push(id);
    const f = funcs.get(id);
    const used = new Set(), usedSym = new Set();
    for (const b of f.blocks) for (const i of b.insts) { if (i.o === 'call') used.add(i.callee); if (i.o === 'addr') usedSym.add(i.at); }
    for (const c of used) { const k = f.callees[c]; if (k.kind === 'function' && !isTrap(k.id)) work.push(k.id); }
    for (const s of usedSym) { const y = f.symbols[s - 1]; if (y && y.kind !== 'function') reachData(y.kind, y.id); }
  }
}

// ---------------------------------------------------------------- register types
// The names of mid::VectorOp, in order.
const VECTOR = 'andnot shl shr sar ziplow ziphigh pack packsigned narrow mulwide muladd sumabs tops inttofloat shlby shrby sarby addclamped subclamped addclampedsigned subclampedsigned extendlow extendhigh mulhighsigned magnitude floattoint quotient widenfloatlow widenfloathigh narrowfloats inttodoublelow inttodoublehigh doublestoints rol'.split(' ');

// i32 and f32 locals stand for registers whose upper half is always zero.
const small = v => typeof v === 'bigint' && v < 0x100000000n;
const FLOAT_LANE = /^(float_(add|sub|mul)|fmin|fmax|lowest_\w+)$/;
function defsOf(i) { return i.o === 'call' ? i.res : i.d === undefined ? [] : [i.d]; }
// Which registers have an upper half that something reads.
function demanded(f, sigs) {
  const need = new Uint8Array(f.nregs), N = v => { if (typeof v === 'number' && v >= 0 && !need[v]) { need[v] = 1; go = true; } };
  const sigOf = c => { const k = f.callees[c]; return k.kind === 'function' && !isTrap(k.id) ? sigs?.get(k.id) : null; };
  const test = t => { if (t && t.w === 64) { N(t.a); N(t.b); } };
  let go = true;
  while (go) {
    go = false;
    for (const b of f.blocks) {
      for (const i of b.insts) {
        const d = i.d === undefined || need[i.d];
        test(i.test);
        switch (i.o) {
          case 'mov': if (d) N(i.a); break;
          case 'select': if (d) { N(i.a); N(i.b); } break;
          case 'bin': if (i.w === 64) { if (/^(shr|sar|rol|mulhu|mulhs|deposit|extract)$/.test(i.op)) { N(i.a); N(i.b); } else if (d && !(i.op === 'and' && (small(i.a) || small(i.b)))) { N(i.a); N(i.b); } } break;
          case 'div': case 'un': case 'fbin': case 'fneg': if (i.w === 64) { N(i.a); N(i.b); } break;
          case 'zext': if (i.w === 64 && d) N(i.a); break;
          case 'sext': if (i.w === 64) N(i.a); break;
          case 'itof': if (i.s === 64) N(i.a); break;
          case 'ftoi': if (i.w === 64) N(i.a); break;
          case 'ftof': if (i.w === 32) N(i.a); break;
          case 'lea': if (d) { N(i.m.base); N(i.m.index); } break;
          case 'store': if (i.w === 64) N(i.a); break;
          case 'call': { const s = sigOf(i.callee); i.args.forEach((v, k) => { if (!s || s.need[k]) N(v); }); break; }
          case 'three': if (!(i.op === 'fma' && i.x === 32)) { N(i.a); N(i.b); N(i.c); } break;
          case 'lanes': {
            const [k, x, y] = i.op.split('_'), V = k === 'vector' ? VECTOR[+x] : '';
            if (i.w === 64 && !(k === 'each' && /and|or/.test(x)) && V !== 'andnot') { N(i.a); N(i.b); }
            else if (k === 'lowest') { if (d) N(i.a); }
            else if (V === 'ziplow') break;
            else if (V === 'ziphigh') { N(i.a); if (d) N(i.b); }
            else if (k === 'pick') { if (+x & 1) N(+x < 2 ? i.a : i.b); if (d && +y & 1) N(+y < 2 ? i.a : i.b); }
            else if (d || (k === 'vector' && !/^(andnot|magnitude|inttofloat|floattoint)$/.test(V))) { N(i.a); N(i.b); }
            break;
          }
        }
      }
      const t = b.term; test(t.test); if (t.k === 'switch') N(t.on); if (t.k === 'return') t.values.forEach(N);
    }
  }
  return need;
}
// i32 locals stand for registers whose upper half is zero or never read. A v128 local holds the whole
// register in its low half, so that floats stay where the processor keeps them.
function infer(f, sigs) {
  const n = f.nregs, need = demanded(f, sigs), F64 = new Uint8Array(n).fill(1), I32 = new Uint8Array(n).fill(1);
  const like32 = new Uint8Array(n), like64 = new Uint8Array(n), links = [], shifted = new Set();
  const kill = (r, a) => { if (a[r]) { a[r] = 0; return true; } return false; };
  const sigOf = c => { const k = f.callees[c]; return k.kind === 'function' && !isTrap(k.id) ? sigs?.get(k.id) : null; };
  const wants = (v, w) => { if (typeof v === 'number') (w === 32 ? like32 : like64)[v] = 1; };
  const link = (a, b) => { if (typeof b === 'number') links.push([a, b]); };
  for (const p of f.params) I32[p] = 0;
  for (const b of f.blocks) for (const i of b.insts) if (i.o === 'bin' && i.w === 64 && i.op === 'shl' && i.b === 32n) shifted.add(i.d);
  for (const b of f.blocks) {
    for (const i of b.insts) {
      if (i.o === 'fbin' || i.o === 'fneg') { wants(i.a, i.w); wants(i.b, i.w); wants(i.d, i.w); }
      else if (i.o === 'itof') wants(i.d, i.w); else if (i.o === 'ftoi') wants(i.a, i.w);
      else if (i.o === 'ftof') { wants(i.d, i.w); wants(i.a, i.w === 32 ? 64 : 32); }
      else if (i.o === 'three' && i.op === 'fma') for (const v of [i.a, i.b, i.c, i.d]) wants(v, i.x);
      else if (i.o === 'lanes') { const w = i.w === 64 && /^(float|fmin|fmax|floattest)/.test(i.op) ? 64 : 32; wants(i.a, w); wants(i.b, w); wants(i.d, w); }
      else if (i.o === 'mov') link(i.d, i.a); else if (i.o === 'select') { link(i.d, i.a); link(i.d, i.b); }
      else if (i.o === 'bin' && i.w === 64 && /^sh[lr]$/.test(i.op) && i.b === 32n) link(i.d, i.a);
      else if (i.o === 'bin' && i.w === 64 && i.op === 'or' && (shifted.has(i.a) || shifted.has(i.b))) { link(i.d, i.a); link(i.d, i.b); }
      else if (i.o === 'zext' && i.w === 32) link(i.d, i.a);
      else if (i.o === 'call') { const s = sigOf(i.callee); if (s) { const see = (v, ty) => { if (ty === 'v128') wants(v, 32); if (ty === 'f64') wants(v, 64); }; i.args.forEach((v, k) => see(v, s.p[k])); i.res.forEach((v, k) => see(v, s.r[k])); } }
      const t = i.test; if (t && !t.int) { wants(t.a, t.w); wants(t.b, t.w); }
    }
    const t = b.term.test; if (t && !t.int) { wants(t.a, t.w); wants(t.b, t.w); }
  }
  for (let go = true; go;) { go = false; for (const [a, b] of links) for (const L of [like32, like64]) if (L[a] !== L[b]) { L[a] = L[b] = 1; go = true; } }
  // Definitions that a type can't hold.
  for (let go = true; go;) {
    go = false;
    const ok = (v, a, lim) => typeof v === 'bigint' ? (lim ? v < 0x100000000n : true) : a[v] === 1;
    for (const b of f.blocks) for (const i of b.insts) for (const d of defsOf(i)) {
      let f64 = false, i32 = false;
      switch (i.o) {
        case 'mov': f64 = ok(i.a, F64, false); i32 = ok(i.a, I32, true); break;
        case 'select': f64 = ok(i.a, F64) && ok(i.b, F64); i32 = ok(i.a, I32, true) && ok(i.b, I32, true); break;
        case 'fbin': case 'fneg': case 'itof': case 'ftof': i32 = i.w === 32; f64 = i.w === 64; break;
        case 'three': if (i.op === 'fma') { i32 = i.x === 32; f64 = i.x === 64; } else if (i.op === 'carry') i32 = true; break;
        case 'load': f64 = i.w === 64; i32 = i.w <= 32; break;
        case 'bin': i32 = i.w === 32 || (i.op === 'and' && (small(i.a) || small(i.b))) || (i.op === 'shr' && typeof i.b === 'bigint' && (i.b & 63n) >= 32n); break;
        case 'div': i32 = i.w === 32; break;
        case 'un': i32 = i.w === 32 || i.op === 'clz' || i.op === 'ctz' || i.op === 'popcnt'; break;
        case 'zext': i32 = i.w <= 32; break;
        case 'sext': case 'ftoi': i32 = i.s === 32; break;
        case 'set': i32 = true; break;
        case 'lanes': f64 = i.w === 64 && /^(float_|fmin|fmax)/.test(i.op); break;
        case 'call': { const s = sigOf(i.callee), k = i.res.indexOf(d); if (s) { f64 = s.r[k] === 'f64'; i32 = s.r[k] === 'i32'; } break; }
      }
      if (!f64 && kill(d, F64)) go = true; if (!i32 && kill(d, I32)) go = true;
    }
  }
  const types = new Array(n);
  for (let r = 0; r < n; r++) types[r] = like32[r] && !like64[r] ? 'v128' : F64[r] && like64[r] && !like32[r] ? 'f64' : I32[r] || !need[r] ? 'i32' : 'i64';
  types.need = need;
  return types;
}
const sigs = new Map();
for (const id of order) {
  const f = funcs.get(id); const ty = infer(f, null);
  const nr = f.callees[0]?.nr ?? 0; const r = [];
  for (let k = 0; k < nr; k++) {
    let t = null;
    for (const b of f.blocks) if (b.term.k === 'return') { const v = b.term.values[k]; const vt = typeof v === 'bigint' ? null : ty[v]; if (vt) t = t === null || t === vt ? vt : 'i64'; }
    if (t === 'i32') for (const b of f.blocks) if (b.term.k === 'return' && typeof b.term.values[k] === 'bigint' && !small(b.term.values[k])) t = 'i64';
    r.push(t ?? 'i64');
  }
  const open = roots.some(x => x[0] === id);
  sigs.set(id, { p: f.params.map(p => open ? 'i64' : ty[p]), r: open ? r.map(() => 'i64') : r, need: f.params.map(p => ty.need[p]) });
}

// ---------------------------------------------------------------- layout of memory
let maxDisp = 0;
for (const id of order) for (const b of funcs.get(id).blocks) for (const i of b.insts) for (const m of [i.m, i.m2]) if (m) maxDisp = Math.max(maxDisp, m.disp);
// An address below its own displacement can't occur, so displacements may sit in the instruction.
const DATA = Math.ceil((maxDisp + 65536) / 65536) * 65536;
// Float constants are read from here, since V8 builds one in a general register at each use.
const POOL = DATA, pool = new Map(), poolAt = v => { if (!pool.has(v)) pool.set(v, POOL + 16 + pool.size * 8); return pool.get(v); };
let at = DATA + 65536; const place = new Map(), segments = [];
for (const key of dataOrder) {
  const d = dataSeen.get(key);
  if (!d || d.type === 'code') { problem('address of ' + key + ' ' + (d?.name ?? ''), ''); place.set(key, 8); continue; }
  at = Math.ceil(at / d.align) * d.align; place.set(key, at); at += Math.max(d.size, 1);
}
for (const key of dataOrder) {
  const d = dataSeen.get(key); if (!d?.bytes) continue;
  const bytes = Buffer.from(d.bytes);
  for (const p of d.ptrs) bytes.writeBigUInt64LE(BigInt((place.get(p.kind + p.id) ?? 0) + p.add), p.off);
  if (bytes.some(x => x)) segments.push([place.get(key), bytes]);
}
const STACK = 1 << 20, stackTop = Math.ceil(at / 65536) * 65536 + STACK, heapBase = stackTop;

// ---------------------------------------------------------------- encoding
class Out {
  constructor() { this.b = Buffer.allocUnsafe(1 << 12); this.n = 0; }
  room(k) { if (this.n + k > this.b.length) { const c = Buffer.allocUnsafe(Math.max(this.b.length * 2, this.n + k)); this.b.copy(c, 0, 0, this.n); this.b = c; } }
  u8(v) { this.room(1); this.b[this.n++] = v; }
  u(v) { do { let x = v % 128; v = Math.floor(v / 128); this.u8(v ? x | 128 : x); } while (v); }
  s(v) { v = BigInt(v); for (;;) { const x = Number(v & 127n); v >>= 7n; if ((v === 0n && !(x & 64)) || (v === -1n && (x & 64))) { this.u8(x); return; } this.u8(x | 128); } }
  raw(b) { this.room(b.length); Buffer.from(b).copy(this.b, this.n); this.n += b.length; }
  str(s) { const b = Buffer.from(s); this.u(b.length); this.raw(b); }
  done() { return this.b.subarray(0, this.n); }
}
const T = { i32: 0x7f, i64: 0x7e, f32: 0x7d, f64: 0x7c, v128: 0x7b };
const typeIds = new Map(), typeList = [];
const typeId = (p, r) => { const k = p + '>' + r; if (!typeIds.has(k)) { typeIds.set(k, typeList.length); typeList.push([p, r]); } return typeIds.get(k); };
// `--trace=NAME` reports every register that this function writes.
const traced = flags.find(f => f.startsWith('--trace='))?.slice(8);
const imports = [['env', 'panic', typeId(['i32'], [])]]; if (traced) imports.push(['env', 'trace', typeId(['i32', 'i64'], [])]);
const helperIds = new Map(), helpers = [];
const funcIndex = new Map(); order.forEach((id, i) => funcIndex.set(id, imports.length + i));
const helper = (name, p, r, locals, body) => { if (!helperIds.has(name)) { helperIds.set(name, imports.length + order.length + helpers.length); helpers.push({ name, type: typeId(p, r), locals, body }); } return helperIds.get(name); };

const OP = {
  i32: { add: 0x6a, sub: 0x6b, mul: 0x6c, and: 0x71, or: 0x72, xor: 0x73, shl: 0x74, sar: 0x75, shr: 0x76, rol: 0x77, divs: 0x6d, divu: 0x6e, rems: 0x6f, remu: 0x70, eq: 0x46, ne: 0x47, slt: 0x48, ult: 0x49, sgt: 0x4a, ugt: 0x4b, sle: 0x4c, ule: 0x4d, sge: 0x4e, uge: 0x4f, clz: 0x67, ctz: 0x68, popcnt: 0x69 },
  i64: { add: 0x7c, sub: 0x7d, mul: 0x7e, and: 0x83, or: 0x84, xor: 0x85, shl: 0x86, sar: 0x87, shr: 0x88, rol: 0x89, divs: 0x7f, divu: 0x80, rems: 0x81, remu: 0x82, eq: 0x51, ne: 0x52, slt: 0x53, ult: 0x54, sgt: 0x55, ugt: 0x56, sle: 0x57, ule: 0x58, sge: 0x59, uge: 0x5a, clz: 0x79, ctz: 0x7a, popcnt: 0x7b },
  f32: { add: 0x92, sub: 0x93, mul: 0x94, div: 0x95, sqrt: 0x91, trunc: 0x8f, floor: 0x8e, ceil: 0x8d, nearest: 0x90, neg: 0x8c, abs: 0x8b, eq: 0x5b, ne: 0x5c, lt: 0x5d, gt: 0x5e, le: 0x5f },
  f64: { add: 0xa0, sub: 0xa1, mul: 0xa2, div: 0xa3, sqrt: 0x9f, trunc: 0x9d, floor: 0x9c, ceil: 0x9b, nearest: 0x9e, neg: 0x9a, abs: 0x99, eq: 0x61, ne: 0x62, lt: 0x63, gt: 0x64, le: 0x65 },
};
// Opcodes after the prefix 0xfd.
const V = { load32: 92, load64: 93, konst: 12, shuffle: 13, store32: 90, store64: 91, and: 78, andnot: 79, or: 80, xor: 81, bitselect: 82, pmin: 234, pmax: 235 };
const F4 = { add: 228, sub: 229, mul: 230, div: 231, sqrt: 227, floor: 104, ceil: 103, trunc: 105, nearest: 106, neg: 225, eq: 65, ne: 66, lt: 67, gt: 68, le: 69 };
const F2 = { add: 240, sub: 241, mul: 242, div: 243, sqrt: 239, floor: 117, ceil: 116, trunc: 122, nearest: 148, eq: 71, ne: 72, lt: 73, gt: 74, le: 75 };
const I4 = { add: 174, sub: 177, mul: 181, and: 78, or: 80, xor: 81, eq: 55, ne: 56, slt: 57, ult: 58, sgt: 59, ugt: 60, sle: 61, ule: 62, sge: 63, uge: 64, shl: 171, sar: 172, shr: 173 };
const I2 = { add: 206, sub: 209, shl: 203, sar: 204, shr: 205, eq: 214, ne: 215, slt: 216, sgt: 217, sle: 218, sge: 219 };
const LOADS = { i32: { 8: [0x2d, 0], 16: [0x2f, 1], 32: [0x28, 2] }, i64: { 8: [0x31, 0], 16: [0x33, 1], 32: [0x35, 2], 64: [0x29, 3] } };
const STORES = { i32: { 8: [0x3a, 0], 16: [0x3b, 1], 32: [0x36, 2] }, i64: { 64: [0x37, 3] } };

// ---------------------------------------------------------------- one function
let irreducible = 0, traps = [];
function compile(id) {
  const f = funcs.get(id), sig = sigs.get(id), ty = infer(f, sigs), out = new Out(), nb = f.blocks.length;
  const np = f.params.length;
  // Locals: the parameters as passed, then one for each register in use, then scratch.
  const local = new Int32Array(f.nregs).fill(-1), localTypes = [];
  const fresh = t => { localTypes.push(t); return np + localTypes.length - 1; };
  f.params.forEach((p, k) => { if (ty[p] === sig.p[k] && local[p] < 0) local[p] = k; });
  const L = r => { if (local[r] < 0) local[r] = fresh(ty[r]); return local[r]; };
  const scratch = {}; const tmp = (t, k = 0) => scratch[t + k] ??= fresh(t);
  const areaLocal = f.area > 0 ? fresh('i32') : -1;
  const op = (...b) => { for (const x of b) { if (x === undefined) throw new Error("no opcode"); out.u8(x); } };
  const get = l => { op(0x20); out.u(l); }, set = l => { op(0x21); out.u(l); }, tee = l => { op(0x22); out.u(l); };
  const ci32 = v => { op(0x41); out.s(BigInt.asIntN(32, BigInt(v))); }, ci64 = v => { op(0x42); out.s(BigInt.asIntN(64, BigInt(v))); };
  const cf = (t, bits) => { if (t === 'f32') { op(0x43); const b = Buffer.alloc(4); b.writeUInt32LE(Number(bits)); out.raw(b); } else { op(0x44); const b = Buffer.alloc(8); b.writeBigUInt64LE(bits); out.raw(b); } };
  const need = ty.need, simd = (c, ...more) => { op(0xfd); out.u(c); for (const m of more) out.u8(m); };
  const vconst = (lo, hi = 0n) => { simd(V.konst); const b = Buffer.alloc(16); b.writeBigUInt64LE(BigInt.asUintN(64, lo)); b.writeBigUInt64LE(hi, 8); out.raw(b); };
  const conv = (from, to) => {
    if (from === to) return;
    const k = from + to;
    if (k === 'i32i64') op(0xad); else if (k === 'i64i32') op(0xa7);
    else if (k === 'i32f32') op(0xbe); else if (k === 'f32i32') op(0xbc);
    else if (k === 'i64f64') op(0xbf); else if (k === 'f64i64') op(0xbd);
    else if (k === 'f32i64') op(0xbc, 0xad); else if (k === 'i64f32') op(0xa7, 0xbe);
    else if (k === 'f64i32') op(0xbd, 0xa7); else if (k === 'i32f64') op(0xad, 0xbf);
    else if (k === 'f64f32') op(0xbd, 0xa7, 0xbe); else if (k === 'f32f64') op(0xbc, 0xad, 0xbf);
    else if (k === 'v128i32') simd(27, 0); else if (k === 'v128i64') simd(29, 0); else if (k === 'v128f32') simd(31, 0); else if (k === 'v128f64') simd(33, 0);
    else if (k === 'i64v128') simd(18); else if (k === 'i32v128') { op(0xad); simd(18); } else if (k === 'f64v128') simd(20); else if (k === 'f32v128') simd(19);
    else throw new Error(k);
  };
  const push = (v, t) => {
    if (typeof v === 'bigint') { if (t === 'i32') ci32(v & 0xffffffffn); else if (t === 'i64') ci64(v); else if (t === 'v128') { if (v === 0n) vconst(0n); else { ci32(0); simd(v < 0x100000000n ? V.load32 : V.load64); out.u(v < 0x100000000n ? 2 : 3); out.u(poolAt(v)); } } else cf(t, t === 'f32' ? v & 0xffffffffn : v); return; }
    get(L(v)); conv(ty[v], t);
  };
  // A float's upper half has to be zero where something reads it.
  const pop = (d, t) => { conv(t, ty[d]); if (t === 'f32' && ty[d] === 'v128' && need[d]) trim(); set(L(d)); };
  const trim = () => { push(0xffffffffn, 'v128'); simd(V.and); };
  // The result of a vector operation on two floats, of which only the lowest counts.
  const popv = (d, clean) => { if (!clean && need[d]) trim(); conv('v128', ty[d]); set(L(d)); };
  // Leaves the address on the stack and gives the offset that belongs in the instruction.
  const address = m => {
    let has = false;
    if (m.base === -1) { get(areaLocal); has = true; } else { push(m.base, 'i32'); has = true; }
    if (m.index >= 0) { push(m.index, 'i32'); if (m.scale) { ci32(m.scale); op(OP.i32.shl); } op(OP.i32.add); }
    if (m.disp < 0) { ci32(m.disp); op(OP.i32.add); return 0; }
    return m.disp;
  };
  const mem = (code, align, off) => { op(code); out.u(align); out.u(off); };
  const cmp = t => {
    if (t.int) {
      if (t.w >= 32) { const k = t.w === 32 ? 'i32' : 'i64';
        if (t.b === 0n && t.c === 'eq') { push(t.a, k); op(k === 'i32' ? 0x45 : 0x50); return; }
        push(t.a, k); push(t.b, k); op(OP[k][t.c]); return; }
      const signed = t.c[0] === 's';
      for (const v of [t.a, t.b]) {
        if (typeof v === 'bigint') { ci32(signed ? BigInt.asIntN(t.w, v) : BigInt.asUintN(t.w, v)); continue; }
        push(v, 'i32'); if (signed) op(t.w === 8 ? 0xc0 : 0xc1); else { ci32((1 << t.w) - 1); op(OP.i32.and); }
      }
      op(OP.i32[t.c]);
    } else { const k = 'f' + t.w; push(t.a, k); push(t.b, k); op(OP[k][t.c]); }
  };
  const isV = v => typeof v === 'number' && ty[v] === 'v128';
  const trap = why => { ci32(traps.length); traps.push((names.get(id) ?? id) + ': ' + why); op(0x10); out.u(0); op(0x00); };

  const tracing = traced && (names.get(id) ?? '').endsWith(traced);
  const inst = i => { step(i); if (tracing) for (const d of defsOf(i)) { ci32(d); push(d, 'i64'); op(0x10); out.u(1); } };
  const step = i => {
    switch (i.o) {
      case 'mov': if (typeof i.a === 'number' && ty[i.a] === ty[i.d]) { get(L(i.a)); set(L(i.d)); } else { push(i.a, ty[i.d]); set(L(i.d)); } return;
      case 'bin': {
        const k = i.w === 32 ? 'i32' : 'i64';
        // Bits of floats are changed where they are.
        if (isV(i.d) && /^(and|or|xor)$/.test(i.op) && (isV(i.a) || typeof i.a === 'bigint') && (isV(i.b) || typeof i.b === 'bigint')) { push(i.a, 'v128'); push(i.b, 'v128'); simd(I4[i.op]); popv(i.d, i.w === 64); return; }
        if (i.w === 64 && isV(i.a) && /^sh[lr]$/.test(i.op) && typeof i.b === 'bigint') {
          if (isV(i.d)) { push(i.a, 'v128'); ci32(i.b & 63n); simd(I2[i.op]); set(L(i.d)); return; }
          if (i.op === 'shr' && i.b === 32n && ty[i.d] === 'i32') { push(i.a, 'v128'); simd(27, 1); set(L(i.d)); return; }
        }
        if (i.op === 'mulhu' || i.op === 'mulhs') {
          if (i.w === 32) { const sg = i.op === 'mulhs'; for (const v of [i.a, i.b]) { if (typeof v === 'bigint') ci64(sg ? BigInt.asIntN(32, v) : v & 0xffffffffn); else if (sg) { push(v, 'i32'); op(0xac); } else { push(v, 'i32'); op(0xad); } } op(OP.i64.mul); ci64(32); op(OP.i64.shr); op(0xa7); pop(i.d, 'i32'); }
          else { push(i.a, 'i64'); push(i.b, 'i64'); op(0x10); out.u(mulHigh(i.op === 'mulhs')); pop(i.d, 'i64'); }
          return;
        }
        if (i.op === 'deposit' || i.op === 'extract') { problem(i.op, names.get(id)); trap(i.op); return; }
        if (k === 'i64' && i.op === 'and' && ty[i.d] === 'i32') { push(i.a, 'i32'); push(i.b, 'i32'); if (typeof i.a === 'bigint' || typeof i.b === 'bigint') { op(OP.i32.and); set(L(i.d)); return; } }
        push(i.a, k); push(i.b, k); op(OP[k][i.op]); pop(i.d, k); return;
      }
      case 'div': { const k = i.w === 32 ? 'i32' : 'i64'; push(i.a, k); push(i.b, k); op(OP[k][i.op]); pop(i.d, k); return; }
      case 'un': {
        const k = i.w === 32 ? 'i32' : 'i64';
        if (i.op === 'not') { push(i.a, k); k === 'i32' ? ci32(-1) : ci64(-1); op(OP[k].xor); }
        else if (i.op === 'reciprocal') { k === 'i32' ? ci32(-1) : ci64(-1); push(1n, k); push(i.a, k); push(i.a, k); op(k === 'i32' ? 0x45 : 0x50, 0x1b, OP[k].divu); }
        else if (i.op === 'bswap' || i.op === 'prefetch') { problem(i.op, names.get(id)); push(i.a, k); }
        else { push(i.a, k); op(OP[k][i.op]); }
        pop(i.d, k); return;
      }
      case 'zext': if (i.w === 32 && isV(i.a) && isV(i.d)) { push(i.a, 'v128'); popv(i.d); return; } if (i.w === 64) { push(i.a, 'i64'); pop(i.d, 'i64'); return; } push(i.a, 'i32'); if (i.w < 32) { ci32((1 << i.w) - 1); op(OP.i32.and); } pop(i.d, 'i32'); return;
      case 'sext': if (i.s === 32) { push(i.a, 'i32'); if (i.w < 32) op(i.w === 8 ? 0xc0 : 0xc1); pop(i.d, 'i32'); } else { push(i.a, 'i64'); if (i.w < 64) op(i.w === 8 ? 0xc2 : i.w === 16 ? 0xc3 : 0xc4); pop(i.d, 'i64'); } return;
      case 'set': cmp(i.test); pop(i.d, 'i32'); return;
      case 'select': { const t = ty[i.d];
        if (t === 'v128' && !need[i.d] && !i.test.int && i.test.w === 32) { push(i.a, t); push(i.b, t); push(i.test.a, t); push(i.test.b, t); simd(F4[i.test.c]); simd(V.bitselect); set(L(i.d)); return; }
        push(i.a, t); push(i.b, t); cmp(i.test); op(0x1b); set(L(i.d)); return; }
      case 'lea': {
        const m = i.m;
        if (m.base === -1) { get(areaLocal); op(0xad); } else push(m.base, 'i64');
        if (m.index >= 0) { push(m.index, 'i64'); if (m.scale) { ci64(m.scale); op(OP.i64.shl); } op(OP.i64.add); }
        if (m.disp) { ci64(m.disp); op(OP.i64.add); }
        pop(i.d, 'i64'); return;
      }
      case 'load': {
        const t = ty[i.d], off = address(i.m);
        if (t === 'v128' && i.w >= 32) { simd(i.w === 32 ? V.load32 : V.load64); out.u(i.w === 32 ? 2 : 3); out.u(off); } else if (t === 'v128') { const [c, a] = LOADS.i32[i.w]; mem(c, a, off); conv('i32', t); }
        else if (t === 'f64') mem(0x2b, 3, off);
        else if (i.w === 64) { mem(0x29, 3, off); conv('i64', t); }
        else { const [c, a] = LOADS[t][i.w]; mem(c, a, off); }
        set(L(i.d)); return;
      }
      case 'store': {
        const off = address(i.m), t = typeof i.a === 'number' ? ty[i.a] : null;
        if (t === 'v128' && i.w >= 32) { get(L(i.a)); simd(i.w === 32 ? V.store32 : V.store64); out.u(i.w === 32 ? 2 : 3); out.u(off); out.u8(0); } else if (i.w === 64 && t === 'f64') { get(L(i.a)); mem(0x39, 3, off); }
        else { const k = i.w === 64 ? 'i64' : 'i32'; push(i.a, k); const [c, a] = STORES[k][i.w]; mem(c, a, off); }
        return;
      }
      case 'copy': {
        if (i.len > 96) { let o = address(i.m); if (o) { ci32(o); op(OP.i32.add); } o = address(i.m2); if (o) { ci32(o); op(OP.i32.add); } ci32(i.len); op(0xfc, 10, 0, 0); return; }
        const parts = []; let o = 0; while (o < i.len) { const w = i.len - o >= 8 ? 8 : i.len - o >= 4 ? 4 : i.len - o >= 2 ? 2 : 1; parts.push([o, w]); o += w; }
        const s = tmp('i32', 0), d = tmp('i32', 1); const so = address(i.m2); set(s); const dof = address(i.m); set(d);
        parts.forEach(([o, w], n) => { get(s); if (w === 8) mem(0x29, 0, so + o); else mem(w === 4 ? 0x35 : w === 2 ? 0x33 : 0x31, 0, so + o); set(tmp('i64', 10 + n)); });
        parts.forEach(([o, w], n) => { get(d); get(tmp('i64', 10 + n)); mem(w === 8 ? 0x37 : w === 4 ? 0x3e : w === 2 ? 0x3d : 0x3c, 0, dof + o); });
        return;
      }
      case 'fbin': { const k = 'f' + i.w;
        if (i.w === 32 && isV(i.d) && F4[i.op]) { if (!/sqrt|trunc|floor|ceil|nearest/.test(i.op)) push(i.a, 'v128'); push(i.b, 'v128'); simd(F4[i.op]); popv(i.d); return; } if (i.op === 'round') { problem('round', names.get(id)); } const one = /sqrt|trunc|floor|ceil|nearest|round/.test(i.op); if (!one) push(i.a, k); push(i.b, k); op(OP[k][i.op === 'round' ? 'nearest' : i.op]); pop(i.d, k); return; }
      case 'fneg': if (i.w === 32 && isV(i.d)) { push(i.a, 'v128'); push(0x80000000n, 'v128'); simd(V.xor); popv(i.d); return; } push(i.a, 'f' + i.w); op(OP['f' + i.w].neg); pop(i.d, 'f' + i.w); return;
      case 'itof': { const k = i.s === 32 ? 'i32' : 'i64'; push(i.a, k); op(i.w === 32 ? (k === 'i32' ? 0xb2 : 0xb4) : (k === 'i32' ? 0xb7 : 0xb9)); pop(i.d, 'f' + i.w); return; }
      case 'ftoi': if (i.w === 32 && i.s === 32 && isV(i.a)) { push(i.a, 'v128'); simd(248); simd(27, 0); conv('i32', ty[i.d]); set(L(i.d)); return; } push(i.a, 'f' + i.w); op(0xfc, (i.s === 32 ? 0 : 4) + (i.w === 32 ? 0 : 2)); pop(i.d, i.s === 32 ? 'i32' : 'i64'); return;
      case 'ftof': if (i.w === 32) { push(i.a, 'f64'); op(0xb6); pop(i.d, 'f32'); } else { push(i.a, 'f32'); op(0xbb); pop(i.d, 'f64'); } return;
      case 'three': {
        if (i.op === 'fma') { const k = 'f' + i.x; push(i.a, k); push(i.b, k); op(OP[k].mul); push(i.c, k); op(OP[k].add); pop(i.d, k); problem('fma is rounded twice', names.get(id)); return; }
        if (i.op === 'sum') { push(i.a, 'i64'); push(i.b, 'i64'); op(i.x ? OP.i64.sub : OP.i64.add); push(i.c, 'i64'); ci64(1); op(OP.i64.and); op(i.x ? OP.i64.sub : OP.i64.add); pop(i.d, 'i64'); return; }
        problem('three ' + i.op, names.get(id)); trap(i.op); return;
      }
      case 'lanes': return lanes(i);
      case 'addr': { const y = f.symbols[i.at - 1]; if (!y || y.kind === 'function') { problem('address of a function', names.get(id)); ci64(0); } else ci64(place.get(y.kind + y.id)); pop(i.d, 'i64'); return; }
      case 'bulk': push(i.a, 'i32'); push(i.b, 'i32'); push(i.c, 'i32'); op(0xfc, 10, 0, 0); return;
      case 'call': return call(i);
    }
    throw new Error(i.o);
  };
  const lanes = i => {
    const m = /^(floattest|float|lowest|fmin|fmax|each|test|pick|vector|shiftand|choose|slide|lookup)_?(.*)$/.exec(i.op), k = m[1], x = k === 'vector' ? VECTOR[+m[2]] : m[2];
    const F = i.w === 32 ? F4 : F2, one = /sqrt|trunc|floor|ceil|nearest/.test(x), wide = i.w === 64;
    const both = () => { push(i.a, 'v128'); push(i.b, 'v128'); };
    const mix = (...four) => { both(); simd(V.shuffle); for (const l of four) for (let b = 0; b < 4; b++) out.u8((l < 2 ? 0 : 8) + l * 4 + b); popv(i.d, true); };
    if (wide && /^(float|fmin|fmax)$/.test(k) && ty[i.d] !== 'v128') {
      if (k === 'float') { if (!one) push(i.a, 'f64'); push(i.b, 'f64'); op(OP.f64[x]); } else { push(i.a, 'f64'); push(i.b, 'f64'); push(i.a, 'f64'); push(i.b, 'f64'); op(OP.f64[k === 'fmin' ? 'lt' : 'gt'], 0x1b); }
      pop(i.d, 'f64'); return;
    }
    if (k === 'float') { if (!one) push(i.a, 'v128'); push(i.b, 'v128'); simd(F[x]); popv(i.d, true); return; }
    if (k === 'lowest') {
      if (need[i.d]) push(i.a, 'v128');
      if (!one) push(i.a, 'v128'); push(i.b, 'v128'); simd(F4[x]);
      if (need[i.d]) { simd(31, 0); simd(32, 0); }
      popv(i.d, true); return;
    }
    // The first where it is less than the second, and else the second.
    if (k === 'fmin' || k === 'fmax') { push(i.b, 'v128'); push(i.a, 'v128'); simd((k === 'fmin' ? V.pmin : V.pmax) + (wide ? 12 : 0)); popv(i.d, true); return; }
    if (k === 'floattest') { both(); simd(F[x]); popv(i.d, true); return; }
    if (k === 'each' && /^(and|or|xor)$/.test(x)) { both(); simd(I4[x]); popv(i.d, true); return; }
    if (x === 'andnot') { push(i.b, 'v128'); push(i.a, 'v128'); simd(V.andnot); popv(i.d, true); return; }
    if (k === 'each' && (wide ? I2 : I4)[x] && !/^sh|sar/.test(x) && i.w >= 32) { both(); simd((wide ? I2 : I4)[x]); popv(i.d, true); return; }
    if (k === 'test' && i.w >= 32 && (wide ? I2 : I4)[x]) { both(); simd((wide ? I2 : I4)[x]); popv(i.d, true); return; }
    if (k === 'choose' && i.w >= 32 && (wide ? I2 : I4)[x]) { both(); both(); simd((wide ? I2 : I4)[x]); simd(V.bitselect); popv(i.d, true); return; }
    if (k === 'pick') { const [a, b] = x.split('_').map(Number); mix(a, b, a, b); return; }
    if (x === 'ziplow' && i.w === 32) { mix(0, 2, 0, 2); return; }
    if (x === 'ziphigh' && i.w === 32) { mix(1, 3, 1, 3); return; }
    if (x === 'inttofloat' && i.w === 32) { push(i.b, 'v128'); simd(250); popv(i.d, true); return; }
    if (x === 'floattoint' && i.w === 32) { push(i.b, 'v128'); simd(248); popv(i.d, true); return; }
    if (/^(shl|shr|sar)$/.test(x) && i.w >= 32 && typeof i.b === 'bigint' && i.b < BigInt(i.w)) { push(i.a, 'v128'); ci32(i.b); simd((wide ? I2 : I4)[x]); popv(i.d, true); return; }
    if (k === 'shiftand' && i.w === 32) { const [left, c] = x.split('_').map(Number); push(i.a, 'v128'); ci32(c); simd(left ? I4.shl : I4.shr); push(i.b, 'v128'); simd(V.and); popv(i.d, true); return; }
    problem('lanes ' + i.op + ' ' + (V[x] ?? x) + ' ' + i.w, names.get(id)); trap('lanes ' + i.op);
  };
  const call = i => {
    const c = f.callees[i.callee];
    if (c.kind === 'function') {
      if (isTrap(c.id)) { if (!PANIC.test(names.get(c.id) ?? '')) problem('no code for ' + (names.get(c.id) ?? c.id), names.get(id)); trap(names.get(c.id) ?? c.id); return; }
      const s = sigs.get(c.id); i.args.forEach((v, k) => push(v, s.p[k])); op(0x10); out.u(funcIndex.get(c.id));
      for (let k = i.res.length - 1; k >= 0; k--) pop(i.res[k], s.r[k]); return;
    }
    if (c.kind === 'rt_copy') { push(i.args[0], 'i32'); push(i.args[1], 'i32'); push(i.args[2], 'i32'); op(0xfc, 10, 0, 0); return; }
    if (c.kind === 'rt_fill') { push(i.args[0], 'i32'); push(i.args[1], 'i32'); push(i.args[2], 'i32'); op(0xfc, 11, 0); return; }
    if (c.kind === 'opaque' || c.kind === 'pause') { i.res.forEach((r, k) => { push(i.args[k] ?? 0n, ty[r]); set(L(r)); }); return; }
    if (c.kind !== 'rt_panic') problem('call of ' + c.kind, names.get(id));
    trap(c.kind);
  };

  // Entry.
  if (f.area > 0) { op(0x23); out.u(0); ci32(Math.ceil(f.area / 16) * 16); op(OP.i32.sub); tee(areaLocal); op(0x24); out.u(0); }
  f.params.forEach((p, k) => { if (local[p] !== k) { get(k); conv(sig.p[k], ty[p]); set(L(p)); } });

  // Control flow, after Ramsey's "Beyond Relooper".
  const succ = f.blocks.map(b => { const t = b.term; return t.k === 'jump' ? [t.to] : t.k === 'branch' ? [t.yes, t.no] : t.k === 'switch' ? [...t.cases.map(c => c[1]), ...(t.other >= 0 ? [t.other] : [])] : []; });
  const post = [], state = new Uint8Array(nb);
  { const st = [[0, 0]]; state[0] = 1; while (st.length) { const top = st[st.length - 1]; if (top[1] < succ[top[0]].length) { const s = succ[top[0]][top[1]++]; if (!state[s]) { state[s] = 1; st.push([s, 0]); } } else { post.push(top[0]); st.pop(); } } }
  const rpo = post.reverse(), num = new Int32Array(nb).fill(-1); rpo.forEach((b, i) => num[b] = i);
  const pred = Array.from({ length: nb }, () => []); for (const b of rpo) for (const s of succ[b]) pred[s].push(b);
  const idom = new Int32Array(nb).fill(-1); idom[0] = 0;
  for (let go = true; go;) { go = false; for (const b of rpo) { if (b === 0) continue; let n = -1; for (const p of pred[b]) if (idom[p] >= 0) { if (n < 0) n = p; else { let a = p, c = n; while (a !== c) { while (num[a] > num[c]) a = idom[a]; while (num[c] > num[a]) c = idom[c]; } n = a; } } if (idom[b] !== n) { idom[b] = n; go = true; } } }
  const dominates = (a, b) => { while (num[b] > num[a]) b = idom[b]; return a === b; };
  let bad = false; const header = new Uint8Array(nb), merge = new Uint8Array(nb), kids = Array.from({ length: nb }, () => []);
  for (const b of rpo) { if (b) kids[idom[b]].push(b); let fwd = 0; for (const p of pred[b]) { if (num[p] >= num[b]) { header[b] = 1; if (!dominates(b, p)) bad = true; } else fwd++; } if (fwd > 1) merge[b] = 1; }
  for (const b of rpo) if (f.blocks[b].term.k === 'switch') for (const s of succ[b]) merge[s] = 1;
  const ret = values => { values.forEach((v, k) => push(v, sig.r[k])); if (f.area > 0) { get(areaLocal); ci32(Math.ceil(f.area / 16) * 16); op(OP.i32.add); op(0x24); out.u(0); } op(0x0f); };
  const switchOn = (t, jump) => {
    const top = t.cases.reduce((m, c) => c[0] > m ? c[0] : m, 0n);
    if (top < 1024n) {
      const n = Number(top) + 1, tab = new Array(n).fill(t.other); for (const [k, to] of t.cases) tab[Number(k)] = to;
      const miss = t.other >= 0 ? t.other : t.cases[0][1];
      push(t.on, 'i32'); if (t.other >= 0 && ty[t.on] !== 'i32') { ci32(n); push(t.on, 'i64'); ci64(n); op(OP.i64.ult); op(0x1b); }
      op(0x0e); out.u(n); for (const to of tab) out.u(jump(to < 0 ? miss : to)); out.u(jump(miss)); return;
    }
    for (const [k, to] of t.cases) { push(t.on, 'i64'); ci64(k); op(OP.i64.eq); op(0x0d); out.u(jump(to)); }
    if (t.other >= 0) { op(0x0c); out.u(jump(t.other)); } else op(0x00);
  };
  if (!bad) {
    const ctx = []; // Innermost last: {loop: b}, {after: b} or {if: true}.
    const depth = to => { for (let i = ctx.length - 1; i >= 0; i--) if (ctx[i].loop === to || ctx[i].after === to) return ctx.length - 1 - i; throw new Error('label'); };
    const go = (from, to) => { if (num[to] <= num[from] || merge[to]) { const d = depth(to); op(0x0c); out.u(d); } else tree(to); };
    const node = (b, ys) => {
      if (ys.length) { const y = ys[ys.length - 1]; op(0x02, 0x40); ctx.push({ after: y }); node(b, ys.slice(0, -1)); ctx.pop(); op(0x0b); tree(y); return; }
      const bl = f.blocks[b]; bl.insts.forEach(inst);
      const t = bl.term;
      if (t.k === 'jump') go(b, t.to);
      else if (t.k === 'branch') {
        const far = to => num[to] <= num[b] || merge[to];
        cmp(t.test);
        if (far(t.yes)) { op(0x0d); out.u(depth(t.yes)); go(b, t.no); }
        else { op(0x04, 0x40); ctx.push({ if: true }); go(b, t.yes); op(0x05); go(b, t.no); ctx.pop(); op(0x0b); op(0x00); }
      } else if (t.k === 'switch') switchOn(t, depth);
      else if (t.k === 'return') ret(t.values); else op(0x00);
    };
    const tree = b => {
      const ys = kids[b].filter(k => merge[k]).sort((x, y) => num[y] - num[x]).reverse();
      // The merge node that comes last in reverse postorder is outermost.
      if (header[b]) { op(0x03, 0x40); ctx.push({ loop: b }); node(b, ys); ctx.pop(); op(0x0b); op(0x00); } else node(b, ys);
    };
    tree(0);
  } else {
    irreducible++;
    const pc = fresh('i32'); ci32(0); set(pc); op(0x03, 0x40);
    rpo.forEach(() => op(0x02, 0x40)); get(pc); op(0x0e); out.u(rpo.length); rpo.forEach((_, i) => out.u(i)); out.u(0);
    rpo.forEach((b, i) => {
      op(0x0b); const up = rpo.length - 1 - i, bl = f.blocks[b]; bl.insts.forEach(inst); const t = bl.term;
      const jump = (to, extra = 0) => { ci32(num[to]); set(pc); op(0x0c); out.u(up + extra); };
      if (t.k === 'jump') jump(t.to); else if (t.k === 'branch') { cmp(t.test); op(0x04, 0x40); jump(t.yes, 1); op(0x0b); jump(t.no); }
      else if (t.k === 'switch') { for (const [k, to] of t.cases) { push(t.on, 'i64'); ci64(k); op(OP.i64.eq); op(0x04, 0x40); jump(to, 1); op(0x0b); } if (t.other >= 0) jump(t.other); else op(0x00); }
      else if (t.k === 'return') ret(t.values); else op(0x00);
    });
    op(0x0b);
  }
  op(0x00, 0x0b);
  const head = new Out(), groups = []; for (const t of localTypes) { if (groups.length && groups[groups.length - 1][1] === t) groups[groups.length - 1][0]++; else groups.push([1, t]); }
  head.u(groups.length); for (const [n, t] of groups) { head.u(n); head.u8(T[t]); }
  return Buffer.concat([head.done(), out.done()]);
}
function mulHigh(signed) {
  return helper(signed ? 'mulhs' : 'mulhu', ['i64', 'i64'], ['i64'], 4, () => {
    const o = new Out(), g = n => { o.u8(0x20); o.u(n); }, s = n => { o.u8(0x21); o.u(n); }, k = v => { o.u8(0x42); o.s(v); }, x = (...b) => b.forEach(c => o.u8(c));
    const { add, mul, and, shr, sub, sar } = OP.i64, lo = n => { g(n); k(0xffffffffn); x(and); }, hi = n => { g(n); k(32); x(shr); };
    lo(0); lo(1); x(mul); k(32); x(shr); hi(0); lo(1); x(mul); x(add); s(2);              // 2 = hi*lo + carry
    lo(0); hi(1); x(mul); g(2); k(0xffffffffn); x(and); x(add); k(32); x(shr); hi(0); hi(1); x(mul); x(add); g(2); k(32); x(shr); x(add);
    if (signed) { g(0); k(63); x(sar); g(1); x(and); x(sub); g(1); k(63); x(sar); g(0); x(and); x(sub); }
    x(0x0b); return Buffer.concat([Buffer.from([1, 4, 0x7e]), o.done()]);
  });
}

// ---------------------------------------------------------------- the module
const bodies = order.map(compile);
const typeOf = order.map(id => typeId(sigs.get(id).p, sigs.get(id).r));
const mod = new Out(); mod.raw([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0]);
const section = (n, fill) => { const s = new Out(); fill(s); mod.u8(n); mod.u(s.n); mod.raw(s.done()); };
const helperBodies = helpers.map(h => h.body());
section(1, s => { s.u(typeList.length); for (const [p, r] of typeList) { s.u8(0x60); s.u(p.length); p.forEach(t => s.u8(T[t])); s.u(r.length); r.forEach(t => s.u8(T[t])); } });
section(2, s => { s.u(imports.length); for (const [m, n, t] of imports) { s.str(m); s.str(n); s.u8(0); s.u(t); } });
section(3, s => { s.u(order.length + helpers.length); typeOf.forEach(t => s.u(t)); helpers.forEach(h => s.u(h.type)); });
section(5, s => { s.u(1); s.u8(0); s.u(Math.ceil(heapBase / 65536)); });
section(6, s => { s.u(2); s.u8(T.i32); s.u8(1); s.u8(0x41); s.s(stackTop); s.u8(0x0b); s.u8(T.i32); s.u8(0); s.u8(0x41); s.s(heapBase); s.u8(0x0b); });
section(7, s => { s.u(roots.length + 2); s.str('memory'); s.u8(2); s.u(0); s.str('heapBase'); s.u8(3); s.u(1); for (const [id, n] of roots) { s.str(n.replace(/^.*::api_/, '')); s.u8(0); s.u(funcIndex.get(id)); } });
section(10, s => { s.u(bodies.length + helpers.length); for (const b of [...bodies, ...helperBodies]) { s.u(b.length); s.raw(b); } });
if (pool.size) { const b = Buffer.alloc(pool.size * 8); for (const [v, a] of pool) b.writeBigUInt64LE(BigInt.asUintN(64, v), a - POOL - 16); segments.push([POOL + 16, b]); if (pool.size > 8000) throw new Error('pool'); }
section(11, s => { s.u(segments.length); for (const [a, b] of segments) { s.u(0); s.u8(0x41); s.s(a); s.u8(0x0b); s.u(b.length); s.raw(b); } });
if (flags.includes('--names')) section(0, s => { s.str('name'); const m = new Out(); m.u(order.length); order.forEach(id => { m.u(funcIndex.get(id)); m.str(names.get(id) ?? id); }); s.u8(1); s.u(m.n); s.raw(m.done()); });
fs.writeFileSync(output, mod.done());
fs.writeFileSync(output + '.traps.json', JSON.stringify(traps));
console.log(`${roots.length} exports, ${order.length} functions (${irreducible} irreducible), ${dataOrder.length} statics, data at ${DATA}, heap at ${heapBase}, ${mod.n} bytes`);
for (const [p, w] of problems) console.log('  note: ' + p + '  <- ' + [...w].slice(0, 4).join(', '));
