//! Draws what the second part adds.

use crate::World;
use crate::actors;
use crate::frame::*;
use crate::game::*;
use crate::math::*;
use crate::models::id;
use crate::play2::TRAIN_TAG;
use crate::realm::*;
use crate::ride::PACE;
use crate::story::*;
use crate::things::*;

/// The lights that this part asks for.
pub struct Lights {
    pub list: [Lamp; 40],
    pub n: usize,
}
impl Lights {
    pub fn add(&mut self, p: V3, r: f32, c: V3, clears: f32) {
        if self.n < 40 {
            self.list[self.n] = Lamp { p, r, c, clears };
            self.n += 1;
        }
    }
}
const WARM: V3 = V3 { x: 1.0, y: 0.70, z: 0.34 };
const _: u32 = TRAIN_TAG;

pub fn add(f: &mut Frame, mesh: usize, m: M34, key: u32, glow: f32, tint: u32) {
    let i = f.add(mesh, m, key);
    f.insts[i].glow = glow;
    f.insts[i].tint = tint;
}
pub fn cube3(s: f32) -> V3 {
    v3(s, s, s)
}

/// Somebody, by who they are.
pub fn person(f: &mut Frame, g: &Game, who: u32, p: V3, yaw: f32, key: u32, hop: f32, talks: bool) {
    let time = g.time;
    let bob = if talks { 0.05 * abs(sin(time * 9.0)) } else { 0.0 };
    let s = 1.0 + 0.05 * sin(time * 2.2 + key as f32) + 0.10 * hop;
    let m = |size: f32| M34::yaw(yaw, p + UP * (max(hop, 0.0) * 0.3 + bob)).scaled(v3(size * (2.0 - s), size * s, size * (2.0 - s)));
    let ball = |f: &mut Frame, r: f32| f.ball(p + UP * r, r);
    if who >= Who::Night as u32 && who != Who::Tin as u32 {
        crate::draw3::person3(f, g, who, p, yaw, key, hop, talks);
    } else if who == Who::Deol as u32 {
        add(f, id::CONDUCTOR, m(1.05), key, 0.0, 0);
        ball(f, 0.5);
    } else if who == Who::Kkong as u32 || who == Who::Halbae as u32 {
        let old = who == Who::Halbae as u32;
        add(f, id::PENGUIN, m(if old { 1.4 } else { 1.0 }), key, 0.0, if old { hex(0x8a93a8) | 60 << 24 } else { 0 });
        if old {
            // The stationmaster's cap.
            add(f, id::RAINCOAT, m(1.4).moved(v3(0.0, 1.16, 0.0)).scaled(v3(0.62, 0.5, 0.62)), key + 16, 0.0, hex(0xa83c48) | 235 << 24);
        }
        ball(f, 0.4);
    } else if who == Who::Sabak as u32 {
        add(f, id::FENNEC, m(1.15), key, 0.0, 0);
        ball(f, 0.45);
    } else if who == Who::Hoo as u32 || who == Who::Letter as u32 {
        let small = who == Who::Letter as u32;
        let up = UP * (0.35 + 0.14 * sin(time * 1.9 + key as f32));
        let size = if small { 0.72 } else { 1.15 };
        let q = M34::yaw(yaw, p + up + UP * bob).then(&M34::roll(0.07 * sin(time * 1.3 + key as f32))).scaled(cube3(size));
        add(f, id::GHOST, q, key, 0.22, 0);
        if small {
            add(f, id::LETTER, q.moved(v3(0.0, 0.42, 0.5)).scaled(cube3(0.8)), key + 16, 0.35, 0);
        } else {
            add(f, id::CAP, q.moved(v3(0.0, 1.18, 0.0)).scaled(v3(0.5, 0.55, 0.5)), key + 16, 0.0, hex(0x3a3052) | 225 << 24);
        }
        f.sprite(spr::GLOW, p + up + UP * 0.7, 1.3 * size, 0xc8d4ff, 0.25);
    } else if who == Who::Jack as u32 {
        let q = m(1.0);
        add(f, id::RAINCOAT, q.moved(v3(0.0, 0.62, 0.0)).scaled(v3(1.5, 2.2, 1.5)), key, 0.0, hex(0x4a3560) | 240 << 24);
        add(f, id::PUMPKIN, q.moved(v3(0.0, 1.15, 0.0)).then(&M34::roll(0.1 * sin(time * 1.7))).scaled(cube3(1.05)), key + 16, 0.5, 0);
        add(f, id::CAP, q.moved(v3(0.0, 2.18, 0.0)).scaled(v3(0.9, 1.1, 0.9)), key + 32, 0.0, hex(0x2c2440) | 240 << 24);
        f.sprite(spr::GLOW, p + UP * 1.7 + v3(sin(yaw), 0.0, cos(yaw)) * 0.8, 1.4, 0xffb040, 0.4);
        ball(f, 0.6);
    } else if who == Who::Memory as u32 {
        // A book that flies by flapping its covers.
        let up = p + UP * (1.0 + 0.2 * sin(time * 5.0));
        let flap = 0.55 + 0.45 * sin(time * 16.0);
        for s in [-1.0f32, 1.0] {
            let q = M34::yaw(yaw, up).then(&M34::roll(s * flap)).moved(v3(s * 0.42, 0.0, 0.0)).then(&M34::pitch(PI * 0.5));
            add(f, id::LETTER, q.scaled(v3(1.6, 3.4, 2.0)), key + if s < 0.0 { 0 } else { 16 }, 0.35, hex(0xb8483c) | 120 << 24);
        }
        f.sprite(spr::GLOW, up, 1.6, 0xffe0a0, 0.4);
    } else if who == Who::Nasa as u32 {
        add(f, id::SCRAPBOT, m(1.35), key, 0.0, hex(0xb08a6a) | 90 << 24);
        add(f, id::SCARF, m(1.35).moved(v3(0.0, 0.76, 0.0)).scaled(v3(1.7, 1.6, 1.7)), key + 16, 0.0, hex(0x6f5a9c) | 235 << 24);
        ball(f, 0.5);
    } else if who == Who::Ttori as u32 {
        let mut q = g.pose2;
        (q.p, q.yaw) = (p, yaw);
        actors::ttori(f, &q, key, 0);
    } else if who == Who::Kkami as u32 {
        actors::kkami(f, p, yaw, time, 1.0, if hop > 0.0 { 0.5 } else { 0.0 }, key >> 6 & 7);
    } else if who == Who::Hana as u32 {
        actors::girl(f, p, yaw, time, false, 0.0);
    } else if who == Who::Noise as u32 || who == Who::Tin as u32 {
        add(f, id::SCRAPBOT, m(1.0), key, 0.0, [0x9fb4c4, 0xc4a08a, 0x9ac4a4, 0xc49ab0][(key >> 5) as usize % 4] | 110 << 24);
        ball(f, 0.4);
    } else {
        let cap = match who { 4 => 0xff9fb6, 5 => 0xa9714a, 6 => 0x8fa8d8, _ => [0xe2574c, 0x5a8fd0, 0xf0a63e, 0x6fbf7a][(key >> 5) as usize % 4] };
        let elder = who == Who::Moram as u32;
        actors::folk(f, p, yaw, if elder { 1.55 } else { 1.1 }, elder, if elder { 0 } else { cap }, hop, key >> 6 & 255);
    }
}

