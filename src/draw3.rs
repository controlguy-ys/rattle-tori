//! Draws what the third part adds.

use crate::World;
use crate::actors;
use crate::draw2::{Lights, add, cube3};
use crate::frame::*;
use crate::game::*;
use crate::math::*;
use crate::heroes;
use crate::models::id;
use crate::play3::*;
use crate::realm3::{MIRRORED, UNMIRRORED};
use crate::story::*;
use crate::story3::*;

const WARM: V3 = V3 { x: 1.0, y: 0.70, z: 0.34 };

/// What a look says about mirrors, as bits of a key.
pub fn ghostly(look: u32) -> u32 {
    if look & GHOSTLY != 0 { MIRRORED } else if look & UNSHOWN != 0 { UNMIRRORED } else { 0 }
}

/// One of the six, who are built like the hero: a cap of its own, and a scarf in its own color.
pub fn kin(f: &mut Frame, p: V3, yaw: f32, time: f32, k: usize, lit: f32, face: u32, sit: f32, key: u32) {
    const CAPS: [usize; 6] = [id::CAP_PINE, id::CAP_WALNUT, id::CAP_BERRY, id::CAP_BELL, id::CAP_SHELL, id::CAP_CLOVER];
    const SIZE: [f32; 6] = [1.06, 1.0, 0.98, 1.02, 0.94, 1.04];
    let size = SIZE[k];
    let phase = time * [1.9, 2.6, 2.1, 3.0, 1.6, 2.0][k] + k as f32;
    let tint = hex(KIN_COLOR[k]);
    let shiver = if k == 1 && lit < 0.9 { 0.02 * sin(time * 40.0) } else { 0.0 };
    let root = M34::yaw(yaw, p + v3(shiver, -0.20 * sit * size, 0.0)).scaled(v3(size, size * (1.0 + 0.012 * sin(phase)), size));
    let body = root.moved(v3(0.0, heroes::BODY_UP, 0.0)).then(&M34::roll(0.03 * sin(phase * 0.6)));
    add(f, id::BODY, body, key, 0.0, tint | 60 << 24);
    add(f, id::SCARF, body.moved(v3(0.0, heroes::NECK, 0.0)).scaled(v3(1.0, if k == 1 { 1.4 } else { 0.95 }, 1.0)), key + 32, 0.0, tint | 235 << 24);
    let sleepy = face == actors::look::SLEEP;
    let head = body.moved(v3(0.0, heroes::HEAD_UP, 0.02)).then(&M34::pitch(if sleepy { 0.22 } else { 0.03 * sin(phase * 0.8) })).then(&M34::roll(0.05 * sin(phase * 0.45)));
    add(f, id::HEAD, head, key + 48, 0.0, tint | 26 << 24);
    let blink = if fract(time * 0.23 + k as f32 * 0.17) < 0.03 { 0.0 } else { 1.0 };
    let gaze = (30.0 * sin(phase * 0.4) + 128.0) as i32 as u32 & 255;
    let i = f.add(id::FACE, head, key + 64);
    f.insts[i].glow = face as f32;
    f.insts[i].tint = (blink * 255.0) as i32 as u32 | gaze << 8 | 128 << 16;
    let cap = head.moved(v3(0.0, heroes::CAP_UP, -0.05)).then(&M34::pitch(-0.17));
    add(f, CAPS[k], cap, key + 80, 0.0, 0);
    let bulb = cap.moved(v3(0.0, heroes::BULB_UP, -0.045));
    add(f, id::BULB, bulb, key + 96, lit, tint | 90 << 24);
    if lit > 0.05 {
        f.sprite(spr::GLOW, bulb.t, 0.5 + 0.4 * lit, KIN_COLOR[k], 0.5 * min(lit, 1.0));
    }
    for side in 0..2 {
        let d = if side == 0 { -1.0 } else { 1.0 };
        // Each stands in its own way: straight, cold, with an arm out for birds, conducting, still, at ease.
        let (up, out) = match k { 0 => (0.0, 0.16), 1 => (1.0 + 0.1 * sin(time * 20.0), -0.35), 2 if side == 1 => (1.35, 0.5), 3 => (0.8 + 0.7 * sin(phase * 1.4 + d), 0.6), _ => (0.1 * sin(phase + d), 0.34) };
        let arm = body.moved(v3(d * 0.245, 0.115, 0.02)).then(&M34::pitch(-up)).then(&M34::roll(d * out));
        add(f, id::ARM, arm, key + 192 + side * 16, 0.0, tint | 40 << 24);
        add(f, id::HAND, arm.moved(v3(0.0, -heroes::ARM_LONG - 0.02, 0.012)), key + 224 + side * 16, 0.0, 0);
        let leg = root.moved(v3(d * 0.145, heroes::HIP, 0.0)).then(&M34::pitch(-1.45 * sit));
        add(f, id::LEG, leg, key + 256 + side * 16, 0.0, 0);
        add(f, id::FOOT, leg.moved(v3(0.0, -heroes::LEG_LONG, 0.0)), key + 288 + side * 16, 0.0, tint | 40 << 24);
    }
    f.ball(p + UP * 0.6 * size, 0.4);
}

