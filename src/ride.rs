//! Rides on the roof of the star train, and the pictures at the end.

use crate::World;
use crate::frame::*;
use crate::game::*;
use crate::math::*;
use crate::play2::{along, tip};
use crate::scenes::SPARE;
use crate::story::*;

/// Where the train flies, by the first number of a ride's list.
pub const WAYS: [&[[f32; 3]]; 5] = [
    &[[-90.0, 10.0, -10.0], [-40.0, 6.0, 16.0], [20.0, 8.0, 24.0], [62.0, 14.0, 60.0], [66.0, 22.0, 110.0], [44.0, 24.0, 172.0], [0.0, 28.0, 214.0], [-50.0, 32.0, 236.0], [-78.0, 36.0, 190.0], [-60.0, 42.0, 120.0], [0.0, 48.0, 60.0], [60.0, 56.0, 0.0], [120.0, 64.0, -50.0]],
    &[[-70.0, 6.0, 0.0], [-20.0, 9.0, 20.0], [32.0, 14.0, 52.0], [46.0, 18.0, 100.0], [52.0, 26.0, 150.0], [44.0, 32.0, 204.0], [0.0, 36.0, 224.0], [-50.0, 34.0, 200.0], [-80.0, 30.0, 150.0], [-60.0, 32.0, 90.0], [0.0, 36.0, 40.0], [60.0, 44.0, 0.0], [120.0, 52.0, -40.0]],
    &[[-60.0, 6.0, -10.0], [-20.0, 9.0, 14.0], [32.0, 11.0, 30.0], [58.0, 14.0, 80.0], [62.0, 18.0, 130.0], [46.0, 22.0, 180.0], [0.0, 24.0, 186.0], [-50.0, 24.0, 180.0], [-70.0, 26.0, 130.0], [-50.0, 32.0, 70.0], [0.0, 38.0, 30.0], [70.0, 46.0, 0.0], [130.0, 54.0, -30.0]],
    &[[-80.0, 8.0, -20.0], [-40.0, 8.0, 2.0], [20.0, 10.0, 4.0], [70.0, 18.0, 46.0], [78.0, 26.0, 110.0], [68.0, 32.0, 170.0], [44.0, 38.0, 222.0], [0.0, 46.0, 236.0], [-52.0, 50.0, 220.0], [-78.0, 54.0, 150.0], [-60.0, 60.0, 80.0], [0.0, 68.0, 30.0], [60.0, 78.0, 0.0]],
    &[[190.0, 60.0, -90.0], [150.0, 50.0, -50.0], [96.0, 40.0, 0.0], [58.0, 34.0, 50.0], [66.0, 34.0, 100.0], [104.0, 40.0, 140.0], [100.0, 46.0, 196.0], [60.0, 52.0, 236.0], [30.0, 62.0, 262.0], [10.0, 72.0, 286.0], [-20.0, 78.0, 310.0]],
];
/// How fast things come along the roof.
pub const PACE: f32 = 13.0;

impl World {
    /// The place and heading of the car whose middle is `back` meters behind the engine's.
    pub fn car(&self, back: f32) -> (V3, f32, f32) {
        let list = self.course();
        let way = WAYS[list[0][0] as i32 as usize % 5];
        let long = list[0][1];
        let mut len = 0.0;
        for k in 2..way.len() - 1 {
            let (a, b) = (way[k - 1], way[k]);
            len += (v3(a[0], a[1], a[2]) - v3(b[0], b[1], b[2])).len();
        }
        let t = self.game.sp_t / long + (16.0 - back) / len;
        let (p, q) = (along(way, t - 1.6 / len), along(way, t + 1.6 / len));
        let d = q - p;
        ((p + q) * 0.5, atan2(d.x, d.z), atan2(-d.y, d.flat()))
    }

