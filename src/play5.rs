//! What makes the ruins, the night of the siege and the last delivery more than errands: a small shade that steals light
//! because it is cold, a shade as tall as a house, statues that speak to whoever walks by, and letters that fall from the sky.

use crate::World;
use crate::frame::spr;
use crate::game::*;
use crate::math::*;
use crate::play2::tip;
use crate::story::Who;
use crate::story::*;

/// Where the little thief runs, and in the end where it hides.
const RUN: [[f32; 2]; 12] = [[150.0, 197.0], [142.0, 195.5], [134.0, 200.0], [125.0, 204.0], [120.0, 198.0], [127.0, 195.0], [130.0, 188.0], [131.0, 181.0], [138.0, 178.0], [143.0, 185.0], [147.0, 191.0], [152.0, 194.0]];
const CIRCLE: [f32; 2] = [178.0, 205.0];
const HIDE: [[f32; 2]; 3] = [[200.8, 191.0], [203.0, 184.0], [200.0, 177.5]];
/// How long the leap from one place to the next takes.
const LEAP: f32 = 1.25;

impl World {
    /// The small shades that are about in the chase: where they are, which way they look, and whether one holds the light.
    pub fn thieves(&self) -> ([V3; 3], [f32; 3], usize) {
        let g = &self.game;
        let x = &g.sp_x;
        let mut p = [ZERO; 3];
        let mut yaw = [x[8]; 3];
        if x[5] > 0.0 || g.sp_n != 1 {
            let leap = if x[5] > 0.0 { sin(sat(1.0 - x[5] / LEAP) * PI) * 6.5 } else { 0.0 };
            p[0] = self.on_ground(x[0], x[1]) + UP * (leap + x[2]);
            return (p, yaw, 1);
        }
        for k in 0..3 {
            let a = x[11] + k as f32 * TAU / 3.0;
            let r = 4.3 + 0.9 * sin(g.time * 1.7 + k as f32);
            p[k] = self.on_ground(CIRCLE[0] + sin(a) * r, CIRCLE[1] + cos(a) * r) + UP * (0.30 * max(sin(g.time * 9.0 + k as f32 * 2.0), 0.0));
            yaw[k] = a + if x[13] > 0.0 { HALF } else { -HALF };
        }
        (p, yaw, 3)
    }
    fn leap_to(&mut self, q: [f32; 2]) {
        let x = &mut self.game.sp_x;
        (x[6], x[7]) = (x[0], x[1]);
        (x[9], x[10]) = (q[0], q[1]);
        (x[5], x[2], x[4]) = (LEAP, 0.0, 0.0);
    }
    /// A chase through the ruins: catch it, tell it from its copies, and at last come near without frightening it.
    pub fn play_thief(&mut self, fresh: bool) -> bool {
        let dt = self.game.dt;
        if fresh {
            self.game.sp_x = [0.0; 24];
            (self.game.sp_x[0], self.game.sp_x[1], self.game.sp_x[13]) = (156.0, 200.0, 1.0);
            self.game.sp_k = 7;
        }
        let me = self.game.pl.p;
        self.game.hud[7] = self.game.sp_n as i32 as f32;
        self.game.hud[8] = 3.0;
        self.game.sp_x[17] = max(self.game.sp_x[17] - dt, 0.0);
        if self.game.sp_x[5] > 0.0 {
            // Off it goes, high over the walls.
            let x = &mut self.game.sp_x;
            x[5] -= dt;
            let k = smooth(0.0, 1.0, 1.0 - max(x[5], 0.0) / LEAP);
            (x[0], x[1]) = (mix(x[6], x[9], k), mix(x[7], x[10], k));
            x[8] = atan2(x[9] - x[6], x[10] - x[7]);
            let to = self.on_ground(self.game.sp_x[9], self.game.sp_x[10]);
            if self.game.sp_x[5] <= 0.0 {
                self.sound(snd::LAND);
                self.burst(to + UP * 0.3, 12, 2.4, 0x9a8ac8, 0.18);
            }
            let (at, _, _) = self.thieves();
            self.part(spr::SPARK, at[0] + UP * 0.5, ZERO, 0.8, 0.22, 0xffe9a0);
            (self.game.hint, self.game.has_hint) = (to, 1);
            return false;
        }
        let (at, _, _) = self.thieves();
        let wave = if self.game.pl.pulse > 0.0 { (1.0 - self.game.pl.pulse) * 7.5 + 0.6 } else { 0.0 };
        // The light that it carries leaves a trail to follow.
        if fract(self.game.time * 9.0) < dt * 9.0 {
            let p = at[if self.game.sp_n == 1 { 1 } else { 0 }];
            self.part(spr::SPARK, p + UP * 0.5, UP * 0.25, 2.4, 0.26, 0xaef4ff);
        }
        let near = |p: V3, r: f32| (p - me).flat() < r && abs(p.y - me.y) < 2.4;
        match self.game.sp_n {
            0 => {
                let p = at[0];
                let far = (p - me).flat();
                if wave > 0.0 && far < wave && self.game.sp_x[4] <= 0.0 && self.game.sp_x[17] <= 0.0 {
                    (self.game.sp_x[4], self.game.sp_x[17]) = (1.7, 4.0);
                    self.sound(snd::POOF);
                    self.shout(Who::Kkami, 0, "히익! 눈부셔!" /*= Eek! Too bright! */, 1.8);
                }
                let x = &mut self.game.sp_x;
                x[2] = 0.0;
                if x[4] > 0.0 {
                    // Sits there and sees stars.
                    x[4] -= dt;
                } else {
                    let q = RUN[x[3] as i32 as usize % RUN.len()];
                    let d = v3(q[0] - x[0], 0.0, q[1] - x[1]);
                    if d.flat() < 1.0 {
                        x[3] += 1.0;
                    }
                    let fast = if far < 4.5 { 6.7 } else if far < 9.0 { 5.9 } else if far < 15.0 { 3.6 } else { 0.0 };
                    if fast > 0.0 {
                        let n = d.flat_dir();
                        (x[0], x[1]) = (x[0] + n.x * fast * dt, x[1] + n.z * fast * dt);
                        x[8] += turn(x[8], atan2(n.x, n.z)) * (1.0 - exp_neg(9.0 * dt));
                        x[2] = 0.16 * abs(sin(self.game.time * 11.0));
                        // It looks round once too often.
                        x[16] += dt;
                        if x[16] > 6.4 {
                            (x[16], x[4]) = (0.0, 1.0);
                            self.sound(snd::LAND);
                            self.burst(p + UP * 0.2, 9, 2.0, 0x9a8ac8, 0.16);
                        }
                    } else {
                        // Waits for whoever has lost sight of it, and hops.
                        x[8] = atan2(me.x - x[0], me.z - x[1]);
                        x[2] = 0.35 * abs(sin(self.game.time * 5.0));
                    }
                }
                (self.game.hint, self.game.has_hint) = (p, 1);
                if near(p, 1.7) {
                    if self.game.sp_x[14] == 0.0 {
                        // The first time it slips through one's fingers.
                        let k = self.game.sp_x[3] as i32 as usize + 6;
                        (self.game.sp_x[14], self.game.sp_x[3], self.game.sp_x[16]) = (1.0, k as i32 as f32, 0.0);
                        self.sound(snd::JUMP);
                        self.sound(snd::GIGGLE);
                        self.burst(p + UP * 0.5, 14, 3.0, 0xaef4ff, 0.2);
                        self.shout(Who::Kkami, 0, "미끄덩—! 못 잡지롱!" /*= Slippery! Can't catch me! */, 2.4);
                        self.leap_to(RUN[k % RUN.len()]);
                        return false;
                    }
                    self.caught_piece(p);
                    self.leap_to(CIRCLE);
                }
            }
            1 => {
                let x = &mut self.game.sp_x;
                x[11] += dt * (0.95 + 0.35 * sin(self.game.time * 0.9)) * x[13];
                let mut real = false;
                for k in 0..3 {
                    if self.game.sp_k >> k & 1 == 0 {
                        continue;
                    }
                    let lit = wave > 0.0 && (at[k] - me).flat() < wave;
                    if k == 1 {
                        real = near(at[1], 1.6);
                    } else if lit || near(at[k], 1.4) {
                        // Only smoke.
                        self.game.sp_k &= !(1 << k);
                        self.sound(snd::POP);
                        self.burst(at[k] + UP * 0.5, 22, 3.4, 0x6a5a9a, 0.26);
                        self.game.sp_x[13] = -self.game.sp_x[13];
                        if !lit {
                            self.shout(Who::Mongi, 0, "가짜야! 반짝이는 걸 안은 애가 진짜!" /*= A fake! The real one is hugging something shiny! */, 2.8);
                        }
                    }
                }
                (self.game.hint, self.game.has_hint) = (at[1], 1);
                if real {
                    self.caught_piece(at[1]);
                    (self.game.sp_x[0], self.game.sp_x[1]) = (at[1].x, at[1].z);
                    self.leap_to(HIDE[0]);
                    self.text(ui::KEYS, "dim");
                    self.shout(Who::Mongi, 0, "구석에 숨었어. 떨고 있네…… 빛을 낮추고 살살 가 보자." /*= It's hiding in the corner. It's shaking... Dim your light and go gently. */, 5.0);
                }
            }
            _ => {
                let p = at[0];
                let far = (p - me).flat();
                let x = &mut self.game.sp_x;
                // Shivers with its back to the wall.
                x[8] = atan2(me.x - x[0], me.z - x[1]);
                x[2] = 0.0;
                let bright = self.game.pl.dim < 0.45 && self.game.pl.v.flat() > 3.6 || wave > 0.0;
                if far < 8.0 && bright && x[12] < 2.0 {
                    x[12] += 1.0;
                    let q = HIDE[x[12] as i32 as usize % 3];
                    self.shout(Who::Kkami, 0, "히익!" /*= Eek! */, 1.2);
                    self.sound(snd::JUMP);
                    self.leap_to(q);
                    return false;
                }
                self.game.tip = if far < 12.0 { tip::DIM } else { 0 };
                (self.game.hint, self.game.has_hint) = (p, 1);
                if near(p, 2.6) {
                    let g = &mut self.game;
                    (g.pal, g.pal_p, g.pal_yaw) = (1, p, g.sp_x[8]);
                    (g.tip, g.hud[8]) = (0, 0.0);
                    self.text(ui::KEYS, "");
                    return true;
                }
            }
        }
        false
    }
    /// It lets go of one of the pieces.
    fn caught_piece(&mut self, p: V3) {
        self.game.sp_n += 1;
        self.sound(snd::FOUND);
        self.sound(snd::ITEM);
        self.burst(p + UP * 0.6, 34, 4.4, 0xb8f4ff, 0.24);
        (self.game.slow, self.game.slow_t) = (0.35, 0.12);
        self.game.shake = max(self.game.shake, 0.2);
        self.game.sp_x[4] = 0.0;
    }

