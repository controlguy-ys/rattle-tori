//! The second part: its commands, its things, and the scenes with rules of their own.

use crate::World;
use crate::actors::look;
use crate::frame::*;
use crate::game::*;
use crate::level::*;
use crate::math::*;
use crate::models::id;
use crate::realm::*;
use crate::scenes::SPARE;
use crate::story::*;
use crate::things::*;

/// Things that a scene of the second part puts up for itself.
const OWN: u32 = 98;
pub const TRAIN_TAG: u32 = 2200;

pub mod tip {
    pub const JUMP: u32 = 1;
    pub const DIM: u32 = 8;
    pub const STAY: u32 = 16;
    pub const LEFT: u32 = 32;
    pub const RIGHT: u32 = 64;
}

/// A place given as x, height above the ground, z. From 1000 on, the height counts from the middle of the world.
fn spot(w: &World, q: &[f32; 3]) -> V3 {
    if q[1] >= 900.0 { v3(q[0], q[1] - 1000.0, q[2]) } else { w.on_ground(q[0], q[2]) + UP * q[1] }
}
/// A smooth way through places, `t` from 0 to 1.
pub fn along(way: &[[f32; 3]], t: f32) -> V3 {
    let n = way.len();
    let s = clamp(t, 0.0, 0.9999) * (n - 3) as f32;
    let i = s as i32 as usize;
    let f = s - i as f32;
    let q = |k: usize| v3(way[k.min(n - 1)][0], way[k.min(n - 1)][1], way[k.min(n - 1)][2]);
    let (a, b, c, d) = (q(i), q(i + 1), q(i + 2), q(i + 3));
    (b * 2.0 + (c - a) * f + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (f * f) + (b * 3.0 - a - c * 3.0 + d) * (f * f * f)) * 0.5
}

impl World {
    pub fn command2(&mut self, c: &'static C, fresh: bool) -> bool {
        match *c {
            C::Realm(n) => {
                if self.level.realm != n {
                    self.game.want = n + 1;
                    return false;
                }
                self.game.want = 0;
                if self.game.realm != n + 1 || n != 0 {
                    // Another world: nothing of the last one comes along.
                    self.game.realm = n + 1;
                    self.game.ents.fill(blank());
                    for p in &mut self.game.parts {
                        p.life = 0.0;
                    }
                    let shards = self.game.shards;
                    self.scatter(shards);
                    self.scatter3();
                    let g = &mut self.game;
                    g.drawn = 0;
                    (g.nwaves, g.swim, g.cold, g.push, g.on_ice, g.train, g.path_n, g.whale, g.girl, g.noise) = (0, 0, 0.0, ZERO, 0, 0, 0, 0, 0, 0.0);
                    (g.hush, g.hush_to, g.hush_y, g.hush_y_to, g.hush_d, g.hush_d_speed) = (0.0, 0.0, -90.0, -90.0, -9999.0, 0.0);
                    (g.tell, g.beacons, g.tower) = (0, 15, 1.0);
                    if n == 0 {
                        self.relight(self.game.chapter);
                        self.color(0.0, 200.0, 460.0);
                    }
                }
                true
            }
            C::Put(group, kind, look, on, places) => {
                self.hide(group);
                for (k, q) in places.iter().enumerate() {
                    let mut p = spot(self, q);
                    if matches!(kind, kind::MIRROR | kind::SOURCE | kind::TARGET) {
                        p = self.on_ground(q[0], q[2]);
                    }
                    let i = self.thing(kind, group, p);
                    let e = &mut self.game.ents[i];
                    (e.on, e.id, e.state) = (on, k as u32, look);
                    if kind == kind::MIRROR {
                        // Tens tell how it has to stand, and ones how it stands.
                        let code = q[1] as i32 as u32;
                        (e.b, e.state) = ((code / 10) as i32 as f32, code % 10);
                        e.yaw = e.state as f32 * PI * 0.25;
                    } else if kind == kind::SOURCE {
                        (e.on, e.yaw) = (1, q[1]);
                    } else if kind == kind::DECOR || kind == kind::SWITCH {
                        e.yaw = q[0] * 1.7;
                    }
                }
                true
            }
            C::Shades(group, list) => {
                self.hide(group);
                for q in list {
                    self.shade_at(group, q[0], q[1], q[2], q[3]);
                }
                true
            }
            C::Npc(group, who, x, z, yaw, _) => {
                let p = self.on_ground(x, z);
                let i = self.thing(kind::NPC, group, p);
                let e = &mut self.game.ents[i];
                (e.id, e.yaw, e.state) = (self.game.pc as u32, yaw, who as u32);
                true
            }
            C::Spot(group, look, x, z, yaw, _, _) => {
                let mut p = self.on_ground(x, z);
                if self.level.realm == 0 && self.game.pl.p.y > 50.0 && abs(x) < 9.0 {
                    p.y = TOWER_TOP;
                }
                let i = self.thing(kind::SPOT, group, p);
                let e = &mut self.game.ents[i];
                (e.id, e.yaw, e.state) = (self.game.pc as u32, yaw, look);
                true
            }
            C::Drafts(group, list) => {
                self.hide(group);
                for q in list {
                    let i = self.thing(kind::DRAFT, group, v3(q[0], q[1], q[2]));
                    (self.game.ents[i].on, self.game.ents[i].a, self.game.ents[i].b) = (1, q[3], q[4]);
                }
                true
            }
            C::Air(swim, cold, x, z) => {
                let g = &mut self.game;
                (g.swim, g.cold, g.push) = (swim, cold, v3(x, 0.0, z));
                true
            }
            C::Run(id, _) => {
                if fresh {
                    let g = &mut self.game;
                    (g.sp, g.sp_t, g.sp_n, g.sp_k, g.sp_a, g.sp_b, g.sp_x) = (id, 0.0, 0, 0, 0.0, 0.0, [0.0; 24]);
                }
                self.game.sp_t += self.game.dt;
                self.game.hud[3] = -1.0;
                let done = self.play2(id, fresh);
                if done {
                    (self.game.sp, self.game.tip) = (0, 0);
                    (self.game.hud[3], self.game.hud[8]) = (-1.0, 0.0);
                    self.hide(SPARE);
                    self.hide(OWN);
                }
                done
            }
            C::Pick(a, b, right, _) => {
                if fresh {
                    self.text(ui::PICK_A, a);
                    self.text(ui::PICK_B, b);
                    self.game.sp_k = 0;
                    self.game.locked = 1;
                }
                if self.game.sp_k == 1 {
                    // The lines after the wrong answer are over: ask again.
                    self.game.sp_k = 0;
                    self.game.step_t = 0.0;
                    self.game.locked = 1;
                }
                self.game.tip = if right == 0 { tip::LEFT } else { tip::RIGHT };
                let ready = self.game.step_t > 0.4;
                self.game.hud[18] = if ready { 1.0 } else { 0.0 };
                let down = self.game.down;
                if ready && down & (btn::LEFT | btn::RIGHT) != 0 {
                    self.game.hud[18] = 0.0;
                    self.game.tip = 0;
                    let said = if down & btn::RIGHT != 0 { 1 } else { 0 };
                    if said == right {
                        self.sound(snd::TWINKLE);
                        return true;
                    }
                    self.sound(snd::FAIL);
                    self.game.sp_k = 1;
                    self.game.talk = 20;
                    (self.game.talk_a, self.game.talk_i) = (self.game.pc as u32, 0);
                }
                false
            }
            C::Train(x, z, yaw, v, up) => {
                let p = self.on_ground(x, z);
                let g = &mut self.game;
                if g.train == 0 || v == 0.0 {
                    g.train_p = v3(x, p.y + up, z);
                    g.train_yaw = yaw;
                    g.train_v = v;
                }
                g.train = if v == 0.0 { 1 } else { 2 };
                g.sp_x[23] = v;
                true
            }
            C::TrainGone => {
                self.game.train = 0;
                true
            }
            C::Little(mode, x, z, yaw, look) => {
                let g = &mut self.game;
                (g.ttori, g.ttori_look) = (mode, look);
                if mode == 2 {
                    let p = if g.pl.p.y > 30.0 && self.level.realm == 5 && x * x + (z - 268.0) * (z - 268.0) < 60.0 { v3(x, g.pl.p.y, z) } else { self.on_ground(x, z) };
                    let g = &mut self.game;
                    (g.ttori_p, g.ttori_yaw) = (p, yaw);
                } else if mode == 1 && (g.ttori_p - g.pl.p).len() > 12.0 {
                    g.ttori_p = g.pl.p;
                }
                true
            }
            C::Static(k, x, up, z) => {
                let g = &mut self.game;
                (g.noise, g.noise_p) = (k, v3(x, up, z));
                true
            }
            C::Nameless(k) => {
                self.game.nameless = k;
                true
            }
            C::Light(group, on) => {
                for i in 0..MAX_ENTS {
                    if self.game.ents[i].group == group {
                        self.game.ents[i].on = on;
                    }
                }
                true
            }
            C::Tell(_) => {
                (self.game.tell, self.game.tell_t) = (self.game.pc as u32 + 1, 0.0);
                true
            }
            C::Whale(kind, x, y, z, yaw) => {
                let g = &mut self.game;
                (g.whale, g.whale_p, g.whale_yaw, g.whale_roll) = (kind, v3(x, y, z), yaw, 0.0);
                true
            }
            C::WhaleGone => {
                self.game.whale = 0;
                true
            }
            C::Perch(x, y, z, yaw) => {
                let p = v3(x, y, z);
                let g = &mut self.game;
                (g.pl.p, g.pl.v, g.pl.yaw, g.cam_yaw, g.pl.grounded, g.pl.gliding) = (p, ZERO, yaw, yaw, 1, 0);
                (g.cam_p, g.pl.safe, g.check, g.check_yaw, g.mongi_p, g.perch) = (ZERO, p, p, yaw, p + UP * 1.5, p);
                for s in &mut g.pose.scarf {
                    *s = p + UP * 0.7;
                }
                true
            }
            C::Flash => {
                self.game.flash = 1.0;
                self.game.fx.flare = 1.0;
                self.shock(self.game.cam_at, 16.0, 0.9, 0.9);
                self.sound(snd::RUMBLE);
                true
            }
            C::Open(tag, gone) => {
                for s in &mut self.level.solids[..self.level.ns] {
                    if s.tag == tag {
                        s.state = if gone != 0 { -1.0 } else { 0.0 };
                    }
                }
                true
            }
            _ => self.command3(c, fresh),
        }
    }

