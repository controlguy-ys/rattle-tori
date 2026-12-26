//! The second part's own games: penguins that follow in a line, a slide before an avalanche, footprints that somebody
//! unseen leaves, and letters thrown from the roof of a train.

use crate::World;
use crate::frame::spr;
use crate::game::*;
use crate::math::*;
use crate::play2::tip;
use crate::story::Who;
use crate::story::*;

/// How long a way is.
pub fn length(way: &[[f32; 4]]) -> f32 {
    let mut long = 0.0;
    for k in 1..way.len() {
        long += v3(way[k][0] - way[k - 1][0], 0.0, way[k][1] - way[k - 1][1]).len();
    }
    long
}
/// The place this far along a way, and the way it leads from there.
pub fn along(way: &[[f32; 4]], far: f32) -> (V3, V3) {
    let mut left = max(far, 0.0);
    let n = way.len();
    for k in 1..n {
        let (a, b) = (v3(way[k - 1][0], 0.0, way[k - 1][1]), v3(way[k][0], 0.0, way[k][1]));
        let long = (b - a).len();
        if left <= long || k == n - 1 {
            // It turns gradually from one leg to the next.
            let t = sat(left / max(long, 0.01));
            let here = (b - a).norm();
            let near = |i: usize, j: usize| v3(way[j][0] - way[i][0], 0.0, way[j][1] - way[i][1]).norm();
            let before = if k > 1 { near(k - 2, k - 1) } else { here };
            let after = if k + 1 < n { near(k, k + 1) } else { here };
            let d = if t < 0.5 { mix3((before + here) * 0.5, here, t * 2.0) } else { mix3(here, (here + after) * 0.5, t * 2.0 - 1.0) };
            return (mix3(a, b, t), d.norm());
        }
        left -= long;
    }
    (v3(way[0][0], 0.0, way[0][1]), v3(0.0, 0.0, 1.0))
}
/// The pieces of coal on the slide: how far along, and how far to the side.
pub const COALS: usize = 14;
pub fn coal_at(way: &[[f32; 4]], k: usize) -> V3 {
    let far = 10.0 + (length(way) - 16.0) * k as f32 / (COALS as f32 - 1.0);
    let (p, d) = along(way, far);
    p + v3(d.z, 0.0, -d.x) * (1.7 * sin(k as f32 * 1.9))
}
const LAND: V3 = V3 { x: -46.0, y: 3.4, z: 145.0 };

impl World {
    /// Those who have been found walk behind the robot, each in the steps of the one before.
    pub fn trail(&mut self) {
        let g = &mut self.game;
        if g.crew == 0 {
            return;
        }
        let p = g.pl.p;
        if (g.steps[0] - p).len() > 14.0 {
            g.steps = [p; 40];
        }
        if (g.steps[0] - p).flat() > 0.42 || abs(g.steps[0].y - p.y) > 0.5 {
            for k in (1..40).rev() {
                g.steps[k] = g.steps[k - 1];
            }
            g.steps[0] = p;
        }
    }
    /// Hide and seek with the penguin's four siblings.
    pub fn seek_penguins(&mut self, fresh: bool) -> bool {
        let list = self.course();
        let n = self.game.sp_n as usize;
        let dt = self.game.dt;
        if fresh {
            self.game.sp_x = [0.0; 24];
            self.game.crew = 0;
        }
        let q = list[n.min(list.len() - 1)];
        let at = self.on_ground(q[0], q[1]);
        let far = (at - self.game.pl.p).flat();
        let g = &mut self.game;
        (g.hud[7], g.hud[8]) = (n as i32 as f32, list.len() as i32 as f32);
        g.sp_x[0] += dt;
        if far < 15.0 {
            g.sp_x[1] += dt;
        }
        let a = n as f32 * 1.9 + 0.4;
        let to = if g.sp_x[1] > 4.0 || far < 5.5 { at } else { at + v3(sin(a) * 4.5, 0.0, cos(a) * 4.5) };
        (g.hint, g.has_hint) = (to, 1);
        if g.sp_x[0] - g.sp_x[2] > 2.6 && far < 26.0 {
            g.sp_x[2] = g.sp_x[0];
            self.sound(snd::GIGGLE);
            self.burst(at + UP * 1.2, 4, 1.4, 0xffffff, 0.16);
        }
        if far < 2.3 {
            const SAYS: [&str; 4] = ["찾았다! 드디어! 나 여기서 책 한 권 다 읽었어!" /*= You found me! Finally! I read a whole book in here! */, "에이, 눈사람인 척했는데. 코가 짧아서 그런가?" /*= Aw, I was being a snowman. Is my nose too short? */, "형은 맨날 까먹어. 그래도 꼭 찾으러 와. 그래서 안 무서워." /*= He always forgets. But he always comes. So I'm not scared. */, "쿨… 어? 이겼어? 내가 이겼어?" /*= Zzz... huh? Did I win? Did I win? */];
            self.sound(snd::FOUND);
            self.burst(at + UP * 0.8, 30, 4.0, 0xbfeaff, 0.24);
            self.shout(Who::Nobody, 0, SAYS[n % 4], 3.4);
            self.game.sp_n += 1;
            self.game.crew += 1;
            if self.game.crew == 1 {
                self.game.steps = [at; 40];
            }
            (self.game.sp_x[1], self.game.sp_x[2]) = (0.0, self.game.sp_x[0]);
            if self.game.sp_n as usize >= list.len() {
                self.game.hud[8] = 0.0;
                self.sound(snd::FANFARE);
                return true;
            }
        }
        false
    }