/// Somebody of the third part, by who they are.
pub fn person3(f: &mut Frame, g: &Game, who: u32, p: V3, yaw: f32, key: u32, hop: f32, talks: bool) {
    let time = g.time;
    let bob = if talks { 0.05 * abs(sin(time * 9.0)) } else { 0.0 };
    let s = 1.0 + 0.04 * sin(time * 2.0 + key as f32) + 0.10 * hop;
    let m = |size: f32| M34::yaw(yaw, p + UP * (max(hop, 0.0) * 0.3 + bob)).scaled(v3(size * (2.0 - s), size * s, size * (2.0 - s)));
    let one = Who::One as u32;
    if who >= one && who < one + 6 {
        let k = (who - one) as usize;
        let out = g.lights >> k & 1 != 0;
        let face = if out { actors::look::SLEEP } else if g.line_who == who && g.line_look != 0 { g.line_look } else { [3, 4, 0, 1, 0, 1][k] };
        let sit = if g.chapter == 30 && p.z > 100.0 && p.x * p.x < 120.0 && p.z < 150.0 && g.locked == 0 { 1.0 } else if out { 1.0 } else { 0.0 };
        kin(f, p + UP * (max(hop, 0.0) * 0.2 + bob), yaw, time, k, if out { 0.0 } else { 0.8 + 0.2 * sin(time * 2.0 + k as f32) }, face, sit, key);
    } else if who == Who::Spindle as u32 || who == Who::Pup as u32 {
        let small = if who == Who::Pup as u32 { 0.62 } else { 1.06 };
        if p.y < 0.4 && who == Who::Spindle as u32 {
            let q = M34::yaw(yaw + 0.3 * sin(time * 0.4), v3(p.x, 0.02 + 0.03 * sin(time * 1.7), p.z)).then(&M34::roll(0.06 * sin(time * 1.1)));
            add(f, id::OTTER_FLOAT, q.scaled(cube3(small)), key, 0.4, 0);
        } else {
            add(f, id::OTTER, m(small), key, 0.0, 0);
        }
        f.ball(p + UP * 0.45 * small, 0.42 * small);
    } else if who == Who::Nod as u32 {
        let q = M34::yaw(yaw, p).then(&M34::roll(0.025 * sin(time * 0.9))).scaled(v3(1.1, 1.1 * (1.0 + 0.02 * sin(time * 1.4)), 1.1));
        add(f, id::SNAIL, q, key, 1.0, 0);
        f.sprite(spr::GLOW, q.point(v3(0.80, 1.635, 0.30)), 1.4, 0xffc870, 0.55);
        f.ball(p + UP * 0.9, 0.9);
    } else if who == Who::Anvil as u32 || who == Who::Mole as u32 {
        let boss = who == Who::Anvil as u32;
        add(f, id::MOLE, m(if boss { 1.12 } else { 0.86 }), key, 0.0, if boss { 0 } else { [0xa88f7a, 0x8a7f9a, 0xb09a72, 0x8f7468][(key >> 6) as usize & 3] | 90 << 24 });
        f.ball(p + UP * 0.45, 0.42);
    } else if who == Who::Blink as u32 || who == Who::Wink as u32 || who == Who::Peep as u32 {
        let k = who - Who::Blink as u32;
        let c = [0x5a6ad8, 0xb46ae0, 0x4aa8b8][k as usize];
        let q = m(1.35);
        add(f, id::IMP, q, key, 0.12, hex(c) | 176 << 24);
        let lid = if fract(time * 0.31 + k as f32 * 0.3) < 0.04 { 0.1 } else { 1.0 };
        let mid = q.moved(v3(0.0, 0.29, 0.0)).scaled(v3(1.0, lid, 1.0)).moved(v3(0.0, -0.29, 0.0));
        add(f, id::IMP_EYES, mid, key + 16, 0.25, 0);
        f.sprite(spr::GLOW, p + UP * 0.5, 1.1, c, 0.22);
        f.ball(p + UP * 0.3, 0.34);
    }
}

