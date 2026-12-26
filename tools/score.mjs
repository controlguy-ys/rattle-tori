// score.mjs : every event of every theme has numbers, sounds within its section, and is played by somebody
import fs from 'node:fs'; const M = await import('../web/v18/audio.js'), src = fs.readFileSync('web/v18/audio.js', 'utf8'); let bad = 0;
for (const id of Object.keys(M.THEMES).map(Number)) { const S = M.score(id), E = S.ev.filter(e => e.some((v, i) => i !== 1 && !Number.isFinite(v)) || e[0] < 0 || e[0] >= S.len + 1e-6 || e[3] <= 0), who = [...new Set(S.ev.map(e => e[1]))].filter(k => !new RegExp(`[ {]${k}: `).test(src)); if (E.length || who.length) { bad++; console.log('theme', id, 'bad events', E.length, E[0]?.join(' ') ?? '', 'nobody plays', who.join(' ')); } }
console.log(bad ? 'BAD ' + bad : 'scores fine'); process.exit(bad ? 1 : 0);
