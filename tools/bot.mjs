// bot.mjs CHAPTER [LAST] [--fast] [--clumsy=SEED] : plays by the game's own hints, reading lines at a person's pace; clumsy steers askew and slips every few seconds
import { load } from './host.mjs'; import fs from 'node:fs';
const args = process.argv.slice(2), first = +args[0], last = /^[0-9]+$/.test(args[1] ?? '') ? +args[1] : first, fast = args.includes('--fast'), shot = args.find(a => a.startsWith('--shots='))?.slice(8);
const h = await load(); const png = shot ? (await import('./png.mjs')).png : null;
h.start(first, 0, shot ? 26 : 0, 12345, !!shot);
const frames = [], sheet = () => { if (!shot) return; const C = 4, R = Math.ceil(frames.length / C), o = new Uint8Array(C * 480 * R * 270 * 4); frames.forEach((f, k) => { for (let y = 0; y < 270; y++) o.set(f.subarray(y * 1920, y * 1920 + 1920), ((k / C | 0) * 270 + y) * C * 1920 + (k % C) * 1920); }); png(`out/sheet${first}.png`, C * 480, R * 270, o); };
const snaps = +(args.find(a => a.startsWith('--snaps='))?.slice(8) ?? 0); if (snaps) fs.mkdirSync((process.env.SNAP ?? 'out/snap'), { recursive: true });
// Silent reading: 260 English words a minute (Brysbaert 2019, fiction), 800 Korean characters a minute, which is about 200 words, and 0.9 s to notice and press.
const EN = args.includes('--en') ? JSON.parse(fs.readFileSync('text/en.json', 'utf8')) : null;
// The order in which the chapters are told.
// --crowd : the most sprites at once, and when
const crowd = args.includes('--crowd') ? { n: 0 } : null; if (crowd) process.on('exit', () => console.log('CROWD', JSON.stringify(crowd)));
const after = args.find(a => a.startsWith('--after='))?.slice(8).split(',');
const TOLD = [...Array(20).keys(), 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 43, 37, 38, 39, 44, 40, 41, 42, 20, 21];
const DT = 1 / 60, SAFE = [1, -1, 0, 1, 0, -1, 1, -1, 0, -1, 1, 0, 1, 0, -1, 0, 1, -1]; let t = 0, stuck = 0, wait = 0, lastPc = -1, pcT = 0, ch = first, chT = 0, side = 1, sideT = 0, jumpHold = 0, px = 0, pz = 0, lastUse = 0, lastPulse = 0, chosen = 0, lines = 0, log = [], line = '', fails = 0, gd = 0;
const seedOf = args.find(a => a.startsWith('--clumsy='))?.slice(9); let rs = (+(seedOf ?? 0) + 1) * 2654435761 >>> 0; const rnd = () => (rs = (Math.imul(rs, 1664525) + 1013904223) >>> 0) / 4294967296;
let slip = 0, slipKind = 0, slipIn = 4; const spent = {}, caught = {}, down0 = {};
const askew = (mx, mz, held, down) => {
  if ((slipIn -= DT) <= 0) { slip = 0.5 + rnd() * 0.7; slipKind = rnd() * 4 | 0; slipIn = slip + 3 + rnd() * 8; }
  const a = 0.35 * Math.sin(t * 1.3) + ((slip -= DT) > 0 && slipKind === 1 ? 1.9 : 0); [mx, mz] = [mx * Math.cos(a) + mz * Math.sin(a), mz * Math.cos(a) - mx * Math.sin(a)];
  // Lets go of everything, veers off, jumps for no reason, or presses nothing but the stick.
  if (slip > 0 && slipKind === 0) return [0, 0, 0, down & 112]; if (slip > 0 && slipKind === 2) return [mx, mz, held | 1, down | (slip + DT > 0.45 && slip <= 0.45 ? 1 : 0)]; if (slip > 0 && slipKind === 3) return [mx, mz, 0, down & 112];
  return [mx, mz, held, down]; };