impl World {
    pub fn emit3(&self, f: &mut Frame, lights: &mut Lights) {
        let g = &self.game;
        let time = g.time;
        let cam = f.cam;
        let realm = self.level.realm;
        f.ndrops = 0;
        for d in &g.drops {
            if d[3] > 0.0 && f.ndrops < 10 {
                f.drops[f.ndrops as usize] = *d;
                f.ndrops += 1;
            }
        }
        // Hot air trembles, and in close talks what is far goes soft.
        f.heat = if realm == 8 { if g.mood_now.lamp > 1.45 { 1.0 } else { 0.45 } } else if realm == 2 && g.mood_now.sun_disc > 0.5 { 0.3 } else { 0.0 };
        let close = g.cine != 0 && g.locked != 0 && !matches!(g.sp, sp::CREDITS | sp::ROLL | sp::LINK);
        let near = (g.cam_at - g.cam_p).len();
        f.blur = if close && near < 16.0 { sat(1.0 - (near - 7.0) / 9.0) } else { 0.0 };
        f.blur_at = near;
        if realm == 8 {
            (f.dark, f.vein, f.edge) = (v3(0.55, 0.10, 0.01), v3(1.0, 0.62, 0.16), v3(1.0, 0.50, 0.12));
        } else if realm == 10 || g.unseen != 0 {
            (f.dark, f.vein, f.edge) = (v3(0.035, 0.03, 0.10), v3(0.62, 0.42, 0.95), v3(0.56, 0.34, 0.86));
        }
        if g.snap > 0.0 && g.snap < 0.97 {
            // The photograph stands still for a moment, a little pale.
            f.vignette += 0.35 * g.snap;
        }

        for (i, e) in g.ents.iter().enumerate() {
            let key = 42000 + i as u32 * 16;
            if (e.p - cam).len() > 120.0 {
                continue;
            }
            match e.kind {
                kind::CRITTER => self.critter(f, lights, e, key),
                kind::SHEEP => {
                    let moves = e.state == 1 && e.a > 1.7;
                    let hop = if moves { abs(sin(time * 9.0 + e.id as f32)) * 0.22 } else { 0.0 };
                    let nap = if e.state == 0 { 0.9 + 0.05 * sin(time * 1.6 + e.id as f32) } else { 1.0 };
                    let s = 1.0 + 0.08 * sin(time * 5.0 + e.id as f32 * 2.0) * hop * 4.0;
                    add(f, id::SHEEP, M34::yaw(e.yaw, e.p + UP * hop).scaled(v3(2.0 - s, s * nap, 2.0 - s)), key, 0.06, 0);
                    f.ball(e.p + UP * 0.45, 0.45);
                    if e.state == 0 {
                        f.sprite(spr::GLOW, e.p + UP * 0.6, 1.5, 0xe8ecff, 0.16);
                    }
                }
                kind::PLOT => {
                    add(f, id::FLOWERPOT, M34::yaw(e.yaw + i as f32, e.p), key, 0.0, 0);
                    if e.on != 0 {
                        let (mesh, s) = if e.a < 0.25 { (id::SPROUT, 0.8 + e.a * 2.0) } else if e.a < 0.7 { (id::STARBUD, 0.6 + e.a * 0.7) } else { (id::STARFLOWER, 0.8 + 0.3 * e.a) };
                        let c = [0xffe27a, 0xffb0d0, 0xa8d8ff, 0xc8ffb0][i & 3];
                        add(f, mesh, M34::yaw(i as f32 * 1.3, e.p + UP * 0.32).then(&M34::roll(0.08 * sin(time * 1.4 + i as f32))).scaled(cube3(s)), key + 8, 0.5, hex(c) | 90 << 24);
                        if e.a > 0.7 {
                            f.sprite(spr::GLOW, e.p + UP * 0.8, 1.3, c, 0.4);
                            lights.add(e.p + UP * 0.9, 4.0, unpack(hex(c)) * 0.8, 0.3);
                        }
                    }
                }
                _ => {}
            }
        }

        self.sky3(f, time);
        self.moon4(f, time);
        self.scene3(f, lights, time);
        self.scene4(f, lights, time);
        self.scene5(f, lights, time);
        self.weather3(f, time);
    }

    fn critter(&self, f: &mut Frame, lights: &mut Lights, e: &Ent, key: u32) {
        let time = self.game.time;
        let phase = e.b * 7.0;
        let moves = e.to.x;
        let joy = e.a;
        let hop = match e.id { 0 | 8 => abs(sin(time * 8.0 + phase)) * 0.28 * moves, 4 | 6 | 10 | 14 | 15 => 0.0, _ => abs(sin(time * 11.0 + phase)) * 0.09 * moves } + 0.3 * joy * abs(sin(time * 10.0));
        let breath = 1.0 + 0.03 * sin(time * 2.6 + phase);
        let size = match e.id { 10 => 0.6, 12 => 0.55, 13 => 0.6, 14 => 0.3, 15 => 1.0, _ => 1.0 };
        let p = if e.id == 10 { v3(e.p.x, 0.02 + 0.03 * sin(time * 1.6 + phase), e.p.z) } else { e.p + UP * hop };
        let m = M34::yaw(e.yaw, p).then(&M34::roll(0.06 * sin(time * 3.0 + phase) * moves + 0.12 * joy * sin(time * 9.0))).scaled(v3(size * (2.0 - breath), size * breath, size * (2.0 - breath)));
        // Snow makes a pale squirrel, and rain a dark cat.
        let tint = match e.id { 3 => 0xf2f4fc | 120 << 24, 7 => 0x6a5a48 | 70 << 24, 12 => 0xb8a08a | 90 << 24, _ => 0 };
        let tint = if tint == 0 { 0 } else { hex(tint & 0xffffff) | tint & 0xff000000 };
        add(f, critter_mesh(e.id), m, key, if matches!(e.id, 11 | 15) { 0.5 } else { 0.05 }, tint);
        f.ball(e.p + UP * 0.25, 0.28);
        if e.id == 15 {
            f.sprite(spr::GLOW, p, 1.2, 0xffe6a0, 0.4 + 0.3 * joy);
        }
        if e.id == 11 {
            lights.add(e.p + UP * 0.4, 3.0, WARM * 0.6, 0.0);
        }
        if e.on == 0 && self.game.pets >> e.id & 1 == 0 && (e.p - self.game.pl.p).len() < 10.0 {
            f.sprite(spr::HEART, e.p + UP * (0.95 + 0.06 * sin(time * 3.0)), 0.16, 0xffa8c4, 0.75);
        }
    }

