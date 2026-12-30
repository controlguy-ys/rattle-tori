// Photo mode: the world stands still, and the camera goes where the player likes.
import { PHOTO_HELP, forPad } from './words.js';
import { set, steers } from './state.js';
import { PAD } from './input.js';

const $ = id => document.getElementById(id);
const FILTERS = { none: '', lamp: 'sepia(.28) saturate(1.35) contrast(1.04) brightness(1.03) hue-rotate(-8deg)', moon: 'url(#moonlight) contrast(1.06)', letter: 'sepia(.72) contrast(.94) brightness(1.05)', ink: 'grayscale(1) contrast(1.22) brightness(1.04)', dream: 'brightness(1.1) contrast(.86) saturate(1.38)' };
const NAMES = Object.keys(FILTERS), REACH = 25, clamp = (v, a, b) => Math.max(a, Math.min(b, v));

// g.eye() is the camera in the picture's data: where it is, right, up and forward, and how long the lens is.
export function makePhoto(g) {
  const stage = $('stage'), hint = $('photoHint'), held = { up: 0, down: 0 }, fingers = new Map();
  const p = { on: false }; let at = [0, 0, 0], vel = [0, 0, 0], yaw = 0, pitch = 0, lens = 1, wantLens = 1, base = null, moved = false, filter = 0, frame = false, hintT = 0, bareT = 0, spread = 0, dragged = 0, looked = 0;
  const help = () => { const d = g.input.device, h = PHOTO_HELP[set.lang]; hint.innerHTML = d === 'touch' ? h.touch : d === 'pad' ? forPad(h.pad, g.input.maker) : h.keys; };
  const showHint = () => { help(); hint.classList.add('on'); hintT = 6; };
  const look = () => { const [x, y, z] = at; g.call('look', x * 100, y * 100, z * 100, yaw * 100, pitch * 100, -1); aim(); };
  // The numbers above are rounded to hundredths, which is too coarse for a slow turn. The picture gets the exact ones.
  function aim() { const e = g.eye(), c = Math.cos(pitch), d = [Math.sin(yaw) * c, Math.sin(pitch), Math.cos(yaw) * c], r = [Math.cos(yaw), 0, -Math.sin(yaw)]; e.set([...at, ...r, d[1] * r[2] - d[2] * r[1], d[2] * r[0] - d[0] * r[2], d[0] * r[1] - d[1] * r[0], ...d, base.lens * lens]); }
  const canvas = () => $('rays').hidden ? $('view') : $('rays');
  function useFilter(i) { filter = (i + NAMES.length) % NAMES.length; canvas().style.filter = FILTERS[NAMES[filter]]; $('fName').textContent = g.says('filters')[NAMES[filter]]; }
  function useFrame(on) { frame = on; $('photoFrame').hidden = !on; $('fFrame').setAttribute('aria-pressed', on); }
  const bare = on => { stage.classList.toggle('bare', on); if (!on) bareT = 0; };

  p.enter = () => {
    if (p.on || !['play', 'panel'].includes(g.mode()) || !g.playing || !$('choice').hidden || !$('credits').hidden) return false;
    p.on = true; g.input.letGo(); if (document.pointerLockElement) document.exitPointerLock(); const e = [...g.eye()]; base = { eye: e.slice(0, 3), lens: e[12] > .3 && e[12] < 3 ? e[12] : .95 };
    at = e.slice(0, 3); yaw = Math.atan2(e[9], e[11]); pitch = Math.asin(clamp(e[10], -1, 1)); base.yaw = yaw; base.pitch = pitch; vel = [0, 0, 0]; lens = wantLens = 1; moved = true; fingers.clear(); held.up = held.down = 0; looked = 0;
    stage.classList.add('photo'); $('photo').hidden = false; bare(false); useFilter(filter); useFrame(frame); showHint(); return true;
  };
  p.exit = () => {
    if (!p.on) return; p.on = false; stage.classList.remove('photo', 'bare'); $('photo').hidden = true; $('photoFrame').hidden = true; canvas().style.filter = ''; fingers.clear(); g.input.letGo();
    // While riding, the game moves the camera on from where it is; elsewhere it finds its place anew when there is none.
    const [x, y, z] = steers(g.scene) ? base.eye : [0, 0, 0]; g.call('look', x * 100, y * 100, z * 100, base.yaw * 100, base.pitch * 100, -1); g.input.forget(); g.input.grab();
  };
  p.shoot = () => { const f = $('flash'); f.hidden = false; const a = f.animate([{ opacity: set.soft ? .3 : .9 }, { opacity: 0 }], { duration: set.soft ? 700 : 420, easing: 'ease-out' }); a.onfinish = () => { f.hidden = true; }; g.sound(43); g.input.shake(.2, .5, 60); if (!stage.classList.contains('bare')) { bare(true); bareT = 2.2; } };

  const turn = (dx, dy) => { const k = .0036 / lens; yaw += dx * k * (set.invertX ? -1 : 1); pitch = clamp(pitch - dy * k * (set.invert ? -1 : 1), -1.45, 1.45); moved = true; };
  const zoom = k => { wantLens = clamp(wantLens * k, .72, 5); };
  p.key = c => {
    if (c === 'Escape' && stage.classList.contains('bare')) { bare(false); return; } if (c === 'Escape' || c === 'KeyP') { p.exit(); return; }
    if (c === 'Space' || c === 'Enter') p.shoot(); else if (c === 'KeyH') bare(!stage.classList.contains('bare') || bareT > 0); else if (c === 'KeyG') useFrame(!frame); else if (c === 'KeyF') useFilter(filter + 1); else if (/^Digit[1-6]$/.test(c)) useFilter(+c[5] - 1);
  };
  let padNow = 0; const heldPad = i => padNow >> i & 1;
  p.pad = P => {
    padNow = P.now; const on = i => P.hit >> i & 1; if (on(PAD.B)) { if (stage.classList.contains('bare')) bare(false); else p.exit(); return; } if (on(PAD.MENU)) { p.exit(); return; }
    if (on(PAD.A)) p.shoot(); if (on(PAD.Y)) bare(!stage.classList.contains('bare') || bareT > 0); if (on(PAD.X)) useFrame(!frame); if (on(PAD.LEFT)) useFilter(filter - 1); if (on(PAD.RIGHT)) useFilter(filter + 1);
  };
  // For each picture. The world itself does not move on.
  p.step = (dt, q) => {
    const keys = g.input.keys, P = g.input.pad, k = c => keys.has(c) ? 1 : 0, quick = k('ShiftLeft') || k('ShiftRight') ? 2.6 : 1;
    if (hintT > 0 && (hintT -= dt) <= 0) hint.classList.remove('on'); if (bareT > 0 && (bareT -= dt) <= 0) bare(false);
    const ax = k('ArrowRight') - k('ArrowLeft') + P.lx, ay = k('ArrowUp') - k('ArrowDown') + P.ly; if (ax || ay) turn(ax * dt * 420, -ay * dt * 300);
    const z = k('Equal') + k('NumpadAdd') - k('Minus') - k('NumpadSubtract') + (g.input.device === 'pad' ? heldPad(PAD.RB) - heldPad(PAD.LB) : 0); if (z) zoom(Math.exp(z * dt * 1.4)); if (Math.abs(wantLens - lens) > .0005) { lens += (wantLens - lens) * (1 - Math.exp(-dt * 12)); moved = true; }
    const lift = g.input.device === 'pad' ? heldPad(PAD.RT) - heldPad(PAD.LT) : 0, sx = k('KeyD') - k('KeyA') + g.input.stick[0] + P.x, sz = k('KeyW') - k('KeyS') + g.input.stick[1] + P.y, sy = k('KeyE') - k('KeyQ') + held.up - held.down + lift, v = 4.6 * quick / Math.sqrt(lens), c = Math.cos(pitch);
    const want = [(Math.cos(yaw) * sx + Math.sin(yaw) * c * sz) * v, (sy + Math.sin(pitch) * sz) * v, (-Math.sin(yaw) * sx + Math.cos(yaw) * c * sz) * v], s = 1 - Math.exp(-dt * 9); for (let i = 0; i < 3; i++) { vel[i] += (want[i] - vel[i]) * s; if (Math.abs(vel[i]) < .002) vel[i] = 0; if (vel[i]) { at[i] += vel[i] * dt; moved = true; } }
    if (moved) {
      // Not far from the robot, and not into the ground.
      const d = [at[0] - q[32], at[1] - q[33] - 1, at[2] - q[34]], l = Math.hypot(...d); if (l > REACH) for (let i = 0; i < 3; i++) at[i] -= d[i] * (1 - REACH / l);
      const low = g.call('ground', at[0] * 100, at[2] * 100) / 100; if (low > -900 && at[1] < low + .3 && at[1] > low - 2.5) at[1] = low + .3; look(); moved = false; looked = 0;
    } else if (++looked < 3) aim();
  };
  p.speak = () => { useFilter(filter); if (!p.on) { canvas().style.filter = ''; $('photoFrame').hidden = true; } help(); };
  p.deviceChanged = () => { if (p.on) showHint(); };
  p.state = () => ({ on: p.on, at: [...at], yaw, pitch, lens, filter: NAMES[filter], frame, bare: stage.classList.contains('bare') });

  stage.addEventListener('pointerdown', e => { if (!p.on || e.target.closest('button, #stick')) return; fingers.set(e.pointerId, [e.clientX, e.clientY]); dragged = 0; spread = 0; try { stage.setPointerCapture(e.pointerId); } catch { /* gone already */ } });
  stage.addEventListener('pointermove', e => {
    const f = p.on && fingers.get(e.pointerId); if (!f) return; const dx = e.clientX - f[0], dy = e.clientY - f[1]; f[0] = e.clientX; f[1] = e.clientY; dragged += Math.abs(dx) + Math.abs(dy);
    if (fingers.size === 1) turn(dx * (e.pointerType === 'touch' ? 1.3 : 1), dy * (e.pointerType === 'touch' ? 1.3 : 1)); else { const [a, b] = [...fingers.values()], l = Math.hypot(a[0] - b[0], a[1] - b[1]); if (spread) zoom(l / spread); spread = l; }
  });
  for (const n of ['pointerup', 'pointercancel']) stage.addEventListener(n, e => { if (!fingers.delete(e.pointerId) || !p.on) return; spread = 0; if (dragged < 8 && !fingers.size && stage.classList.contains('bare')) bare(false); });
  stage.addEventListener('wheel', e => { if (p.on) { e.preventDefault(); zoom(Math.exp(-Math.sign(e.deltaY) * Math.min(.22, Math.abs(e.deltaY) * .0016))); } }, { passive: false });
  for (const [id, k] of [['pUp', 'up'], ['pDown', 'down']]) { const b = $(id); b.addEventListener('pointerdown', e => { e.preventDefault(); try { b.setPointerCapture(e.pointerId); } catch { /* gone already */ } held[k] = 1; }); for (const n of ['pointerup', 'pointercancel']) b.addEventListener(n, () => { held[k] = 0; }); }
  $('fLess').onclick = () => useFilter(filter - 1); $('fMore').onclick = () => useFilter(filter + 1); $('fFrame').onclick = () => useFrame(!frame); $('fHide').onclick = () => bare(true); $('fShoot').onclick = () => p.shoot(); $('fClose').onclick = () => p.exit(); $('photoGo').onclick = () => p.enter();
  return p;
}