    /// Down the ridge with the snow behind. It never swallows anybody: whoever is slow is tossed ahead.
    pub fn play_slide(&mut self, fresh: bool) -> bool {
        let way = self.course();
        let long = length(way);
        let dt = self.game.dt;
        if fresh {
            self.game.sp_x = [0.0; 24];
            self.game.sp_x[0] = -16.0;
            self.game.sp_k = 0;
            self.game.swim = 2;
            self.game.shake = 1.0;
        }
        let me = self.game.pl.p;
        (self.game.hud[7], self.game.hud[8]) = (self.game.sp_n as i32 as f32, COALS as f32);
        // The snow.
        let far = self.game.sp_x[1];
        // It keeps close, so that one feels it on one's back, and gains on whoever is slow.
        let gap = far - self.game.sp_x[0];
        let speed = if self.game.sp_x[5] > 0.0 { 13.0 } else if gap > 12.0 { 19.0 } else if gap > 6.5 { 13.6 } else { 12.2 };
        let wave = min(self.game.sp_x[0] + speed * dt, long + 30.0);
        self.game.sp_x[0] = wave;
        self.game.shake = max(self.game.shake, clamp(0.42 - 0.02 * (far - wave), 0.10, 0.42));
        if fract(self.game.time * 1.7) < dt * 1.7 {
            self.sound(snd::RUMBLE);
        }
        if self.game.sp_x[5] > 0.0 {
            // Off the ledge, over the clouds, down to the lake.
            (self.game.hint, self.game.has_hint) = (LAND, 1);
            self.game.sp_x[5] += dt;
            if self.game.sp_x[5] < 0.9 {
                self.game.pl.v.x = 17.0;
            }
            if self.game.pl.grounded != 0 && self.game.pl.p.x > -58.0 {
                self.game.hud[8] = 0.0;
                self.sound(snd::LAND);
                self.burst(self.game.pl.p, 40, 5.0, 0xffffff, 0.34);
                return true;
            }
            return false;
        }
        // How far one has come: the nearest place on the way, not far from the last.
        let mut best = (1e9f32, far);
        for k in 0..28 {
            let s = far - 3.0 + 0.5 * k as f32;
            let d = (along(way, s).0 - me).flat();
            if d < best.0 && s >= 0.0 {
                best = (d, s);
            }
        }
        self.game.sp_x[1] = max(far, best.1);
        let far = self.game.sp_x[1];
        let (mid, d) = along(way, far + 1.5);
        let side = v3(d.z, 0.0, -d.x);
        let off = (me - mid).dot(side);
        if self.game.locked == 0 {
            // The slope pulls; one only leans to the left and to the right.
            let g = &mut self.game;
            let (f, r) = (v3(sin(g.cam_yaw), 0.0, cos(g.cam_yaw)), v3(cos(g.cam_yaw), 0.0, -sin(g.cam_yaw)));
            let lean = clamp((f * g.mz + r * g.mx).dot(side), -1.0, 1.0);
            g.sp_x[3] = max(g.sp_x[3] - dt, 0.0);
            let fast = if g.sp_x[3] > 0.0 { 18.0 } else { 12.6 };
            let back = if abs(off) > 3.2 { -off * 1.4 } else { -off * 0.12 };
            let to = d * fast + side * (lean * 7.0 + back);
            (g.pl.v.x, g.pl.v.z) = (ease(g.pl.v.x, to.x, 4.5, dt), ease(g.pl.v.z, to.z, 4.5, dt));
            g.pl.yaw += turn(g.pl.yaw, atan2(g.pl.v.x, g.pl.v.z)) * (1.0 - exp_neg(9.0 * dt));
            // The camera flies ahead and looks back: at a face, and at what comes behind it.
            g.sp_x[7] += turn(g.sp_x[7], atan2(d.x, d.z)) * (1.0 - exp_neg(4.0 * dt));
            if fresh {
                g.sp_x[7] = atan2(d.x, d.z);
            }
            let to = v3(sin(g.sp_x[7]), 0.0, cos(g.sp_x[7]));
            g.cam_yaw = g.sp_x[7] + PI;
            let c = g.pl.p;
            let (eye, at) = (c + to * 5.6 + UP * 2.7, c - to * 2.0 + UP * 1.35);
            (g.cine, g.cine_t, g.cine_len, g.cine_from, g.cine_to) = (1, 1.0, 0.0, [eye, at], [eye, at]);
        }
        let ahead = along(way, far + 6.0).0;
        (self.game.hint, self.game.has_hint) = (self.on_ground(ahead.x, ahead.z), 1);
        for _ in 0..2 {
            let a = self.game.rng.range(-0.8, 0.8);
            self.part(spr::PUFF, me - d * 0.6 + side * a + UP * 0.15, UP * 1.2 - d * 2.0, 0.6, 0.5, 0xffffff);
        }
        for k in 0..COALS {
            let p = coal_at(way, k);
            if self.game.sp_k >> k & 1 == 0 && (p - me).flat() < 1.9 {
                self.game.sp_k |= 1 << k;
                self.game.sp_n += 1;
                self.sound(snd::SEED);
                self.sound(snd::NOTE + (self.game.sp_n - 1) % 5);
                self.burst(self.on_ground(p.x, p.z) + UP * 0.6, 12, 3.0, 0xffc060, 0.2);
            }
        }
        if wave > far - 2.2 {
            self.game.sp_x[0] = far - 13.0;
            self.game.sp_x[3] = 0.7;
            self.sound(snd::POOF);
            self.burst(me, 40, 7.0, 0xffffff, 0.4);
            self.game.shake = 0.8;
            self.game.pl.v.y = max(self.game.pl.v.y, 5.0);
            self.game.pl.grounded = 0;
            self.shout(Who::Mongi, 0, "으아앗, 차가워! 밀지 마!" /*= Waaah, that's cold! No pushing! */, 2.0);
        }
        if far > long - 2.5 {
            self.game.sp_x[5] = 0.01;
            (self.game.cine, self.game.cam_yaw, self.game.cam_p) = (0, 1.5708, ZERO);
            self.game.swim = 0;
            (self.game.pl.v, self.game.pl.grounded) = (v3(17.0, 12.5, 0.0), 0);
            self.game.pl.safe = self.on_ground(way[way.len() - 1][0] - 2.0, way[way.len() - 1][1]);
            (self.game.slow, self.game.slow_t) = (0.35, 0.35);
            self.sound(snd::SPRING);
            self.shout(Who::Mongi, 0, "날아라아아아———!" /*= Flyyyyyyy! */, 2.6);
        }
        false
    }