fn flame(f: &mut Frame, p: V3, size: f32, time: f32, seed: f32) {
    for k in 0..5 {
        let t = fract(time * 1.5 + k as f32 * 0.2 + seed);
        let q = p + v3(0.12 * sin(time * 7.0 + k as f32 * 2.0), t * 1.1, 0.12 * cos(time * 6.0 + k as f32 * 1.7)) * size;
        f.sprite(spr::GLOW, q, size * mix(0.75, 0.2, t), if t < 0.4 { 0xffe08a } else { 0xff8a3a }, 0.9 * (1.0 - t));
    }
    f.sprite(spr::GLOW, p + UP * 0.4 * size, 2.0 * size, 0xff9a40, 0.45);
}

/// The dark and restless cloud around whoever makes the noise.
fn noise(f: &mut Frame, p: V3, k: f32, time: f32, size: f32) {
    let cam = f.cam;
    for i in 0..3 {
        let a = time * (0.5 + 0.2 * i as f32) + i as f32 * 2.1;
        let s = size * (0.7 + 0.12 * sin(time * 3.0 + i as f32)) * mix(0.5, 1.0, k);
        add(f, id::HEART, M34::yaw(a, p + v3(sin(a), 0.4 * sin(a * 1.7), cos(a)) * (size * 0.4)).scaled(cube3(s)), 47100 + i * 16, 0.0, 0);
    }
    for i in 0..(26.0 * k) as i32 {
        let h = hash2(i, (time * 14.0) as i32);
        let (a, b, r) = (unit(h) * TAU, unit(h >> 5) * 2.0 - 1.0, size * (0.9 + 0.8 * unit(h >> 11)));
        let q = (1.0 - b * b).max(0.0).sqrt();
        let at = p + v3(sin(a) * q, b, cos(a) * q) * r;
        f.sprite(if i % 2 == 0 { spr::SPARK } else { spr::DISC }, at, 0.10 + 0.14 * unit(h >> 3), if i % 3 == 0 { 0xffffff } else { 0x7ff0e0 }, 1.0);
    }
    for i in 0..(10.0 * k) as i32 {
        let a = time * 0.8 + i as f32 * 0.63;
        f.sprite(spr::WISP, p + v3(sin(a), 0.6 * sin(a * 1.7), cos(a)) * (size * 1.3), size * 0.9, 0x0c1a22, 0.6);
    }
    let _ = cam;
}

