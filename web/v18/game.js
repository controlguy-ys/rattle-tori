// Runs the game's own copy of the world, hands each picture's data to the workers, and shows what they draw.
// The rest of the page: input.js takes keys, fingers and gamepads, talk.js says the words, hud.js shows the numbers,
// menu.js has the title and the menu, photo.js photo mode, and state.js what is remembered.
import { makeAudio, warm } from './audio.js';
import { makeCard } from './card.js';
import { UI, WORLDS, button, plainMarks } from './words.js';
import { GARDEN, allShards, keepSave, keepSettings, rank, save, set, settleStory } from './state.js';
import { top } from './layers.js';
import { makeHud } from './hud.js';
import { makeInput } from './input.js';
import { makeMenu } from './menu.js';
import { makePhoto } from './photo.js';
import { SLOT, makeTalk } from './talk.js';

const $ = id => document.getElementById(id), stage = $('stage'), view = $('view'), bloom = $('bloom');
const big = v => BigInt(Math.trunc(v)), dec = new TextDecoder();
let audio = null, x, base, playing = false, paused = false, scene = 0;
const call = (name, ...a) => Number(x[name](big(base), ...a.map(big)) ?? 0n);

// ---------------------------------------------------------------- language
// All files of one version lie in one folder, so that a browser never mixes them with older ones it kept.
const DIR = 'v18/', EN = await (await fetch(DIR + 'en.json')).json(), says = k => UI[set.lang][k];
const tell = s => !s || set.lang === 'ko' ? s : EN[s] ?? plainMarks(s);
// What the parts of the page know of each other.
const g = window.__ui = { says, tell, call, english: s => EN[s], get scene() { return scene; }, get playing() { return playing; }, get paused() { return paused; } };
function speak() {
  document.documentElement.lang = set.lang; document.title = says('title'); for (const e of document.querySelectorAll('[data-t]')) { if (e.dataset.t === 'logo') e.innerHTML = says('logo'); else e.textContent = says(e.dataset.t); }
  for (const e of document.querySelectorAll('[data-l]')) { const s = says(e.dataset.l); e.setAttribute('aria-label', s); if (e.title || e.tagName === 'BUTTON') e.title = e.dataset.k ? `${s} (${e.dataset.k})` : s; }
  for (const b of document.querySelectorAll('#tongue button')) b.setAttribute('aria-pressed', b.dataset.lang === set.lang);
}
speak(); stage.style.setProperty('--size', [1, 1.2, 1.4][set.size - 1]);
// While the world is still being made, the button that starts the game keeps saying so.
let open = false;
g.setLang = l => { set.lang = l; keepSettings(); speak(); if (!open) return; menu.title(); talk.speak(); photo.speak(); menu.refresh(); if (card) lensText(); };
for (const b of document.querySelectorAll('#tongue button')) b.onclick = () => g.setLang(b.dataset.lang);