    /// The eyes of the Night, and the light of the other lighthouse.
    fn sky3(&self, f: &mut Frame, time: f32) {
        let g = &self.game;
        if g.giant != 0 {
            let p = g.giant_p + v3(4.0 * sin(time * 0.11), 3.0 * sin(time * 0.17), 0.0);
            let s = g.giant_s;
            let d = f.cam - p;
            let m = M34::yaw(atan2(d.x, d.z), p);
            for side in [-1.0f32, 1.0] {
                let at = m.moved(v3(side * s * 1.25, 0.0, 0.0));
                let k = if side < 0.0 { 0 } else { 32 };
                let open = g.giant_lid;
                let r = s * 0.70;
                if open > 0.05 {
                    // A round eye behind a lid of night that sinks from above.
                    add(f, id::NIGHT_EYE, at.scaled(cube3(r)), 49600 + k, 0.0, 0);
                    let skin = if self.level.realm == 8 { v3(0.30, 0.22, 0.25) } else { mix3(g.mood_now.top, g.mood_now.mid, 0.55) * 1.1 };
                    let skin = pack(skin) & 0xffffff | 255 << 24;
                    let lid = at.scaled(v3(r * 1.05, r * 1.05, r * 0.66));
                    add(f, id::NIGHT_SKIN, lid.then(&M34::pitch(mix(0.95, -0.80, open))), 49616 + k, 0.0, skin);
                } else {
                    add(f, id::NIGHT_LID, at.scaled(cube3(r * 0.36)), 49616 + k, 0.0, 0);
                }
                f.sprite(spr::GLOW, at.t, s * 2.0, 0xc8d0ff, 0.10);
            }
            if g.giant >= 2 && fract(time * 0.45) < 0.5 {
                let t = fract(time * 0.45) * 2.0;
                f.sprite(spr::GLOW, p + v3(s * (2.4 + t), s * (0.4 + t * 1.2), 0.0), s * 0.3 * (1.0 - t), 0xe8ecff, 0.4 * (1.0 - t));
            }
        }
        if self.level.realm == 0 && g.tower2 > 0.01 {
            // Far beyond the clouds in the west, where it rains.
            let p = v3(-520.0, 60.0, 260.0);
            f.sprite(spr::GLOW, p, 34.0, 0xffe0a0, 0.55 * g.tower2);
            for k in 0..2 {
                let a = 1.2 - time * 0.3 + k as f32 * PI;
                f.beam(p, p + v3(sin(a), 0.03, cos(a)) * 460.0, 3.0, 34.0, 0xfff0c0, 0.22 * g.tower2);
            }
        }
    }

    fn falling(&self, f: &mut Frame, lights: &mut Lights, time: f32) {
        let g = &self.game;
        for k in 0..4u32 {
            let o = k as usize * 5;
            let (x, z, t, dark, long) = (g.sp_x[o], g.sp_x[o + 1], g.sp_x[o + 2], g.sp_x[o + 3] > 0.5, g.sp_x[o + 4]);
            if t == 0.0 {
                continue;
            }
            let Some((_, h)) = self.land.ground(x, z, 1e9) else { continue };
            let p = v3(x, h, z);
            let left = max(long - t, 0.0);
            let hot = self.level.realm == 8;
            let (c, tail) = if hot { (0xff5a2a, 0xffa04a) } else if dark { (0xff4a6a, 0x8a5ad8) } else { (0xffe08a, 0xfff0b8) };
            if left > 0.0 {
                // A ring closes on the place where it will land.
                let r = 0.9 + left * 1.15;
                for n in 0..26 {
                    let a = n as f32 / 26.0 * TAU + time;
                    let q = v3(x + sin(a) * r, h, z + cos(a) * r);
                    let y = self.land.ground(q.x, q.z, 1e9).map_or(h, |g| g.1);
                    f.sprite(spr::GLOW, v3(q.x, max(y, h - 1.5) + 0.12, q.z), 0.26, c, 0.85);
                }
                f.sprite(spr::GLOW, p + UP * 0.15, 1.6, c, 0.35);
            }
            let at = p + v3(-left * 5.0, 0.62 + left * 15.0, left * 7.0);
            if dark || hot {
                add(f, id::ROCK, M34::yaw(time * 5.0, at - UP * 0.4).then(&M34::pitch(time * 4.0)).scaled(cube3(0.95)), 47900 + k * 16, if hot { 0.8 } else { 0.1 }, if hot { hex(0xff6a2a) | 160 << 24 } else { hex(0x2a1a44) | 220 << 24 });
            } else {
                let doze = if left > 0.0 { time * 3.0 } else { 0.35 * sin(time * 2.0 + k as f32) };
                add(f, id::STARBABY, M34::yaw(PI + doze, at + UP * 0.05 * sin(time * 3.0)).scaled(cube3(1.5)), 47900 + k * 16, 0.7, 0);
                lights.add(at, 6.0, v3(1.0, 0.85, 0.5), 0.5);
            }
            f.sprite(spr::GLOW, at, 1.7, c, 0.6);
            if left > 0.0 {
                f.beam(at, at + v3(-4.0, 11.0, 5.2), 0.34, 0.02, tail, 0.75);
            } else {
                f.beam(p, p + UP * 6.0, 0.18, 0.03, c, 0.35);
            }
        }
    }