impl World {
    pub fn emit2(&self, f: &mut Frame, lights: &mut Lights) {
        let g = &self.game;
        let time = g.time;
        let cam = f.cam;
        let realm = self.level.realm;
        f.sea_y = self.level.sea_y;
        let teal = realm != 0 || g.chapter >= 8;
        (f.dark, f.vein, f.edge) = if teal { (v3(0.03, 0.075, 0.10), v3(0.35, 0.95, 0.85), v3(0.20, 0.62, 0.60)) } else { (v3(0.075, 0.045, 0.13), v3(0.55, 0.16, 0.42), v3(0.52, 0.20, 0.55)) };
        f.moss = [v3(0.45, 0.68, 0.32), v3(0.96, 0.98, 1.0), v3(0.95, 0.80, 0.55), v3(0.40, 0.44, 0.30), v3(0.25, 0.62, 0.55), v3(0.36, 0.40, 0.48), v3(0.84, 0.82, 0.78), v3(0.62, 0.72, 0.42), v3(0.42, 0.34, 0.34), v3(0.30, 0.66, 0.50), v3(0.52, 0.56, 0.90)][realm as usize % 11];
        if g.flash > 0.0 && f.fade_by < 0.4 {
            f.fade = v3(0.92, 0.97, 1.0);
            f.fade_by = max(f.fade_by, g.flash * g.flash * 0.45);
        }
        if matches!(g.sp, sp::STORM | sp::CARRY) {
            f.mood.haze += g.sp_x[0] * if g.sp == sp::STORM { 0.045 } else { 0.022 };
        }

        if realm == 6 {
            // Lamps of many colors drift between the balls, and a ring turns over the prism.
            let c = GARDEN;
            for (k, (hue, light)) in [(0xff4a3a, v3(1.0, 0.16, 0.10)), (0x4aff6a, v3(0.12, 1.0, 0.24)), (0x4a7aff, v3(0.14, 0.34, 1.0)), (0xffc85a, v3(1.0, 0.72, 0.30)), (0xe06aff, v3(0.85, 0.22, 1.0))].iter().enumerate() {
                let a = time * (0.22 + 0.05 * k as f32) * if k & 1 == 0 { 1.0 } else { -1.0 } + k as f32 * 1.2566;
                let r = 5.2 + 3.2 * sin(time * 0.17 + k as f32 * 2.0);
                let p = c + v3(sin(a) * r, 1.7 + 0.9 * sin(time * 0.6 + k as f32 * 1.7), cos(a) * r);
                add(f, id::BULB, M34::at(p).scaled(cube3(1.5)), 43000 + k as u32 * 16, 1.0, hex(*hue) | 255 << 24);
                f.sprite(spr::GLOW, p, 0.9, *hue, 0.45);
                lights.add(p, 11.0, *light * 1.15, 1.0);
            }
            add(f, id::RING, M34::yaw(time * 0.5, c + UP * 3.4).then(&M34::pitch(0.5 * sin(time * 0.4))).scaled(v3(0.62, 0.62, 0.62)), 43200, 0.55, 0);
        }

        for (i, e) in g.ents.iter().enumerate() {
            let key = 42000 + i as u32 * 16;
            let far = (e.p - cam).len();
            if far > 150.0 {
                continue;
            }
            match e.kind {
                kind::NPC => {
                    let me = g.pl.p - e.p;
                    let talk = match cmd(e.id as usize) { Some(C::Npc(_, _, _, _, _, t)) => !t.is_empty(), _ => false };
                    let yaw = if me.len() < 7.0 && talk { atan2(me.x, me.z) } else { e.yaw };
                    let runs = g.sp == sp::TAG && e.id == u32::MAX;
                    let hop = if runs { max(sin(time * 13.0), 0.0) * 1.3 } else if !talk && e.id != u32::MAX && !(e.state >= Who::Night as u32 && !matches!(g.chapter, 32 | 42) && g.fest == 0) { max(sin(time * 4.6 + i as f32 * 1.7), 0.0) } else { 0.0 };
                    let talks = g.line_who == e.state && g.texts[ui::LINE].len > 0;
                    person(f, g, e.state, e.p, yaw, 30000 + i as u32 * 64, hop, talks);
                    if talk && e.on == 0 {
                        f.sprite(spr::SPARK, e.p + UP * 2.3, 0.4 + 0.08 * sin(time * 4.0), 0xfff0c0, 0.9);
                    }
                }
                kind::SPOT => {
                    let mesh = (e.state & 0xffff) as usize;
                    let jar = mesh == id::JAR && self.level.realm == 2;
                    if jar && e.on == 0 {
                        // Spilled water that runs back into its jar.
                        for k in 0..12 {
                            let q = fract(time * 0.45 + k as f32 * 0.083);
                            let a = k as f32 * 2.4;
                            let out = 1.3 * (1.0 - q) * (1.0 - q);
                            let y = 0.06 + 1.5 * q * (1.55 - q);
                            f.sprite(spr::GLOW, e.p + v3(sin(a) * out, y, cos(a) * out), 0.16 + 0.05 * (1.0 - q), 0x8ad4ff, 0.75);
                        }
                    }
                    if mesh != 0 && !(jar && e.on != 0) {
                        let size = match mesh { id::CHESTNUT => 1.2, id::LETTER => 1.6, id::PILLOW => 0.7, id::BLANKET => 0.6, _ => 1.0 };
                        let up = if mesh == id::LETTER { 1.1 } else if mesh == id::PAPERSTAR { 0.6 } else if mesh == id::STARBABY { 0.62 } else { 0.0 };
                        let size = if mesh == id::STARBABY {
                            // On a pillow. Asleep it breathes slowly, awake it fidgets.
                            add(f, id::PILLOW, M34::yaw(e.yaw, e.p).scaled(cube3(0.62)), key + 8, 0.05, 0);
                            let calm = if e.on != 0 { 0.05 * sin(time * 1.5) } else { 0.09 * sin(time * 9.0 + i as f32) };
                            f.sprite(spr::GLOW, e.p + UP * 0.7, 1.4 + calm * 3.0, 0xffe6a0, if e.on != 0 { 0.16 } else { 0.32 });
                            lights.add(e.p + UP * 0.9, 4.0, WARM * if e.on != 0 { 0.3 } else { 0.6 }, 0.0);
                            1.1 * (1.0 + calm)
                        } else { size };
                        // Lanterns are there to be put out.
                        let lamp = mesh == id::LANTERN;
                        let glow = if lamp { if e.on == 0 { 1.0 + 0.08 * sin(time * 8.0 + i as f32) } else { 0.0 } } else { 0.2 };
                        add(f, mesh, M34::yaw(e.yaw, e.p + UP * up).scaled(cube3(size)), key | crate::draw3::ghostly(e.state), glow, 0);
                        if lamp && e.on == 0 {
                            lights.add(e.p + UP * 1.56, 7.6, WARM, 1.0);
                            f.sprite(spr::GLOW, e.p + UP * 1.56, 1.5, 0xffbe58, 0.62);
                        }
                    }
                    if e.on == 0 {
                        f.sprite(spr::SPARK, e.p + UP * 1.7, 0.55 + 0.12 * sin(time * 4.0), 0xfff0c0, 0.9);
                        f.beam(e.p + UP * 1.7, e.p + UP * 6.0, 0.14, 0.04, 0xffe0a0, 0.35);
                    }
                }
                kind::FIRE => {
                    add(f, id::CAMPFIRE, M34::yaw(i as f32, e.p), key, 0.0, 0);
                    if e.on != 0 {
                        let lick = 1.0 + 0.16 * sin(time * 11.0 + i as f32);
                        add(f, id::FLAME, M34::yaw(time * 2.0 + i as f32, e.p + UP * 0.12).scaled(v3(1.25, 1.35 * lick, 1.25)), key + 8, 0.7, 0);
                        flame(f, e.p + UP * 0.35, 1.0, time, i as f32 * 0.37);
                        lights.add(e.p + UP * 1.0, 8.5, WARM * 1.1, 1.0);
                    }
                }
                kind::ORB if e.on == 0 => {
                    let p = e.p + UP * (0.12 * sin(time * 2.0 + i as f32));
                    let mesh = if e.state == 0 { id::SEED } else { (e.state & 0xffff) as usize };
                    let hidden = crate::draw3::ghostly(e.state);
                    let size = if hidden != 0 { 3.4 } else { 1.0 } * match mesh { id::BULB => 1.4, id::SEED => 2.2, id::JELLY => 0.8, id::LETTER => 1.7, _ => 1.0 };
                    add(f, mesh, M34::yaw(time * 1.2 + i as f32, p).scaled(cube3(size)), key | hidden, if hidden != 0 { 1.2 } else { 0.5 }, 0);
                    if hidden != 0 {
                        // Nothing in the air: only a shimmer on the water below.
                        f.sprite(spr::GLOW, v3(p.x, 0.08, p.z), 0.5, 0xffe6a0, 0.14 + 0.10 * sin(time * 3.0 + i as f32));
                        continue;
                    }
                    f.sprite(spr::GLOW, p, 1.4, 0xffe6a0, 0.5);
                    f.beam(p, p + UP * 9.0, 0.26, 0.05, 0xffe6a0, 0.3);
                    lights.add(p, 5.0, WARM * 0.7, 0.0);
                }
                kind::SWITCH => {
                    let on = e.on as i32 as f32;
                    add(f, id::STREETLAMP, M34::at(e.p).scaled(v3(1.0, 0.72, 1.0)), key, on, 0);
                    if e.on != 0 {
                        f.sprite(spr::GLOW, e.p + UP * 2.95, 2.0 + e.t, 0xffd070, 0.65);
                        lights.add(e.p + UP * 2.9, 8.0, WARM, 0.8);
                    } else {
                        f.sprite(spr::GLOW, e.p + UP * 2.95, 0.7 + e.t, 0x6f9ac0, 0.3);
                    }
                }
                kind::BIGLAMP => {
                    let on = e.on as i32 as f32;
                    add(f, id::GREATLAMP, M34::at(e.p).scaled(cube3(0.8)), key, on, 0);
                    if e.on != 0 {
                        f.sprite(spr::GLOW, e.p + UP * 2.7, 9.0, 0xffdc8a, 0.7);
                        lights.add(e.p + UP * 2.7, 30.0, WARM * 1.2, 1.0);
                        for k in 0..2 {
                            let a = time * 0.35 + k as f32 * PI;
                            f.beam(e.p + UP * 2.7, e.p + UP * 2.7 + v3(sin(a), -0.05, cos(a)) * 240.0, 1.4, 15.0, 0xfff0c0, 0.25);
                        }
                    }
                }
                kind::DECOR => {
                    let mesh = (e.state & 0xffff) as usize;
                    let key = key | crate::draw3::ghostly(e.state);
                    let phase = i as f32 * 1.9;
                    match mesh {
                        id::GHOST if g.chapter == 38 => {
                            // Painted one after another, each in a color of its own.
                            let on = g.paint > e.id * 2;
                            let c = [0xff9a3c, 0x5ab4ff, 0xb07af0, 0xff7a9a, 0x7ae0b4][e.id as usize % 5];
                            let p = e.p + UP * (0.16 * sin(time * 1.3 + phase) + if on { 0.12 * abs(sin(time * 5.0 + phase)) } else { 0.0 });
                            let me = g.pl.p - p;
                            add(f, mesh, M34::yaw(atan2(me.x, me.z), p), key, if on { 0.35 } else { 0.15 }, if on { hex(c) | 200 << 24 } else { 0 });
                            if on {
                                f.sprite(spr::GLOW, p + UP * 0.8, 1.7, c, 0.30);
                                lights.add(p + UP, 4.5, unpack(hex(c)) * 0.6, 0.0);
                            }
                        }
                        id::STARBABY => {
                            let p = e.p + UP * (0.10 * sin(time * 1.6 + phase));
                            let me = cam - p;
                            add(f, mesh, M34::yaw(atan2(me.x, me.z) + 0.3 * sin(time * 0.8 + phase), p).scaled(cube3(1.2)), key, 0.22, 0);
                            f.sprite(spr::GLOW, p, 1.3, 0xffe6a0, 0.24);
                            lights.add(p, 4.0, WARM * 0.5, 0.0);
                        }
                        id::LANTERN => {
                            add(f, mesh, M34::yaw(e.yaw, e.p), key, e.on as i32 as f32, 0);
                            if e.on != 0 {
                                lights.add(e.p + UP * 1.56, 7.6, WARM, 1.0);
                                f.sprite(spr::GLOW, e.p + UP * 1.56, 1.5, 0xffbe58, 0.62);
                            }
                        }
                        id::OTTER_FLOAT => add(f, mesh, M34::yaw(e.yaw + 0.3 * sin(time * 0.3 + phase), v3(e.p.x, 0.02 + 0.03 * sin(time * 1.7 + phase), e.p.z)).scaled(cube3(0.7)), key, 0.4, 0),
                        id::NIGHT_HAND => add(f, mesh, M34::yaw(0.0, e.p + UP * (0.25 * sin(time * 0.8))), key, 0.25, 0),
                        id::BLANKET | id::PILLOW => add(f, mesh, M34::yaw(e.yaw, e.p).scaled(cube3(0.8)), key, 0.12, 0),
                        id::MUSICBOX | id::CAMERA | id::SOUP_POT | id::PICNIC | id::TALL_MIRROR => add(f, mesh, M34::yaw(PI, e.p), key, 0.1, 0),
                        id::GHOST | id::JELLY => {
                            let up = UP * (0.3 * sin(time * 1.3 + phase) + 0.3);
                            let turn = if mesh == id::GHOST { e.yaw + 0.5 * sin(time * 0.7 + phase) } else { e.yaw };
                            let puff = 1.0 + 0.10 * sin(time * 2.6 + phase);
                            add(f, mesh, M34::yaw(turn, e.p + up).scaled(v3(puff, 2.0 - puff, puff)), key, if mesh == id::GHOST { 0.2 } else { 0.45 }, 0);
                            if mesh == id::JELLY {
                                f.sprite(spr::GLOW, e.p + up, 2.2, 0x8ff0ff, 0.35);
                                lights.add(e.p + up, 7.0, v3(0.35, 0.85, 1.0), 0.6);
                            } else {
                                f.sprite(spr::GLOW, e.p + up + UP * 0.7, 1.3, 0xc8d4ff, 0.22);
                            }
                        }
                        id::PENGUIN | id::SCRAPBOT | id::FENNEC => {
                            let hop = max(sin(time * 5.0 + phase), 0.0);
                            add(f, mesh, M34::yaw(e.yaw, e.p + UP * hop * 0.3).scaled(cube3(1.0)), key, 0.0, 0);
                        }
                        id::LETTER => {
                            add(f, mesh, M34::yaw(e.yaw, e.p).then(&M34::roll(0.3 * sin(time * 3.0 + phase))).scaled(cube3(1.7)), key, 0.5, 0);
                            f.sprite(spr::GLOW, e.p, 1.1, 0xfff0c0, 0.45);
                        }
                        id::STREETLAMP | id::CROOKLAMP => add(f, mesh, M34::yaw(e.yaw, e.p), key, e.on as i32 as f32, 0),
                        _ => add(f, mesh, M34::yaw(e.yaw, e.p), key, 0.3, 0),
                    }
                }
                _ => {}
            }
        }

        // The little one, and the noise.
        if g.ttori != 0 && g.sp != sp::LINK && g.sp != sp::ROLL {
            actors::ttori(f, &g.pose2, 57000, g.ttori_look);
            if g.noise <= 0.0 {
                lights.add(g.ttori_p + UP * 1.4, 5.0, WARM * 0.7, 0.8);
            }
        }
        if g.noise > 0.0 && g.unseen != 0 {
            // A nightmare as large as a house, in the water only.
            for i in 0..3 {
                let a = time * (0.5 + 0.2 * i as f32) + i as f32 * 2.1;
                add(f, id::SHADE, M34::yaw(a, g.noise_p - UP * 1.7 + v3(sin(a), 0.0, cos(a)) * 0.7).scaled(v3(2.6, 3.0 + 0.3 * sin(time * 3.0 + a), 2.6)), 47100 + i * 16 | crate::realm3::MIRRORED, 0.0, 0);
            }
            let to = v3(g.pl.p.x - g.noise_p.x, 0.0, g.pl.p.z - g.noise_p.z).norm();
            for s in [-1.0f32, 1.0] {
                let p = g.noise_p + to * 2.0 + v3(to.z, 0.0, -to.x) * (s * 0.75) + UP * 2.6;
                add(f, id::BULB, M34::at(p).scaled(v3(4.2, 5.6, 4.2)), 47160 + if s < 0.0 { 0 } else { 16 } | crate::realm3::MIRRORED, 1.0, hex(0xff5a7a) | 235 << 24);
            }
        } else if g.noise > 0.0 && (g.noise_p - cam).len() < 160.0 {
            noise(f, g.noise_p, g.noise, time, if g.sp == sp::CHASE { 3.4 } else { 1.9 * mix(0.6, 1.0, g.noise) });
            if g.sp == sp::CHASE {
                f.sprite(spr::EYES, g.noise_p + (cam - g.noise_p).norm() * 3.4 + UP * 0.8, 2.0, 0xa8fff0, 1.0);
            }
        }

        // The train.
        if g.train == 3 && g.sp == sp::DASH {
            for k in 0..4 {
                let (p, yaw, pitch) = self.car(k as f32 * 8.0);
                let m = M34::yaw(yaw, p).then(&M34::pitch(pitch));
                if realm == 8 {
                    // Mine carts with planks over them.
                    add(f, id::CART, m.scaled(v3(2.9, 2.95, 3.0)), 49000 + k * 32, 0.4, 0);
                    add(f, id::PIER, m.moved(v3(0.0, 3.40, 0.0)).then(&M34::yaw(PI * 0.5, ZERO)).scaled(v3(2.2, 1.0, 2.2)), 49016 + k * 32, 0.0, 0);
                    for s in [-1.0f32, 1.0] {
                        let h = hash2(k as i32 * 2 + s as i32, (time * 24.0) as i32);
                        let spark = m.point(v3(s * 1.5, 0.1, 2.2 - 4.4 * unit(h)));
                        f.sprite(spr::SPARK, spark + UP * unit(h >> 5) * 0.5, 0.5, 0xffc860, 0.9);
                        f.beam(spark, spark - M34::yaw(yaw, ZERO).dir(v3(0.0, -0.5, 1.6)), 0.05, 0.01, 0xffa040, 0.8);
                    }
                    continue;
                }
                add(f, if k == 0 { id::ENGINE } else { id::CAR }, m, 49000 + k * 32, if k == 0 { 1.0 } else { 0.5 }, 0);
            }
            for k in 0..9 {
                let (p, yaw, pitch) = self.car(k as f32 * 8.0 - 32.0);
                add(f, id::RAIL, M34::yaw(yaw, p - UP * 0.25).then(&M34::pitch(pitch)).then(&M34::yaw(PI * 0.5, ZERO)), 49200 + k * 16, 0.9, 0);
            }
            let (p, yaw, _) = self.car(0.0);
            let smoke = M34::yaw(yaw, p).point(v3(0.0, 4.0, 1.9));
            for k in 0..if realm == 8 { 0 } else { 7 } {
                let t = fract(time * 0.9 + k as f32 / 7.0);
                f.sprite(spr::PUFF, smoke + v3(-sin(yaw) * t * 12.0, t * 2.6, -cos(yaw) * t * 12.0), 0.4 + 1.6 * t, 0xf4f0ff, 0.5 * (1.0 - t));
            }
            lights.add(M34::yaw(yaw, p).point(v3(0.0, 2.4, 5.0)), 14.0, WARM * 1.2, 1.0);
            self.barriers(f, time);
        } else if g.train != 0 {
            let d = v3(sin(g.train_yaw), 0.0, cos(g.train_yaw));
            let shiver = UP * (0.02 * sin(time * 31.0) * sat(g.train_v * 0.2 + 0.2));
            for k in 0..3 {
                let p = g.train_p - d * (k as f32 * 7.7) + shiver;
                add(f, if k == 0 { id::ENGINE } else { id::CAR }, M34::yaw(g.train_yaw, p), 49000 + k * 32, if g.train_v != 0.0 || g.nameless == 0 { 0.9 } else { 0.2 }, 0);
                if k > 0 {
                    lights.add(p + UP * 2.3, 6.0, WARM * 0.7, 0.4);
                }
            }
            lights.add(g.train_p + d * 4.0 + UP * 2.0, 9.0, WARM, 0.6);
            for k in 0..5 {
                let t = fract(time * 0.5 + k as f32 / 5.0);
                f.sprite(spr::PUFF, g.train_p + d * 1.9 + UP * (4.0 + t * 3.0) - d * (t * g.train_v), 0.3 + 1.1 * t, 0xf4f0ff, 0.45 * (1.0 - t));
            }
        }

        if realm != 0 {
            self.lamps_of(f, lights, cam);
            self.floors(f, time, cam);
        }
        self.scene2(f, lights, time);
        self.weather_of(f, time);
        self.emit3(f, lights);
    }

