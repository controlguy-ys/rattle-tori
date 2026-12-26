//! The fourth part: scenes about gathering a morning, one piece at a time.

use crate::World;
use crate::frame::*;
use crate::game::*;
use crate::level::*;
use crate::math::*;
use crate::play2::tip;
use crate::play3::{KIN_COLOR, VOICE, along4};
use crate::story::*;
use crate::terrain::*;
use crate::things::LULLABY;

const OWN: u32 = 98;

/// The lullaby of the eight from its last note to its first: that is how one wakes somebody.
pub const DAWN8: [(f32, u32); 32] = [
    (0.0, 7), (4.0, 6), (6.0, 5), (8.0, 4), (9.0, 2), (10.0, 1), (11.0, 2), (12.0, 0),
    (16.0, 6), (17.0, 5), (18.0, 4), (20.0, 1), (21.0, 3), (22.0, 2), (23.0, 3), (24.0, 5),
    (28.0, 1), (29.0, 2), (30.0, 4), (32.0, 5), (33.0, 2), (34.0, 1), (35.0, 2), (36.0, 4),
    (40.0, 2), (41.0, 3), (42.0, 1), (44.0, 0), (45.0, 2), (46.0, 1), (47.0, 2), (48.0, 7),
];
/// The fourth one's song about breakfast, for a street corner.
pub const STAGE4: [(f32, u32); 44] = [
    (0.0, 4), (1.0, 4), (2.0, 2), (3.0, 4), (4.0, 5), (6.0, 4), (8.0, 3), (9.0, 3), (10.0, 1), (11.0, 3), (12.0, 4),
    (16.0, 4), (17.0, 4), (18.0, 2), (19.0, 4), (20.0, 7), (22.0, 5), (24.0, 4), (25.0, 3), (26.0, 2), (27.0, 1), (28.0, 0),
    (32.0, 5), (33.0, 5), (34.0, 7), (35.0, 5), (36.0, 4), (38.0, 2), (40.0, 3), (41.0, 3), (42.0, 5), (43.0, 3), (44.0, 4),
    (48.0, 4), (49.0, 5), (50.0, 4), (51.0, 2), (52.0, 7), (54.0, 6), (56.0, 5), (57.0, 3), (58.0, 2), (59.0, 1), (60.0, 0),
];
/// Where the singer of a voice stands around the middle of a stage.
pub fn singer(who: usize) -> V3 {
    let a = (who as f32 - 3.5) * 0.40;
    v3(sin(a) * 5.6, 0.0, cos(a) * 5.6 - 1.4)
}

/// What is called out when the lantern bowls a shade over.
const STRIKE: [&str; 5] = ["데구르르— 쾅!" /*= Rumble, rumble... BONK! */, "스트라이크!" /*= Strike! */, "그림자가 퐁!" /*= Poof goes the shadow! */, "한 번 더!" /*= One more! */, "반짝반짝 펀치!" /*= Sparkly punch! */];
/// What is said over the counter, by the chapter it stands in.
const THANKS: [&str; 6] = ["잘 먹겠습니다!" /*= Thanks for the food! */, "우와, 따끈따끈!" /*= Ooh, nice and hot! */, "하나 더 주세요!" /*= One more, please! */, "이 냄새! 이 냄새야!" /*= That smell! That's the one! */, "아침이 이렇게 맛있었어?" /*= Has breakfast always been this good? */, "배가 노래해!" /*= My tummy is singing! */];
const PAINTED: [&str; 6] = ["어머, 내 볼에 색이!" /*= Oh my, my cheeks have color! */, "이 색, 살아 있을 때 좋아했는데!" /*= I loved this color when I was alive! */, "흰색도 좋았지만, 이건 더 좋아!" /*= White was fine, but this is finer! */, "나 이제 과일 같아!" /*= I look like fruit now! */, "거울! 누가 거울 좀!" /*= A mirror! Somebody get a mirror! */, "……예쁘다. 내가." /*= ...Pretty. Me. */];
const WARM: [&str; 6] = ["허허, 이 장작은 잘 마르기도 했구먼." /*= Ho ho, now that is dry wood. */, "앗 뜨거! 뜨거운 거 좋아!" /*= Ow, hot! I love hot! */, "무거웠는데, 둘이 드니까 가벼워요." /*= It was heavy. With two, it's light. */, "군밤 냄새 난다! 할배, 나 하나만!" /*= Roasted chestnuts! Grandpa, just one! */, "불이 살아나는구먼. 옳지, 옳지." /*= There, it's coming back. That's it. */, "저 땀나요. 로봇인데요!" /*= I'm sweating. And I'm a robot! */];
const JARS: [&str; 6] = ["첫 종소리입니다! 이상 없습니다!" /*= The first bell! All clear! */, "온기예요. 식기 전에요!" /*= Warmth. Before it cools! */, "새소리예요. 콩이가 앞줄이에요." /*= Birdsong. Bean is in the front row. */, "노래다! 제일 큰 걸로!" /*= A song! The biggest one! */, "……색." /*= ...Color. */, "아침밥 냄새예요. 다 같이 만든 거예요." /*= The smell of breakfast. We all made it. */];