    fn scene3(&self, f: &mut Frame, lights: &mut Lights, time: f32) {
        let g = &self.game;
        // A drawing of stars stays where it was made.
        if g.drawn != 0 {
            if let Some(C::Run(_, list)) = cmd(g.drawn as usize - 1) {
                let done = g.sp != sp::DRAW;
                let n = if done { list.len() } else { g.sp_n as usize };
                let at = |k: usize| self.on_ground(list[k % list.len()][0], list[k % list.len()][1]) + UP * 0.35;
                for k in 0..list.len() {
                    let lit = k < n;
                    f.sprite(spr::SPARK, at(k), if lit { 1.0 } else { 0.6 + 0.12 * sin(time * 4.0 + k as f32) }, 0xfff0b8, if lit { 1.0 } else { 0.55 });
                    if lit && (k + 1 < n || done || n == list.len()) {
                        f.beam(at(k), at(k + 1), 0.11, 0.11, 0xffe9a0, 0.9);
                        f.beam(at(k), at(k + 1), 0.4, 0.4, 0xffc860, 0.25);
                    }
                }
                if n == list.len() {
                    // Eyes that smile, and a mouth.
                    for (x, z, w, up) in [(84.8, 135.4, 1.3, 0.8), (91.2, 135.4, 1.3, 0.8), (88.0, 131.4, 2.2, -1.1)] {
                        for s in 0..7 {
                            let q = |s: i32| {
                                let t = s as f32 / 7.0 * 2.0 - 1.0;
                                self.on_ground(x + t * w, z + (1.0 - t * t) * up) + UP * 0.35
                            };
                            f.beam(q(s), q(s + 1), 0.12, 0.12, 0xffd0dc, 0.95);
                        }
                    }
                } else if n > 0 {
                    f.beam(at(n - 1), g.pl.p + UP * 0.4, 0.08, 0.08, 0xffe9a0, 0.5);
                }
            }
        }
        match g.sp {
            sp::METEOR | sp::ERUPT => self.falling(f, lights, time),
            sp::DRIFT => {
                let m = M34::yaw(g.sp_x[4], v3(g.sp_x[1], g.sp_x[2], g.sp_x[3])).then(&M34::roll(-0.03 * g.sp_x[0] + 0.02 * sin(time * 1.3)));
                add(f, id::BOAT, m, 47000, 1.0, 0);
                let lamp = m.point(v3(0.0, 1.5, 1.8));
                lights.add(lamp, 7.0, WARM, 0.5);
                f.sprite(spr::GLOW, lamp, 1.3, 0xffc870, 0.5);
                let beside = m.point(v3(2.0, -0.02, 0.4 + 0.3 * sin(time * 0.7)));
                add(f, id::OTTER_FLOAT, M34::yaw(g.sp_x[4] + PI + 0.12 * sin(time * 0.9), beside).then(&M34::roll(0.06 * sin(time * 1.7))).scaled(cube3(1.06)), 47032, 0.4, 0);
                for k in 0..World::LOTUSES {
                    let p = self.lotus(k);
                    if (p - f.cam).len() > 70.0 {
                        continue;
                    }
                    let on = g.sp_k >> k & 1 != 0;
                    let s = if on { 1.25 } else { 0.85 };
                    add(f, id::LOTUS, M34::yaw(k as f32 * 1.9, p + UP * 0.02 * sin(time * 1.5 + k as f32)).scaled(cube3(s)), 47100 + k as u32 * 16, if on { 1.4 } else { 0.2 }, 0);
                    f.sprite(spr::GLOW, p + UP * 0.4, if on { 1.9 } else { 0.9 }, 0xffb8d8, if on { 0.6 } else { 0.25 });
                    if on {
                        lights.add(p + UP * 0.6, 4.5, v3(1.0, 0.62, 0.78), 0.0);
                    }
                }
            }
            sp::HERD => {
                let q = self.course()[0];
                let p = self.on_ground(q[0], q[1] - q[2] - 3.6);
                for n in 0..18 {
                    let a = n as f32 / 18.0 * TAU + time * 0.4;
                    f.sprite(spr::GLOW, p + v3(sin(a), 0.08, cos(a)) * 1.5, 0.22, 0xffe9a0, 0.6);
                }
            }
            sp::SNORE => {
                // Breath out of the ground, and a hush of held stones.
                let k = g.sp_x[0];
                for n in 0..12 {
                    let t = fract(time * 0.5 + n as f32 * 0.083);
                    let a = n as f32 * 2.4;
                    let p = self.on_ground(g.pl.p.x + sin(a) * 9.0, g.pl.p.z + 4.0 + cos(a) * 9.0);
                    f.sprite(spr::PUFF, p + UP * (t * 3.5), 0.5 + t, 0xffe0c8, 0.35 * (1.0 - t) * (1.0 - k));
                }
                f.vignette += 0.30 * k;
            }
            sp::FORGE => {
                let q = self.course()[0];
                let mid = self.on_ground(q[0], q[1]);
                self.beats(f, &HAMMER, q[2], mid + UP * 1.15, time);
                lights.add(mid + v3(0.0, 1.6, 0.4), 8.0 + 4.0 * g.sp_x[9], v3(1.0, 0.55, 0.2) * (0.9 + g.sp_x[9]), 0.0);
                // The hammer.
                let up = if g.cooldown > 0.0 { 0.2 } else { 1.0 };
                let hand = M34::yaw(g.pl.yaw, g.pl.p + UP * 0.8).moved(v3(0.36, 0.1 + 0.55 * up, 0.62 - 0.2 * up)).then(&M34::pitch(-0.9 * up));
                add(f, id::LOG, hand.scaled(v3(0.045, 0.10, 0.10)), 47200, 0.0, 0);
                add(f, id::BOX, hand.moved(v3(0.0, 0.0, 0.34)).scaled(v3(0.18, 0.18, 0.3)), 47216, 0.2, hex(0x9aa4b0) | 230 << 24);
                add(f, id::ORE, M34::yaw(0.4, mid + UP * 1.05).scaled(cube3(0.34)), 47232, 0.8 + g.sp_x[9], 0);
            }
            sp::SONG => {
                let q = self.course()[0];
                let mid = self.on_ground(q[0], q[1]);
                self.beats(f, &LULLABY8, q[2], mid + UP * 1.6, time);
                add(f, id::MUSICBOX, M34::yaw(PI, mid + UP * 0.02).scaled(cube3(1.6)), 47200, 0.5, 0);
                for k in 0..8 {
                    let c = CHOIR[k];
                    let p = self.on_ground(c[0], c[1]) + UP * 1.9;
                    let on = g.sp_x[k];
                    f.sprite(spr::GLOW, p, 1.2 + 2.4 * on, KIN_COLOR[k], 0.25 + 0.6 * on);
                    if on > 0.03 {
                        f.beam(p, mid + UP * 1.6, 0.05, 0.25 * on, KIN_COLOR[k], 0.7 * on);
                        lights.add(p + UP * 0.3, 3.0 + 7.0 * on, unpack(hex(KIN_COLOR[k])) * (0.5 + on), 0.3);
                    }
                }
            }
            sp::COUNT => {
                let q = self.course()[0];
                let mid = self.on_ground(q[0], q[1]);
                add(f, id::FENCE, M34::at(mid).scaled(v3(1.1, 1.05, 1.1)), 47200, 0.0, 0);
                self.beats(f, &FLOCK, q[2], mid + UP * 1.75, time);
                for (n, s) in FLOCK.iter().enumerate() {
                    let x = (g.sp_b - s.0 * q[2]) * 4.2;
                    if abs(x) > 13.0 {
                        continue;
                    }
                    // Over the fence in one leap, and small hops before and after.
                    let leap = max(1.0 - x * x / 4.4, 0.0) * 1.55;
                    let trot = if leap > 0.0 { 0.0 } else { abs(sin(x * 2.6)) * 0.16 };
                    let y = self.land.ground(mid.x + x, mid.z, 1e9).map_or(mid.y, |g| g.1);
                    let nod = if n % 7 == 6 { id::CLOUDLET } else { id::SHEEP };
                    let p = v3(mid.x + x, y + leap + trot + if nod == id::CLOUDLET { 0.5 } else { 0.0 }, mid.z);
                    add(f, nod, M34::yaw(PI * 0.5, p).then(&M34::pitch(-0.35 * clamp(1.0 - abs(x), 0.0, 1.0) * if x < 0.0 { 1.0 } else { -1.0 })), 47300 + n as u32 % 16 * 16, 0.08, 0);
                    if nod == id::CLOUDLET {
                        add(f, id::CLOUD_EYES, M34::yaw(PI * 0.5, p), 47308 + n as u32 % 16 * 16, 0.0, 0);
                    }
                }
            }
            sp::BIRDS => {
                for k in 0..g.sp_n as usize {
                    let t = smooth(0.0, 1.0, g.sp_x[k]);
                    let (seat, yaw) = self.perch(k);
                    let from = seat + v3(sin(k as f32 * 2.1) * 16.0, 11.0, cos(k as f32 * 2.1) * 16.0);
                    let p = mix3(from, seat, t) + UP * (sin(t * PI) * 1.4);
                    self.bird(f, p, yaw, 1.0 - t, k as u32, time);
                }
                let q = self.course()[0];
                for k in 0..3u32 {
                    let a = time * 0.5 + k as f32 * 2.1;
                    let p = self.on_ground(q[0], q[1]) + v3(sin(a) * 9.0, 7.0 + sin(time + k as f32), cos(a) * 9.0);
                    self.bird(f, p, a + PI * 0.5, 1.0, 20 + k, time);
                }
            }
            sp::STARE => {
                let k = g.sp_x[1];
                f.fade = v3(0.01, 0.01, 0.03);
                f.fade_by = max(f.fade_by, k * 0.82);
            }
            sp::LASTLIGHT => {
                f.vignette += 0.7 * g.sp_a;
                f.mood.lamp = mix(f.mood.lamp, 0.35, g.sp_a);
            }
            _ => {}
        }
        if g.chapter == 28 && g.sp == sp::DASH || g.sp == sp::ERUPT {
            for k in 0..14 {
                let h = hash2(k, (time * 9.0) as i32);
                let (a, r) = (unit(h) * TAU, 2.6 + 2.2 * unit(h >> 7));
                let p = f.cam + f.fwd * (5.0 + 3.0 * unit(h >> 3)) + f.right * (sin(a) * r * 1.5) + f.up * (cos(a) * r);
                f.beam(p, p - f.fwd * 2.4, 0.015, 0.006, 0xffd8a8, 0.45);
            }
        }
    }
    /// Where the bird `k` sits: on the cap, on the shoulders, and around the feet.
    fn perch(&self, k: usize) -> (V3, f32) {
        let g = &self.game;
        let m = M34::yaw(g.pl.yaw, g.pl.p);
        match k {
            0 => (m.point(v3(0.0, 1.78, 0.05)), g.pl.yaw + 0.4),
            1 => (m.point(v3(0.42, 0.72, 0.05)), g.pl.yaw + 1.2),
            2 => (m.point(v3(-0.42, 0.72, 0.05)), g.pl.yaw - 1.2),
            _ => {
                let a = k as f32 * 1.7 + g.pl.yaw;
                let p = self.on_ground(g.pl.p.x + sin(a) * 1.3, g.pl.p.z + cos(a) * 1.3);
                (p, a + PI)
            }
        }
    }
    pub fn bird(&self, f: &mut Frame, p: V3, yaw: f32, flies: f32, k: u32, time: f32) {
        self.chick(f, p, yaw, flies, k, time, 1.0);
    }
    pub fn chick(&self, f: &mut Frame, p: V3, yaw: f32, flies: f32, k: u32, time: f32, size: f32) {
        let key = 47400 + k * 48;
        let c = [0xffffff, 0xffe0c0, 0xd8e8ff, 0xffd0d8, 0xe0ffd8, 0xfff0a8][k as usize % 6];
        let peck = if flies < 0.02 { max(sin(time * 2.0 + k as f32 * 2.0) - 0.7, 0.0) } else { 0.0 };
        let m = M34::yaw(yaw, p + UP * 0.05).then(&M34::pitch(peck)).scaled(v3(size, size, size));
        add(f, id::BIRD, m, key, 0.04, hex(c) | 110 << 24);
        for s in [-1.0f32, 1.0] {
            let flap = if flies > 0.02 { 0.9 * sin(time * 24.0 + k as f32) } else { -1.15 };
            let w = m.moved(v3(s * 0.146, 0.177, 0.0)).then(&M34::roll(s * flap)).scaled(v3(s, 1.0, 1.0));
            add(f, id::BIRD_WING, w, key + if s < 0.0 { 16 } else { 32 }, 0.04, hex(c) | 110 << 24);
        }
    }
    /// Rings that close on a place as the beats come.
    pub fn beats(&self, f: &mut Frame, notes: &[(f32, u32)], beat: f32, at: V3, time: f32) {
        let g = &self.game;
        let face = M34 { x: f.right, y: f.up, z: f.fwd, t: at };
        for n in g.sp_n as usize..notes.len().min(g.sp_n as usize + 4) {
            let left = notes[n].0 * beat - g.sp_b;
            if left > 2.2 || left < -0.24 {
                continue;
            }
            let r = 0.55 + max(left, 0.0) * 1.7;
            let c = KIN_COLOR[notes[n].1 as usize & 7];
            let k = sat(1.0 - left / 2.2);
            for q in 0..40 {
                let a = q as f32 / 40.0 * TAU;
                f.sprite(spr::GLOW, face.point(v3(sin(a) * r, cos(a) * r, 0.0)), 0.10 + 0.05 * k, c, 0.2 + 0.75 * k);
            }
        }
        for q in 0..28 {
            let a = q as f32 / 28.0 * TAU + time * 0.3;
            f.sprite(spr::GLOW, face.point(v3(sin(a) * 0.55, cos(a) * 0.55, 0.0)), 0.09 + 0.10 * g.sp_x[9], 0xffffff, 0.7 + 0.3 * g.sp_x[9]);
        }
        if g.sp_x[9] > 0.02 {
            f.sprite(spr::GLOW, at, 1.0 + 1.6 * g.sp_x[9], if g.sp_x[10] > 1.5 { 0xfff0b0 } else { 0xffb070 }, 0.7 * g.sp_x[9]);
        }
    }

