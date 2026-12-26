//! What the scenes of the fourth part look like.

use crate::World;
use crate::actors;
use crate::draw2::{Lights, add, cube3};
use crate::frame::*;
use crate::game::*;
use crate::math::*;
use crate::models::id;
use crate::play3::KIN_COLOR;
use crate::play4::*;
use crate::shade::SUN;
use crate::story::*;

const WARM: V3 = V3 { x: 1.0, y: 0.70, z: 0.34 };

/// How large a thing is when somebody carries it over the head.
fn handy(mesh: usize) -> f32 {
    match mesh {
        id::GLOWCAP | id::MUSH_RED | id::MUSH_BLUE | id::FERN => 0.26,
        id::SOUP_POT => 0.42,
        id::LOG => 0.16,
        id::TEACUP => 0.40,
        id::HAYSTACK => 0.24,
        id::LOTUS => 0.42,
        id::STARBABY => 0.9,
        id::JAR => 0.62,
        id::GEM_SMALL | id::ORE => 0.5,
        id::FLOWERPOT => 0.8,
        _ => 0.6,
    }
}

impl World {
    /// The dark disc that the Night holds before the sun, and the ring of light around it.
    pub fn moon4(&self, f: &mut Frame, time: f32) {
        let k = self.game.moon;
        if k < 0.004 || self.level.realm != 0 {
            return;
        }
        // The day goes dark before the stars come out.
        let dim = 1.0 - 0.58 * smooth(0.62, 0.86, k) * (1.0 - sat((f.mood.stars - 0.45) * 2.2));
        (f.mood.sun, f.mood.shade, f.mood.sky_light) = (f.mood.sun * dim, f.mood.shade * dim, f.mood.sky_light * dim);
        let far = 520.0;
        let sun = f.cam + SUN * far;
        let side = UP.cross(SUN).norm();
        let full = smooth(0.90, 1.0, k);
        let at = f.cam + (SUN + side * (0.125 * (1.0 - k)) - UP * (0.03 * (1.0 - k))).norm() * (far - 4.0);
        // The crown of the sun, whose rays breathe.
        if full > 0.0 {
            f.sprite(spr::GLOW, sun, 150.0, 0xfff0d8, 0.42 * full);
            f.sprite(spr::GLOW, sun, 78.0, 0xfff8ec, 0.80 * full);
            for n in 0..18 {
                let a = n as f32 / 18.0 * TAU + 0.03 * sin(time * 0.4 + n as f32);
                let up = SUN.cross(side).norm();
                let ray = side * sin(a) + up * cos(a);
                let long = 58.0 + 26.0 * sin(n as f32 * 2.7 + time * 0.23) + if n % 3 == 0 { 26.0 } else { 0.0 };
                f.beam(sun + ray * 30.0, sun + ray * long, 5.0, 0.4, 0xffeccc, 0.34 * full);
            }
        }
        f.sprite(spr::DISC, at, 33.0, 0x100a22, 1.0);
        if k > 0.86 && k < 0.985 {
            // The last bead of light.
            let bead = sun - side * 29.0;
            f.sprite(spr::GLOW, bead, 40.0, 0xffffff, 0.9 * sin((k - 0.86) / 0.125 * PI));
        }
    }