    /// Somebody whom one cannot see, or only an echo, runs ahead and waits where one falls behind.
    pub fn play_prints(&mut self, fresh: bool) -> bool {
        let way = self.course();
        let long = length(way);
        let dt = self.game.dt;
        let echo = self.level.realm == 5;
        let thief = self.level.realm == 9;
        if fresh {
            self.game.sp_x = [0.0; 24];
            self.game.sp_x[0] = 3.0;
        }
        if thief {
            // These shine only while one's own light is low, and a little longer.
            self.game.sp_x[2] = if self.game.pl.dim > 0.45 { 3.4 } else { max(self.game.sp_x[2] - dt, 0.0) };
            self.game.tip = if self.game.sp_x[2] < 0.5 { tip::DIM } else { 0 };
        }
        let me = self.game.pl.p;
        let far = self.game.sp_x[0];
        let (p, d) = along(way, far);
        let at = self.on_ground(p.x, p.z);
        let gap = (at - me).flat();
        // Close behind it is quick, further away it slows down, and it waits for whoever is lost.
        let fast = if gap < 6.5 { 8.4 } else if gap < 9.0 { 6.8 } else if gap < 13.0 { 4.0 } else { 0.0 };
        // The tracks wait for a light that is low, and for whoever is still speaking.
        let k = self.game.sp_n as usize;
        let talks = k < 4 && far > long * [0.06, 0.32, 0.58, 0.84][k] && self.game.texts[ui::LINE].len != 0;
        let fast = if thief && (self.game.sp_x[2] <= 0.0 || talks) { 0.0 } else { fast };
        let now = min(far + fast * dt, long);
        self.game.sp_x[0] = now;
        // A step every eighty centimeters.
        if (now / 0.8) as i32 != (far / 0.8) as i32 || fast == 0.0 && fract(self.game.time * 1.6) < dt * 1.6 {
            if thief && self.game.sp_x[2] > 0.0 {
                self.sound(snd::TWINKLE);
                self.burst(at + UP * 0.1, 6, 1.8, 0xb8a8ff, 0.18);
            } else if !thief {
                self.sound(if echo { snd::STEP_WATER } else { snd::SPLASH });
                self.burst(at + UP * 0.1, if echo { 6 } else { 12 }, if echo { 1.8 } else { 2.6 }, if echo { 0xffe27a } else { 0xd8f4ff }, 0.17);
            }
        }
        (self.game.hint, self.game.has_hint) = (at, 1);
        self.game.hud[3] = now / long;
        const FOOT: [(Who, u32, &str); 4] = [
            (Who::Mongi, 0, "젖은 발자국이 저절로 찍혀! 여기 사막이잖아!" /*= Wet footprints, all by themselves! In a desert! */),
            (Who::Tori, 0, "장화 자국이에요. 제 발보다 조금 작아요." /*= They're from rain boots. A little smaller than my feet. */),
            (Who::Mongi, 0, "깡충깡충 뛰어가. 우리가 따라오는 게 좋은가 봐." /*= It's skipping. I think it likes that we're following. */),
            (Who::Tori, 4, "……이상해요. 이 걸음걸이, 알 것 같아요." /*= ...It's strange. I think I know this walk. */),
        ];
        const ECHO: [(Who, u32, &str); 4] = [
            (Who::Nobody, 0, "깡통 로봇: 어? 우비 꼬마네 형! 걔가 매일 물어봤어. '토리 봤어요?' 삼 년을 하루도 안 빼고." /*= Tin Robot: Hey, you're the raincoat kid's brother! That kid asked every day. "Have you seen Tori?" Three years, without missing one. */),
            (Who::Nobody, 0, "안테나 로봇: 토리가 하던 거니까 제가 할게요, 하면서 우리 집 배달을 해 줬지." /*= Antenna Robot: "Tori used to do this, so I will," the kid said, and brought us our mail. */),
            (Who::Nobody, 0, "주전자 로봇: 어제 전파탑 쪽으로 가더니, 그 뒤로 라디오가 온통 지직거려." /*= Kettle Robot: Went toward the radio tower yesterday. Ever since, the radio does nothing but crackle. */),
            (Who::Tori, 4, "또리가 다니던 길이에요. 비가…… 기억하고 있었어요." /*= This is the way Dori always ran. The rain... remembered it. */),
        ];
        const CLUE: [(Who, u32, &str); 4] = [
            (Who::Ttori, 3, "발자국이 셋이에요. 하나는 폴짝폴짝, 하나는 뒷걸음질, 하나는…… 안 찍혔네요?" /*= Three sets of tracks. One hops, one walks backwards, and one... leaves none at all? */),
            (Who::Mongi, 0, "별 부스러기다! 베개에서 샜나 봐. 먹어도 돼?" /*= Star crumbs! They must have leaked out of the pillow. Can I eat them? */),
            (Who::Tori, 0, "쪽지예요. '밤새 놀기 만세! 말똥이, 초롱이, 또랑이.' ……이름을 다 적었네요." /*= A note. "Hooray for staying up! Blink, Wink and Peep." ...They signed it. */),
            (Who::Ttori, 3, "증거가 너무 많아요. 이 도둑들, 아마추어예요." /*= Too much evidence. These thieves are amateurs. */),
        ];
        let k = self.game.sp_n as usize;
        if k < 4 && now > long * [0.06, 0.32, 0.58, 0.84][k] && self.game.texts[ui::LINE].len == 0 {
            let (who, look, s) = if echo { ECHO[k] } else if thief { CLUE[k] } else { FOOT[k] };
            self.shout(who, look, s, if echo || thief { 4.6 } else { 3.6 });
            self.game.sp_n += 1;
        }
        if echo {
            // What the rain has kept of the little one.
            let g = &mut self.game;
            (g.ttori, g.ttori_look, g.ttori_p) = (2, 1, at + UP * (0.10 * abs(sin(g.time * 9.0))));
            g.ttori_yaw += turn(g.ttori_yaw, if fast > 0.0 { atan2(d.x, d.z) } else { atan2(me.x - at.x, me.z - at.z) }) * (1.0 - exp_neg(9.0 * dt));
            g.pose2.run = if fast > 0.0 { 1.1 } else { 0.0 };
            g.pose2.phase += fast * dt * 1.9;
        }
        if now >= long && gap < 5.0 {
            if echo {
                self.game.ttori = 0;
                self.sound(snd::VANISH);
                self.burst(at + UP * 0.8, 40, 3.6, 0xffe27a, 0.24);
            }
            if thief {
                self.game.tip = 0;
            }
            self.game.hud[3] = 0.0;
            return true;
        }
        false
    }