    /// The small shade when it is a friend: 1 cold and afraid, 2 warm and close behind, 3 busy with the lamps of the village.
    pub fn pal(&mut self) {
        let dt = self.game.dt;
        let g = &self.game;
        if g.pal == 0 {
            return;
        }
        let me = g.pl.p;
        let old = g.pal_p;
        // The thing that one does with it is where it is.
        for e in &mut self.game.ents {
            if e.kind == kind::SPOT && e.group == PAL_SPOT {
                e.p = old;
            }
        }
        let g = &self.game;
        let mut to = old;
        let mut fast = 0.0;
        if g.pal == 2 {
            if g.pl.grounded == 0 && g.pl.gliding != 0 || (old - me).len() > 22.0 {
                // Rides along in the bag.
                let back = v3(sin(g.pl.yaw), 0.0, cos(g.pl.yaw));
                let yaw = g.pl.yaw;
                self.game.pal_p = me - back * 0.42 + UP * 0.62;
                self.game.pal_yaw = yaw;
                return;
            }
            let d = v3(old.x - me.x, 0.0, old.z - me.z);
            let away = if d.flat() > 0.3 { d.flat_dir() } else { v3(-sin(g.pl.yaw), 0.0, -cos(g.pl.yaw)) };
            if d.flat() > 2.2 || d.flat() < 1.2 {
                to = me + away * 1.7;
                fast = clamp((d.flat() - 1.0) * 3.4, 1.6, 9.0);
            }
        } else if g.pal == 3 {
            // To the nearest lamp that is out.
            let mut best = 1e9;
            let mut lamp = MAX_ENTS;
            for (i, e) in g.ents.iter().enumerate() {
                let d = (e.p - old).flat();
                if e.kind == kind::LANTERN && e.group == grp::SIEGE && e.on == 0 && d < best {
                    (best, lamp) = (d, i);
                }
            }
            if lamp < MAX_ENTS && g.pal_t <= 0.0 {
                to = g.ents[lamp].p;
                fast = 5.4;
                if best < 1.6 {
                    let p = to;
                    self.game.ents[lamp].on = 1;
                    self.game.pal_t = 9.0;
                    self.sound(snd::LIGHT);
                    self.burst(p + UP * 1.6, 26, 4.0, 0xffd070, 0.24);
                    self.shout(Who::Kkami, 0, "켰다! 깜이가 켰다!" /*= Lit it! Kkami lit it! */, 2.2);
                    return;
                }
            } else {
                to = self.on_ground(1.8, 137.0);
                fast = if (to - old).flat() > 1.0 { 4.0 } else { 0.0 };
            }
        }
        let g = &mut self.game;
        g.pal_t = max(g.pal_t - dt, 0.0);
        let d = v3(to.x - old.x, 0.0, to.z - old.z);
        if fast > 0.0 && d.flat() > 0.15 {
            let step = d.flat_dir() * min(fast * dt, d.flat());
            g.pal_yaw += turn(g.pal_yaw, atan2(d.x, d.z)) * (1.0 - exp_neg(9.0 * dt));
            g.pal_run = ease(g.pal_run, 1.0, 9.0, dt);
            let q = self.on_ground(old.x + step.x, old.z + step.z);
            // Where the robot stands on something, so does its friend.
            let y = if self.game.pal == 2 && self.game.pl.grounded != 0 && abs(q.y - me.y) > 1.4 && (q - me).flat() < 4.0 { me.y } else { q.y };
            self.game.pal_p = v3(q.x, ease(old.y, y, 12.0, dt), q.z);
        } else {
            g.pal_run = ease(g.pal_run, 0.0, 9.0, dt);
            if g.pal != 1 {
                g.pal_yaw += turn(g.pal_yaw, atan2(me.x - old.x, me.z - old.z)) * (1.0 - exp_neg(5.0 * dt));
            }
        }
    }
    /// From cold to warm, once somebody shares.
    pub fn warm_pal(&mut self) {
        let p = self.game.pal_p;
        self.game.pal = 2;
        self.sound(snd::LIGHT);
        self.sound(snd::TWINKLE);
        self.burst(p + UP * 0.5, 40, 3.6, 0xffc860, 0.24);
        self.burst(p + UP * 0.4, 16, 1.6, 0xffe9b0, 0.34);
        let from = self.game.pl.p + UP * 1.75;
        for k in 0..18 {
            let t = k as f32 / 17.0;
            self.part(spr::SPARK, mix3(from, p + UP * 0.5, t) + UP * (0.8 * sin(t * PI)), UP * 0.3, 0.7 + 0.5 * t, 0.26, 0xffe08a);
        }
        self.game.shake = max(self.game.shake, 0.1);
    }