// ---------------------------------------------------------------- start
// Rather than wait forever, a page that failed to load offers to try again.
const failed = e => { if (world >= 0) return; console.error(e); const go = $('go'); go.disabled = false; go.textContent = says('again'); go.onclick = () => location.reload(); };
addEventListener('error', e => failed(e.error ?? e.message)); addEventListener('unhandledrejection', e => failed(e.reason));
let world = -1;
// Rays need a graphics card that takes programs. Without one, the processor draws as it can. A phone, or a card that
// cannot hold large tables, gets the edition with small ones, which also looks things up where the other sends rays.
const query = new URLSearchParams(location.search), marks = () => new Set(location.hash.slice(1).split(',').filter(Boolean)), mark = k => { const m = marks(); m.add(k); location.hash = [...m].join(','); };
const session = { get noRays() { return marks().has('classic'); }, set noRays(v) { if (v) mark('classic'); }, get pocket() { return marks().has('pocket'); }, set pocket(v) { if (v) mark('pocket'); } };
const small = Math.min(screen.width, screen.height) < 600, coarse = matchMedia('(pointer: coarse)').matches;
let room = 0; try { const L = (await navigator.gpu?.requestAdapter({ powerPreference: 'high-performance' }))?.limits; room = L ? Math.min(L.maxStorageBufferBindingSize, L.maxBufferSize) : 0; } catch { /* no card then */ }
const pocket = query.has('pocket') || session.pocket || coarse || small || room > 0 && room < 290e6;
const wantRays = set.rays && !query.has('classic') && !session.noRays && room > 0, FILE = DIR + (pocket ? 'pocket' : 'isekai') + '.wasm';
const module = await WebAssembly.compileStreaming(fetch(FILE)).catch(async () => WebAssembly.compile(await (await fetch(FILE)).arrayBuffer()));
{
  x = (await WebAssembly.instantiate(module, { env: { panic: i => { throw new Error('rattle panic ' + i); } } })).exports;
  base = Math.ceil(x.heapBase.value / 4096) * 4096;
  x.memory.grow(Math.ceil((base + Number(x.size()) - x.memory.buffer.byteLength) / 65536) + 1);
}
// The card gets ready while the first worker builds the world.
const bar = [0, 0]; let card = null;
const progress = () => { const v = wantRays ? bar[0] * 45 + bar[1] * 50 : bar[1] * 92; for (const e of [$('go'), $('loading')]) e.style.setProperty('--p', v + '%'); };
const making = wantRays ? fetch(DIR + (pocket ? 'pocket.json' : 'kernels.json')).then(r => r.json()).then(kernels => makeCard({ pocket, call, memory: x.memory, base, canvas: $('rays'), kernels, progress: (a, b) => { bar[0] = a / b; progress(); } })) : null;
making?.catch(() => {});
$('rays').hidden = !wantRays; view.hidden = bloom.hidden = wantRays; stage.classList.toggle('rays', wantRays);
const ctx = wantRays ? null : view.getContext('2d', { alpha: false }), glow = wantRays ? null : bloom.getContext('2d', { alpha: false });
const cores = navigator.hardwareConcurrency || 4;
const COUNT = wantRays ? 1 : +(query.get('w') ?? 0) || Math.max(1, Math.min(pocket ? 3 : 8, cores - (cores > 4 ? 2 : 1)));
const workers = []; let ready = 0, loading = null, landed = null;
const source = await (await fetch(DIR + 'worker.js')).text(), url = URL.createObjectURL(new Blob([source], { type: 'text/javascript' }));
const still = [call('still', 0), call('still', 1)], frame = [call('frame', 0), call('frame', 1)];
// Builds a world in the first worker and hands it to the others and to the game's own copy.
function load(realm) {
  if (loading) return loading;
  // On the way to another world its name appears, for as long as it takes, but never for only a blink.
  const seen = $('title').classList.contains('off'), since = performance.now(), veil = $('loading'); if (seen) { veil.querySelector('h2').textContent = WORLDS[set.lang][realm] ?? ''; veil.style.setProperty('--p', '4%'); veil.classList.add('on'); }
  loading = (workers.length ? Promise.resolve() : hire()).then(() => new Promise(done => { landed = done; ready = 0; workers[0].w.postMessage({ kind: 'build', realm, rays: wantRays, pocket }); })).then(async () => {
    // On a phone nobody stays who has nothing left to do: a worker holds as much memory as the game.
    if (pocket && wantRays) { for (const k of workers) k.w.terminate(); workers.length = 0; }
    const left = 1100 - (performance.now() - since); if (seen && left > 0) await new Promise(r => setTimeout(r, left)); world = realm; loading = null; card?.settle(realm); veil.classList.remove('on'); last = performance.now(); });
  return loading;
}
const hire = () => new Promise((done, fail) => {
  ready = 0;
  for (let i = 0; i < COUNT; i++) {
    const w = new Worker(url); workers.push({ w, out: null, frame: null });
    w.onerror = e => { console.error('worker', e.message, e.lineno); fail(e); };
    w.onmessage = ({ data: m }) => {
      if (m.kind === 'progress') { bar[1] = m.step / 6; if (!$('title').classList.contains('off')) progress(); else $('loading').style.setProperty('--p', m.step / 6 * 100 + '%'); }
      else if (m.kind === 'still') {
        new Uint8Array(x.memory.buffer, still[0], still[1]).set(new Uint8Array(m.copy));
        for (let k = 1; k < COUNT; k++) workers[k].w.postMessage({ kind: 'still', copy: m.copy });
        if (++ready === COUNT) landed();
      } else if (m.kind === 'filled') { if (++ready === COUNT) landed(); }
      else if (m.kind === 'ready') { if (++ready === COUNT) done(); }
      else if (m.kind === 'drawn') drawn(i, m);
    };
    w.postMessage({ kind: 'start', module });
  }
});
await hire().catch(e => { $('go').textContent = says('cannot'); throw e; });