impl World {
    pub fn play4(&mut self, id: u32, fresh: bool) -> bool {
        match id {
            sp::BEAM => self.play_beam(fresh),
            sp::SNOWBALL => self.play_ball(fresh),
            sp::MOON => self.play_moon(fresh),
            sp::THIEF => self.play_thief(fresh),
            sp::SEEK if self.level.realm == 1 => self.seek_penguins(fresh),
            sp::SEEK => self.play_seek(fresh),
            sp::SLIDE => self.play_slide(fresh),
            sp::PRINTS => self.play_prints(fresh),
            sp::MAILTRAIN => self.play_mailtrain(fresh),
            sp::WORM => self.play_worm(fresh),
            sp::PARASOL => self.play_parasol(fresh),
            sp::CLAW => self.play_claw(fresh),
            sp::PAINT => self.play_paint(fresh),
            sp::POST => self.play_post(fresh),
            sp::BAKE => self.play_bake(fresh),
            sp::HOME => self.play_home(fresh),
            sp::TOWER => {
                let done = self.play_tower(fresh);
                if done {
                    self.game.flapjacks = crate::play7::TOWER as u32;
                }
                done
            }
            sp::BOARD => self.play_board(fresh),
            sp::ORDER => self.play_order(fresh),
            sp::PATROL => self.play_patrol(fresh),
            sp::DAWN => self.play_beat(fresh, &DAWN8),
            _ => self.play_beat(fresh, &STAGE4),
        }
    }
    pub fn retry4(&mut self) {
        let g = &mut self.game;
        match g.sp {
            // What one was carrying is still there, and there is time again.
            sp::PATROL => g.sp_a = max(g.sp_a, 14.0),
            sp::BEAM => g.sp_b = 0.0,
            _ => {}
        }
    }