    /// Lamps of the new worlds' houses and plants.
    pub fn lamp3(&self, f: &mut Frame, lights: &mut Lights, p: &Inst, cam: V3) {
        let far = (p.m.t - cam).len();
        if far > 46.0 {
            return;
        }
        let gold = v3(1.0, 0.72, 0.36);
        let (at, r, c, glow) = match p.mesh as usize {
            id::STILT_HUT => (v3(0.0, 1.9, 1.5), 6.5, gold * 0.9, 0xffc870),
            id::PAPER_LANTERN => (v3(0.0, 0.3, 0.0), 5.0, v3(1.0, 0.66, 0.40) * 0.8, 0xffb060),
            id::MOLE_HOUSE => (v3(0.4, 1.0, 1.9), 6.0, gold * 0.9, 0xffc060),
            id::FORGE => (v3(0.0, 0.8, 1.7), 11.0, v3(1.0, 0.46, 0.14) * 1.2, 0xff7a2a),
            id::MINE_FRAME => (v3(-0.66, 2.4, 0.5), 7.0, gold, 0xffc870),
            id::GLOWCAP => (v3(0.1, 1.9, 0.0), 6.5, v3(0.30, 0.95, 0.85), 0x7af0dc),
            id::GIANT_TREE => (v3(0.7, 2.0, 2.2), 12.0, v3(1.0, 0.78, 0.40) * 1.1, 0xffd880),
            id::SHELL_HUT => (v3(0.62, 1.3, 1.3), 7.0, gold, 0xffc870),
            id::LOTUS if far < 24.0 => (v3(0.0, 0.5, 0.0), 2.6, v3(1.0, 0.6, 0.75) * 0.6, 0xffb0d0),
            id::ORE if far < 24.0 => (v3(0.0, 0.9, 0.3), 3.4, v3(0.4, 0.9, 1.0) * 0.7, 0x7ae0ff),
            id::DREAM_DOOR => (v3(0.3, 1.4, 0.7), 7.0, v3(1.0, 0.85, 0.6), 0xffe8b8),
            id::STARFLOWER if far < 24.0 => (v3(0.0, 0.6, 0.0), 2.6, v3(1.0, 0.85, 0.5) * 0.6, 0xffe8a0),
            id::LAVA => (v3(0.0, 0.9, 0.0), 9.0, v3(1.0, 0.36, 0.08) * 1.1, 0xff6a24),
            id::HOT_AIR => (v3(0.0, 2.5, 0.0), 8.0, gold, 0xffb050),
            _ => return,
        };
        let at = if p.mesh == id::LAVA as u32 { p.m.t + UP } else { p.m.point(at) };
        lights.add(at, r, c, 0.4);
        f.sprite(spr::GLOW, at, r * 0.16, glow, 0.42 * sat(f.mood.lamp));
    }

