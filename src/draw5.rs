//! What the plays of `play7` look like.

use crate::World;
use crate::draw2::{Lights, add, cube3};
use crate::frame::*;
use crate::math::*;
use crate::models::id;
use crate::play7::*;
use crate::story::*;

const WARM: V3 = V3 { x: 1.0, y: 0.70, z: 0.34 };

impl World {
    pub fn scene5(&self, f: &mut Frame, lights: &mut Lights, time: f32) {
        let g = &self.game;
        match g.sp {
            sp::CLAW => {
                let c = self.basin();
                let cold = self.course()[0][3] > 0.0;
                let (what, shine) = if cold { (id::JAR, 0x9adfff) } else { (id::ORE, 0x8fe8ff) };
                // The pool, with black stones around it.
                add(f, id::LAVA, M34::at(c + UP * 0.05).scaled(v3(4.5, 1.0, 1.8)), 47000, if cold { 0.0 } else { 0.1 }, if cold { hex(0x58b8e8) | 255 << 24 } else { 0 });
                for k in 0..20 {
                    let a = k as f32 / 20.0 * TAU;
                    let s = 0.40 + 0.12 * sin(k as f32 * 5.1);
                    let p = c + v3(sin(a) * 4.7, -0.16, cos(a) * 1.98);
                    add(f, id::SNOWBALL, M34::yaw(k as f32 * 1.3, p + UP * s * 0.4).scaled(v3(s * 1.25, s * 0.85, s)), 47010 + k as u32 * 2, 0.0, hex(0x4a3f4c) | 236 << 24);
                }
                add(f, id::CRANE, M34::at(c + v3(0.6, 0.0, 0.0)), 47060, 0.0, 0);
                let x = g.sp_x[4];
                let high = mix(HANG - 1.0, 0.45, g.sp_x[5]);
                let top = c + v3(x, HANG + 0.12, 0.0);
                let claw = c + v3(x, high, 0.0);
                add(f, id::PULLEY, M34::at(top), 47070, 0.0, 0);
                add(f, id::ROD, M34::at(claw + UP * 0.72).scaled(v3(0.035, top.y - claw.y - 0.62, 0.035)), 47074, 0.0, 0);
                let shut = if g.sp_x[1] >= 2.0 && g.sp_x[1] < 4.0 { 1.0 } else { 0.0 };
                for k in 0..3 {
                    let m = M34::yaw(k as f32 * TAU / 3.0 + 0.3, claw + UP * 0.34).then(&M34::pitch(mix(-0.62, -0.10, shut)));
                    add(f, id::JAW, m, 47080 + k as u32 * 8, 0.0, 0);
                }
                add(f, id::MAGNET, M34::at(claw), 47110, 0.0, 0);
                let holds = g.sp_x[3] as i32;
                for k in 0..LUMPS {
                    let (p, out) = lump_at(k, time, cold);
                    let taken = g.sp_k >> k & 1 != 0;
                    let (p, s) = if taken && holds == k as i32 && g.sp_x[1] < 4.0 { (claw - UP * 0.62, 0.62) } else if taken { continue } else { (c + p + UP * -0.12, 0.70) };
                    if out < 0.05 && !taken {
                        continue;
                    }
                    add(f, what, M34::yaw(time * 0.4 + k as f32 * 2.0, p).scaled(cube3(s)), 47120 + k as u32 * 8, 0.35, 0);
                    f.sprite(spr::GLOW, p + UP * 0.4, 1.7, shine, 0.5 * out);
                    for j in 0..2 {
                        let a = time * 2.0 + j as f32 * 3.1 + k as f32;
                        f.sprite(spr::SPARK, p + v3(sin(a) * 0.55, 0.6 + 0.2 * sin(a * 1.7), cos(a) * 0.4), 0.24, 0xe8fcff, 0.9 * out);
                    }
                }
                // Falls into the cart, and lies there with the others.
                let cart = c + v3(CART_X, 0.0, 0.0);
                add(f, id::CART, M34::yaw(PI * 0.5, cart).scaled(cube3(0.8)), 47170, 0.0, 0);
                for k in 0..g.sp_n.min(4) {
                    let a = k as f32 * 1.7;
                    add(f, what, M34::yaw(a, cart + v3(0.30 * sin(a), 0.78 + 0.12 * k as f32, 0.24 * cos(a))).scaled(cube3(0.40)), 47180 + k * 8, 0.3, 0);
                }
                if g.sp_x[1] as i32 == 4 {
                    let t = sat(g.sp_x[2] / 0.5);
                    add(f, what, M34::yaw(t * 2.0, cart + UP * mix(HANG - 1.7, 0.8, t * t)).scaled(cube3(0.62)), 47220, 0.35, 0);
                }
                // Where it would come down.
                if g.sp_x[1] < 1.0 {
                    let on = g.tip & 1 != 0;
                    for k in 0..6 {
                        let y = mix(high - 0.5, 0.2, k as f32 / 5.0);
                        f.sprite(spr::GLOW, c + v3(x, y, 0.0), if on { 0.34 } else { 0.20 }, if on { 0xa8ffcf } else { 0xffe0a0 }, if on { 0.9 } else { 0.35 });
                    }
                }
                for k in 0..10 {
                    let s = fract(k as f32 * 0.137 + time * 0.22);
                    let a = k as f32 * 2.4;
                    f.sprite(spr::GLOW, c + v3(sin(a) * 3.6, 0.2 + 2.4 * s, cos(a) * 1.3), 0.20 * (1.0 - s), if cold { 0xd8f6ff } else { 0xffa04a }, 0.9 * (1.0 - s));
                }
                lights.add(c + UP * 0.9, 12.0, if cold { v3(0.35, 0.75, 1.0) } else { v3(1.0, 0.42, 0.12) }, if cold { 0.7 } else { 1.1 });
            }
            sp::PAINT => {
                let q = self.course()[0];
                let mid = self.on_ground(q[0], q[1]);
                self.painted(f, mid);
                for k in 0..BUCKETS {
                    let b = mid + bucket(k);
                    let b = self.on_ground(b.x, b.z);
                    add(f, id::SOUP_POT, M34::yaw(k as f32 * 2.0, b).scaled(cube3(0.95)), 47400 + k as u32 * 32, 0.0, hex(PAINTS[k]) | 150 << 24);
                    add(f, id::SPLAT, M34::yaw(k as f32, b + UP * 0.86).scaled(v3(0.40, 1.0, 0.40)), 47410 + k as u32 * 32, 0.3, hex(PAINTS[k]) | 255 << 24);
                    f.sprite(spr::GLOW, b + UP * 1.2, 1.5, PAINTS[k], 0.5);
                }
                // The brush under the feet: how much is left on it.
                let wet = g.sp_x[0];
                if wet > 0.0 {
                    let c = PAINTS[(g.sp_x[1] as i32).clamp(0, 2) as usize];
                    for k in 0..8 {
                        if (k as f32) < wet / 34.0 * 8.0 {
                            let a = k as f32 / 8.0 * TAU + time * 1.6;
                            f.sprite(spr::DISC, g.pl.p + v3(sin(a) * 0.95, 0.35 + 0.06 * sin(a * 3.0), cos(a) * 0.95), 0.12, c, 1.0);
                        }
                    }
                }
            }
            sp::POST => {
                let list = self.course();
                for j in 0..3 {
                    let s = self.on_ground(list[j][0], list[j][1]) + UP * list[j][2];
                    let hop = g.sp_x[12 + j];
                    let to = atan2(g.pl.p.x - s.x, g.pl.p.z - s.z);
                    add(f, id::CLAM, M34::yaw(to, s + UP * (0.5 * sin(hop * PI))).scaled(cube3(1.35 + 0.16 * hop)), 47000 + j as u32 * 32, 0.1, hex(MAIL_COLOR[j]) | 150 << 24);
                    f.sprite(spr::GLOW, s + UP * 1.2, 3.4 + hop * 2.0, MAIL_COLOR[j], 0.40);
                    f.sprite(spr::RING, s + UP * 1.2, 2.6 + 0.2 * sin(time * 2.0 + j as f32), MAIL_COLOR[j], 0.5);
                    lights.add(s + UP * 1.4, 8.0, v3(0.8, 0.8, 0.8), 0.4);
                }
                for k in 0..MAIL {
                    let state = g.sp_x[k];
                    if state < 1.0 || state >= 9.0 {
                        continue;
                    }
                    let c = MAIL_COLOR[k % 3];
                    let p = if state >= 2.0 {
                        // Like balloons on strings, over the head of whoever carries them.
                        let j = state - 2.0;
                        let i = (4 + j as i32 as usize * 3).min(39);
                        let lag = (g.steps[i] - g.pl.p) * 0.30;
                        g.pl.p + lag + v3(0.75 * sin(j * 2.1 + time * 0.5), 2.15 + 0.35 * j + 0.10 * sin(time * 2.0 + k as f32), 0.75 * cos(j * 2.1 + time * 0.5))
                    } else {
                        self.mail_at(k, time)
                    };
                    let s = if state >= 2.0 { 0.62 } else { 1.0 };
                    if (p - f.cam).len() < 2.6 {
                        continue;
                    }
                    add(f, id::LETTER, M34::yaw(time * 0.8 + k as f32, p).then(&M34::roll(0.3 * sin(time + k as f32))).scaled(cube3(1.9 * s)), 47200 + k as u32 * 16, 0.4, hex(c) | 120 << 24);
                    f.sprite(spr::RING, p, (1.45 + 0.06 * sin(time * 3.0 + k as f32)) * s, c, 0.7);
                    f.sprite(spr::GLOW, p, 1.9 * s, c, 0.42);
                    f.sprite(spr::DISC, p + v3(-0.30, 0.42, 0.0) * s, 0.10 * s, 0xffffff, 0.8);
                }
            }
            sp::HOME => {
                // The children, hand in hand.
                let scared = g.sp_x[1] > 0.0;
                let quick = if scared { 0.0 } else { sat(g.pl.v.flat() / 3.0) };
                let mut before = g.pl.p;
                for k in (g.sp_n as usize).min(3)..3 {
                    let p = self.child(k);
                    let to = if scared { g.pl.p } else { before };
                    let hop = if scared { 0.25 * sin(time * 26.0 + k as f32) } else { quick * max(sin(time * 9.0 + k as f32 * 1.4), 0.0) * 0.7 };
                    crate::draw2::person(f, g, [Who::Pyogo, Who::Songi, Who::Neutari][k] as u32, p, atan2(to.x - p.x, to.z - p.z), 46400 + k as u32 * 64, hop, false);
                    if !scared {
                        f.sprite(spr::HEART, mix3(p, before, 0.5) + UP * (0.95 + 0.06 * sin(time * 3.0 + k as f32)), 0.22, 0xff9ab8, 0.75);
                    }
                    before = p;
                }
                if scared && g.sp_n == 1 {
                    let q = v3(g.sp_x[4], g.sp_x[5], g.sp_x[6]);
                    let near = smooth(1.0, 2.2, g.sp_x[2]);
                    f.sprite(spr::EYES, q + UP * 0.8, 0.9, 0xffe8a0, 1.0 - near);
                    if near > 0.02 {
                        crate::actors::kkami(f, q, atan2(g.pl.p.x - q.x, g.pl.p.z - q.z), time, 1.0, 0.0, 5);
                    }
                }
                lights.add(g.pl.p + UP * 1.2, 7.0, WARM, 0.55);
            }
            sp::BAKE => {
                let q = self.course()[0];
                let mid = self.on_ground(q[0], q[1]);
                add(f, id::OVEN, M34::yaw(PI, mid), 47000, 0.0, 0);
                f.sprite(spr::GLOW, mid + v3(0.0, 0.42, -0.9), 1.0, 0xffa040, 0.6);
                lights.add(mid + v3(0.0, 0.9, -1.1), 6.0, WARM, 0.8);
                let brown = max(g.sp_x[3], 0.0);
                let pan = mid + UP * 1.03;
                if g.sp_x[0] > -0.35 && g.sp_x[0] < 90.0 {
                    let drop = sat(-g.sp_x[0] / 0.35);
                    let c = crust(brown);
                    let sizzle = 0.012 * sin(time * 50.0);
                    add(f, id::BREAD, M34::yaw(PI + 0.12 * sin(time * 3.0), pan + UP * (0.9 * drop + sizzle)).scaled(cube3(1.15)), 47040, 0.05, hex(c) | 235 << 24);
                    // A ring that turns green when it is time.
                    let good = g.tip & 1 != 0;
                    let ring = if good { 0x9affa8 } else if brown > 0.98 { 0xff6a4a } else { 0xffe0a0 };
                    for k in 0..24 {
                        let a = k as f32 / 24.0 * TAU;
                        if a / TAU < min(brown / 0.98, 1.0) {
                            f.sprite(spr::GLOW, pan + v3(sin(a) * 0.86, 0.06, cos(a) * 0.86), if good { 0.22 } else { 0.15 }, ring, 0.95);
                        }
                    }
                    let smoke = sat(brown - 0.95);
                    for k in 0..10 {
                        let s = fract(k as f32 * 0.1 + time * 0.5);
                        let gray = if smoke > 0.1 { 0x5a5460 } else { 0xffffff };
                        f.sprite(spr::PUFF, pan + v3(0.25 * sin(time * 1.3 + k as f32 * 2.0), 0.15 + 1.7 * s, 0.1 * cos(k as f32)), 0.22 + (0.5 + 0.6 * smoke) * s, gray, (0.30 + 0.5 * smoke) * (1.0 - s));
                    }
                }
                // The slices that are done, on a plate, and the one on its way there.
                let plate = self.on_ground(mid.x - 0.1, mid.z - 1.75) + v3(1.35, 0.0, 0.3);
                add(f, id::STUMP_TABLE, M34::at(plate), 47050, 0.0, 0);
                let done = (g.sp_n as usize).min(4);
                for k in 0..done {
                    let there = plate + UP * (0.62 + 0.12 * k as f32);
                    let fly = if k + 1 == done { g.sp_x[1] } else { 0.0 };
                    let p = mix3(there, pan, fly) + UP * (1.5 * 4.0 * fly * (1.0 - fly));
                    add(f, id::BREAD, M34::yaw(0.4 * k as f32 + 5.0 * fly, p).then(&M34::pitch(TAU * fly)).scaled(cube3(0.9)), 47060 + k as u32 * 4, 0.03, hex(0xe0a050) | 235 << 24);
                }
            }
            sp::TOWER => {
                let q = self.course()[0];
                let mid = self.on_ground(q[0], q[1]);
                let pan = self.pan(mid);
                add(f, id::OVEN, M34::yaw(PI, pan - UP * 1.0), 47000, 0.0, 0);
                f.sprite(spr::GLOW, pan - UP * 0.55 - v3(0.0, 0.0, 0.9), 1.1, 0xffa040, 0.6);
                lights.add(pan - v3(0.0, 0.4, 1.2), 7.0, WARM, 0.8);
                for k in 0..5 {
                    let s = fract(k as f32 * 0.2 + time * 0.35);
                    f.sprite(spr::PUFF, pan + v3(0.2 * sin(time + k as f32 * 2.0), 0.3 + 1.7 * s, 0.0), 0.25 + 0.5 * s, 0xffffff, 0.35 * (1.0 - s));
                }
                let n = g.sp_n as usize;
                if g.sp_k & 1 != 0 {
                    let t = sat(g.sp_x[1] / FLIGHT);
                    let to = self.on_ground(g.sp_x[2], g.sp_x[3]);
                    let end = to + UP * (1.45 + THICK * n as f32);
                    let p = mix3(pan, end, t) + UP * (5.4 * 4.0 * t * (1.0 - t));
                    add(f, id::PANCAKE, M34::yaw(time, p).then(&M34::pitch(t * 19.0)).scaled(cube3(if n + 1 == TOWER { 1.5 } else { 1.12 })), 47100, 0.08, 0);
                    // A ring that closes where it comes down.
                    let near = (to - g.pl.p).flat() < 1.25;
                    let c = if near { 0xa8ffb0 } else { 0xffd76a };
                    for k in 0..20 {
                        let a = k as f32 / 20.0 * TAU;
                        let r = mix(3.0, 0.95, t);
                        f.sprite(spr::GLOW, to + v3(sin(a) * r, 0.12, cos(a) * r), 0.30, c, 0.95);
                    }
                    f.sprite(spr::BEAM, to + UP * 0.1, 0.0, c, 0.0);
                    f.ball(to + UP * 0.05, 0.5 * t);
                } else if g.sp_x[1] > -0.9 {
                    add(f, id::PANCAKE, M34::yaw(time, pan + UP * (0.16 + 0.05 * sin(time * 30.0))), 47100, 0.0, 0);
                }
                self.tower(f, n);
            }
            _ => {}
        }
        if g.sp != sp::PAINT && g.chapter == 38 && self.level.realm == 3 && g.cells[0] != 0 {
            self.painted(f, self.on_ground(0.0, 216.0));
        }
        if g.sp != sp::TOWER && g.chapter == 32 && g.flapjacks != 0 {
            self.tower(f, g.flapjacks as usize);
        }
    }
    /// The colors on the ground of the square.
    fn painted(&self, f: &mut Frame, mid: V3) {
        let g = &self.game;
        for k in 0..CELLS {
            let c = g.cells[k];
            let o = mid + cell(k);
            let p = self.on_ground(o.x, o.z);
            let (tint, size) = if c == 0 { (hex(0xf4f0ff) | 255 << 24, 1.12) } else { (hex(PAINTS[(c as usize - 1).min(2)]) | 255 << 24, 1.30) };
            add(f, id::SPLAT, M34::yaw(k as f32 * 2.4, p + UP * (0.035 + 0.006 * (k % 5) as f32)).scaled(v3(size, 1.0, size)), 47500 + k as u32, if c == 0 { 0.0 } else { 0.10 }, tint);
        }
    }
    /// Pancakes on somebody's head.
    fn tower(&self, f: &mut Frame, n: usize) {
        let g = &self.game;
        let base = g.pose.p + UP * 1.36;
        let yaw = g.cam_yaw;
        let side = v3(cos(yaw), 0.0, -sin(yaw));
        for k in 0..n.min(TOWER) {
            let h = k as f32 / TOWER as f32;
            let lean = g.sp_x[4] * if g.sp == sp::TOWER { 1.0 } else { 0.0 };
            let p = base + side * (lean * h * h * 2.4 + 0.05 * sin(k as f32 * 2.6)) + UP * (THICK * k as f32) + v3(0.0, 0.0, 0.04 * cos(k as f32 * 1.9));
            let size = if k + 1 == TOWER { 1.35 } else { 1.0 - 0.012 * k as f32 };
            add(f, id::PANCAKE, M34::yaw(k as f32 * 1.1, p).then(&M34::roll(-lean * h * 0.8)).scaled(cube3(size)), 47600 + k as u32 * 8, 0.04, 0);
        }
        if n > 0 {
            let lean = g.sp_x[4] * if g.sp == sp::TOWER { 1.0 } else { 0.0 };
            let h = (n as f32 - 1.0) / TOWER as f32;
            let p = base + side * (lean * h * h * 2.4) + UP * (THICK * n as f32);
            add(f, id::BUTTER, M34::yaw(0.4, p), 47720, 0.1, 0);
        }
    }
}