    /// The night sends its largest: a shade as tall as a house, which every wave of light makes smaller.
    pub fn siege_giant(&mut self) {
        const COMES: f32 = 62.0;
        let dt = self.game.dt;
        let t = self.game.sp_t;
        if self.at_times(34.0) {
            // The little one has come after its friend.
            (self.game.pal, self.game.pal_t) = (3, 0.0);
            self.game.pal_p = self.on_ground(26.0, 128.0);
            self.shout(Who::Kkami, 0, "토리! 깜이도…… 깜이도 불 켤래!" /*= Tori! Kkami too... Kkami wants to light lamps, too! */, 4.0);
        }
        if self.at_times(COMES) {
            let p = self.on_ground(0.0, 178.0);
            let x = &mut self.game.sp_x;
            (x[0], x[1], x[2], x[3], x[4], x[5]) = (p.x, p.z, 5.0, 0.0, 0.0, 1.0);
            self.sound(snd::RUMBLE);
            self.game.shake = 1.2;
            self.shout(Who::Songi, 0, "으아아! 저, 저거 집보다 커!!" /*= Waaah! Th-that one's bigger than a house!! */, 3.6);
        }
        if self.game.sp_x[5] != 1.0 {
            return;
        }
        let at = self.on_ground(self.game.sp_x[0], self.game.sp_x[1]);
        let me = self.game.pl.p;
        let size = 1.0 + 0.62 * self.game.sp_x[2];
        let square = self.on_ground(0.0, 141.0);
        let d = square - at;
        let x = &mut self.game.sp_x;
        x[4] = max(x[4] - dt, 0.0);
        x[3] += dt;
        // Each step shakes the ground.
        if x[4] <= 0.0 {
            let pace = 1.9;
            let n = d.flat_dir();
            (x[0], x[1]) = (x[0] + n.x * pace * dt, x[1] + n.z * pace * dt);
            if x[3] > 1.1 {
                x[3] = 0.0;
                self.game.shake = max(self.game.shake, clamp(0.55 - 0.012 * (at - me).flat(), 0.1, 0.5));
                self.sound(snd::LAND);
            }
        } else {
            // Thrown back by the light.
            let n = (at - me).flat_dir();
            (x[0], x[1]) = (x[0] + n.x * 7.5 * x[4] * dt, x[1] + n.z * 7.5 * x[4] * dt);
        }
        let r = if self.game.pl.pulse > 0.0 { (1.0 - self.game.pl.pulse) * 7.5 + 0.6 } else { 0.0 };
        if r > 0.0 && (at - me).flat() < r + 0.5 * size && self.game.sp_x[6] <= 0.0 {
            self.game.sp_x[2] -= 1.0;
            (self.game.sp_x[4], self.game.sp_x[6]) = (1.0, 0.8);
            self.sound(snd::POOF);
            self.sound(snd::NOTE + (5.0 - self.game.sp_x[2]) as i32 as u32 % 5);
            (self.game.slow, self.game.slow_t) = (0.25, 0.16);
            self.game.shake = max(self.game.shake, 0.6);
            self.burst(at + UP * size, 44, 7.0, 0xc8a0ff, 0.34);
            if self.game.sp_x[2] == 3.0 {
                self.shout(Who::Mongi, 0, "작아졌어! 빛을 맞을 때마다 작아져!" /*= It shrank! Every wave makes it smaller! */, 3.2);
            }
        }
        self.game.sp_x[6] = max(self.game.sp_x[6] - dt, 0.0);
        if self.game.sp_x[2] <= 0.0 {
            self.game.sp_x[5] = 2.0;
            self.sound(snd::FANFARE);
            for k in 0..5 {
                let a = k as f32 * TAU / 5.0;
                self.burst(at + v3(sin(a) * 1.4, 1.2, cos(a) * 1.4), 24, 6.0, [0xffd070, 0xffa0c0, 0xa0f0ff, 0xc8ffa0, 0xe0b0ff][k], 0.30);
            }
            for e in &mut self.game.ents {
                if e.group == grp::SIEGE && e.kind == kind::LANTERN {
                    e.on = 1;
                }
            }
            self.shout(Who::Kkami, 0, "……쟤도, 추웠나 봐." /*= ...I think it was cold, too. */, 4.4);
            return;
        }
        if d.flat() < 3.0 {
            // It has reached the square: every lamp gutters, and it starts over from the edge.
            let mut out = 0;
            for e in &mut self.game.ents {
                if e.group == grp::SIEGE && e.kind == kind::LANTERN && e.on != 0 && out < 3 {
                    (e.on, out) = (0, out + 1);
                }
            }
            self.sound(snd::OUT);
            let p = self.on_ground(0.0, 172.0);
            (self.game.sp_x[0], self.game.sp_x[1]) = (p.x, p.z);
        }
        (self.game.hint, self.game.has_hint) = (at, 1);
    }