    /// What drifts in the air of the new worlds.
    fn weather3(&self, f: &mut Frame, time: f32) {
        let realm = self.level.realm;
        if realm < 7 {
            return;
        }
        let g = &self.game;
        let cam = f.cam;
        let wrap = |v: f32, s: f32| (fract(v / s) - 0.5) * s;
        let mist = f.mood.haze > 0.008;
        let wild = realm == 8 && f.mood.lamp > 1.45;
        let n = match realm { 7 => if mist { 46 } else { 34 }, 8 => if wild { 130 } else { 60 }, 9 => 90, _ => 80 };
        let box3 = v3(26.0, 13.0, 26.0);
        for k in 0..n {
            let h = hash2(k, 77);
            let (a, b, c) = (unit(h), unit(h.wrapping_mul(0x9E3779B1)), unit(h.wrapping_mul(0x85EBCA77)));
            let drift = match realm {
                7 => v3(time * 0.35 + sin(time * 0.4 + b * 9.0) * 0.8, 0.25 * sin(time * 0.5 + a * 9.0), cos(time * 0.3 + c * 9.0) * 0.9),
                8 => v3(sin(time * 0.9 + a * 9.0) * 0.9 + time * 0.3, time * mix(0.7, if wild { 4.4 } else { 1.9 }, b), cos(time * 0.8 + c * 9.0) * 0.9),
                9 => v3(sin(time * 0.6 + a * 9.0) * 1.4, sin(time * 0.35 + b * 12.0) * 0.9 + time * 0.12, cos(time * 0.5 + c * 9.0) * 1.4),
                _ => v3(sin(time * 0.3 + a * 9.0) * 0.8, -time * mix(0.12, 0.35, b), time * 0.15),
            };
            let q = v3(a * box3.x, b * box3.y, c * box3.z) + drift;
            let p = cam + v3(wrap(q.x - cam.x, box3.x), wrap(q.y - cam.y, box3.y), wrap(q.z - cam.z, box3.z));
            let twinkle = max(sin(time * (0.8 + a) + b * 20.0), 0.0);
            match realm {
                7 => {
                    if mist {
                        f.sprite(spr::PUFF, v3(p.x, 0.3 + 0.7 * b, p.z), 1.6 + 1.6 * a, 0xc8c4e0, 0.10);
                    } else if p.y > 0.1 {
                        f.sprite(spr::GLOW, p, 0.07 + 0.05 * a, 0xffe2b0, 0.65 * twinkle);
                    }
                }
                8 => {
                    if k % 4 == 0 {
                        f.sprite(spr::DISC, v3(p.x, p.y - 2.0 * fract(time * 0.1 + b), p.z), 0.028 + 0.02 * a, 0x8a8084, 0.7);
                    } else {
                        f.sprite(spr::GLOW, p, 0.05 + 0.07 * a, if k % 3 == 0 { 0xffd27a } else { 0xff7a34 }, 0.9 * (0.35 + 0.65 * twinkle));
                    }
                }
                9 => {
                    let c = if k % 4 == 0 { 0x9affe0 } else if k % 7 == 0 { 0xe0a8ff } else { 0xd8ff8a };
                    f.sprite(spr::GLOW, p, 0.15 + 0.12 * a, c, 0.95 * twinkle);
                }
                _ => {
                    f.sprite(if k % 5 == 0 { spr::SPARK } else { spr::GLOW }, p, if k % 5 == 0 { 0.22 } else { 0.08 }, if k % 3 == 0 { 0xffe8b0 } else { 0xd8dcff }, 0.8 * twinkle);
                }
            }
        }
        if realm == 8 {
            // Glow over the pools of fire.
            for (x, z, r) in crate::realm3::LAVA_POOLS {
                let p = self.on_ground(x, z);
                if (p - cam).len() < 70.0 {
                    f.sprite(spr::GLOW, p + UP * 0.6, r * 1.5, 0xff6a24, 0.22 + 0.05 * sin(time * 2.0 + x));
                }
            }
        }
        let _ = g;
    }
}