// ---------------------------------------------------------------- drawing
const HEIGHTS = [288, 324, 360, 414, 468, 522, 576, 648, 720, 810, 900];
let level = small ? 2 : 6, W = 0, H = 0, image = null, pixels = null, waiting = 0, times = [], shown = 0;
// How tall each worker's strip is, as a share of the picture. Slow strips shrink.
let share = new Array(COUNT).fill(1 / COUNT), took = new Array(COUNT).fill(0);
// How many points are looked at for each picture, by its height, and how long a picture may take with that many:
// a fast card aims at 60 pictures a second, a slow one gives some of that up for a sharper look.
const FULL = [[252, 34], [288, 27], [324, 23], [360, 20], [414, 17], [468, 15], [540, 13], [630, 12.5], [720, 12.5], [810, 12.5], [900, 12.5]];
// On a phone smooth comes before sharp.
const POCKET = [[180, 45], [216, 30], [252, 25], [288, 22], [324, 20], [360, 18], [414, 16], [468, 15], [540, 14]];
let step = -1, settledAt = 0;
function rayDraw() {
  const STEPS = pocket ? POCKET : FULL; if (step < 0) { const weak = card.vendor === 'intel'; step = pocket ? small ? 2 : 3 : weak ? 2 : 7; card.thrift = pocket ? 2 : weak; }
  const wide = Math.max(1, stage.clientWidth), tall = Math.max(1, stage.clientHeight), dpr = Math.min(devicePixelRatio || 1, 2), k = Math.min(1, 2560 / (wide * dpr)), c = $('rays'), now = performance.now();
  const cw = Math.round(wide * dpr * k), ch = Math.round(tall * dpr * k), auto = set.quality === 'auto'; if (c.width !== cw || c.height !== ch) { c.width = cw; c.height = ch; }
  if (auto && card.seen >= 7 && now - settledAt > 700) {
    const [h, may] = STEPS[step], t = card.total; let to = step; stats.ms = t;
    if (t > may * 1.12) { if (!card.thrift && !pocket && step < 6) card.thrift = true; else while (to > 0 && t * (STEPS[to][0] / h) ** 2 > STEPS[to][1]) to--; if (to === step && !card.thrift) to = Math.max(0, step - 1); }
    else if (step < STEPS.length - 1 && h < ch && t * (STEPS[step + 1][0] / h) ** 2 < STEPS[step + 1][1] * .86) to++; else if (card.thrift && !pocket && step > 7) card.thrift = false;
    // A card that can't keep up even with the fewest points takes the smaller edition, and then leaves the drawing to the processor.
    if (!playing && step === 0 && !pocket && card.thrift && t > 45) { session.pocket = 1; location.reload(); return; }
    if (!playing && step === 0 && pocket && t > 110) { session.noRays = 1; location.reload(); return; }
    settledAt = now; if (to !== step) step = to; card.forget();
  }
  const shape = cw / ch, fit = (h, most) => { h = Math.min(h, ch, Math.sqrt(most / shape)); return [Math.max(8, Math.round(h * shape)), Math.max(8, Math.round(h))]; };
  [W, H] = fit(auto ? STEPS[step][0] : +set.quality, Math.min(1500000, card.most - 4096)); const [ow, oh] = fit(H * (pocket ? 1.8 : card.thrift ? 1.9 : 1.5), card.most - 4096); stats.out = [ow, oh]; card.draw(W, H, ow, oh); shown++;
}
// What the rays show: everything, one half with and one half without them, one kind of ray at a time, or nothing.
const LENS = [[0, 0], [0, .5], [2, 0], [3, 0], [4, 0], [1, 0]]; let lens = 0, lensT = 0;
function turnLens(to = (lens + 1) % LENS.length) { if (!card) return; lens = to; lensT = 4; lensText(); $('lens').classList.add('on'); }
const lensText = () => { $('lens').lastElementChild.textContent = says('lens')[lens]; };
function lensDraw(dt) { if (!card) return; const [mode, wipe] = LENS[lens]; call('lens', mode, wipe && (wipe + Math.sin(performance.now() / 2600) * .28) * 1000); if (lensT > 0 && (lensT -= dt) <= 0 && !lens && playing) $('lens').classList.remove('on'); }
function resize() {
  const aspect = Math.min(2.3, Math.max(.45, stage.clientWidth / Math.max(1, stage.clientHeight)));
  let h = set.quality === 'auto' ? HEIGHTS[level] : +set.quality, w = Math.round(h * aspect / 8) * 8;
  if (w > 1600) { w = 1600; h = Math.round(w / aspect); }
  if (w * h > 1440000) { const k = Math.sqrt(1440000 / (w * h)); w = Math.floor(w * k / 8) * 8; h = Math.floor(h * k); }
  h = Math.min(900, h); if (w === W && h === H) return;
  W = w; H = h; view.width = W; view.height = H; bloom.width = Math.ceil(W / 8); bloom.height = Math.ceil(H / 8);
  image = ctx.createImageData(W, H); pixels = image.data;
}
function drawn(i, m) {
  const me = workers[i]; me.out = m.out; me.frame = m.frame; took[i] = m.ms;
  if (m.w === W && m.h === H) pixels.set(new Uint8Array(m.out, 0, m.bytes), m.top * W * 4);
  if (--waiting) return;
  ctx.putImageData(image, 0, 0); glow.drawImage(view, 0, 0, bloom.width, bloom.height); shown++;
  const mean = took.reduce((a, b) => a + b) / COUNT; share = share.map((s, k) => Math.max(.012, s * (mean / Math.max(.2, took[k])) ** .35)); const all = share.reduce((a, b) => a + b); share = share.map(s => s / all);
  times.push(Math.max(...took)); adapt();
}
function adapt() {
  // The first pictures are slow, while the browser still compiles.
  if (shown < 150 || set.quality !== 'auto') { times = []; return; }
  if (times.length < 50) return;
  const s = times.sort((a, b) => a - b)[Math.floor(times.length * .75)]; times = []; stats.ms = s;
  if (s > 15.4 && level > 0) level--; else if (s < 9.5 && level < HEIGHTS.length - 1) level++;
}
// For tests: shows one stored picture, in the world that it belongs to, for some frames.
window.__still = async (realm, bytes, frames, ow, oh, lens, cam, h = Math.round(oh / 1.5), w = Math.round(h * ow / oh)) => {
  playing = false; stillShown = true; if (world !== realm) await load(realm); const f = new Uint8Array(x.memory.buffer, base + call('span', 0), bytes.length), time = 36; void time;
  if (lens) call('lens', ...lens); $('rays').width = ow; $('rays').height = oh;
  if (cam) { const [a, b, c, yaw, pitch] = cam, d = [Math.sin(yaw) * Math.cos(pitch), Math.sin(pitch), Math.cos(yaw) * Math.cos(pitch)], r = [Math.cos(yaw), 0, -Math.sin(yaw)], q = new Float32Array(bytes.slice().buffer); q.set([a, b, c, ...r, d[1] * r[2] - d[2] * r[1], d[2] * r[0] - d[0] * r[2], d[0] * r[1] - d[1] * r[0], ...d]); bytes = new Uint8Array(q.buffer); }
  for (let i = 0; i < frames; i++) { f.set(bytes); card.draw(w, h, ow, oh); await card.idle(); } return card.total;
};
// And models, one after another, as they are numbered in src/models.rs.
window.__model = async (mesh, yaw, up, mood, frames, w, h) => {
  playing = false; stillShown = true; if (world !== 6) await load(6); $('rays').width = w; $('rays').height = h; let tall = 0;
  for (let i = 0; i < frames; i++) { call('look', 0, 300, 0, 0, 0, mood); tall = call('show', mesh, yaw, up); card.draw(w, h, w, h); await card.idle(); } return tall / 100;
};
// And places: a world from a point, in meters and radians.
window.__view = async (realm, chapter, x0, y, z, yaw, pitch, mood, frames, w, h) => {
  playing = false; stillShown = true; if (world !== realm) await load(realm); call('start', chapter, 0, 60, 7, 0, 0); $('rays').width = w; $('rays').height = h; const tall = Math.round(h / 1.5), wide = Math.round(tall * w / h);
  for (let i = 0; i < 40; i++) call('step', 16667, 0, 0, 0, 0, 0, 0);
  for (let i = 0; i < frames; i++) { call('step', 16667, 0, 0, 0, 0, 0, 0); call('look', x0 * 100, y * 100, z * 100, yaw * 100, pitch * 100, mood); card.draw(wide, tall, w, h); await card.idle(); }
};
let stillShown = false;
const stats = window.__stats = { ms: 0, get size() { return [W, H, COUNT, shown]; } };
function dispatch(dt = 0) {
  if (card) { lensDraw(dt); return rayDraw(); }
  resize(); waiting = COUNT; const src = new Uint8Array(x.memory.buffer, frame[0], frame[1]); let y = 0, at = 0;
  workers.forEach((me, i) => {
    at += share[i] * H; const top = y, bottom = i === COUNT - 1 ? H : Math.min(H - (COUNT - 1 - i), Math.max(y + 1, Math.round(at))); y = bottom;
    const f = me.frame ?? new ArrayBuffer(frame[1]); new Uint8Array(f).set(src);
    const m = { kind: 'draw', frame: f, w: W, h: H, top, bottom, out: me.out }, list = [f]; if (me.out) list.push(me.out); me.frame = me.out = null; me.w.postMessage(m, list);
  });
}