    /// What stands in the way on the roof.
    fn barriers(&self, f: &mut Frame, time: f32) {
        let g = &self.game;
        let (p, yaw, _) = self.car(8.0);
        let m = M34::yaw(yaw, p);
        let realm = self.level.realm;
        for (n, q) in self.course().iter().enumerate().skip(1) {
            let z = (q[0] - g.sp_t) * PACE;
            if !(-9.0..58.0).contains(&z) {
                continue;
            }
            let key = 45000 + (n as u32 % 40) * 48;
            let rise = smooth(58.0, 42.0, z);
            match q[1] as i32 {
                0 => {
                    // One side is free.
                    for lane in 0..3 {
                        let x = lane as f32 - 1.0;
                        if abs(x - q[2]) < 0.5 {
                            continue;
                        }
                        let at = m.point(v3(x * 0.95, 3.4 - 6.0 * (1.0 - rise), z));
                        let (mesh, s) = match realm { 1 => (id::ICE, v3(1.2, 1.0, 1.2)), 2 => (id::PILLAR, v3(0.55, 0.5, 0.55)), 3 => (id::FROWN, v3(1.0, 1.4, 1.0)), 0 => (id::ROCK, v3(1.1, 2.6, 1.1)), 8 => (id::BASALT, v3(0.62, 0.8, 0.62)), _ => (id::SHADE, v3(1.1, 1.3, 1.1)) };
                        add(f, mesh, M34::yaw(yaw + x, at).scaled(s), key + lane * 16, 0.3, 0);
                        f.sprite(spr::GLOW, at + UP * 1.0, 1.4, 0x60e8d8, 0.4 * rise);
                    }
                }
                1 => {
                    let at = m.point(v3(0.0, 3.55 - 4.0 * (1.0 - rise), z));
                    add(f, id::LOG, M34::yaw(yaw, at).scaled(v3(0.72, 0.8, 0.8)), key, 0.0, if realm == 1 { hex(0xd8ecff) | 180 << 24 } else { 0 });
                    f.sprite(spr::GLOW, at + UP * 0.4, 1.8, 0xff8a5a, 0.3 * rise);
                }
                2 => {
                    let at = m.point(v3(0.0, 4.72 + 6.0 * (1.0 - rise), z));
                    add(f, id::LOG, M34::yaw(yaw, at).scaled(v3(0.95, 1.1, 1.1)), key, 0.0, 0);
                    for s in [-1.0f32, 1.0] {
                        add(f, id::PLANK, M34::yaw(yaw, m.point(v3(s * 1.9, 3.4, z))).then(&M34::roll(PI * 0.5)).scaled(v3(1.6, 1.4, 1.0)), key + if s < 0.0 { 16 } else { 32 }, 0.0, 0);
                    }
                    f.sprite(spr::GLOW, at, 2.0, 0x9a8aff, 0.35 * rise);
                }
                _ => {
                    if g.sp_x[n % 23] == 0.0 {
                        let at = m.point(v3(q[2] * 0.95, 4.2 + 0.1 * sin(time * 3.0), z));
                        add(f, id::SEED, M34::yaw(time * 2.0, at).scaled(cube3(1.6)), key, 0.7, 0);
                        f.sprite(spr::GLOW, at, 0.8, 0xffd970, 0.6 * rise);
                    }
                }
            }
        }
    }