    /// Seeds and scraps of memory in the new worlds.
    pub fn scatter2(&mut self, shards: u32) {
        for i in 0..self.level.nseeds {
            let s = self.level.seeds[i];
            let p = self.uncovered(spot(self, &s));
            self.thing(kind::SEED, 200, p);
        }
        for (k, (realm, x, up, z)) in SHARDS2_AT.iter().enumerate() {
            if *realm == self.level.realm && shards >> (k + 12) & 1 == 0 {
                let p = self.on_ground(*x, *z) + UP * *up;
                let i = self.thing(kind::SHARD, 201, p);
                self.game.ents[i].id = 12 + k as u32;
            }
        }
    }

    pub fn verb2(&self, e: &Ent) -> &'static str {
        match e.kind {
            kind::NPC => match cmd(e.id as usize) { Some(C::Npc(_, _, _, _, _, t)) if !t.is_empty() => "이야기하기", _ => "" },
            kind::SPOT if e.group == 194 => "",
            kind::SPOT if e.on == 0 => match cmd(e.id as usize) { Some(C::Spot(_, _, _, _, _, v, _)) => v, _ => "" },
            kind::FIRE if e.on == 0 && e.group != OWN => "불 나눠 주기",
            kind::SWITCH if self.game.sp == sp::LAMPS => "스위치 누르기",
            kind::BIGLAMP if e.on == 0 => "둘이 함께 불 붙이기",
            kind::CRITTER | kind::SHEEP | kind::PLOT => self.verb3(e),
            _ => "",
        }
    }
    pub fn use2(&mut self, i: usize) {
        let e = self.game.ents[i];
        match e.kind {
            kind::CRITTER | kind::SHEEP | kind::PLOT => self.use3(i),
            kind::NPC | kind::SPOT => {
                self.game.ents[i].on = 1;
                if e.kind == kind::NPC {
                    let d = self.game.pl.p - e.p;
                    self.game.ents[i].yaw = atan2(d.x, d.z);
                } else {
                    self.sound(snd::TWINKLE);
                    self.burst(e.p + UP, 12, 2.4, 0xffe0a0, 0.2);
                }
                if e.kind == kind::SPOT && e.state & 0xffff == crate::models::id::LANTERN as u32 {
                    self.sound(39);
                }
                let empty = match cmd(e.id as usize) { Some(C::Spot(_, _, _, _, _, _, t)) => t.is_empty(), _ => false };
                if !empty {
                    self.game.talk = 20;
                    (self.game.talk_a, self.game.talk_i) = (e.id, 0);
                }
            }
            kind::FIRE | kind::BIGLAMP => {
                self.game.ents[i].on = 1;
                self.sound(snd::LIGHT);
                self.burst(e.p + UP * 0.6, 26, 3.4, 0xffb060, 0.24);
                self.game.check = self.game.pl.p;
                self.game.check_yaw = self.game.cam_yaw;
            }
            _ => {
                // A switch turns its neighbours too.
                self.sound(snd::CLICK);
                let n = self.game.ents.iter().filter(|o| o.kind == kind::SWITCH && o.group == e.group).count() as u32;
                for o in &mut self.game.ents {
                    if o.kind == kind::SWITCH && o.group == e.group && (o.id == e.id || (o.id + 1) % n == e.id || (e.id + 1) % n == o.id) {
                        o.on ^= 1;
                        o.t = 1.0;
                    }
                }
            }
        }
    }
    pub fn update_orb(&mut self, i: usize, me: V3) {
        let e = self.game.ents[i];
        if e.on == 0 && self.game.locked == 0 && (e.p - me - UP * 0.7).len() < 1.7 {
            self.game.ents[i].on = 1;
            self.sound(if e.state >> 16 != 0 { snd::THREAD } else { snd::ITEM });
            self.burst(e.p, 22, 3.0, 0xffe6a0, 0.22);
            if self.level.realm == 2 && e.state & 0xffff == id::BIRD as u32 {
                if self.game.crew == 0 {
                    self.game.steps = [me; 40];
                }
                self.game.crew = (self.game.crew + 1).min(6);
            }
            if self.level.realm == 9 && e.state & 0xffff == id::BULB as u32 {
                // Fireflies stay with whoever is kind to them.
                self.game.crew = (self.game.crew + 1).min(6);
            }
            if e.state & 0xffff == id::JELLY as u32 {
                // A lost jellyfish follows the light on the robot's head from now on.
                if self.game.crew == 0 {
                    self.game.steps = [me; 40];
                }
                self.game.crew = (self.game.crew + 1).min(5);
            }
        }
    }

    /// Places of the scene that runs.
    pub fn course(&self) -> &'static [[f32; 4]] {
        match cmd(self.game.pc) { Some(C::Run(_, l)) => l, _ => &[] }
    }

    /// The little one, the train, and whatever moves by itself.
    pub fn partner(&mut self) {
        let dt = self.game.dt;
        if self.game.tell != 0 {
            // Whoever was quick is spoken to already: a late call must not take the place of that line.
            if self.game.talk != 0 || matches!(cmd(self.game.pc), Some(C::Say(..) | C::Pick(..))) {
                self.game.tell = 0;
            }
            let t = self.game.tell_t;
            self.game.tell_t = t + dt;
            if let Some(C::Tell(list)) = cmd((self.game.tell as usize).wrapping_sub(1)) {
                for (when, who, look, s, secs) in *list {
                    if t <= *when && t + dt > *when {
                        self.shout(*who, *look, s, *secs);
                    }
                }
            }
        }
        let g = &mut self.game;
        g.flash = max(g.flash - dt * 1.8, 0.0);
        if g.train == 2 {
            g.train_v = ease(g.train_v, g.sp_x[23], 0.5, dt);
            g.train_p = g.train_p + v3(sin(g.train_yaw), 0.0, cos(g.train_yaw)) * (g.train_v * dt);
        }
        let parked = g.train == 1;
        if self.level.realm != 0 {
            for s in &mut self.level.solids[..self.level.ns] {
                if s.tag == TRAIN_TAG {
                    s.state = if parked { 0.0 } else { -1.0 };
                }
            }
        }
        let g = &self.game;
        if g.ttori == 1 && g.sp != sp::DASH {
            // A little behind and to the right, out of the camera's way.
            let (s, c) = (sin(g.cam_yaw), cos(g.cam_yaw));
            let goal = g.pl.p + v3(c * 1.35 - s * 0.35, 0.0, -s * 1.35 - c * 0.35);
            let d = v3(goal.x - g.ttori_p.x, 0.0, goal.z - g.ttori_p.z);
            let far = d.flat();
            let step = if far > 0.35 { min((far - 0.3) * 4.5, 13.0) * dt } else { 0.0 };
            let mut p = g.ttori_p + d.norm() * step;
            let floor = self.floor(v3(p.x, max(g.pl.p.y, p.y) + 0.6, p.z), 0.6).0;
            let y = if g.pl.grounded != 0 && floor > g.pl.p.y - 3.0 { floor } else { g.pl.p.y };
            p.y = ease(p.y, y, 9.0, dt);
            let g = &mut self.game;
            if step > 0.001 {
                g.ttori_yaw += turn(g.ttori_yaw, atan2(d.x, d.z)) * (1.0 - exp_neg(9.0 * dt));
            }
            if (g.ttori_p - g.pl.p).len() > 20.0 {
                p = g.pl.p;
            }
            let v = (p - g.ttori_p).flat() / max(dt, 0.001);
            g.pose2.run = ease(g.pose2.run, sat(v / 5.0), 10.0, dt);
            g.pose2.phase += v * dt * 1.9;
            g.pose2.air = ease(g.pose2.air, if g.pl.grounded != 0 { 0.0 } else { 1.0 }, 9.0, dt);
            g.ttori_p = p;
        } else if self.game.ttori != 0 {
            let q = &mut self.game.pose2;
            (q.run, q.air) = (ease(q.run, 0.0, 9.0, dt), ease(q.air, 0.0, 9.0, dt));
        }
        let g = &mut self.game;
        let (time, talks) = (g.time, g.line_who == Who::Ttori as u32 && g.texts[ui::LINE].len > 0);
        let q = &mut g.pose2;
        (q.p, q.yaw, q.squash) = (g.ttori_p, g.ttori_yaw, 1.0 + 0.02 * sin(time * 2.6));
        q.lean = q.run * 0.22;
        q.look = if talks && g.line_look != 0 { g.line_look } else { g.ttori_look };
        q.open = if fract(time * 0.31 + 0.3) < 0.035 { 0.0 } else { 1.0 };
        q.gaze_x = 0.5 * sin(time * 0.5 + 2.0) * (1.0 - q.run);
        q.gaze_y = 0.2 * sin(time * 0.7);
        q.light = if g.noise > 0.0 && g.ttori == 2 { 0.1 } else { 1.0 };
        q.nod = ease(q.nod, if talks { 0.08 * sin(time * 9.0) } else { 0.0 }, 10.0, dt);
        // The mast's steps hang on springs of their own, and carry whoever stands on them.
        if self.level.realm == 5 {
            let y = self.level.nodes[0][1].min(0.0) + 6.0;
            let (now, before) = (self.game.time, self.game.time - dt);
            let tag = self.game.pl.on_tag;
            let base = self.on_ground(MAST.x, MAST.z).y;
            let _ = y;
            for s in &mut self.level.solids[..self.level.ns] {
                if s.tag >= LIFT && s.tag < LIFT + MAST_STEPS {
                    let k = s.tag - LIFT;
                    let q = mast_step(k, now);
                    s.p = v3(MAST.x + q.x, base + q.y - 0.7, MAST.z + q.z);
                    if tag == s.tag && self.game.pl.grounded != 0 {
                        self.game.pl.p = self.game.pl.p + (q - mast_step(k, before));
                    }
                }
            }
        }
    }

    /// What a scene of the second part does after the light went out.
    pub fn retry2(&mut self) {
        if self.game.sp >= 40 {
            self.retry3();
        }
        let g = &mut self.game;
        (g.push, g.swim) = (ZERO, g.swim);
        match g.sp {
            sp::COURSE | sp::FLEDGE => {
                (g.sp_n, g.sp_t) = (0, 0.0);
                for e in &mut g.ents {
                    if e.kind == kind::RING {
                        e.on = 0;
                    }
                }
            }
            sp::GUARD => {
                (g.sp_t, g.sp_a, g.sp_n) = (0.0, 0.0, 0);
                for e in &mut g.ents {
                    if matches!(e.kind, kind::LANTERN | kind::FIRE) {
                        e.on = 1;
                    }
                }
                self.hide(SPARE);
            }
            sp::DASH => {
                // Back to a quiet stretch before the last thing that hit.
                g.sp_t = max(g.sp_t - 5.0, 0.5);
                g.sp_x = [0.0; 24];
            }
            sp::RUSH => {
                g.sp_a = 0.0;
            }
            sp::CHASE => {
                (g.sp_a, g.sp_t) = (max(g.sp_b - 26.0, 0.0), 0.0);
            }
            sp::STATIC | sp::LIFT => {
                for k in 0..20 {
                    g.sp_x[k] = 0.0;
                }
                if g.hush_to > 0.0 {
                    g.hush_y = g.check.y - 12.0;
                }
            }
            sp::CARRY => {
                g.sp_k = 0;
            }
            _ => {
                if g.hush_d > -900.0 {
                    let back = g.hush_n.dot(g.pl.p) - 24.0;
                    g.hush_d = min(g.hush_d, back);
                }
                if g.hush_y > g.pl.p.y - 2.0 {
                    g.hush_y = g.pl.p.y - 14.0;
                }
            }
        }
    }

    pub fn play2(&mut self, id: u32, fresh: bool) -> bool {
        match id {
            sp::DASH => self.play_dash(fresh),
            sp::SIGNAL => self.play_signal(fresh),
            sp::COURSE | sp::FLEDGE => self.play_course(fresh),
            sp::CARRY => self.play_carry(fresh),
            sp::GUARD => self.play_guard(fresh),
            sp::STORM => self.play_storm(fresh),
            sp::FLIP => self.play_flip(fresh),
            sp::WOODS => self.play_woods(fresh),
            sp::DANCE => self.play_dance(fresh),
            sp::EYE => self.play_eye(fresh),
            sp::LAMPS => self.play_lamps(fresh),
            sp::RUSH => self.play_rush(fresh),
            sp::LIFT => self.play_lift(fresh),
            sp::STATIC => self.play_static(fresh),
            sp::LETTERS => self.play_letters(fresh),
            sp::LINK => self.play_link(fresh),
            sp::CHASE => self.play_chase(fresh),
            sp::TAG => self.play_tag2(fresh),
            sp::SIMON => self.play_simon(fresh),
            sp::MIRROR => self.play_mirror(),
            40.. => self.play3(id, fresh),
            _ => self.play_roll(fresh),
        }
    }

    /// Looks for a place with nothing but the strength of the signal to go by.
    fn play_signal(&mut self, _fresh: bool) -> bool {
        let q = self.course()[0];
        let to = self.on_ground(q[0], q[1]);
        let far = (to - self.game.pl.p).flat();
        let near = sat(1.0 - far / 70.0);
        self.game.hud[3] = near * near;
        self.guide(to);
        // The marker helps only after a while.
        self.game.has_hint = if self.game.sp_t > 50.0 { 1 } else { 2 };
        self.game.sp_a += self.game.dt * mix(0.7, 5.0, near * near);
        if self.game.sp_a > 1.0 {
            self.game.sp_a = 0.0;
            self.sound(snd::CLICK);
        }
        if far < q[2] {
            self.sound(snd::FOUND);
            self.burst(to + UP * 1.2, 26, 3.4, 0x9ffbe8, 0.22);
            return true;
        }
        false
    }

    /// Rings or gates in a row, against the clock.
    /// Sets the player down at a ring that was already passed, on the way to the next.
    pub fn back_to_ring(&mut self, from: V3, to: V3, cost: f32) {
        self.caught(from + UP * 0.4, cost);
        let d = (to - from).norm();
        let g = &mut self.game;
        (g.pl.v, g.pl.tired, g.pl.hold) = (d * 7.0 + UP * 2.0, 0, 0.0);
        g.pl.yaw = atan2(d.x, d.z);
        g.cam_yaw = g.pl.yaw;
    }
    fn play_course(&mut self, fresh: bool) -> bool {
        let list = self.course();
        let n = list.len();
        if fresh {
            for (k, q) in list.iter().enumerate() {
                let p = if q[3] == 1.0 { self.on_ground(q[0], q[2]) + UP * 1.3 } else { v3(q[0], q[1], q[2]) };
                let (a, b) = (list[if k > 0 { k - 1 } else { 0 }], list[(k + 1).min(n - 1)]);
                let i = self.thing(kind::RING, OWN, p);
                (self.game.ents[i].id, self.game.ents[i].yaw) = (k as u32, atan2(b[0] - a[0], b[2] - a[2]));
            }
        }
        let got = self.pass_rings(OWN) as usize;
        self.mail(got);
        if got >= n {
            return true;
        }
        let mut long = 0.0;
        for k in 1..n {
            let (a, b) = (list[k - 1], list[k]);
            long += (v3(a[0], a[1], a[2]) - v3(b[0], b[1], b[2])).len();
        }
        let limit = 12.0 + long / if self.game.swim == 1 { 3.0 } else { 4.6 };
        if got == 0 {
            self.game.sp_t = 0.0;
        } else {
            self.game.hud[3] = sat(1.0 - self.game.sp_t / limit);
        }
        self.game.hud[7] = got as i32 as f32;
        self.game.hud[8] = n as i32 as f32;
        let e = self.game.ents.iter().find(|e| e.kind == kind::RING && e.group == OWN && e.id == got as u32).map(|e| e.p);
        let to = e.unwrap_or(self.game.pl.p);
        let p = self.game.pl.p;
        let mut hint = to;
        if to.y > p.y + 3.0 && self.game.swim != 1 {
            // Rising air on the way does the lifting.
            let mut best = 40.0;
            for e in &self.game.ents {
                let d = (e.p - to).flat();
                if e.kind == kind::DRAFT && d < best && e.b > to.y - 4.0 {
                    best = d;
                    hint = v3(e.p.x, to.y + 1.0, e.p.z);
                }
            }
        }
        let lifted = (hint - to).flat() > 0.5 && (hint - p).flat() < 45.0;
        if got == 0 && !lifted {
            self.guide(hint);
        } else {
            (self.game.hint, self.game.has_hint) = (hint, 1);
        }
        if got > 0 && self.game.down_t <= 0.0 {
            // Too low for the next ring, and no wind in reach that could help.
            let low = list[got][3] != 1.0 && self.game.swim != 1 && p.y < to.y - 9.0 && !self.game.ents.iter().any(|e| e.kind == kind::DRAFT && (e.p - p).flat() < 40.0 && p.y > e.p.y - 6.0 && e.b > to.y - 4.0);
            self.game.sp_x[4] = if low { self.game.sp_x[4] + self.game.dt } else { 0.0 };
            let late = self.game.sp_t > limit;
            if late || self.game.sp_x[4] > 0.5 {
                // Back in the air at the last ring, or three rings back when the time has run out.
                let k = if late { got.saturating_sub(3).max(1) } else { got };
                for e in &mut self.game.ents {
                    if e.kind == kind::RING && e.group == OWN && e.id >= k as u32 {
                        e.on = 0;
                    }
                }
                self.game.sp_n = k as u32;
                if late {
                    self.game.sp_t = limit * (k as i32 as f32) / (n as i32 as f32) * 0.7;
                }
                self.game.sp_x[4] = 0.0;
                let from = self.game.ents.iter().find(|e| e.kind == kind::RING && e.group == OWN && e.id == k as u32 - 1).map_or(p, |e| e.p);
                self.back_to_ring(from, v3(list[k][0], from.y, list[k][2]), if late { 20.0 } else { 6.0 });
                if late {
                    self.text(ui::TOAST, "길을 놓쳤다. 다시!");
                }
            }
        }
        false
    }

    /// Carries a flame from fire to fire. Wind blows it out unless one shields it.
    fn play_carry(&mut self, fresh: bool) -> bool {
        let list = self.course();
        if fresh {
            for (k, q) in list.iter().enumerate() {
                let p = self.on_ground(q[0], q[1]);
                let i = self.thing(kind::FIRE, OWN, p);
                (self.game.ents[i].id, self.game.ents[i].on) = (k as u32, (k == 0) as u32);
            }
        }
        let dt = self.game.dt;
        let p = self.game.pl.p;
        let next = self.game.sp_n as usize + 1;
        let place = |w: &World, k: usize| w.on_ground(list[k][0], list[k][1]);
        let source = place(self, next - 1);
        // 9.5 seconds from gust to gust, of which the last 2.6 blow.
        let t = self.game.sp_t % 9.5;
        let warn = t > 5.4 && t <= 6.9;
        let gust = t > 6.9;
        self.game.sp_x[0] = ease(self.game.sp_x[0], if gust { 1.0 } else if warn { 0.3 } else { 0.0 }, 5.0, dt);
        if t > 5.4 && t - dt <= 5.4 {
            self.sound(snd::GLIDE);
            self.shout(Who::Mongi, 0, "바람 온다! 불을 낮춰서 감싸!", 2.0);
        }
        self.game.tip = if (warn || gust) && self.game.sp_k == 1 { tip::DIM } else { 0 };
        // On narrow stairs it only tugs.
        self.game.push = if gust { v3(-2.2, 0.0, 0.6) * if self.level.realm == 10 { 0.3 } else { 1.0 } } else { ZERO };
        self.game.hud[7] = self.game.sp_n as i32 as f32;
        self.game.hud[8] = (list.len() - 1) as i32 as f32;
        if self.game.sp_k == 0 {
            self.guide(source);
            if (p - source).flat() < 2.4 {
                (self.game.sp_k, self.game.sp_a) = (1, 1.0);
                self.sound(snd::LIGHT);
                self.game.check = p;
            }
            return false;
        }
        let covered = self.game.pl.dim > 0.4;
        self.game.sp_a -= dt * if gust && !covered { if self.level.realm == 10 { 0.16 } else { 0.45 } } else { list[next][2] };
        self.game.hud[3] = sat(self.game.sp_a);
        let to = place(self, next);
        self.guide(to);
        if self.game.sp_a <= 0.0 {
            self.game.sp_k = 0;
            self.sound(snd::OUT);
            self.text(ui::TOAST, "불씨가 꺼졌다. 앞의 모닥불에서 다시!");
            return false;
        }
        if (p - to).flat() < 2.4 && abs(p.y - to.y) < 3.0 {
            for e in &mut self.game.ents {
                if e.group == OWN && e.kind == kind::FIRE && e.id == next as u32 {
                    e.on = 1;
                }
            }
            self.burst(to + UP * 0.6, 34, 4.0, 0xffb060, 0.26);
            self.sound(snd::LIGHT);
            (self.game.sp_n, self.game.sp_a) = (next as u32, 1.0);
            self.game.pl.light = 100.0;
            if next + 1 >= list.len() {
                self.game.push = ZERO;
                return true;
            }
        }
        false
    }

    /// Keeps lights alive while shades come from all sides.
    fn play_guard(&mut self, _fresh: bool) -> bool {
        let q = self.course()[0];
        let dt = self.game.dt;
        let t = self.game.sp_t;
        let (mut on, mut all) = (0, 0);
        for e in &self.game.ents {
            if matches!(e.kind, kind::LANTERN | kind::FIRE) && (e.p - v3(q[0], e.p.y, q[1])).flat() < q[2] {
                all += 1;
                on += (e.on != 0) as u32;
            }
        }
        let shades = self.game.ents.iter().filter(|e| e.group == SPARE && e.state != 9).count();
        let want = if t < 2.0 { 0 } else { 3 + (t * 0.05) as i32 as usize };
        if shades < want.min(6) && self.game.rng.f() < dt * 1.3 {
            let a = self.game.rng.range(0.0, TAU);
            self.spare_shade(q[0] + sin(a) * (q[2] + 5.0), q[1] + cos(a) * (q[2] + 5.0), 0.0);
        }
        self.game.sp_a += dt / q[3] * if all > 0 { (0.4 + 0.6 * on as i32 as f32 / all as i32 as f32) * (on > 0) as i32 as f32 } else { 1.0 };
        self.game.hud[3] = sat(self.game.sp_a);
        let me = self.game.pl.p;
        let mut best = 1e9;
        let mut to = self.on_ground(q[0], q[1] - 4.0);
        for e in &self.game.ents {
            let d = (e.p - me).len();
            if matches!(e.kind, kind::LANTERN | kind::FIRE) && e.on == 0 && (e.p - v3(q[0], e.p.y, q[1])).flat() < q[2] && d * 0.6 < best {
                (best, to) = (d * 0.6, e.p);
            }
            if e.kind == kind::SHADE && e.state != 9 && d < best {
                (best, to) = (d, e.p);
            }
        }
        (self.game.hint, self.game.has_hint) = (to, 1);
        // The little one helps with a wave of its own.
        if self.game.ttori == 1 {
            self.game.sp_b += dt;
            if self.game.sp_b > 5.0 {
                let at = self.game.ttori_p;
                for i in 0..MAX_ENTS {
                    let e = self.game.ents[i];
                    if e.kind == kind::SHADE && e.state != 9 && (e.p - at).flat() < 6.5 && self.game.sp_b > 5.0 {
                        self.game.sp_b = 0.0;
                        (self.game.ents[i].on, self.game.ents[i].state, self.game.ents[i].t) = (1, 9, 9.0);
                        self.sound(snd::POOF);
                        self.burst(e.p + UP, 26, 4.0, 0xfff0a0, 0.24);
                        self.burst(at + UP * 1.2, 14, 5.0, 0xffe27a, 0.2);
                    }
                }
            }
        }
        if on == 0 && all > 0 && self.game.down_t <= 0.0 {
            self.text(ui::TOAST, "모든 불이 꺼졌다. 다시!");
            self.game.pl.light = 0.0;
        }
        if self.game.sp_a >= 1.0 {
            self.melt();
            for e in &mut self.game.ents {
                if matches!(e.kind, kind::LANTERN | kind::FIRE) {
                    e.on = 1;
                }
            }
            return true;
        }
        false
    }

    /// From rock to rock through a storm of sand.
    fn play_storm(&mut self, _fresh: bool) -> bool {
        let list = self.course();
        let dt = self.game.dt;
        let p = self.game.pl.p;
        let t = self.game.sp_t % 11.0;
        let (warn, gust) = (t > 5.6 && t <= 7.4, t > 7.4);
        self.game.sp_x[0] = ease(self.game.sp_x[0], if gust { 1.0 } else if warn { 0.35 } else { 0.0 }, 3.0, dt);
        if t > 5.6 && t - dt <= 5.6 {
            self.sound(snd::RUMBLE);
            self.shout(Who::Mongi, 0, "모래바람이다! 바위 뒤로!", 2.2);
        }
        let mut near = (1e9, p);
        for q in STORM_ROCKS {
            let r = self.on_ground(q[0], q[1]);
            let d = (r - p).flat();
            if d < near.0 {
                near = (d, r);
            }
        }
        let safe = near.0 < 5.2;
        if gust && !safe && self.game.down_t <= 0.0 {
            self.game.push = v3(6.0, 0.0, -1.5);
            self.game.pl.light -= 26.0 * dt;
        } else {
            self.game.push = ZERO;
        }
        while (self.game.sp_n as usize) + 1 < list.len() && (p - self.on_ground(list[self.game.sp_n as usize][0], list[self.game.sp_n as usize][1])).flat() < 5.5 {
            self.game.sp_n += 1;
            self.game.check = p;
            self.game.check_yaw = self.game.cam_yaw;
        }
        let n = self.game.sp_n as usize;
        let goal = self.on_ground(list[n][0], list[n][1]);
        self.game.tip = 0;
        if (warn || gust) && near.0 < 16.0 {
            self.guide(near.1);
            if safe {
                self.game.tip = tip::STAY;
            }
        } else {
            self.guide(goal);
        }
        self.game.has_hint = 1;
        if n + 1 == list.len() && (p - goal).flat() < 5.0 {
            self.game.push = ZERO;
            return true;
        }
        false
    }

    /// Every jump turns the sand around, and one set of stones takes the place of the other.
    fn play_flip(&mut self, fresh: bool) -> bool {
        let q = self.course()[0];
        if fresh {
            self.game.flip = 1;
            self.game.sp_n = 0;
        }
        let up = self.game.pl.grounded == 0 && self.game.sp_n != 0 && self.game.pl.v.y > 7.0;
        if up {
            self.game.flip ^= 1;
            self.sound(snd::CLICK);
            self.game.sp_a = 1.0;
        }
        self.game.sp_n = self.game.pl.grounded;
        self.game.sp_a = max(self.game.sp_a - self.game.dt * 2.0, 0.0);
        let flip = self.game.flip;
        for s in &mut self.level.solids[..self.level.ns] {
            if s.tag == FLIP_A || s.tag == FLIP_B {
                s.state = if s.tag - FLIP_A == flip { 0.0 } else { -1.0 };
            }
        }
        let to = self.on_ground(q[0], q[1]);
        let p = self.game.pl.p;
        self.guide(to);
        // Whether the next stone will be there after a jump.
        let h = self.game.hint;
        let next = self.level.solids[..self.level.ns].iter().find(|s| (s.tag == FLIP_A || s.tag == FLIP_B) && (s.p - h).flat() < 0.5).map(|s| s.tag - FLIP_A);
        self.game.tip = match next { Some(k) if k == flip && self.game.pl.grounded != 0 && self.game.pl.on_tag == 0 => tip::JUMP | tip::STAY, _ => 0 };
        (p - to).flat() < q[2] && abs(p.y - to.y) < 4.0
    }

    /// Three arches, of which one leads on. A riddle tells which.
    fn play_woods(&mut self, fresh: bool) -> bool {
        const RIGHT: [usize; 6] = [2, 0, 1, 2, 0, 3];
        const SAID: [&str; 6] = ["표지판: '웃는 호박을 따라가라'", "표지판: '꺼진 등불만이 참말을 한다'", "표지판: '유령이 등 돌린 문으로'", "표지판: '노래가 새어 나오는 문으로'", "표지판: '아무도 없는 문으로'", "표지판: '이름을 잃은 자는, 온 길로 돌아가라'"];
        let n = self.game.sp_n as usize;
        if fresh || self.game.sp_k == 1 {
            self.game.sp_k = 0;
            self.text(ui::GOAL, SAID[n.min(5)]);
        }
        let mid = v3(0.0, 0.0, 128.0);
        let p = self.game.pl.p;
        if (p - mid).flat() > 31.0 {
            // Outside of the woods altogether: first the way back in.
            let to = self.on_ground(0.0, 116.0);
            self.guide(to);
            return false;
        }
        let right = RIGHT[n.min(5)];
        let place = |k: usize| if k < 3 { v3(WOOD_GATES[k][0] * 1.12, 0.0, 128.0 + (WOOD_GATES[k][1] - 128.0) * 1.12) } else { v3(0.0, 0.0, 106.5) };
        let to = place(right);
        self.game.hint = self.on_ground(to.x, to.z);
        self.game.has_hint = if self.game.sp_a >= 2.0 { 1 } else { 2 };
        self.game.hud[7] = n as i32 as f32;
        self.game.hud[8] = 6.0;
        if n == 3 && (self.game.sp_t * 0.8) as i32 != ((self.game.sp_t - self.game.dt) * 0.8) as i32 {
            let q = self.on_ground(to.x, to.z) + UP * 2.0;
            self.part(spr::NOTE, q, v3(-to.x * 0.04, 0.9, -0.6), 2.2, 0.5, 0xffe27a);
            let d = (q - p).flat();
            if d < 16.0 {
                self.sound(snd::NOTE + LULLABY[(self.game.sp_t * 0.8) as i32 as usize % 5]);
            }
        }
        let mut through = 9;
        for k in 0..4 {
            let g = place(k);
            let (a, b) = (v3(g.x - mid.x, 0.0, g.z - mid.z), v3(p.x - mid.x, 0.0, p.z - mid.z));
            if (g - v3(p.x, 0.0, p.z)).flat() < 2.6 && b.flat() > a.flat() - 0.5 && (k < 3 || n == 5) {
                through = k;
            }
        }
        if through == 9 || self.game.locked != 0 {
            return false;
        }
        self.game.flash = 0.7;
        self.sound(snd::VANISH);
        if through == right {
            self.game.sp_n += 1;
            self.game.sp_a = 0.0;
            if self.game.sp_n >= 6 {
                return true;
            }
            self.text(ui::TOAST, ["숲이 한 걸음 물러섰다", "나무들이 수군거린다", "누가 등 뒤에서 웃었다", "길이 조금 넓어졌다", "안개가 걷힌다"][n.min(4)]);
        } else {
            self.game.sp_a += 1.0;
            self.game.pl.light = max(self.game.pl.light - 12.0, 15.0);
            self.text(ui::TOAST, "같은 곳으로 돌아왔다. 숲이 키득거린다");
            self.sound(snd::FAIL);
        }
        self.game.sp_k = 1;
        let yaw = self.game.cam_yaw;
        self.place(0.0, 118.0, 0.0);
        self.game.cam_yaw = yaw * 0.0;
        false
    }

    /// The tile that is lit at a beat, and when the beat falls.
    pub fn dance_tile(n: u32) -> (i32, i32) {
        const STEPS: [u8; 32] = [4, 5, 4, 3, 4, 1, 4, 7, 6, 3, 0, 1, 2, 5, 8, 7, 4, 3, 6, 7, 8, 5, 4, 1, 0, 3, 4, 5, 2, 1, 4, 4];
        let k = STEPS[n as usize % 32] as i32;
        (k % 3 - 1, k / 3 - 1)
    }
    fn play_dance(&mut self, fresh: bool) -> bool {
        const BEATS: u32 = 32;
        let q = self.course()[0];
        if fresh {
            (self.game.sp_a, self.game.sp_b) = (0.0, -2.5);
        }
        self.game.sp_b += self.game.dt;
        let n = self.game.sp_n;
        let every = mix(1.75, 1.15, n as i32 as f32 / BEATS as f32);
        let (x, z) = World::dance_tile(n);
        let at = self.on_ground(q[0] + x as f32 * q[2], q[1] + z as f32 * q[2]);
        (self.game.hint, self.game.has_hint) = (at, 2);
        self.game.hud[7] = self.game.sp_a;
        self.game.hud[8] = 22.0;
        self.game.hud[3] = n as i32 as f32 / BEATS as f32;
        if self.game.sp_b < every {
            return false;
        }
        self.game.sp_b = 0.0;
        self.game.sp_n += 1;
        let p = self.game.pl.p;
        let hit = abs(p.x - at.x) < q[2] * 0.58 && abs(p.z - at.z) < q[2] * 0.58;
        self.sound(snd::NOTE + [0, 2, 4, 2, 3, 1, 2, 4][n as usize % 8]);
        self.game.sp_x[0] = if hit { 1.0 } else { -1.0 };
        if hit {
            self.game.sp_a += 1.0;
            self.burst(at + UP * 0.4, 12, 3.0, NOTE_COLOR[n as usize % 5], 0.2);
        }
        if self.game.sp_n >= BEATS {
            if self.game.sp_a >= 22.0 {
                self.sound(snd::FANFARE);
                return true;
            }
            self.text(ui::TOAST, "유령들이 앙코르를 외친다. 한 곡 더!");
            (self.game.sp_n, self.game.sp_a, self.game.sp_b) = (0, 0.0, -2.0);
        }
        false
    }

    /// An eye that sees only what moves.
    fn play_eye(&mut self, _fresh: bool) -> bool {
        let q = self.course()[0];
        let dt = self.game.dt;
        let t = self.game.sp_t % 9.4;
        let p = self.game.pl.p;
        let (warn, open) = (t > 4.8 && t <= 6.2, t > 6.2);
        self.game.sp_a = ease(self.game.sp_a, if open { 1.0 } else if warn { 0.25 } else { 0.0 }, 7.0, dt);
        if t > 4.8 && t - dt <= 4.8 {
            self.sound(snd::RUMBLE);
            self.shout(Who::Mongi, 0, "눈 뜬다! 멈춰!", 1.6);
        }
        let hidden = EYE_ROCKS.iter().any(|r| (r[0] - p.x) * (r[0] - p.x) + (r[1] - p.z) * (r[1] - p.z) < 14.0) && p.y < self.on_ground(p.x, p.z).y + 3.4;
        self.game.tip = if warn && t > 5.4 || open { tip::STAY } else { 0 };
        if open && t > 6.6 && !hidden && self.game.pl.v.flat() > 1.5 && self.game.pl.hurt <= 0.0 && self.game.down_t <= 0.0 && self.game.locked == 0 {
            self.shout(Who::Nobody, 0, "눈이 이쪽을 본다!", 1.6);
            self.hurt(34.0, v3(p.x - 6.0, p.y, p.z));
        }
        while self.game.sp_n < 6 && p.x < EYE_ROCKS[self.game.sp_n as usize][0] {
            self.game.sp_n += 1;
            self.game.check = p;
        }
        let to = self.on_ground(q[0], q[1]);
        self.guide(to);
        (p - to).flat() < q[2]
    }

    /// Lamps in a ring, each of which turns its neighbours too.
    fn play_lamps(&mut self, fresh: bool) -> bool {
        let list = self.course();
        let n = list.len();
        if fresh {
            for (k, q) in list.iter().enumerate() {
                let p = self.on_ground(q[0], q[1]);
                let i = self.thing(kind::SWITCH, OWN, p);
                (self.game.ents[i].id, self.game.ents[i].on) = (k as u32, q[2] as i32 as u32);
            }
        }
        let mut now = 0u32;
        for e in &mut self.game.ents {
            if e.kind == kind::SWITCH && e.group == OWN {
                now |= e.on << e.id;
                e.t = max(e.t - 0.03, 0.0);
            }
        }
        let full = (1u32 << n) - 1;
        self.game.hud[7] = now.count_ones() as i32 as f32;
        self.game.hud[8] = n as i32 as f32;
        if now == full {
            self.game.sp_a += self.game.dt;
            return self.game.sp_a > 0.7;
        }
        // Tries every set of switches for the hint.
        let mut best = 0u32;
        for set in 1..=full {
            let mut s = now;
            for k in 0..n {
                if set >> k & 1 != 0 {
                    s ^= 1 << k | 1 << ((k + 1) % n) | 1 << ((k + n - 1) % n);
                }
            }
            if s == full && (best == 0 || set.count_ones() < best.count_ones()) {
                best = set;
            }
        }
        for k in 0..n {
            if best >> k & 1 != 0 {
                let p = self.on_ground(list[k][0], list[k][1]);
                self.guide(p);
                break;
            }
        }
        self.game.has_hint = if self.game.sp_t > 75.0 { 1 } else { 2 };
        false
    }

    /// Deliveries against the clock: x, z, seconds.
    fn play_rush(&mut self, fresh: bool) -> bool {
        let list = self.course();
        if fresh {
            self.game.sp_a = 0.0;
        }
        self.game.sp_a += self.game.dt;
        let n = self.game.sp_n as usize;
        let q = list[n];
        let to = self.on_ground(q[0], q[1]);
        self.guide(to);
        self.game.hud[3] = sat(1.0 - self.game.sp_a / q[2]);
        self.game.hud[7] = n as i32 as f32;
        self.game.hud[8] = list.len() as i32 as f32;
        let p = self.game.pl.p;
        if (p - to).flat() < 2.6 && abs(p.y - to.y) < 2.5 {
            self.sound(snd::ITEM);
            self.burst(to + UP * 1.4, 26, 3.4, 0xffe0a0, 0.22);
            self.shout(Who::Nobody, 0, crate::story2::RUSH[n.min(5)], 4.0);
            (self.game.check, self.game.check_yaw) = (p, self.game.cam_yaw);
            (self.game.sp_n, self.game.sp_a) = (n as u32 + 1, 0.0);
            return n + 1 >= list.len();
        }
        if self.game.sp_a > q[2] && self.game.down_t <= 0.0 {
            self.text(ui::TOAST, "늦었다! 앞집에서 다시!");
            self.game.sp_a = 0.0;
            self.game.pl.light = 0.0;
        }
        false
    }

    /// Up the mast in a thunderstorm.
    fn play_lift(&mut self, fresh: bool) -> bool {
        let dt = self.game.dt;
        let base = self.on_ground(MAST.x, MAST.z).y;
        let p = self.game.pl.p;
        if fresh {
            (self.game.hush_y, self.game.hush_to, self.game.hush) = (base - 12.0, 0.12, 0.05);
            self.game.check = p;
        }
        let gap = p.y - self.game.hush_y;
        self.game.hush_y_to = 200.0;
        self.game.hush_y_speed = if self.game.down_t > 0.0 || p.y < base + 1.0 { 0.0 } else { clamp((gap - 9.0) * 0.12, 0.06, 0.7) };
        let tag = self.game.pl.on_tag;
        if tag >= LIFT {
            let k = tag - LIFT;
            self.game.sp_n = k + 1;
            // The highest step so far, and one more than its number.
            self.game.sp_x[5] = max(self.game.sp_x[5], (k + 1) as i32 as f32);
            if k % 9 == 8 && self.game.sp_k < k {
                self.game.sp_k = k;
                self.sound(snd::TWINKLE);
                let (s, look) = match k { 8 => ("\u{201c}T-07, 듣고 있어요? 오늘은 비가 와요. 우산은 제가 챙겼어요.\u{201d}", 0), 17 => ("\u{201c}여기 높이 올라오면, 더 멀리까지 들리겠죠?\u{201d}", 0), _ => ("\u{201c}……왜, 대답이, 없어요?\u{201d}", 4) };
                self.shout(Who::Radio, look, s, 5.0);
            }
        } else if p.y < base + 1.6 && self.game.pl.grounded != 0 {
            self.game.sp_n = 0;
        }
        if self.game.sp_k > 0 && self.game.pl.grounded != 0 && tag == LIFT + self.game.sp_k {
            self.game.check = p;
        }
        let best = self.game.sp_x[5];
        if best > 0.5 && self.game.pl.grounded == 0 && self.game.pl.v.y < 0.0 && self.game.down_t <= 0.0 && p.y < base + mast_step(best as i32 as u32 - 1, self.game.time).y - 2.8 {
            // The cloud friend catches whoever falls, and nobody climbs the same steps twice.
            let q = mast_step(best as i32 as u32 - 1, self.game.time);
            self.caught(v3(MAST.x + q.x, base + q.y, MAST.z + q.z), 8.0);
            self.game.sp_n = best as i32 as u32;
        }
        if self.game.pl.grounded != 0 || fresh {
            self.game.sp_x[6] = p.y;
        }
        // Lightning, a moment after its mark.
        let t = self.game.sp_t % 6.5;
        if t < dt && self.game.sp_t > 6.0 {
            (self.game.sp_x[0], self.game.sp_x[1], self.game.sp_x[2]) = (p.x, p.z, 1.5);
        }
        if self.game.sp_x[2] > 0.0 {
            self.game.sp_x[2] -= dt;
            if self.game.sp_x[2] <= 0.0 {
                let q = v3(self.game.sp_x[0], p.y, self.game.sp_x[1]);
                self.game.flash = 1.0;
                self.game.shake = 0.7;
                self.sound(snd::RUMBLE);
                self.burst(q, 26, 5.0, 0xd8f0ff, 0.26);
                self.script_fx(crate::vfx::fx::BOLT, q, 1.0);
                if (q - p).flat() < 1.0 {
                    self.game.pl.light -= 22.0;
                    self.game.pl.hurt = 1.2;
                    self.sound(snd::HURT);
                }
            }
        }
        // Counted from where one stood last: the mark must not jump on in mid-air.
        let near = clamp((self.game.sp_x[6] - base - 1.3) / 1.13 + 1.3, 0.0, MAST_STEPS as f32) as i32 as u32;
        let next = self.game.sp_n.min(MAST_STEPS).min(near + 1);
        self.game.hint = if next >= MAST_STEPS { v3(MAST.x, base + MAST_TOP, MAST.z + 3.5) } else { let q = mast_step(next, self.game.time); v3(MAST.x + q.x, base + q.y, MAST.z + q.z) };
        self.game.has_hint = 1;
        // Some steps have to come down or closer first: measured from stone to stone, not from where one happens to stand.
        let here = if tag >= LIFT { let q = mast_step(tag - LIFT, self.game.time); v3(MAST.x + q.x, base + q.y, MAST.z + q.z) } else { p };
        let d = self.game.hint - here;
        self.game.tip = if self.game.pl.grounded != 0 && tag >= LIFT && next < MAST_STEPS && (d.y > 1.5 || d.flat() > 4.7) { tip::STAY } else { 0 };
        self.game.hud[3] = sat((p.y - base) / MAST_TOP);
        if self.game.pl.grounded != 0 && p.y > base + MAST_TOP - 0.3 {
            (self.game.hush_y_speed, self.game.hush_to) = (0.0, 0.0);
            return true;
        }
        false
    }

    /// Walks up to whoever makes the noise, against its wind, three times.
    fn play_static(&mut self, fresh: bool) -> bool {
        let q = self.course()[0];
        let mid = self.on_ground(q[0], q[1]);
        let dt = self.game.dt;
        let round = self.game.sp_n;
        if fresh {
            self.game.sp_b = 0.0;
        }
        self.game.sp_b += dt;
        let me = self.game.pl.p;
        let d = v3(me.x - mid.x, 0.0, me.z - mid.z);
        let out = d.norm();
        // Wind in gusts, and rings to leap over.
        let t = self.game.sp_b % 5.0;
        let blow = if t > 2.6 { 1.0 } else { 0.0 };
        self.game.sp_x[20] = ease(self.game.sp_x[20], blow, 5.0, dt);
        self.game.push = out * (self.game.sp_x[20] * (3.4 + round as f32 * 0.9));
        let every = 3.6 - round as f32 * 0.5;
        if (self.game.sp_b / every) as i32 != ((self.game.sp_b - dt) / every) as i32 {
            for k in 0..4 {
                if self.game.sp_x[k] == 0.0 {
                    self.game.sp_x[k] = 1.5;
                    self.sound(snd::OUT);
                    break;
                }
            }
        }
        let mut leap = 0;
        for k in 0..4 {
            let r = self.game.sp_x[k];
            if r <= 0.0 {
                continue;
            }
            let r = r + dt * 6.0;
            self.game.sp_x[k] = if r > 26.0 { 0.0 } else { r };
            let gap = d.flat() - r;
            if gap > 0.0 && gap < 1.9 {
                leap = tip::JUMP;
            }
            if abs(gap) < 0.45 && me.y < mid.y + 0.75 {
                self.hurt(18.0, mid);
            }
        }
        self.game.tip = leap;
        self.guide(mid);
        self.game.has_hint = 1;
        self.game.hud[3] = (round as f32 + sat(1.0 - (d.flat() - 3.4) / 20.0)) / 3.0;
        if d.flat() < 3.6 {
            self.game.sp_n += 1;
            self.game.shake = 1.0;
            self.game.flash = 0.8;
            self.sound(snd::VANISH);
            for k in 0..4 {
                self.game.sp_x[k] = 0.0;
            }
            if self.game.sp_n >= 3 {
                self.game.push = ZERO;
                return true;
            }
            let (s, t) = if round == 0 { ("오지 마요! 또 갈 거잖아요!", 3.6) } else { ("금방이라고…… 했잖아요……", 3.8) };
            self.shout(Who::Noise, 4, s, t);
            self.game.pl.v = out * 15.0 + UP * 7.0;
            self.game.pl.grounded = 0;
            self.game.pl.p = me + UP * 0.3;
            self.game.sp_b = 0.0;
        }
        false
    }

    /// Letters fly out of the noise. This time one does not dodge.
    fn play_letters(&mut self, _fresh: bool) -> bool {
        const ALL: u32 = 10;
        let q = self.course()[0];
        let mid = self.on_ground(q[0], q[1]);
        let dt = self.game.dt;
        let time = self.game.sp_t;
        let alive = self.game.ents.iter().filter(|e| e.group == OWN && e.on == 0).count();
        if alive < 4 && self.game.sp_n < ALL && self.game.rng.f() < dt * 1.6 {
            let (a, r) = (self.game.rng.range(0.0, TAU), self.game.rng.range(5.0, 11.0));
            let i = self.thing(kind::DECOR, OWN, mid + UP * 1.4);
            let e = &mut self.game.ents[i];
            (e.state, e.to, e.a) = (id::LETTER as u32, mid + v3(sin(a) * r, 1.0, cos(a) * r), a);
        }
        let me = self.game.pl.p;
        let mut to = me;
        let mut best = 1e9;
        for i in 0..MAX_ENTS {
            let mut e = self.game.ents[i];
            if e.group != OWN {
                continue;
            }
            e.t += dt;
            // Out from the middle, then drifting in a circle.
            let k = smooth(0.0, 1.4, e.t);
            let a = e.a + e.t * 0.25;
            let r = (e.to - mid).flat();
            let at = mid + v3(sin(a) * r, 0.9 + 0.3 * sin(time * 2.0 + e.a * 3.0), cos(a) * r);
            e.p = mix3(mid + UP * 1.6, at, k);
            e.yaw = time * 2.0 + e.a;
            let d = (e.p - me - UP * 0.7).len();
            if d < best {
                (best, to) = (d, e.p);
            }
            if d < 1.7 && e.t > 0.5 && self.game.sp_n < ALL {
                let n = self.game.sp_n as usize;
                self.game.sp_n += 1;
                self.sound(snd::NOTE + LULLABY[n % 5]);
                self.burst(e.p, 18, 2.6, 0xfff0c0, 0.2);
                self.shout(Who::Ttori, 0, crate::story2::DAYS[n.min(9)], 5.0);
                self.game.sp_b = 0.0;
                e = blank();
            }
            self.game.ents[i] = e;
        }
        (self.game.hint, self.game.has_hint) = (to, 1);
        self.game.hud[7] = self.game.sp_n as i32 as f32;
        self.game.hud[8] = ALL as i32 as f32;
        self.game.noise = max(1.0 - self.game.sp_n as i32 as f32 / ALL as f32, 0.12);
        self.game.noise_p = mid + v3(0.0, 2.6, -8.0);
        self.game.sp_b += dt;
        self.game.sp_n >= ALL && self.game.sp_b > 4.6
    }

    /// Somebody runs from place to place and has to be caught.
    fn play_tag2(&mut self, fresh: bool) -> bool {
        let list = self.course();
        if fresh {
            let p = self.on_ground(list[0][0], list[0][1]);
            let i = self.thing(kind::NPC, OWN, p);
            (self.game.ents[i].id, self.game.ents[i].state) = (u32::MAX, list[0][2] as i32 as u32);
        }
        let n = (self.game.sp_n as usize).min(list.len() - 1);
        let to = self.on_ground(list[n][0], list[n][1]);
        let dt = self.game.dt;
        let speed = if self.game.on_ice != 0 { 9.5 } else { 7.4 };
        let mut at = to;
        for i in 0..MAX_ENTS {
            let mut e = self.game.ents[i];
            if e.group == OWN && e.kind == kind::NPC {
                let d = v3(to.x - e.p.x, 0.0, to.z - e.p.z);
                e.p = e.p + d.norm() * min(d.flat(), speed * dt);
                if d.flat() > 0.2 {
                    e.yaw += turn(e.yaw, atan2(d.x, d.z)) * (1.0 - exp_neg(8.0 * dt));
                }
                e.t = d.flat();
                e.p.y = self.on_ground(e.p.x, e.p.z).y;
                at = e.p;
                self.game.ents[i] = e;
            }
        }
        self.guide(at);
        self.game.hud[7] = n as i32 as f32;
        self.game.hud[8] = list.len() as i32 as f32;
        if (at - self.game.pl.p).flat() < 2.2 && (at - to).flat() < 3.0 && abs(at.y - self.game.pl.p.y) < 3.0 {
            self.game.sp_n += 1;
            self.sound(snd::FOUND);
            self.burst(at + UP, 18, 3.0, 0xffe27a, 0.2);
            return self.game.sp_n as usize >= list.len();
        }
        false
    }

    /// Where the pursuer is after a stretch of the way.
    pub fn on_way(&self, list: &[[f32; 4]], far: f32) -> V3 {
        let mut left = far;
        for k in 1..list.len() {
            let (a, b) = (v3(list[k - 1][0], list[k - 1][1], list[k - 1][2]), v3(list[k][0], list[k][1], list[k][2]));
            let l = (b - a).len();
            if left < l || k + 1 == list.len() {
                return mix3(a, b, min(left / l, 1.0));
            }
            left -= l;
        }
        ZERO
    }
    /// How far along the way a place is.
    fn how_far(&self, list: &[[f32; 4]], p: V3) -> f32 {
        let (mut best, mut at, mut sum) = (1e9, 0.0, 0.0);
        for k in 1..list.len() {
            let (a, b) = (v3(list[k - 1][0], list[k - 1][1], list[k - 1][2]), v3(list[k][0], list[k][1], list[k][2]));
            let l = (b - a).len();
            let t = sat((p - a).dot(b - a) / (l * l));
            let d = (p - mix3(a, b, t)).len();
            if d < best {
                (best, at) = (d, sum + l * t);
            }
            sum += l;
        }
        at
    }
    fn play_chase(&mut self, fresh: bool) -> bool {
        let list = self.course();
        let dt = self.game.dt;
        let p = self.game.pl.p;
        if fresh {
            self.game.sp_a = 0.0;
        }
        let mine = self.how_far(list, p);
        self.game.sp_b = mine;
        let gap = mine - self.game.sp_a;
        if self.game.sp_t > 1.5 && self.game.down_t <= 0.0 {
            self.game.sp_a += clamp(2.6 + gap * 0.13, 3.0, 8.0) * dt;
        }
        let at = self.on_way(list, self.game.sp_a);
        (self.game.noise, self.game.noise_p) = (1.0, at + UP * 1.6);
        if gap < 1.0 && (at - p).len() < 7.0 && self.game.down_t <= 0.0 || (at - p).len() < 2.4 {
            self.game.pl.light -= 60.0 * dt;
        }
        if (self.game.sp_t * 1.2) as i32 != ((self.game.sp_t - dt) * 1.2) as i32 {
            self.game.shake = max(self.game.shake, sat(1.0 - gap * 0.05) * 0.5);
            self.sound(snd::LAND);
        }
        // Lamps on the way are places to come back to.
        for e in &self.game.ents {
            if e.kind == kind::SEED && e.on == 0 && (e.p - p).len() < 2.0 {
                self.game.check = p;
                break;
            }
        }
        let n = list.len() - 1;
        let to = v3(list[n][0], list[n][1], list[n][2]);
        // The next corner of the way, since a shorter one leads past the pursuer.
        let mut sum = 0.0;
        let mut next = to;
        for k in 1..n {
            let (a, b) = (v3(list[k - 1][0], list[k - 1][1], list[k - 1][2]), v3(list[k][0], list[k][1], list[k][2]));
            sum += (b - a).len();
            if sum > mine + 3.0 {
                next = b;
                break;
            }
        }
        self.guide(next);
        self.game.hud[3] = sat(gap / 30.0);
        if self.game.pl.grounded != 0 && self.level.node_isle[0] != 254 && self.game.pl.on_tag == 0 && mine - self.how_far(list, self.game.check) > 24.0 {
            self.game.check = p;
            self.game.check_yaw = self.game.cam_yaw;
        }
        if (p - to).flat() < 6.0 {
            self.game.noise = 0.0;
            return true;
        }
        false
    }
}