// ---------------------------------------------------------------- sound, and what the other parts need
const LAND = 2, HURT = 7, PULSE = 15; let airs = 0, ducks = false;
function volumes() { audio?.volume(set.music / 100, set.fx / 100); }
function wake() { try { audio ??= makeAudio(); audio?.ac.resume(); volumes(); } catch (e) { console.warn('sound', e.message); } }
function hush() { audio?.theme(0); if (airs) audio?.ambience?.(airs = 0); if (ducks) audio?.duck?.(ducks = false); }
let mem = null, hud = null, revs = null;
// The game's numbers and texts, as they lie in its memory.
function views() { if (mem !== x.memory.buffer) { mem = x.memory.buffer; hud = new Float32Array(mem, call('game', 1), 64); revs = new BigUint64Array(mem, call('game', 0), 30); } }
window.__hud = () => { views(); return [...hud]; };
const slot = i => { const t = new BigUint64Array(x.memory.buffer, call('game', 0) + i * 24, 3); return dec.decode(new Uint8Array(x.memory.buffer, Number(t[0]), Number(t[1])).slice()); };
const assist = () => { if (x.assist) call('assist', (set.assist ? 1 : 0) | (set.shake ? 0 : 2) | (set.soft ? 4 : 0) | (input.device === 'touch' && set.lead ? 8 : 0)); };
let starting = false, turn = 0, redraw = 0;
Object.assign(g, {
  // How it is drawn, for whoever wants to tell: lines looked at and shown, with rays or without, and by which card.
  engine: () => card ? `${H}→${stats.out?.[1]} rays${pocket ? ' S' : ''} ${card.name} ${card.total.toFixed(0)}ms` : `${H} cpu×${COUNT}${room ? ` (${Math.round(room / 1048576)}MB)` : ''}`,
  fingers: () => input.device === 'touch', hasPage: !!x.page, canAssist: !!x.assist, rays: wantRays, raw: slot, revs: () => revs, eye: () => new Float32Array(x.memory.buffer, frame[0], 13), shown: () => shown,
  // A page of the journal, or nothing if this game has none.
  page(kind, i) { if (!x.page) return ''; call('page', kind, i); return tell(slot(SLOT.PAGE)); },
  chapter: () => playing ? hud[14] : save.chapter,
  mode: () => top() ? 'panel' : starting ? 'load' : !playing ? 'title' : photo.on ? 'photo' : loading ? 'load' : !$('choice').hidden ? 'choice' : 'play',
  sound: id => audio?.sound(id), lens: to => { turnLens(to); redraw = 30; }, lensAt: () => lens, lineChanged: () => hudView.measure(),
  deviceChanged() { talk.keysText(); photo.deviceChanged(); $('prompt').firstElementChild.className = input.device === 'pad' ? 'pad' : ''; $('prompt').firstElementChild.textContent = input.device === 'pad' ? button('X', input.maker) : 'E'; $('touch').hidden = input.device !== 'touch' || !playing; hudView.measure(); },
  settingsChanged: () => menu.refresh(),
  // Puts a changed setting to work at once.
  apply(k) {
    if (k === 'music' || k === 'fx') volumes(); else if (k === 'quality') redraw = 60; else if (k === 'lefty') stage.classList.toggle('lefty', set.lefty); else if (k === 'fps') $('fps').hidden = !set.fps;
    else if (k === 'size') { stage.style.setProperty('--size', [1, 1.2, 1.4][set.size - 1]); talk.fit(); hudView.measure(); } else if (k === 'auto') talk.speak(); else if (['shake', 'soft', 'assist', 'lead'].includes(k)) assist();
  },
  async changeEngine(on) { if (on === wantRays) return; if (!await g.ask(says('askEngine'), says('reload'))) { menu.refresh(); return; } set.rays = on; keepSettings(); keepSave(); session.noRays = !on; location.reload(); },
  full(on) { if (!on) document.exitFullscreen?.().catch(() => {}); else document.documentElement.requestFullscreen?.().catch(() => {}); },
  // Holds the game still, for the menu or the log.
  halt(on, mute) {
    if (!on && menu.isOpen) return; if (on) { document.exitPointerLock?.(); if (mute) audio?.ac.suspend(); input.letGo(); if (save.time) keepSave(); } else { audio?.ac.resume(); input.forget(); last = performance.now(); if (paused) input.grab(); } paused = on;
  },
  pause(on) { if (!playing || photo.on) return; if (on) { if (menu.isOpen) return; g.halt(true, true); menu.open(); } else { menu.close(); g.halt(false); } },
  now() { if (g.mode() === 'play') advance(performance.now()); },
  go(chapter) { begin(chapter); input.grab(); },
  quit() {
    const me = ++turn; keepSave(); menu.close(); paused = playing = false; hush(); audio?.ac.resume(); talk.reset(); hudView.reset(); hudView.clear(); stage.classList.remove('cut', 'quiet', 'talking', 'resting', 'beat', 'hiding'); $('title').classList.remove('off'); $('hud').hidden = $('touch').hidden = true; menu.title();
    (async () => { while (loading) await loading; if (world !== HOME && me === turn) await load(HOME); if (me === turn) home(); })();
  },
});

