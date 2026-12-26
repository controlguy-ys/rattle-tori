#!/bin/bash
# clumsy.sh [LAST SEED] [FIRST SEED] : plays every chapter well and badly, and lists the set pieces where a slip costs the most
cd "$(dirname "$0")/.."; T=out/clumsy; mkdir -p $T; rm -f $T/*; export T
run() { timeout 900 node tools/bot.mjs $1 --fast --spent ${2:+--clumsy=$2} > $T/$1_${2:-0}.txt 2>&1; }; export -f run
ALL="$(seq 1 19) $(seq 22 32) $(seq 33 36) 43 37 38 39 44 40 41 42"
for c in $ALL; do echo "$c"; for s in $(seq ${2:-1} ${1:-2}); do echo "$c $s"; done; done | xargs -P 12 -L1 bash -c 'run $0 $1'
node - <<'J'
const fs = require('fs'), by = {}; for (const f of fs.readdirSync('out/clumsy')) { const [c, s] = f.slice(0, -4).split('_'), x = fs.readFileSync('out/clumsy/' + f, 'utf8'), m = x.match(/SPENT (.*)/), stuck = x.match(/STUCK.*/); (by[c] ??= {})[s] = { ...(m ? JSON.parse(m[1]) : { spent: {}, caught: {}, down: {} }), stuck: stuck?.[0] ?? (m ? '' : 'no end') }; }
const rows = []; for (const [c, r] of Object.entries(by)) { for (const s in r) if (r[s].stuck) console.log(`chapter ${c} seed ${s}: ${r[s].stuck.slice(0, 230)}`);
  for (const sp of Object.keys(r[0]?.spent ?? {})) for (const s in r) if (s !== '0') { const extra = (r[s].spent[sp] ?? 0) - r[0].spent[sp]; rows.push([extra, c, sp, s, r[0].spent[sp], r[s].spent[sp], r[s].down[sp] ?? 0, r[s].caught[sp] ?? 0, r[0].down[sp] ?? 0]); } }
console.log('extra s  ch  sp seed  well  badly  knocked-out caught (well: knocked-out)'); for (const x of rows.sort((a, b) => b[0] - a[0]).slice(0, 32)) console.log(x[0].toFixed(0).padStart(6), x.slice(1).join('\t'));
J
