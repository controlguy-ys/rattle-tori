//! Carries out the story's commands, and plays the scenes that have rules of their own.

use crate::World;
use crate::frame::*;
use crate::game::*;
use crate::level::*;
use crate::math::*;
use crate::story::*;
use crate::things::*;

pub const SPARE: u32 = 99;

/// Where one is at a time on the way down, and what hangs there: starlight, and pieces of the Hush.
pub fn fall_line(t: f32) -> V3 {
    v3(4.0 * sin(t * 0.3), 600.0 - t * 15.0, -46.0)
}
pub const FALL_STARS: u32 = 25;
pub const FALL_THINGS: u32 = 40;
/// When one passes it, where it is beside the line, and whether it is dark. They come in the order of their time.
pub fn fall_thing(k: u32) -> (f32, V3, bool) {
    let way = |t: f32| v3(5.6 * sin(t * 0.75), 0.0, 4.6 * cos(t * 0.58 + 0.6));
    // Ten stars by themselves, then a star, a piece of the dark, and so on.
    if k < 10 {
        let t = 5.4 + k as i32 as f32 * 0.78;
        return (t, way(t), false);
    }
    let t = 13.4 + (k - 10) as i32 as f32 * 0.60;
    let w = way(t);
    if k % 2 == 0 { (t, w, false) } else { (t, v3(-w.x * 0.8 + 1.6 * sin(k as i32 as f32 * 2.1), 0.0, -w.z * 0.7 + 1.4 * cos(k as i32 as f32 * 1.3)), true) }
}

impl World {
    /// Starts a chapter as a loaded game would.
    pub fn start(&mut self, chapter: u32, shards: u32, pets: u32, garden: u32) {
        let first = self.game.texts[0].rev;
        self.game.ents.fill(blank());
        for p in &mut self.game.parts {
            p.life = 0.0;
        }
        for s in &mut self.level.solids[..self.level.ns] {
            s.state = 0.0;
        }
        let g = &mut self.game;
        for t in &mut g.texts {
            *t = Text { at: 0, len: 0, rev: first + 1 };
        }
        g.chapter = chapter;
        let mut at = 0;
        while let Some(c) = cmd(at) {
            if matches!(c, C::Save(n) if *n == chapter) {
                break;
            }
            at += 1;
        }
        g.pc = if cmd(at).is_none() { 0 } else { at };
        (g.want, g.tip, g.swim, g.cold, g.push, g.on_ice, g.ttori, g.train, g.noise, g.flash) = (0, 0, 0, 0.0, ZERO, 0, 0, 0, 0.0, 0.0);
        (g.duck, g.flip, g.nameless, g.train_v, g.pal, g.crew) = (0.0, 0, 0, 0.0, 0, 0);
        g.realm = self.level.realm + 1;
        (g.entered, g.step_t, g.sp, g.talk, g.locked, g.cine, g.line_auto) = (0, 0.0, 0, 0, 0, 0, 0.0);
        (g.line_look, g.line_who, g.mongi, g.girl, g.whale, g.nwaves) = (0, 0, 1, 0, 0, 0);
        (g.hush, g.hush_to, g.hush_y, g.hush_y_to, g.hush_d, g.hush_d_speed, g.hush_n) = (0.0, 0.0, -60.0, -60.0, -9999.0, 0.0, UP);
        g.powers = match chapter { 0 | 1 => 0, 2 | 3 => 1, 4 => 1, _ => 7 };
        g.drain = match chapter { 3 => 0.30, 4 => 0.45, 5 => 0.35, 6 => 0.45, _ => 1.0 };
        let (x, z) = if self.level.realm == 6 { (0.0, 33.0) } else if self.level.realm != 0 { (0.0, 50.0) } else { [(0.0, -36.0), (0.0, -36.0), (1.0, 45.0), (-40.0, 144.0), (150.0, 110.0), (0.0, 128.0), (0.0, 193.0), (0.0, 126.0), (0.0, 126.0)][(chapter as usize).min(8)] };
        g.fade = 1.0;
        (g.fade_to, g.fade_speed, g.fade_white) = (0.0, 0.9, 0);
        (g.mood_a, g.mood_b, g.mood_t, g.mood_len) = (mood(2), mood(2), 0.0, 0.0);
        g.wave_speed = 26.0;
        g.pl.light = 100.0;
        (g.pl.v, g.pl.squash, g.pl.pulse, g.pl.hurt, g.down_t) = (ZERO, 1.0, 0.0, 0.0, 0.0);
        (g.cam_pitch, g.cam_far, g.cam_p) = (-0.17, 5.6, ZERO);
        g.beacons = [0, 0, 1, 3, 7, 15, 15, 15, 15][(chapter as usize).min(8)];
        g.tower = if chapter >= 7 { 1.0 } else { 0.0 };
        self.scatter(shards);
        self.relight(chapter);
        self.place(x, z, 0.0);
        self.begin3(chapter, pets, garden);
        if chapter == 2 {
            self.color(0.0, 34.0, 90.0);
        }
    }
    /// What earlier chapters lit still burns.
    pub fn relight(&mut self, chapter: u32) {
        for (from, groups) in [(2, &[grp::FIRST, grp::HILL, grp::RING1][..]), (3, &[grp::TOWN][..]), (4, &[grp::MILL1, grp::MILL2, grp::MILL3][..]), (7, &[grp::ROAD][..])] {
            if self.level.realm == 0 && chapter >= from && !(groups[0] == grp::TOWN && (chapter == 5 || chapter == 6)) {
                for group in groups {
                    self.show(*group);
                    for e in &mut self.game.ents {
                        if e.group == *group {
                            (e.on, e.a) = (1, if e.kind == kind::MILL { 1.6 } else { 0.0 });
                        }
                    }
                }
            }
        }
    }
    pub fn place(&mut self, x: f32, z: f32, yaw: f32) {
        let p = self.on_ground(x, z);
        let g = &mut self.game;
        (g.pl.p, g.pl.v, g.pl.yaw, g.cam_yaw, g.pl.grounded, g.pl.gliding) = (p, ZERO, yaw, yaw, 1, 0);
        (g.cam_p, g.pl.safe, g.check, g.check_yaw, g.mongi_p) = (ZERO, p, p, yaw, p + UP * 1.5);
        for s in &mut g.pose.scarf {
            *s = p + UP;
        }
    }
    pub fn color(&mut self, x: f32, z: f32, r: f32) {
        let g = &mut self.game;
        let i = (0..g.nwaves).find(|i| g.waves[*i].p.x == x && g.waves[*i].p.z == z).unwrap_or(g.nwaves);
        if i < 6 {
            g.waves[i] = Ball { p: v3(x, r, z), r: if g.fade > 0.9 { r } else { 1.0 } };
            g.nwaves = g.nwaves.max(i + 1);
        }
        if self.game.fade < 0.6 && self.game.fx.settled > 1.0 {
            // Life comes back, and small lights rise with it.
            let p = self.on_ground(x, z);
            self.script_fx(crate::vfx::fx::RISE, p, 7.0);
            for k in 0..3 {
                self.decal(spr::SHOCK, p, 2.0, 24.0 + 10.0 * k as f32, 1.9, 0.25 * k as f32, 0xfff0c8, 0.7);
            }
        }
    }
    pub fn say(&mut self, who: Who, look: u32, s: &'static str) {
        self.text(ui::NAME, if who == Who::Tori && self.game.nameless != 0 { "이름 없는 로봇" } else if who == Who::Kkami && self.game.chapter == 4 && self.game.pal < 2 { "꼬마 그늘" /*= Little Shade */ } else { name_of(who) });
        self.text(ui::LINE, s);
        self.game.line_look = look;
        self.game.line_who = who as u32;
    }
    pub fn quiet(&mut self) {
        self.text(ui::LINE, "");
        self.game.line_look = 0;
        self.game.line_who = 0;
        self.game.line_auto = 0.0;
    }
    pub fn shout(&mut self, who: Who, look: u32, s: &'static str, secs: f32) {
        // Nobody calls into a talk: its line would go away with the call, and nothing would be left to answer.
        if self.game.talk != 0 {
            return;
        }
        self.say(who, look, s);
        self.game.line_auto = secs;
    }
    /// Where a camera at `q` that looks at `at` has to go so that nobody stands before the one it is there for.
    fn unhidden(&self, q: V3, at: V3, near: bool) -> (i32, V3) {
        let g = &self.game;
        let head = g.pl.p + UP * 1.05;
        let mut best = (1000, q);
        for k in 0..18 {
            // First round it, then from higher up.
            let turned = [0.0f32, 0.32, -0.32, 0.64, -0.64, 0.96, -0.96, 1.3, -1.3][k % 9];
            let d = q - at + if k >= 9 { UP * 1.3 } else { ZERO };
            let mut c = at + v3(d.x * cos(turned) + d.z * sin(turned), d.y, d.z * cos(turned) - d.x * sin(turned));
            if k > 0 || near {
                c.y = max(c.y, self.land.ground(c.x, c.z, c.y + 4.0).map_or(-1e9, |g| g.1) + 0.5);
            }
            // The robot is what a picture is about whenever it is in it.
            let seen = !near && (head - c).norm().dot((at - c).norm()) > 0.80 && (head - c).len() < 14.0;
            let to = if seen { head } else { at };
            let way = to - c;
            let long = max(way.len(), 0.1);
            let mut score = 0;
            let mut stands = |p: V3, tall: f32| {
                let p = p + UP * tall;
                if (p - at).flat() < 0.6 && !seen {
                    return;
                }
                let k = (p - c).dot(way) / (long * long);
                if k > 0.02 && k < 0.90 && (c + way * k - p).len() < 0.72 {
                    score += 1;
                }
                if (p - c).len() < 1.2 {
                    score += 2;
                }
            };
            for e in &g.ents {
                if matches!(e.kind, kind::NPC | kind::FOLK | kind::KID) {
                    stands(e.p, 0.75);
                }
            }
            if g.girl != 0 {
                stands(g.girl_p, 1.0);
            }
            // Also the robot itself, where the picture is of somebody else.
            if near && (head - at).len() > 0.9 {
                stands(g.pl.p, 1.0);
            }
            if g.ttori != 0 {
                stands(g.ttori_p, 0.7);
            }
            if (k > 0 || near) && crate::bvh::reach(&self.woods, c, way * (1.0 / long), long) < long - 0.9 {
                score += 2;
            }
            if score < best.0 {
                best = (score, c);
            }
            if best.0 == 0 {
                break;
            }
        }
        best
    }
    pub fn view(&mut self, p: V3, at: V3, secs: f32) {
        let g = &mut self.game;
        if secs <= 0.0 {
            // At once: whatever the same step of the story asks for next begins here.
            (g.cam_p, g.cam_at) = (p, at);
        }
        g.cine_from = [g.cam_p, g.cam_at];
        g.cine_to = [p, at];
        (g.cine, g.cine_t, g.cine_len) = (1, 0.0, secs);
        (g.wide, g.close) = ([p, at], 0);
    }
    /// Where the face of someone in the story is, and which way it looks.
    fn face_of(&self, who: Who) -> Option<(V3, f32)> {
        let g = &self.game;
        match who {
            Who::Tori => Some((g.pl.p + UP * 1.02, g.pl.yaw)),
            Who::Hana | Who::Fox if g.girl != 0 => Some((g.girl_p + UP * 1.22, g.girl_yaw)),
            Who::Kkami if g.pal != 0 => {
                let d = g.pal_p - g.pl.p;
                if d.flat() > 3.2 {
                    return Some((g.pal_p + UP * 0.55, g.pal_yaw));
                }
                // The two of them, from the side on which the camera is.
                let (mid, n) = ((g.pal_p + g.pl.p) * 0.5 + UP * 0.72, d.flat_dir());
                let side = v3(n.z, 0.0, -n.x) * if (g.cam_p - mid).dot(v3(n.z, 0.0, -n.x)) < 0.0 { -1.0 } else { 1.0 };
                Some((mid, atan2(side.x + n.x * -0.35, side.z + n.z * -0.35)))
            }
            Who::Ttori if g.ttori != 0 => Some((g.ttori_p + UP * 0.82, g.ttori_yaw)),
            // The cloud is always beside the robot, so both are in the picture.
            Who::Mongi if g.mongi == 1 => Some(((g.mongi_p + g.pl.p + UP * 1.1) * 0.5, g.pl.yaw)),
            _ => {
                for e in &g.ents {
                    let same = match e.kind { kind::FOLK => e.id == who as u32, kind::NPC => matches!(cmd(e.id as usize), Some(C::Npc(_, w, _, _, _, _)) if *w as u32 == who as u32), _ => false };
                    if same {
                        return Some((e.p + UP * 0.75, e.yaw));
                    }
                }
                None
            }
        }
    }
    /// While people talk in the story, the camera goes from the view of all of them, with which each talk begins, to
    /// the face of the one who speaks.
    fn film(&mut self, who: Who) {
        let g = &self.game;
        if g.locked == 0 || g.cine == 0 || g.sp != 0 || g.cine_len > 2.0 && g.cine_t < g.cine_len {
            return;
        }
        let was = g.close;
        self.game.close += 1;
        if was == 0 {
            return;
        }
        let g = &self.game;
        let [from, at] = g.wide;
        let upright = g.narrow > 0.0 && g.narrow < 1.0;
        let to = match self.face_of(who) {
            // Only of those whom the wide view is about: elsewhere it shows something that they talk about.
            Some((face, yaw)) if (face - at).len() < 3.4 && (face - from).len() < 13.0 => {
                let out = atan2(from.x - face.x, from.z - face.z);
                let a = out + clamp(turn(out, yaw), -0.75, 0.75);
                let far = if who == Who::Mongi { 3.1 } else { 2.5 } * if upright { 1.22 } else { 1.0 };
                let (hid, q) = self.unhidden(face + v3(sin(a) * far, 0.22, cos(a) * far), face, true);
                if hid > 0 { [from, at] } else { [q, face - UP * if upright { 0.34 } else { 0.20 }] }
            }
            _ => [from, at],
        };
        let g = &mut self.game;
        if (to[0] - g.cine_to[0]).len() < 0.25 {
            return;
        }
        g.cine_from = [g.cam_p, g.cam_at];
        g.cine_to = to;
        (g.cine_t, g.cine_len) = (0.0, 0.8);
    }

