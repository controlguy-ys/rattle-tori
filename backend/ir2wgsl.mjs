// Translates kernels from the Rattle compiler's IR into WGSL, for the graphics card.
// node ir2wgsl.mjs IN.ir OUT.json
// A kernel is a function named CRATE::api_k_NAME, api_v_NAME for vertices,
// api_f_NAME for fragments or api_s_NAME for the points of the screen, which read the picture buffers.
// Its first parameter points at the world, which the card can only read, and a kernel's second at the
// picture buffers, which it can also write. Every other parameter is a number.
//
// Pointers become byte addresses in those buffers. A 64-bit register becomes one u32 where nothing reads its
// upper half or where it is an address or a size, and a vec2u where it carries two packed halves.
// Functions named gpu_NAME turn into what `INTRINSICS` says instead of being translated.
import fs from 'node:fs';
import { read } from './ir.mjs';

const [,, input, output, ...flags] = process.argv;
const { funcs, defs, names } = read(input);
const problems = new Map();
const problem = (what, where) => { if (!problems.has(what)) problems.set(what, new Set()); problems.get(what).add(where); };
const PANIC = /^(core|std|alloc)::(panicking|panic|option::(unwrap|expect)_failed|result::unwrap_failed|slice::index::slice_|process::abort)|::panic(_|$)|begin_panic|out_of_bounds/;
const isTrap = id => PANIC.test(names.get(id) ?? '') || !funcs.has(id);
const roots = [...names].filter(([id, n]) => /^[^:]+::api_[kvfs]_\w+$/.test(n) && funcs.has(id));

// What stands for a call: the kinds of its arguments and of its result, and the text.
const f = 'f', u = 'u', p = 'p';
const INTRINSICS = {
  sin: [[f], f, a => `sin(${a})`], cos: [[f], f, a => `cos(${a})`], exp: [[f], f, a => `exp(${a})`], exp2: [[f], f, a => `exp2(${a})`], log2: [[f], f, a => `log2(${a})`],
  pow: [[f, f], f, (a, b) => `pow(${a}, ${b})`], atan2: [[f, f], f, (a, b) => `atan2(${a}, ${b})`],
  // Half floats in pairs.
  half: [[f, f], u, (a, b) => `pack2x16float(vec2f(${a}, ${b}))`], half_a: [[u], f, a => `unpack2x16float(${a}).x`], half_b: [[u], f, a => `unpack2x16float(${a}).y`],
  // A small stack for walking trees.
  push: [[u, u], null, (at, v) => `T[(${at}) & 63u] = ${v};`], pop: [[u], u, at => `T[(${at}) & 63u]`],
  // What the drawing passes left for each point, and what a vertex sends on.
  mark: [[u, u, u], u, (n, x, y) => `mark(${n}, ${x}, ${y})`], far: [[u, u], f, (x, y) => `textureLoad(zbuf, vec2u(${x}, ${y}), 0)`],
  glow: [[u, u, u], f, (n, x, y) => `glow(${n}, ${x}, ${y})`],
  out: [[u, f], null, (i, v) => `O[${i}] = ${v};`],
};
// With --exact the card computes sines and powers with the same code as the processor, to compare them.
if (flags.includes('--exact')) for (const k of ['sin', 'cos', 'exp', 'exp2', 'log2', 'pow', 'atan2', 'half', 'half_a', 'half_b']) delete INTRINSICS[k];
const intrinsic = id => { const m = /::gpu_(\w+)$/.exec(names.get(id) ?? ''); return m ? INTRINSICS[m[1]] ?? (flags.includes('--exact') || problem('intrinsic ' + m[1], ''), null) : null; };

const VECTOR = 'andnot shl shr sar ziplow ziphigh pack packsigned narrow mulwide muladd sumabs tops inttofloat shlby shrby sarby addclamped subclamped addclampedsigned subclampedsigned extendlow extendhigh mulhighsigned magnitude floattoint quotient widenfloatlow widenfloathigh narrowfloats inttodoublelow inttodoublehigh doublestoints rol'.split(' ');
const laneOp = i => { const m = /^(floattest|float|lowest|fmin|fmax|each|test|pick|vector|shiftand|choose)_?(.*)$/.exec(i.op); return m[1] === 'vector' ? ['vector', VECTOR[+m[2]]] : [m[1], m[2]]; };
const defsOf = i => i.o === 'call' ? i.res : i.d === undefined ? [] : [i.d];

// ---------------------------------------------------------------- which registers carry two halves
const needs = new Map();
function needOf(id) {
  if (needs.has(id)) return needs.get(id);
  const g = funcs.get(id), need = new Uint8Array(g.nregs); needs.set(id, need); let go = true;
  const N = v => { if (typeof v === 'number' && v >= 0 && !need[v]) { need[v] = 1; go = true; } };
  while (go) {
    go = false;
    for (const b of g.blocks) {
      for (const i of b.insts) {
        const d = i.d === undefined || need[i.d];
        switch (i.o) {
          case 'mov': if (d) N(i.a); break;
          case 'select': if (d) { N(i.a); N(i.b); } break;
          case 'bin': if (i.w === 64) { if (/^(shr|sar)$/.test(i.op) && typeof i.b === 'bigint' && i.b >= 32n) N(i.a); else if (d && /^(and|or|xor)$/.test(i.op) && !(i.op === 'and' && [i.a, i.b].some(v => typeof v === 'bigint' && v < 0x100000000n))) { N(i.a); N(i.b); } } break;
          case 'store': if (i.w === 64) N(i.a); break;
          case 'call': { const c = g.callees[i.callee]; if (c.kind !== 'function' || isTrap(c.id)) break; const k = intrinsic(c.id); if (!k) { const n = needOf(c.id), ps = funcs.get(c.id).params; i.args.forEach((v, q) => { if (n[ps[q]]) N(v); }); } break; }
          case 'lanes': {
            const [k, x] = laneOp(i);
            if (i.w === 64 && k !== 'each' && !/^(andnot|shl|shr)$/.test(x) && !/^test_(eq|sgt)$/.test(i.op)) { problem('doubles in lanes ' + i.op, names.get(id)); break; }
            if (i.w === 64 && /^sh/.test(x)) { if (x === 'shr') N(i.a); break; }
            if (k === 'lowest') { if (d) N(i.a); }
            else if (x === 'ziplow') break; else if (x === 'ziphigh') { N(i.a); N(i.b); }
            else if (k === 'pick') { const [a, c] = x.split('_').map(Number); if (a & 1) N(a < 2 ? i.a : i.b); if (d && c & 1) N(c < 2 ? i.a : i.b); }
            else if (d) { N(i.a); N(i.b); }
            break;
          }
        }
      }
      const t = b.term; if (t.k === 'return') t.values.forEach((v, k) => { if (retNeed(id)[k]) N(v); });
    }
  }
  return need;
}
// Results that callers read whole. Any result that some path computes from packed halves counts.
const rets = new Map();
function retNeed(id) {
  if (rets.has(id)) return rets.get(id);
  const r = []; rets.set(id, r);
  for (const [cid, g] of funcs) { if (!reach.has(cid)) continue; for (const b of g.blocks) for (const i of b.insts) if (i.o === 'call' && g.callees[i.callee].id === id && g.callees[i.callee].kind === 'function') i.res.forEach((d, k) => { r[k] ||= wide(g, d); }); }
  return r;
}
// Whether anything takes this register apart or uses both of its halves.
function wide(g, r) {
  const set = new Set([r]); let hit = false;
  for (let go = true; go;) { go = false; const A = d => { if (!set.has(d)) { set.add(d); go = true; } };
    for (const b of g.blocks) { for (const i of b.insts) {
      const has = v => typeof v === 'number' && set.has(v);
      if (i.o === 'mov' && has(i.a)) A(i.d); if (i.o === 'select' && (has(i.a) || has(i.b))) A(i.d);
      if (i.o === 'store' && i.w === 64 && has(i.a)) hit = true;
      if (i.o === 'bin' && i.w === 64 && /^(shr|sar)$/.test(i.op) && has(i.a) && typeof i.b === 'bigint' && i.b >= 32n) hit = true;
      if (i.o === 'lanes' && (has(i.a) || has(i.b))) hit = true;
    } if (b.term.k === 'return' && b.term.values.some(v => typeof v === 'number' && set.has(v))) hit = true; } }
  return hit;
}
const reach = new Set();
{ const work = roots.map(r => r[0]); while (work.length) { const id = work.pop(); if (reach.has(id)) continue; reach.add(id); for (const c of funcs.get(id).callees) if (c.kind === 'function' && !isTrap(c.id) && !intrinsic(c.id)) work.push(c.id); } }