    /// Where the pool of light is, and how wide.
    pub fn pool(&self) -> (V3, f32) {
        let way = self.course();
        let (p, _) = along4(way, self.game.sp_a);
        (v3(p.x, self.land.ground(p.x, p.z, 1e9).map_or(self.game.pl.p.y, |g| g.1), p.z), way[0][3] * (1.0 - 0.22 * self.game.sp_a))
    }
    /// A pool of light goes on ahead through the dark. It waits for whoever falls behind, but the dark does not.
    fn play_beam(&mut self, fresh: bool) -> bool {
        let way = self.course();
        let dt = self.game.dt;
        if fresh {
            self.game.sp_b = 0.0;
        }
        let mut long = 0.0;
        for k in 1..way.len() {
            long += v3(way[k][0] - way[k - 1][0], 0.0, way[k][2] - way[k - 1][2]).flat();
        }
        let (mid, r) = self.pool();
        let me = self.game.pl.p;
        let d = (me - mid).flat();
        let within = d < r;
        // Every now and then the light swings away for a breath and comes back.
        let speed = if within { 3.3 + 0.9 * sin(self.game.sp_t * 0.7) } else { 0.0 };
        self.game.sp_a = min(self.game.sp_a + speed * dt / long, 1.0);
        self.game.sp_x[0] = ease(self.game.sp_x[0], if within { 0.0 } else { 1.0 }, 5.0, dt);
        if within {
            self.game.sp_b = max(self.game.sp_b - dt, 0.0);
            self.game.pl.light = min(self.game.pl.light + 9.0 * dt, 100.0);
        } else if self.game.down_t <= 0.0 && self.game.sp_t > 3.0 {
            self.game.sp_b += dt;
            self.game.pl.light -= 13.0 * dt;
            if self.game.sp_b > 1.2 {
                self.game.sp_b = 0.4;
                self.game.rumble = max(self.game.rumble, 0.4);
            }
        }
        // Shades gather where the light has just been.
        let shades = self.game.ents.iter().filter(|e| e.group == crate::scenes::SPARE && e.state != 9).count();
        if shades < 4 && self.game.sp_t > 4.0 && self.game.rng.f() < dt * 0.55 {
            let a = self.game.rng.range(0.0, TAU);
            let q = mid + v3(sin(a), 0.0, cos(a)) * (r + 7.0);
            if self.land.ground(q.x, q.z, 1e9).is_some() {
                self.spare_shade(q.x, q.z, 0.0);
            }
        }
        for i in 0..MAX_ENTS {
            let e = self.game.ents[i];
            if e.kind == kind::SHADE && e.group == crate::scenes::SPARE && e.state != 9 && (e.p - mid).flat() < r - 0.8 {
                // They cannot stand it in there.
                (self.game.ents[i].on, self.game.ents[i].state, self.game.ents[i].t) = (1, 9, 9.0);
                self.burst(e.p + UP, 20, 3.4, 0xfff0a0, 0.22);
                self.sound(snd::POOF);
            }
        }
        let (ahead, _) = along4(way, min(self.game.sp_a + 2.2 / long, 1.0));
        let to = self.on_ground(ahead.x, ahead.z);
        (self.game.hint, self.game.has_hint) = (if within { to } else { mid }, 1);
        self.game.tip = if within && (me - to).flat() < 1.0 { tip::STAY } else { 0 };
        self.game.hud[3] = self.game.sp_a;
        if self.game.sp_a >= 1.0 && within {
            self.melt();
            self.hide(crate::scenes::SPARE);
            return true;
        }
        false
    }

