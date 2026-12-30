// Keys, mouse, fingers and gamepads, gathered into one stick, one look and the game's button bits.
import { set, steers, rhythm, hides } from './state.js';
import { layerKey, step, top } from './layers.js';

export const BIT = { JUMP: 1, USE: 2, PULSE: 4, DIM: 8, NEXT: 16, LEFT: 32, RIGHT: 64, REST: 128 };
const MAP = { Space: 1, KeyE: 2, KeyF: 4, ShiftLeft: 8, ShiftRight: 8, KeyC: 8, KeyZ: 128 };
const GO_ON = ['Space', 'Enter', 'NumpadEnter', 'KeyE'];
// Buttons of a gamepad in the standard layout.
export const PAD = { A: 0, B: 1, X: 2, Y: 3, LB: 4, RB: 5, LT: 6, RT: 7, VIEW: 8, MENU: 9, L3: 10, R3: 11, UP: 12, DOWN: 13, LEFT: 14, RIGHT: 15 };

// g: what the page around it does. mode() is 'play', 'choice', 'photo', 'panel', 'title' or 'load'.
export function makeInput(g) {
  const $ = id => document.getElementById(id), stage = $('stage'), keys = new Set();
  const io = { keys, device: 'keys', maker: '', pad: { x: 0, y: 0, lx: 0, ly: 0, now: 0, hit: 0 }, stick: [0, 0] };
  let down = 0, held = 0, lookX = 0, lookY = 0, mouse = null, turnX = 0, turnY = 0, drag = null, aim = 0;

  // ---------------------------------------------------------------- what the player holds
  function device(d, maker = io.maker) {
    if (io.device === d && io.maker === maker) return; io.device = d; io.maker = maker; g.apply?.('assist');
    stage.classList.toggle('touch', d === 'touch'); stage.classList.toggle('pad', d === 'pad'); g.deviceChanged();
  }
  const walking = on => stage.classList.toggle('walk', on);
  const touch = () => io.device === 'touch';
  function letGo() { keys.clear(); wants = false; held = 0; aim = 0; drag = null; dropStick(); for (const b of document.querySelectorAll('#touch .on')) b.classList.remove('on'); g.talk.release(); }

  // ---------------------------------------------------------------- keys
  // In a rhythm the beat goes into the game at once, not with the next picture.
  function beat() { down |= BIT.JUMP; g.now(); }
  function goOn() { g.talk.press(); }
  addEventListener('keydown', e => {
    if (e.ctrlKey || e.metaKey || e.altKey) return; if (e.isTrusted) device('keys');
    const c = e.code, m = g.mode(); if (c === 'Escape') escape = true;
    if (m === 'panel' || m === 'title') {
      if (!['ShiftLeft', 'ShiftRight'].includes(c)) walking(true); const l = top();
      if (!e.repeat && c === 'KeyL' && g.log.open) { g.log.hide(); return; }
      if (!e.repeat && c === 'KeyR' && m === 'title') { g.lens(); return; }
      if (l?.tab && !e.repeat && ['KeyQ', 'KeyE', 'PageUp', 'PageDown'].includes(c)) { e.preventDefault(); l.tab(c === 'KeyQ' || c === 'PageUp' ? -1 : 1); return; }
      layerKey(e, l?.el ?? $('title'), l); return;
    }
    if (m === 'load') return;
    if (['Space', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Tab', 'Enter'].includes(c) && !(m === 'choice' && document.activeElement.closest('#choice'))) e.preventDefault();
    if (e.repeat) return; if (c === 'KeyR') { g.lens(); return; }
    if (m === 'photo') { keys.add(c); g.photo.key(c); return; }
    if (c === 'Escape') { walking(true); g.pause(true); return; }
    if (m === 'choice') { walking(true); choose(c); return; }
    keys.add(c);
    if (rhythm(g.scene) && !g.talk.waits() && GO_ON.includes(c)) { beat(); return; }
    if (c === 'KeyP') { g.photo.enter(); return; } if (c === 'KeyL') { g.log.show(); return; }
    if (c === 'KeyH') { aim = 1.6; return; } if (c === 'KeyT') { if (g.talk.waits()) g.talk.toggleAuto(); return; }
    down |= MAP[c] ?? 0; if (GO_ON.includes(c)) goOn();
  });
  addEventListener('keyup', e => { if (e.code === 'Escape') { escape = false; if (wants && g.mode() === 'play') grab(); wants = false; } keys.delete(e.code); if (GO_ON.includes(e.code)) g.talk.release(); });
  addEventListener('blur', letGo);
  const picks = [...document.querySelectorAll('#choice button')];
  // Whoever was hurrying through the lines must not answer by accident.
  const early = () => performance.now() - (io.asked ?? 0) < 900;
  function choose(c) {
    if (GO_ON.includes(c) && early()) return;
    const i = { ArrowLeft: 0, ArrowUp: 0, KeyA: 0, KeyW: 0, ArrowRight: 1, ArrowDown: 1, KeyD: 1, KeyS: 1 }[c]; if (i !== undefined) { picks[i].focus(); return; }
    if (c === 'Digit1' || c === 'Digit2') picks[c === 'Digit1' ? 0 : 1].click(); else if (c === 'KeyE') document.activeElement.closest?.('#choice button')?.click(); else if (GO_ON.includes(c) && !document.activeElement.closest('#choice')) picks[0].focus();
  }
  for (const b of picks) b.addEventListener('click', () => { down |= +b.dataset.b; b.blur(); grab(); });

  // ---------------------------------------------------------------- mouse and fingers
  // The mouse turns the view as it moves. Where the page may not hold the pointer, resting it near an
  // edge keeps turning, so that one never runs out of room.
  // Esc takes the pointer away from a page, so nothing is held before it is let go.
  let escape = false, wants = false;
  function grab() { if (document.pointerLockElement || io.device !== 'keys') return; if (escape) { wants = true; return; } try { stage.requestPointerLock?.()?.catch?.(() => {}); } catch { /* the edges do instead */ } }
  const looking = () => g.mode() === 'play' && io.device === 'keys' && !g.talk.waits();
  stage.addEventListener('contextmenu', e => e.preventDefault());
  for (const n of ['gesturestart', 'dblclick', 'selectstart', 'dragstart']) document.addEventListener(n, e => e.preventDefault());
  stage.addEventListener('pointerdown', e => {
    device(e.pointerType === 'touch' ? 'touch' : 'keys'); walking(false);
    if (g.mode() !== 'play' || e.target.closest('button, #goal.go')) return;
    if (g.talk.waits()) { goOn(); return; }
    if (rhythm(g.scene)) { beat(); return; }
    if (e.pointerType === 'mouse' && e.button === 2) { down |= BIT.PULSE; return; }
    if (e.pointerType === 'mouse') { grab(); return; }
    // On a touch screen one half walks and the other looks; the stick comes to wherever the thumb is.
    if (e.pointerType === 'touch' && !stick && !hides(g.scene) && (set.lefty ? e.clientX > stage.clientWidth * .55 : e.clientX < stage.clientWidth * .45)) { stick = { id: e.pointerId, x: e.clientX, y: e.clientY }; $('stick').classList.add('on'); pushStick(e); return; }
    if (!drag) drag = { id: e.pointerId, x: e.clientX, y: e.clientY };
  });
  addEventListener('pointermove', e => {
    if (e.pointerType === 'mouse') {
      if (io.device !== 'keys' && Math.hypot(e.movementX, e.movementY) > 3) device('keys'); if (g.mode() !== 'play') { mouse = null; return; }
      if (document.pointerLockElement) { lookX += e.movementX * 2.3; lookY -= e.movementY * 1.9; return; }
      const was = mouse; mouse = { x: e.clientX, y: e.clientY }; if (was && looking() && !e.target.closest?.('button')) { const dx = mouse.x - was.x, dy = mouse.y - was.y; if (Math.abs(dx) + Math.abs(dy) < 400) { lookX += dx * 3.4; lookY -= dy * 2.6; } }
      return;
    }
    if (stick?.id === e.pointerId) { pushStick(e); return; }
    if (!drag || e.pointerId !== drag.id) return;
    const k = e.pointerType === 'touch' ? 6 : 4.4; lookX += (e.clientX - drag.x) * k; lookY -= (e.clientY - drag.y) * k * .8; drag.x = e.clientX; drag.y = e.clientY;
  });
  for (const n of ['pointerup', 'pointercancel']) addEventListener(n, e => { if (drag?.id === e.pointerId) drag = null; if (stick?.id === e.pointerId) dropStick(); g.talk.release(); });
  document.documentElement.addEventListener('mouseleave', () => { mouse = null; });
  document.addEventListener('pointerlockchange', () => { mouse = null; if (!document.pointerLockElement && g.mode() === 'play' && !document.hidden) g.pause(true); });
  // A button that was clicked must not take the next press of Space.
  stage.addEventListener('click', e => { if (e.target.closest('button') && g.mode() === 'play') document.activeElement?.blur(); });

  for (const b of document.querySelectorAll('#touch button, #prompt')) {
    const v = +b.dataset.b;
    b.addEventListener('pointerdown', e => {
      if (g.mode() !== 'play' || b.id === 'prompt' && !touch()) return; e.preventDefault(); e.stopPropagation(); try { b.setPointerCapture(e.pointerId); } catch { /* gone already */ }
      if (rhythm(g.scene) && v === BIT.JUMP) { b.classList.add('on'); beat(); return; }
      // Dimming stays on until the next tap, except where hiding is all there is to do.
      if (v === BIT.DIM && !hides(g.scene)) { held ^= v; b.classList.toggle('on', !!(held & v)); return; }
      held |= v; down |= v; b.classList.add('on');
    });
    for (const n of ['pointerup', 'pointercancel']) b.addEventListener(n, () => { if (v === BIT.DIM && !hides(g.scene)) return; held &= ~v; b.classList.remove('on'); });
  }
  // The stick. A thumb that goes too far takes it along, so that turning back works at once.
  let stick = null;
  function pushStick(e) {
    const s = $('stick'), R = 54; let dx = e.clientX - stick.x, dy = e.clientY - stick.y; const l = Math.hypot(dx, dy);
    if (l > R) { stick.x += dx * (1 - R / l); stick.y += dy * (1 - R / l); dx *= R / l; dy *= R / l; }
    s.style.left = stick.x - s.offsetWidth / 2 + 'px'; s.style.top = stick.y - s.offsetHeight / 2 + 'px'; s.style.right = s.style.bottom = 'auto'; s.firstElementChild.style.translate = `${dx * .78}px ${dy * .78}px`;
    const a = dx / R, b = dy / R, n = Math.hypot(a, b), k = n < .14 ? 0 : Math.min(1, (n - .14) / .7) / n; io.stick[0] = a * k; io.stick[1] = -b * k;
  }
  function dropStick() { stick = null; const s = $('stick'); io.stick[0] = io.stick[1] = 0; s.classList.remove('on'); s.style.left = s.style.top = s.style.right = s.style.bottom = s.firstElementChild.style.translate = ''; }
  $('goal').addEventListener('click', () => { if (g.mode() === 'play') aim = 1.6; });

  // ---------------------------------------------------------------- gamepad
  let padAt = 0, was = 0, repeat = 0, way = '', padOff = false, mine = null;
  const dead = v => Math.abs(v ?? 0) < .18 ? 0 : (v - Math.sign(v) * .18) / .82, maker = id => /054c|dualsense|dualshock|playstation|wireless controller/i.test(id) ? 'sony' : /057e|nintendo|joy-con|pro controller/i.test(id) ? 'nintendo' : '';
  // Looks at the gamepad once for each picture, whatever is on the screen.
  io.poll = now => {
    if (padOff) return; const dt = Math.min(.05, (now - padAt) / 1000); padAt = now; let list; try { list = navigator.getGamepads?.() ?? []; } catch { padOff = true; return; }
    let q = null, busy = false; for (const p of list) if (p?.connected !== false && p?.buttons?.length >= 4) { const b = p.buttons.some(b => b.pressed) || p.axes.some(a => Math.abs(a) > .5); if (!q || b && !busy) { q = p; busy = b; } }
    const P = io.pad; mine = q; if (!q) { P.now = P.hit = P.x = P.y = P.lx = P.ly = 0; was = 0; return; }
    let n = 0; q.buttons.forEach((b, i) => { if (b.pressed || b.value > .5) n |= 1 << i; }); const hit = n & ~was; was = n;
    if (busy) device('pad', maker(q.id ?? '')); Object.assign(P, { now: n, hit, x: dead(q.axes[0]), y: -dead(q.axes[1]), lx: dead(q.axes[2]), ly: -dead(q.axes[3]) });
    const on = i => hit >> i & 1, m = g.mode();
    if (m === 'panel' || m === 'title' || m === 'choice') {
      const l = top(), root = m === 'choice' ? $('choice') : l?.el ?? $('title'), a = document.activeElement;
      const dx = (n >> PAD.RIGHT & 1) - (n >> PAD.LEFT & 1) || (Math.abs(P.x) > .5 ? Math.sign(P.x) : 0), dy = (n >> PAD.DOWN & 1) - (n >> PAD.UP & 1) || (Math.abs(P.y) > .5 ? -Math.sign(P.y) : 0), to = `${dx},${dx ? 0 : dy}`;
      if (hit || dx || dy) walking(true); if (to !== way) { way = to; repeat = now + 380; if (dx || dy) step(root, dx, dx ? 0 : dy, l); } else if ((dx || dy) && now > repeat) { repeat = now + 110; step(root, dx, dx ? 0 : dy, l); }
      if (on(PAD.A)) { if (m === 'choice' && early()) return; if (root.contains(a) && a !== root) { if (a.adjust) a.adjust(1, true); else a.click(); } else step(root, 0, 1, null); }
      else if (on(PAD.B)) l?.back?.(); else if (on(PAD.MENU)) { if (m === 'choice') g.pause(true); else if (g.paused) g.pause(false); } else if (on(PAD.VIEW) && g.log.open) g.log.hide();
      else if (on(PAD.LB)) l?.tab?.(-1); else if (on(PAD.RB)) l?.tab?.(1); else if (on(PAD.LT)) l?.tab?.(-1, true); else if (on(PAD.RT)) l?.tab?.(1, true);
      if (P.ly) { const s = l?.scroll ?? root.querySelector('.scroll'); if (s) s.scrollTop -= P.ly * 900 * dt; } return;
    }
    way = ''; if (m === 'photo') { g.photo.pad(P); return; } if (m !== 'play') return;
    lookX += P.lx * 2900 * dt; lookY += P.ly * 2000 * dt; if (hit & 15 && rhythm(g.scene) && !g.talk.waits()) { beat(); return; }
    down |= bitsOf(hit); if (hit & 5) { goingOn = true; goOn(); } else if (goingOn && !(n & 5)) { goingOn = false; g.talk.release(); }
    if (on(PAD.MENU)) { walking(true); g.pause(true); } else if (on(PAD.VIEW)) g.log.show(); else if (on(PAD.UP)) g.photo.enter(); else if (on(PAD.Y)) { if (g.talk.waits()) g.talk.toggleAuto(); else aim = 1.6; } else if (on(PAD.R3)) aim = 1.6; else if (on(PAD.LEFT)) g.lens();
  };
  let goingOn = false, quick = 0;
  // In a rhythm the buttons are looked at more often than once for each picture.
  function hurry() { const on = rhythm(g.scene) && !!mine; if (on === !!quick) return; if (on) quick = setInterval(() => io.poll(performance.now()), 4); else { clearInterval(quick); quick = 0; } }
  const has = (n, ...i) => i.some(k => n >> k & 1), bitsOf = n => (has(n, PAD.A) ? 1 : 0) | (has(n, PAD.X) ? 2 : 0) | (has(n, PAD.B, PAD.RB, PAD.RT) ? 4 : 0) | (has(n, PAD.LB, PAD.LT) ? 8 : 0) | (has(n, PAD.DOWN) ? 128 : 0);
  // A short or a long shake, for whoever holds a gamepad or a phone.
  let shakeEnd = 0;
  io.shake = (strong, weak, ms) => {
    if (!set.rumble) return; const now = performance.now();
    if (io.device === 'touch') { if (ms < 100) try { navigator.vibrate?.(Math.round(ms / 3)); } catch { /* not allowed here */ } return; }
    if (io.device !== 'pad' || !mine) return; const a = mine.vibrationActuator; if (!a?.playEffect || strong + weak < .3 && now < shakeEnd) return; shakeEnd = now + ms * .6;
    try { a.playEffect('dual-rumble', { startDelay: 0, duration: ms, strongMagnitude: Math.min(1, strong), weakMagnitude: Math.min(1, weak) })?.catch?.(() => {}); } catch { /* none in there */ }
  };

  // ---------------------------------------------------------------- one step's worth of all that
  const out = { mx: 0, mz: 0, held: 0, down: 0, lx: 0, ly: 0 };
  // Turns towards the marker by where it stands on the screen, as a hand on the stick would.
  function turnTo(hud, dt) {
    if (aim <= 0) return; aim -= dt; if (hud[12] !== 1 || Math.abs(lookX) + Math.abs(lookY) > 3) { aim = 0; return; }
    const yaw = Math.atan2(hud[10] / 1.9, hud[15]), k = 1 - Math.exp(-dt * 9), s = Math.sign(yaw) * Math.min(Math.abs(yaw), Math.min(5.5 * dt, Math.abs(yaw) * k + .3 * dt)); out.lx += s * 1000;
    if (Math.abs(yaw) < .6) { const up = Math.atan(hud[11] / 1.9), over = Math.sign(up) * Math.max(0, Math.abs(up) - .22); out.ly += over * k * 700; if (Math.abs(yaw) < .012 && Math.abs(over) < .02) aim = 0; }
  }
  io.take = (dt, hud) => {
    hurry();
    const k = c => keys.has(c) ? 1 : 0, P = io.pad, ride = steers(g.scene), free = !document.pointerLockElement;
    let ax = ride ? 0 : k('ArrowRight') - k('ArrowLeft'), ay = k('ArrowUp') - k('ArrowDown');
    if (free && mouse && looking()) { const u = mouse.x / stage.clientWidth * 2 - 1, v = mouse.y / stage.clientHeight * 2 - 1, e = (s, a) => Math.sign(s) * Math.max(0, (Math.abs(s) - a) / (1 - a)); ax += e(u, .86) * .9; ay -= e(v, .9) * .7; }
    const s = 1 - Math.exp(-dt * 14); turnX += (Math.max(-1, Math.min(1, ax)) - turnX) * s; turnY += (Math.max(-1, Math.min(1, ay)) - turnY) * s; if (Math.abs(turnX) < .002) turnX = 0; if (Math.abs(turnY) < .002) turnY = 0; lookX += turnX * dt * 2500; lookY += turnY * dt * 1500;
    const speed = set.look / 100; out.lx = lookX * speed * (set.invertX ? -1 : 1); out.ly = lookY * speed * (set.invert ? -1 : 1); turnTo(hud, dt); lookX = lookY = 0;
    let mx = k('KeyD') - k('KeyA') + (ride ? k('ArrowRight') - k('ArrowLeft') : 0) + io.stick[0] + P.x, mz = k('KeyW') - k('KeyS') + io.stick[1] + P.y; const l = Math.hypot(mx, mz); if (l > 1) { mx /= l; mz /= l; } out.mx = mx; out.mz = mz;
    let h = held | bitsOf(P.now); for (const c of keys) h |= MAP[c] ?? 0; if (rhythm(g.scene) && (P.now & 15 || k('KeyE') || k('Enter'))) h |= BIT.JUMP; out.held = h; out.down = down; down = 0;
    const cursor = looking() && free ? 'crosshair' : ''; if (stage.style.cursor !== cursor) stage.style.cursor = cursor;
    return out;
  };
  Object.assign(io, { grab, letGo, start: () => { if (matchMedia('(pointer: coarse)').matches) device('touch'); }, next: () => { down |= BIT.NEXT; }, forget: () => { down = 0; lookX = lookY = 0; } });
  return io;
}
