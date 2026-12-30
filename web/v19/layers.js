// Panels that lie over the game, one above the other, and how to walk through them with arrows or a gamepad.
export const calm = matchMedia('(prefers-reduced-motion: reduce)');
export const anim = (e, frames, ms = 260, more = {}) => calm.matches ? null : e.animate(frames, { duration: ms, easing: 'cubic-bezier(.2,.8,.3,1)', ...more });

const stack = [];
export const top = () => stack.at(-1);
export const isOpen = e => stack.some(l => l.el === e);
// back: what Esc and the gamepad's B do. first: what gets the focus. tab: turns the pages. scroll: what the arrows move.
export function openLayer(el, { back, first, tab, scroll, closed } = {}) {
  if (isOpen(el)) return;
  stack.push({ el, back, tab, scroll, closed, from: document.activeElement }); el.hidden = false; behind();
  anim(el, [{ opacity: 0 }, { opacity: 1 }], 180); const f = typeof first === 'function' ? first() : first; if (f) land(f);
}
export function closeLayer(el) {
  const i = stack.findIndex(l => l.el === el); if (i < 0) return;
  const [l] = stack.splice(i, 1); if (el.contains(document.activeElement)) document.activeElement.blur(); el.hidden = true; behind(); l.closed?.();
  const under = top()?.el ?? document.querySelector('#title:not(.off)'); if (l.from?.isConnected && under?.contains(l.from)) land(l.from);
}
// Only the topmost panel can be reached.
const behind = () => stack.forEach((l, i) => { l.el.inert = i < stack.length - 1; });

const seen = e => !e.disabled && e.tabIndex >= 0 && e.getClientRects().length > 0 && !e.closest('[inert]');
const within = root => [...root.querySelectorAll('button, input, [tabindex="0"]')].filter(seen);
// A page that a gamepad plays may not have the browser's focus, so the place is marked here as well.
let lit = null;
export function land(e) { lit?.classList.remove('lit'); lit = e; e.classList.add('lit'); e.focus({ preventScroll: true }); }
const focus = e => { land(e); e.scrollIntoView({ block: 'nearest', behavior: calm.matches ? 'auto' : 'smooth' }); };
// The nearest one that way. What lies sideways counts for more than what lies far.
function walk(root, dx, dy) {
  const all = within(root), at = document.activeElement; if (!all.length) return;
  if (!root.contains(at) || !seen(at)) { focus(all.find(e => 'first' in e.dataset) ?? all[0]); return; }
  const a = at.getBoundingClientRect(); let best = null, least = Infinity;
  for (const e of all) {
    if (e === at || e.contains(at) || at.contains(e)) continue; const b = e.getBoundingClientRect();
    // Going up and down does not stray into tabs that stand beside.
    const row = dy && e.closest('[role=tablist]'); if (row && !row.contains(at)) { const r = row.getBoundingClientRect(); if (r.right < a.left || r.left > a.right) continue; }
    const ahead = dx ? dx * (b.left + b.right - a.left - a.right) / 2 : dy * (b.top + b.bottom - a.top - a.bottom) / 2;
    const gap = dx > 0 ? b.left - a.right : dx < 0 ? a.left - b.right : dy > 0 ? b.top - a.bottom : a.top - b.bottom;
    if (ahead < 4 || gap < -.15 * Math.min(dx ? a.width : a.height, dx ? b.width : b.height)) continue;
    const off = dx ? Math.max(0, b.top - a.bottom, a.top - b.bottom) : Math.max(0, b.left - a.right, a.left - b.right), mid = Math.abs(dx ? b.top + b.bottom - a.top - a.bottom : b.left + b.right - a.left - a.right) / 2;
    const far = Math.max(0, gap) + off * 3 + mid * .3; if (far < least) { least = far; best = e; }
  }
  // Coming to a row of tabs from outside, the one that is open is the one to land on.
  const tabs = best?.closest('[role=tablist]'); if (tabs && !tabs.contains(at)) best = tabs.querySelector('[aria-selected=true]') ?? best;
  // And coming into a page, the place where one was, or the first.
  const page = best?.closest('[data-enter]'); if (page && !page.contains(at)) best = page.querySelector('.at, [aria-current], .main') ?? all.find(e => page.contains(e)) ?? best;
  if (best) focus(best);
}
// One step of an arrow or a stick. Settings take left and right for themselves.
export function step(root, dx, dy, l = top()) {
  const at = document.activeElement;
  if (dx && root.contains(at) && at.adjust) { at.adjust(dx); return; }
  if (dy && l?.scroll && l.el === root) { l.scroll.scrollBy({ top: dy * 90, behavior: calm.matches ? 'auto' : 'smooth' }); return; }
  walk(root, dx, dy);
}
const ARROWS = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };
// What a key does in a panel. Enter and Space press the button that has the focus, as in any page.
export function layerKey(e, root = top()?.el, l = top()) {
  const a = ARROWS[e.code], s = l?.scroll;
  if (a) { e.preventDefault(); step(root, ...a, l); }
  else if (e.code === 'Escape') { if (l?.back && !e.repeat) { e.preventDefault(); l.back(); } }
  else if (s && ['PageUp', 'PageDown', 'Home', 'End'].includes(e.code)) { e.preventDefault(); if (e.code === 'Home') s.scrollTop = 0; else if (e.code === 'End') s.scrollTop = s.scrollHeight; else s.scrollBy(0, (e.code === 'PageUp' ? -1 : 1) * s.clientHeight * .85); }
  else if (e.code === 'Tab') { const all = within(root), i = all.indexOf(document.activeElement); e.preventDefault(); if (all.length) focus(all[(i + (e.shiftKey ? -1 : 1) + all.length) % all.length]); }
}
