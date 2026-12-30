// What the page remembers: the settings, how far the story has come, and what was found on the way.
const memory = {};
export const store = {
  get(k, d) { try { return JSON.parse(localStorage.getItem('tori.' + k)) ?? d; } catch { return memory[k] ?? d; } },
  set(k, v) { memory[k] = v; try { localStorage.setItem('tori.' + k, JSON.stringify(v)); } catch { /* private mode: it lasts as long as the page */ } },
};
const plain = v => v && typeof v === 'object' && !Array.isArray(v) ? v : {};
const whole = (v, d = 0) => Number.isFinite(+v) && +v >= 0 ? Math.trunc(+v) : d;

// Whoever asked their system for little motion starts without shaking and flashing.
const still = !!globalThis.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
export const DEFAULTS = {
  music: 70, fx: 80,
  rays: true, quality: 'auto', fps: false,
  look: 100, invertX: false, invert: false, rumble: true, lefty: false, lead: true,
  lang: 'en', pace: 'normal', auto: false, size: 1,
  shake: !still, soft: still, assist: false,
};
// Settings of other versions stay as long as they are of the same kind.
export const set = { ...DEFAULTS };
for (const [k, v] of Object.entries(plain(store.get('settings', {})))) if (!(k in DEFAULTS) || typeof v === typeof DEFAULTS[k]) set[k] = v;
if (!['en', 'ko'].includes(set.lang)) set.lang = 'en';
if (!['auto', '432', '576', '720', '1008'].includes(set.quality)) set.quality = 'auto';
if (!['slow', 'normal', 'fast', 'instant'].includes(set.pace)) set.pace = 'normal';
if (![1, 2, 3].includes(set.size)) set.size = 1;
export const keepSettings = () => store.set('settings', set);

const old = plain(store.get('save', {}));
export const save = {
  ...old, chapter: whole(old.chapter), best: whole(old.best),
  shards: whole(old.shards) & 0xffffff, shards2: whole(old.shards2) & 0xff, pets: whole(old.pets) & 0xffff, flowers: whole(old.flowers) & 0xfff,
  time: whole(old.time), times: plain(old.times), tales: plain(old.tales),
};
const tenths = o => Object.fromEntries(Object.entries(o).map(([k, v]) => [k, Math.round(v * 10) / 10]));
export const keepSave = () => store.set('save', { ...save, time: Math.round(save.time), times: tenths(save.times) });

// ---------------------------------------------------------------- chapters
// The game numbers its chapters in the order they were written. This is the order they are played in:
// 20 is the time after the story, and 21 the Garden of Light, which is no chapter.
export const GARDEN = 21, ROAM = 20;
const range = (a, b) => Array.from({ length: b - a + 1 }, (_, i) => a + i);
export const story = { three: false, shards: 24, order: [...range(0, 19), ROAM] };
const LAST = [...range(33, 36), 43, 37, 38, 39, 44, 40, 41, 42];
export const PARTS = [range(0, 7), range(8, 19), range(22, 32), LAST];
export const rank = id => story.order.indexOf(id);
export const reached = id => rank(id) >= 0 && rank(id) <= rank(save.best);
// The number a chapter carries in the story; 0 for the fall, for the epilogues and for what follows.
export const numberOf = id => id >= 1 && id <= 6 ? id : id >= 8 && id <= 18 ? id - 1 : id >= 22 && id <= 31 ? id - 4 : LAST.includes(id) && id !== 42 ? LAST.indexOf(id) + 28 : 0;
// Called once it is known whether this game has the later parts.
export function settleStory(three) {
  story.three = three; if (three) story.order = [...range(0, 19), ...range(22, 32), ...LAST, ROAM];
  // Whoever had finished before there was a third part goes on with it.
  if (three && !save.three) { for (const k of ['chapter', 'best']) if (save[k] === ROAM) save[k] = 22; save.three = save.four = true; if (save.best > 0) keepSave(); }
  if (three && !save.four) { for (const k of ['chapter', 'best']) if (save[k] === ROAM) save[k] = 33; save.four = true; if (save.best > 0) keepSave(); }
  for (const k of ['chapter', 'best']) if (rank(save[k]) < 0) save[k] = save[k] >= 22 ? story.order.at(-1) : 0;
  if (rank(save.best) < rank(save.chapter)) save.best = save.chapter;
}

// ---------------------------------------------------------------- things to find
// Where the memory shards lie, in the order of their numbers. The names of the places are in words.js.
export const PLACES = [['meadow', 3], ['village', 3], ['canyon', 3], ['ruins', 2], ['tower', 1], ['snow', 3], ['sand', 3], ['wood', 2], ['deep', 2], ['city', 2], ['lake', 2], ['valley', 2], ['mountain', 2], ['night', 2]];
export const CREATURES = 16, FLOWERS = 12;
export const hasShard = i => i < 24 ? save.shards >> i & 1 : save.shards2 >> i - 24 & 1;
export const allShards = () => save.shards + save.shards2 * 2 ** 24;
export const bits = n => { let c = 0; for (n = n >>> 0; n; n &= n - 1) c++; return c; };

// ---------------------------------------------------------------- scenes with controls of their own
// In these the arrows steer. In a rhythm every button is the beat. While hiding, only dimming counts.
export const steers = s => s === 5 || s === 20 || s === 41, rhythm = s => s === 44 || s === 52 || s === 56 || s === 65 || s === 66 || s === 76 || s === 80, hides = s => s === 53;