// ---------------------------------------------------------------- constants in memory
const constAt = new Map(); let constWords = [];
function placeConst(kind, id) {
  const key = kind + id; if (constAt.has(key)) return constAt.get(key);
  const d = defs.get(key); if (!d?.bytes || d.ptrs.length) { problem('constant ' + (d?.name ?? key), ''); return 0; }
  const at = constWords.length * 4; constAt.set(key, at); const b = Buffer.alloc(Math.ceil(d.size / 16) * 16); d.bytes.copy(b); for (let i = 0; i < b.length; i += 4) constWords.push(b.readUInt32LE(i)); return at;
}

// ---------------------------------------------------------------- one function
const TY = { u: 'u32', f: 'f32', p: 'vec2u' }, ZERO = { u: '0u', f: '0.0', p: 'vec2u()' };
const lit = v => { const b = Buffer.alloc(4); b.writeUInt32LE(Number(BigInt.asUintN(32, v))); const x = b.readFloatLE(); if (!Number.isFinite(x)) return `bitcast<f32>(${b.readUInt32LE()}u)`; if (Object.is(x, -0)) return '-0.0'; let s = String(Math.fround(x)); for (let k = 1; k < 10; k++) { const c = x.toPrecision(k); if (Math.fround(+c) === x) { s = String(+c); break; } } return /[.e]/.test(s) ? s + 'f' : s + '.0f'; };
const lo32 = v => `${BigInt.asUintN(32, v)}u`;

// Where each function's stack begins: past the deepest of its callers, since nothing calls itself.
function depths(root) {
  const at = new Map(), order = [], seen = new Set();
  const calls = id => funcs.get(id).callees.filter(c => c.kind === 'function' && c.id !== id && !isTrap(c.id) && !intrinsic(c.id)).map(c => c.id);
  const visit = id => { if (seen.has(id)) return; seen.add(id); calls(id).forEach(visit); order.push(id); }; visit(root); at.set(root, 0);
  for (const id of order.reverse()) { const next = at.get(id) + Math.ceil(funcs.get(id).area / 16) * 16; for (const c of calls(id)) at.set(c, Math.max(at.get(c) ?? 0, next)); }
  return at;
}
class Unit {
  constructor(name, root) { this.depth = depths(root); this.name = name; this.made = new Map(); this.text = []; this.stack = 0; this.uses = new Set(); this.slots = new Map(); }
  // A copy of the function for the memory that its pointers lie in. `spaces` holds M, P, S, C or nothing. A
  // pointer to a part of the stack that itself holds pointers to the stack is given with its address: S=64.
  fn(id, spaces) {
    const area = this.depth.get(id), key = id + '/' + spaces.join(); if (this.made.has(key)) return this.made.get(key);
    const base = (names.get(id) ?? id).replace(/^.*?::/, '').replace(/[^A-Za-z0-9]+/g, '_').replace(/^_|_$/g, '').slice(-40), info = { name: base + '_' + this.made.size, rets: [] };
    this.made.set(key, info); compile(this, id, spaces, area, info); return info;
  }
}