    /// The first round of the star train's own mail: whoever is below gets a letter from the roof.
    pub fn play_mailtrain(&mut self, fresh: bool) -> bool {
        const R: f32 = 26.0;
        const HIGH: f32 = 21.0;
        const ROOF: f32 = 3.72;
        let list = self.course();
        let n = list.len();
        let dt = self.game.dt;
        if fresh {
            self.game.sp_x = [0.0; 24];
            self.game.sp_x[0] = -0.9;
            self.game.sp_k = 0;
        }
        let c = v3(0.0, 0.0, 141.0);
        let a = self.game.sp_x[0] + 6.4 / R * dt;
        self.game.sp_x[0] = a;
        let done = self.game.sp_n as usize >= n;
        if done {
            self.game.sp_x[1] += dt;
        }
        let at = |a: f32| c + v3(sin(a) * R, HIGH, cos(a) * R);
        let d = v3(cos(a), 0.0, -sin(a));
        let g = &mut self.game;
        (g.train, g.train_v, g.train_p, g.train_yaw) = (1, 6.4, at(a), atan2(d.x, d.z));
        let on = g.train_p - d * 7.7 + UP * ROOF;
        let out = v3(sin(a), 0.0, cos(a));
        (g.pl.p, g.pl.v, g.pl.grounded, g.pl.gliding, g.pl.safe) = (on + out * 0.55, ZERO, 1, 0, on);
        g.pl.yaw = g.train_yaw - 0.7;
        (g.ttori, g.ttori_p, g.ttori_yaw, g.ttori_look) = (2, on - out * 0.55 - d * 0.5, g.train_yaw - 0.5, if g.sp_x[4] > 0.0 { 5 } else { 1 });
        g.sp_x[4] = max(g.sp_x[4] - dt, 0.0);
        // From behind and above, so that one sees what comes.
        let eye = on - d * 7.4 + out * 2.0 + UP * 4.6;
        let look = on + d * 5.0 - out * 1.2 - UP * 3.6;
        (g.cine, g.cine_t, g.cine_len, g.cine_from, g.cine_to) = (1, 1.0, 0.0, [eye, look], [eye, look]);
        (g.hud[7], g.hud[8]) = (g.sp_n as i32 as f32, n as i32 as f32);
        // Which of them is right below.
        let mut near = (1e9f32, n);
        for (k, q) in list.iter().enumerate() {
            let o = v3(q[0] - on.x, 0.0, q[1] - on.z);
            // Four more turn up on the second round.
            if g.sp_k >> k & 1 == 0 && (k < 8 || g.sp_n >= 8) && o.flat() < near.0 {
                near = (o.flat(), k);
            }
        }
        g.tip = if near.0 < 2.4 && !done { tip::JUMP } else { 0 };
        if g.down & (btn::JUMP | btn::USE) != 0 && g.sp_x[5] <= 0.0 && !done {
            g.sp_x[5] = 0.5;
            // The last four throws, for the picture: where from, where to, when.
            let j = 8 + g.sp_x[6] as i32 as usize % 4 * 4;
            g.sp_x[6] += 1.0;
            let hit = near.0 < 4.6;
            let to = if hit { v3(list[near.1][0], 0.0, list[near.1][1]) } else { on + d * 2.0 };
            (g.sp_x[j], g.sp_x[j + 1], g.sp_x[j + 2], g.sp_x[j + 3]) = (to.x, a, to.z, g.time);
            self.sound(snd::GLIDE);
            if hit {
                const CHEER: [&str; 12] = [
                    "송이: '꽁이가 송이에게. 배로 미끄럼 타는 법, 그림 설명.' 이게 뭐야, 귀여워!" /*= Button: "To Button, from Pip. How to slide on your belly, with pictures." What is this? So cute! */,
                    "느타리: 사박이 보낸 책이야. 《안 무서운 밤》. ……고마워." /*= Oyster: A book from Sabak. "Nights That Aren't Scary." ...Thank you. */,
                    "표고: 잭 영감이 나보고 후계자 하래! 나 버섯인데!" /*= Truffle: Old Jack wants me to be his heir! But I'm a mushroom! */,
                    "촌장 모람: 편지로 장기를 두자고? 한 판에 오 년은 걸리겠구먼, 허허." /*= Elder Moram: Chess by mail? One game will take five years. Ho ho! */,
                    "깜이: 깜이한테도 왔어! '깜깜해도 괜찮아'래! 우와!" /*= Kkami: Kkami got one, too! "It's okay to be dark," it says! Wow! */,
                    "빨간 모자 아주머니: 어머나, 명중이야! 빨래 바구니에 쏙!" /*= Red-Cap Lady: My, a perfect hit! Right into the laundry basket! */,
                    "금빛 모자 할머니: 비 내리는 도시에서 왔네. 손주가 생긴 것 같구나." /*= Gold-Cap Granny: From the city in the rain. It's like having a grandchild. */,
                    "초록 모자 아이: 나도 크면 별열차 배달부 할래!" /*= Green-Cap Kid: When I grow up, I'll be a Star Train mail carrier! */,
                    "모람 할아버지: 허허, 안경 새로 맞췄더니 또리 글씨가 다 보이는구먼. ……커서 그런가." /*= Grandpa Moram: Ho ho, with my new glasses I can read every word Dori wrote. ...Or maybe it's just big. */,
                    "까미: 히히! (편지를 머리에 쓰고 뛰어다닌다)" /*= Kkami: Hee hee! (puts the letter on like a hat and runs around) */,
                    "펭귄 막내: 형이 놀러 오래! 근데 숨바꼭질은 또 형이 술래래!" /*= Littlest Penguin: My brother says come visit! And he says he's it again! */,
                    "하나: 나한테도 왔네? '할머니, 저녁은 여덟 시요. 배달 끝나고 갈게요.'" /*= Hana: One for me, too? "Granny, dinner at eight. We'll come home when the mail is done." */,
                ];
                self.game.sp_k |= 1 << near.1;
                self.game.sp_n += 1;
                self.game.sp_x[4] = 1.6;
                self.sound(if near.0 < 1.6 { snd::PERFECT } else { snd::GOOD });
                self.sound(snd::NOTE + (self.game.sp_n - 1) % 5);
                self.shout(Who::Nobody, 0, CHEER[near.1 % CHEER.len()], 3.4);
                let p = self.on_ground(to.x, to.z);
                self.burst(p + UP * 1.6, 40, 6.0, [0xffb0c8, 0xffe08a, 0xa0e8ff, 0xc8ffa0][near.1 % 4], 0.28);
            } else {
                self.shout(Who::Ttori, 1, "에이, 너무 일렀나? 한 바퀴 돌고 다시!" /*= Aw, too early? Once more around! */, 2.0);
            }
        }
        self.game.sp_x[5] = max(self.game.sp_x[5] - dt, 0.0);
        if self.game.sp_x[1] > 3.6 {
            (self.game.tip, self.game.hud[8]) = (0, 0.0);
            return true;
        }
        false
    }
}

