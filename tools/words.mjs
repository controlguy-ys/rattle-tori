// words.mjs [--write] : takes the English that stands beside Korean lines in src/*.rs into text/en.json, and lists what is still missing
import fs from 'node:fs';
const en = JSON.parse(fs.readFileSync('text/en.json', 'utf8')), un = s => s.replace(/\\u\{([0-9a-f]+)\}/g, (_, h) => String.fromCodePoint(parseInt(h, 16))).replace(/\\"/g, '"').replace(/\\n/g, '\n').replace(/\\\\/g, '\\');
let added = 0, changed = 0; const missing = new Map(), used = new Set();
for (const f of fs.readdirSync('src').filter(f => f.endsWith('.rs'))) for (const m of fs.readFileSync('src/' + f, 'utf8').matchAll(/"((?:[^"\\]|\\.)*)"(?:\s*\/\*= ([\s\S]*?) \*\/)?/g)) {
  const ko = un(m[1]); if (!/[가-힣]/.test(ko)) continue; used.add(ko);
  if (m[2]) { if (!(ko in en)) added++; else if (en[ko] !== m[2]) changed++; en[ko] = m[2]; } else if (!(ko in en)) missing.set(ko, f);
}
console.log(`${added} new, ${changed} changed, ${Object.keys(en).length} in all, ${missing.size} without English, ${Object.keys(en).filter(k => !used.has(k)).length} no longer used`); for (const [k, f] of missing) console.log(f, JSON.stringify(k));
if (process.argv.includes('--write')) { const s = JSON.stringify(en, null, 1); fs.writeFileSync('text/en.json', s); fs.writeFileSync('web/v18/en.json', JSON.stringify(en)); }