// Indices are taken to be in range, so a branch around a panic always goes the other way.
function trust(g) {
  const dead = g.blocks.map(b => b.term.k === 'stuck');
  for (const b of g.blocks) { const t = b.term; if (t.k !== 'branch') continue; if (dead[t.yes] && !dead[t.no]) b.term = { k: 'jump', to: t.no }; else if (dead[t.no] && !dead[t.yes]) b.term = { k: 'jump', to: t.yes }; }
}
for (const id of reach) trust(funcs.get(id));
function compile(unit, id, spaces, area, info) {
  const g = funcs.get(id), need = needOf(id), me = names.get(id) ?? id, nb = g.blocks.length;
  const next = area + Math.ceil(g.area / 16) * 16; unit.stack = Math.max(unit.stack, next);
  // Where each register is defined and used.
  const defAt = Array.from({ length: g.nregs }, () => []), useIn = Array.from({ length: g.nregs }, () => new Set());
  const usesOf = i => { const r = []; const A = v => { if (typeof v === 'number' && v >= 0) r.push(v); }; for (const k of ['a', 'b', 'c']) A(i[k]); for (const m of [i.m, i.m2]) if (m) { A(m.base); A(m.index); } if (i.test) { A(i.test.a); A(i.test.b); } if (i.args) i.args.forEach(A); return r; };
  g.blocks.forEach((b, n) => { for (const i of b.insts) { for (const d of defsOf(i)) defAt[d].push([n, i]); for (const r of usesOf(i)) useIn[r].add(n); } const t = b.term; for (const v of [t.on, t.test?.a, t.test?.b, ...(t.values ?? [])]) if (typeof v === 'number') useIn[v].add(n); });
  const isParam = new Set(g.params);

  // Float or not.
  const kind = new Array(g.nregs).fill('u'), fuse = new Uint8Array(g.nregs), iuse = new Uint8Array(g.nregs);
  const mark = (v, a) => { if (typeof v === 'number') a[v] = 1; };
  const links = [];
  for (const b of g.blocks) for (const i of b.insts) {
    if (i.o === 'fbin' || i.o === 'fneg') { mark(i.a, fuse); mark(i.b, fuse); mark(i.d, fuse); } else if (i.o === 'itof') { mark(i.d, fuse); mark(i.a, iuse); } else if (i.o === 'ftoi') { mark(i.a, fuse); mark(i.d, iuse); }
    else if (i.o === 'three' && i.op === 'fma') [i.a, i.b, i.c, i.d].forEach(v => mark(v, fuse));
    else if (i.o === 'lanes') { const [k] = laneOp(i); const a = /^(float|floattest|fmin|fmax|lowest)$/.test(k) ? fuse : null; if (a) { mark(i.a, a); mark(i.b, a); if (k !== 'floattest') mark(i.d, a); } }
    else if (i.o === 'mov') links.push([i.d, i.a]); else if (i.o === 'select') links.push([i.d, i.a], [i.d, i.b]);
    else if (i.o === 'call') { const c = g.callees[i.callee], k = c.kind === 'function' && intrinsic(c.id); if (k) { i.args.forEach((v, q) => mark(v, k[0][q] === 'f' ? fuse : iuse)); if (k[1]) mark(i.res[0], k[1] === 'f' ? fuse : iuse); } }
    else if (i.o !== 'load' && i.o !== 'store') { for (const r of usesOf(i)) if (r !== i.test?.a && r !== i.test?.b) mark(r, iuse); for (const d of defsOf(i)) mark(d, iuse); }
    for (const m of [i.m, i.m2]) if (m) { mark(m.base, iuse); mark(m.index, iuse); }
    const t = i.test; if (t) { mark(t.a, t.int ? iuse : fuse); mark(t.b, t.int ? iuse : fuse); }
  }
  for (const b of g.blocks) { const t = b.term.test; if (t) { mark(t.a, t.int ? iuse : fuse); mark(t.b, t.int ? iuse : fuse); } if (b.term.k === 'switch') mark(b.term.on, iuse); }
  for (let go = true; go;) { go = false; for (const [a, b] of links) if (typeof b === 'number') for (const x of [fuse, iuse]) if (x[a] !== x[b]) { x[a] = x[b] = 1; go = true; } }
  for (let r = 0; r < g.nregs; r++) kind[r] = need[r] ? 'p' : fuse[r] && !iuse[r] ? 'f' : 'u';

  // Constant registers, the memory that addresses lie in, and what is known of values modulo 16.
  const konst = new Map(), space = new Array(g.nregs).fill(null), mod = Array.from({ length: g.nregs }, () => null);
  g.params.forEach((r, k) => { space[r] = spaces[k] ?? null; if (space[r]?.startsWith('S=')) { konst.set(r, BigInt(space[r].slice(2))); space[r] = 'S'; } if (space[r] === 'M0' || space[r] === 'P0') { konst.set(r, 0n); space[r] = space[r][0]; } mod[r] = konst.has(r) ? [16, 0] : [1, 0]; });
  const spaceOf = v => v === -1 ? 'S' : typeof v === 'number' ? space[v] : null;
  const once = r => defAt[r].length === 1 && !isParam.has(r);
  const K = v => typeof v === 'bigint' ? v : v === -1 ? BigInt(area) : konst.get(v);
  const mine = new Set(), fixed = m => { const a = K(m.base), x = m.index < 0 ? 0n : K(m.index); return a === undefined || x === undefined ? null : Number(a + (x << BigInt(m.scale))) + m.disp; };
  for (let round = 0; round < 8; round++) {
  for (let go = true; go;) {
    go = false;
    for (const b of g.blocks) for (const i of b.insts) {
      if (i.d === undefined || !once(i.d) || konst.has(i.d)) continue; let v;
      if (i.o === 'mov') v = K(i.a);
      else if (i.o === 'lea') { const a = K(i.m.base), x = i.m.index < 0 ? 0n : K(i.m.index); if (a !== undefined && x !== undefined) v = a + (x << BigInt(i.m.scale)) + BigInt(i.m.disp); }
      else if (i.o === 'bin' && i.op === 'add' && i.w === 64) { const a = K(i.a), x = K(i.b); if (a !== undefined && x !== undefined) v = BigInt.asIntN(64, a + x); }
      else if (i.o === 'addr') { const y = g.symbols[i.at - 1]; if (y && y.kind !== 'function') v = BigInt(placeConst(y.kind, y.id)); }
      else if (i.o === 'load' && i.w === 64 && spaceOf(i.m.base) === 'S') { const at = fixed(i.m); if (at !== null) v = unit.slots.get(at)?.k ?? undefined; }
      if (v !== undefined) { konst.set(i.d, v); go = true; }
    }
  }
  for (let go = true, n = 0; go && n < 50; n++) {
    go = false;
    const put = (d, s) => { if (s && space[d] !== s) { if (space[d]) problem(`an address in both ${space[d]} and ${s}`, me); else { space[d] = s; go = true; } } };
    for (const b of g.blocks) for (const i of b.insts) {
      if (i.o === 'mov') put(i.d, spaceOf(i.a)); else if (i.o === 'select') { put(i.d, spaceOf(i.a)); put(i.d, spaceOf(i.b)); }
      else if (i.o === 'lea') put(i.d, spaceOf(i.m.base) ?? (i.m.index >= 0 && !i.m.scale ? spaceOf(i.m.index) : null));
      else if (i.o === 'bin' && i.w === 64 && (i.op === 'add' || i.op === 'sub')) put(i.d, spaceOf(i.a) ?? (i.op === 'add' ? spaceOf(i.b) : null));
      else if (i.o === 'addr') put(i.d, 'C');
      // What was stored on the stack comes back as what it was.
      if (i.o === 'store' && i.w === 64 && spaceOf(i.m.base) === 'S') { const at = fixed(i.m), sp = spaceOf(i.a), k = typeof i.a === 'number' ? K(i.a) : undefined; if (at !== null) { const old = mine.has(at) ? unit.slots.get(at) : null; if (!old) { mine.add(at); unit.slots.set(at, { sp, k, by: i }); if (sp) go = true; } else if (old.by === i) { old.sp ??= sp; if (old.k === undefined) old.k = k; } else if (old.k !== k) old.k = null; } }
      if (i.o === 'load' && i.w === 64 && spaceOf(i.m.base) === 'S') { const at = fixed(i.m), sp = at !== null ? unit.slots.get(at)?.sp : null; if (sp && sp !== 'M') put(i.d, sp); }
    }
  }
  }
  const M = v => typeof v === 'bigint' ? [16, Number(BigInt.asUintN(4, v))] : v === -1 ? [16, 0] : konst.has(v) ? [16, Number(BigInt.asUintN(4, konst.get(v)))] : mod[v];
  const meet = (a, b) => { if (!a) return b; if (!b) return a; let m = Math.min(a[0], b[0]); while (m > 1 && (a[1] - b[1]) % m) m /= 2; return [m, a[1] % m]; };
  const plus = (a, b) => { const m = Math.min(a[0], b[0]); return [m, (a[1] + b[1]) % m]; }, shl = (a, k) => k >= 4 ? [16, 0] : [Math.min(16, a[0] << k), (a[1] << k) % 16];
  for (let go = true, n = 0; go && n < 60; n++) {
    go = false; const now = Array.from({ length: g.nregs }, () => null); g.params.forEach(r => { now[r] = mod[r]; });
    for (const b of g.blocks) for (const i of b.insts) for (const d of defsOf(i)) {
      let v = [1, 0]; const x = q => M(q);
      if (i.o === 'mov') v = x(i.a); else if (i.o === 'select') v = meet(x(i.a), x(i.b));
      else if (i.o === 'zext' && i.w >= 32) v = x(i.a); else if (i.o === 'sext' && i.w >= 32) v = x(i.a);
      else if (i.o === 'lea') { const a = x(i.m.base), c = i.m.index < 0 ? [16, 0] : x(i.m.index); v = a && c ? plus(plus(a, shl(c, i.m.scale)), [16, ((i.m.disp % 16) + 16) % 16]) : null; }
      else if (i.o === 'bin') { const a = x(i.a), c = x(i.b); if (!a || !c) v = null; else if (i.op === 'add') v = plus(a, c); else if (i.op === 'shl' && typeof i.b === 'bigint') v = shl(a, Number(i.b)); else if (i.op === 'mul' && typeof i.b === 'bigint') { let m = 1, k = Number(i.b & 15n) || 16; while (!(k & 1) && m < 16) { k >>= 1; m *= 2; } v = [Math.min(16, a[0] * m), (a[1] * Number(i.b & 15n)) % Math.min(16, a[0] * m)]; } else if (i.op === 'sub') { const m = Math.min(a[0], c[0]); v = [m, ((a[1] - c[1]) % m + m) % m]; } }
      if (v) now[d] = now[d] ? meet(now[d], v) : v;
    }
    for (let r = 0; r < g.nregs; r++) if (String(now[r]) !== String(mod[r])) { mod[r] = now[r]; go = true; }
  }
  for (let r = 0; r < g.nregs; r++) mod[r] ??= [1, 0];

  // Expressions.
  const U = v => typeof v === 'bigint' ? lo32(v) : konst.has(v) ? lo32(konst.get(v)) : kind[v] === 'u' ? `r${v}` : kind[v] === 'f' ? `bitcast<u32>(r${v})` : `r${v}.x`;
  const F = v => typeof v === 'bigint' ? lit(v) : konst.has(v) ? lit(konst.get(v)) : kind[v] === 'f' ? `r${v}` : kind[v] === 'u' ? `bitcast<f32>(${U(v)})` : `bitcast<f32>(r${v}.x)`;
  const P = v => typeof v === 'bigint' ? `vec2u(${lo32(v)}, ${lo32(BigInt.asUintN(64, v) >> 32n)})` : konst.has(v) ? `vec2u(${lo32(konst.get(v))}, ${lo32(BigInt.asUintN(64, konst.get(v)) >> 32n)})` : kind[v] === 'p' ? `r${v}` : `vec2u(${U(v)}, 0u)`;
  const F2 = v => typeof v === 'bigint' ? `vec2f(${lit(v)}, ${lit(BigInt.asUintN(64, v) >> 32n)})` : `bitcast<vec2f>(${P(v)})`;
  const as = { u: U, f: F, p: P };
  const conv = (e, from, to) => from === to ? e : to === 'p' ? (from === 'q' ? `bitcast<vec2u>(${e})` : `vec2u(${from === 'f' ? `bitcast<u32>(${e})` : e}, 0u)`) : from === 'q' ? conv(`(${e}).x`, 'f', to) : from === 'p' ? conv(`(${e}).x`, 'u', to) : to === 'u' ? `bitcast<u32>(${e})` : `bitcast<f32>(${e})`;
  let body = [], indent = 1, cache = new Map(), tmp = 0; const hoisted = new Set();
  const line = s => body.push('  '.repeat(indent) + s);
  const put = (d, e, from) => {
    const t = conv(e, from, kind[d]);
    if (once(d) && useIn[d].size <= 1 && (useIn[d].size === 0 || useIn[d].has(defAt[d][0][0]))) line(`let r${d} = ${t};`); else { hoisted.add(d); line(`r${d} = ${t};`); }
    for (const [k, v] of cache) if (v.regs.includes(d)) cache.delete(k);
  };
  const S32 = v => typeof v === 'bigint' ? `i32(${BigInt.asIntN(32, v)})` : `bitcast<i32>(${U(v)})`;

  // Memory.
  const address = m => {
    let k = BigInt(m.disp); const terms = [], regs = []; let q = [16, 0];
    const add = (r, s) => { const c = r === -1 ? BigInt(area) : konst.get(r); if (c !== undefined) { k += c << BigInt(s); return; } terms.push(s ? `(${U(r)} << ${s}u)` : U(r)); regs.push(r); q = plus(q, shl(mod[r], s)); };
    add(m.base, 0); if (m.index >= 0) add(m.index, m.scale);
    const sp = spaceOf(m.base) ?? (m.index >= 0 ? spaceOf(m.index) : null) ?? 'M'; unit.uses.add(sp); return { k, terms, regs, q, sp };
  };
  const whole = a => { const e = [...a.terms, ...(a.k || !a.terms.length ? [lo32(a.k)] : [])]; return e.join(' + '); };
  // The word at an address plus `off` bytes.
  const word = (a, off = 0n) => {
    const k = a.k + off;
    if (a.sp !== 'M') { const e = [...a.terms, ...(k || !a.terms.length ? [lo32(k)] : [])].join(' + '); return a.terms.length ? `${a.sp}[(${e}) >> 2u]` : `${a.sp}[${BigInt.asUintN(32, k) >> 2n}u]`; }
    if (a.q[0] === 16) {
      const all = k + BigInt(a.q[1]), row = all >> 4n, c = 'xyzw'[Number((all & 15n) >> 2n)], key = a.terms.join('+') + '@' + row;
      if (!cache.has(key)) { const n = `m${tmp++}`; line(`let ${n} = M[${a.terms.length ? `((${a.terms.join(' + ')}) >> 4u) + ${lo32(row)}` : lo32(row)}];`); cache.set(key, { n, regs: a.regs }); }
      return `${cache.get(key).n}.${c}`;
    }
    const n = `a${tmp++}`; line(`let ${n} = ${[...a.terms, lo32(k)].join(' + ')};`); return `M[${n} >> 4u][(${n} >> 2u) & 3u]`;
  };
  const load = (w, d, m) => {
    const a = address(m);
    if (w === 32) return put(d, word(a), 'u');
    if (w === 64) { if (kind[d] !== 'p') return put(d, word(a), 'u'); const x = word(a), y = word(a, 4n); return put(d, `vec2u(${x}, ${y})`, 'p'); }
    const n = `b${tmp++}`; line(`let ${n} = ${whole(a)};`); unit.uses.add(a.sp);
    const e = a.sp === 'M' ? `M[${n} >> 4u][(${n} >> 2u) & 3u]` : `${a.sp}[${n} >> 2u]`; put(d, `(${e} >> ((${n} & 3u) * 8u)) & ${w === 8 ? 255 : 65535}u`, 'u');
  };
  const store = (w, m, v) => {
    const a = address(m); if (a.sp === 'M' || a.sp === 'C') { problem('a store to what can only be read', me); return; }
    if (w === 32) return line(`${word(a)} = ${U(v)};`);
    if (w === 64) { const t = `s${tmp++}`; line(`let ${t} = ${P(v)};`); line(`${word(a)} = ${t}.x;`); line(`${word(a, 4n)} = ${t}.y;`); return; }
    problem('a store of ' + w + ' bits', me);
  };

  const CMP = { eq: '==', ne: '!=', slt: '<', ult: '<', sgt: '>', ugt: '>', sle: '<=', ule: '<=', sge: '>=', uge: '>=', lt: '<', gt: '>', le: '<=', ge: '>=' };
  const cmp = t => {
    if (!t.int) { if (t.w !== 32) problem('a test of doubles', me); return `${F(t.a)} ${CMP[t.c]} ${F(t.b)}`; }
    if (t.w < 32) { const e = v => typeof v === 'bigint' ? (t.c[0] === 's' ? `i32(${BigInt.asIntN(t.w, v)})` : `${BigInt.asUintN(t.w, v)}u`) : t.c[0] === 's' ? `extractBits(${S32(v)}, 0u, ${t.w}u)` : `(${U(v)} & ${(1 << t.w) - 1}u)`; return `${e(t.a)} ${CMP[t.c]} ${e(t.b)}`; }
    return t.c[0] === 's' && t.c !== 'set' ? `${S32(t.a)} ${CMP[t.c]} ${S32(t.b)}` : `${U(t.a)} ${CMP[t.c]} ${U(t.b)}`;
  };
  const FB = { add: '+', sub: '-', mul: '*', div: '/' }, FU = { sqrt: 'sqrt', trunc: 'trunc', floor: 'floor', ceil: 'ceil', nearest: 'round' };
  const step = i => {
    switch (i.o) {
      case 'mov': if (konst.has(i.d)) return; return put(i.d, as[kind[i.d]](i.a), kind[i.d]);
      case 'lea': { if (konst.has(i.d)) return; const m = i.m, e = []; e.push(m.base === -1 ? `${area}u` : U(m.base)); if (m.index >= 0) e.push(m.scale ? `(${U(m.index)} << ${m.scale}u)` : U(m.index)); if (m.disp) e.push(lo32(BigInt(m.disp))); return put(i.d, e.join(' + '), 'u'); }
      case 'addr': { if (konst.has(i.d)) return; const y = g.symbols[i.at - 1]; return put(i.d, y && y.kind !== 'function' ? `${placeConst(y.kind, y.id)}u` : '0u', 'u'); }
      case 'bin': {
        if (konst.has(i.d)) return; const w64 = i.w === 64, d = i.d;
        if (kind[d] === 'p' && /^(and|or|xor)$/.test(i.op)) return put(d, `${P(i.a)} ${{ and: '&', or: '|', xor: '^' }[i.op]} ${P(i.b)}`, 'p');
        if (w64 && typeof i.b === 'bigint' && /^sh|sar/.test(i.op) && (i.b & 63n) >= 32n) { const k = (i.b & 63n) - 32n; return i.op === 'shl' ? (kind[d] === 'p' ? put(d, `vec2u(0u, ${U(i.a)} << ${k}u)`, 'p') : put(d, '0u', 'u')) : put(d, i.op === 'shr' ? `${P(i.a)}.y >> ${k}u` : `bitcast<u32>(bitcast<i32>(${P(i.a)}.y) >> ${k}u)`, 'u'); }
        const b = { add: '+', sub: '-', mul: '*', and: '&', or: '|', xor: '^' }[i.op]; if (b) return put(d, `${U(i.a)} ${b} ${U(i.b)}`, 'u');
        const by = typeof i.b === 'bigint' ? `${i.b & 31n}u` : `(${U(i.b)} & 31u)`;
        if (i.op === 'shl' || i.op === 'shr') return put(d, `${U(i.a)} ${i.op === 'shl' ? '<<' : '>>'} ${by}`, 'u'); if (i.op === 'sar') return put(d, `bitcast<u32>(${S32(i.a)} >> ${by})`, 'u');
        if (i.op === 'rol' && !w64) return put(d, `(${U(i.a)} << ${by}) | (${U(i.a)} >> ((32u - ${by}) & 31u))`, 'u');
        if (i.op === 'mulhs' && !w64) { unit.uses.add('mulhi'); const [a, b] = [U(i.a), U(i.b)]; return put(d, `mulhi(${a}, ${b}) - select(0u, ${b}, ${S32(i.a)} < 0i) - select(0u, ${a}, ${S32(i.b)} < 0i)`, 'u'); }
        // One factor is a size, which fits in 32 bits, and the other a constant.
        if (i.op === 'mulhu' && w64 && (K(i.a) !== undefined || K(i.b) !== undefined)) { const [v, c] = K(i.a) !== undefined ? [i.b, K(i.a)] : [i.a, K(i.b)], q = BigInt.asUintN(64, c); unit.uses.add('mulhi'); return put(d, `mulhi64(${U(v)}, ${lo32(q)}, ${lo32(q >> 32n)})`, 'u'); }
        if (i.op === 'mulhu' && !w64) { unit.uses.add('mulhi'); return put(d, `mulhi(${U(i.a)}, ${U(i.b)})`, 'u'); }
        problem('bin ' + i.op + ' ' + i.w, me); return put(d, '0u', 'u');
      }
      case 'div': { const s = i.op[3] === 's', o = i.op.startsWith('div') ? '/' : '%'; return put(i.d, s ? `bitcast<u32>(${S32(i.a)} ${o} ${S32(i.b)})` : `${U(i.a)} ${o} ${U(i.b)}`, 'u'); }
      case 'un': { const o = { not: x => `~${x}`, clz: x => `countLeadingZeros(${x})`, ctz: x => `countTrailingZeros(${x})`, popcnt: x => `countOneBits(${x})` }[i.op]; if (!o || i.w === 64 && i.op !== 'not') problem('un ' + i.op + i.w, me); return put(i.d, o ? o(U(i.a)) : '0u', 'u'); }
      case 'zext': return i.w >= 32 ? put(i.d, U(i.a), 'u') : put(i.d, `${U(i.a)} & ${(1 << i.w) - 1}u`, 'u');
      case 'sext': return i.w >= 32 ? put(i.d, U(i.a), 'u') : put(i.d, `bitcast<u32>(extractBits(${S32(i.a)}, 0u, ${i.w}u))`, 'u');
      case 'set': return put(i.d, `select(0u, 1u, ${cmp(i.test)})`, 'u');
      case 'select': { const k = kind[i.d]; return put(i.d, `select(${as[k](i.b)}, ${as[k](i.a)}, ${cmp(i.test)})`, k); }
      case 'load': return load(i.w, i.d, i.m);
      case 'store': return store(i.w, i.m, i.a);
      case 'copy': { if (i.len % 4) problem('a copy of ' + i.len + ' bytes', me); const a = address(i.m), b = address(i.m2), n = i.len / 4, t = []; for (let k = 0; k < n; k++) { const s = `c${tmp++}`; line(`let ${s} = ${word(b, BigInt(k * 4))};`); t.push(s); } t.forEach((s, k) => line(`${word(a, BigInt(k * 4))} = ${s};`)); return; }
      case 'fbin': { if (i.w !== 32) problem('doubles', me); const o = FB[i.op]; return put(i.d, o ? `${F(i.a)} ${o} ${F(i.b)}` : `${FU[i.op]}(${F(i.b)})`, 'f'); }
      case 'fneg': return put(i.d, `-${F(i.a)}`, 'f');
      // An index that was a u32 is never negative; one that was signed was extended.
      case 'itof': { const signed = i.s === 32 || typeof i.a === 'number' && defAt[i.a].some(([, q]) => q.o === 'sext'); return put(i.d, signed ? `f32(${S32(i.a)})` : `f32(${U(i.a)})`, 'f'); }
      case 'ftoi': return put(i.d, i.s === 32 ? `bitcast<u32>(i32(${F(i.a)}))` : `ftou(${F(i.a)})`, 'u');
      case 'three': if (i.op === 'fma' && i.x === 32) return put(i.d, `${F(i.a)} * ${F(i.b)} + ${F(i.c)}`, 'f'); problem('three ' + i.op, me); return put(i.d, '0u', 'u');
      case 'lanes': return lanes(i);
      case 'call': return call(i);
    }
    problem(i.o, me); for (const d of defsOf(i)) put(d, ZERO.u, 'u');
  };
  const lanes = i => {
    const [k, x] = laneOp(i), d = i.d, L = n => { const v = n < 2 ? i.a : i.b; return n & 1 ? `${P(v)}.y` : U(v); };
    if (k === 'float') { const two = kind[d] === 'p', V = two ? F2 : F, o = FB[x]; return put(d, o ? `${V(i.a)} ${o} ${V(i.b)}` : `${FU[x]}(${V(i.b)})`, two ? 'q' : 'f'); }
    if (k === 'fmin' || k === 'fmax') { const two = kind[d] === 'p', V = two ? F2 : F; return put(d, `${k.slice(1)}(${V(i.a)}, ${V(i.b)})`, two ? 'q' : 'f'); }
    if (k === 'lowest') { const o = FB[x], e = o ? `${F(i.a)} ${o} ${F(i.b)}` : `${FU[x]}(${F(i.b)})`; return kind[d] === 'p' ? put(d, `vec2u(bitcast<u32>(${e}), ${P(i.a)}.y)`, 'p') : put(d, e, 'f'); }
    if (k === 'pick') { const [a, b] = x.split('_').map(Number); return kind[d] === 'p' ? put(d, `vec2u(${L(a)}, ${L(b)})`, 'p') : put(d, L(a), 'u'); }
    if (x === 'ziplow') return kind[d] === 'p' ? put(d, `vec2u(${U(i.a)}, ${U(i.b)})`, 'p') : put(d, U(i.a), 'u');
    if (x === 'ziphigh') return kind[d] === 'p' ? put(d, `vec2u(${P(i.a)}.y, ${P(i.b)}.y)`, 'p') : put(d, `${P(i.a)}.y`, 'u');
    if (k === 'each') { const o = { and: '&', or: '|', xor: '^', add: '+', sub: '-', mul: '*' }[x]; if (o && (i.w === 32 || /and|or/.test(x))) return kind[d] === 'p' ? put(d, `${P(i.a)} ${o} ${P(i.b)}`, 'p') : put(d, `${U(i.a)} ${o} ${U(i.b)}`, 'u'); }
    if (x === 'andnot') return kind[d] === 'p' ? put(d, `~${P(i.a)} & ${P(i.b)}`, 'p') : put(d, `~${U(i.a)} & ${U(i.b)}`, 'u');
    if (k === 'floattest') return kind[d] === 'p' ? put(d, `select(vec2u(), vec2u(4294967295u), ${F2(i.a)} ${CMP[x]} ${F2(i.b)})`, 'p') : put(d, `select(0u, 4294967295u, ${F(i.a)} ${CMP[x]} ${F(i.b)})`, 'u');
    if (k === 'test' && i.w === 64) { const [a, b] = [i.a, i.b].map(v => { const n = `w${tmp++}`; line(`let ${n} = ${P(v)};`); return n; }), t = x === 'eq' ? `all(${a} == ${b})` : `bitcast<i32>(${a}.y) > bitcast<i32>(${b}.y) || (${a}.y == ${b}.y && ${a}.x > ${b}.x)`; return kind[d] === 'p' ? put(d, `select(vec2u(), vec2u(4294967295u), ${t})`, 'p') : put(d, `select(0u, 4294967295u, ${t})`, 'u'); }
    if (k === 'test' || k === 'choose') { const s = x[0] === 's', c = v => s ? `bitcast<vec2i>(${P(v)})` : P(v), t = `${c(i.a)} ${CMP[x]} ${c(i.b)}`; return put(d, k === 'test' ? `select(vec2u(), vec2u(4294967295u), ${t})` : `select(${P(i.b)}, ${P(i.a)}, ${t})`, 'p'); }
    if (x === 'inttofloat') return put(d, `vec2f(bitcast<vec2i>(${P(i.b)}))`, 'q'); if (x === 'floattoint') return put(d, `bitcast<vec2u>(vec2i(${F2(i.b)}))`, 'p');
    if (i.w === 64 && /^sh[lr]$/.test(x) && i.b === 32n) return x === 'shr' ? put(d, `${P(i.a)}.y`, 'u') : kind[d] === 'p' ? put(d, `vec2u(0u, ${U(i.a)})`, 'p') : put(d, '0u', 'u');
    if (/^(shl|shr|sar)$/.test(x) && i.w === 32 && typeof i.b === 'bigint') return put(d, x === 'sar' ? `bitcast<vec2u>(bitcast<vec2i>(${P(i.a)}) >> vec2u(${i.b}u))` : `${P(i.a)} ${x === 'shl' ? '<<' : '>>'} vec2u(${i.b}u)`, 'p');
    if (k === 'shiftand') { const [left, c] = x.split('_').map(Number); return put(d, `(${P(i.a)} ${left ? '<<' : '>>'} vec2u(${c}u)) & ${P(i.b)}`, 'p'); }
    problem('lanes ' + i.op + ' ' + x, me); put(d, ZERO.p, 'p');
  };
  const call = i => {
    const c = g.callees[i.callee];
    if (c.kind !== 'function') { if (c.kind === 'opaque') { i.res.forEach((r, k) => put(r, as[kind[r]](i.args[k]), kind[r])); return; } if (c.kind !== 'rt_panic') problem('call of ' + c.kind, me); return; }
    if (isTrap(c.id)) { if (!PANIC.test(names.get(c.id) ?? '')) problem('no code for ' + (names.get(c.id) ?? c.id), me); return; }
    const k = intrinsic(c.id);
    if (k) { const e = k[2](...i.args.map((v, q) => as[k[0][q]](v))); unit.uses.add(names.get(c.id).replace(/^.*::/, '')); if (k[1]) { if (i.res.length) put(i.res[0], e, k[1]); } else line(e); return; }
    const callee = funcs.get(c.id), n = needOf(c.id), sp = i.args.map((v, q) => { const s = spaceOf(v); if (!s) return ''; if (s === 'S') { const a = K(v); if (a !== undefined) for (const [o, q] of unit.slots) if (o >= Number(a) && o < Number(a) + 512 && o < next && q.sp && q.sp !== 'M') return `S=${a}`; return 'S'; } return K(v) === 0n ? s + '0' : s; }), made = unit.fn(c.id, sp);
    const kinds = callee.params.map(r => n[r] ? 'p' : made.kinds?.[r] ?? 'u');
    const e = `${made.name}(${i.args.map((v, q) => as[made.params[q]](v)).join(', ')})`;
    if (!made.rets.length) { line(e + ';'); return; }
    if (made.rets.length === 1) { put(i.res[0], e, made.rets[0]); return; }
    const t = `t${tmp++}`; line(`let ${t} = ${e};`); i.res.forEach((r, q) => put(r, `${t}.v${q}`, made.rets[q]));
  };

  // The kinds of the parameters and results are fixed before the body, which may call no other copy of itself.
  info.params = g.params.map(r => kind[r]);
  const nr = g.callees[0]?.nr ?? 0; for (let q = 0; q < nr; q++) { let t = null; for (const b of g.blocks) if (b.term.k === 'return') { const v = b.term.values[q], k = typeof v === 'number' ? kind[v] : null; if (k) t = t === null || t === k ? k : t === 'p' || k === 'p' ? 'p' : 'u'; } info.rets.push(t ?? 'u'); }

  // Control flow, after Ramsey's "Beyond Relooper". WGSL has no labels: a jump out of several loops at once
  // sets `go` and leaves them one by one.
  const succ = g.blocks.map(b => { const t = b.term; return t.k === 'jump' ? [t.to] : t.k === 'branch' ? [t.yes, t.no] : t.k === 'switch' ? [...t.cases.map(c => c[1]), ...(t.other >= 0 ? [t.other] : [])] : []; });
  const post = [], state = new Uint8Array(nb); { const st = [[0, 0]]; state[0] = 1; while (st.length) { const top = st[st.length - 1]; if (top[1] < succ[top[0]].length) { const s = succ[top[0]][top[1]++]; if (!state[s]) { state[s] = 1; st.push([s, 0]); } } else { post.push(top[0]); st.pop(); } } }
  const rpo = post.reverse(), num = new Int32Array(nb).fill(-1); rpo.forEach((b, i) => num[b] = i);
  const pred = Array.from({ length: nb }, () => []); for (const b of rpo) for (const s of succ[b]) pred[s].push(b);
  const idom = new Int32Array(nb).fill(-1); idom[0] = 0;
  for (let go = true; go;) { go = false; for (const b of rpo) { if (b === 0) continue; let n = -1; for (const q of pred[b]) if (idom[q] >= 0) { if (n < 0) n = q; else { let a = q, c = n; while (a !== c) { while (num[a] > num[c]) a = idom[a]; while (num[c] > num[a]) c = idom[c]; } n = a; } } if (idom[b] !== n) { idom[b] = n; go = true; } } }
  const header = new Uint8Array(nb), merge = new Uint8Array(nb), kids = Array.from({ length: nb }, () => []);
  for (const b of rpo) { if (b) kids[idom[b]].push(b); let fwd = 0; for (const q of pred[b]) if (num[q] >= num[b]) { header[b] = 1; let a = q; while (num[a] > num[b]) a = idom[a]; if (a !== b) problem('irreducible flow', me); } else fwd++; if (fwd > 1) merge[b] = 1; }
  for (const b of rpo) if (g.blocks[b].term.k === 'switch') for (const s of succ[b]) merge[s] = 1;

  const wrap = new Set(); let dirty, usesGo;
  const giveBack = values => { if (!info.rets.length) return line('return;'); const e = info.rets.map((k, q) => values[q] === undefined ? ZERO[k] : as[k](values[q])); line(info.rets.length === 1 ? `return ${e[0]};` : `return R_${info.name}(${e.join(', ')});`); };
  const flow = () => {
    const ctx = []; // Innermost last: { loop, exit, pending }. `exit` is the block that follows.
    const jump = (to, follow) => {
      if (to === follow) return;
      for (let k = ctx.length - 1; k >= 0; k--) {
        const c = ctx[k], how = c.loop === to ? 'continue;' : c.exit === to ? 'break;' : null; if (!how) continue;
        if (k === ctx.length - 1) return line(how);
        usesGo = true; line(`go = ${to + 1}u;`); for (let j = ctx.length - 1; j > k; j--) ctx[j].pending.add(to); return line('break;');
      }
      wrap.add(to); dirty = true;
    };
    const after = (c, follow) => { for (const to of c.pending) { line(`if (go == ${to + 1}u) {`); indent++; line('go = 0u;'); const top = ctx[ctx.length - 1]; if (top && (top.loop === to || top.exit === to)) line(top.loop === to ? 'continue;' : 'break;'); else { usesGo = true; line(`go = ${to + 1}u;`); line('break;'); } indent--; line('}'); } };
    const node = (b, ys, follow) => {
      if (ys.length) {
        const y = ys[ys.length - 1];
        if (wrap.has(y)) { const c = { exit: y, pending: new Set() }; line('loop {'); indent++; ctx.push(c); node(b, ys.slice(0, -1), y); if (!/^\s*(break|continue|return\b.*);$/.test(body[body.length - 1])) line('break;'); ctx.pop(); indent--; line('}'); after(c); }
        else node(b, ys.slice(0, -1), y);
        cache.clear(); tree(y, follow); return;
      }
      cache.clear(); const bl = g.blocks[b]; bl.insts.forEach(step); const t = bl.term, go = to => { if (num[to] <= num[b] || merge[to]) jump(to, follow); else tree(to, follow); };
      if (t.k === 'jump') go(t.to);
      else if (t.k === 'branch') {
        const mark = body.length, test = cmp(t.test); line(`if (${test}) {`); indent++; const at = body.length; go(t.yes); const empty = body.length === at; indent--;
        const had = body.length; line('} else {'); indent++; const at2 = body.length; go(t.no); indent--;
        if (body.length === at2) { body.length = had; if (empty) body.length = mark; else line('}'); }
        else if (empty) { body.splice(mark, had - mark + 1, '  '.repeat(indent) + `if (!(${test})) {`); line('}'); } else line('}');
      } else if (t.k === 'switch') {
        line(`switch (${U(t.on)}) {`); const c = { exit: null, pending: new Set() }; indent++;
        // `break` inside a switch would only leave the switch, so every way out goes through `go`.
        const arm = to => { if (to < 0) return; if (to === follow) return; usesGo = true; line(`go = ${to + 1}u;`); c.pending.add(to); };
        for (const [k, to] of t.cases) { line(`case ${lo32(k)}: {`); indent++; arm(to); indent--; line('}'); } line('default: {'); indent++; arm(t.other); indent--; line('}'); indent--; line('}');
        for (const to of c.pending) { line(`if (go == ${to + 1}u) {`); indent++; line('go = 0u;'); if (num[to] <= num[b] || merge[to]) jump(to, null); else tree(to, null); indent--; line('}'); }
      } else if (t.k === 'return') giveBack(t.values); else giveBack([]);
    };
    const tree = (b, follow) => {
      const ys = kids[b].filter(k => merge[k]).sort((x, y) => num[x] - num[y]);
      if (header[b]) { const c = { loop: b, exit: follow, pending: new Set() }; line('loop {'); indent++; ctx.push(c); node(b, ys, b); ctx.pop(); indent--; line('}'); after(c, follow); } else node(b, ys, follow);
    };
    tree(0, null);
  };
  for (let n = 0; n < 40; n++) { body = []; indent = 1; tmp = 0; dirty = false; usesGo = false; hoisted.clear(); cache.clear(); flow(); if (!dirty) break; if (n === 39) problem('flow did not settle', me); }

  const head = []; if (info.rets.length > 1) unit.text.push(`struct R_${info.name} { ${info.rets.map((k, q) => `v${q}: ${TY[k]}`).join(', ')} }`);
  head.push(`fn ${info.name}(${g.params.map((r, q) => `p${q}: ${TY[kind[r]]}`).join(', ')})${info.rets.length ? ` -> ${info.rets.length === 1 ? TY[info.rets[0]] : 'R_' + info.name}` : ''} {`);
  g.params.forEach((r, q) => { if (!konst.has(r)) head.push(`  var r${r} = p${q};`); });
  if (usesGo) head.push('  var go = 0u;');
  for (const r of [...hoisted].sort((a, b) => a - b)) if (!isParam.has(r)) head.push(`  var r${r}: ${TY[kind[r]]};`);
  if (info.rets.length && !/^\s*return/.test(body[body.length - 1])) giveBack([]);
  unit.text.push([...head, ...body, '}'].join('\n'));
}