    /// Those who walk past the statues hear them, one after the other.
    pub fn whispers(&mut self) {
        let room = self.level.realm == 5;
        if self.game.locked != 0 || self.game.texts[ui::LINE].len > 0 || !matches!(self.game.chapter, 4 | 7) && !room {
            return;
        }
        let me = self.game.pl.p;
        if room {
            // The things in the little one's room tell what they know, a line at a time.
            let (at, k) = (self.game.tells as usize, self.game.tells_i as usize);
            if at > 0 {
                if let Some(C::Spot(_, _, _, _, _, _, t)) = cmd(at) {
                    if k < t.len() {
                        self.game.tells_i += 1;
                        let (who, look, s) = t[k];
                        self.shout(who, look, s, 4.2);
                        return;
                    }
                }
                self.game.tells = 0;
            }
            for i in 0..MAX_ENTS {
                let e = self.game.ents[i];
                if e.kind == kind::SPOT && e.group == 194 && e.on == 0 && (e.p - me).flat() < 3.4 {
                    self.game.ents[i].on = 1;
                    (self.game.tells, self.game.tells_i) = (e.id, 0);
                    self.sound(snd::TWINKLE);
                    self.burst(e.p + UP, 10, 1.8, 0xffe0a0, 0.18);
                    return;
                }
            }
            return;
        }
        for i in 0..MAX_ENTS {
            let e = self.game.ents[i];
            if e.kind == kind::STATUE && e.on == 0 && (e.p - me).flat() < 4.4 {
                self.game.ents[i].on = 1;
                self.sound(snd::TWINKLE);
                self.burst(e.p + UP * 1.2, 14, 1.8, if self.game.chapter == 7 { 0xffe0a0 } else { 0xbfe8ff }, 0.2);
                let s = if self.game.chapter == 7 { REPLIES[e.id as usize % 6] } else { STATUES[e.id as usize % 6] };
                self.shout(Who::Memory, crate::actors::look::SAD, s, 5.0);
                return;
            }
        }
    }