let talkT = 0, talkN = 0, lineSeen = '', lineT = 0; let look = 0; const step = (mx, mz, held, down) => { if (seedOf !== undefined) [mx, mz, held, down] = askew(mx, mz, held, down); h.call('step', 16667, mx * 1000, mz * 1000, held, down, look, 0); look = 0; h.turn(!!shot); if (crowd) { const n = h.call('stats', 99); if (n > crowd.n) { crowd.n = n; crowd.t = +t.toFixed(1); crowd.sp = h.hud()[28]; } } };
const sight = args.includes('--sight') ? { n: 0, near: 0, hid: 0, run: 0, long: [] } : null; let still = { t: 0 }; const rests = []; let toast = '', lastSp = 0; const leap = args.find(a => a.startsWith('--leap='))?.slice(7); let backT = 0, leapGoal = '', leapT = 0, low = 1e9, told = false; let pulses = 0, wrong = args.includes('--wrong') ? 1 : 0;
step(0, 0, 0, 0);
for (; t < 3600; t += DT) {
  const u = h.hud(), tip = u[49], swim = u[52], pc = u[24], locked = u[23], sp = u[28], P = [u[32], u[33], u[34]], H = [u[35], u[36], u[37]];
  if (sight && locked) { const see = h.call('sight') / 10000; if (see > 0.05 && see < 1.3) { sight.in = (sight.in ?? 0) + 1; if (t - (sight.at ?? -9) > 1) (sight.through ??= []).push(+t.toFixed(1)); sight.at = t; } }
  // --sight : how often something stands between the camera and the robot, and for how long
  if (sight && !locked && u[45] <= 0) { sight.n++; const see = h.call('sight'); if (see >= 1000 && see < 17000) { sight.near++; (sight.where ??= []).push([see / 10000 | 0, +t.toFixed(0)]); } if (see % 1000 < 97) { sight.hid++; sight.run += DT; } else { if (sight.run > .35) sight.long.push([+sight.run.toFixed(1), +t.toFixed(0), sp, ...P.map(v => +v.toFixed(0))]); sight.run = 0; } const c = [u[32], u[33], u[34]]; }
  // --pace : how long one only watches and reads, and where
  if (locked) { if (!still.t) still = { t: 0, from: t, pc, lines: 0 }; still.t += DT; } else if (still.t) { rests.push({ ...still, to: pc }); still = { t: 0 }; }
  if (!(u[45] > 0)) lastSp = sp; if (pc !== lastPc) { lastPc = pc; pcT = t; }
  if (u[14] !== ch) { log.push(`ch${ch} ${((t - chT) / 60).toFixed(1)}min`); if (TOLD.indexOf(ch) >= TOLD.indexOf(last) || TOLD.indexOf(u[14]) > TOLD.indexOf(last) || u[14] === 20) break; ch = u[14]; chT = t; }
  if (u[31] !== fails) { fails = u[31]; down0[lastSp] = (down0[lastSp] ?? 0) + 1; if (fails < 40) log.push(`fail@pc${pc},sp${sp},t${t | 0},(${P.map(v => v | 0)})`); }
  if (!locked) { spent[sp] = (spent[sp] ?? 0) + DT; if (h.text(6) !== toast) { toast = h.text(6); if (toast.includes('붙잡아')) caught[sp] = (caught[sp] ?? 0) + 1; } }
  if (t - pcT > (sp === 33 ? 700 : sp === 5 || sp === 8 || sp === 9 || sp === 10 || sp >= 20 ? 330 : 170)) { console.log(`STUCK ch${ch} pc${pc} sp${sp} k${u[29]} goal "${h.text(2)}" prompt "${h.text(7)}" at ${P.map(v => v.toFixed(1))} hint ${H.map(v => v.toFixed(1))} has ${u[12]} ground ${u[38]} light ${u[0] | 0} done ${u[7]}/${u[8]} locked ${locked}`); console.log(log.join(' | ')); sheet(); process.exit(1); }
  if (shot && Math.floor(t / +shot) !== Math.floor((t - DT) / +shot)) { h.call('render', 480, 270, 0, 270); frames.push(new Uint8Array(h.buf(), Number(h.x.picture(BigInt(h.w))), 480 * 270 * 4).slice()); }
  const until = args.find(a => a.startsWith('--until='))?.slice(8).split(',').map(Number); if (until && sp === until[0] && u[41] >= until[1]) { if (args.includes('--side')) h.call('look', P[0]*100+1400, P[1]*100+500, P[2]*100+300, -145, -30, -1); h.call('render', 960, 540, 0, 540); png(`out/until${sp}.png`, 960, 540, new Uint8Array(h.buf(), Number(h.x.picture(BigInt(h.w))), 960 * 540 * 4)); console.log('at', P, 'insts', h.call('stats', 12), 'sprites', h.call('stats', 13)); process.exit(0); }
  if (snaps && Math.floor(t / snaps) !== Math.floor((t - DT) / snaps)) { const b = new Uint8Array(h.buf(), h.call('frame', 0), h.call('frame', 1)); fs.writeFileSync(`${process.env.SNAP ?? 'out/snap'}/${String(first).padStart(2, '0')}_${String(Math.round(t)).padStart(3, '0')}_${h.realm}.bin`, b); }
  // --after=SOUND,COUNT,GAP[,SKIP] : stores pictures right after a sound is heard, every GAP seconds; SOUND may be sN for a set piece, pN for a place in the script or tN for a time
  if (after) { const [what, count, gap, skip = 0] = after, n = h.queue?.() ?? []; if (after.t === undefined && !after.done) { const hit = what[0] === 's' ? sp === +what.slice(1) : what[0] === 'p' ? pc === +what.slice(1) : what[0] === 't' ? t >= +what.slice(1) : n.includes(+what); if (hit && (after.seen = (after.seen ?? 0) + 1) > +skip) { after.t = 0; after.n = 0; } }
    if (after.t !== undefined) { if (after.t >= after.n * +gap) { fs.mkdirSync(process.env.SNAP ?? 'out/snap', { recursive: true }); fs.writeFileSync(`${process.env.SNAP ?? 'out/snap'}/${String(first).padStart(2, '0')}_${String(after.n).padStart(3, '0')}_${h.realm}.bin`, new Uint8Array(h.buf(), h.call('frame', 0), h.call('frame', 1))); if (++after.n >= +count) { console.log('stored at', t.toFixed(1), 'pc', pc, 'sprites', h.call('stats', 99)); break; } } after.t += DT; } }
  // --talks : stores a picture of each talk between two, and of the robot left alone for a while
  if (args.includes('--talks')) { const b = () => new Uint8Array(h.buf(), h.call('frame', 0), h.call('frame', 1)), keep = tag => { fs.mkdirSync((process.env.SNAP ?? 'out/snap'), { recursive: true }); fs.writeFileSync(`${process.env.SNAP ?? 'out/snap'}/t${String(ch).padStart(2, '0')}${String(talkN = (talkN ?? 0) + 1).padStart(3, '0')}_0_${h.realm}.bin`, b()); }; if (locked && locked !== 2 && args.includes('--lines')) { const l = h.text(1); if (l !== lineSeen) { lineSeen = l; lineT = 0; } lineT += DT; if (l && lineT >= .9 && lineT < .9 + DT) keep('l'); } if (locked === 2) { talkT = (talkT ?? 0) + DT; if (talkT % 2.6 < DT && talkT > 1) keep('k'); } else talkT = 0; }
  let held = 0, down = 0, mx = 0, mz = 0; const text = h.text(1);
  if (text !== line) { line = text; wait = fast ? 0.2 : 0.9 + (EN ? (EN[text] ?? text).split(/\s+/).length * 60 / 260 : text.length * 0.075); if (text) { lines++; if (args.includes('--say')) console.log(t.toFixed(1), pc, h.text(0) + ': ' + text); } }
  wait -= DT;
  if (text && !u[16] && wait <= 0) { down |= 16; wait = 0.4; }
  if (sp === 1 && fast) down |= 16;
  // Falling: from star to star.
  if (sp === 1 && !locked) { const c = v => Math.max(-1, Math.min(1, v)); step(c((H[0] - P[0]) / 1.4), c((H[2] - P[2]) / 1.4), 0, 0); continue; }
  if (u[18] === 1 && tip & 96) { const right = tip & 96; step(0, 0, 0, wrong-- > 0 ? right ^ 96 : right); continue; }
  if (sp === 20 || sp === 41) { step(tip & 32 ? -1 : tip & 64 ? 1 : 0, 0, tip & 8, down | (tip & 1)); continue; }
  if (sp === 73 || sp === 76 || sp === 80 || sp === 44 || sp === 52 || sp === 56 || sp === 65 || sp === 66) { step(0, 0, 0, down | (tip & 1)); continue; }
  if (tip & 128) { step(0, 0, 0, down | 128); continue; }
  if (sp === 55) { let a = Math.atan2(H[0] - P[0], H[2] - P[2]) - u[39]; a = Math.atan2(Math.sin(a), Math.cos(a)); look = Math.max(-60, Math.min(60, a * 200)); }
  if (u[18] === 1 && t - pcT > 1.5) { down |= chosen++ ? 64 : 32; step(0, 0, 0, down); continue; }
  if (sp === 5) { const n = SAFE.findIndex((_, i) => (i < 12 ? 19 + i * 2.9 : 54.4 + (i - 12) * 2.2) > u[41] - 0.05), to = (SAFE[n] ?? 0) * 1.5 - u[40]; step(Math.abs(to) > 0.12 ? Math.sign(to) : 0, 0, 0, down); continue; }
  // --leap=GOAL : where the goal contains this text, first runs off the edge for a while
  if (leap === '*' && h.text(2) !== leapGoal) { leapGoal = h.text(2); leapT = 0; }
  if (leap === '*' && !locked && (leapT += DT) < 3.5) { step(...({ left: [-1, -.2], right: [1, -.2], on: [0, 1] }[process.env.DIR] ?? [leapT % 1.2 < .6 ? .5 : -.3, -1]), leapT % .9 < .3 ? 1 : 0, down | (leapT % .9 < DT ? 1 : 0)); continue; }
  if (leap && leap !== '*' && !locked && h.text(2).includes(leap)) { if (leapT === 0) console.log('leaps at', P.map(v => v.toFixed(1)).join()); low = Math.min(low, P[1]); if ((leapT += DT) < 3) { step(0, -1, 0, down); continue; } if (leapT > 9 && !told) { told = true; console.log('lowest', low.toFixed(1), 'and 6 s later at', P.map(v => v.toFixed(1)).join()); } }
  if (!locked && u[45] <= 0) {
    const dx = H[0] - P[0], dz = H[2] - P[2], d = Math.hypot(dx, dz), dy = H[1] - P[1], yaw = u[39]; let ax = dx / (d || 1), az = dz / (d || 1);
    const go = u[12] > 0 && d > (h.text(7) ? 1.2 : 0.35);
    const moved = Math.hypot(P[0] - px, P[2] - pz); px = P[0]; pz = P[2];
    if (go && moved < 0.03 && u[38]) stuck += DT; else stuck = Math.max(0, stuck - DT * 2);
    if (stuck > 0.5) { side = -side; sideT = 0.7; stuck = 0; }
    // Under the cap of a mushroom one has to step out first.
    if (go && u[38] && d < 3.4 && dy > 3 && backT <= 0) backT = 0.9; if ((backT -= DT) > 0) { ax = -ax; az = -az; }
    if (sideT > 0) { sideT -= DT; [ax, az] = [ax * 0.35 + az * side, az * 0.35 - ax * side]; }
    if (go) { const f = [Math.sin(yaw), Math.cos(yaw)]; mz = ax * f[0] + az * f[1]; mx = ax * f[1] - az * f[0]; const l = Math.hypot(mx, mz); mx /= l; mz /= l; }
    const g = (s) => h.call('ground', (P[0] + ax * s) * 100, (P[2] + az * s) * 100) / 100, here = g(0.9), gap = go && (here < P[1] - 2.2);
    const climbing = sp === 9 || sp === 10 || sp === 33; const want = go && u[38] && ((gap && d > 1.6) || (dy > 0.55 && d < 4.2) || sideT > 0.5 || (climbing && dy > 0.3 && d < 3.6) || (sp === 10 && Math.random() < 0.03));
    if (want && jumpHold <= 0) { down |= 1; jumpHold = 0.45; }
    jumpHold -= DT;
    if (tip & 1 && u[38]) { down |= 1; jumpHold = 0.45; }
    const glide = !swim && u[6] & 1 && !u[38] && !climbing && (sp === 4 || sp === 13 || sp === 18 || sp === 22 || sp === 64 || d > 6 || dy > 2.5 || (d < 2.5 && dy > 0.5)) && (go || dy > 0.5);
    if (!u[38] && !glide) { const s = Math.min(1, Math.max(0, (d - 0.25) / 1.6)); mx *= s; mz *= s; }
    if (jumpHold > 0 && !swim || glide || swim && (dy > 0.3 || gap && d > 3 && P[1] < H[1] + 4)) held |= 1; if (swim) down &= ~1;
    if (tip & 8) held |= 8; if (tip & 16) { mx = mz = 0; if (!(tip & 1)) down &= ~1; }
    if (climbing && !u[38] && d < 1.0 && dy < -0.5) { mx *= 0.3; mz *= 0.3; }
    if (h.text(7) && t - lastUse > 0.45 && u[12] > 0 && d < 3.5 && !(sp === 7 && d > 1.3) && !(sp === 10 && d > 1.3) && !((sp === 31) && d > 2)) { down |= 2; lastUse = t; }
    if (ch === 4 && !(u[6] & 2)) held |= 8;
    if (ch >= 8 && t - lastPulse > 1.7 && d < 7 && u[0] > 20 && (sp === 24 || sp === 0 && ['pulse', 'cold', 'dim', 'siege'].includes(h.text(3)))) { down |= 4; lastPulse = t; }
    if (u[6] & 2 && t - lastPulse > 1.7 && (d < (sp === 10 ? 4.2 : 7) || sp === 8 || sp === 19) && (sp === 8 || sp === 10 || sp === 9 || ((ch === 4 || ch === 5) && (sp === 0 || sp === 19)))) { down |= 4; lastPulse = t; }
  }
  if (args.includes('--trace') && t - pcT > (+(args.find(a => a.startsWith('--from='))?.slice(7) ?? 20)) && t - pcT < +(args.find(a => a.startsWith('--to='))?.slice(5) ?? 40) && Math.round(t * 60) % (args.includes("--fine") ? 3 : 6) === 0) console.log(t.toFixed(1), P.map(v => v.toFixed(1)).join(','), 'hint', H.map(v => v.toFixed(1)).join(','), 'g', u[38], 'm', mx.toFixed(1), mz.toFixed(1), 'h', held, down, 'sp', sp, u[29], u[40].toFixed(2), u[41].toFixed(1), u[42], 'n', u[7], u[8], h.text(7), "L", locked, u[16], wait.toFixed(1), h.text(1).slice(0, 12));
  step(mx, mz, held, down);
}
console.log(`${log.join(' | ')} || total ${(t / 60).toFixed(1)} min, ${lines} lines, fails ${fails}, seeds ${h.hud()[1]}`);
if (still.t) rests.push({ ...still, to: lastPc });
if (sight) console.log('SIGHT', JSON.stringify({ through: sight.through?.length ?? 0, in: sight.in ?? 0, when: sight.through?.slice(0, 8), n: sight.n, near: sight.near, hid: sight.hid, count: sight.long.length, long: sight.long.sort((a, b) => b[0] - a[0]).slice(0, 5) }));
if (args.includes('--pace')) console.log('PACE', JSON.stringify({ total: +t.toFixed(1), watched: +rests.reduce((a, b) => a + b.t, 0).toFixed(1), top: rests.sort((a, b) => b.t - a.t).slice(0, 4).map(r => [+r.t.toFixed(0), +r.from.toFixed(0), r.pc, r.to]) }));
if (args.includes('--spent')) console.log('SPENT', JSON.stringify({ spent: Object.fromEntries(Object.entries(spent).map(([k, v]) => [k, +v.toFixed(1)])), caught, down: down0 }));

sheet();