const out = {}; let total = 0;
for (const [id, n] of roots.sort((a, b) => a[1] < b[1] ? -1 : 1)) {
  const name = n.replace(/^.*::api_/, ''), unit = new Unit(name, id); constAt.clear(); constWords = [];
  const main = unit.fn(id, ['M0', ...('ks'.includes(name[0]) ? ['P0'] : [])]), extra = [];
  if (unit.uses.has('S')) extra.push(`var<private> S: array<u32, ${unit.stack / 4}>;`);
  if (constWords.length) extra.push(`var<private> C: array<u32, ${constWords.length}> = array<u32, ${constWords.length}>(${constWords.map(v => v + 'u').join(', ')});`);
  if (unit.uses.has('gpu_push') || unit.uses.has('gpu_pop')) extra.push('var<private> T: array<u32, 64>;');
  if (unit.uses.has('gpu_out')) extra.push('var<private> O: array<f32, 24>;');
  if (unit.uses.has('mulhi')) extra.push('fn mulhi(a: u32, b: u32) -> u32 { let x = a & 65535u; let y = a >> 16u; let z = b & 65535u; let w = b >> 16u; let m = y * z + ((x * z) >> 16u); let n = x * w + (m & 65535u); return y * w + (m >> 16u) + (n >> 16u); }\nfn mulhi64(a: u32, lo: u32, hi: u32) -> u32 { let x = mulhi(a, lo); let y = a * hi; return mulhi(a, hi) + select(0u, 1u, y + x < y); }');
  extra.push('fn ftou(x: f32) -> u32 { return select(u32(x), bitcast<u32>(i32(x)), x < 0.0); }');
  out[name] = { entry: main.name, params: main.params, rets: main.rets, stack: unit.stack, code: [...extra, ...unit.text].join('\n') }; total += out[name].code.length;
}
fs.writeFileSync(output, JSON.stringify(out));
console.log(`${roots.length} kernels, ${total} characters: ` + Object.entries(out).map(([k, v]) => `${k} ${(v.code.length / 1024).toFixed(0)}k${v.stack ? ' stack ' + v.stack : ''}`).join(', '));
for (const [q, w] of problems) console.log('  note: ' + q + '  <- ' + [...w].slice(0, 4).join(', '));