    /// Lamps that belong to the scenery.
    fn lamps_of(&self, f: &mut Frame, lights: &mut Lights, cam: V3) {
        let g = &self.game;
        let out = g.chapter == 16 && matches!(g.sp, sp::LAMPS);
        for p in &self.level.props[..self.level.np] {
            let (up, r, c, glow) = match p.mesh as usize {
                id::STREETLAMP if !out => (4.1, 10.0, WARM * 0.95, 0xffc870),
                id::CROOKLAMP => (2.2, 8.0, v3(1.0, 0.62, 0.22), 0xffa840),
                id::PUMPKIN => (0.6, 3.6, v3(1.0, 0.55, 0.15), 0xff9a30),
                id::CLAM => (0.8, 4.5, v3(0.9, 0.8, 1.0), 0xffe8ff),
                id::VENDING => (1.4, 4.5, v3(0.55, 0.85, 1.0), 0xa8e8ff),
                id::NEON => (0.0, 6.0, unpack(p.tint), p.tint & 0xffffff),
                _ => {
                    self.lamp3(f, lights, p, cam);
                    continue;
                }
            };
            let q = p.m.point(if p.mesh as usize == id::CROOKLAMP { v3(0.0, up, 0.7) } else if matches!(p.mesh as usize, id::PUMPKIN | id::VENDING) { v3(0.0, up, 0.8) } else { v3(0.0, up, 0.3) });
            let far = (q - cam).len();
            if far < 60.0 {
                lights.add(q, r, c, 0.5);
            }
            if far < 110.0 && f.mood.lamp > 0.6 {
                let c = if p.mesh as usize == id::NEON { swap(p.tint) } else { glow };
                f.sprite(spr::GLOW, q, if up > 3.0 { 1.9 } else { 1.1 }, c, 0.5);
                if up > 2.0 && far < 60.0 {
                    f.sprite(spr::GLOW, q, 0.45, 0xfff0c8, 0.9);
                }
            }
        }
    }

