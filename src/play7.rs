//! Plays of the third and fourth parts that take the place of errands: a claw over a pool of lava,
//! a square to be painted, letters in bubbles, and a tower of pancakes.

use crate::World;
use crate::game::*;
use crate::math::*;
use crate::models::id;
use crate::play2::tip;
use crate::story::*;

// ---------------------------------------------------------------- the claw
/// How far to each side the claw travels, how high it hangs, and how long it falls.
pub const RAIL: f32 = 3.9;
/// Where the cart stands into which the claw lets go.
pub const CART_X: f32 = 5.1;
pub const HANG: f32 = 3.9;
pub const DROP: f32 = 0.55;
pub const LUMPS: usize = 5;
/// The sound of a mountain with the hiccups.
const HIC: u32 = 42;
/// How much of the time the mountain breathes in, and everything sinks for a moment.
pub const BREATH: f32 = 5.6;

/// Where the claw is on its rail at a time of the sweep.
pub fn rail_at(t: f32) -> f32 {
    RAIL * sin(t * 0.95)
}
/// Where a lump drifts, and how far it looks out of the lava.
pub fn lump_at(k: usize, t: f32, cold: bool) -> (V3, f32) {
    let f = k as f32;
    let x = 3.3 * sin(t * (0.34 + 0.07 * f) * (if k % 2 == 0 { 1.0 } else { -1.0 }) + f * 1.9);
    let z = 0.45 * sin(t * 0.6 + f * 2.4);
    let beat = fract(t / BREATH);
    let low = smooth(0.70, 0.78, beat) * (1.0 - smooth(0.93, 1.0, beat));
    // Lava draws everything down for a breath. A hiccup throws it up.
    (v3(x, 0.10 * sin(t * 2.1 + f) + if cold { 1.5 } else { -0.95 } * low, z), 1.0 - low)
}

// ---------------------------------------------------------------- the painted square
pub const CELLS: usize = 127;
/// The middle of a patch of the square: rings of six around the first.
pub fn cell(k: usize) -> V3 {
    if k == 0 {
        return ZERO;
    }
    let mut ring = 1;
    let mut first = 1;
    while first + ring * 6 <= k {
        first += ring * 6;
        ring += 1;
    }
    let (i, r) = (k - first, ring as f32);
    let (side, at) = (i / ring, (i % ring) as f32 / r);
    let a = side as f32 * TAU / 6.0;
    let b = a + TAU / 6.0;
    let p = mix3(v3(sin(a), 0.0, cos(a)), v3(sin(b), 0.0, cos(b)), at) * r;
    // Between a hexagon and a circle.
    let round = p.flat_dir() * r;
    mix3(p, round, 0.6) * 1.92
}
pub const PAINTS: [u32; 3] = [0xff9a3c, 0x4aa8ff, 0xb06aff];
pub const BUCKETS: usize = 3;
pub fn bucket(k: usize) -> V3 {
    let a = k as f32 * TAU / 3.0 + 0.5;
    v3(sin(a) * 7.4, 0.0, cos(a) * 7.4)
}

// ---------------------------------------------------------------- letters in bubbles
pub const MAIL: usize = 9;
pub const MAIL_COLOR: [u32; 3] = [0xff8f8f, 0xffd76a, 0x8fd0ff];

// ---------------------------------------------------------------- pancakes
pub const TOWER: usize = 12;
/// How long a pancake flies, how thick it is, and how far apart it can land.
pub const FLIGHT: f32 = 1.75;
pub const THICK: f32 = 0.115;

// ---------------------------------------------------------------- toast
pub const BREADS: usize = 5;
/// How long each slice takes to get done.
pub const BAKES: [f32; BREADS] = [2.6, 2.1, 1.7, 1.35, 1.9];
/// The color of bread by how long it was in the pan.
pub fn crust(brown: f32) -> u32 {
    let steps = [(0.0f32, 0xfff0d0u32), (0.55, 0xf6d290), (0.80, 0xdc9a48), (1.05, 0x9a5a28), (1.5, 0x4a2c1c), (2.1, 0x1c1614)];
    let mut c = steps[0].1;
    for w in steps.windows(2) {
        if brown >= w[0].0 {
            c = crate::folk3::blend(w[0].1, w[1].1, sat((brown - w[0].0) / (w[1].0 - w[0].0)));
        }
    }
    c
}