    /// Balls of snow grow as they roll. Each row is where one starts, where it belongs, and there is one
    /// smaller than the other.
    pub fn ball_size(k: usize) -> f32 {
        [1.05, 0.78, 0.55][k.min(2)]
    }
    /// Where the festival lantern is, how large, and how bright.
    pub fn moon_ball(&self) -> (V3, f32, f32) {
        let g = &self.game;
        let r = 0.95 + 0.11 * g.sp_n as i32 as f32;
        let q = self.on_ground(g.sp_x[0], g.sp_x[1]);
        (q + UP * (r * 0.96), r, g.sp_x[6])
    }
    /// The festival lantern of the village, as tall as a robot, rolls from lamp to lamp and lights each one. The shades
    /// want it out, and it bowls them over.
    fn play_moon(&mut self, fresh: bool) -> bool {
        let q = self.course()[0];
        let dt = self.game.dt;
        if fresh {
            self.game.sp_x = [0.0; 24];
            (self.game.sp_x[0], self.game.sp_x[1], self.game.sp_x[6]) = (q[0], q[1], 0.55);
            self.game.sp_k = 0;
            // One of the pools of color goes with it.
            self.game.sp_x[8] = self.game.nwaves.min(5) as i32 as f32;
        }
        let (at, r, light) = self.moon_ball();
        let me = self.game.pl.p;
        let ground = |w: &World, x: f32, z: f32| w.land.ground(x, z, 1e9).map(|g| g.1);
        let (mut x, mut z, mut vx, mut vz) = (self.game.sp_x[0], self.game.sp_x[1], self.game.sp_x[2], self.game.sp_x[3]);
        let here = at.y - r * 0.96;
        // Downhill it goes by itself.
        if let (Some(a), Some(b), Some(c), Some(d)) = (ground(self, x + 0.6, z), ground(self, x - 0.6, z), ground(self, x, z + 0.6), ground(self, x, z - 0.6)) {
            vx -= clamp((a - b) / 1.2, -0.6, 0.6) * 7.0 * dt;
            vz -= clamp((c - d) / 1.2, -0.6, 0.6) * 7.0 * dt;
        }
        // The nearest lamp, and at last the beacon on the square.
        let lit = self.game.sp_n >= 5;
        let mut goal = self.on_ground(0.0, 140.0);
        if !lit {
            let mut best = 1e9;
            for e in &self.game.ents {
                let d = (e.p - at).flat();
                if e.kind == kind::LANTERN && e.group == grp::TOWN && e.on == 0 && d < best {
                    (best, goal) = (d, e.p);
                }
            }
        }
        // Light is drawn to where it is needed, a little.
        let to = v3(goal.x - x, 0.0, goal.z - z);
        let near = to.flat();
        if near < 11.0 && near > 1.0 {
            let pull = to.norm() * (5.5 * (1.0 - near / 14.0) * dt);
            (vx, vz) = (vx + pull.x, vz + pull.z);
        }
        // A push from somebody who runs.
        let d = v3(x - me.x, 0.0, z - me.z);
        let touch = r + 0.5;
        if d.flat() < touch && abs(me.y - here) < 2.0 && self.game.locked == 0 {
            let push = d.norm();
            let push = if push.dot(to.norm()) > 0.2 { (push * 0.62 + to.norm() * 0.38).norm() } else { push };
            let v = self.game.pl.v;
            let run = max(v.x * push.x + v.z * push.z, 0.0);
            let now = vx * push.x + vz * push.z;
            let want = run * 1.35 + 0.8;
            if now < want {
                (vx, vz) = (vx + push.x * (want - now), vz + push.z * (want - now));
                if run > 4.0 && self.game.sp_x[9] <= 0.0 {
                    self.sound(snd::LAND);
                    self.game.sp_x[9] = 0.5;
                }
            }
            let over = touch - d.flat();
            (x, z) = (x + push.x * over, z + push.z * over);
        }
        self.game.sp_x[9] = max(self.game.sp_x[9] - dt, 0.0);
        let slow = exp_neg(0.95 * dt);
        (vx, vz) = (vx * slow, vz * slow);
        let fast = (vx * vx + vz * vz).sqrt();
        if fast > 12.0 {
            (vx, vz) = (vx * 12.0 / fast, vz * 12.0 / fast);
        }
        let (mut nx, mut nz) = (x + vx * dt, z + vz * dt);
        // Off houses and trees it bounces.
        let mut bump = false;
        for s in &self.level.solids[..self.level.ns] {
            let o = v3(nx - s.p.x, 0.0, nz - s.p.z);
            let near = s.r + r * 0.85;
            if s.h > 0.5 && s.kind != 1 && o.flat() < near && abs(s.p.y - here) < 2.5 {
                let n = o.norm();
                (nx, nz) = (s.p.x + n.x * near, s.p.z + n.z * near);
                let into = vx * n.x + vz * n.z;
                if into < 0.0 {
                    (vx, vz) = (vx - n.x * into * 1.6, vz - n.z * into * 1.6);
                    bump |= into < -2.5;
                }
            }
        }
        if bump {
            self.sound(snd::LAND);
            self.burst(at, 8, 3.0, 0xffe0a0, 0.16);
        }
        // It stays in the village.
        let out = v3(nx, 0.0, nz - 138.0);
        let steep = ground(self, nx, nz).map_or(true, |h| h > here + 1.2 || h < here - 2.5);
        if out.flat() > 40.0 || steep {
            let n = if steep { v3(-vx, 0.0, -vz).norm() } else { out.norm() * -1.0 };
            (nx, nz) = (x + n.x * 0.1, z + n.z * 0.1);
            (vx, vz) = (n.x * fast * 0.5, n.z * fast * 0.5);
        }
        let went = v3(nx - x, 0.0, nz - z).flat();
        let g = &mut self.game;
        (g.sp_x[0], g.sp_x[1], g.sp_x[2], g.sp_x[3]) = (nx, nz, vx, vz);
        g.sp_x[4] += went / r;
        if fast > 0.4 {
            g.sp_x[5] = atan2(vx, vz);
        }
        let w = g.sp_x[8] as i32 as usize;
        g.waves[w] = Ball { p: v3(nx, 0.0, nz), r: 7.0 + 7.0 * light };
        g.nwaves = g.nwaves.max(w + 1);
        let ball = self.moon_ball().0;
        // Lamps catch fire from it.
        for i in 0..MAX_ENTS {
            let e = self.game.ents[i];
            if e.kind == kind::LANTERN && e.group == grp::TOWN && e.on == 0 && (e.p - ball).flat() < r + 3.0 {
                self.game.ents[i].on = 1;
                self.game.sp_n += 1;
                self.game.sp_x[6] = min(self.game.sp_x[6] + 0.3, 1.0);
                self.sound(snd::LIGHT);
                self.sound(snd::NOTE + LULLABY[(self.game.sp_n as usize - 1) % 5]);
                self.burst(e.p + UP * 1.6, 34, 5.0, 0xffd070, 0.26);
                self.game.shake = max(self.game.shake, 0.25);
            }
            if e.kind == kind::SHADE && e.state != 9 && (e.p - ball).flat() < r + 0.9 {
                if fast > 1.6 {
                    (self.game.ents[i].on, self.game.ents[i].state, self.game.ents[i].t) = (1, 9, 9.0);
                    self.game.sp_k += 1;
                    self.sound(snd::POOF);
                    self.sound(snd::PULSE);
                    self.burst(e.p + UP, 30, 6.0, 0xc8a0ff, 0.3);
                    self.game.sp_x[6] = min(self.game.sp_x[6] + 0.10, 1.0);
                    (self.game.slow, self.game.slow_t) = (0.35, 0.08);
                    self.game.shake = max(self.game.shake, 0.4);
                    if self.game.sp_k < 4 || self.game.sp_k % 4 == 0 {
                        self.text(ui::TOAST, STRIKE[(self.game.sp_k as usize - 1) % 5]);
                    }
                } else {
                    self.game.sp_x[6] = max(self.game.sp_x[6] - 0.22 * dt, 0.12);
                }
            }
        }
        // More of them come as long as it is dark.
        let left = self.game.ents.iter().filter(|e| e.kind == kind::SHADE && e.state != 9).count();
        self.game.sp_x[7] += dt;
        if self.game.sp_x[7] > 3.4 && left < 5 {
            self.game.sp_x[7] = 0.0;
            for i in 0..MAX_ENTS {
                if self.game.ents[i].kind == kind::SHADE && self.game.ents[i].state == 9 && self.game.ents[i].t < 7.5 {
                    self.game.ents[i] = blank();
                }
            }
            let a = self.game.rng.range(0.0, TAU);
            let (sx, sz) = (clamp(nx + sin(a) * 17.0, -36.0, 36.0), clamp(nz + cos(a) * 17.0, 104.0, 172.0));
            if ground(self, sx, sz).is_some() {
                self.spare_shade(sx, sz, 0.0);
            }
        }
        let to = v3(goal.x - nx, 0.0, goal.z - nz);
        let dir = to.norm();
        let d = v3(nx - me.x, 0.0, nz - me.z);
        let side = v3(dir.z, 0.0, -dir.x);
        let side = side * if side.dot(d) > 0.0 { -1.0 } else { 1.0 };
        let b = self.on_ground(nx, nz);
        let hint = if d.norm().dot(dir) > 0.72 { goal } else if d.dot(dir) > 0.2 { b - dir * (r + 1.2) } else { b + side * (r + 1.5) - dir * 0.6 };
        (self.game.hint, self.game.has_hint) = (hint, 1);
        self.game.hud[7] = self.game.sp_n as i32 as f32;
        self.game.hud[8] = 5.0;
        self.game.hud[3] = self.game.sp_x[6];
        if lit && to.flat() < r + 6.0 {
            self.melt();
            self.game.hud[8] = 0.0;
            self.game.nwaves = self.game.nwaves.min(self.game.sp_x[8] as i32 as usize);
            for e in &mut self.game.ents {
                if e.group == grp::BEACON2 {
                    e.on = 1;
                }
            }
            self.game.beacons |= 2;
            self.sound(snd::LIGHT);
            self.game.flash = 0.9;
            self.game.shake = 1.0;
            for k in 0..5 {
                self.burst(goal + UP * (2.0 + k as f32), 40, 8.0, [0xffd070, 0xff9ab8, 0x9ae0ff, 0xb8ff9a, 0xfff0c0][k], 0.3);
            }
            return true;
        }
        false
    }
    fn play_ball(&mut self, fresh: bool) -> bool {
        let list = self.course();
        let n = self.game.sp_n as usize;
        if n >= list.len() {
            self.game.sp_a += self.game.dt;
            return self.game.sp_a > 1.0;
        }
        let q = list[n];
        if fresh || self.game.sp_x[4] < 0.5 {
            (self.game.sp_x[0], self.game.sp_x[1], self.game.sp_x[2], self.game.sp_x[3]) = (q[0], q[1], 0.0, 0.0);
            self.game.sp_x[4] = 1.0;
        }
        let long = v3(q[2] - q[0], 0.0, q[3] - q[1]).flat();
        let full = World::ball_size(n);
        let r = mix(0.30, full, sat(self.game.sp_x[2] / (long * 0.92)));
        let b = self.on_ground(self.game.sp_x[0], self.game.sp_x[1]);
        let goal = self.on_ground(q[2], q[3]);
        let me = self.game.pl.p;
        let to = v3(goal.x - b.x, 0.0, goal.z - b.z);
        let d = v3(b.x - me.x, 0.0, b.z - me.z);
        let touch = r + 0.42;
        if d.flat() < touch && abs(me.y - b.y) < 1.6 && self.game.locked == 0 {
            let push = d.norm();
            // It leans a little towards where it wants to be.
            let way = if push.dot(to.norm()) > 0.1 { (push * 0.55 + to.norm() * 0.45).norm() } else { push };
            let step = min(touch - d.flat(), 0.16);
            let mut p = b + way * step;
            // It rolls around what stands in its way.
            for s in &self.level.solids[..self.level.ns] {
                let o = v3(p.x - s.p.x, 0.0, p.z - s.p.z);
                let near = s.r + r * 0.8 + 0.25;
                if s.h > 0.4 && o.flat() < near && abs(s.p.y - b.y) < 2.0 {
                    let q = s.p + o.norm() * near;
                    p = v3(q.x, p.y, q.z);
                }
            }
            if let Some((_, h)) = self.land.ground(p.x, p.z, 1e9) {
                if abs(h - b.y) < 0.9 {
                    (self.game.sp_x[0], self.game.sp_x[1]) = (p.x, p.z);
                    self.game.sp_x[2] += step;
                    self.game.sp_x[3] += step / max(r, 0.2);
                    self.game.sp_x[5] = atan2(way.x, way.z);
                    if fract(self.game.sp_x[2] * 0.9) < step * 0.9 {
                        self.sound(snd::STEP_SNOW);
                        self.part(spr::PUFF, b + UP * 0.1, v3(-way.x, 0.7, -way.z), 0.7, 0.28, 0xffffff);
                    }
                }
            }
        }
        // First behind it, then through it.
        let dir = to.norm();
        let behind = d.norm().dot(dir) > 0.80 && d.flat() < r + 2.2;
        let side = v3(dir.z, 0.0, -dir.x);
        let side = side * if side.dot(d) > 0.0 { -1.0 } else { 1.0 };
        let hint = if behind { goal } else if d.dot(dir) > 0.2 { b - dir * (r + 1.0) } else { b + side * (r + 1.3) - dir * 0.6 };
        (self.game.hint, self.game.has_hint) = (hint, 1);
        self.game.hud[3] = sat(1.0 - to.flat() / long);
        self.game.hud[7] = n as i32 as f32;
        self.game.hud[8] = list.len() as i32 as f32;
        if to.flat() < 0.75 {
            self.game.sp_n += 1;
            self.game.sp_x[4] = 0.0;
            self.sound(snd::FOUND);
            self.burst(goal + UP * (0.5 + r), 26, 3.4, 0xffffff, 0.26);
        }
        false
    }