    /// Floors that move or come and go.
    fn floors(&self, f: &mut Frame, time: f32, cam: V3) {
        let g = &self.game;
        for (i, s) in self.level.solids[..self.level.ns].iter().enumerate() {
            if s.tag < FLIP_A || s.tag == TRAIN_TAG || s.tag == crate::realm3::GLASS_STEP {
                continue;
            }
            let top = s.p + UP * s.h;
            if (top - cam).len() > 110.0 {
                continue;
            }
            let key = 20000 + (i as u32 % 600) * 16;
            if s.tag == FLIP_A || s.tag == FLIP_B {
                let mesh = if s.tag == FLIP_A { id::SAND_SLAB } else { id::TIME_SLAB };
                if s.state >= 0.0 {
                    let pop = 1.0 + 0.12 * g.sp_a * sin(g.sp_a * 9.0);
                    add(f, mesh, M34::yaw(i as f32, top).scaled(v3(s.r * pop, s.r * 0.9, s.r * pop)), key, 0.15, 0);
                } else {
                    // A ring of sand where it will be.
                    for k in 0..10 {
                        let a = k as f32 * 0.628 + time * 0.8;
                        f.sprite(spr::GLOW, top + v3(sin(a), 0.0, cos(a)) * s.r, 0.2, if s.tag == FLIP_A { 0xffd68a } else { 0x9af0ff }, 0.75);
                    }
                }
            } else if s.tag == crate::realm3::DIM_STEP {
                // Moonlight that a brighter light drowns.
                if s.state >= 0.0 {
                    let k = 1.0 - s.state * 0.85;
                    add(f, id::GLASS_PAD, M34::yaw(i as f32, top).scaled(v3(s.r, 1.2, s.r)), key, 1.2 * k, hex(0xb8a8ff) | 120 << 24);
                    f.sprite(spr::GLOW, top, s.r * 1.6, 0xb0a0ff, 0.30 * k);
                } else {
                    for k in 0..5 {
                        let a = k as f32 * 1.257 + time * 0.3;
                        f.sprite(spr::GLOW, top + v3(sin(a), 0.1 * sin(time + a), cos(a)) * (s.r * 0.8), 0.10, 0xb0a0ff, 0.35 * g.pl.dim + 0.12);
                    }
                }
            } else if s.tag >= LIFT {
                let k = s.tag - LIFT;
                add(f, id::PLATE, M34::yaw(k as f32 * 0.4 + 3.3, top).scaled(v3(s.r * 0.86, 1.4, s.r * 0.86)), key, if k % 9 == 8 { 1.0 } else { 0.35 }, 0);
            }
        }
    }