impl World {
    /// The middle of the pool, just above the highest ground in it.
    pub fn basin(&self) -> V3 {
        let q = self.course()[0];
        let mut c = self.on_ground(q[0], q[1]);
        for k in 0..12 {
            let a = k as f32 / 12.0 * TAU;
            c.y = max(c.y, self.on_ground(q[0] + sin(a) * 4.3, q[1] + cos(a) * 1.7).y);
        }
        c
    }
    /// A claw over a pool of lava: one button, and patience.
    pub fn play_claw(&mut self, fresh: bool) -> bool {
        let q = self.course()[0];
        let all = q[2] as i32 as u32;
        let cold = q[3] > 0.0;
        let dt = self.game.dt;
        let c = self.basin();
        if fresh {
            self.game.sp_x = [0.0; 24];
            (self.game.sp_x[3], self.game.sp_k) = (-1.0, 0);
            let p = self.on_ground(c.x - 4.6, c.z - 2.5);
            (self.game.pl.p, self.game.pl.yaw, self.game.pl.v) = (p, 1.0, ZERO);
            let far = if self.game.narrow > 0.0 && self.game.narrow < 1.0 { 12.6 } else { 8.8 };
            self.view(c + v3(-0.6, 0.38 * far, -far), c + v3(0.2, 1.75, 0.0), 1.4);
        }
        let g = &mut self.game;
        (g.pl.v, g.pl.grounded) = (ZERO, 1);
        // 0 the time of the sweep, 1 what the claw does, 2 for how long, 3 what it holds, 4 where on the rail, 5 how deep.
        let t = g.time;
        g.sp_x[2] += dt;
        g.sp_x[6] = max(g.sp_x[6] - dt, 0.0);
        let (step, since) = (g.sp_x[1] as i32, g.sp_x[2]);
        (g.hud[7], g.hud[8]) = (g.sp_n as i32 as f32, all as i32 as f32);
        g.tip = 0;
        // The breath of the mountain.
        if fract(t / BREATH) < dt / BREATH + 0.68 && fract(t / BREATH) >= 0.68 {
            if cold {
                self.sound(HIC);
                self.game.shake = 0.7;
                if self.game.sp_x[9] < 1.0 {
                    self.shout(Who::Mountain, 0, "……히끅!" /*= ...HIC! */, 1.6);
                }
                self.game.sp_x[9] += 1.0;
            } else {
                self.sound(snd::SNORE_IN);
            }
        }
        let g = &mut self.game;
        match step {
            0 => {
                g.sp_x[0] += dt;
                g.sp_x[4] = rail_at(g.sp_x[0]);
                g.sp_x[5] = 0.0;
                let x = g.sp_x[4];
                let hit = (0..LUMPS).any(|k| {
                    let (p, out) = lump_at(k, t + DROP, cold);
                    g.sp_k >> k & 1 == 0 && out > 0.7 && abs(p.x - x) < 0.52
                });
                if hit {
                    g.tip = tip::JUMP;
                }
                if g.down & (btn::JUMP | btn::USE) != 0 && since > 0.15 {
                    (g.sp_x[1], g.sp_x[2]) = (1.0, 0.0);
                    self.sound(snd::GLIDE);
                }
            }
            1 => {
                g.sp_x[5] = smooth(0.0, 1.0, sat(since / DROP));
                if since >= DROP {
                    let x = g.sp_x[4];
                    let mut best = (0.92, LUMPS);
                    for k in 0..LUMPS {
                        let (p, out) = lump_at(k, t, cold);
                        if g.sp_k >> k & 1 == 0 && out > 0.4 && abs(p.x - x) < best.0 {
                            best = (abs(p.x - x), k);
                        }
                    }
                    (g.sp_x[1], g.sp_x[2], g.sp_x[3]) = (2.0, 0.0, if best.1 < LUMPS { best.1 as f32 } else { -1.0 });
                    let at = c + v3(x, 0.3, 0.0);
                    if best.1 < LUMPS {
                        g.sp_k |= 1 << best.1;
                        self.sound(snd::ITEM);
                        self.burst(at, 20, 3.4, if cold { 0xb8ecff } else { 0xffb45a }, 0.22);
                    } else {
                        const EMPTY: [&str; 3] = ["(아깝소! 뒤꿈치 말고 집게를 드시오.)" /*= (So close! Up with the claw, not your heels.) */, "(산이 숨을 들이쉬면 다 가라앉소.)" /*= (When the mountain breathes in, everything sinks.) */, "(천천히. 별쇠는 도망 안 가오. 떠다닐 뿐이오.)" /*= (Easy does it. Star iron never runs. It only drifts.) */];
                        const DRY: [&str; 3] = ["(히끅할 땐 다 튀어 올라요!)" /*= (When it hiccups, everything jumps!) */, "(물이 차서, 집게도 덜덜 떨어요.)" /*= (The water's so cold, even the claw is shivering.) */, "(괜찮아요. 항아리는 둥둥 떠 있어요.)" /*= (It's all right. The jars will keep floating.) */];
                        self.sound(if cold { snd::SPLASH } else { snd::LAVA });
                        self.burst(at, 12, 2.6, if cold { 0xa8e4ff } else { 0xff7a3a }, 0.2);
                        let k = self.game.sp_x[7] as i32 as usize % 3;
                        self.game.sp_x[7] += 1.0;
                        if cold {
                            self.shout(Who::Mole, 0, DRY[k], 2.6);
                        } else {
                            self.shout(Who::Anvil, 0, EMPTY[k], 2.6);
                        }
                    }
                }
            }
            2 => {
                g.sp_x[5] = 1.0 - smooth(0.0, 1.0, sat(since / 0.75));
                if since >= 0.75 {
                    (g.sp_x[1], g.sp_x[2]) = (if g.sp_x[3] >= 0.0 { 3.0 } else { 0.0 }, 0.0);
                    if g.sp_x[3] < 0.0 {
                        g.sp_x[2] = 1.0;
                    }
                    g.sp_x[8] = g.sp_x[4];
                }
            }
            3 => {
                // Over to the cart at the side, where it lets go.
                let k = smooth(0.0, 1.0, sat(since / 0.85));
                g.sp_x[4] = mix(g.sp_x[8], CART_X, k);
                if since >= 0.85 {
                    (g.sp_x[1], g.sp_x[2], g.sp_x[6]) = (4.0, 0.0, 1.0);
                    self.sound(snd::PERFECT);
                }
            }
            _ => {
                if step == 4 && since >= 0.5 {
                    const GOT: [&str; 4] = ["(낚였다! 조용히 기뻐하시오!)" /*= (Got one! Rejoice quietly!) */, "(우와아아…… 속삭이면서 소리 지르는 중이야!)" /*= (Whoooa... I'm screaming in a whisper!) */, "(집게 솜씨가 장인이오!)" /*= (You handle that claw like a master!) */, "(마지막 한 덩이! 별쇠가 웃고 있소!)" /*= (The last lump! The iron is smiling!) */];
                    let n = g.sp_n as usize;
                    g.sp_n += 1;
                    (g.sp_x[1], g.sp_x[2]) = (5.0, 0.0);
                    g.joy = 1.4;
                    let at = c + v3(CART_X, 1.0, 0.0);
                    self.sound(snd::LAND);
                    self.burst(at, 26, 3.6, 0xffd070, 0.24);
                    const WET: [&str; 4] = ["(한 병! 이가 시려요!)" /*= (One jar! My teeth ache!) */, "으, 보기만 해도 추워." /*= Brr. I'm cold just looking at it. */, "(우와, 저희 아버지보다 잘하셔요!)" /*= (Wow, you're better at it than my father!) */, "(세 병 다! 이제 부어 봐요!)" /*= (That's all three! Now pour!) */];
                    let i = if n as u32 + 1 >= all { 3 } else { n % 3 };
                    self.shout(if n % 4 == 1 && i != 3 { Who::Mongi } else if cold { Who::Mole } else { Who::Anvil }, 0, if cold { WET[i] } else { GOT[i] }, 2.4);
                }
                if step == 5 {
                    let g = &mut self.game;
                    // Back to where the sweep goes on.
                    let k = smooth(0.0, 1.0, sat(since / 0.7));
                    g.sp_x[4] = mix(CART_X, rail_at(g.sp_x[0]), k);
                    if since >= 0.7 {
                        (g.sp_x[1], g.sp_x[2], g.sp_x[3]) = (0.0, 0.0, -1.0);
                        if g.sp_n >= all {
                            g.hud[8] = 0.0;
                            self.sound(snd::FANFARE);
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    /// White ghosts in front of a white square cannot be seen. So the square gets some color.
    pub fn play_paint(&mut self, fresh: bool) -> bool {
        let q = self.course()[0];
        let dt = self.game.dt;
        let mid = self.on_ground(q[0], q[1]);
        if fresh {
            self.game.sp_x = [0.0; 24];
            self.game.cells = [0; 128];
            self.game.sp_x[1] = -1.0;
        }
        let me = self.game.pl.p;
        self.game.sp_x[4] = max(self.game.sp_x[4] - dt, 0.0);
        // A dip into a bucket fills the brush.
        for k in 0..BUCKETS {
            let b = mid + bucket(k);
            if (me - b).flat() < 1.7 && (self.game.sp_x[1] as i32 != k as i32 || self.game.sp_x[0] < 20.0) {
                (self.game.sp_x[0], self.game.sp_x[1]) = (34.0, k as f32);
                self.sound(snd::SPLASH);
                self.burst(b + UP, 24, 3.6, PAINTS[k], 0.26);
            }
        }
        let wet = self.game.sp_x[0] > 0.0;
        let mut done = 0;
        let mut near = (1e9f32, 0);
        for k in 0..CELLS {
            let o = mid + cell(k);
            let d = (o - me).flat();
            if self.game.cells[k] != 0 {
                done += 1;
                continue;
            }
            if wet && d < 1.62 && self.game.pl.grounded != 0 {
                self.game.cells[k] = 1 + self.game.sp_x[1] as i32 as u8;
                self.game.sp_x[0] -= 1.0;
                done += 1;
                if done % 3 == 0 {
                    self.sound(snd::NOTE + crate::things::LULLABY[done / 3 % 5]);
                }
                let at = self.on_ground(o.x, o.z);
                self.burst(at + UP * 0.2, 4, 1.8, PAINTS[self.game.cells[k] as usize - 1], 0.2);
            } else if d < near.0 {
                near = (d, k);
            }
        }
        let share = done as i32 as f32 / CELLS as f32;
        self.game.hud[3] = min(share / 0.9, 1.0);
        let to = if wet { mid + cell(near.1) } else {
            let mut best = (1e9f32, ZERO);
            for k in 0..BUCKETS {
                let b = mid + bucket(k);
                if (b - me).flat() < best.0 {
                    best = ((b - me).flat(), b);
                }
            }
            best.1
        };
        let to = self.on_ground(to.x, to.z);
        (self.game.hint, self.game.has_hint) = (to, 1);
        const SAYS: [(f32, Who, u32, &str); 5] = [
            (0.04, Who::Five, 1, "……발로 칠해도, 돼." /*= ...You may paint. With your feet. */),
            (0.24, Who::Jack, 0, "내 광장이! 내 광장이…… 예뻐지고 있구먼!" /*= My square! My square is... getting pretty! */),
            (0.46, Who::Letter, 0, "어? 나 보인다! 나 여기 서니까 보여!" /*= Huh? You can see me! I show up when I stand here! */),
            (0.66, Who::Ttori, 5, "토리, 발바닥이 무지개예요!" /*= Tori, the soles of your feet are a rainbow! */),
            (0.86, Who::Five, 1, "……조금만 더." /*= ...Almost there. */),
        ];
        let n = self.game.sp_n as usize;
        if n < SAYS.len() && share > SAYS[n].0 {
            self.shout(SAYS[n].1, SAYS[n].2, SAYS[n].3, 2.8);
            self.game.sp_n += 1;
        }
        if share >= 0.9 {
            for k in 0..CELLS {
                if self.game.cells[k] == 0 {
                    self.game.cells[k] = 1 + (k % 3) as u8;
                }
            }
            self.game.hud[3] = 0.0;
            self.sound(snd::FANFARE);
            for k in 0..3 {
                self.burst(mid + bucket(k) * 0.5 + UP * 2.0, 26, 5.0, PAINTS[k], 0.3);
            }
            return true;
        }
        false
    }

    /// Three hundred years of mail, each letter in a bubble of its own. Every color has a shell that waits for it.
    pub fn play_post(&mut self, fresh: bool) -> bool {
        let list = self.course();
        let dt = self.game.dt;
        if fresh {
            self.game.sp_x = [0.0; 24];
            self.game.steps = [self.game.pl.p; 40];
        }
        let me = self.game.pl.p;
        let time = self.game.time;
        let held = (0..MAIL).filter(|k| self.game.sp_x[*k] >= 2.0 && self.game.sp_x[*k] < 9.0).count();
        let mut near = (1e9f32, ZERO);
        // Three at a time are out: 0 not yet, 1 adrift, 2 and more on the string, 9 delivered.
        let wave = self.game.sp_n as usize / 3;
        for k in 0..MAIL {
            if k / 3 > wave {
                continue;
            }
            if self.game.sp_x[k] == 0.0 {
                self.game.sp_x[k] = 1.0;
                self.sound(snd::BUBBLE);
            }
            if self.game.sp_x[k] == 1.0 {
                let p = self.mail_at(k, time);
                let d = (p - me - UP * 0.7).len();
                if d < 2.1 {
                    self.game.sp_x[k] = 2.0 + held as f32;
                    self.sound(snd::ITEM);
                    self.burst(p, 16, 2.4, MAIL_COLOR[k % 3], 0.2);
                    break;
                }
                if d < near.0 {
                    near = (d, p);
                }
            }
        }
        for j in 0..3 {
            let s = self.on_ground(list[j][0], list[j][1]) + UP * list[j][2];
            for k in 0..MAIL {
                if k % 3 != j || self.game.sp_x[k] < 2.0 || self.game.sp_x[k] >= 9.0 {
                    continue;
                }
                if (s + UP * 0.9 - me).len() < 3.2 {
                    let gone = self.game.sp_x[k];
                    self.game.sp_x[k] = 9.0;
                    for i in 0..MAIL {
                        if self.game.sp_x[i] > gone && self.game.sp_x[i] < 9.0 {
                            self.game.sp_x[i] -= 1.0;
                        }
                    }
                    const OLD: [&str; 9] = [
                        "'고등어에게. 그날 등 돌려서 미안. 네 등이 원래 푸른 걸 깜빡했어.'" /*= "Dear Mackerel, sorry I said you looked blue. I forgot you always do." */,
                        "'문어에게. 다음에 만나면, 악수 여덟 번 하자.'" /*= "Dear Octopus, next time we meet, let's shake hands eight times." */,
                        "'달팽이에게. 답장이 늦었지? 알아. 네가 더 늦잖아.'" /*= "Dear Snail, sorry for the late reply. Then again, you are later." */,
                        "'소라에게. 네 안에, 아직 파도 소리 있어?'" /*= "Dear Conch, is the sound of the waves still in you?" */,
                        "'해마에게. 업어 준 거, 안 잊었어.'" /*= "Dear Seahorse, I haven't forgotten that you carried me." */,
                        "'미래의 나에게. 아직 헤엄치고 있지? 그럼 됐어.'" /*= "Dear future me, are you still swimming? Then all is well." */,
                        "'등대지기에게. 그 불, 여기서도 보였어요.'" /*= "Dear keeper of the light, we could see it even down here." */,
                        "'아무나에게. 이걸 읽고 있다면, 너는 혼자가 아니야.'" /*= "Dear anyone, if you are reading this, you are not alone." */,
                        "'엄마에게. 저 구름 위에 잘 도착했어요. 조금 높아요. 누리가.'" /*= "Dear Mama, I made it above the clouds. It's a bit high. Love, Nuri." */,
                    ];
                    let n = self.game.sp_n as usize;
                    self.game.sp_n += 1;
                    self.sound(snd::POP);
                    self.sound(snd::NOTE + crate::things::LULLABY[n % 5]);
                    self.burst(s + UP * 1.2, 30, 3.8, MAIL_COLOR[j], 0.26);
                    self.shout(Who::Nobody, 0, OLD[n], 4.2);
                    self.game.sp_x[12 + j] = 1.0;
                }
            }
            self.game.sp_x[12 + j] = max(self.game.sp_x[12 + j] - dt * 0.7, 0.0);
        }
        // First what is adrift, then the shell for what one carries.
        if near.0 > 1e8 {
            for k in 0..MAIL {
                if self.game.sp_x[k] >= 2.0 && self.game.sp_x[k] < 9.0 {
                    let s = self.on_ground(list[k % 3][0], list[k % 3][1]) + UP * (list[k % 3][2] + 0.9);
                    if (s - me).len() < near.0 {
                        near = ((s - me).len(), s);
                    }
                }
            }
        }
        (self.game.hint, self.game.has_hint) = (near.1, 1);
        (self.game.hud[7], self.game.hud[8]) = (self.game.sp_n as i32 as f32, MAIL as f32);
        if self.game.sp_n as usize >= MAIL {
            self.game.hud[8] = 0.0;
            self.sound(snd::FANFARE);
            return true;
        }
        false
    }
    /// Where a letter in its bubble drifts.
    pub fn mail_at(&self, k: usize, time: f32) -> V3 {
        let list = self.course();
        let q = list[(3 + k).min(list.len() - 1)];
        let f = k as f32;
        self.on_ground(q[0], q[1]) + v3(1.1 * sin(time * 0.5 + f * 2.0), q[2] + 0.5 * sin(time * 0.8 + f), 1.1 * cos(time * 0.43 + f))
    }

    /// Breakfast for fourteen. The sixth flips, and whoever has a flat head catches.
    pub fn play_tower(&mut self, fresh: bool) -> bool {
        let q = self.course()[0];
        let dt = self.game.dt;
        let mid = self.on_ground(q[0], q[1]);
        if fresh {
            self.game.sp_x = [0.0; 24];
            self.game.sp_x[1] = -1.6;
            self.game.sp_k = 0;
        }
        // 0 how many were flipped, 1 the time since, 2 and 3 where it comes down, 4 the sway of the tower, 5 its speed, 6 a wish.
        let me = self.game.pl.p;
        let n = self.game.sp_n as usize;
        self.game.sp_x[1] += dt;
        let v = self.game.pl.v;
        let side = v3(cos(self.game.cam_yaw), 0.0, -sin(self.game.cam_yaw));
        // The tower leans against the way one runs, and swings back.
        let push = -v.dot(side) * 0.035 * (0.3 + n as f32 / TOWER as f32);
        self.game.sp_x[5] += ((push - self.game.sp_x[4]) * 46.0 - self.game.sp_x[5] * 5.0) * dt;
        self.game.sp_x[4] += self.game.sp_x[5] * dt;
        (self.game.hud[7], self.game.hud[8]) = (n as i32 as f32, TOWER as f32);
        let t = self.game.sp_x[1];
        if self.game.cam_idle > 0.8 {
            // The stove and its cook stay in the picture.
            let to = mid - self.game.pl.p + v3(0.0, 0.0, 9.0);
            let yaw = self.game.cam_yaw;
            self.game.cam_yaw += turn(yaw, atan2(to.x, to.z)) * (1.0 - exp_neg(1.6 * dt));
        }
        let at = self.on_ground(self.game.sp_x[2], self.game.sp_x[3]);
        if self.game.sp_k & 1 == 0 {
            // The next one goes up as soon as the pan is hot.
            (self.game.hint, self.game.has_hint) = (mid - v3(0.0, 0.0, 3.2), if t > -0.4 { 0 } else { 1 });
            if t >= 0.0 {
                let r = self.game.rng.range(1.6, 3.6 + 0.22 * n as f32);
                let a = self.game.rng.range(0.0, TAU);
                // Not further than one can run in the time.
                let p = v3(me.x, 0.0, me.z) + v3(sin(a), 0.0, cos(a)) * r;
                let o = v3(p.x - mid.x, 0.0, p.z - mid.z);
                let far = o.flat();
                let o = if far > 5.6 { o * (5.6 / far) } else { o };
                // Never into the pan.
                let o = if (o - v3(0.0, 0.0, 6.4)).flat() < 2.4 { o - v3(0.0, 0.0, 3.0) } else { o };
                (self.game.sp_x[2], self.game.sp_x[3], self.game.sp_x[1]) = (mid.x + o.x, mid.z + o.z, 0.0);
                self.game.sp_k |= 1;
                self.sound(snd::GLIDE);
                self.burst(self.pan(mid) + UP, 8, 2.2, 0xfff0d0, 0.2);
            }
        } else {
            (self.game.hint, self.game.has_hint) = (at, 1);
            if t >= FLIGHT {
                self.game.sp_k &= !1;
                self.game.sp_x[1] = -max(0.62 - 0.03 * n as f32, 0.25);
                let last = n + 1 >= TOWER;
                if (at - me).flat() < 1.25 {
                    const YUM: [(Who, u32, &str); 6] = [
                        (Who::Six, 1, "하나! 머리로 받다니, 접시보다 낫구나!" /*= One! Caught on the head. Better than a plate! */),
                        (Who::Four, 5, "세 장! 세 장이다! 높다!" /*= Three! That's three! So high! */),
                        (Who::Mongi, 0, "나 저 사이에 껴서 자고 싶다. 따끈따끈." /*= I want to nap between those. Nice and warm. */),
                        (Who::One, 1, "수평 확인! 기울기 삼 도! 이상…… 조금 있습니다!" /*= Checking level! Tilt, three degrees! Clear... mostly! */),
                        (Who::Ttori, 7, "토리, 흔들려요! 흔들흔들! 정확히 흔들려요!" /*= Tori, it's wobbling! Wobbly-wobbly! Precisely wobbling! */),
                        (Who::Two, 1, "김이 모락모락 나요. 머리 안 뜨거워요?" /*= It's steaming. Isn't your head hot? */),
                    ];
                    self.game.sp_n += 1;
                    self.game.sp_x[5] += 0.9 * if n % 2 == 0 { 1.0 } else { -1.0 };
                    self.sound(snd::NOTE + crate::things::LULLABY[n % 5]);
                    self.sound(if last { snd::FANFARE } else { snd::GOOD });
                    self.burst(me + UP * (1.6 + THICK * n as f32), 16, 2.6, 0xffe2a0, 0.2);
                    if n % 2 == 0 && n / 2 < 6 {
                        let (who, look, s) = YUM[n / 2];
                        self.shout(who, look, s, 2.4);
                    }
                    if last {
                        self.game.hud[8] = 0.0;
                        self.game.shake = 0.2;
                        return true;
                    }
                } else {
                    // Never wasted: somebody small has been waiting for this.
                    self.sound(snd::POOF);
                    self.burst(at + UP * 0.2, 14, 2.4, 0xffe2a0, 0.22);
                    if self.game.sp_x[7] < 1.0 {
                        self.shout(Who::Three, 1, "괜찮아요. 떨어진 건 콩이 몫이에요." /*= It's all right. What falls down belongs to Bean. */, 2.6);
                    }
                    self.game.sp_x[7] += 1.0;
                }
            }
        }
        false
    }
    /// Toast for somebody whom nobody ever asked. One button, and an eye for brown.
    pub fn play_bake(&mut self, fresh: bool) -> bool {
        let q = self.course()[0];
        let dt = self.game.dt;
        let mid = self.on_ground(q[0], q[1]);
        if fresh {
            self.game.sp_x = [0.0; 24];
            self.game.sp_x[0] = -0.9;
            let p = self.on_ground(mid.x - 1.55, mid.z - 0.75);
            (self.game.pl.p, self.game.pl.yaw, self.game.pl.v) = (p, 1.1, ZERO);
            let far = if self.game.narrow > 0.0 && self.game.narrow < 1.0 { 6.2 } else { 4.5 };
            self.view(mid + v3(0.15, 0.62 * far, -far), mid + v3(0.05, 1.05, 0.0), 1.2);
        }
        let g = &mut self.game;
        (g.pl.v, g.pl.grounded, g.tip) = (ZERO, 1, 0);
        // 0 the time in the pan, 1 how one slice flies away, 2 the messages of the last one.
        let n = g.sp_n as usize;
        (g.hud[7], g.hud[8]) = (n as i32 as f32, BREADS as f32);
        g.sp_x[1] = max(g.sp_x[1] - dt * 1.4, 0.0);
        g.sp_x[0] += dt;
        let brown = g.sp_x[0] / BAKES[n.min(BREADS - 1)];
        g.sp_x[3] = brown;
        let pressed = g.down & (btn::JUMP | btn::USE) != 0 && g.sp_x[0] > 0.15;
        let last = n + 1 >= BREADS;
        let good = brown > 0.60 && brown < 0.98;
        if good && !last {
            g.tip = tip::JUMP;
        }
        let at = mid + UP * 1.1;
        if last {
            // The last one is Button's. Whatever one presses, it stays in.
            const NOT_YET: [&str; 3] = ["아직! 아직이야! 이건 내가 볼게!" /*= Not yet! Not yet! I'm watching this one! */, "조금만 더! 색이 진해야 맛있어!" /*= A little longer! Dark means delicious! */, "……어? 연기 나는 거, 원래 그런 거지?!" /*= ...Huh? Smoke is normal, right?! */];
            let k = g.sp_x[2] as i32 as usize;
            if k < 3 && brown > [0.55, 1.0, 1.5][k] {
                g.sp_x[2] += 1.0;
                self.shout(Who::Songi, 0, NOT_YET[k], 2.4);
            }
            if pressed && brown < 1.9 {
                self.sound(snd::MISS);
            }
            if brown > 2.1 {
                self.sound(snd::POOF);
                self.sound(snd::POP);
                self.burst(at, 40, 3.6, 0x3a3440, 0.4);
                self.game.shake = 0.4;
                self.game.sp_n += 1;
                self.game.hud[8] = 0.0;
                return true;
            }
            return false;
        }
        if pressed && good {
            const YUM: [&str; 4] = ["노릇노릇! 완벽해!" /*= Golden brown! Perfect! */, "냄새 좋다아! 한 장만 먹으면 안 돼?" /*= It smells so gooood! Can't I have just one? */, "토리, 빵집 해도 되겠어!" /*= Tori, you could open a bakery! */, "여섯째가 침 삼키는 소리 들었어!" /*= I heard Six swallow! */];
            self.game.sp_n += 1;
            (self.game.sp_x[0], self.game.sp_x[1], self.game.sp_x[4]) = (-0.55, 1.0, brown);
            self.game.joy = 1.0;
            self.sound(if abs(brown - 0.79) < 0.09 { snd::PERFECT } else { snd::GOOD });
            self.sound(snd::NOTE + crate::things::LULLABY[n % 5]);
            self.burst(at, 18, 2.8, 0xffd890, 0.2);
            self.shout(if n % 2 == 1 { Who::Mongi } else { Who::Songi }, 0, YUM[n % 4], 2.2);
        } else if pressed && brown < 0.60 {
            // Too pale: it goes on.
            self.sound(snd::MISS);
            self.game.sp_x[5] = 0.3;
        } else if brown > 1.35 {
            self.sound(snd::POOF);
            self.burst(at, 20, 2.6, 0x4a4450, 0.3);
            self.shout(Who::Ttori, 0, "그건 숯이에요. 석탄 가게에 팔아요." /*= That's charcoal. We can sell it to the coal shop. */, 2.4);
            self.game.sp_x[0] = -0.6;
        }
        false
    }
    /// Every lantern of the village is out. Three children hold on to whoever knows the way.
    pub fn play_home(&mut self, fresh: bool) -> bool {
        let list = self.course();
        let dt = self.game.dt;
        if fresh {
            self.game.sp_x = [0.0; 24];
            self.game.steps = [self.game.pl.p; 40];
            self.game.crew = 3;
            self.shout(Who::Songi, 0, "깜깜해서 집이 안 보여! 토리, 손잡아 줘!" /*= It's so dark, I can't see my house! Tori, hold my hand! */, 3.4);
        }
        // 0 how far one has come with those who are left, 1 whether they are frightened, 2 how long one has stood by them,
        // 3 how much of what is said on the way was said, 4 to 6 what frightened them.
        let n = (self.game.sp_n as usize).min(2);
        let me = self.game.pl.p;
        let speed = self.game.pl.v.flat();
        let first = self.child(n);
        let home = self.on_ground(list[n][0], list[n][1]);
        self.game.sp_x[7] = max(self.game.sp_x[7] - dt, 0.0);
        if self.game.sp_x[1] > 0.0 {
            // They have stopped. Nothing helps but standing with them for a while.
            (self.game.hint, self.game.has_hint) = (first, 1);
            let near = (first - me).flat() < 2.6;
            if near {
                self.game.tip = tip::STAY;
            }
            self.game.sp_x[2] = if near && speed < 0.6 { self.game.sp_x[2] + dt } else { max(self.game.sp_x[2] - dt, 0.0) };
            self.game.hud[3] = sat(self.game.sp_x[2] / 2.4);
            if self.game.sp_x[2] > 2.4 {
                self.game.tip = 0;
                self.game.hud[3] = 0.0;
                (self.game.sp_x[1], self.game.sp_x[2], self.game.sp_x[7]) = (0.0, 0.0, 1.6);
                self.game.steps = [first; 40];
                self.sound(snd::GIGGLE);
                self.burst(first + UP * 1.2, 16, 2.0, 0xffc8dc, 0.2);
                let (who, look, s) = if n == 1 {
                    (Who::Songi, 0, "……까미잖아! 까미도 잠이 안 온대. 휴, 안 무서웠어. 진짜야." /*= ...It's only Kkami! Kkami can't sleep, either. Phew. I wasn't scared. Honest. */)
                } else {
                    (Who::Tori, 1, "여기 있어요. 문 앞까지, 안 놓을게요." /*= I'm right here. I won't let go until we're at your door. */)
                };
                self.shout(who, look, s, 3.8);
            }
            return false;
        }
        self.game.tip = 0;
        self.game.sp_x[0] += speed * dt;
        (self.game.hint, self.game.has_hint) = (home, 1);
        (self.game.hud[7], self.game.hud[8]) = (self.game.sp_n as i32 as f32, 3.0);
        const WAY: [(Who, u32, &str); 3] = [
            (Who::Pyogo, 0, "발밑이 안 보이니까, 자꾸 위를 보게 돼. 별이 이렇게 많았나?" /*= When you can't see your feet, you keep looking up. Were there always so many stars? */),
            (Who::Mongi, 0, "나 하얘서 잘 보이지? 나만 따라와." /*= I'm white, so I'm easy to see, right? Follow me. */),
            (Who::Neutari, 0, "토리 손, 따뜻하다. 불을 낮췄는데도." /*= Your hand is warm, Tori. Even with your light turned low. */),
        ];
        let far = self.game.sp_x[0];
        if self.game.sp_x[3] as i32 as usize <= n && far > 4.0 && self.game.texts[ui::LINE].len == 0 {
            self.game.sp_x[3] = n as f32 + 1.0;
            self.shout(WAY[n].0, WAY[n].1, WAY[n].2, 3.8);
        }
        // Half way to the second and the third house something is there.
        let long = if n == 0 { 1e9 } else { v3(list[n][0] - list[n - 1][0], 0.0, list[n][1] - list[n - 1][1]).len() };
        if n > 0 && self.game.sp_x[8] as i32 as usize == n - 1 && (home - me).flat() < long * 0.55 && self.game.texts[ui::LINE].len == 0 {
            self.game.sp_x[8] = n as f32;
            let d = (home - me).flat_dir();
            let at = me + d * 5.0 + v3(d.z, 0.0, -d.x) * 3.4;
            let at = self.on_ground(at.x, at.z);
            (self.game.sp_x[4], self.game.sp_x[5], self.game.sp_x[6]) = (at.x, at.y, at.z);
            for k in 0..3 {
                let p = self.child(k);
                (self.game.sp_x[9 + k * 3], self.game.sp_x[10 + k * 3], self.game.sp_x[11 + k * 3]) = (p.x, p.y, p.z);
            }
            // Only now, since from here on a child is where it was written down.
            self.game.sp_x[1] = 1.0;
            self.sound(if n == 1 { snd::POOF } else { snd::STEP_WOOD });
            self.game.pl.squash_v = -2.0;
            let s = if n == 1 { "머, 멈춰! 저기, 눈이 두 개 떠 있어!" /*= S-stop! Over there! Two eyes, floating! */ } else { "……이제 나 혼자네. 토리, 잠깐만. 잠깐만 서 있어 줘." /*= ...It's only me now. Tori, wait. Just stand here with me a moment. */ };
            self.shout(if n == 1 { Who::Songi } else { Who::Neutari }, 0, s, 3.0);
            return false;
        }
        if (home - me).flat() < 2.6 && self.game.sp_x[8] as i32 as usize >= n {
            const NIGHT: [(Who, &str); 3] = [
                (Who::Pyogo, "우리 집이다! 잘 자, 토리. 해바라기들도 잘 자." /*= That's my house! Good night, Tori. Good night, sunflowers. */),
                (Who::Songi, "다 왔다! 안 무서웠어! ……조금만 무서웠어. 잘 자!" /*= Here we are! I wasn't scared! ...Only a little. Good night! */),
                (Who::Neutari, "깜깜한데, 안 무섭다. 손이 있어서 그래. 잘 자, 토리." /*= It's dark, and I'm not scared. It's because of the hand. Good night, Tori. */),
            ];
            let p = self.child(n);
            self.sound(snd::NOTE + crate::things::LULLABY[n * 2 % 5]);
            self.burst(p + UP * 0.8, 24, 2.6, 0xffe0a8, 0.22);
            self.shout(NIGHT[n].0, 0, NIGHT[n].1, 4.0);
            self.game.sp_n += 1;
            self.game.crew -= 1;
            self.game.sp_x[0] = 0.0;
            if self.game.sp_n >= 3 {
                self.game.hud[8] = 0.0;
                self.game.crew = 0;
                return true;
            }
        }
        false
    }
    /// Where a child walks: the ones who are left hold hands in a row behind the robot.
    pub fn child(&self, k: usize) -> V3 {
        let g = &self.game;
        if g.sp_x[1] > 0.0 {
            return v3(g.sp_x[9 + k * 3], g.sp_x[10 + k * 3], g.sp_x[11 + k * 3]);
        }
        let i = (3 + (k - (g.sp_n as usize).min(k)) * 2).min(39);
        let p = g.steps[i];
        let back = v3(sin(g.pl.yaw), 0.0, cos(g.pl.yaw));
        let row = g.pl.p - back * (0.9 + 0.8 * (k - (g.sp_n as usize).min(k)) as f32) - v3(back.z, 0.0, -back.x) * 0.5;
        let p = mix3(row, p - v3(back.z, 0.0, -back.x) * 0.5, smooth(0.5, 1.2, (p - g.pl.p).flat()));
        self.on_ground(p.x, p.z)
    }
    pub fn pan(&self, mid: V3) -> V3 {
        self.on_ground(mid.x, mid.z + 6.4) + UP * 1.0
    }
}
