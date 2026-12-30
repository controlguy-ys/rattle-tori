// The title, and the menu with its pages: going on, the journal, settings, chapters and the way out.
import { CHAPTERS, PLACE } from './words.js';
import { CREATURES, DEFAULTS, FLOWERS, PARTS, PLACES, ROAM, bits, hasShard, keepSettings, numberOf, rank, reached, save, set, story } from './state.js';
import { closeLayer, isOpen, land, openLayer } from './layers.js';

const $ = id => document.getElementById(id);
// Makes an element: its kind with classes, what is in it, and what it can do.
function el(kind, inside, more = {}) { const [tag, ...cls] = kind.split('.'), e = document.createElement(tag); if (cls.length) e.className = cls.join(' '); for (const [k, v] of Object.entries(more)) if (k in e && k !== 'role') e[k] = v; else e.setAttribute(k, v); if (inside != null) e.append(...[inside].flat().filter(x => x != null)); return e; }
const art = (box, inside, cls = '') => { const s = el('span.art' + (cls && '.' + cls)); s.setAttribute('aria-hidden', 'true'); s.innerHTML = `<svg viewBox="${box}" preserveAspectRatio="xMidYMax">${inside}</svg>`; return s; };
const LAMP = '<path class="cap" d="M7 9c0-3.5 2-5 5-5s5 1.5 5 5z"/><path class="cap" d="M11 2h2v3h-2z"/><path class="glass" d="M7.5 10h9c0 5-2.5 8.5-4.5 9.5-2-1-4.5-4.5-4.5-9.5z"/>', PAW = '<circle cx="7" cy="11" r="2.3"/><circle cx="17" cy="11" r="2.3"/><circle cx="10" cy="6.5" r="2.3"/><circle cx="14" cy="6.5" r="2.3"/><path d="M12 11.5c3 0 5 2.5 5 4.8 0 1.7-1.2 2.7-2.7 2.7-1 0-1.5-.5-2.3-.5s-1.3.5-2.3.5C8.2 19 7 18 7 16.3c0-2.3 2-4.8 5-4.8z"/>';
const BLOOM = '<path class="stem" d="M20 82C21 64 18 50 20 34"/><path class="leaf" d="M20 62c-8 0-11-5-12-9 6-1 11 2 12 9zM20 56c7 0 10-4 11-8-6-1-10 2-11 8z"/><path class="star" d="M20 6l5 10.5 11.5 1.3-8.6 7.8 2.5 11.3L20 31.2 9.6 36.9l2.5-11.3-8.6-7.8L15 16.5z"/><circle class="heart" cx="20" cy="22" r="4.5"/>';
const HUES = ['#e2574c', '#5b9bd0', '#c98a2b', '#8a5a8c', '#4d8f6b', '#c0608e', '#a9683c', '#5a6bb0'];