    /// Which station the order `n` asks for.
    pub fn asked(&self, n: u32) -> usize {
        let list = self.course();
        let k = list.len() as u32 - 1;
        // As many orders as stations: each once, in a row. Otherwise in a jumble, but never twice the same.
        if list[0][3] as i32 as u32 == k { 1 + (n % k) as usize } else { 1 + ((n * 2 + n / k + (n * n) % 2) % k) as usize }
    }
    /// Somebody asks for a thing, one runs for it, and the clock runs too. The first row is the counter: its
    /// place, the time for each order, and how many there are.
    fn play_order(&mut self, fresh: bool) -> bool {
        let list = self.course();
        let q = list[0];
        let dt = self.game.dt;
        let all = q[3] as i32 as u32;
        if fresh {
            (self.game.sp_a, self.game.sp_b) = (q[2] * 1.4, 0.0);
        }
        let n = self.game.sp_n;
        let desk = self.on_ground(q[0], q[1]);
        let s = list[self.asked(n)];
        let shelf = self.on_ground(s[0], s[1]);
        let me = self.game.pl.p;
        self.game.sp_a -= dt;
        self.game.sp_x[1] = max(self.game.sp_x[1] - dt * 1.4, 0.0);
        let to = if self.game.sp_b > 0.5 { desk } else { shelf };
        if (me - to).flat() < 1.9 && abs(me.y - to.y) < 2.6 {
            if self.game.sp_b < 0.5 {
                self.game.sp_b = 1.0;
                self.sound(snd::ITEM);
                self.burst(shelf + UP, 12, 2.4, 0xffe9a8, 0.18);
            } else {
                self.game.sp_b = 0.0;
                self.game.sp_n += 1;
                self.game.sp_x[1] = 1.0;
                self.sound(VOICE[n as usize % 8]);
                self.sound(snd::PERFECT);
                self.burst(desk + UP * 1.4, 22, 3.2, 0xffe27a, 0.22);
                let i = n as usize % 6;
                self.game.paint = if self.game.chapter == 38 { self.game.sp_n } else { 0 };
                match self.game.chapter {
                    35 => self.shout([Who::Halbae, Who::Kkong, Who::Two][i % 3], 1, WARM[i], 2.4),
                    38 => self.shout(Who::Letter, 0, PAINTED[i], 2.2),
                    41 => self.shout([Who::One, Who::Two, Who::Three, Who::Four, Who::Five, Who::Six][i], 1, JARS[i], 3.0),
                    _ => self.shout([Who::Songi, Who::Pyogo, Who::Four, Who::Neutari, Who::Mongi, Who::Moram][i], 1, THANKS[i], 2.2),
                }
                // Whoever is quick keeps some of the time.
                self.game.sp_a = q[2] + min(self.game.sp_a, q[2] * 0.35);
            }
        }
        if self.game.sp_a <= 0.0 {
            // Nobody is angry. It only starts to cool.
            self.game.sp_a = q[2] * 1.3;
            self.sound(snd::MISS);
            self.text(ui::TOAST, if self.game.chapter == 41 { "해가 조금 나왔다. 서둘러요!" /*= A sliver of sun is out. Hurry! */ } else { "조금 식었다. 다시!" /*= It got a little cold. Again! */ });
            self.game.sp_b = 0.0;
        }
        self.guide(to);
        self.game.hud[3] = sat(self.game.sp_a / q[2]);
        self.game.hud[7] = self.game.sp_n as i32 as f32;
        self.game.hud[8] = q[3];
        self.game.sp_n >= all
    }