/// How far apart the parts of the bookworm are, and how many it has when it is whole.
const LINK: f32 = 1.35;
pub const LINKS: usize = 14;
fn round(q: [f32; 4], t: f32) -> V3 {
    v3(q[0] + q[2] * sin(t), 0.0, q[1] + q[3] * sin(2.0 * t + 0.6))
}
/// Where umbrella flights pass: along the way at this share of it, with its height.
fn sky(way: &[[f32; 4]], far: f32) -> (V3, V3) {
    let (p, d) = along(way, far);
    let mut left = max(far, 0.0);
    for k in 1..way.len() {
        let long = v3(way[k][0] - way[k - 1][0], 0.0, way[k][1] - way[k - 1][1]).len();
        if left <= long || k == way.len() - 1 {
            return (v3(p.x, mix(way[k - 1][2], way[k][2], smooth(0.0, 1.0, sat(left / max(long, 0.01)))), p.z), d);
        }
        left -= long;
    }
    (p, d)
}
pub const PETALS: usize = 22;
/// In the dream there are fewer: it is a shorter way, and a slower bed.
pub fn petals(realm: u32) -> usize {
    if realm == 10 { 14 } else if realm == 4 { 12 } else { PETALS }
}
/// A letter on the way home: where it floats.
pub fn petal_at(way: &[[f32; 4]], k: usize, all: usize) -> V3 {
    let far = 14.0 + (length(way) - 26.0) * k as f32 / (all as f32 - 1.0);
    let (p, d) = sky(way, far);
    p + v3(d.z, 0.0, -d.x) * (3.6 * sin(k as f32 * 1.15)) + UP * (1.9 * sin(k as f32 * 0.83 + 1.0))
}