    fn scene2(&self, f: &mut Frame, lights: &mut Lights, time: f32) {
        let g = &self.game;
        let realm = self.level.realm;
        let cam = f.cam;
        // Where one is going to come down: without a shadow right below, a jump is hard to judge.
        if g.pl.grounded == 0 && g.pl.air_time > 0.12 && g.swim != 1 && g.locked == 0 && g.whale == 0 {
            let y = self.floor(g.pl.p, 0.2).0;
            let drop = g.pl.p.y - y;
            if drop > 0.35 && drop < 22.0 {
                let r = 0.42 + drop * 0.03;
                for q in 0..14 {
                    let a = q as f32 / 14.0 * TAU + time * 1.2;
                    f.sprite(spr::GLOW, v3(g.pl.p.x + sin(a) * r, y + 0.10, g.pl.p.z + cos(a) * r), 0.13 + drop * 0.008, 0xfff2c0, 0.85);
                }
            }
        }
        match g.sp {
            sp::CARRY if g.sp_k == 1 => {
                let p = g.pl.p + v3(sin(g.pl.yaw + 0.9), 0.0, cos(g.pl.yaw + 0.9)) * 0.55 + UP * 0.75;
                add(f, id::EMBER, M34::yaw(time, p), 47300, 0.8, 0);
                flame(f, p, 0.25 + 0.4 * g.sp_a, time, 0.0);
                lights.add(p, 3.0 + 5.0 * g.sp_a, WARM, 0.6);
            }
            sp::WOODS => {
                let n = g.sp_n;
                for k in 0..3 {
                    let q = WOOD_GATES[k];
                    let p = self.on_ground(q[0], q[1]);
                    let yaw = atan2(q[0], q[1] - 128.0);
                    let m = M34::yaw(yaw + PI, p);
                    let key = 47400 + k as u32 * 64;
                    let right = [2usize, 0, 1, 2, 0, 3][n.min(5) as usize] == k;
                    match n {
                        0 => {
                            for s in [-1.0f32, 1.0] {
                                add(f, if right { id::PUMPKIN } else { id::FROWN }, m.moved(v3(s * 1.5, 0.0, 1.0)).scaled(cube3(1.3)), key + if s < 0.0 { 0 } else { 32 }, 0.7, 0);
                            }
                            f.sprite(spr::GLOW, p + UP * 0.9, 2.4, 0xff9a30, 0.4);
                        }
                        1 => {
                            for s in [-1.0f32, 1.0] {
                                let at = m.moved(v3(s * 1.6, 0.0, 0.9));
                                add(f, id::LANTERN, at, key + if s < 0.0 { 0 } else { 32 }, if right { 0.0 } else { 1.0 }, 0);
                                if !right {
                                    f.sprite(spr::GLOW, at.t + UP * 1.56, 1.6, 0xffbe58, 0.7);
                                }
                            }
                        }
                        4 if !right => {
                            for s in [-1.0f32, 1.0] {
                                add(f, id::GHOST, m.moved(v3(s * 1.3, 0.5 + 0.2 * sin(time * 2.0 + s), 1.0)).scaled(cube3(1.0)), key + if s < 0.0 { 0 } else { 32 }, 0.25, 0);
                            }
                        }
                        _ => {}
                    }
                    lights.add(p + UP * 3.0, 6.0, v3(0.7, 0.9, 0.5) * 0.7, 0.4);
                }
                if n == 2 {
                    // Its back is towards the right one.
                    let q = WOOD_GATES[1];
                    let p = self.on_ground(0.0, 130.0);
                    let yaw = atan2(-q[0], -(q[1] - 128.0));
                    add(f, id::GHOST, M34::yaw(yaw, p + UP * (0.5 + 0.2 * sin(time * 1.6))).scaled(cube3(1.7)), 47700, 0.25, 0);
                    f.sprite(spr::GLOW, p + UP * 1.6, 2.6, 0xc8d4ff, 0.35);
                }
            }
            sp::DANCE => {
                let q = self.course()[0];
                let (tx, tz) = World::dance_tile(g.sp_n);
                for k in 0..9 {
                    let (x, z) = (k % 3 - 1, k / 3 - 1);
                    let p = self.on_ground(q[0] + x as f32 * q[2], q[1] + z as f32 * q[2]) + UP * 0.05;
                    let on = x == tx && z == tz && g.sp_n < 32;
                    let c = if on { NOTE_COLOR[g.sp_n as usize % 5] } else { 0x3a2c58 };
                    let i = f.add(id::TILE, M34::at(p).scaled(v3(q[2] * 0.5, 1.0, q[2] * 0.5)), 47800 + k as u32 * 16);
                    f.insts[i].tint = hex(c) | 255 << 24;
                    f.insts[i].glow = if on { 0.75 + 0.25 * sin(time * 10.0) } else { 0.25 };
                    if on {
                        f.sprite(spr::GLOW, p + UP * 0.3, 2.6, c, 0.55);
                        f.beam(p, p + UP * 3.6, 0.9, 0.3, c, 0.3);
                        lights.add(p + UP * 1.0, 6.0, unpack(hex(c)), 0.0);
                    }
                }
            }
            sp::EYE | 0 if g.sp == sp::EYE || realm == 4 && g.pl.p.x < -66.0 && g.pl.p.x > -170.0 && g.pl.p.z < 176.0 => {
                let p = v3(-178.0, 3.0 + 0.5 * sin(time * 0.7), 158.0);
                let look = (g.pl.p + UP - p).norm();
                let yaw = atan2(look.x, look.z);
                let pitch = atan2(-look.y, look.flat());
                let m = M34::yaw(yaw, p).then(&M34::pitch(pitch)).scaled(cube3(11.0));
                add(f, id::EYEBALL, m, 48100, 0.4 + 0.8 * g.sp_a, 0);
                let lid = mix(0.45, -1.15, g.sp_a);
                add(f, id::EYELID, m.then(&M34::pitch(lid + 0.9)), 48116, 0.0, 0);
                add(f, id::EYELID, m.then(&M34::roll(PI)).then(&M34::pitch(lid + 0.9)), 48132, 0.0, 0);
                f.sprite(spr::GLOW, p + look * 11.4, 11.0, if g.sp_a > 0.5 { 0xff7a3a } else { 0xf0c060 }, 0.25 + 0.4 * g.sp_a);
                if g.sp_a > 0.4 {
                    f.beam(p + look * 11.0, g.pl.p + UP, 0.6, 4.0, 0xffa050, 0.16 * g.sp_a);
                }
            }
            sp::LIFT if g.sp_x[2] > 0.0 => {
                let p = v3(g.sp_x[0], g.pl.p.y + 0.1, g.sp_x[1]);
                for q in 0..12 {
                    let a = q as f32 / 12.0 * TAU + time * 3.0;
                    f.sprite(spr::GLOW, p + v3(sin(a), 0.0, cos(a)) * 1.0, 0.24, 0xd8f4ff, 0.95);
                }
                f.beam(p, p + UP * 30.0, 0.12, 0.3, 0xbfe8ff, 0.3 + 0.5 * (1.5 - g.sp_x[2]));
            }
            sp::STATIC => {
                let q = self.course()[0];
                let mid = self.on_ground(q[0], q[1]);
                for k in 0..4 {
                    let r = g.sp_x[k];
                    if r > 0.0 {
                        for n in 0..60 {
                            let a = n as f32 / 60.0 * TAU + k as f32;
                            let p = mid + v3(sin(a) * r, 0.3, cos(a) * r);
                            f.sprite(spr::GLOW, p, 0.6, 0x6ff0e0, 0.75);
                            if n % 3 == 0 {
                                f.sprite(spr::WISP, p + UP * 0.25, 0.8, 0x08161c, 0.8);
                            }
                        }
                    }
                }
            }
            sp::LINK => {
                let q = self.course()[0];
                let top = v3(q[0], q[1], q[2]);
                let t = g.sp_t;
                for k in 0..16 {
                    let a = k as f32 * 0.393;
                    let from = top + v3(sin(a) * 150.0, -46.0 + 12.0 * sin(k as f32 * 2.0), cos(a) * 150.0);
                    let s = sat((t - 0.6 - k as f32 * 0.45) * 0.3);
                    if s <= 0.0 {
                        continue;
                    }
                    let at = |u: f32| mix3(from, top, u) + UP * (sin(u * PI) * 30.0);
                    let mut last = at(0.0);
                    for n in 1..11 {
                        let u = min(n as f32 / 10.0, s);
                        let p = at(u);
                        f.beam(last, p, 0.5, 0.5, 0xffd98a, 0.5);
                        last = p;
                        if u >= s {
                            break;
                        }
                    }
                    f.sprite(spr::SPARK, last, 3.0, 0xfff2c8, 1.0);
                }
                let k = sat((t - 9.4) * 0.8);
                f.sprite(spr::GLOW, top, 5.0 + 14.0 * k, 0xffe0a0, 0.3 + 0.6 * k);
                if k > 0.0 {
                    for n in 0..2 {
                        let a = time * 0.35 + n as f32 * PI;
                        f.beam(top, top + v3(sin(a), -0.04, cos(a)) * 260.0, 1.4, 16.0, 0xfff0c0, 0.3 * k);
                    }
                }
            }
            _ => {}
        }
        let _ = cam;
    }