    /// From bell to bell before the last one has died away. Each row is a bell, and how long it takes to get there.
    fn play_patrol(&mut self, fresh: bool) -> bool {
        let list = self.course();
        let dt = self.game.dt;
        let n = (self.game.sp_n as usize).min(list.len() - 1);
        if fresh {
            self.game.sp_a = list[0][2];
            let p = self.on_ground(list[0][0] + 1.5, list[0][1] + 0.6);
            let i = self.thing(kind::NPC, OWN, p);
            (self.game.ents[i].id, self.game.ents[i].state, self.game.ents[i].yaw) = (u32::MAX, list[0][3] as i32 as u32, PI);
        }
        let me = self.game.pl.p;
        let to = self.on_ground(list[n][0], list[n][1]);
        if self.game.locked == 0 {
            self.game.sp_a -= dt;
        }
        self.game.sp_x[0] = max(self.game.sp_x[0] - dt * 0.8, 0.0);
        self.guide(to);
        self.game.hud[3] = sat(self.game.sp_a / list[n][2]);
        self.game.hud[7] = self.game.sp_n as i32 as f32;
        self.game.hud[8] = list.len() as i32 as f32;
        // It ticks when there is little left.
        if self.game.sp_a < 6.0 && fract(self.game.sp_a) > 1.0 - dt {
            self.sound(snd::CLICK);
        }
        if (me - to).flat() < 2.6 && abs(me.y - to.y) < 4.0 {
            self.game.sp_n += 1;
            self.game.sp_x[0] = 1.0;
            self.sound(VOICE[n % 8]);
            self.sound(snd::RING);
            self.burst(to + UP * 2.2, 26, 4.0, KIN_COLOR[0], 0.22);
            (self.game.check, self.game.check_yaw) = (me, self.game.cam_yaw);
            if self.game.sp_n as usize >= list.len() {
                return true;
            }
            let q = list[n + 1];
            self.game.sp_a = min(max(self.game.sp_a, 0.0), 5.0) + q[2];
            // The first one is there already. He always is.
            for i in 0..MAX_ENTS {
                if self.game.ents[i].group == OWN && self.game.ents[i].kind == kind::NPC {
                    let old = self.game.ents[i].p;
                    self.burst(old + UP, 12, 3.0, 0xffffff, 0.2);
                    self.game.ents[i].p = self.on_ground(q[0] + 1.5, q[1] + 0.6);
                }
            }
        }
        if self.game.sp_a <= 0.0 && self.game.down_t <= 0.0 {
            // Each try gives a little more time.
            self.game.sp_x[1] += 1.0;
            self.game.sp_a = list[n][2] * (1.3 + 0.3 * self.game.sp_x[1]);
            let p = self.game.check;
            (self.game.pl.p, self.game.pl.v, self.game.cam_p) = (p + UP * 0.6, ZERO, ZERO);
            self.sound(snd::MISS);
            self.text(ui::TOAST, "종소리가 멎었다. 마지막 종부터 다시!" /*= The bell died away. Again from the last one! */);
        }
        false
    }

    /// Before the sun: how much of it the Night covers.
    pub fn dusk(&mut self) {
        let g = &mut self.game;
        g.moon = if g.moon < g.moon_to { min(g.moon + g.dt * 0.12, g.moon_to) } else { max(g.moon - g.dt * 0.16, g.moon_to) };
    }
}
const _: usize = MAX_ISLES;