settleStory(g.hasPage); const talk = g.talk = makeTalk(g), input = g.input = makeInput(g), photo = g.photo = makePhoto(g), menu = makeMenu(g), hudView = makeHud(g);
talk.speak(); photo.speak(); for (const k of ['lefty', 'fps', 'shake']) g.apply(k); input.start();
$('pause').onclick = () => g.pause(true); $('lens').onclick = () => g.lens();
document.addEventListener('visibilitychange', () => { if (document.hidden) { if (playing && !paused) { g.pause(true); keepSave(); } if (photo.on) audio?.ac.suspend(); } else if (photo.on) audio?.ac.resume(); });
// Without the keyboard there is no way to play on.
addEventListener('blur', () => { if (input.device === 'keys' && ['play', 'choice'].includes(g.mode())) g.pause(true); }); addEventListener('pagehide', () => { if (playing) keepSave(); });
addEventListener('resize', () => { redraw = 30; });

// ---------------------------------------------------------------- the loop
let last = 0, idle = 0, lastSave = -1, wrote = 0;
// Writes down how far the player is, and what was found.
function remember(dt) {
  const id = hud[14], news = hud[22] !== lastSave, first = lastSave < 0, pets = save.pets | hud[53], flowers = save.flowers | hud[54]; let found = pets !== save.pets || flowers !== save.flowers;
  save.time += dt; if (id !== GARDEN) save.times[id] = (save.times[id] ?? 0) + dt; save.pets = pets; save.flowers = flowers;
  if (news && id !== GARDEN) {
    const more = hud[21] & ~save.shards; if (more && !x.page && !first) save.tales[31 - Math.clz32(more)] = talk.raw(SLOT.TOAST);
    save.chapter = id; if (rank(id) > rank(save.best)) save.best = id; save.shards |= hud[21]; save.shards2 |= hud[55]; found = true;
  }
  lastSave = hud[22]; wrote += dt; if (found || wrote > 20) { wrote = 0; keepSave(); if (found && !first) hudView.saved(); }
}
// One step of the game, up to a moment.
function advance(now) {
  // Where pictures take long, the game takes several small steps for each, so that time never runs slower.
  if (x.shape) call('shape', stage.clientWidth / Math.max(1, stage.clientHeight) * 1000); views(); const dt = Math.min(.2, Math.max(1e-4, (now - last) / 1000)); last = Math.max(last, now); const i = input.take(dt, hud), steps = Math.ceil(dt / .034); const q = [];
  for (let k = 0; k < steps; k++) { call('step', dt / steps * 1e6, i.mx * 1000, i.mz * 1000, i.held, k ? 0 : i.down, k ? 0 : i.lx, k ? 0 : i.ly); q.push(...new Uint32Array(mem, call('game', 2), call('game', 3))); }
  scene = hud[28]; talk.step(hud, dt); hudView.step(hud, dt); const n = q.length; for (let k = 0; k < n; k++) { audio?.sound(q[k]); if (q[k] === LAND) input.shake(0, .35, 60); else if (q[k] === PULSE) input.shake(.25, .5, 90); else if (q[k] === HURT) input.shake(.8, .6, 180); }
  if (hud[57] > .02) input.shake(hud[57], hud[57] * .6, 140);
  if (audio) { audio.theme(hud[9]); audio.air(hud[19], hud[4]); if (hud[56] !== airs) audio.ambience?.(airs = hud[56]); if (hud[60] === 1 !== ducks) audio.duck?.(ducks = !ducks); }
  remember(dt); if (hud[48] && hud[48] - 1 !== world) { load(hud[48] - 1); return false; } return true;
}
function loop(now) {
  requestAnimationFrame(loop); input.poll(now); hudView.frame(now);
  if (waiting || loading || starting || stillShown || card?.busy > 1) return;
  if (playing && !paused && !photo.on) { if (advance(now)) dispatch(); return; }
  const dt = Math.min(.05, Math.max(0, (now - last) / 1000)); last = now;
  if (photo.on) { views(); photo.step(dt, hud); dispatch(dt); return; }
  // While the game is held, a new size or a new view still has to be drawn.
  if (paused) { if (redraw > 0) { redraw--; dispatch(dt); } return; }
  if (card) {
    // Behind the title the robot and its friend greet whoever comes.
    if (world !== 6) return; idle += dt; call('step', dt * 1e6, 0, 0, 0, 0, 0, 0); if (x.shape) call('shape', stage.clientWidth / Math.max(1, stage.clientHeight) * 1000); call('poster', idle * 1000, dawn); dawn = 0; dispatch(dt); return;
  }
  if (world !== 0) return; idle += dt; const a = idle * .035; call('look', (Math.sin(a) * 26 - 8) * 100, 1500 + Math.sin(idle * .2) * 60, (-64 + Math.cos(a) * 4) * 100, Math.sin(a) * -12, -10, 2); view.dataset.idle = 1; dispatch();
}

