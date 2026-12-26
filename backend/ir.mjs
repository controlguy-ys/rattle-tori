// Reads the IR that the patched Rattle compiler prints.
import fs from 'node:fs';
export const isReg = t => t.charCodeAt(0) === 114;            // 'r12'
export const opnd = t => isReg(t) ? +t.slice(1) : BigInt(t);  // a number is a register, a BigInt an immediate
const parseTest = (t, i) => ({ int: t[i] === 'int', c: t[i + 1], w: +t[i + 2], a: opnd(t[i + 3]), b: opnd(t[i + 4]) });
const parseAddr = (t, i) => ({ base: t[i] === 'area' ? -1 : +t[i].slice(1), index: t[i + 1] === '-' ? -1 : +t[i + 1].slice(1), scale: +t[i + 2], disp: +t[i + 3] });
export function read(file) {
  const lines = fs.readFileSync(file, 'latin1').split('\n'), funcs = new Map(), defs = new Map(), names = new Map();
  let f = null, b = null;
  for (const line of lines) {
    if (!line) continue;
    const t = line.split(' ');
    switch (t[0]) {
      case 'fn': f = { id: t[1], area: +t[2], nregs: +t[3], callees: [], symbols: [], params: [], blocks: [] }; b = null; break;
      case 'callee': f.callees.push({ kind: t[1], id: t[2], np: +t[3], nr: +t[4] }); break;
      case 'symbol': f.symbols.push({ kind: t[1], id: t[2] }); break;
      case 'params': f.params = t.slice(1).map(opnd); break;
      case 'block': b = { insts: [], term: null }; f.blocks.push(b); break;
      case 'end': funcs.set(f.id, f); break;             // a later try replaces an earlier one
      case 'def': {
        const d = { kind: t[1], id: t[2], name: t[3], type: t[4] };
        if (d.type === 'constant' || d.type === 'variable') {
          d.size = +t[5]; d.align = +t[6]; d.bytes = Buffer.from(t[7].slice(1), 'hex'); d.ptrs = [];
          for (let i = 8; i < t.length; i += 4) d.ptrs.push({ off: +t[i], kind: t[i + 1], id: t[i + 2], add: Number(BigInt.asIntN(64, BigInt(t[i + 3]))) });
        } else if (d.type !== 'code') { d.size = +t[5]; d.align = +t[6]; }
        defs.set(d.kind + d.id, d);
        if (d.kind === 'function') names.set(d.id, d.name);
        break;
      }
      case 'jump': b.term = { k: 'jump', to: +t[1] }; break;
      case 'branch': b.term = { k: 'branch', yes: +t[1], no: +t[2], test: parseTest(t, 3) }; break;
      case 'switch': {
        const cases = []; for (let i = 0; i < +t[3]; i++) cases.push([BigInt(t[4 + 2 * i]), +t[5 + 2 * i]]);
        b.term = { k: 'switch', on: opnd(t[1]), other: +t[2], cases }; break;
      }
      case 'return': b.term = { k: 'return', values: t.slice(2).map(opnd) }; break;
      case 'stuck': b.term = { k: 'stuck' }; break;
      default: b.insts.push(parseInst(t, line));
    }
  }
  return { funcs, defs, names };
}
function parseInst(t, line) {
  const o = t[0];
  switch (o) {
    case 'mov': return { o, d: opnd(t[1]), a: opnd(t[2]) };
    case 'bin': case 'div': case 'fbin': case 'lanes': return { o, op: t[1], w: +t[2], d: opnd(t[3]), a: opnd(t[4]), b: opnd(t[5]) };
    case 'un': return { o, op: t[1], w: +t[2], d: opnd(t[3]), a: opnd(t[4]) };
    case 'zext': case 'fneg': case 'ftof': return { o, w: +t[1], d: opnd(t[2]), a: opnd(t[3]) };
    case 'sext': case 'itof': case 'ftoi': return { o, w: +t[1], s: +t[2], d: opnd(t[3]), a: opnd(t[4]) };
    case 'set': return { o, d: opnd(t[1]), test: parseTest(t, 2) };
    case 'select': return { o, d: opnd(t[1]), a: opnd(t[2]), b: opnd(t[3]), test: parseTest(t, 4) };
    case 'lea': return { o, d: opnd(t[1]), m: parseAddr(t, 2) };
    case 'load': return { o, w: +t[1], d: opnd(t[2]), m: parseAddr(t, 3) };
    case 'store': return { o, w: +t[1], m: parseAddr(t, 2), a: opnd(t[6]) };
    case 'copy': return { o, len: +t[1], m: parseAddr(t, 2), m2: parseAddr(t, 6) };
    case 'call': { const n = +t[2]; return { o, callee: +t[1], args: t.slice(3, 3 + n).map(opnd), res: t.slice(4 + n).map(opnd) }; }
    case 'addr': return { o, at: +t[1], d: opnd(t[2]) };
    case 'bulk': return { o, a: opnd(t[2]), b: opnd(t[3]), c: opnd(t[4]) };
    case 'three': return { o, op: t[1], x: +t[2], d: opnd(t[3]), a: opnd(t[4]), b: opnd(t[5]), c: opnd(t[6]) };
    default: throw new Error('instruction ' + line);
  }
}