export function makeMenu(g) {
  const says = k => g.says(k), sheet = $('sheet'), page = $('page'), chips = $('chips'); let tab = 'rest', sub = {}, fromTitle = false;

  // ---------------------------------------------------------------- names
  // Where en.json knows the title, it decides; so the menu calls a chapter what the game calls it.
  g.titleOf = id => id === ROAM ? says('roam') : set.lang === 'ko' ? CHAPTERS[id]?.[0] ?? '' : g.english(CHAPTERS[id]?.[0]) ?? CHAPTERS[id]?.[1] ?? '';
  const label = id => id === 0 ? says('fall') : id === ROAM ? '' : numberOf(id) ? says('chapter')(numberOf(id)) : says('epilogue');
  const parts = () => PARTS.slice(0, story.three ? PARTS.length : 2).map((ids, i, all) => ({ name: says('parts')[i], ids: i === all.length - 1 ? [...ids, ROAM] : ids })), partOf = id => Math.max(0, parts().findIndex(p => p.ids.includes(id)));

  // ---------------------------------------------------------------- a question with two answers
  let answer = null;
  g.ask = (text, yes) => new Promise(done => {
    $('askText').textContent = text; $('askYes').textContent = yes; answer = v => { answer = null; closeLayer($('ask')); done(v); };
    openLayer($('ask'), { back: () => answer?.(false), first: $('askNo') });
  });
  $('askYes').onclick = () => answer?.(true); $('askNo').onclick = () => answer?.(false);

  // ---------------------------------------------------------------- settings
  const options = (...list) => () => list.map(([v, k]) => [v, typeof k === 'string' ? says(k) : k()]);
  const SETTINGS = {
    sound: [{ k: 'music', to: 100 }, { k: 'fx', to: 100 }],
    picture: [
      { k: 'engine', name: 'engine', of: options(['rays', 'rays'], ['classic', 'classic']), get: () => g.rays ? 'rays' : 'classic', put: v => g.changeEngine(v === 'rays'), when: () => !!navigator.gpu },
      { k: 'lens', name: 'view', of: () => says('lens').map((s, i) => [i, s]), get: () => g.lensAt(), put: v => g.lens(v), when: () => g.rays }, { k: 'quality', of: options(['auto', 'auto'], ['432', 'low'], ['576', 'mid'], ['720', 'high'], ['1008', 'best']) }, { k: 'fps' },
      { k: 'fullScreen', name: 'full', get: () => !!document.fullscreenElement, put: v => g.full(v), when: () => document.fullscreenEnabled },
    ],
    controls: [{ k: 'look', from: 20, to: 200, by: 10 }, { k: 'lead', when: () => g.canAssist && g.fingers() }, { k: 'invertX' }, { k: 'invert' }, { k: 'rumble' }, { k: 'lefty' }],
    text: [{ k: 'lang', name: 'language', of: () => [['en', 'English'], ['ko', '한국어']], put: v => g.setLang(v) }, { k: 'size', of: options([1, 'size1'], [2, 'size2'], [3, 'size3']) }, { k: 'pace', of: options(['slow', 'slow'], ['normal', 'normal'], ['fast', 'fast'], ['instant', 'instant']) }, { k: 'auto', name: 'autoLines' }],
    comfort: [{ k: 'shake', when: () => g.canAssist }, { k: 'soft' }, { k: 'assist', when: () => g.canAssist }],
  };
  const KINDS = Object.entries(SETTINGS).flatMap(([, rows]) => rows).filter(r => r.k in DEFAULTS);
  function change(r, v) { if (r.put) r.put(v); else { set[r.k] = v; keepSettings(); g.apply(r.k); } }
  function row(r) {
    const name = says(r.name ?? r.k), get = r.get ?? (() => set[r.k]), id = 'set-' + r.k;
    if (r.to) {
      const i = el('input', null, { type: 'range', min: r.from ?? 0, max: r.to, step: r.by ?? 5, value: get(), id }), out = el('output', String(get())), fill = () => { out.textContent = i.value; i.style.setProperty('--v', (i.value - i.min) / (i.max - i.min)); };
      i.oninput = () => { change(r, +i.value); fill(); }; i.adjust = d => { i.value = +i.value + d * i.step; i.oninput(); }; fill(); return el('label.row', [el('span.name', name), i, out]);
    }
    if (r.of) {
      const list = r.of(), out = el('output', ''), box = el('div.pick', null, { tabIndex: 0, role: 'spinbutton', 'aria-label': name, id }); let at = Math.max(0, list.findIndex(([v]) => v === get()));
      const show = () => { out.textContent = list[at][1]; box.setAttribute('aria-valuetext', list[at][1]); box.firstElementChild?.classList.toggle('end', at === 0); box.lastElementChild?.classList.toggle('end', at === list.length - 1); };
      box.adjust = (d, round) => { const n = round ? (at + d + list.length) % list.length : Math.max(0, Math.min(list.length - 1, at + d)); if (n === at) return; at = n; show(); change(r, list[at][0]); };
      const b = (c, d, i) => { const e = el('button.' + c, null, { tabIndex: -1, 'aria-label': says(d < 0 ? 'less' : 'more'), onclick: ev => { ev.stopPropagation(); box.focus(); box.adjust(d); } }); e.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${i}"/></svg>`; return e; };
      box.append(b('less', -1, 'M15 5v14l-8-7z'), out, b('more', 1, 'M9 5v14l8-7z')); box.onkeydown = e => { if (e.code === 'Enter' || e.code === 'Space') { e.preventDefault(); if (!e.repeat) box.adjust(1, true); } }; out.onclick = () => { box.focus(); box.adjust(1, true); }; show(); return el('div.row', [el('span.name', name), box]);
    }
    const b = el('button.row.switch', [el('span.name', name), el('i', '')], { role: 'switch', id }), show = () => b.setAttribute('aria-checked', !!get()); b.onclick = () => { change(r, !get()); setTimeout(show, 60); show(); }; b.adjust = (d, turn) => { if (turn || !!get() !== d > 0) b.onclick(); }; show(); return b;
  }
  async function reset() {
    if (!await g.ask(says('askReset'), says('reset'))) return;
    // The language and the renderer stay: one would leave the player lost, the other loads the page anew.
    for (const r of KINDS) if (!['lang', 'rays'].includes(r.k)) set[r.k] = DEFAULTS[r.k]; keepSettings(); for (const r of KINDS) if (r.k !== 'lang') g.apply(r.k); if (g.rays) g.lens(0); draw(); if ($('reset')) land($('reset'));
  }
  function settings(kind) { return [el('div.rows.scroll', SETTINGS[kind].filter(r => !r.when || r.when()).map(row)), el('button.plain', says('reset'), { id: 'reset', onclick: reset })]; }

  // ---------------------------------------------------------------- the journal
  const isTo = (n, all) => el('span.tally', `${n} / ${all}`);
  function spread(left, start) {
    const right = el('div.leaf.read'), read = (...x) => { right.replaceChildren(tally, ...x); right.scrollTop = 0; }; const [tally, e, first] = left(read); if (first) first(); else read(...start); return el('div.spread', [el('div.leaf.scroll', e), right]);
  }
  const listen = (b, f) => { b.onclick = b.onfocus = () => { for (const o of page.querySelectorAll('.at')) o.classList.remove('at'); b.classList.add('at'); f(); }; return () => { b.classList.add('at'); f(); }; };
  function memories() {
    let k = 0, n = 0, first = null; const all = story.shards;
    return spread(read => {
      const groups = PLACES.map(([place, count]) => {
        const row = []; for (let i = 0; i < count && k < all; i++, k++) {
          const id = k; if (!hasShard(id)) { row.push(el('span.slot', art('0 0 24 24', '<path d="M12 2l7 10-7 10-7-10z"/>'), { title: says('unknown') })); continue; } n++;
          const name = PLACE[set.lang][place], b = el('button.slot.found', art('0 0 24 24', '<path d="M12 2l7 10-7 10-7-10z"/><path class="shine" d="M12 2l7 10H5z"/>'), { 'aria-label': `${name} ${i + 1}` });
          const go = listen(b, () => { const t = g.page(0, id) || g.tell(save.tales[id] ?? ''); read(el('h3', name), el('p.said', t || '…')); }); first ??= go; row.push(b);
        } return row.length ? el('section', [el('h3', PLACE[set.lang][place]), el('div.slots', row)]) : null;
      }).filter(Boolean); return [isTo(n, all), el('div.places', groups), first];
    }, [art('0 0 24 24', '<path d="M12 2l7 10-7 10-7-10z"/>', 'big'), el('p.none', says('unknown'))]);
  }
  function creatures() {
    let first = null; return spread(read => {
      const list = Array.from({ length: CREATURES }, (_, i) => {
        if (!(save.pets >> i & 1)) return el('span.pet', '?', { title: says('unknown') }); const name = g.page(1, i), b = el('button.pet.found', [art('0 0 24 24', PAW), el('span', name)]); b.style.setProperty('--c', HUES[i % HUES.length]);
        const go = listen(b, () => { const a = art('0 0 24 24', PAW, 'big'); a.style.setProperty('--c', HUES[i % HUES.length]); read(a, el('h3', name), el('p.said', g.page(2, i))); }); first ??= go; return b;
      }); return [isTo(bits(save.pets), CREATURES), el('div.pets', list), first];
    }, [el('span.art.big', '?'), el('p.none', says('unknown'))]);
  }
  function flowers() {
    const bed = Array.from({ length: FLOWERS }, (_, i) => { const on = save.flowers >> i & 1, f = art('0 0 40 80', on ? BLOOM : '<path class="stem" d="M20 80v-9"/><path class="leaf" d="M20 72c-5 0-7-3-7-6 4 0 7 2 7 6zM20 72c5 0 7-3 7-6-4 0-7 2-7 6z"/>', on ? 'on' : 'off'); f.style.cssText = `--c:${['#ffc64f', '#f7a8c4', '#fff3da', '#9fc4ea'][i % 4]};--h:${[0, 9, 4, 14, 6, 11][i % 6]}%`; return f; });
    return el('div.meadow', [isTo(bits(save.flowers), FLOWERS), el('div.bed', bed, { role: 'img', 'aria-label': `${says('flowers')} ${bits(save.flowers)} / ${FLOWERS}` })]);
  }
  const time = s => says('hours')(Math.floor(s / 3600), Math.floor(s / 60) % 60);
  function journey() {
    const now = rank(save.best), totals = [[says('played'), time(save.time)], [says('shards'), `${bits(save.shards) + bits(save.shards2)} / ${story.shards}`], ...g.hasPage ? [[says('creatures'), `${bits(save.pets)} / ${CREATURES}`], [says('flowers'), `${bits(save.flowers)} / ${FLOWERS}`]] : []];
    const lamp = id => { const r = rank(id), state = r < now || save.best === ROAM ? 'done' : r === now ? 'now' : 'dark', t = save.times[id] ?? 0, name = state === 'dark' ? '' : g.titleOf(id); return el('li.' + state, [art('0 0 24 24', LAMP), el('b', numberOf(id) ? String(numberOf(id)) : ''), el('span', t >= 60 ? time(t) : '')], { title: name, 'aria-label': `${label(id)} ${name}` }); };
    return el('div.scroll.journey', [el('dl', totals.flatMap(([a, b]) => el('div', [el('dt', a), el('dd', b)]))), ...parts().map(p => el('section', [el('h3', p.name), el('ol.lamps', p.ids.filter(id => id !== ROAM).map(lamp))]))]);
  }

  // ---------------------------------------------------------------- chapters
  function chapters(i) {
    const here = g.playing ? g.chapter() : save.chapter, ids = parts()[i].ids.filter(reached);
    return el('div.scroll.chapters', ids.map(id => { const b = el('button.chapter', [el('small', label(id)), el('span', g.titleOf(id))]); if (id === here) { b.setAttribute('aria-current', 'true'); b.title = says('here'); b.append(art('0 0 24 24', LAMP)); } b.onclick = () => g.go(id); return b; }));
  }

  // ---------------------------------------------------------------- the pages
  const PAGES = {
    rest: { draw() {
      const id = g.chapter(), goal = g.talk.raw(2), b = (id, k, f, cls = '') => el('button' + cls, says(k), { id, onclick: f });
      return el('div.rest', [el('p.where', id === 21 ? says('garden') : label(id)), el('h2', id === 21 ? '' : g.titleOf(id)), goal ? el('p.goal', g.tell(goal)) : null, el('div.do', [b('back', 'back', () => { g.pause(false); g.input.grab(); }, '.main'), b('toPhoto', 'photo', () => { g.pause(false); g.photo.enter(); }), b('toLog', 'log', () => g.log.show()), document.fullscreenEnabled ? b('full', document.fullscreenElement ? 'window' : 'full', () => g.full(!document.fullscreenElement)) : null])]);
    }, first: () => $('back') },
    journal: { subs: () => ['memories', ...g.hasPage ? ['creatures', 'flowers'] : [], 'journey'].map(k => [k, says(k)]), draw: k => ({ memories, creatures, flowers, journey })[k]() },
    settings: { subs: () => ['sound', 'picture', 'controls', 'text', 'comfort'].map(k => [k, says(k)]), draw: k => settings(k) },
    chapters: { subs: () => parts().map((p, i) => [String(i), p.name]).filter(([i]) => parts()[i].ids.some(reached)), start: () => String(partOf(g.playing ? g.chapter() : save.chapter)), draw: k => chapters(+k) },
    quit: { draw: () => el('div.rest', [el('p.where', label(save.chapter)), el('h2', g.titleOf(save.chapter)), el('p.goal', says('saved')), el('div.do', el('button.main', says('quit'), { id: 'quit', onclick: () => g.quit() }))]) },
  };
  const subs = () => PAGES[tab].subs?.() ?? [];
  function draw() {
    const p = PAGES[tab], list = subs(); let at = sub[tab] ?? p.start?.(); if (!list.some(([k]) => k === at)) at = list[0]?.[0]; sub[tab] = at;
    for (const b of $('tabs').children) { const on = b.dataset.tab === tab; b.setAttribute('aria-selected', on); b.hidden = fromTitle && ['rest', 'quit'].includes(b.dataset.tab) || b.dataset.tab !== 'settings' && fromTitle && !(save.best > 0); }
    chips.hidden = !list.length; chips.replaceChildren(...list.map(([k, s]) => el('button', s, { role: 'tab', 'aria-selected': k === at, 'data-sub': k, onclick: () => pick(k), onfocus: () => { if (sub[tab] !== k) pick(k); } })));
    $('paper').dataset.name = says({ rest: 'resume', journal: 'journal', settings: 'settings', chapters: 'chapters', quit: 'quit' }[tab]); page.dataset.page = tab; page.replaceChildren(...[p.draw(at)].flat());
  }
  function pick(k) { if (sub[tab] === k) return; const had = chips.contains(document.activeElement); sub[tab] = k; for (const b of chips.children) b.setAttribute('aria-selected', b.dataset.sub === k); page.replaceChildren(...[PAGES[tab].draw(k)].flat()); if (!had) land(chips.querySelector('[aria-selected=true]')); }
  function turn(t) { if (t === tab) return; tab = t; if (t === 'chapters') delete sub.chapters; draw(); }
  // Shoulder buttons and Q and E turn the big pages, the triggers the small ones.
  function by(d, small) { const list = small ? [...chips.children] : [...$('tabs').children].filter(b => !b.hidden), i = list.findIndex(b => b.getAttribute('aria-selected') === 'true'), b = list[(i + d + list.length) % list.length]; if (!b) return; if (small) { pick(b.dataset.sub); land(b); } else { turn(b.dataset.tab); land(page.querySelector('.main') ?? b); } }
  for (const b of $('tabs').children) { b.onfocus = () => turn(b.dataset.tab); b.onclick = () => turn(b.dataset.tab); }
  const shut = () => { if (fromTitle) closeLayer(sheet); else { g.pause(false); g.input.grab(); } }; $('shut').onclick = shut;

  // ---------------------------------------------------------------- the title
  const go = $('go');
  function title() {
    const seen = save.best > 0; go.disabled = false; go.replaceChildren(el('span', says(seen ? 'resume' : 'start')), ...seen ? [el('small', [label(save.chapter), g.titleOf(save.chapter)].filter(Boolean).join(' · '))] : []);
    for (const id of ['fresh', 'toChapters', 'toJournal']) $(id).hidden = !seen; $('toSettings').hidden = false; $('garden').hidden = !g.rays;
  }
  go.onclick = () => g.go(save.best > 0 ? save.chapter : 0); $('garden').onclick = () => g.go(21); $('fresh').onclick = async () => { if (await g.ask(says('askFresh'), says('fresh'))) g.go(0); };
  for (const [id, t] of [['toChapters', 'chapters'], ['toJournal', 'journal'], ['toSettings', 'settings']]) $(id).onclick = () => menu.open(t, true);

  const menu = {
    title, get isOpen() { return isOpen(sheet); },
    open(t = 'rest', title = false) { fromTitle = title; tab = t; delete sub.chapters; draw(); openLayer(sheet, { back: shut, tab: by, first: () => title ? chips.querySelector('[aria-selected=true]') : $('back') }); },
    close() { if (isOpen($('ask'))) answer?.(false); closeLayer(sheet); },
    // Says the page that is open again, in another language or after something changed.
    refresh() { if (!isOpen(sheet)) return; const id = document.activeElement?.id; draw(); if (id && $(id)) land($(id)); },
  };
  document.addEventListener('fullscreenchange', () => menu.refresh());
  return menu;
}