    /// What falls or drifts in the air of each world.
    fn weather_of(&self, f: &mut Frame, time: f32) {
        let g = &self.game;
        let realm = self.level.realm;
        if realm == 0 || realm >= 6 {
            return;
        }
        let cam = f.cam;
        let wrap = |v: f32, s: f32| (fract(v / s) - 0.5) * s;
        let hard = if matches!(g.sp, sp::STORM | sp::CARRY) { g.sp_x[0] } else { 0.0 };
        let thick = f.mood.haze > 0.02;
        let rain = f.mood.sun_disc < 0.5;
        let n = match realm { 1 => 110, 2 => if hard > 0.1 { 120 } else { 30 }, 5 => if rain { 110 } else { 40 }, _ => 60 };
        let box3 = v3(24.0, 14.0, 24.0);
        for k in 0..n {
            let h = hash2(k, 77);
            let (a, b, c) = (unit(h), unit(h.wrapping_mul(0x9E3779B1)), unit(h.wrapping_mul(0x85EBCA77)));
            let drift = match realm {
                1 => v3(time * mix(0.6, if thick { 9.0 } else { 1.6 }, a) + hard * time * 3.0 + sin(time + b * 9.0) * 0.5, -time * mix(1.0, 2.4, b), time * 0.5),
                2 => v3(time * mix(3.0, 9.0, a) + hard * time * 6.0, sin(time * 1.5 + b * 9.0), time * 0.6),
                3 => v3(sin(time * 0.5 + a * 9.0) * 1.5, time * mix(0.1, 0.4, b), cos(time * 0.4 + c * 9.0) * 1.5),
                4 => v3(sin(time * 0.7 + a * 9.0) * 0.6, time * mix(0.4, 1.3, b), cos(time * 0.6 + c * 9.0) * 0.6),
                _ => v3(time * 1.5, -time * mix(15.0, 19.0, b), 0.0),
            };
            let q = v3(a * box3.x, b * box3.y, c * box3.z) + drift;
            let p = cam + v3(wrap(q.x - cam.x, box3.x), wrap(q.y - cam.y, box3.y), wrap(q.z - cam.z, box3.z));
            match realm {
                1 => {
                    f.sprite(spr::DISC, p, 0.03 + 0.035 * a, 0xffffff, 0.85);
                }
                2 => {
                    if hard > 0.1 {
                        f.beam(p, p + v3(1.4, 0.0, -0.3), 0.02, 0.02, 0xf0c890, 0.5 * hard);
                    } else {
                        f.sprite(spr::GLOW, p, 0.06, 0xffe6b0, 0.6);
                    }
                }
                3 => {
                    let i = max(sin(time * (0.8 + a) + b * 20.0), 0.0);
                    f.sprite(spr::GLOW, p, 0.16 + 0.1 * a, if k % 3 == 0 { 0xc890ff } else { 0xb8ff7a }, 0.8 * i);
                }
                4 => {
                    f.sprite(spr::GLOW, p, 0.05 + 0.06 * a, 0xc8fff6, 0.5);
                    if k % 4 == 0 {
                        f.sprite(spr::RING, p, 0.09 + 0.05 * b, 0xd8ffff, 0.7);
                    }
                }
                _ => {
                    if rain {
                        f.beam(p, p + v3(-0.07, 0.75, 0.0), 0.012, 0.012, 0xbfd4f4, 0.42);
                    } else {
                        f.sprite(spr::GLOW, p, 0.06, 0xffe6b0, 0.6);
                    }
                }
            }
        }
    }
}

/// Turns the order of the bytes around, for sprites take red first.
fn swap(c: u32) -> u32 {
    (c & 255) << 16 | (c & 0xff00) | (c >> 16 & 255)
}