// ---------------------------------------------------------------- beginning and ending
async function begin(chapter) {
  const me = ++turn; starting = true; wake(); photo.exit(); menu.close(); playing = paused = false; talk.reset(); hudView.reset(); $('title').classList.add('off');
  const want = call('realm', chapter); while (loading) await loading; if (want !== world) await load(want); if (me !== turn) return;
  call('start', chapter, g.hasPage ? allShards() : save.shards, small ? 15 : 24, Math.random() * 1e9, save.pets, save.flowers); views(); assist(); lastSave = -1; last = performance.now(); starting = false; playing = true; $('hud').hidden = false; $('touch').hidden = input.device !== 'touch'; hudView.measure(); document.activeElement?.blur(); input.forget();
}
// The place behind the title.
const HOME = wantRays ? 6 : 0; let dawn = 1; function home() { dawn = 1; call('start', card ? GARDEN : 1, g.hasPage ? 2 ** 32 - 1 : 0xffffff, 24, 1, 0, 0); views(); if (card) { for (let i = 0; i < 200; i++) call('step', 16667, 0, 0, 0, 0, 0, 0); turnLens(lens); } }
for (const e of document.querySelectorAll('.rayonly')) e.hidden = true; // Until there is a garden to go to.
const built = load(HOME);
if (making) {
  // Whoever has no fit card gets the other renderer.
  try { card = await making; } catch (e) { console.warn('rays', e.message); session.noRays = 1; location.reload(); await new Promise(() => {}); }
  window.__card = card; card.onlost = () => location.reload(); await built; card.settle(HOME);
}
await built; home(); open = true; menu.title(); requestAnimationFrame(loop);
// The instruments come after the picture, so that they are there when somebody starts.
setTimeout(warm, 300);