    pub fn scene4(&self, f: &mut Frame, lights: &mut Lights, time: f32) {
        let g = &self.game;
        match g.sp {
            sp::FALL => {
                let t = g.sp_t;
                for k in 0..crate::scenes::FALL_THINGS {
                    let (at, q, dark) = crate::scenes::fall_thing(k);
                    let ahead = at - t;
                    if ahead < -0.12 || ahead > 5.5 {
                        continue;
                    }
                    let p = crate::scenes::fall_line(at) + q;
                    let near = 1.0 - sat((ahead - 4.0) / 1.5);
                    if dark {
                        for j in 0..9 {
                            let a = j as f32 * 2.4 + time * 0.6 + k as i32 as f32;
                            let r = 0.9 + 0.5 * sin(j as f32 * 1.7 + time);
                            f.sprite(spr::PUFF, p + v3(sin(a) * r, 0.5 * sin(a * 1.7), cos(a) * r), 1.25 + 0.2 * sin(time * 3.0 + j as f32), if j % 2 == 0 { 0x2a1840 } else { 0x43265f }, 0.85 * near);
                        }
                        f.sprite(spr::EYES, p + (f.cam - p).norm() * 1.7, 0.75, 0xffb8d8, near);
                    } else {
                        // A ring to fall through, with a star in the middle.
                        for j in 0..18 {
                            let a = j as f32 / 18.0 * TAU + time * 1.1;
                            f.sprite(spr::GLOW, p + v3(sin(a) * 2.3, 0.0, cos(a) * 2.3), 0.30, 0xffe27a, 0.95 * near);
                        }
                        f.sprite(spr::SPARK, p, 1.15 + 0.2 * sin(time * 7.0), 0xfff6c8, near);
                        f.sprite(spr::GLOW, p, 2.3, 0xffd060, 0.5 * near);
                        if ahead < 2.2 {
                            lights.add(p, 9.0, WARM, 0.4);
                        }
                    }
                }
                // What follows from above comes nearer until the promise is made.
                let close = smooth(19.0, 29.0, t) * (1.0 - smooth(30.0, 31.2, t));
                if close > 0.01 {
                    // From the edge of the sky, five fingers first.
                    let back = 10.5 - 7.0 * close;
                    for j in 0..64 {
                        let u = (j % 16) as f32 / 15.0 * 2.0 - 1.0;
                        let row = (j / 16) as f32;
                        let finger = max(sin((u + 1.0) * 7.85), 0.0);
                        let z = back + row * 1.9 - finger * (2.6 - row * 0.6) * close + 1.8 * u * u + 0.4 * sin(time * 2.1 + j as f32);
                        f.sprite(spr::PUFF, g.pl.p + v3(u * 13.0, 0.6 - row * 0.5 + 0.3 * sin(time * 1.3 + j as f32 * 1.7), z), 1.9 + 0.35 * row, if j % 3 == 0 { 0x4a2a6a } else { 0x241436 }, 0.92 * close);
                    }
                    let eyes = g.pl.p + v3(0.8 * sin(time * 0.7), 0.9, back + 0.9);
                    f.sprite(spr::EYES, eyes, 2.6, 0xffb8d8, close);
                    f.vignette += 0.45 * close;
                }
                // The bag tumbles alongside and is caught.
                if t > 21.0 && t < 34.0 {
                    let c = smooth(22.0, 27.0, t);
                    let p = g.pl.p + mix3(v3(6.0, -9.0, 5.0), v3(0.45, 0.35, -0.35), c);
                    add(f, id::BAG, M34::yaw(time * 2.4 * (1.0 - c), p).scaled(cube3(1.35)), 47400, 0.15, 0);
                    if c < 1.0 {
                        f.sprite(spr::GLOW, p, 1.1, 0xffe9a0, 0.5);
                    }
                }
                lights.add(g.pl.p + UP * 1.4, 10.0, WARM, 0.8 + 1.4 * g.sp_x[6]);
            }
            sp::SEEK if self.level.realm == 1 => {
                let list = self.course();
                let q = list[(g.sp_n as usize).min(list.len() - 1)];
                let p = self.on_ground(q[0], q[1]);
                let peep = max(sin(g.sp_x[0] * 2.4), 0.0);
                let to = g.pl.p - p;
                add(f, id::PENGUIN, M34::yaw(atan2(to.x, to.z), p + UP * (0.45 * peep * peep * peep)).scaled(cube3(0.62 - 0.05 * g.sp_n as i32 as f32)), 47000, 0.0, 0);
            }
            sp::SLIDE => {
                use crate::play6::*;
                let way = self.course();
                for k in 0..COALS {
                    if g.sp_k >> k & 1 == 0 {
                        let p = coal_at(way, k);
                        let p = self.on_ground(p.x, p.z) + UP * (0.55 + 0.12 * sin(time * 3.0 + k as f32));
                        add(f, id::COAL, M34::yaw(time * 1.8 + k as f32, p).scaled(cube3(0.85)), 47000 + k as u32 * 16, 0.8, 0);
                        f.sprite(spr::GLOW, p, 1.5, 0xffc060, 0.6);
                    }
                }
                // A wall of snow that tumbles over itself.
                let wave = g.sp_x[0];
                let long = length(way);
                for row in 0..5 {
                    let s = wave - row as f32 * 1.9;
                    if s < -8.0 {
                        continue;
                    }
                    let (mid, d) = along(way, clamp(s, 0.0, long));
                    let over = max(s - long, 0.0) + min(s, 0.0);
                    let side = v3(d.z, 0.0, -d.x);
                    for k in 0..7 {
                        let u = (k as f32 - 3.0 + 0.5 * (row % 2) as f32) * 2.3;
                        let roll = time * 4.0 + k as f32 * 1.7 + row as f32 * 2.1;
                        let q = mid + side * u + d * (over + 0.6 * sin(roll) - 0.06 * u * u);
                        let y = self.land.ground(q.x, q.z, 1e9).map_or(11.5 - over * over * 0.09, |g| g.1);
                        let size = 2.6 + 0.55 * row as f32 + 0.35 * sin(roll * 0.7);
                        // Clouds of snow that roll over one another.
                        let m = M34::yaw(k as f32 * 2.1 + row as f32, v3(q.x, y + 0.5 + row as f32 * 1.05 + 0.5 * cos(roll), q.z)).then(&M34::pitch(roll * 0.8)).scaled(v3(size, size * 0.85, size));
                        add(f, id::CLOUDLET, m, 48000 + (row * 7 + k) as u32 * 16, 0.0, hex(0xbcd2ee) | (if row == 0 { 90 } else { 30 }) << 24);
                    }
                }
                // Spray that flies ahead of it.
                for k in 0..30 {
                    let s = fract(k as f32 * 0.618 + time * 1.6);
                    let (mid, d) = along(way, clamp(wave + 5.0 * s, 0.0, long));
                    let side = v3(d.z, 0.0, -d.x);
                    let q = mid + side * (((k * 7) % 13) as f32 - 6.0);
                    let y = self.land.ground(q.x, q.z, 1e9).map_or(-99.0, |g| g.1);
                    f.sprite(spr::PUFF, v3(q.x, y + 1.0 + 4.5 * s * (1.0 - s) * 4.0 * 0.5, q.z), 0.35 + 0.3 * s, 0xffffff, 0.9 * (1.0 - s));
                }
                for k in 0..6 {
                    let s = wave + 1.6 * sin(time * 1.3 + k as f32 * 2.0);
                    if s > 0.0 && s < long {
                        let (mid, d) = along(way, s);
                        let q = mid + v3(d.z, 0.0, -d.x) * ((k as f32 - 2.5) * 2.4);
                        let p = self.on_ground(q.x, q.z) + UP * (0.7 + 1.3 * abs(sin(time * 4.0 + k as f32)));
                        add(f, id::SNOWBALL, M34::yaw(k as f32, p).then(&M34::pitch(time * 9.0)).scaled(cube3(0.45 + 0.12 * (k % 3) as f32)), 47400 + k as u32 * 16, 0.0, 0);
                    }
                }
            }
            sp::PRINTS => {
                use crate::play6::*;
                let way = self.course();
                let echo = self.level.realm == 5;
                let now = g.sp_x[0];
                let last = (now / 0.8) as i32;
                for k in 0..26 {
                    let i = last - k;
                    if i < 1 {
                        break;
                    }
                    let (p, d) = along(way, i as f32 * 0.8);
                    let s = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let q = p + v3(d.z, 0.0, -d.x) * (0.19 * s);
                    let q = self.on_ground(q.x, q.z) + UP * 0.05;
                    let old = 1.0 - k as f32 / 26.0;
                    if self.level.realm == 9 {
                        // Three of them: one hops, one walks backwards, and the third leaves only a little dust.
                        let lit = old * sat(g.sp_x[2] / 0.8);
                        if lit <= 0.01 {
                            continue;
                        }
                        let side = v3(d.z, 0.0, -d.x);
                        if i % 2 == 0 {
                            for s in [-1.0f32, 1.0] {
                                let q = self.on_ground(p.x + side.x * 0.15 * s, p.z + side.z * 0.15 * s) + UP * 0.06;
                                f.sprite(spr::GLOW, q, 0.62, 0x9ab0ff, lit);
                                f.sprite(spr::GLOW, q, 0.34, 0xe0e8ff, lit);
                                f.sprite(spr::GLOW, q + d * 0.22, 0.32, 0x9ab0ff, lit);
                            }
                        }
                        let q = p + side * (1.15 + 0.15 * s);
                        let q = self.on_ground(q.x, q.z) + UP * 0.06;
                        f.sprite(spr::GLOW, q, 0.60, 0xe09aff, lit);
                        f.sprite(spr::GLOW, q, 0.32, 0xfbe0ff, lit);
                        f.sprite(spr::GLOW, q - d * 0.22, 0.30, 0xe09aff, lit);
                        let a = i as f32 * 2.4;
                        let q = p - side * (1.2 + 0.3 * sin(a)) + d * (0.4 * cos(a));
                        f.sprite(spr::SPARK, self.on_ground(q.x, q.z) + UP * (0.25 + 0.15 * sin(time * 2.0 + a)), 0.42, 0x9af0e8, lit);
                        continue;
                    }
                    // A sole and a heel.
                    for (j, r) in [(0.10f32, 0.30f32), (-0.13, 0.22)] {
                        if echo {
                            f.sprite(spr::GLOW, q + d * j, r, 0xffe27a, old * 0.8);
                        } else {
                            // Wet sand is dark.
                            f.sprite(spr::WISP, q + d * j, r * 2.3, 0x1c3a4c, old * 0.95);
                            f.sprite(spr::WISP, q + d * j, r * 1.5, 0x24485c, old * 0.95);
                        }
                    }
                    if k < 3 {
                        f.sprite(spr::GLOW, q, 0.9, if echo { 0xffe9a0 } else { 0x9adfff }, 0.4 * old);
                    }
                }
                if !echo && self.level.realm != 9 {
                    // Drops run off somebody who is not there.
                    let (p, _) = along(way, now);
                    let p = self.on_ground(p.x, p.z);
                    for k in 0..26 {
                        let a = k as f32 * 2.4 + time * 0.7;
                        let s = fract(k as f32 * 0.618 - time * 1.1);
                        let r = 0.30 + 0.10 * sin(s * PI);
                        f.sprite(spr::SPARK, p + v3(sin(a) * r, 0.15 + 1.05 * s, cos(a) * r), 0.15, 0xe8faff, 0.95);
                    }
                    f.sprite(spr::GLOW, p + UP * 0.6, 1.3, 0xa8e4ff, 0.35);
                }
                if echo {
                    let p = g.ttori_p;
                    for k in 0..12 {
                        let a = k as f32 * 2.4 + time * 2.0;
                        let s = fract(k as f32 * 0.618 + time * 0.8);
                        f.sprite(spr::SPARK, p + v3(sin(a) * 0.55, 1.5 * s, cos(a) * 0.55), 0.18, 0xffe27a, 0.9 * (1.0 - s));
                    }
                    lights.add(p + UP * 1.0, 7.0, v3(1.0, 0.86, 0.45), 0.6);
                }
            }
            sp::WORM => {
                let (p, yaw, n) = self.worm();
                for k in 0..n {
                    let m = M34::yaw(yaw[k], p[k]).then(&M34::roll(0.10 * sin(time * 7.0 - k as f32)));
                    if k == 0 {
                        add(f, id::WORM, m, 47000, 0.0, 0);
                    } else {
                        // Each book has a cover of its own; what is swallowed shines through at the tail.
                        let c = [0xe2574c, 0x5a8fd0, 0xf0a63e, 0x9c6ab8, 0x4fae9a][k % 5];
                        let size = if k + 1 == n { 0.82 } else { 1.0 };
                        add(f, id::WORM_BOOK, m.scaled(cube3(size)), 47000 + k as u32 * 32, 0.0, hex(c) | 96 << 24);
                    }
                    f.ball(p[k] + UP * 0.6, 0.55);
                }
                let q = p[n - 1] + UP * 1.5;
                f.sprite(spr::GLOW, q, 2.0 + 0.2 * sin(time * 8.0), 0xa8f0ff, 0.65);
                for k in 0..6 {
                    let a = k as f32 * 1.05 + time * 3.0;
                    f.sprite(spr::SPARK, q + v3(sin(a) * 0.8, 0.2 * sin(a * 2.0), cos(a) * 0.8), 0.32, 0xe8fcff, 0.95);
                }
                lights.add(q, 6.0, v3(0.6, 0.95, 1.1), 0.5);
            }
            sp::PARASOL => {
                use crate::play6::*;
                let way = self.course();
                let p = g.pl.p;
                let side = v3(cos(g.pl.yaw), 0.0, -sin(g.pl.yaw));
                let lean = clamp(g.sp_x[3] * -0.05, -0.35, 0.35);
                let top = p + side * 0.46 + UP * 1.02;
                let dream = self.level.realm == 10;
                let all = petals(self.level.realm);
                let sea = self.level.realm == 4;
                if sea {
                } else if dream {
                    let m = M34::yaw(g.pl.yaw + PI, p + side * 0.40 - UP * 1.62).then(&M34::roll(-lean * 0.8)).then(&M34::pitch(0.05 * sin(time * 1.3)));
                    add(f, id::MOONBED, m.scaled(cube3(1.12)), 47000, 0.5, 0);
                    f.sprite(spr::GLOW, p + side * 0.4 - UP * 0.9, 6.0, 0xfff0b8, 0.26);
                } else {
                    add(f, id::UMBRELLA, M34::yaw(g.pl.yaw, top).then(&M34::roll(lean)).then(&M34::pitch(0.10)).scaled(cube3(1.75)), 47000, 0.15, 0);
                }
                for k in 0..all {
                    if g.sp_k >> k & 1 != 0 {
                        continue;
                    }
                    let q = petal_at(way, k, all) + UP * (0.25 * sin(time * 1.9 + k as f32));
                    if (q - p).len() > 70.0 {
                        continue;
                    }
                    let c = [0xffe08a, 0xffb0c8, 0xa0e8ff][k % 3];
                    if sea {
                        f.sprite(spr::RING, q, 2.2 + 0.1 * sin(time * 3.0 + k as f32), 0xd8fbff, 0.9);
                        f.sprite(spr::DISC, q + v3(-0.5, 0.7, 0.0), 0.16, 0xffffff, 0.8);
                    } else {
                        add(f, if dream { id::PAPERSTAR } else { id::LETTER }, M34::yaw(time * 1.2 + k as f32, q).then(&M34::roll(0.5 * sin(time * 1.7 + k as f32))).scaled(cube3(if dream { 1.1 } else { 2.6 })), 47100 + k as u32 * 16, if dream { 1.3 } else { 0.5 }, 0);
                    }
                    f.sprite(spr::GLOW, q, 2.1, c, 0.6);
                }
                // A thousand more, too far away to catch, and light on the wind.
                for k in 0..90 {
                    let a = k as f32 * 2.399;
                    let r = 9.0 + 26.0 * fract(k as f32 * 0.618);
                    let s = fract(k as f32 * 0.377 + time * 0.035);
                    let q = p + v3(sin(a + time * 0.10) * r, -9.0 + 24.0 * s, cos(a + time * 0.10) * r);
                    f.sprite(spr::SPARK, q, 0.34 + 0.2 * sin(time * 2.0 + k as f32), [0xfff4d0, 0xffd0dc, 0xd0f0ff][k % 3], 0.8 * sin(s * PI));
                }
                for k in 0..10 {
                    let s = fract(k as f32 * 0.1 + time * 0.8);
                    f.sprite(spr::GLOW, p - v3(sin(g.pl.yaw), 0.0, cos(g.pl.yaw)) * (6.0 * s) + UP * (1.5 + 0.4 * sin(time * 3.0 + k as f32)), 0.5 * (1.0 - s), 0xffe9a0, 0.6 * (1.0 - s));
                }
                lights.add(p + UP * 1.4, 10.0, WARM, 0.8);
            }
            sp::MAILTRAIN => {
                for (k, q) in self.course().iter().enumerate() {
                    if k >= 8 && g.sp_n < 8 {
                        continue;
                    }
                    let p = self.on_ground(q[0], q[1]);
                    let got = g.sp_k >> k & 1 != 0;
                    let c = [0xffb0c8, 0xffe08a, 0xa0e8ff, 0xc8ffa0][k % 4];
                    for j in 0..26 {
                        let a = j as f32 / 26.0 * TAU + time * 0.8;
                        let r = if got { 1.4 } else { 2.7 + 0.25 * sin(time * 4.0) };
                        f.sprite(spr::GLOW, p + v3(sin(a) * r, 0.25, cos(a) * r), if got { 0.3 } else { 0.6 }, c, if got { 0.4 } else { 0.95 });
                    }
                    let m = M34::at(p + UP * 0.45).then(&M34::pitch(1.5708)).scaled(cube3(if got { 0.75 } else { 1.55 + 0.10 * sin(time * 4.0) }));
                    add(f, id::RING, m, 45000 + k as u32 * 16, if got { 0.3 } else { 1.3 }, hex(c) | 235 << 24);
                    if !got {
                        // A pillar of light, so that one sees it over the caps.
                        f.beam(p, p + UP * 14.0, 1.9, 1.1, c, 0.55);
                        f.sprite(spr::GLOW, p + UP * 14.0, 2.6, c, 0.95);
                    }
                }
                for j in 0..4 {
                    let i = 8 + j * 4;
                    let t = time - g.sp_x[i + 3];
                    if g.sp_x[i + 3] <= 0.0 || t > 1.3 {
                        continue;
                    }
                    let a = g.sp_x[i + 1];
                    let from = v3(sin(a) * 26.0, 25.0, 141.0 + cos(a) * 26.0) - v3(cos(a), 0.0, -sin(a)) * 7.7;
                    let to = self.on_ground(g.sp_x[i], g.sp_x[i + 2]) + UP;
                    let k = sat(t / 1.1);
                    let p = mix3(from, to, k) + UP * (3.0 * sin(k * PI));
                    add(f, id::LETTER, M34::yaw(t * 7.0, p).then(&M34::pitch(t * 5.0)).scaled(cube3(4.0)), 47000 + j as u32 * 16, 0.4, 0);
                    f.sprite(spr::GLOW, p, 1.8, 0xffe9b0, 0.7);
                    for n in 1..5 {
                        let b = sat(k - n as f32 * 0.05);
                        f.sprite(spr::SPARK, mix3(from, to, b) + UP * (3.0 * sin(b * PI)), 0.4 - 0.06 * n as f32, 0xfff0c0, 0.8);
                    }
                }
            }
            sp::THIEF => {
                let (at, yaw, n) = self.thieves();
                let still = g.sp_n == 0 && g.sp_x[4] > 0.0;
                for k in 0..n {
                    if n == 3 && g.sp_k >> k & 1 == 0 {
                        continue;
                    }
                    let runs = if still || g.sp_n >= 2 && g.sp_x[5] <= 0.0 { 0.0 } else { 1.0 };
                    actors::kkami(f, at[k], yaw[k], time, 0.0, runs, 1 + k as u32);
                    if n == 1 || k == 1 {
                        crate::draw::hold(f, at[k], yaw[k], time, 3 - g.sp_n.min(2));
                        lights.add(at[k] + UP * 0.7, 8.5, v3(0.55, 0.95, 1.1) * 1.5, 0.5);
                        f.sprite(spr::GLOW, at[k] + UP * 0.6, 2.3, 0x9af0ff, 0.42);
                    }
                    if still {
                        // It sees stars.
                        for j in 0..4 {
                            let a = j as f32 * 1.571 + time * 6.0;
                            f.sprite(spr::SPARK, at[k] + v3(sin(a) * 0.42, 1.08, cos(a) * 0.42), 0.24, 0xffe27a, 0.95);
                        }
                    }
                }
            }
            // Not while the camera is in the middle of it.
            sp::SIEGE if g.sp_x[5] == 1.0 && (g.cam_p - self.on_ground(g.sp_x[0], g.sp_x[1])).flat() > 0.55 * (1.0 + 0.62 * g.sp_x[2]) => {
                let size = 1.0 + 0.62 * g.sp_x[2];
                let at = self.on_ground(g.sp_x[0], g.sp_x[1]);
                let to = v3(0.0, 0.0, 141.0) - at;
                let hurt = g.sp_x[4];
                actors::shade(f, at + UP * (0.10 * size * abs(sin(g.sp_x[3] * 2.9))), atan2(to.x, to.z), time * 0.55, size * (1.0 + 0.10 * hurt * sin(time * 40.0)), 1.0, 31, false);
                for k in 0..14 {
                    // The dark smokes off it.
                    let s = fract(k as f32 * 0.618 + time * 0.35);
                    let a = k as f32 * 2.4;
                    f.sprite(spr::PUFF, at + v3(sin(a) * size * (0.7 + 0.5 * s), size * 2.0 * s, cos(a) * size * (0.7 + 0.5 * s)), size * (0.35 + 0.4 * s), 0x2a1840, 0.42 * (1.0 - s));
                }
                if hurt > 0.0 {
                    f.sprite(spr::GLOW, at + UP * size, size * 2.6, 0xd8c0ff, 0.7 * hurt);
                }
            }
            sp::COURSE if g.chapter == 7 => {
                // Letters on their way down, each with a small parachute of light.
                for k in 0..4 {
                    let q = 8 + k * 4;
                    let t = time - g.sp_x[q + 3];
                    if g.sp_x[q + 3] <= 0.0 || t > 5.0 {
                        continue;
                    }
                    let fall = min(2.4 * t + 0.6 * t * t, max(g.sp_x[q + 1] - 9.0, 1.0));
                    let p = v3(g.sp_x[q] + 0.5 * sin(t * 2.3), g.sp_x[q + 1] - fall, g.sp_x[q + 2] + 0.5 * cos(t * 1.9));
                    add(f, id::LETTER, M34::yaw(t * 1.6, p).then(&M34::pitch(0.4 * sin(t * 3.0))).scaled(cube3(5.0)), 45700 + k as u32 * 16, 0.2, 0);
                    f.sprite(spr::GLOW, p, 1.8, 0xffe9b0, 0.6 * (1.0 - t / 5.0));
                    for j in 0..5 {
                        f.sprite(spr::SPARK, p + UP * (0.5 + j as f32 * 0.45) + v3(0.2 * sin(t * 5.0 + j as f32), 0.0, 0.0), 0.22 - 0.03 * j as f32, 0xfff0c0, 0.8);
                    }
                }
            }
            sp::MOON => {
                let (p, r, light) = self.moon_ball();
                let warm = mix3(v3(1.0, 0.55, 0.30), v3(1.0, 0.86, 0.52), light);
                add(f, id::SNOWBALL, M34::yaw(g.sp_x[5], p).then(&M34::pitch(g.sp_x[4])).scaled(cube3(r)), 47000, 0.30 + 0.26 * light, hex(0xff8a22) | 244 << 24);
                // Ribs of bamboo, and a paper moon on the side.
                for k in 0..3 {
                    let m = M34::yaw(g.sp_x[5], p).then(&M34::pitch(g.sp_x[4])).then(&M34::yaw(k as f32 * 1.047, ZERO));
                    for j in 0..20 {
                        let a = j as f32 / 20.0 * TAU;
                        f.sprite(spr::GLOW, m.point(v3(0.0, sin(a) * r * 1.01, cos(a) * r * 1.01)), 0.10, 0xb8541c, 0.85);
                    }
                }
                f.sprite(spr::GLOW, p, r * (2.7 + 0.15 * sin(time * 5.0)), 0xffa040, 0.16 + 0.16 * light);
                lights.add(p + UP * 0.3, 8.0 + 11.0 * light, warm * (0.8 + 0.9 * light), 0.7);
                for k in 0..10 {
                    let a = k as f32 * 2.4 + time * 0.9;
                    let s = fract(k as f32 * 0.618 + time * 0.4);
                    f.sprite(spr::SPARK, p + v3(sin(a) * r * (1.1 + s), (s - 0.3) * r * 1.8, cos(a) * r * (1.1 + s)), 0.16, 0xffe9a0, (1.0 - s) * (0.3 + light));
                }
                // The lamps that still wait for it.
                for e in &g.ents {
                    if e.kind == kind::LANTERN && e.group == grp::TOWN && e.on == 0 {
                        for j in 0..14 {
                            let a = j as f32 / 14.0 * TAU + time * 0.6;
                            f.sprite(spr::GLOW, e.p + v3(sin(a) * 2.4, 0.15, cos(a) * 2.4), 0.20, 0xffe9a0, 0.7);
                        }
                    }
                }
            }
            sp::BEAM => {
                let (mid, r) = self.pool();
                let out = g.sp_x[0];
                let from = mid + v3(-34.0, 64.0, -46.0);
                f.beam(from, mid, 0.8, r * 0.82, 0xfff0c0, 0.46 + 0.10 * out);
                f.beam(from, mid, 0.3, r * 0.34, 0xfffbe8, 0.26);
                lights.add(mid + UP * 3.4, r * 2.6, v3(1.0, 0.86, 0.58) * 2.2, 0.2);
                let n = 44;
                for k in 0..n {
                    let a = k as f32 / n as f32 * TAU + time * 0.15;
                    let q = mid + v3(sin(a), 0.0, cos(a)) * r;
                    if let Some((_, h)) = self.land.ground(q.x, q.z, 1e9) {
                        f.sprite(spr::GLOW, v3(q.x, h + 0.10, q.z), 0.28 + 0.16 * out * abs(sin(time * 7.0)), if out > 0.4 { 0xff9a5a } else { 0xffe9a0 }, 0.85);
                    }
                }
                for k in 0..16 {
                    // Dust that dances in it.
                    let (a, s) = (k as f32 * 2.4 + time * 0.2, fract(k as f32 * 0.618 + time * 0.05));
                    f.sprite(spr::GLOW, mid + v3(sin(a) * r * 0.8 * (1.0 - 0.3 * s), 0.4 + 6.0 * s, cos(a) * r * 0.8 * (1.0 - 0.3 * s)), 0.09, 0xfff4cc, 0.8 * sin(s * PI));
                }
                f.vignette += 0.35 * out;
            }
            sp::SNOWBALL => {
                let list = self.course();
                for k in 0..(g.sp_n as usize).min(list.len()) {
                    let p = self.on_ground(list[k][2], list[k][3]);
                    let up = (0..k).fold(0.0, |s, j| s + World::ball_size(j) * 1.62);
                    self.snow(f, p + UP * (up + World::ball_size(k) * 0.9), World::ball_size(k), k as f32, 0.4, 47000 + k as u32 * 16);
                }
                let n = g.sp_n as usize;
                if n < list.len() && g.sp_x[4] > 0.5 {
                    let q = list[n];
                    let long = v3(q[2] - q[0], 0.0, q[3] - q[1]).flat();
                    let r = mix(0.30, World::ball_size(n), sat(g.sp_x[2] / (long * 0.92)));
                    let p = self.on_ground(g.sp_x[0], g.sp_x[1]);
                    self.snow(f, p + UP * (r * 0.92), r, g.sp_x[5], g.sp_x[3], 47064);
                    let goal = self.on_ground(q[2], q[3]);
                    for s in 0..22 {
                        let a = s as f32 / 22.0 * TAU + time * 0.5;
                        f.sprite(spr::GLOW, goal + v3(sin(a) * 1.3, 0.12, cos(a) * 1.3), 0.22, 0xffe9a0, 0.75);
                    }
                }
            }
            sp::ORDER => {
                let list = self.course();
                let desk = self.on_ground(list[0][0], list[0][1]);
                for (k, s) in list.iter().enumerate().skip(1) {
                    let mesh = s[2] as i32 as usize;
                    let p = self.on_ground(s[0], s[1]);
                    let wants = g.sp_b < 0.5 && (g.sp_n as i32 as f32) < list[0][3] && self.asked(g.sp_n) == k;
                    let m = M34::yaw(time * if wants { 1.6 } else { 0.4 }, p + UP * (1.0 + 0.07 * sin(time * 2.0 + k as f32)));
                    add(f, id::STUMP_COLUMN, M34::at(p - UP * 0.1).scaled(v3(0.42, 0.34, 0.42)), 47100 + k as u32 * 32, 0.0, 0);
                    add(f, mesh, m.scaled(cube3(handy(mesh))), 47116 + k as u32 * 32, if wants { 0.7 } else { 0.25 }, 0);
                    f.sprite(spr::GLOW, p + UP * 1.3, if wants { 1.7 } else { 0.9 }, KIN_COLOR[k & 7], if wants { 0.55 } else { 0.22 });
                    if wants {
                        lights.add(p + UP * 1.8, 5.0, v3(1.0, 0.86, 0.6), 0.2);
                        f.beam(p + UP * 1.6, p + UP * 7.0, 0.16, 0.05, 0xffe0a0, 0.4);
                    }
                }
                if (g.sp_n as i32 as f32) < list[0][3] {
                    // What is asked for floats over the counter, inside a ring that runs out.
                    let mesh = list[self.asked(g.sp_n)][2] as i32 as usize;
                    let at = desk + UP * (2.9 + 0.08 * sin(time * 2.4));
                    add(f, mesh, M34::yaw(time * 0.9, at - UP * 0.25).scaled(cube3(handy(mesh) * 1.1)), 47600, 0.5, 0);
                    let left = sat(g.sp_a / list[0][2]);
                    let face = M34 { x: f.right, y: f.up, z: f.fwd, t: at };
                    for s in 0..36 {
                        let t = s as f32 / 36.0;
                        if t <= left {
                            f.sprite(spr::GLOW, face.point(v3(sin(t * TAU) * 0.95, cos(t * TAU) * 0.95, 0.0)), 0.15, if left < 0.3 { 0xff7a5a } else { 0xffe9a0 }, 0.95);
                        }
                    }
                    if g.sp_b > 0.5 {
                        let p = g.pl.p + UP * (2.05 + 0.04 * sin(time * 8.0));
                        add(f, mesh, M34::yaw(g.pl.yaw, p).scaled(cube3(handy(mesh))), 47616, 0.6, 0);
                        f.sprite(spr::GLOW, p + UP * 0.3, 1.1, 0xffe9a0, 0.45);
                        for s in 0..20 {
                            let a = s as f32 / 20.0 * TAU - time * 0.6;
                            f.sprite(spr::GLOW, desk + v3(sin(a) * 1.7, 0.1, cos(a) * 1.7), 0.24, 0xffe9a0, 0.8);
                        }
                    }
                }
            }
            sp::PATROL => {
                let list = self.course();
                for (k, q) in list.iter().enumerate() {
                    let p = self.on_ground(q[0], q[1]);
                    if (p - f.cam).len() > 110.0 {
                        continue;
                    }
                    let done = k < g.sp_n as usize;
                    let next = k == g.sp_n as usize;
                    let swing = if done && k + 1 == g.sp_n as usize { 0.6 * g.sp_x[0] * sin(time * 16.0) } else { 0.05 * sin(time * 1.7 + k as f32) };
                    add(f, id::CROOKLAMP, M34::yaw(k as f32, p).scaled(v3(0.8, 0.8, 0.8)), 47100 + k as u32 * 32, 0.0, 0);
                    add(f, id::CHIME, M34::yaw(0.0, p + UP * 0.0).then(&M34::roll(swing)).scaled(cube3(0.9)), 47116 + k as u32 * 32, if done { 1.0 } else if next { 0.6 + 0.3 * sin(time * 5.0) } else { 0.1 }, 0);
                    f.sprite(spr::GLOW, p + UP * 1.6, if next { 2.2 } else { 1.2 }, if done { 0xffe27a } else { KIN_COLOR[0] }, if next || done { 0.6 } else { 0.2 });
                    if next {
                        f.beam(p + UP * 1.4, p + UP * 26.0, 0.4, 0.1, 0xffc8a0, 0.45);
                        lights.add(p + UP * 1.8, 6.0, v3(1.0, 0.66, 0.5), 0.3);
                    }
                }
            }
            sp::FLEDGE => {
                // One more follows after every ring, not very straight yet.
                let me = &g.pl;
                let m = M34::yaw(me.yaw, me.p + UP * 0.9);
                for k in 0..(g.sp_n as usize).min(8) {
                    let back = -1.3 - 0.75 * k as f32;
                    let side = if k % 2 == 0 { 0.55 } else { -0.55 } * (1.0 + 0.35 * k as f32);
                    let p = m.point(v3(side + 0.25 * sin(time * 2.3 + k as f32), 0.35 * sin(time * 3.1 + k as f32 * 1.7), back));
                    let up = if me.grounded != 0 { 0.0 } else { 1.0 };
                    self.bird(f, p, me.yaw + 0.3 * sin(time * 1.9 + k as f32), max(up, 0.3), k as u32, time);
                }
            }
            sp::DAWN | sp::STAGE => {
                let q = self.course()[0];
                let mid = self.on_ground(q[0], q[1]);
                let dawn = g.sp == sp::DAWN;
                self.beats(f, if dawn { &DAWN8 } else { &STAGE4 }, q[2], mid + UP * 1.7, time);
                add(f, id::MUSICBOX, M34::yaw(PI, mid + UP * 0.02).scaled(cube3(1.5)), 47200, 0.5, 0);
                for k in 0..8 {
                    let on = g.sp_x[k];
                    let c = singer(k);
                    let p = self.on_ground(mid.x + c.x, mid.z + c.z) + UP * 1.9;
                    f.sprite(spr::GLOW, p, 1.1 + 2.2 * on, KIN_COLOR[k], 0.18 + 0.6 * on);
                    if on > 0.03 {
                        f.beam(p, mid + UP * 1.7, 0.05, 0.25 * on, KIN_COLOR[k], 0.6 * on);
                        lights.add(p + UP * 0.3, 3.0 + 6.0 * on, unpack(hex(KIN_COLOR[k])) * (0.5 + on), 0.3);
                    }
                }
                if !dawn {
                    // Lights of a stage.
                    lights.add(mid + v3(-3.0, 4.4, -1.6), 13.0, v3(1.0, 0.80, 0.62) * 1.3, 0.3);
                    lights.add(mid + v3(3.4, 4.4, -1.0), 13.0, v3(1.0, 0.70, 0.86) * 1.1, 0.3);
                    for s in [-1.0f32, 1.0] {
                        let top = mid + v3(s * 7.0, 9.0, 5.0);
                        f.beam(top, mid + v3(2.0 * sin(time * 0.8 + s), 0.0, 1.5), 0.15, 1.9, if s > 0.0 { 0xff9ad0 } else { 0x8ad0ff }, 0.24);
                    }
                }
            }
            _ => {}
        }
    }
    fn snow(&self, f: &mut Frame, p: V3, r: f32, yaw: f32, turned: f32, key: u32) {
        add(f, id::SNOWBALL, M34::yaw(yaw, p).then(&M34::pitch(turned)).scaled(cube3(r)), key, 0.0, 0);
        f.ball(p, r);
    }
}