    pub fn run_story(&mut self) {
        self.game.step_t += self.game.dt;
        if self.game.line_auto > 0.0 {
            self.game.line_auto -= self.game.dt;
            if self.game.line_auto <= 0.0 {
                self.quiet();
            }
        }
        if self.game.talk != 0 {
            return self.run_talk();
        }
        for _ in 0..80 {
            let g = &self.game;
            let Some(c) = cmd(g.pc) else { return };
            let fresh = g.entered == 0;
            self.game.entered = 1;
            if !self.command(c, fresh) || self.game.talk != 0 {
                return;
            }
            self.game.pc += 1;
            self.game.entered = 0;
            self.game.step_t = 0.0;
        }
    }

    fn run_talk(&mut self) {
        let g = &self.game;
        let i = g.talk_i as usize;
        let one: Option<&'static str> = match g.talk {
            3 => Some(STATUES[g.talk_a as usize % 6]),
            5 => Some(DIARY[g.talk_a as usize % 3]),
            6 => Some(REPLIES[g.talk_a as usize % 6]),
            9 => Some(ROOM[g.talk_a as usize % 5]),
            _ => None,
        };
        let list: &'static [(Who, u32, &'static str)] = match g.talk {
            1 => {
                let who = [Who::Nobody, Who::Tori, Who::Mongi, Who::Moram, Who::Songi, Who::Pyogo, Who::Neutari, Who::Fox, Who::Hana][(g.talk_a as usize).min(8)];
                chat(who, g.talk_b)
            }
            2 => found(g.talk_a),
            4 => neighbour(g.talk_a - 10),
            7 => at_door(g.talk_a),
            8 => farewell(g.talk_a),
            20 => match cmd(g.talk_a as usize) { Some(C::Npc(_, _, _, _, _, t)) | Some(C::Spot(_, _, _, _, _, _, t)) | Some(C::Pick(_, _, _, t)) => t, _ => &[] },
            _ => &[],
        };
        let n = if one.is_some() { 1 } else { list.len() };
        let fresh = g.locked != 2;
        self.game.locked = 2;
        if fresh || self.game.down & btn::NEXT != 0 {
            let i = if fresh { 0 } else { i + 1 };
            self.game.talk_i = i as u32;
            if !fresh {
                self.sound(snd::NEXT);
            }
            if i >= n {
                self.game.talk = 0;
                self.game.locked = 0;
                self.quiet();
                return;
            }
            self.game.line_auto = 0.0;
            if let Some(s) = one {
                self.say(Who::Memory, 4, s);
            } else {
                let (who, look, s) = list[i];
                self.say(who, look, s);
            }
        }
    }

    /// Does one command. Gives whether it is done.
    fn command(&mut self, c: &'static C, fresh: bool) -> bool {
        match *c {
            C::Say(who, look, s) => {
                if fresh {
                    self.say(who, look, s);
                    self.film(who);
                    self.game.line_auto = 0.0;
                    return false;
                }
                if self.game.down & btn::NEXT != 0 && self.game.step_t > 0.12 {
                    self.sound(snd::NEXT);
                    self.quiet();
                    return true;
                }
                false
            }
            C::Shout(who, look, s, secs) => {
                self.shout(who, look, s, secs);
                true
            }
            C::Goal(s) => {
                self.text(ui::GOAL, s);
                self.text(ui::KEYS, "");
                true
            }
            C::Keys(s) => {
                self.text(ui::KEYS, s);
                true
            }
            C::Go(x, z, r) => {
                let to = self.on_ground(x, z);
                self.guide(to);
                let d = self.game.pl.p - to;
                d.flat() < r && abs(d.y) < 6.0
            }
            C::Need(group, n) => {
                let (on, _) = self.count(group);
                self.game.hud[7] = on as i32 as f32;
                self.game.hud[8] = n as i32 as f32;
                let p = self.game.pl.p;
                let mut best = 1e9;
                let mut to = None;
                for e in &self.game.ents {
                    if e.group == group && e.on == 0 && e.kind != kind::NONE && e.kind != kind::DRAFT && !(e.kind == kind::SHADE && e.state == 9) {
                        let d = (e.p - p).len();
                        if d < best {
                            best = d;
                            to = Some(e.p);
                        }
                    }
                }
                if self.game.cold > 0.0 {
                    // Close to freezing, the marker shows the nearest fire.
                    let light = self.game.pl.light;
                    self.game.chill = if light < 48.0 { 1 } else if light > 94.0 { 0 } else { self.game.chill };
                    if self.game.chill != 0 {
                        let mut best = 60.0;
                        for e in &self.game.ents {
                            let d = (e.p - p).len();
                            if e.kind == kind::FIRE && d < best {
                                best = d;
                                to = Some(e.p);
                            }
                        }
                    }
                }
                if let Some(to) = to {
                    self.guide(to);
                }
                if group >= 300 {
                    // A riddle: the marker waits for a while.
                    self.game.has_hint = if self.game.step_t > 45.0 { 1 } else { 2 };
                }
                if on >= n {
                    self.game.hud[8] = 0.0;
                    return true;
                }
                false
            }
            C::Seeds(n) => {
                if fresh {
                    self.game.sp_k = self.game.seeds;
                }
                let got = self.game.seeds - self.game.sp_k;
                self.game.hud[7] = got.min(n) as i32 as f32;
                self.game.hud[8] = n as i32 as f32;
                let p = self.game.pl.p;
                let mut best = 1e9;
                let mut to = p;
                for e in &self.game.ents {
                    if e.kind != kind::SEED || e.on != 0 {
                        continue;
                    }
                    // One in the sky or on a roof comes last: there are enough within reach.
                    let air = e.p.y - self.land.ground(e.p.x, e.p.z, e.p.y).map_or(-99.0, |g| g.1) > 4.5;
                    let d = (e.p - p).len() + if e.p.y > p.y + 3.0 { 6.0 } else { 0.0 } + if air { 200.0 } else { 0.0 };
                    if d < best {
                        (best, to) = (d, e.p);
                    }
                }
                self.guide(to);
                if got >= n {
                    self.game.hud[8] = 0.0;
                }
                got >= n
            }
            C::Wait(s) => self.game.step_t >= s,
            C::Lock => {
                self.game.locked = 1;
                self.text(ui::KEYS, "");
                true
            }
            C::Free => {
                let g = &mut self.game;
                if g.cine != 0 {
                    let d = g.cam_at - g.cam_p;
                    g.cam_yaw = atan2(d.x, d.z);
                    g.cam_pitch = -0.17;
                    g.aim = 1;
                }
                g.locked = 0;
                g.cine = 0;
                (g.fx.roll_to, g.fx.zoom_to, g.fx.zoom_rate, g.fx.hold) = (0.0, 0.0, 2.2, 0.0);
                true
            }
            C::Cam(p, at, secs) => {
                let (p, at) = (v3(p[0], p[1], p[2]), v3(at[0], at[1], at[2]));
                self.view(self.unhidden(p, at, false).1, at, secs);
                true
            }
            C::Face(turn, far, up) => {
                let p = self.game.pl.p + UP * 1.05;
                let a = self.game.pl.yaw + turn;
                let mut q = p + v3(sin(a), up, cos(a)) * far;
                let low = self.land.ground(q.x, q.z, q.y + 4.0).map_or(-1e9, |g| g.1) + 0.5;
                q.y = max(q.y, low);
                self.view(self.unhidden(q, p, false).1, p + UP * 0.12, 0.9);
                true
            }
            C::Mood(id, secs) => {
                let g = &mut self.game;
                g.mood_a = if secs <= 0.0 { mood(id) } else { g.mood_now };
                (g.mood_b, g.mood_t, g.mood_len) = (mood(id), 0.0, secs);
                true
            }
            C::Music(id) => {
                self.game.music = id;
                true
            }
            C::Sound(id) => {
                self.sound(id);
                true
            }
            C::Dark(s) | C::White(s) => {
                let g = &mut self.game;
                if fresh {
                    g.fade_white = matches!(c, C::White(_)) as u32;
                    (g.fade_to, g.fade_speed) = (1.0, if s <= 0.0 { 1e3 } else { 1.0 / s });
                    if s <= 0.0 {
                        g.fade = 1.0;
                    }
                }
                g.fade >= 1.0
            }
            C::Bright(s) => {
                (self.game.fade_to, self.game.fade_speed) = (0.0, 1.0 / s);
                let g = &self.game;
                if g.cine != 0 && g.cine_len <= 0.0 && g.fade > 0.5 && g.assist & 2 == 0 {
                    // A scene opens from farther away and higher, and the camera sinks into its place.
                    let [p, at] = g.cine_to;
                    let over = |w: &World, q: V3| w.land.ground(q.x, q.z, q.y + 0.5).map_or(false, |y| y.1 < q.y - 0.3);
                    for k in [0.42f32, 0.24, 0.12] {
                        let far = p + (p - at) * k + UP * (0.25 * k * (p - at).len());
                        // Not from beyond the edge of the land, and not through a tree.
                        let free = self.unhidden(far, at, false);
                        if free.0 == 0 && (free.1 - far).len() < 0.01 && (over(self, far) || !over(self, p)) {
                            let g = &mut self.game;
                            (g.cine_from, g.cine_t, g.cine_len) = ([far, at], 0.0, 1.6 + 4.2 * k);
                            break;
                        }
                    }
                }
                true
            }
            C::Show(group) => {
                self.show(group);
                true
            }
            C::Hide(group) => {
                self.hide(group);
                true
            }
            C::Give(p) => {
                self.game.powers |= p;
                true
            }
            C::Rise(y, speed, thick) => {
                let g = &mut self.game;
                if g.hush_y < -50.0 {
                    g.hush_y = -44.0;
                }
                (g.hush_y_to, g.hush_y_speed, g.hush_to, g.hush_fall) = (y, speed, thick, 0.05);
                if speed >= 6.0 && g.fade > 0.9 {
                    (g.hush_y, g.hush) = (y, thick);
                }
                true
            }
            C::Wall(n, d, speed) => {
                let g = &mut self.game;
                (g.hush_n, g.hush_d, g.hush_d_speed) = (v3(n[0], 0.0, n[1]), d, speed);
                (g.hush_to, g.hush, g.hush_fall) = (0.13, max(g.hush, 0.05), 0.05);
                true
            }
            C::Calm(s) => {
                let g = &mut self.game;
                if s > 6.0 {
                    g.hush = 0.0;
                }
                (g.hush_to, g.hush_fall, g.hush_d_speed) = (0.0, 0.05 * s, 0.0);
                g.hush_y_to = -60.0;
                g.hush_y_speed = 14.0 * s;
                true
            }
            C::Check(x, z) => {
                let p = self.on_ground(x, z);
                self.game.check = if self.game.sp == sp::CLIMB || p.y < 40.0 && z == 290.5 { v3(x, TOWER_TOP, z) } else { p };
                self.game.check_yaw = self.game.cam_yaw;
                true
            }
            C::Place(x, z, yaw) => {
                self.place(x, z, yaw);
                self.game.perch = ZERO;
                true
            }
            C::Stand(x, z, yaw) => {
                let mut p = self.on_ground(x, z);
                if self.game.pl.p.y > 50.0 && abs(x) < 9.0 {
                    p.y = TOWER_TOP;
                }
                let g = &mut self.game;
                (g.pl.p, g.pl.v, g.pl.yaw, g.pl.grounded, g.pl.gliding) = (p, ZERO, yaw, 1, 0);
                for s in &mut g.pose.scarf {
                    *s = p + UP * 0.7;
                }
                true
            }
            C::Title(a, b) => {
                self.text(ui::TITLE, a);
                self.text(ui::SUB, b);
                self.game.fx.flare = 1.0;
                true
            }
            C::Play(id) => {
                if fresh {
                    let g = &mut self.game;
                    (g.sp, g.sp_t, g.sp_n, g.sp_k, g.sp_a, g.sp_b, g.sp_x) = (id, 0.0, 0, 0, 0.0, 0.0, [0.0; 24]);
                }
                self.game.sp_t += self.game.dt;
                self.game.hud[3] = -1.0;
                let done = self.play(id, fresh);
                if done {
                    self.game.sp = 0;
                    self.game.hud[3] = -1.0;
                    self.hide(SPARE);
                }
                done
            }
            C::Color(x, z, r) => {
                self.color(x, z, r);
                true
            }
            C::Drain(s) => {
                self.game.drain = s;
                true
            }
            C::Shake(s) => {
                self.game.shake = s;
                if self.game.locked != 0 {
                    // The ground is not to be trusted: the picture leans and draws nearer for a while.
                    let c = &mut self.game.fx;
                    let side = if self.game.pc % 2 == 0 { 1.0 } else { -1.0 };
                    (c.roll_to, c.zoom_to, c.zoom_rate, c.hold) = (0.075 * side * min(s, 1.0), 0.09 * min(s, 1.0), 1.5, 3.6);
                }
                true
            }
            C::Toast(s) => {
                self.text(ui::TOAST, s);
                true
            }
            C::Friend(k) => {
                self.game.mongi = k;
                true
            }
            C::Crew(n) => {
                (self.game.crew, self.game.flapjacks) = (n, 0);
                true
            }
            C::Pal(k, x, z) => {
                if k == 2 && self.game.pal == 1 {
                    self.warm_pal();
                    return true;
                }
                let g = &self.game;
                let p = if x != 0.0 || z != 0.0 { self.on_ground(x, z) } else { self.on_ground(g.pl.p.x - sin(g.pl.yaw) * 1.7, g.pl.p.z - cos(g.pl.yaw) * 1.7) };
                let to = atan2(g.pl.p.x - p.x, g.pl.p.z - p.z);
                (self.game.pal, self.game.pal_p, self.game.pal_yaw, self.game.pal_t) = (k, p, to, 0.0);
                true
            }
            C::Girl(x, z, up, yaw, mask) => {
                let mut p = self.on_ground(x, z) + UP * up;
                if self.game.pl.p.y > 54.0 && abs(x) < 9.0 {
                    p.y = TOWER_TOP;
                }
                let g = &mut self.game;
                let new = g.girl == 0;
                (g.girl, g.girl_mask, g.girl_p, g.girl_yaw) = (1, mask, p, yaw);
                self.burst(p + UP, 16, 1.8, 0xbfd8ff, 0.2);
                if new && self.game.fade < 0.6 {
                    self.decal(spr::RUNE, p, 0.4, 2.0, 2.4, 0.0, 0xa8c0ff, 0.8);
                    self.embers(p + UP * 0.3, 14, 0.9, 0xbfd8ff);
                }
                true
            }
            C::GirlGone => {
                self.game.girl = 0;
                let p = self.game.girl_p;
                self.burst(p + UP, 34, 3.0, 0x9fb8ff, 0.24);
                self.stream(p + UP, p + UP * 9.0, 14, false, 0xbfd0ff, 1.8);
                self.sound(snd::VANISH);
                true
            }
            C::Save(n) => {
                self.game.chapter = n;
                self.game.perch = ZERO;
                // Whoever plays on finds a chapter as it is for one who begins with it.
                (self.game.whale, self.game.pal, self.game.crew, self.game.tip, self.game.path_n, self.game.duck) = (0, 0, 0, 0, 0, 0.0);
                (self.game.flapjacks, self.game.cells) = (0, [0; 128]);
                self.game.save_rev += 1;
                true
            }
            C::End => false,
            _ => self.command2(c, fresh),
        }
    }

    /// Puts a scene back to where it can be tried again, after the light went out.
    pub fn retry(&mut self) {
        if self.game.sp >= 20 || self.level.realm != 0 {
            return self.retry2();
        }
        let g = &mut self.game;
        match g.sp {
            sp::RINGS | sp::HOLD | sp::SIEGE | sp::ESCAPE => {
                (g.sp_t, g.sp_n, g.sp_k, g.sp_a, g.sp_b) = (0.0, 0, 0, 0.0, 0.0);
                if g.sp == sp::ESCAPE {
                    (g.hush_y, g.hush_y_to) = (22.0, 22.0);
                }
                if g.sp == sp::HOLD {
                    g.hush_d = min(g.hush_d, 14.0);
                }
                for e in &mut g.ents {
                    if matches!(e.group, grp::SIEGE | grp::RING1) && e.kind == kind::LANTERN {
                        e.on = 1;
                    }
                    if e.kind == kind::RING {
                        e.on = 0;
                    }
                }
                self.hide(SPARE);
            }
            sp::NOTES => {}
            sp::FLEE => {
                (g.sp_t, g.sp_n) = (0.0, 0);
                (g.hush_d, g.hush_d_speed) = (-232.0, 5.0);
            }
            sp::WHALE => {
                g.sp_t = 8.0;
                g.sp_x = [0.0; 24];
            }
            sp::CLIMB => {
                g.hush_y = g.check.y - 11.0;
                g.sp_n = g.sp_k;
                for s in &mut self.level.solids[..self.level.ns] {
                    s.state = 0.0;
                }
            }
            sp::HEART => {
                // Keeps the phase, and lets the robot breathe.
                g.sp_x = [0.0; 24];
                g.sp_b = 0.0;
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

    pub fn at_times(&self, t: f32) -> bool {
        let g = &self.game;
        g.sp_t >= t && g.sp_t - g.dt < t
    }
    pub fn spare_shade(&mut self, x: f32, z: f32, top: f32) {
        let mut p = self.on_ground(x, z);
        if top > 0.0 {
            p.y = top;
        }
        for i in 0..MAX_ENTS {
            if self.game.ents[i].kind == kind::NONE {
                self.game.ents[i] = Ent { kind: kind::SHADE, group: SPARE, p, home: p, to: p, id: i as u32, ..blank() };
                return;
            }
        }
    }

    fn play(&mut self, id: u32, fresh: bool) -> bool {
        match id {
            sp::FALL => self.play_fall(fresh),
            sp::WAKE => self.play_wake(fresh),
            sp::DREAM => self.play_dream(fresh),
            sp::HOLD => self.play_hold(fresh),
            sp::RINGS => self.play_rings(fresh),
            sp::ESCAPE => self.play_escape(fresh),
            sp::WHALE => self.play_whale(fresh),
            sp::TAG => self.play_tag(fresh),
            sp::NOTES => self.play_notes(),
            sp::FLEE => self.play_flee(fresh),
            sp::MIRROR => self.play_mirror(),
            sp::SIMON => self.play_simon(fresh),
            sp::SIEGE => self.play_siege(fresh),
            sp::CLIMB => self.play_climb(fresh),
            sp::HEART => self.play_heart(fresh),
            sp::CHOICE => self.play_choice(fresh),
            20.. => self.play2(id, fresh),
            sp::SEND => self.play_send(fresh),
            _ => self.play_credits(fresh),
        }
    }

    /// Down from the door between the worlds. One steers from starlight to starlight, and each sounds the next note
    /// of the lullaby. Something that has been waiting follows from above.
    fn play_fall(&mut self, fresh: bool) -> bool {
        if fresh {
            (self.game.fade_to, self.game.fade_speed) = (0.0, 0.6);
            self.game.sp_x = [0.0; 24];
        }
        let dt = self.game.dt;
        if self.game.down & btn::NEXT != 0 && self.game.sp_t > 1.0 && self.game.sp_t < 4.0 {
            self.game.sp_t = 4.0;
        }
        let t = self.game.sp_t;
        let step = |at: f32, g: &Game| t >= at && g.sp_n < at as u32;
        for (at, who, look, line, secs) in [
            (1.0, Who::Voice, 6, "……토리.", 3.0),
            (6.0, Who::Voice, 6, "네가 어디에 있든, 무엇을 잊었든.", 4.4),
            (13.0, Who::Voice, 6, "별이 꺼지면, 나를 찾아와 줘." /*= When the star goes out, come and find me. */, 4.6),
            (20.0, Who::Hush, 7, "……토…리……", 3.0),
            (25.0, Who::Hush, 7, "가지…… 마……" /*= Don't... go... */, 3.0),
            (30.0, Who::Voice, 6, "약속이야.", 3.0),
        ] {
            if step(at, &self.game) {
                self.game.sp_n = at as u32;
                self.shout(who, look, line, secs);
                if who == Who::Hush {
                    self.sound(snd::RUMBLE);
                    self.game.shake = 0.6;
                }
                if at == 30.0 {
                    // The promise is stronger than what follows.
                    self.sound(snd::PULSE);
                    self.game.flash = 0.7;
                }
            }
        }
        if t > 4.0 && t - dt <= 4.0 {
            self.text(ui::GOAL, "별빛을 모으며 떨어지기" /*= Fall from starlight to starlight */);
            self.text(ui::KEYS, "fall");
        }
        let free = t > 4.0 && t < 32.5;
        self.game.locked = !free as u32;
        let (mx, mz) = if free { (self.game.mx, self.game.mz) } else { (0.0, 0.0) };
        let x = &mut self.game.sp_x;
        for (k, m) in [(0, mx), (1, mz)] {
            x[k + 2] = ease(x[k + 2], m * 9.5, 4.5, dt);
            x[k] += x[k + 2] * dt;
        }
        let out = (x[0] * x[0] + x[1] * x[1]).sqrt();
        if out > 8.0 {
            (x[0], x[1]) = (x[0] * 8.0 / out, x[1] * 8.0 / out);
        }
        if !free {
            (x[0], x[1]) = (ease(x[0], 0.0, 1.6, dt), ease(x[1], 0.0, 1.6, dt));
        }
        x[5] = max(x[5] - dt, 0.0);
        let (ox, oz, lean, dip) = (x[0], x[1], x[2], x[3]);
        let p = fall_line(t) + v3(ox, 0.0, oz);
        // Whatever one meets on the way down.
        for k in 0..FALL_THINGS {
            let (at, q, dark) = fall_thing(k);
            if t >= at && t - dt < at {
                let d = v3(q.x - ox, 0.0, q.z - oz).flat();
                let here = fall_line(at) + q;
                if !dark && d < 2.7 {
                    self.game.sp_k += 1;
                    let n = self.game.sp_k as usize - 1;
                    self.sound(snd::NOTE + LULLABY[n % 5]);
                    self.burst(here, 22, 6.0, 0xffe9a0, 0.22);
                    self.game.pl.squash_v = 4.0;
                    self.game.sp_x[6] = 1.0;
                } else if dark && d < 2.0 && self.game.sp_x[5] <= 0.0 {
                    self.game.sp_x[5] = 1.0;
                    self.sound(snd::HURT);
                    self.game.shake = 0.9;
                    self.burst(here, 20, 5.0, 0x5a3a8a, 0.4);
                    (self.game.sp_x[2], self.game.sp_x[3]) = ((ox - q.x) * 6.0, (oz - q.z) * 6.0);
                }
            }
        }
        self.game.sp_x[6] = max(self.game.sp_x[6] - dt * 1.6, 0.0);
        if t > 4.0 && t < 32.0 {
            self.game.hud[7] = self.game.sp_k as i32 as f32;
            self.game.hud[8] = FALL_STARS as i32 as f32;
        } else {
            self.game.hud[8] = 0.0;
        }
        // Next to where it is worth steering, for the marker.
        for k in 0..FALL_THINGS {
            let (at, q, dark) = fall_thing(k);
            if !dark && at > t + 0.15 {
                (self.game.hint, self.game.has_hint) = (fall_line(at) + q, 2);
                (self.game.sp_x[8], self.game.sp_x[9]) = (q.x - ox, q.z - oz);
                break;
            }
        }
        self.game.tip = 0;
        if t > 27.0 && t - dt <= 27.0 {
            self.sound(snd::ITEM);
            self.text(ui::TOAST, "배달 가방을 붙잡았다!" /*= You caught the delivery bag! */);
        }
        if t > 32.0 && t - dt <= 32.0 {
            self.text(ui::GOAL, "");
            self.text(ui::KEYS, "");
        }
        let g = &mut self.game;
        g.pl.p = p;
        g.pl.v = v3(0.0, -15.0, 0.0);
        g.pl.grounded = 0;
        g.pl.air_time = 1.0;
        g.pl.yaw = ease(g.pl.yaw, 0.0, 2.0, dt) + lean * 0.02;
        g.pose.roll = -lean * 0.07 + 0.12 * sin(t * 1.7);
        // From above, looking down past the robot to where it falls.
        let k = smooth(1.0, 4.5, t);
        let end = smooth(31.5, 34.0, t);
        let eye = p * 1.0 + v3(-ox * 0.35, mix(2.2, 6.4, k) + 5.0 * end, mix(-4.6, -5.2, k) - oz * 0.35);
        (g.cine, g.cine_len, g.cine_t) = (1, 0.0, 0.0);
        g.cine_to = [eye, p + v3(-ox * 0.1, mix(0.8, -1.5, k), mix(1.0, 0.4, k) + dip * 0.05)];
        for _ in 0..3 {
            let (x, z) = (self.game.rng.range(-11.0, 11.0), self.game.rng.range(-11.0, 11.0));
            self.part(spr::GLOW, p + v3(x, -16.0, z), UP * 14.0, 1.6, 0.07, 0xffe8ff);
        }
        if t > 33.0 && self.game.fade_to < 1.0 {
            self.sound(snd::VANISH);
            (self.game.fade_to, self.game.fade_speed, self.game.fade_white) = (1.0, 0.8, 1);
        }
        if t > 34.6 {
            self.game.pose.roll = 0.0;
            self.game.hud[8] = 0.0;
            self.quiet();
            return true;
        }
        false
    }

    fn play_wake(&mut self, fresh: bool) -> bool {
        let t = self.game.sp_t;
        let p = self.game.pl.p;
        if fresh {
            self.view(p + v3(-3.8, 1.2, 3.6), p + UP * 0.8, 0.0);
            self.view(p + v3(-1.6, 1.1, 2.6), p + UP * 0.95, 5.0);
            (self.game.fade_to, self.game.fade_speed) = (0.0, 0.5);
            self.game.cine_from = [p + v3(-6.0, 2.6, 6.5), p + UP * 0.6];
        }
        self.game.line_look = if t < 3.6 { 6 } else if t < 4.6 { 7 } else { 0 };
        self.game.line_who = 0;
        if self.game.rng.f() < self.game.dt * 7.0 {
            let x = self.game.rng.range(-0.5, 0.5);
            self.part(spr::PUFF, v3(1.6 + x, p.y + 1.6, -38.6), v3(0.3, 1.1, 0.0), 2.4, 0.5, 0xd6d9e2);
        }
        if self.at_times(3.6) {
            self.game.pl.squash_v = 9.0;
            self.sound(snd::TWINKLE);
        }
        if t > 5.2 {
            self.game.line_look = 0;
            return true;
        }
        false
    }

    fn play_dream(&mut self, fresh: bool) -> bool {
        let t = self.game.sp_t;
        let moon = v3(0.36, 0.42, 0.833);
        let cam = v3(-14.0, 16.0, 150.0);
        if fresh {
            let g = &mut self.game;
            (g.mood_a, g.mood_b, g.mood_len) = (mood(9), mood(9), 0.0);
            (g.fade_to, g.fade_speed) = (0.0, 0.6);
            self.view(cam, cam + moon * 10.0, 0.0);
        }
        if self.at_times(1.4) {
            self.shout(Who::Voice, 6, "잘 시간이야, 토리. 오늘도 불러 줄게.", 4.6);
        }
        let mut ring = |w: &mut World, at: f32| {
            for (k, n) in LULLABY.iter().enumerate() {
                if w.at_times(at + k as f32 * 0.95) {
                    w.sound(snd::NOTE + n);
                    w.game.sp_x[k] = 1.0;
                }
            }
        };
        ring(self, 6.6);
        ring(self, 14.6);
        if self.at_times(6.4) {
            self.shout(Who::Voice, 6, "솔… 미… 레… 미… 도.", 6.0);
        }
        if self.at_times(12.6) {
            self.shout(Who::Voice, 6, "기억이 지워져도, 노래는 남을 거야. 한 번 더.", 7.4);
        }
        if self.at_times(20.4) {
            self.shout(Who::Voice, 6, "잊어버리면 안 돼.", 3.0);
        }
        let g = &mut self.game;
        for k in 0..5 {
            g.sp_x[k] = max(g.sp_x[k] - g.dt * 0.55, 0.0);
        }
        if t > 23.5 || (g.down & btn::NEXT != 0 && t > 20.0) {
            self.quiet();
            return true;
        }
        false
    }

    fn play_hold(&mut self, fresh: bool) -> bool {
        if fresh {
            self.game.hush_d_speed = 1.6;
            for e in &mut self.game.ents {
                if e.group == grp::RING1 {
                    e.on = 1;
                }
            }
        }
        self.game.hush_d = min(self.game.hush_d, 24.5);
        let (on, _) = self.count(grp::RING1);
        let t = self.game.sp_t;
        for (k, (x, z)) in [(-15.0, 26.0), (15.0, 27.0), (-9.0, 47.0), (10.0, 46.0), (17.0, 38.0)].iter().enumerate() {
            if self.at_times(2.0 + k as f32 * 5.0) {
                self.spare_shade(*x, *z, 0.0);
                self.sound(snd::RUMBLE);
            }
        }
        self.game.sp_a += self.game.dt * on as i32 as f32 / 3.0 / 38.0;
        self.game.hud[3] = sat(self.game.sp_a);
        let mut to = None;
        for e in &self.game.ents {
            if e.group == grp::RING1 && e.on == 0 {
                to = Some(e.p);
            }
        }
        let home = self.on_ground(0.0, 32.0);
        self.guide(to.unwrap_or(home));
        if self.at_times(12.0) {
            self.shout(Who::Hush, 7, "토리…… 왜…… 대답…… 안 해……", 4.0);
        }
        let _ = t;
        if self.game.sp_a >= 1.0 {
            self.melt();
            return true;
        }
        false
    }
    /// Every shade of the scene bursts into light.
    pub fn melt(&mut self) {
        for i in 0..MAX_ENTS {
            let e = self.game.ents[i];
            if e.kind == kind::SHADE && e.state != 9 {
                self.burst(e.p + UP, 24, 4.0, 0xffe8b0, 0.24);
                self.game.ents[i] = blank();
            }
        }
        self.sound(snd::POOF);
    }

    pub fn pass_rings(&mut self, group: u32) -> u32 {
        let p = self.game.pl.p + UP * 0.8;
        // The first flight of one's life forgives more.
        let wide = if matches!(self.game.chapter, 1 | 7) { 4.8 } else { 3.1 };
        for i in 0..MAX_ENTS {
            let e = self.game.ents[i];
            if e.kind == kind::RING && e.group == group && e.on == 0 && e.id >= self.game.sp_n && (e.p - p).len() < wide {
                self.game.ents[i].on = 1;
                self.game.sp_n = e.id + 1;
                self.game.pl.light = min(self.game.pl.light + 15.0, 100.0);
                self.sound(snd::RING);
                self.burst(e.p, 24, 4.0, 0xffe27a, 0.24);
            }
        }
        self.game.sp_n
    }

    fn play_rings(&mut self, _fresh: bool) -> bool {
        let n = self.pass_rings(grp::RINGS) as usize;
        let p = self.game.pl.p;
        let left = 1.0 - self.game.sp_t / 70.0;
        if n > 0 || p.y > 43.0 {
            self.game.hud[3] = sat(left);
        } else {
            self.game.sp_t = 0.0;
        }
        // A ring that is out of reach by now gives way to the next.
        let mut n = n;
        while n > 0 && n < 4 && RING_AT[n][1] > p.y + 4.0 {
            n += 1;
        }
        let home = v3(-128.0, 52.0, 224.0);
        let to = if n == 0 && p.y < 50.0 { v3(-152.5, 54.0, 213.0) } else if n < RING_AT.len() { let r = RING_AT[n]; v3(r[0], r[1], r[2]) } else { home };
        // Between the fourth ring and the fifth the wind has to do the lifting.
        let to = if n == 4 && p.y < 55.0 { v3(-103.0, 58.0, 200.0) } else { to };
        self.game.hint = to;
        self.game.has_hint = 1;
        if left <= 0.0 && self.game.down_t <= 0.0 {
            self.text(ui::TOAST, "바람길을 놓쳤다. 다시!");
            self.game.pl.light = 0.0;
        } else if p.y < 27.0 || n > 0 && self.game.pl.grounded == 0 && p.y < to.y - 14.0 && n != 4 {
            // Too low for any ring: back to the last one.
            let at = |k: usize| v3(RING_AT[k][0], RING_AT[k][1], RING_AT[k][2]);
            let k = (self.game.sp_n as usize).min(RING_AT.len());
            if k == 0 {
                let safe = self.game.pl.safe;
                self.caught(safe, 6.0);
            } else {
                self.back_to_ring(at(k - 1), v3(to.x, at(k - 1).y, to.z), 6.0);
            }
        }
        self.game.pl.grounded != 0 && n >= 4 && (p - home).flat() < 19.0 && p.y > 49.0
    }

    /// A game of tag: whoever is chased waits, and darts off when the robot comes near.
    fn play_tag(&mut self, fresh: bool) -> bool {
        let runs = self.game.chapter == 2;
        let (first, count) = if runs { (5, 9) } else { (0, 5) };
        if fresh && runs {
            let q = TAG_AT[5];
            self.spare_shade(q[0], q[1], 0.0);
            for e in &mut self.game.ents {
                if e.group == SPARE {
                    (e.kind, e.id) = (kind::FOLK, 40);
                }
            }
            self.hide(grp::KIDS);
        }
        let n = self.game.sp_n as usize;
        let q = TAG_AT[first + n.min(count - 1)];
        let to = self.on_ground(q[0], q[1]) + if runs { ZERO } else { UP * if n % 2 == 0 { 3.0 } else { 1.6 } };
        let dt = self.game.dt;
        let mut at = to;
        if runs {
            for e in &mut self.game.ents {
                if e.group == SPARE {
                    let d = v3(to.x - e.p.x, 0.0, to.z - e.p.z);
                    let step = min(d.flat(), 7.6 * dt);
                    e.p = e.p + d.norm() * step;
                    if d.flat() > 0.2 {
                        e.yaw = atan2(d.x, d.z);
                    }
                    e.t = d.flat();
                    at = e.p;
                }
            }
            at = self.on_ground(at.x, at.z);
            for e in &mut self.game.ents {
                if e.group == SPARE {
                    e.p = at;
                }
            }
        } else {
            self.game.mongi_p = ease3(self.game.mongi_p, to, 3.6, dt);
            at = self.game.mongi_p;
        }
        self.guide(at);
        self.game.has_hint = 1;
        self.game.hud[7] = n as i32 as f32;
        self.game.hud[8] = count as i32 as f32;
        if (at - self.game.pl.p - UP * 0.8).len() < 2.3 && (at - to).flat() < 3.0 {
            self.game.sp_n += 1;
            self.sound(snd::FOUND);
            self.burst(at + UP * 0.5, 18, 3.0, 0xffe27a, 0.2);
            if self.game.sp_n as usize >= count {
                self.game.hud[8] = 0.0;
                if runs {
                    self.show(grp::KIDS);
                    for e in &mut self.game.ents {
                        if e.group == grp::KIDS {
                            e.on = 1;
                            if e.id == 1 {
                                e.p = at;
                            }
                        }
                    }
                }
                return true;
            }
        }
        false
    }

    fn play_notes(&mut self) -> bool {
        let n = self.pass_rings(grp::NOTES) as usize;
        if n as u32 != self.game.sp_k {
            self.game.sp_k = n as u32;
            self.sound(snd::NOTE + LULLABY[(n - 1).min(4)]);
        }
        let p = self.game.pl.p;
        self.game.hud[7] = n as i32 as f32;
        self.game.hud[8] = 5.0;
        if n >= NOTES_AT.len() {
            self.game.hint = v3(-128.0, 52.0, 222.0);
            self.game.has_hint = 1;
            if self.game.pl.grounded != 0 && p.y > 49.0 {
                self.game.hud[8] = 0.0;
                self.hide(grp::NOTES);
                return true;
            }
            return false;
        }
        let q = NOTES_AT[n];
        // Enough height to glide all the way there.
        let low = p.y < q[1] - 3.0 + 0.21 * v3(q[0] - p.x, 0.0, q[2] - p.z).flat();
        self.game.hint = if low && p.z < 243.0 && self.game.pl.grounded == 0 && p.y < 52.0 { v3(-128.0, 52.0, 226.0) } else if low { v3(-128.0, 70.0, 246.5) } else { v3(q[0], q[1], q[2]) };
        self.game.has_hint = 1;
        false
    }

    fn play_flee(&mut self, fresh: bool) -> bool {
        if fresh {
            self.game.whale = 1;
            self.game.whale_yaw = 0.3;
        }
        self.game.whale_p = v3(151.0, -1.4 + 0.4 * sin(self.game.time), 97.0);
        if self.at_times(5.0) {
            self.shout(Who::Hush, 7, "혼자…… 두지…… 마……", 4.0);
        }
        if self.at_times(12.0) {
            self.shout(Who::Tori, 4, "……방금, 우는 소리였어요.", 3.6);
        }
        let p = self.game.pl.p;
        let way = [[160.0, 199.0], [146.0, 189.0], [134.0, 174.0], [130.0, 158.0], [136.0, 142.0], [146.0, 124.0], [150.0, 110.0]];
        while (self.game.sp_n as usize) < 6 && (p.z < way[self.game.sp_n as usize][1] + 3.0) {
            self.game.sp_n += 1;
        }
        let q = way[self.game.sp_n as usize];
        self.game.hint = self.on_ground(q[0], q[1]);
        self.game.has_hint = 1;
        self.game.sp_n == 6 && (p - self.game.hint).flat() < 5.0
    }

    fn play_escape(&mut self, fresh: bool) -> bool {
        if fresh {
            self.game.whale = 1;
            self.game.whale_p = v3(-30.0, 22.0, 190.0);
            self.game.whale_yaw = -1.4;
        }
        let n = self.pass_rings(grp::ESCAPE) as usize;
        let p = self.game.pl.p;
        let r = CATCH_AT[n.min(3)];
        self.game.hint = if p.x < -114.0 && self.game.pl.grounded != 0 { v3(-111.0, 52.0, 224.0) } else { v3(r[0], r[1], r[2]) };
        self.game.has_hint = 1;
        self.game.hush_y_to = 60.0;
        self.game.hush_y_speed = 1.7;
        let g = &mut self.game;
        let to = if p.x > -100.0 { p + v3(2.0, -4.6, -1.0) } else { v3(-66.0, 33.0, 202.0) };
        g.whale_p = ease3(g.whale_p, to, if p.x > -100.0 { 1.5 } else { 0.5 }, g.dt);
        if p.x > -100.0 && (g.whale_p + UP * 3.2 - p).len() < 4.6 {
            g.hush_y_speed = 0.0;
            self.sound(snd::FANFARE);
            return true;
        }
        false
    }

    /// The way of the whale: from the canyon, around the lighthouse, to the ruins.
    fn whale_way(t: f32) -> V3 {
        const WAY: [[f32; 3]; 9] = [[-80.0, 38.0, 206.0], [-58.0, 38.0, 216.0], [-40.0, 46.0, 250.0], [10.0, 52.0, 256.0], [56.0, 50.0, 226.0], [92.0, 44.0, 190.0], [112.0, 32.0, 146.0], [134.0, 16.0, 102.0], [160.0, 8.0, 88.0]];
        let s = clamp(t, 0.0, 0.9999) * 6.0;
        let i = s as i32 as usize;
        let f = s - i as f32;
        let q = |k: usize| v3(WAY[k][0], WAY[k][1], WAY[k][2]);
        let (a, b, c, d) = (q(i), q(i + 1), q(i + 2), q((i + 3).min(8)));
        let cubic = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * f + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f + (3.0 * b - a - 3.0 * c + d) * f * f * f);
        v3(cubic(a.x, b.x, c.x, d.x), cubic(a.y, b.y, c.y, d.y), cubic(a.z, b.z, c.z, d.z))
    }
    fn play_whale(&mut self, fresh: bool) -> bool {
        const LONG: f32 = 92.0;
        if fresh {
            self.game.sp_a = 0.0;
        }
        let t = self.game.sp_t;
        let dt = self.game.dt;
        let k = t / LONG;
        let (at, ahead) = (World::whale_way(k), World::whale_way(k + 0.012));
        let d = ahead - at;
        let blend = sat(t * 0.6);
        let g = &mut self.game;
        g.whale_p = mix3(g.whale_p, at, blend);
        let yaw = atan2(d.x, d.z);
        let bend = turn(g.whale_yaw, yaw);
        g.whale_yaw += bend * (1.0 - exp_neg(2.0 * dt));
        g.whale_roll = ease(g.whale_roll, -bend * 1.2, 1.5, dt);
        let steer = if g.down_t > 0.0 { 0.0 } else { g.mx };
        g.sp_a = clamp(g.sp_a + steer * 5.2 * dt, -2.1, 2.1);
        let m = M34::yaw(g.whale_yaw, g.whale_p);
        g.pl.p = m.point(v3(g.sp_a, 3.26 - 0.15 * g.sp_a * g.sp_a, 0.6));
        g.pl.v = ZERO;
        (g.pl.grounded, g.pl.gliding) = (1, 0);
        g.pl.yaw = g.whale_yaw + steer * 0.5;
        // The camera rides behind.
        let back = m.point(v3(g.sp_a * 0.4, 6.4, -9.2));
        g.cam_p = if g.cine != 0 || (g.cam_p - back).len() > 60.0 { back } else { ease3(g.cam_p, back, 7.0, dt) };
        g.cam_at = m.point(v3(g.sp_a * 0.6, 2.6, 9.0));
        g.cam_yaw = g.whale_yaw;
        g.cine = 0;

        for (when, who, look, s, secs) in [
            (1.2, Who::Mongi, 0, "누리다! 하늘고래 누리가 받아 줬어!", 4.0),
            (6.0, Who::Nuri, 0, "우우우———", 3.0),
            (9.6, Who::Tori, 7, "저를… 아는 눈이에요.", 3.6),
            (13.8, Who::Mongi, 0, "몇 백 년을 산 고래인데, 누굴 태우는 건 처음 봐. 엇, 앞에!!", 4.0),
            (18.0, Who::Mongi, 0, "고요의 손이야! 왼쪽, 오른쪽으로 피해!", 4.0),
            (33.0, Who::Hush, 7, "가지…… 마……", 3.6),
            (52.0, Who::Mongi, 0, "더 빨라졌어! 꽉 잡아!", 3.6),
            (68.0, Who::Mongi, 0, "다 떨쳐 냈다! 토리, 저기 봐. 해가 져.", 4.6),
            (74.0, Who::Tori, 0, "몽이. 앞의 여섯은, 정말 별이 됐을까요?", 4.6),
            (79.4, Who::Mongi, 0, "……모르겠어. 하지만 넌 별 안 돼도 돼. 내 친구잖아.", 5.0),
            (85.4, Who::Nuri, 0, "우우———", 3.0),
        ] {
            if self.at_times(when) {
                self.shout(who, look, s, secs);
            }
        }
        if self.at_times(75.0) {
            let g = &mut self.game;
            (g.mood_a, g.mood_b, g.mood_t, g.mood_len) = (g.mood_now, mood(4), 0.0, 14.0);
        }
        // Hands of the dark come at the lanes, and seeds in between. `sp_x` holds the last one that was met.
        for n in 0..HANDS {
            let when = hand_time(n);
            let z = (when - t) * 13.0;
            if z < 1.4 && z > -0.4 && self.game.sp_x[n] == 0.0 {
                let safe = WHALE_SAFE[n];
                let lane = self.game.sp_a / 1.5;
                if abs(lane - safe) > 0.62 {
                    self.game.sp_x[n] = 1.0;
                    self.game.pl.hurt = 1.2;
                    self.game.pl.light -= 24.0;
                    self.game.shake = 0.8;
                    self.sound(snd::HURT);
                } else if z < 0.6 {
                    self.game.sp_x[n] = 2.0;
                    self.game.seeds += 1;
                    self.sound(snd::SEED);
                    self.game.pl.light = min(self.game.pl.light + 10.0, 100.0);
                }
            }
        }
        // Tells the way for the marker.
        let next = (0..HANDS).find(|n| hand_time(*n) > t).unwrap_or(HANDS - 1);
        let m = M34::yaw(self.game.whale_yaw, self.game.whale_p);
        self.game.hint = m.point(v3(WHALE_SAFE[next] * 1.5, 3.0, 9.0));
        self.game.has_hint = (t > 15.0 && t < 67.0) as u32;
        if t > LONG - 2.0 && self.game.fade_to < 1.0 {
            (self.game.fade_to, self.game.fade_speed, self.game.fade_white) = (1.0, 0.7, 0);
        }
        if t >= LONG {
            self.game.whale = 0;
            return true;
        }
        false
    }

    pub fn play_mirror(&mut self) -> bool {
        let (_, _, done) = self.trace();
        self.game.hud[3] = -1.0;
        // Points at the first mirror that does not pass the light on.
        let mut to = None;
        for e in &self.game.ents {
            if e.kind == kind::MIRROR && e.state != e.b as i32 as u32 && to.is_none() {
                to = Some(e.p);
            }
        }
        if let Some(p) = to {
            self.guide(p);
        }
        self.game.sp_a = if done { self.game.sp_a + self.game.dt } else { 0.0 };
        if self.game.sp_a > 1.0 {
            for i in 0..MAX_ENTS {
                if self.game.ents[i].kind == kind::TARGET {
                    self.game.ents[i].on = 1;
                    let p = self.game.ents[i].p + UP * 1.8;
                    self.burst(p, 44, 5.0, 0x9af0ff, 0.26);
                }
            }
            return true;
        }
        false
    }

    fn simon_round(&self) -> &'static [u32] {
        match self.game.sp_b as i32 {
            0 if self.game.chapter == 44 => &[1, 2, 4],
            1 if self.game.chapter == 44 => &[0, 4, 3, 1],
            2 if self.game.chapter == 44 => &[2, 3, 4, 1, 0, 2],
            0 if self.game.chapter == 28 => &[0, 1, 2],
            1 if self.game.chapter == 28 => &[4, 3, 2, 3],
            2 if self.game.chapter == 28 => &[0, 2, 3, 4, 3],
            0 if self.game.chapter == 30 => &[2, 3, 4],
            1 if self.game.chapter == 30 => &[4, 2, 4, 3],
            2 if self.game.chapter == 30 => &[0, 1, 2, 4, 3, 2],
            0 if self.game.chapter == 15 => &[2, 4, 3],
            1 if self.game.chapter == 15 => &[0, 2, 4, 2],
            2 if self.game.chapter == 15 => &[3, 2, 4, 1, 0],
            0 if self.game.chapter == 18 => &[3, 2, 1],
            1 if self.game.chapter == 18 => &[2, 0, 3, 4],
            2 if self.game.chapter == 18 => &[4, 4, 2, 3, 0, 1],
            0 => &[0, 2, 3],
            1 => &[4, 3, 1, 0],
            2 => &[1, 3, 4, 3, 2],
            _ => &LULLABY,
        }
    }
    pub fn play_simon(&mut self, fresh: bool) -> bool {
        // Phases: 0 the crystals sing, 1 the player answers, 2 a rest.
        let list = self.simon_round();
        let last = self.game.sp_b as i32 >= 3;
        if fresh {
            self.game.sp_a = 0.0;
        }
        self.game.sp_a += self.game.dt;
        let a = self.game.sp_a;
        match self.game.sp_k {
            0 => {
                if last {
                    if a > 0.6 {
                        let s = match self.game.chapter {
                            15 => "고래가 잠결에 부르던 노래를 멈춘다. 끝을 잊은 것 같다. 처음부터 불러 주자. 다섯 음짜리, 그 노래를.",
                            44 => "고래 모녀가 숨을 모은다. 이제 마지막. 둘이 헤어지기 전에 부르던, 다섯 음짜리 그 노래를." /*= Mother and child draw their breath. Now the last one: the song of five notes that they sang before they were parted. */,
                            28 => "산이 숨을 죽이고 기다린다. 다섯 음짜리, 여섯 꼬마가 불러 주던 그 노래를.",
                            30 => "넷째가 눈을 반짝이며 기다린다. 이번엔 너희 차례. 다섯 음짜리, 그 노래를.",
                            18 => "잡음이 귀를 기울인다. 이번엔 또리가 부르지 않는다. 둘이 함께 부르던, 다섯 음짜리 노래를.",
                            _ => "이번에는 수정이 노래하지 않는다. 돌문에 글이 새겨져 있다. '잠들기 전에 듣던 노래를.'",
                        };
                        self.shout(Who::Nobody, 0, s, 7.0);
                        (self.game.sp_k, self.game.sp_n, self.game.sp_a) = (1, 0, 0.0);
                    }
                    return false;
                }
                let k = ((a - 0.8) / 0.75).floor() as i32;
                let before = ((a - self.game.dt - 0.8) / 0.75).floor() as i32;
                if k != before && k >= 0 && (k as usize) < list.len() {
                    self.strike(list[k as usize], false);
                }
                if k >= list.len() as i32 {
                    (self.game.sp_k, self.game.sp_n, self.game.sp_a) = (1, 0, 0.0);
                }
            }
            1 => {
                let n = self.game.sp_n as usize;
                self.game.hud[7] = n as i32 as f32;
                self.game.hud[8] = list.len() as i32 as f32;
                let want = list[n.min(list.len() - 1)];
                let mut to = None;
                for e in &self.game.ents {
                    if e.kind == kind::CHIME && e.id == want {
                        to = Some(e.p);
                    }
                }
                // Points the way only after the second miss.
                if let Some(p) = to {
                    self.game.hint = p;
                    self.game.has_hint = if self.game.sp_x[0] >= 2.0 { 1 } else { 2 };
                }
                if n > 0 && self.game.sp_x[7 + n] as i32 as u32 != list[n - 1] {
                    self.sound(snd::FAIL);
                    self.game.sp_x[0] += 1.0;
                    if last {
                        let (s, t) = if self.game.sp_x[0] < 2.0 { ("토리, 꿈에서 들은 노래는? 솔로 시작했잖아. 초록 수정!", 5.0) } else { ("솔… 미… 레… 미… 도! 이거였어!", 6.0) };
                        self.shout(Who::Mongi, 0, s, t);
                    }
                    (self.game.sp_k, self.game.sp_n, self.game.sp_a) = (if last { 1 } else { 0 }, 0, -0.6);
                } else if n >= list.len() {
                    self.sound(snd::TWINKLE);
                    (self.game.sp_k, self.game.sp_a) = (2, 0.0);
                    self.game.sp_x[0] = 0.0;
                }
            }
            _ => {
                if a > 1.0 {
                    self.game.hud[8] = 0.0;
                    if last {
                        return true;
                    }
                    self.game.sp_b += 1.0;
                    (self.game.sp_k, self.game.sp_n, self.game.sp_a) = (0, 0, 0.0);
                }
            }
        }
        false
    }

    fn play_siege(&mut self, fresh: bool) -> bool {
        const LONG: f32 = 124.0;
        if fresh {
            self.show(grp::BEACON2);
            for e in &mut self.game.ents {
                if e.group == grp::BEACON2 {
                    e.on = 0;
                }
            }
        }
        let t = self.game.sp_t;
        let shades = self.game.ents.iter().filter(|e| e.group == SPARE).count();
        let want = if t < 2.5 { 0 } else if t < 24.0 { 3 } else if t < 54.0 { 5 } else { 7 };
        if shades < want && self.game.rng.f() < self.game.dt * 1.4 {
            let a = self.game.rng.range(0.0, TAU);
            self.spare_shade(sin(a) * 26.0, 141.0 + cos(a) * 26.0, 0.0);
        }
        for (when, who, look, s, secs) in [
            (3.0, Who::Mongi, 0, "온다! 그늘이 등불을 삼키기 전에 파동으로 쫓아내!", 4.5),
            (26.0, Who::Songi, 0, "토리! 저쪽에서도 와!", 3.4),
            (46.0, Who::Hush, 7, "어디…… 있니……", 3.6),
            (92.0, Who::Moram, 0, "하늘이 밝아 오네! 조금만 더!", 4.0),
            (50.0, Who::Neutari, 0, "……할 수 있어, 토리.", 3.2),
            (106.0, Who::Mongi, 0, "거의 다 왔어, 토리! 힘내!", 3.6),
        ] {
            if self.at_times(when) {
                self.shout(who, look, s, secs);
            }
        }
        let (on, _) = self.count(grp::SIEGE);
        self.game.hud[3] = sat(t / LONG);
        let me = self.game.pl.p;
        let mut best = 1e9;
        let mut to = self.on_ground(0.0, 134.0);
        for e in &self.game.ents {
            let d = (e.p - me).len();
            if e.group == grp::SIEGE && e.on == 0 && d * 0.6 < best {
                (best, to) = (d * 0.6, e.p);
            }
            if e.kind == kind::SHADE && e.state != 9 && d < best {
                (best, to) = (d, e.p);
            }
        }
        self.game.hint = to;
        self.game.has_hint = 1;
        self.siege_giant();
        if on == 0 && self.game.down_t <= 0.0 {
            self.text(ui::TOAST, "마을이 어둠에 잠겼다. 다시!");
            self.game.pl.light = 0.0;
        }
        if t >= LONG {
            self.melt();
            for e in &mut self.game.ents {
                if e.group == grp::BEACON2 || e.group == grp::SIEGE {
                    e.on = 1;
                }
            }
            return true;
        }
        false
    }

    fn play_climb(&mut self, fresh: bool) -> bool {
        let dt = self.game.dt;
        if fresh {
            (self.game.hush_y, self.game.hush_to, self.game.hush) = (6.0, 0.13, 0.06);
        }
        let p = self.game.pl.p;
        let gap = p.y - self.game.hush_y;
        self.game.hush_y_to = 200.0;
        self.game.hush_y_speed = if self.game.down_t > 0.0 || p.y < 20.0 { 0.25 } else { clamp((gap - 5.0) * 0.22, 0.22, 1.7) };
        if p.y > 55.5 {
            self.game.hush_y_speed = 0.0;
        }
        let tag = self.game.pl.on_tag;
        for s in &mut self.level.solids[..self.level.ns] {
            if s.tag < CLIMB {
                continue;
            }
            let k = s.tag - CLIMB;
            if s.state < 0.0 {
                s.state += dt * 0.28;
                if s.state >= 0.0 {
                    s.state = 0.0;
                }
            } else if (s.tag == tag || s.state > 0.0) && k % 16 != 15 && k != CLIMB_STEPS - 1 {
                s.state += dt;
                if s.state > 1.5 {
                    s.state = -1.0;
                }
            }
        }
        if tag >= CLIMB {
            let k = tag - CLIMB;
            if k > self.game.sp_n {
                self.game.sp_n = k;
            }
            if k % 16 == 15 && self.game.sp_k < k {
                self.game.sp_k = k;
                self.game.check = climb_step(k);
                self.game.check_yaw = self.game.cam_yaw;
                self.sound(snd::TWINKLE);
                match k {
                    15 => self.shout(Who::Memory, 0, "T-03: \u{201c}발밑 조심해, 막내야. 거긴 미끄러워.\u{201d}", 4.4),
                    31 => self.shout(Who::Memory, 0, "T-05: (말없이, 위쪽을 가리킨다.)", 4.0),
                    _ => self.shout(Who::Memory, 0, "T-06: \u{201c}와 줬구나. 이번엔 꼭… 같이 있어 줘.\u{201d}", 4.6),
                }
            }
        }
        let next = if p.y < TOWER.y + 1.5 { 0 } else { (self.game.sp_n + 1).min(CLIMB_STEPS) };
        let best = self.game.sp_n;
        if best > 0 && self.game.pl.grounded == 0 && self.game.pl.v.y < 0.0 && self.game.down_t <= 0.0 && p.y < climb_step(best).y - 3.2 {
            // The cloud friend catches whoever falls, and the step is whole again.
            for s in &mut self.level.solids[..self.level.ns] {
                if s.tag == CLIMB + best {
                    s.state = 0.0;
                }
            }
            self.caught(climb_step(best), 8.0);
        }
        if self.game.pl.grounded != 0 || fresh {
            self.game.sp_x[6] = p.y;
        }
        // After a fall the way starts from the step that is nearest in height to where one stood last.
        let near = clamp((self.game.sp_x[6] - TOWER.y - 1.6) / 0.565 + 1.2, 0.0, CLIMB_STEPS as f32) as i32 as u32;
        let next = next.min(near);
        self.game.hint = if next >= CLIMB_STEPS { v3(0.0, TOWER_TOP, 291.5) } else { climb_step(next) };
        self.game.has_hint = 1;
        self.game.hud[3] = sat((p.y - TOWER.y) / (TOWER_TOP - TOWER.y));
        if self.game.pl.grounded != 0 && p.y > TOWER_TOP - 0.2 {
            let g = &mut self.game;
            (g.hush_to, g.hush_y_speed) = (0.10, 0.0);
            for s in &mut self.level.solids[..self.level.ns] {
                s.state = 0.0;
            }
            return true;
        }
        false
    }

    fn play_heart(&mut self, fresh: bool) -> bool {
        let dt = self.game.dt;
        let mid = v3(TOWER.x, TOWER_TOP, TOWER.z);
        if fresh {
            self.game.check = v3(0.0, TOWER_TOP, 290.8);
            self.tears(3);
        }
        self.game.hush_y = TOWER_TOP - 9.0;
        self.game.sp_b += dt;
        let phase = self.game.sp_k;
        let me = self.game.pl.p;
        if phase < 3 {
            // Rings of dark run outward along the floor.
            let every = [4.4, 3.8, 3.2][phase as usize];
            if (self.game.sp_b / every) as i32 != ((self.game.sp_b - dt) / every) as i32 {
                for k in 0..3 {
                    if self.game.sp_x[k] == 0.0 {
                        self.game.sp_x[k] = 2.0;
                        self.sound(snd::RUMBLE);
                        break;
                    }
                }
            }
            for k in 0..3 {
                let r = self.game.sp_x[k];
                if r <= 0.0 {
                    continue;
                }
                let r = r + dt * 5.2;
                self.game.sp_x[k] = if r > 12.5 { 0.0 } else { r };
                if abs((me - mid).flat() - r) < 0.45 && me.y < TOWER_TOP + 0.55 {
                    self.hurt(20.0, mid);
                }
            }
        }
        if phase == 1 || phase == 2 {
            // Drops of dark fall where a mark warns.
            if (self.game.sp_b / 1.5) as i32 != ((self.game.sp_b - dt) / 1.5) as i32 {
                for k in 0..5 {
                    let o = 4 + k * 3;
                    if self.game.sp_x[o + 2] <= 0.0 {
                        let (a, r) = (self.game.rng.range(0.0, TAU), self.game.rng.range(0.0, 3.0));
                        let q = me + v3(sin(a) * r, 0.0, cos(a) * r);
                        let from = q - mid;
                        let q = if from.flat() > 10.0 || from.flat() < 2.6 { me } else { q };
                        (self.game.sp_x[o], self.game.sp_x[o + 1], self.game.sp_x[o + 2]) = (q.x, q.z, 1.5);
                        break;
                    }
                }
            }
            for k in 0..5 {
                let o = 4 + k * 3;
                let t = self.game.sp_x[o + 2];
                if t > 0.0 {
                    self.game.sp_x[o + 2] = max(t - dt, 0.0);
                    if t - dt <= 0.0 {
                        let q = v3(self.game.sp_x[o], TOWER_TOP, self.game.sp_x[o + 1]);
                        self.burst(q, 14, 4.0, 0x9a6ae0, 0.24);
                        self.sound(snd::LAND);
                        if (q - me).flat() < 1.3 && me.y < TOWER_TOP + 2.0 {
                            self.hurt(22.0, q);
                        }
                    }
                }
            }
        }
        let turn_by = self.game.time * [0.28, 0.40, 0.55, 0.0][phase as usize & 3];
        let mut alive = 0;
        let mut to = v3(0.0, TOWER_TOP, 291.0);
        let mut best = 1e9;
        for e in &mut self.game.ents {
            if e.kind == kind::TEAR && e.on == 0 {
                alive += 1;
                let a = turn_by + e.id as f32 * TAU / 3.0;
                e.p = mid + v3(sin(a) * TEAR_FAR, 0.9 + 0.3 * sin(self.game.time * 2.0 + e.id as f32), cos(a) * TEAR_FAR);
                let d = (e.p - me).len();
                if d < best {
                    (best, to) = (d, e.p);
                }
            }
        }
        self.game.hint = to;
        self.game.has_hint = 1;
        if phase < 3 {
            self.game.hud[7] = 3.0 - alive as f32;
            self.game.hud[8] = 3.0;
            if alive == 0 {
                self.game.sp_k += 1;
                self.game.sp_x = [0.0; 24];
                self.game.sp_n = 0;
                self.game.shake = 1.0;
                self.sound(snd::RUMBLE);
                self.hide(SPARE);
                if phase == 0 {
                    self.shout(Who::Hush, 7, "아파…… 혼자…… 너무…… 오래……", 4.5);
                    self.tears(3);
                } else if phase == 1 {
                    self.shout(Who::Hush, 7, "왜…… 왔어…… 도망치라고…… 했잖아……", 4.5);
                    self.tears(3);
                    for k in 0..3 {
                        let a = k as f32 * 2.1;
                        self.spare_shade(sin(a) * 8.0, 300.0 + cos(a) * 8.0, TOWER_TOP);
                    }
                } else {
                    self.shout(Who::Tori, 4, "우는 소리예요. 이건… 그 노래?", 5.0);
                    self.text(ui::GOAL, "끊긴 자장가를 이어서 불러 주기");
                    self.text(ui::KEYS, "simon");
                    self.game.music = 0;
                    let g = &mut self.game;
                    (g.mood_a, g.mood_b, g.mood_t, g.mood_len) = (g.mood_now, mood(3), 0.0, 6.0);
                    for k in 0..5u32 {
                        let a = PI + (k as f32 - 2.0) * 0.34;
                        for i in 0..MAX_ENTS {
                            if self.game.ents[i].kind == kind::NONE {
                                let p = mid + v3(sin(a) * 7.6, 0.0, cos(a) * 7.6);
                                self.game.ents[i] = Ent { kind: kind::CHIME, group: SPARE, id: 4 - k, p, ..blank() };
                                break;
                            }
                        }
                    }
                }
            }
            return false;
        }
        // The dark hums the song and forgets its end. The robot finishes it.
        let n = (self.game.sp_n as usize).min(5);
        self.game.hud[7] = n as i32 as f32;
        self.game.hud[8] = 5.0;
        let want = LULLABY[n.min(4)];
        for e in &self.game.ents {
            if e.kind == kind::CHIME && e.id == want {
                self.game.hint = e.p;
            }
        }
        self.game.has_hint = if self.game.sp_x[20] >= 2.0 { 1 } else { 2 };
        if self.game.sp_b > 9.0 && n == 0 {
            self.game.sp_b = 0.0;
            self.game.sp_x[21] = 0.01;
        }
        if self.game.sp_x[21] > 0.0 && n == 0 {
            let t = self.game.sp_x[21];
            self.game.sp_x[21] = t + dt;
            for k in 0..3 {
                let at = 0.4 + k as f32 * 0.9;
                if t < at && t + dt >= at {
                    self.strike(LULLABY[k], false);
                }
            }
            if t > 3.4 {
                self.game.sp_x[21] = 0.0;
            }
        }
        if n > 0 && self.game.sp_x[7 + n] as i32 as u32 != LULLABY[n - 1] {
            self.game.sp_n = 0;
            self.game.sp_x[20] += 1.0;
            self.sound(snd::FAIL);
            self.shout(Who::Hush, 0, "……아니야…… 그 노래가…… 아니야……", 3.0);
        } else if n >= 5 {
            self.game.sp_x[22] += dt;
            if self.game.sp_x[22] > 1.4 {
                self.game.hud[8] = 0.0;
                self.game.shake = 1.0;
                self.sound(snd::FANFARE);
                return true;
            }
        }
        false
    }
    pub fn road_voice(&mut self, n: usize) {
        self.shout(Who::Memory, 0, ROAD[(n.max(1) - 1) % 6], 4.6);
    }
    fn tears(&mut self, n: u32) {
        for id in 0..n {
            for i in 0..MAX_ENTS {
                if self.game.ents[i].kind == kind::NONE || (self.game.ents[i].kind == kind::TEAR && self.game.ents[i].on != 0) {
                    self.game.ents[i] = Ent { kind: kind::TEAR, group: SPARE, id, ..blank() };
                    break;
                }
            }
        }
    }

    fn play_choice(&mut self, fresh: bool) -> bool {
        // 0 asks, 1 the lonely answer plays out.
        if fresh {
            self.game.sp_k = 0;
        }
        if self.game.sp_k == 0 {
            self.game.hud[18] = if self.game.sp_t > 0.5 { 1.0 } else { 0.0 };
            if self.game.sp_t > 0.5 && self.game.down & btn::RIGHT != 0 {
                self.game.hud[18] = 0.0;
                self.sound(snd::TWINKLE);
                return true;
            }
            if self.game.sp_t > 0.5 && self.game.down & btn::LEFT != 0 {
                self.game.hud[18] = 0.0;
                (self.game.sp_k, self.game.sp_t) = (1, 0.0);
                self.sound(snd::LIGHT);
            }
            return false;
        }
        let t = self.game.sp_t;
        if self.at_times(0.2) || (t < 0.1 && self.game.sp_n == 0) {
            self.game.sp_n = 1;
            self.shout(Who::Nobody, 6, "머리 위 불이 하얗게 타오른다. 따뜻하고, 조금 외롭다. 여섯도 이런 기분이었을까.", 5.4);
            (self.game.fade_to, self.game.fade_speed, self.game.fade_white) = (0.75, 0.2, 1);
        }
        if self.at_times(5.6) {
            self.shout(Who::Mongi, 0, "……토…리…… 빛은…… 나눠도…………", 4.2);
        }
        if self.at_times(9.8) {
            self.shout(Who::Tori, 7, "……맞아요. 혼자 할 필요가 없어요!", 3.4);
            (self.game.fade_to, self.game.fade_speed) = (0.0, 0.6);
        }
        if t > 12.6 {
            (self.game.sp_k, self.game.sp_t, self.game.sp_n) = (0, 0.0, 0);
        }
        false
    }

    fn play_send(&mut self, fresh: bool) -> bool {
        if fresh {
            self.game.music = 13;
            self.view(v3(-46.0, 74.0, 232.0), v3(10.0, 30.0, 180.0), 2.0);
        }
        if self.at_times(8.5) {
            self.view(v3(-34.0, 66.0, 262.0), v3(0.0, 62.0, 300.0), 5.0);
        }
        for (when, who, look, s, secs) in [
            (1.6, Who::Moram, 0, "모두 등불을 들게! 토리에게 보내는 걸세!", 3.6),
            (5.4, Who::Songi, 0, "토리, 받아! 우리 불이야!", 3.0),
            (8.6, Who::Nuri, 0, "우우우우———", 2.6),
            (11.4, Who::Memory, 0, "T-01, T-02, T-03, T-04, T-05, T-06: \u{201c}우리도 있어.\u{201d}", 4.2),
            (15.8, Who::Tori, 5, "빛은, 나눠도 줄지 않아!", 3.6),
        ] {
            if self.at_times(when) {
                self.shout(who, look, s, secs);
            }
        }
        if self.at_times(3.0) || self.at_times(6.4) || self.at_times(9.6) || self.at_times(12.6) {
            self.sound(snd::TWINKLE);
        }
        if self.at_times(18.4) {
            (self.game.fade_to, self.game.fade_speed, self.game.fade_white) = (1.0, 0.8, 1);
        }
        self.game.tower = sat((self.game.sp_t - 16.0) * 0.4);
        if self.game.sp_t > 20.2 {
            (self.game.fade_to, self.game.fade_speed) = (0.0, 0.45);
            self.quiet();
            return true;
        }
        false
    }

    fn play_credits(&mut self, fresh: bool) -> bool {
        const VIEWS: [([f32; 3], [f32; 3]); 7] = [
            ([-30.0, 14.0, 104.0], [0.0, 4.0, 140.0]),
            ([40.0, 22.0, 100.0], [10.0, 6.0, 150.0]),
            ([110.0, 20.0, 120.0], [160.0, 0.0, 168.0]),
            ([120.0, 34.0, 230.0], [40.0, 30.0, 270.0]),
            ([-60.0, 70.0, 250.0], [0.0, 50.0, 300.0]),
            ([-190.0, 66.0, 236.0], [-130.0, 40.0, 190.0]),
            ([-34.0, 20.0, -40.0], [0.0, 10.0, 30.0]),
        ];
        const EACH: f32 = 7.0;
        let t = self.game.sp_t;
        let i = (t / EACH) as i32 as usize;
        if fresh || (t / EACH) as i32 != ((t - self.game.dt) / EACH) as i32 {
            if i + 1 < VIEWS.len() {
                let ((p, q), (p2, q2)) = (VIEWS[i], VIEWS[i + 1]);
                let a = |v: [f32; 3]| v3(v[0], v[1], v[2]);
                self.view(mix3(a(p), a(p2), 0.35), mix3(a(q), a(q2), 0.2), EACH + 1.0);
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
        if self.at_times(40.0) {
            (self.game.fade_to, self.game.fade_speed, self.game.fade_white) = (1.0, 0.5, 0);
            self.game.music = 0;
        }
        if self.at_times(43.6) {
            self.sound(snd::CLICK);
            self.shout(Who::Voice, 0, "치직— ……여기는 별 너머. T-08, 응답하라. ……T-08, 들리는가.", 6.4);
        }
        if t > 51.0 {
            self.game.hud[25] = 0.0;
            self.game.whale = 0;
            self.game.cine = 0;
            self.quiet();
            return true;
        }
        false
    }
}

/// The lane that is free of each hand of the dark: left, middle or right.
pub const HANDS: usize = 18;
pub const WHALE_SAFE: [f32; HANDS] = [1.0, -1.0, 0.0, 1.0, 0.0, -1.0, 1.0, -1.0, 0.0, -1.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 1.0, -1.0];
/// When each comes; the last ones come faster.
pub fn hand_time(n: usize) -> f32 {
    if n < 12 { 19.0 + n as f32 * 2.9 } else { 54.4 + (n - 12) as f32 * 2.2 }
}