impl World {
    /// The parts of the bookworm from its head on, and which way each looks.
    pub fn worm(&self) -> ([V3; LINKS], [f32; LINKS], usize) {
        let q = self.course()[0];
        let g = &self.game;
        let n = LINKS - 3 * g.sp_n.min(3) as usize;
        let (mut t, way) = (g.sp_x[0], g.sp_x[1]);
        let mut p = [ZERO; LINKS];
        let mut yaw = [0.0f32; LINKS];
        for k in 0..n {
            let here = round(q, t);
            let slope = (round(q, t + 0.01) - round(q, t - 0.01)).len() * 50.0;
            let before = t;
            t -= way * LINK / max(slope, 4.0);
            let next = round(q, t);
            yaw[k] = atan2(here.x - next.x, here.z - next.z);
            p[k] = self.on_ground(here.x, here.z) + UP * (0.16 * abs(sin(g.time * 7.0 - k as f32 * 0.9)));
            let _ = before;
        }
        (p, yaw, n)
    }
    /// A worm made of books has swallowed three mirrors. It can only be caught by its tail.
    pub fn play_worm(&mut self, fresh: bool) -> bool {
        let q = self.course()[0];
        let dt = self.game.dt;
        if fresh {
            self.game.sp_x = [0.0; 24];
            (self.game.sp_x[0], self.game.sp_x[1]) = (0.4, 1.0);
        }
        let n = self.game.sp_n as usize;
        (self.game.hud[7], self.game.hud[8]) = (n as i32 as f32, 3.0);
        let t = self.game.sp_x[0];
        let slope = (round(q, t + 0.01) - round(q, t - 0.01)).len() * 50.0;
        // Whoever has just been caught is in a hurry.
        let fast = if self.game.sp_x[3] > 0.0 { 12.5 } else { [6.3, 6.8, 7.2][n.min(2)] };
        self.game.sp_x[3] = max(self.game.sp_x[3] - dt, 0.0);
        self.game.sp_x[4] = max(self.game.sp_x[4] - dt, 0.0);
        self.game.sp_x[0] += self.game.sp_x[1] * fast * dt / max(slope, 4.0);
        self.game.sp_x[2] += dt;
        let (p, _, links) = self.worm();
        let me = self.game.pl.p;
        if self.game.sp_x[2] > 8.5 {
            // It turns round: what was its tail is its head now.
            self.turn_worm();
            self.shout(Who::Mongi, 0, "어? 방향을 바꿨어! 저쪽이 꼬리야!" /*= Huh? It turned around! That end is the tail now! */, 2.4);
            return false;
        }
        let tail = p[links - 1];
        (self.game.hint, self.game.has_hint) = (tail, 1);
        if (tail - me).flat() < 1.7 || (p[links - 2] - me).flat() < 1.1 {
            const YUM: [&str; 3] = ["꺄악! 간지러워!" /*= Eek! That tickles! */, "히끅! 거울 하나 나왔다!" /*= Hic! There goes a mirror! */, "꺼억…… 거울은 맛이 없었어." /*= Burp... Mirrors don't taste good at all. */];
            self.sound(snd::ITEM);
            self.sound(snd::FOUND);
            for k in 0..3 {
                self.burst(p[links - 1 - k.min(links - 1)] + UP * 0.7, 20, 4.6, [0xfff8e6, 0xa0e8ff, 0xffd070][k], 0.26);
            }
            self.shout(Who::Nobody, 0, YUM[n.min(2)], 2.4);
            (self.game.slow, self.game.slow_t) = (0.35, 0.14);
            self.game.shake = 0.3;
            self.game.sp_n += 1;
            if self.game.sp_n >= 3 {
                self.game.hud[8] = 0.0;
                self.sound(snd::FANFARE);
                return true;
            }
            (self.game.sp_x[2], self.game.sp_x[3]) = (2.0, 1.7);
            return false;
        }
        for k in 0..links - 2 {
            let d = me - p[k];
            if d.flat() < 1.15 && abs(d.y) < 1.4 && self.game.sp_x[4] <= 0.0 {
                // Not there! It only bounces one off.
                self.game.sp_x[4] = 0.8;
                let away = d.flat_dir();
                self.game.pl.v = v3(away.x * 8.5, 5.0, away.z * 8.5);
                self.game.pl.grounded = 0;
                self.sound(snd::SPRING);
                self.burst(p[k] + UP, 10, 2.6, 0x9ad65c, 0.2);
                if k == 0 {
                    self.shout(Who::Nobody, 0, "앙! 앞에서는 안 돼!" /*= Chomp! Not from the front! */, 1.6);
                }
                break;
            }
        }
        false
    }
    fn turn_worm(&mut self) {
        let q = self.course()[0];
        let n = LINKS - 3 * self.game.sp_n.min(3) as usize;
        let way = self.game.sp_x[1];
        let mut t = self.game.sp_x[0];
        for _ in 0..n - 1 {
            let slope = (round(q, t + 0.01) - round(q, t - 0.01)).len() * 50.0;
            t -= way * LINK / max(slope, 4.0);
        }
        (self.game.sp_x[0], self.game.sp_x[1], self.game.sp_x[2]) = (t, -way, 0.0);
        self.sound(snd::GIGGLE);
    }

