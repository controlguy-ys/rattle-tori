// The numbers and marks around the picture. Nothing is written to the page unless it changed.
import { hides, rhythm, story } from './state.js';
import { anim } from './layers.js';

const $ = id => document.getElementById(id);
const DRAW = new Map();
// Writes a style or a text once.
function put(e, k, v) { let had = DRAW.get(e); if (!had) DRAW.set(e, had = {}); if (had[k] === v) return false; had[k] = v; if (k === 'text') e.textContent = v; else if (k.startsWith('.')) e.classList.toggle(k.slice(1), v); else if (k === 'hidden') e.hidden = v; else if (k.startsWith('--')) e.style.setProperty(k, v); else e.style[k] = v; return true; }

export function makeHud(g) {
  const stage = $('stage'), bars = $('bars'), danger = $('danger'), gauge = $('gauge'), marker = $('marker'), arrow = marker.firstElementChild, far = marker.lastElementChild, mark = $('saved');
  let seeds = -1, shards = -1, w = 1, h = 1, floor = 0, savedT = 0, alpha = 0, frames = 0, countAt = 0;
  const pop = e => anim(e, [{ scale: 1 }, { scale: 1.32, color: '#ffc64f' }, { scale: 1 }], 420);
  const hud = {
    // Where the marker may go: not over the line that is being said, nor over a hint.
    measure() { w = stage.clientWidth; h = stage.clientHeight; const l = $('line'), k = $('keys'); floor = Math.min(l.hidden ? h : l.getBoundingClientRect().top, k.classList.contains('on') && k.offsetHeight ? k.getBoundingClientRect().top : h); },
    saved() { mark.classList.add('on'); savedT = 1.7; },
    // Before another chapter: no pop for numbers that were there already.
    reset() { seeds = shards = -1; savedT = 0; mark.classList.remove('on'); },
    clear() { for (const e of [bars, danger]) { put(e, '--b', '0'); put(e, 'opacity', '0'); } },
    frame(now) { const e = $('fps'); if (e.hidden) { frames = 0; countAt = now; return; } if (now - countAt > 500) { put(e, 'text', `${Math.round((g.shown() - frames) / (now - countAt) * 1000)} FPS · ${g.engine()}`); frames = g.shown(); countAt = now; } },
    step(q, dt) {
      const cut = q[23] === 1 || q[25] > 0, quiet = q[61] === 1, talk = g.talk.waits();
      put(stage, '.cut', cut); put(stage, '.quiet', quiet); put(stage, '.talking', talk); put(stage, '.resting', q[58] === 1); put(stage, '.falling', q[28] === 1);
      put(bars, '--b', q[5].toFixed(3)); put(danger, 'opacity', Math.min(1, q[4]).toFixed(2));
      if (put(gauge, '--v', Math.max(0, Math.round(q[0]) / 100))) gauge.setAttribute('aria-valuenow', Math.round(q[0])); put(gauge, '.low', q[0] < 35);
      if (q[59] > 0) story.shards = q[59]; if (q[1] !== seeds) { put($('seeds').lastElementChild, 'text', String(q[1])); if (seeds >= 0 && q[1] > seeds) pop($('seeds')); seeds = q[1]; }
      if (q[2] !== shards) { if (shards >= 0 && q[2] > shards) pop($('shards')); shards = q[2]; } put($('shards').lastElementChild, 'text', `${q[2]}/${story.shards}`);
      put($('goalCount'), 'text', q[8] > 0 ? `${q[7]} / ${q[8]}` : ''); put($('goalBar'), 'hidden', q[3] < 0 || q[28] === 0); put($('goalBar'), '--v', q[3].toFixed(3));
      if (savedT > 0 && (savedT -= dt) <= 0) mark.classList.remove('on');
      // The marker fades near its place, and steps aside while someone talks.
      const near = q[13] - 2.4, to = q[12] === 1 && near > 0 && !cut && !quiet && !talk ? Math.min(1, near / 3.5) : 0; alpha += (to - alpha) * (1 - Math.exp(-dt * 12)); if (Math.abs(to - alpha) < .01) alpha = to; put(marker, 'opacity', alpha.toFixed(2));
      if (alpha > 0 && q[12] === 1) {
        let a = q[10] * h / 2, b = -q[11] * h / 2; if (q[15] < 0) { a = -a; b = Math.abs(b) + h; } const touch = g.input.device === 'touch', left = touch && w > h ? 220 : Math.min(54, w * .11), high = Math.min(110, h * .24), low = touch && w <= h ? 316 : Math.min(92, h * .2), my = (high - low) / 2, lx = w / 2 - left, ly = h / 2 - (high + low) / 2; b -= my;
        const k = Math.max(Math.abs(a) / lx, Math.abs(b) / ly), edge = k > 1; if (edge) { a /= k; b /= k; } const x = w / 2 + a, y = Math.min(h / 2 + b + my, floor - 46);
        put(marker, 'transform', `translate(${x.toFixed(1)}px, ${y.toFixed(1)}px)`); put(marker, '.edge', edge); if (edge) put(arrow, '--a', Math.round(Math.atan2(b, a) * 180 / Math.PI - 45) + 'deg'); put(far, 'text', Math.round(q[13]) + 'm');
      }
      put($('tPulse'), 'hidden', !(q[6] & 2)); put($('tDim'), 'hidden', !(q[6] & 4) && !hides(q[28])); put(stage, '.beat', rhythm(q[28])); put(stage, '.hiding', hides(q[28]));
    },
  };
  addEventListener('resize', () => { hud.measure(); g.talk.fit(); hud.measure(); });
  return hud;
}