    pub fn play_dash(&mut self, fresh: bool) -> bool {
        let list = self.course();
        let long = list[0][1];
        let dt = self.game.dt;
        if fresh {
            self.game.train = 3;
            (self.game.fade_to, self.game.fade_speed) = (0.0, 1.2);
        }
        let t = self.game.sp_t;
        let (at, yaw, _) = self.car(8.0);
        let g = &mut self.game;
        let steer = if g.down_t > 0.0 { 0.0 } else { g.mx };
        g.sp_a = clamp(g.sp_a + steer * 4.6 * dt, -1.1, 1.1);
        // `sp_b` is the height of a leap, and `sp_x[23]` its speed.
        let mut sound = 0;
        if g.sp_b <= 0.0 && g.down & btn::JUMP != 0 && g.down_t <= 0.0 {
            g.sp_x[23] = 7.8;
            g.sp_b = 0.01;
            sound = snd::JUMP;
        }
        if g.sp_b > 0.0 {
            g.sp_x[23] -= 19.0 * dt;
            g.sp_b += g.sp_x[23] * dt;
            if g.sp_b <= 0.0 {
                g.sp_b = 0.0;
                g.pl.squash_v = -5.0;
                sound = snd::LAND;
            }
        }
        g.duck = ease(g.duck, if g.held & btn::DIM != 0 && g.sp_b <= 0.0 { 1.0 } else { 0.0 }, 14.0, dt);
        let m = M34::yaw(yaw, at);
        g.pl.p = m.point(v3(g.sp_a, 3.42 + g.sp_b, 0.0));
        g.pl.v = ZERO;
        (g.pl.grounded, g.pl.gliding) = ((g.sp_b <= 0.0) as u32, 0);
        g.pl.air_time = if g.sp_b > 0.0 { 1.0 } else { 0.0 };
        g.pl.yaw = yaw + steer * 0.35;
        g.pl.stride += dt * 9.0;
        g.pl.squash += (mix(1.0, 0.62, g.duck) - g.pl.squash) * min(dt * 16.0, 1.0);
        g.pl.squash_v += (1.0 - g.pl.squash) * 60.0 * dt - g.pl.squash_v * 9.0 * dt;
        g.ttori_p = m.point(v3(-g.sp_a * 0.6 + 0.2, 3.42, -1.9));
        g.ttori_yaw = yaw;
        let back = m.point(v3(g.sp_a * 0.5, 6.0, -6.4));
        g.cam_p = if g.cine != 0 || (g.cam_p - back).len() > 40.0 { back } else { ease3(g.cam_p, back, 9.0, dt) };
        g.cam_at = m.point(v3(g.sp_a * 0.7, 4.3, 6.0));
        (g.cam_yaw, g.cine, g.cam_pitch) = (yaw, 0, -0.17);
        g.bars = ease(g.bars, 0.0, 4.0, dt);
        g.tip = 0;
        let light = g.pl.light;
        let mut hits = 0;
        let mut seeds = 0;
        let mut want = 0.0;
        let mut soon = 1e9;
        for (n, q) in list.iter().enumerate().skip(1) {
            let ahead = (q[0] - t) * PACE;
            if ahead < -3.0 || ahead > 60.0 {
                continue;
            }
            let kind = q[1] as i32;
            if ahead > 0.0 && ahead < soon && (kind == 0 || kind == 3) {
                (soon, want) = (ahead, q[2]);
            }
            if kind == 1 && ahead > 0.6 && ahead < 3.2 {
                g.tip |= tip::JUMP;
            }
            if kind == 2 && ahead > -0.6 && ahead < 6.0 {
                g.tip |= tip::DIM;
            }
            let met = n / 24 == 0 && g.sp_x[n % 23] > 0.0;
            if met || g.down_t > 0.0 || ahead > 0.5 || ahead < -0.6 {
                continue;
            }
            let hit = match kind {
                0 => abs(g.sp_a - q[2]) > 0.72,
                1 => g.sp_b < 0.75,
                2 => g.duck < 0.55,
                _ => false,
            };
            if kind == 3 {
                if abs(g.sp_a - q[2]) < 0.6 {
                    g.sp_x[n % 23] = 1.0;
                    seeds += 1;
                }
            } else if hit && g.pl.hurt <= 0.0 {
                g.sp_x[n % 23] = 1.0;
                hits += 1;
            }
        }
        if soon < 40.0 && abs(want - g.sp_a) > 0.12 {
            g.tip |= if want > g.sp_a { tip::RIGHT } else { tip::LEFT };
        }
        g.has_hint = 0;
        g.hud[3] = sat(t / long);
        g.pl.light = min(light + seeds as i32 as f32 * 10.0, 100.0);
        g.seeds += seeds;
        // Forgets what was met long ago, so that the marks can be used again.
        for n in 1..list.len() {
            if (list[n][0] - t) * PACE < -4.0 && (n + 23 >= list.len() || (list[n + 23][0] - t) * PACE > 2.0) {
                g.sp_x[n % 23] = 0.0;
            }
        }
        let clatter = self.level.realm == 8 && fract(t * 2.0) < dt * 2.0;
        if clatter {
            sound = if sound == 0 { snd::WHEELS } else { sound };
        }
        if hits > 0 {
            g.pl.hurt = 1.1;
            g.pl.light -= 24.0;
            g.shake = 0.8;
            self.sound(snd::HURT);
        }
        if seeds > 0 {
            self.sound(snd::SEED);
        }
        if sound != 0 {
            self.sound(sound);
        }
        if t > long - 1.4 && self.game.fade_to < 1.0 {
            (self.game.fade_to, self.game.fade_speed, self.game.fade_white) = (1.0, 0.9, 0);
        }
        if t >= long {
            self.game.train = 0;
            return true;
        }
        false
    }