    /// Letters that were let go over the roofs, and those who catch them.
    pub fn mail(&mut self, got: usize) {
        let n = self.game.sp_k as usize;
        if self.game.chapter != 7 || got <= n {
            return;
        }
        self.game.sp_k = got as u32;
        let p = self.game.pl.p;
        self.sound(snd::ITEM);
        // Where it was let go and when, for the picture.
        let k = 8 + (got - 1) % 4 * 4;
        let x = &mut self.game.sp_x;
        (x[k], x[k + 1], x[k + 2], x[k + 3]) = (p.x, p.y, p.z, self.game.time);
        for j in 0..3 {
            self.burst(p - UP * (0.6 + j as f32), 14, 3.2, [0xffb0c8, 0xffe08a, 0xa0e8ff][j], 0.22);
        }
        const THANKS: [&str; 6] = ["편지다! 하늘에서 편지가 떨어졌다!" /*= A letter! A letter fell from the sky! */, "토리다—! 여기야, 여기!" /*= It's Tori! Over here, over here! */, "굴뚝으로 쏙! 솜씨 좋다!" /*= Right down the chimney! Nice shot! */, "고마워! 답장은 메아리로 보낼게!" /*= Thank you! I'll send my answer by echo! */, "우리 집에도 왔어! 우리 집에도!" /*= We got one! We got one, too! */, "……내 이름이 적혀 있네. 헤헤." /*= ...It has my name on it. Hehe. */];
        self.shout(Who::Nobody, 0, THANKS[(got - 1) % 6], 2.6);
    }
}