    /// Two robots under one umbrella, over a city where the rain has just stopped, among a thousand letters.
    pub fn play_parasol(&mut self, fresh: bool) -> bool {
        let way = self.course();
        let long = length(way);
        let dt = self.game.dt;
        let dream = self.level.realm == 10;
        let sea = self.level.realm == 4;
        let all = petals(self.level.realm);
        if fresh {
            self.game.sp_x = [0.0; 24];
            self.game.sp_k = 0;
        }
        let g = &mut self.game;
        let k = g.sp_x[0] / long;
        g.sp_x[0] += dt * mix(5.0, 8.6, smooth(0.0, 0.08, k)) * mix(1.0, 0.75, smooth(0.93, 1.0, k));
        let far = g.sp_x[0];
        let (mid, d) = sky(way, far);
        let side = v3(d.z, 0.0, -d.x);
        // The stick leans the umbrella: sideways, up and down.
        let free = if g.locked == 0 { 1.0 } else { 0.0 };
        g.sp_x[3] = ease(g.sp_x[3], g.mx * 6.4 * free, 3.2, dt);
        g.sp_x[4] = ease(g.sp_x[4], g.mz * 4.6 * free, 3.2, dt);
        g.sp_x[1] = clamp(g.sp_x[1] + g.sp_x[3] * dt, -6.0, 6.0);
        g.sp_x[2] = clamp(g.sp_x[2] + g.sp_x[4] * dt, -3.2, 3.8);
        let p = mid + side * g.sp_x[1] + UP * (g.sp_x[2] + 0.35 * sin(g.time * 1.4));
        let yaw = atan2(d.x, d.z);
        (g.pl.p, g.pl.v, g.pl.yaw, g.pl.grounded, g.pl.gliding, g.pl.safe) = (p, d * 8.0, yaw, 1, 0, p);
        (g.ttori, g.ttori_look) = (2, if g.sp_x[5] > 0.0 { 5 } else { 1 });
        (g.ttori_p, g.ttori_yaw) = (p + side * 0.92 - UP * 0.10, yaw);
        if dream {
            // Both sit in the hollow of the moon.
            g.ttori_p = p + side * 0.80 + UP * 0.05;
            g.pose2.sit = 1.0;
        }
        if sea {
            // On the back of the young whale, behind the tree that grows there.
            (g.whale, g.whale_p, g.whale_yaw) = (1, p - UP * 2.86 - d * 4.3, yaw);
            g.whale_roll = ease(g.whale_roll, clamp(g.sp_x[3] * -0.045, -0.3, 0.3), 3.0, dt);
            g.ttori_p = p + side * 0.95 - UP * 0.10;
        }
        g.sp_x[5] = max(g.sp_x[5] - dt, 0.0);
        g.cam_yaw = yaw;
        let eye = if sea { p - d * 5.7 + UP * 2.2 } else { p - d * 6.4 + UP * 1.5 } - side * g.sp_x[1] * 0.18;
        let at = p + d * 5.0 + UP * if sea { 0.3 } else { 0.9 };
        (g.cine, g.cine_t, g.cine_len, g.cine_from, g.cine_to) = (1, 1.0, 0.0, [eye, at], [eye, at]);
        (g.hud[7], g.hud[8]) = (g.sp_n as i32 as f32, all as f32);
        let mut next = all;
        for j in 0..all {
            let q = petal_at(way, j, all);
            if self.game.sp_k >> j & 1 != 0 {
                continue;
            }
            if (q - p - UP * 0.8).len() < if sea { 3.2 } else { 2.5 } {
                self.game.sp_k |= 1 << j;
                self.game.sp_n += 1;
                self.game.sp_x[5] = 0.9;
                self.sound(snd::NOTE + crate::things::LULLABY[(self.game.sp_n as usize - 1) % 5]);
                self.sound(snd::TWINKLE);
                self.burst(q, 26, 3.4, [0xffe08a, 0xffb0c8, 0xa0e8ff][j % 3], 0.26);
            } else if next == all && (q - p).dot(d) > 0.5 {
                next = j;
            }
        }
        let ahead = if next < all { petal_at(way, next, all) } else { sky(way, far + 8.0).0 };
        (self.game.hint, self.game.has_hint) = (ahead, 1);
        const WORDS: [(f32, Who, u32, &str, f32); 6] = [
            (0.03, Who::Ttori, 5, "우와아……! 우산으로 날 수 있었어요?!" /*= Whoaaa...! You can fly with an umbrella?! */, 3.6),
            (0.19, Who::Tori, 1, "둘이 같이 들면 날 수 있어. 혼자 들면, 그냥 비만 막아 주고." /*= If two hold it together, it flies. If you hold it alone, it only keeps off the rain. */, 4.4),
            (0.38, Who::Ttori, 5, "깡통 아저씨이! 토리 왔어요! 진짜로 왔어요!!" /*= Mister Tin Can! Tori's here! Tori really came!! */, 3.8),
            (0.54, Who::Nobody, 0, "골목마다 창문이 열린다. 누가 냄비를 두드리고, 누가 우산을 흔든다." /*= All along the alleys, windows open. Somebody bangs a pot. Somebody waves an umbrella. */, 4.6),
            (0.72, Who::Ttori, 1, "제 편지들이에요…… 꽃잎처럼 날아다녀요." /*= Those are my letters... They're flying like petals. */, 4.0),
            (0.87, Who::Tori, 1, "한 통도 안 놓칠게. 집에 가서, 같이 읽자." /*= I won't miss a single one. Let's go home and read them together. */, 4.4),
        ];
        const DREAM: [(f32, Who, u32, &str, f32); 6] = [
            (0.04, Who::Ttori, 5, "달이에요! 달이 침대예요! 폭신해요!" /*= It's the moon! The moon is a bed! It's squishy! */, 3.4),
            (0.20, Who::Mongi, 0, "쉿, 달 자는 중이야. 살살 기대. ……으아, 나도 졸려." /*= Shh, the moon's asleep. Lean gently. ...Ooh, now I'm sleepy, too. */, 3.8),
            (0.38, Who::One, 1, "(아래에서) 하늘에 이상…… 있습니다! 침대가 날아갑니다!" /*= (from below) The sky is... not all clear! A bed is flying by! */, 3.8),
            (0.54, Who::Two, 1, "(아래에서) 이불 덮고 타세요! 감기 들어요!" /*= (from below) Pull up the blanket! You'll catch cold! */, 3.6),
            (0.70, Who::Ttori, 1, "형들이 손 흔들어요. ……누가 배웅해 주는 거, 이런 거구나." /*= They're waving at us. ...So this is what it's like to be seen off. */, 4.2),
            (0.87, Who::Tori, 1, "들려? 저 앞에서, 누가 노래해." /*= Do you hear it? Somebody is singing up ahead. */, 3.4),
        ];
        const SEA: [(f32, Who, u32, &str, f32); 6] = [
            (0.04, Who::Nuri, 0, "우우! (꽉 잡아! 나, 누구 태우는 거 제일 좋아해!)" /*= Ooo! (Hold tight! Carrying people is my favorite thing!) */, 3.8),
            (0.22, Who::Ttori, 5, "고래예요! 저 지금 고래 위예요! 기록해 주세요!" /*= A whale! I'm on a whale! Somebody write this down! */, 3.6),
            (0.40, Who::Nuri, 0, "우…… (어릴 땐 엄마 등에, 내가 이렇게 탔어.)" /*= Oo... (When I was little, I used to ride on Mama's back like this.) */, 4.0),
            (0.57, Who::Tori, 1, "엄마 등은, 얼마나 컸어요?" /*= How big was her back? */, 3.0),
            (0.70, Who::Nuri, 0, "우우. (하늘만큼. 지금 가면…… 작아 보일까?)" /*= Ooo. (As big as the sky. If I go now... will it look smaller?) */, 4.0),
            (0.87, Who::Mongi, 0, "어두워졌어. 눈 아저씨네 동네다……" /*= It's getting dark. We're in Mister Eye's neighborhood... */, 3.6),
        ];
        let words = if dream { &DREAM } else if sea { &SEA } else { &WORDS };
        let w = self.game.sp_x[6] as i32 as usize;
        if w < words.len() && k > words[w].0 {
            self.shout(words[w].1, words[w].2, words[w].3, words[w].4);
            self.game.sp_x[6] += 1.0;
        }
        if far > long - 9.0 && self.game.fade_to < 0.5 {
            (self.game.fade_to, self.game.fade_speed, self.game.fade_white) = (1.0, 0.9, 1);
        }
        if far >= long {
            self.game.hud[8] = 0.0;
            self.game.locked = 1;
            self.game.pose2.sit = 0.0;
            if sea {
                self.game.whale = 0;
            }
            return true;
        }
        false
    }
}
