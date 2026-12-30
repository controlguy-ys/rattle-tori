// Everything that is said and shown in words while playing: dialogue, hints, titles, goals, and the log of it all.
import { CREDITS, HELP, forPad } from './words.js';
import { set, keepSettings } from './state.js';
import { anim, closeLayer, isOpen, openLayer } from './layers.js';

const $ = id => document.getElementById(id);
const PACE = { slow: .5, normal: 1, fast: 2.2, instant: Infinity };
// Text slots of the game.
export const SLOT = { NAME: 0, LINE: 1, GOAL: 2, KEYS: 3, TITLE: 4, SUB: 5, TOAST: 6, PROMPT: 7, PICK_A: 8, PICK_B: 9, PAGE: 10 };

// g.raw(slot) reads a text as the game has it, in Korean; g.tell turns it into the language of the page.
export function makeTalk(g) {
  const line = $('line'), body = line.querySelector('p'), name = line.querySelector('b'), [said, unsaid] = body.children, says = k => g.says(k);
  const lines = [], had = new Array(SLOT.PAGE).fill('');
  let revs = new Array(SLOT.PAGE).fill(-1), full = '', typed = 0, budget = 0, soft = false, since = 0, need = 0, held = false, holdT = 0, skipT = 0, toastT = 0, cardT = 0, keysT = 0;

  // ---------------------------------------------------------------- the line being said
  const done = () => typed >= full.length;
  function type(n) { typed = Math.min(full.length, n); said.textContent = full.slice(0, typed); unsaid.textContent = full.slice(typed); if (done()) line.classList.add('done'); }
  // All of a line is laid out from the start, so that no word jumps to the next row while it appears. If it is too long for the box, it gets smaller.
  function fit() { body.style.fontSize = ''; if (line.hidden) return; for (let k = 1; k > .62 && line.scrollHeight > line.clientHeight + 1; k -= .06) body.style.fontSize = k + 'em'; }
  function put(keep) {
    full = g.tell(had[SLOT.LINE]); name.textContent = g.tell(had[SLOT.NAME]); line.hidden = !full; mark('softly', soft && !!full); line.classList.remove('done'); type(soft || keep ? full.length : 0); fit(); g.lineChanged();
  }
  function fresh(hud) {
    const was = !line.hidden && !soft; since = budget = 0; skipT = 0; soft = hud[16] > 0; line.dataset.who = hud[17]; line.classList.toggle('soft', soft); put(false); if (!full) return;
    // How long it takes to read, for lines that go on by themselves.
    need = 1.1 + full.length * (set.lang === 'ko' ? .1 : .052); if (!was) anim(line, [{ opacity: 0, transform: 'translateY(10px)' }, { opacity: 1, transform: 'none' }], 180);
    const last = lines.at(-1); if (last?.text === had[SLOT.LINE] && last.name === had[SLOT.NAME]) return; lines.push({ name: had[SLOT.NAME], text: had[SLOT.LINE], who: hud[17] }); if (lines.length > 100) lines.shift();
  }
  const waits = () => !line.hidden && !soft && $('choice').hidden;
  function next() { if (!waits()) { if (line.hidden || soft) if (g.scene === 1 || g.scene === 3) g.input.next(); return; } if (!done()) type(full.length); else g.input.next(); }
  function talkStep(dt) {
    if (!waits()) { skipping(false); return; } since += dt;
    if (!done()) { budget += dt * (set.lang === 'ko' ? 38 : 64) * PACE[set.pace]; if (budget >= 1) { const n = budget === Infinity ? full.length : Math.floor(budget); budget -= Math.min(budget, n); if (!Number.isFinite(budget)) budget = 0; type(typed + n); } if (done()) need = Math.max(need, since + .9); }
    // Held for a moment, the button runs through the lines.
    if (held && (holdT += dt) > .42) { skipping(true); if ((skipT -= dt) <= 0) { skipT = .13; type(full.length); g.input.next(); } return; } skipping(false);
    if (set.auto && done() && since > need) { since = -9; g.input.next(); }
  }
  let ran = false; const skipping = on => { if (ran !== on) { ran = on; line.classList.toggle('run', on); } };
  function toggleAuto() { set.auto = !set.auto; keepSettings(); since = Math.min(since, need - .5); autoMark(); g.settingsChanged(); }
  function autoMark() { line.classList.toggle('auto', set.auto); $('autoGo').setAttribute('aria-pressed', set.auto); }
  $('autoGo').onclick = toggleAuto;

  // ---------------------------------------------------------------- hints, titles and goals
  function keysText(again = true) {
    const h = HELP[set.lang][had[SLOT.KEYS]], e = $('keys'), d = g.input.device; e.innerHTML = !h ? '' : d === 'touch' ? h[1] : d === 'pad' ? forPad(h[0], g.input.maker) : h[0]; if (!h) keysT = 0; else if (again) keysT = 11; e.classList.toggle('on', keysT > 0); g.lineChanged();
  }
  function goal(slide) { const t = g.tell(had[SLOT.GOAL]), e = $('goalText'); if (e.textContent === t && slide) return; e.textContent = t; $('goal').classList.toggle('on', !!t); if (t && slide) anim($('goal'), [{ opacity: 0, transform: 'translateY(-26px)' }, { opacity: 1, transform: 'none' }], 520); }
  const toast = () => { $('toast').textContent = g.tell(had[SLOT.TOAST]); }, prompt = () => { const p = g.tell(had[SLOT.PROMPT]); if (p) $('prompt').lastElementChild.textContent = p; $('prompt').classList.toggle('on', !!p); };
  const title = () => { const [a, b] = $('card').children; a.textContent = g.tell(had[SLOT.TITLE]); b.textContent = g.tell(had[SLOT.SUB]); }, picks = () => { const [a, b] = $('choice').children; a.textContent = g.tell(had[SLOT.PICK_A]) || says('alone'); b.textContent = g.tell(had[SLOT.PICK_B]) || says('all'); };
  // The page's style makes room for some of them.
  const MARKS = { card: 'titled', toast: 'toasting' }, mark = (c, on) => $('stage').classList.toggle(c, on), show = (id, on) => { $(id).classList.toggle('on', on); if (MARKS[id]) mark(MARKS[id], on); };

  // ---------------------------------------------------------------- the log
  const log = $('log'), list = $('logLines');
  function fill() {
    list.replaceChildren(...lines.map(l => { const p = document.createElement('p'), b = document.createElement('b'), s = document.createElement('span'); p.dataset.who = l.who; b.textContent = g.tell(l.name); s.textContent = g.tell(l.text); if (b.textContent) p.append(b); p.append(s); return p; }));
    if (!lines.length) { const p = document.createElement('p'); p.className = 'none'; p.textContent = says('nolog'); list.append(p); }
  }
  g.log = {
    get open() { return isOpen(log); }, lines,
    show() { if (g.log.open) return; g.halt(true); fill(); openLayer(log, { back: g.log.hide, first: $('logClose'), scroll: list, closed: () => g.halt(false) }); list.scrollTop = list.scrollHeight; }, hide() { closeLayer(log); },
  };
  $('logClose').onclick = () => g.log.hide();

  return {
    waits, next, toggleAuto, keysText, get soft() { return soft; }, fit,
    press() { held = true; holdT = 0; next(); }, release() { held = false; },
    // Forgets what the slots held, when another chapter begins.
    reset() { revs.fill(-1); had.fill(''); full = ''; typed = 0; held = false; toastT = cardT = keysT = 0; line.hidden = true; mark('softly', false); mark('choosing', false); $('credits').hidden = $('choice').hidden = true; for (const id of ['card', 'toast', 'keys', 'prompt', 'goal']) show(id, false); $('goalText').textContent = ''; },
    // Says everything again in another language, where it stood.
    speak() { goal(false); keysText(false); toast(); prompt(); title(); picks(); if (had[SLOT.LINE]) put(done()); if (g.log.open) fill(); autoMark(); if (!$('credits').hidden) $('credits').hidden = true; },
    size() { fit(); },
    step(hud, dt) {
      const r = g.revs(); let news = 0;
      for (let i = 0; i < SLOT.PAGE; i++) { const v = Number(r[i * 3 + 2]); if (v !== revs[i]) { revs[i] = v; had[i] = g.raw(i); news |= 1 << i; } }
      const is = i => news >> i & 1;
      if (news) {
        if (is(SLOT.LINE)) fresh(hud); if (is(SLOT.GOAL)) goal(true); if (is(SLOT.KEYS)) keysText();
        if (is(SLOT.TITLE) && had[SLOT.TITLE]) { title(); show('card', true); cardT = 4.2; } if (is(SLOT.TOAST) && had[SLOT.TOAST]) { toast(); show('toast', true); toastT = 2.4 + $('toast').textContent.length * .07; }
        if (is(SLOT.PICK_A) || is(SLOT.PICK_B)) picks(); if (is(SLOT.PROMPT)) prompt();
      }
      talkStep(dt);
      if (toastT > 0 && (toastT -= dt) <= 0) show('toast', false); if (cardT > 0 && (cardT -= dt) <= 0) show('card', false); if (keysT > 0 && (keysT -= dt) <= 0) { show('keys', false); g.lineChanged(); }
      const choose = hud[18] === 1, c = $('credits'); if ($('choice').hidden === choose) { $('choice').hidden = !choose; mark('choosing', choose); if (choose) { g.input.asked = performance.now(); held = false; if (document.pointerLockElement) document.exitPointerLock(); } else document.activeElement?.blur(); }
      if (hud[25] > 0) { if (c.hidden) { c.hidden = false; c.innerHTML = '<div></div>'; c.firstChild.textContent = CREDITS[set.lang][hud[28] !== 38 ? 0 : hud[14] === 32 ? 2 : hud[14] === 42 ? 3 : 1]; } c.firstChild.style.transform = `translateY(${-(hud[25] - 1) / 40 * (c.clientHeight + c.firstChild.clientHeight)}px)`; } else if (!c.hidden) c.hidden = true;
    },
    raw: i => had[i],
  };
}