/// Where the star train passes south of the island, by the way that it has gone: from afar, along the shore, and off again.
fn track(k: f32) -> V3 {
    let a = -1.6 + 3.2 * k;
    let r = 50.0 + max(abs(a) - 0.85, 0.0) * 62.0;
    v3(sin(a) * r, 0.0, -20.0 - cos(a) * r)
}
impl World {
    /// Hide and seek. Whoever comes near hears it giggle, and in the end it cannot sit still.
    pub fn play_seek(&mut self, fresh: bool) -> bool {
        let list = self.course();
        let n = self.game.sp_n as usize;
        let dt = self.game.dt;
        if fresh {
            self.game.sp_x = [0.0; 24];
            self.game.pal = 4;
        }
        let q = list[n.min(list.len() - 1)];
        let at = self.on_ground(q[0], q[1]);
        let me = self.game.pl.p;
        let far = (at - me).flat();
        self.game.hud[7] = n as i32 as f32;
        self.game.hud[8] = list.len() as i32 as f32;
        let g = &mut self.game;
        g.sp_x[0] += dt;
        // It peeps out now and then.
        let peep = max(sin(g.sp_x[0] * 2.4), 0.0);
        g.pal_p = at + UP * (0.42 * peep * peep * peep);
        g.pal_yaw += turn(g.pal_yaw, atan2(me.x - at.x, me.z - at.z)) * (1.0 - exp_neg(6.0 * dt));
        g.pal_run = 0.0;
        if far < 13.0 {
            g.sp_x[1] += dt;
        }
        let shows = g.sp_x[1] > 4.0;
        // First only roughly where, then exactly.
        let a = n as f32 * 2.3 + 0.7;
        let to = if shows || far < 5.0 { at } else { at + v3(sin(a) * 4.0, 0.0, cos(a) * 4.0) };
        (g.hint, g.has_hint) = (to, 1);
        if g.sp_x[0] - g.sp_x[2] > 2.62 && far < 24.0 {
            g.sp_x[2] = g.sp_x[0];
            self.sound(snd::GIGGLE);
            self.burst(at + UP * 0.9, 3, 1.4, 0xffe0a0, 0.16);
        }
        if far < 2.1 {
            const FOUND: [&str; 4] = ["꺅! 들켰다!" /*= Eep! You found me! */, "히히, 눈 감고 있었는데!" /*= Hehe, but I had my eyes closed! */, "깜깜한 데 숨었는데…… 어떻게 알았어?" /*= I hid in the dark... How did you know? */, "졌다! 토리 최고!" /*= I give up! Tori is the best! */];
            self.sound(snd::FOUND);
            self.burst(at + UP * 0.6, 30, 4.2, 0xffc860, 0.24);
            self.shout(Who::Kkami, 0, FOUND[n % 4], 2.6);
            self.game.sp_n += 1;
            (self.game.sp_x[1], self.game.sp_x[2]) = (0.0, self.game.sp_x[0]);
            if self.game.sp_n as usize >= list.len() {
                (self.game.pal, self.game.hud[8]) = (2, 0.0);
                self.sound(snd::FANFARE);
                return true;
            }
        }
        false
    }