    /// The second light, seen from afar: lines of light from every world.
    pub fn play_link(&mut self, fresh: bool) -> bool {
        let g = &mut self.game;
        if fresh {
            g.music = 13;
        }
        let t = g.sp_t;
        let far = self.course()[0];
        let p = v3(far[0], far[1], far[2]);
        let a = t * 0.12 + far[3];
        let g = &mut self.game;
        (g.cine, g.cine_len, g.cine_t) = (1, 0.0, 0.0);
        g.cine_to = [p + v3(sin(a) * 30.0, 3.0 + t * 0.7, cos(a) * 30.0), p + UP * (1.0 + t * 0.2)];
        g.cine_from = g.cine_to;
        if self.at_times(1.0) || self.at_times(3.4) || self.at_times(5.8) || self.at_times(8.2) {
            self.sound(snd::TWINKLE);
        }
        if self.at_times(10.0) {
            self.sound(snd::FANFARE);
            self.game.flash = 1.0;
        }
        self.game.sp_t > 14.0
    }

    pub fn play_roll(&mut self, fresh: bool) -> bool {
        const VIEWS: [([f32; 3], [f32; 3]); 8] = [
            ([-34.0, 20.0, -40.0], [0.0, 10.0, 30.0]),
            ([-30.0, 14.0, 104.0], [0.0, 4.0, 140.0]),
            ([40.0, 22.0, 100.0], [10.0, 6.0, 150.0]),
            ([110.0, 20.0, 120.0], [160.0, 0.0, 168.0]),
            ([-190.0, 66.0, 236.0], [-130.0, 40.0, 190.0]),
            ([-60.0, 70.0, 250.0], [0.0, 50.0, 300.0]),
            ([50.0, 84.0, 250.0], [0.0, 60.0, 300.0]),
            ([90.0, 110.0, 160.0], [0.0, 50.0, 300.0]),
        ];
        const EACH: f32 = 6.4;
        let t = self.game.sp_t;
        let i = (t / EACH) as i32 as usize;
        if fresh || (t / EACH) as i32 != ((t - self.game.dt) / EACH) as i32 {
            if i + 1 < VIEWS.len() {
                let ((p, q), (p2, q2)) = (VIEWS[i], VIEWS[i + 1]);
                let a = |v: [f32; 3]| v3(v[0], v[1], v[2]);
                self.view(mix3(a(p), a(p2), 0.3), mix3(a(q), a(q2), 0.2), EACH + 1.0);
                self.game.cine_from = [a(p), a(q)];
            }
            self.game.whale = 1;
            self.game.music = 14;
        }
        self.game.hud[25] = 1.0 + t;
        let g = &mut self.game;
        let a = t * 0.11;
        g.whale_p = v3(sin(a) * 90.0, 46.0 + 5.0 * sin(t * 0.3), 170.0 + cos(a) * 90.0);
        g.whale_yaw = a + PI * 0.5;
        if self.at_times(42.0) {
            (self.game.fade_to, self.game.fade_speed, self.game.fade_white) = (1.0, 0.5, 0);
        }
        if t > 45.0 {
            self.game.hud[25] = 0.0;
            self.game.whale = 0;
            self.game.cine = 0;
            self.hide(SPARE);
            return true;
        }
        false
    }
}