    /// The star train leaves too early. One rides the wind and lands on its roof.
    pub fn play_board(&mut self, fresh: bool) -> bool {
        const ROOF: f32 = 3.72;
        const LAP: f32 = 25.0;
        let dt = self.game.dt;
        if fresh {
            self.game.sp_x = [0.0; 24];
            self.game.sp_x[0] = 0.30;
        }
        let high = self.on_ground(4.0, -44.0).y + 4.0;
        self.game.sp_x[0] = fract(self.game.sp_x[0] + dt / LAP);
        let k = self.game.sp_x[0];
        let (p, q) = (track(k), track(k + 0.004));
        let d = (q - p).flat_dir();
        let g = &mut self.game;
        (g.train, g.train_v) = (1, 9.0);
        g.train_p = v3(p.x, high + 0.5 * sin(g.time * 0.8), p.z);
        g.train_yaw = atan2(d.x, d.z);
        if g.sp_n == 1 {
            // On the roof, and away.
            g.sp_x[1] += dt;
            let t = g.sp_x[1];
            let c = g.train_p - d * 7.7;
            let side = v3(d.z, 0.0, -d.x);
            (g.pl.p, g.pl.v, g.pl.grounded, g.pl.yaw) = (v3(c.x, high + ROOF, c.z), ZERO, 1, g.train_yaw + 0.5);
            (g.pl.safe, g.pl.gliding, g.locked) = (g.pl.p, 0, 1);
            // The camera flies along, on the side of the open sky.
            let eye = c + side * (7.5 - 0.5 * t) + UP * (5.4 - 0.2 * t) + d * (3.4 - 0.9 * t);
            (g.cine, g.cine_t, g.cine_len, g.cine_from, g.cine_to) = (1, 1.0, 0.0, [eye, c + UP * 4.0], [eye, c + UP * 4.0]);
            if t > 4.6 {
                (g.fade_to, g.fade_speed, g.fade_white) = (1.0, 1.1, 0);
            }
            return t > 5.8;
        }
        let me = g.pl.p;
        // The middle of its three wagons, and where that will be by the time that one gets there.
        let wagon = |k: f32| {
            let (p, q) = (track(k), track(k + 0.004));
            p - (q - p).flat_dir() * 7.7
        };
        let mut meet = wagon(k);
        for _ in 0..4 {
            let t = (meet - me).flat() / 9.5;
            meet = wagon(min(k + t / LAP, 1.0));
        }
        let roof = high + ROOF;
        let low = me.y < roof + 1.0 + 0.24 * (meet - me).flat();
        let near = v3(wagon(k).x - me.x, roof - me.y, wagon(k).z - me.z);
        if g.pl.grounded == 0 && near.len() < 15.0 && me.y > roof - 2.5 {
            // The wind of the wagons pulls one along.
            let pull = near.norm() * (26.0 * dt);
            g.pl.v = g.pl.v + v3(pull.x, 0.0, pull.z);
        }
        (g.hint, g.has_hint) = (if low { v3(0.5, 34.0, -34.0) } else { v3(meet.x, roof + 0.5, meet.z) }, 1);
        for j in 0..3 {
            let c = g.train_p - d * (7.7 * j as f32);
            let o = me - c;
            let (along, side) = (o.x * d.x + o.z * d.z, o.x * d.z - o.z * d.x);
            if g.pl.grounded == 0 && abs(along) < 4.4 && abs(side) < 3.0 && me.y > roof - 1.6 && me.y < roof + 1.4 {
                g.pl.p = v3(c.x, roof, c.z);
                (g.pl.v, g.pl.gliding, g.pl.squash) = (ZERO, 0, 0.6);
                self.sound(snd::LAND);
                self.sound(snd::FANFARE);
                self.burst(self.game.pl.p, 40, 5.0, 0xffe08a, 0.26);
                self.game.shake = 0.4;
                self.game.sp_n = 1;
                self.text(ui::GOAL, "");
                self.text(ui::KEYS, "");
                self.shout(Who::Deol, 0, "표보다 손님이 먼저 날아오시다니. 육백 년 만에 처음입니다. 덜컹!" /*= A passenger who arrives before the ticket, and by air. A first in six hundred years. Clatter! */, 5.2);
                return false;
            }
        }
        false
    }
}
const HALF: f32 = PI * 0.5;
/// The group of the one thing that goes where the small shade is.
pub const PAL_SPOT: u32 = 90;
