//! The third part: its commands, creatures to pet, rest, the star garden, and the scenes with rules of their own.

use crate::World;
use crate::frame::*;
use crate::game::*;
use crate::level::*;
use crate::math::*;
use crate::models::id;
use crate::play2::tip;
use crate::realm3::*;
use crate::scenes::SPARE;
use crate::story::*;
use crate::story3::*;

/// Things that a scene puts up for itself.
const OWN: u32 = 98;
pub const CRITTERS: u32 = 202;
pub const PLOTS: u32 = 203;
/// Asks an automatic player to sit down.
pub const TIP_REST: u32 = 128;

/// Creatures: world, which one, x and z.
pub const CRITTER_AT: [(u32, u32, f32, f32); 40] = [
    (0, 0, 9.0, -14.0), (0, 0, 12.0, -12.0), (0, 0, -20.0, 170.0), (0, 1, 24.0, 160.0), (0, 1, 26.0, 158.4), (0, 1, 22.6, 157.0), (0, 2, -18.0, 12.0), (0, 2, 30.0, 122.0),
    (1, 3, 14.0, 42.0), (1, 3, -10.0, 118.0), (2, 4, 10.0, 56.0), (2, 4, -6.0, 96.0), (3, 5, 8.0, 44.0), (3, 5, -10.0, 112.0), (4, 6, 6.0, 52.0), (4, 6, -8.0, 120.0), (5, 7, 8.0, 48.0), (5, 7, -9.0, 118.0),
    (7, 8, -3.0, 66.0), (7, 8, 11.0, 84.0), (7, 8, 44.0, 150.0), (7, 9, 4.0, 40.0), (7, 9, 94.0, 98.0), (7, 9, -92.0, 90.0), (7, 10, 6.0, 118.0), (7, 10, 7.4, 119.0), (7, 10, 60.0, 196.0),
    (8, 11, -100.0, 130.0), (8, 11, -122.0, 140.0), (8, 11, 8.0, 252.0), (8, 12, 4.0, 52.0), (8, 12, 10.0, 34.0),
    (9, 13, 8.0, 34.0), (9, 13, -20.0, 128.0), (9, 14, -8.0, 56.0), (9, 14, -100.0, 158.0), (9, 14, -118.0, 262.0),
    (10, 15, 5.0, 34.0), (10, 15, -8.0, 124.0), (10, 15, 6.0, 240.0),
];
pub fn critter_mesh(k: u32) -> usize {
    [id::BUNNY, id::DUCK, id::HEDGEHOG, id::SQUIRREL, id::TURTLE, id::OWL, id::FISH, id::CAT, id::FROG, id::CRAB, id::OTTER_FLOAT, id::SALAMANDER, id::MOLE, id::SHEEP, id::SNAIL, id::STARBABY][(k as usize).min(15)]
}
/// Beds for star flowers, on the north meadow of the village.
pub const PLOT_AT: [[f32; 2]; 12] = [[-14.0, 178.0], [-11.0, 178.0], [-8.0, 178.0], [8.0, 178.0], [11.0, 178.0], [14.0, 178.0], [-14.0, 182.0], [-11.0, 182.0], [-8.0, 182.0], [8.0, 182.0], [11.0, 182.0], [14.0, 182.0]];
const PLOT_COST: u32 = 3;

/// What the hammer plays, and when: beats, and which note.
pub const HAMMER: [(f32, u32); 30] = [
    (0.0, 0), (1.0, 2), (2.0, 4), (3.0, 2), (4.0, 1), (6.0, 1), (7.0, 2), (8.0, 0), (10.0, 2), (11.0, 4), (12.0, 5), (13.0, 4), (14.0, 2), (15.0, 1),
    (16.0, 4), (17.0, 2), (17.5, 1), (18.0, 2), (19.0, 0), (20.0, 5), (21.0, 4), (21.5, 2), (22.0, 1), (23.0, 2), (24.0, 4), (24.5, 4), (25.0, 5), (26.0, 6), (27.0, 6), (28.0, 7),
];
/// When each of the sheep clears the fence, in beats.
pub const FLOCK: [(f32, u32); 30] = [
    (0.0, 0), (2.0, 1), (4.0, 2), (6.0, 4), (8.0, 4), (9.0, 2), (10.0, 1), (12.0, 0), (14.0, 2), (15.0, 2), (16.0, 4), (18.0, 5), (19.0, 4), (20.0, 2), (22.0, 1),
    (24.0, 0), (25.0, 1), (26.0, 2), (27.0, 4), (29.0, 5), (30.0, 5), (30.5, 5), (31.0, 4), (33.0, 2), (34.0, 1), (35.0, 2), (36.0, 1), (38.0, 4), (39.0, 6), (40.0, 7),
];
/// The lullaby for eight, one robot to a note: beats, and who sings.
pub const LULLABY8: [(f32, u32); 32] = [
    (0.0, 4), (1.0, 2), (2.0, 1), (3.0, 2), (4.0, 0), (6.0, 1), (7.0, 3), (8.0, 2),
    (12.0, 4), (13.0, 2), (14.0, 1), (15.0, 2), (16.0, 5), (18.0, 4), (19.0, 2), (20.0, 1),
    (24.0, 5), (25.0, 3), (26.0, 2), (27.0, 3), (28.0, 1), (30.0, 4), (31.0, 5), (32.0, 6),
    (36.0, 0), (37.0, 2), (38.0, 1), (39.0, 2), (40.0, 4), (42.0, 5), (44.0, 6), (48.0, 7),
];
/// The sound of each of the eight notes, from the first robot to the eighth.
pub const VOICE: [u32; 8] = [20, 21, 22, 60, 23, 24, 61, 62];
/// Where the eight stand around the bed.
pub const CHOIR: [[f32; 3]; 8] = [[-6.6, 246.4, 1.2], [-5.6, 250.4, 1.6], [-3.4, 253.6, 2.4], [0.0, 255.0, 3.1], [3.4, 253.6, 3.8], [5.6, 250.4, 4.6], [5.0, 245.6, 5.4], [1.6, 243.6, 0.2]];

fn at4(q: &[f32; 4]) -> V3 {
    v3(q[0], q[1], q[2])
}
/// A smooth way through places, `t` from 0 to 1, and its heading.
pub fn along4(way: &[[f32; 4]], t: f32) -> (V3, f32) {
    let n = way.len();
    let s = clamp(t, 0.0, 0.9999) * (n - 1) as f32;
    let i = s as i32 as usize;
    let f = s - i as f32;
    let q = |k: i32| at4(&way[(k.max(0) as usize).min(n - 1)]);
    let k = i as i32;
    let (a, b, c, d) = (q(k - 1), q(k), q(k + 1), q(k + 2));
    let p = (b * 2.0 + (c - a) * f + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (f * f) + (b * 3.0 - a - c * 3.0 + d) * (f * f * f)) * 0.5;
    let v = (c - a) + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (2.0 * f) + (b * 3.0 - a - c * 3.0 + d) * (3.0 * f * f);
    (p, atan2(v.x, v.z))
}

impl World {
    pub fn command3(&mut self, c: &'static C, _fresh: bool) -> bool {
        match *c {
            C::Jump(n) => {
                let mut at = 0;
                while let Some(c) = cmd(at) {
                    if matches!(c, C::Save(k) if *k == n) {
                        break;
                    }
                    at += 1;
                }
                // The runner goes on with the one after this.
                self.game.pc = at - 1;
            }
            C::Shot(p, at, secs) => {
                // Over the lake one measures from the water, not from its bed.
                let high = |w: &World, x: f32, z: f32| { let q = w.on_ground(x, z); if w.level.realm == 7 { v3(x, max(q.y, 0.0), z) } else { q } };
                let a = high(self, p[0], p[2]) + UP * p[1];
                let b = high(self, at[0], at[2]) + UP * at[1];
                // On the lighthouse one stands high above the ground.
                let up = if self.level.realm == 0 && p[1] > 50.0 { v3(0.0, p[1] - a.y, 0.0) } else { ZERO };
                let up2 = if self.level.realm == 0 && p[1] > 50.0 { v3(0.0, at[1] - b.y, 0.0) } else { ZERO };
                self.view(a + up, b + up2, secs);
            }
            C::Giant(k, x, y, z, s) => {
                let g = &mut self.game;
                if g.giant == 0 {
                    g.giant_lid = 0.0;
                }
                g.giant = k;
                if k != 0 {
                    (g.giant_p, g.giant_s) = (v3(x, y, z), s);
                }
            }
            C::Unseen(k) => self.game.unseen = k,
            C::Tower(k) => {
                self.game.tower = k;
                self.game.beacons = if k > 0.5 { 15 } else { 0 };
            }
            C::Tower2(k) => self.game.tower2 = k,
            C::Lights(k) => self.game.lights = k,
            C::Fest(k) => self.game.fest = k,
            C::Moon(k) => self.game.moon_to = k,
            C::Fx(kind, x, up, z, size) => {
                let p = if up >= 1000.0 { v3(x, up - 1000.0, z) } else { self.on_ground(x, z) + UP * up };
                self.script_fx(kind, p, size);
            }
            C::Lens(zoom, roll, secs) => {
                let c = &mut self.game.fx;
                (c.zoom_to, c.roll_to, c.zoom_rate, c.hold) = (zoom, roll, 1.6 / max(secs, 0.1), 1e9);
            }
            C::Slow(k, secs) => (self.game.slow, self.game.slow_t) = (k, secs),
            C::Snap => {
                self.game.snap = 1.0;
                self.game.flash = 1.0;
            }
            _ => {}
        }
        true
    }

    /// What a loaded game brings along besides its chapter.
    pub fn begin3(&mut self, chapter: u32, pets: u32, garden: u32) {
        let g = &mut self.game;
        (g.unseen, g.giant, g.lights, g.fest, g.snap, g.slow_t, g.resting, g.rest_t, g.drawn, g.wet_t) = (0, 0, 0, 0, 0.0, 0.0, 0, 0.0, 0, 0.0);
        g.tower2 = if chapter >= 19 { 1.0 } else { 0.0 };
        (g.pets, g.garden) = (pets, garden);
        (g.moon, g.moon_to, g.paint) = (0.0, 0.0, 0);
        for d in &mut g.drops {
            d[3] = 0.0;
        }
        self.scatter3();
    }
    /// Creatures and flower beds, which are there from the start.
    pub fn scatter3(&mut self) {
        self.hide(CRITTERS);
        self.hide(PLOTS);
        let realm = self.level.realm;
        for (n, (r, k, x, z)) in CRITTER_AT.iter().enumerate() {
            if *r != realm {
                continue;
            }
            let mut p = self.on_ground(*x, *z);
            if matches!(*k, 6 | 15) {
                p = p + UP * 1.1;
            }
            let i = self.thing(kind::CRITTER, CRITTERS, p);
            (self.game.ents[i].id, self.game.ents[i].yaw, self.game.ents[i].b) = (*k, n as f32 * 1.7, n as f32 * 0.77);
        }
        if realm == 0 && self.game.chapter >= 20 {
            for (k, q) in PLOT_AT.iter().enumerate() {
                let p = self.on_ground(q[0], q[1]);
                let i = self.thing(kind::PLOT, PLOTS, p);
                let on = self.game.garden >> k & 1;
                (self.game.ents[i].id, self.game.ents[i].on, self.game.ents[i].a) = (k as u32, on, if on != 0 { 1.0 } else { 0.0 });
            }
        }
    }

    pub fn verb3(&self, e: &Ent) -> &'static str {
        match e.kind {
            kind::CRITTER if e.t <= 0.0 && self.game.sp == 0 => "쓰다듬기",
            kind::SHEEP if e.state == 0 => "쓰다듬기",
            kind::PLOT if e.on == 0 && self.game.seeds >= PLOT_COST => "별씨앗 심기",
            _ => "",
        }
    }
    pub fn use3(&mut self, i: usize) {
        let e = self.game.ents[i];
        match e.kind {
            kind::CRITTER => {
                let new = self.game.pets >> e.id & 1 == 0;
                self.game.pets |= 1 << e.id;
                (self.game.ents[i].on, self.game.ents[i].t, self.game.ents[i].a) = (1, 26.0, 1.0);
                self.hearts(e.p);
                self.game.pl.light = min(self.game.pl.light + 25.0, 100.0);
                if new {
                    self.text(ui::TOAST, PETS[e.id as usize & 15].0);
                    self.game.save_rev += 1;
                }
            }
            kind::SHEEP => {
                let n = self.game.ents.iter().filter(|o| o.kind == kind::SHEEP && o.state == 1).count();
                (self.game.ents[i].state, self.game.ents[i].b) = (1, n as i32 as f32);
                self.hearts(e.p);
                self.sound(snd::BAA);
            }
            _ => {
                self.game.seeds -= PLOT_COST;
                self.game.garden |= 1 << e.id;
                (self.game.ents[i].on, self.game.ents[i].a) = (1, 0.0);
                self.sound(snd::ITEM);
                self.burst(e.p + UP * 0.3, 14, 2.0, 0xffe08a, 0.18);
                self.game.save_rev += 1;
                if self.game.garden == 4095 {
                    self.sound(snd::FANFARE);
                    self.text(ui::TOAST, "별꽃밭이 가득 찼다");
                    self.game.fest = 1;
                }
            }
        }
    }
    fn hearts(&mut self, p: V3) {
        self.sound(snd::PET);
        for k in 0..6 {
            let a = k as f32 * 1.047 + self.game.time;
            self.part(spr::HEART, p + v3(sin(a) * 0.35, 0.7, cos(a) * 0.35), v3(sin(a) * 0.5, 1.5, cos(a) * 0.5), 1.3, 0.24, 0xff8ab0);
        }
    }

    /// What a step sounds like here.
    pub fn step_sound(&self, p: V3) -> u32 {
        match self.level.realm {
            1 => snd::STEP_SNOW,
            2 => snd::STEP_SAND,
            7 => if self.on_ground(p.x, p.z).y < 0.05 && p.y < 0.2 { snd::STEP_WATER } else { snd::STEP_WOOD },
            8 | 10 => snd::STEP_WOOD,
            _ => if self.game.pl.wet != 0 { snd::STEP_WATER } else { snd::STEP },
        }
    }
    /// The next stone of the bridge that only the water shows, on the way to the weaver's islet or back, and
    /// whether the marker may show it at once.
    pub fn glass_way(&self, to: V3) -> Option<(V3, bool)> {
        let p = self.game.pl.p;
        let far = |q: V3| v3(q.x - LOOM.x, 0.0, q.z - LOOM.z).flat();
        let inward = far(to) < 15.0;
        let home = far(p) < 13.0;
        if inward && home || !inward && far(p) > 36.0 {
            return None;
        }
        let mut steps = [ZERO; 8];
        let mut n = 0;
        for s in &self.level.solids[..self.level.ns] {
            if s.tag == GLASS_STEP && n < 8 {
                steps[n] = s.p + UP * s.h;
                n += 1;
            }
        }
        if n == 0 {
            return None;
        }
        let mut near = (1e9, 0);
        for (k, q) in steps[..n].iter().enumerate() {
            let d = (*q - p).flat();
            if d < near.0 {
                near = (d, k);
            }
        }
        // In the air one keeps to the stone one leapt for.
        let h = self.game.hint;
        if self.game.pl.grounded == 0 && p.y > 0.1 && steps[..n].iter().any(|q| (*q - h).len() < 0.6) {
            return Some((h, !inward));
        }
        let on = near.0 < 1.5 && p.y > 0.25;
        let k = near.1;
        if inward {
            let first = far(p) > 35.0;
            if first {
                return Some((steps[0], true));
            }
            return Some((if !on { steps[k] } else if k + 1 < n { steps[k + 1] } else { to }, false));
        }
        if home && !(on && k + 1 == n) {
            return Some((steps[n - 1], true));
        }
        Some((if !on && k > 0 { steps[k] } else if k > 0 { steps[k - 1] } else { v3(-36.0, 0.0, 157.0) }, true))
    }
    /// A ring that runs over the water.
    pub fn drop_ring(&mut self, p: V3, strength: f32) {
        let g = &mut self.game;
        g.drops[g.drop_at] = [p.x, p.z, 0.0, strength];
        g.drop_at = (g.drop_at + 1) % 10;
    }

    /// The rules that hold everywhere in a world, and what lives by itself.
    pub fn rules(&mut self) {
        let dt = self.game.dt;
        let time = self.game.time;
        let realm = self.level.realm;
        let me = self.game.pl.p;
        let free = self.game.locked == 0 && self.game.down_t <= 0.0;
        for d in &mut self.game.drops {
            if d[3] > 0.0 {
                d[2] += dt;
                if d[2] > 3.0 {
                    d[3] = 0.0;
                }
            }
        }
        {
            let g = &mut self.game;
            g.rumble = max(g.rumble - dt * 2.4, 0.0);
            g.snap = max(g.snap - dt * 0.32, 0.0);
            let open = match g.giant { 1 => 0.88, 2 => 0.46, 3 => 0.0, _ => 0.0 };
            // It blinks slowly, and longer each time.
            let blink = if g.giant == 1 { smooth(0.30, 0.0, abs(fract(time * 0.13) - 0.5) * 7.0) } else { 0.0 };
            g.giant_lid = ease(g.giant_lid, open * (1.0 - blink), 2.2, dt);
            g.ambience = match (g.chapter, realm) {
                (32, _) => 7,
                (30 | 31, _) => 10,
                (_, 0) => if g.mood_now.lamp > 0.9 { 2 } else { 1 },
                (_, 1) => 9,
                (_, 2) => if g.mood_now.lamp > 0.9 { 2 } else { 9 },
                (_, 3) => 2,
                (_, 4) => 8,
                (_, 5) => if g.mood_now.sun_disc > 0.5 { 7 } else { 3 },
                (_, 7) => 4,
                (_, 8) => 5,
                (_, 9) => 2,
                (_, 10) => 10,
                _ => 1,
            };
            if g.assist & 2 != 0 {
                g.shake = 0.0;
            }
            if g.assist & 4 != 0 {
                g.flash = min(g.flash, 0.25);
            }
        }
        self.rest(free);
        self.dusk();
        // One hears one's own heart when there is little light left.
        if free && self.game.pl.light < 32.0 && self.game.pl.light > 0.0 && fract(time * 1.15) < dt * 1.15 {
            self.sound(44);
            self.game.rumble = max(self.game.rumble, 0.3);
        }

        if realm == 7 {
            // Every step draws a ring, and deep water carries one back.
            let g = &self.game;
            let low = me.y < 0.12 && g.sp != sp::DRIFT;
            if low && g.pl.grounded != 0 {
                let beat = (g.pl.stride / PI) as i32 != ((g.pl.stride - g.pl.v.flat() * dt * 1.45) / PI) as i32;
                if beat && g.pl.v.flat() > 0.6 {
                    self.drop_ring(me, 0.7);
                    self.splash(me, 3, 1.4);
                } else if g.pl.air_time == 0.0 && g.pl.squash_v < -4.0 {
                    self.drop_ring(me, 1.4);
                    self.splash(me, 10, 2.8);
                    self.sound(snd::SPLASH);
                }
            }
            if self.game.pl.wet != 0 && free && self.game.sp != sp::DRIFT {
                self.game.wet_t += dt;
                if self.game.wet_t > 0.7 {
                    self.game.wet_t = 0.0;
                    let safe = self.game.pl.safe;
                    (self.game.pl.p, self.game.pl.v, self.game.cam_p) = (safe + UP * 1.6, ZERO, ZERO);
                    self.sound(snd::VANISH);
                    self.burst(safe + UP, 14, 3.0, 0xffffff, 0.3);
                    self.text(ui::TOAST, "물이 깊다. 몽이가 건져 줬다!");
                }
            } else {
                self.game.wet_t = 0.0;
            }
            // What cannot be seen still treads on the water.
            if self.game.unseen != 0 && self.game.noise > 0.0 && fract(time * 2.4) < dt * 2.4 {
                let p = self.game.noise_p;
                self.drop_ring(p + v3(sin(time * 7.0), 0.0, cos(time * 5.0)) * 1.6, 1.8);
                self.splash(v3(p.x, 0.0, p.z), 8, 3.4);
            }
            if self.game.unseen != 0 {
                for i in 0..MAX_ENTS {
                    let e = self.game.ents[i];
                    if e.kind == kind::SHADE && e.state != 9 && fract(time * 0.9 + i as f32 * 0.37) < dt * 0.9 {
                        self.drop_ring(e.p, 0.8);
                    }
                }
            }
        }
        if realm == 8 {
            if free && self.game.sp != sp::DASH {
                for (x, z, r) in LAVA_POOLS {
                    let d = v3(me.x - x, 0.0, me.z - z);
                    if d.flat() < r - 0.2 && me.y < self.on_ground(x, z).y + 0.5 {
                        self.hurt(24.0, v3(x, me.y, z));
                        self.sound(snd::LAVA);
                    }
                }
            }
            if self.game.chapter == 27 && self.game.sp == 0 && fract(time / 5.2) < dt / 5.2 {
                self.sound(snd::SNORE_IN);
            }
            if self.game.chapter == 27 && self.game.sp == 0 && fract(time / 5.2 + 0.7) < dt / 5.2 {
                self.sound(snd::SNORE_OUT);
            }
        }
        if realm == 9 {
            // Steps that are there while one's light is low, and a little longer.
            let low = self.game.pl.dim > 0.45 || self.game.pl.hold > 0.0;
            let near = abs(me.x + 112.0) < 12.0 && me.z > 190.0 && me.z < 250.0;
            for s in &mut self.level.solids[..self.level.ns] {
                if s.tag == DIM_STEP {
                    s.state = if low { 0.0 } else if s.state >= 0.0 { if s.state + dt > 0.9 { -1.0 } else { s.state + dt } } else { s.state };
                }
            }
            if near && free && self.game.sp == 0 && self.game.chapter == 26 && me.z < 244.0 {
                self.game.tip = tip::DIM;
            } else if self.game.sp == 0 && self.game.tip == tip::DIM {
                self.game.tip = 0;
            }
        }
        for i in 0..MAX_ENTS {
            match self.game.ents[i].kind {
                kind::CRITTER => self.update_critter(i),
                kind::PLOT => {
                    let e = &mut self.game.ents[i];
                    if e.on != 0 {
                        e.a = min(e.a + dt * 0.022, 1.0);
                    }
                }
                _ => {}
            }
        }
        if self.game.fest & 1 != 0 && self.game.rng.f() < dt * 26.0 {
            let (a, b) = { let r = &mut self.game.rng; (r.range(-9.0, 9.0), r.range(-9.0, 9.0)) };
            let c = [0xff8ab0, 0xffd45a, 0x7ad0ff, 0x8ff0a0, 0xc69aff, 0xffffff][(self.game.rng.next() >> 7) as usize % 6];
            let at = self.game.cam_at;
            self.part(spr::PETAL, v3(at.x + a, at.y + 6.0, at.z + b), v3(sin(time + a) * 0.8, -1.7, cos(time + b) * 0.8), 5.5, 0.12, c);
        }
    }
    fn splash(&mut self, p: V3, n: u32, speed: f32) {
        for _ in 0..n {
            let (a, s) = { let r = &mut self.game.rng; (r.range(0.0, TAU), r.range(0.5, 1.0)) };
            self.part(spr::SPARK, p + UP * 0.1, v3(sin(a) * s * speed * 0.5, s * speed, cos(a) * s * speed * 0.5), 0.5, 0.10, 0xeafaff);
        }
    }

    /// Sitting down for a while.
    fn rest(&mut self, free: bool) {
        let dt = self.game.dt;
        let g = &mut self.game;
        let may = free && g.pl.grounded != 0 && g.hush < 0.02 && g.pl.wet == 0 && matches!(g.sp, 0 | sp::SIT);
        if may && g.down & btn::REST != 0 {
            g.resting ^= 1;
            g.rest_t = 0.0;
            g.cam_idle = 2.0;
        }
        if !may && g.sp != sp::DRIFT {
            g.resting = 0;
        }
        if g.resting != 0 {
            g.rest_t += dt;
            if fract(g.rest_t * 0.5) < dt * 0.5 && g.rest_t > 9.0 {
                let p = g.pl.p + UP * 1.9;
                self.part(spr::GLOW, p, v3(0.25, 0.5, 0.0), 1.8, 0.16, 0xdfe8ff);
            }
        }
    }

    fn update_critter(&mut self, i: usize) {
        let g = &self.game;
        let dt = g.dt;
        let mut e = g.ents[i];
        let me = g.pl.p;
        let d = v3(me.x - e.p.x, 0.0, me.z - e.p.z);
        let far = d.flat();
        if far > 60.0 {
            return;
        }
        e.t = max(e.t - dt, 0.0);
        e.a = max(e.a - dt * 0.8, 0.0);
        // Those that were petted trot along for a while, and all of them come near somebody who rests.
        let follows = e.t > 0.0 && far < 16.0 || g.resting != 0 && g.rest_t > 2.0 && far < 14.0;
        let t = g.time * 0.21 + e.b * 5.0;
        let stroll = e.home + v3(sin(floor2(t) * 2.3 + e.b), 0.0, cos(floor2(t) * 1.7 + e.b * 3.0)) * 2.2;
        let near = 1.5 + 0.5 * fract(e.b);
        let goal = if follows { me - d.norm() * near } else { stroll };
        let v = v3(goal.x - e.p.x, 0.0, goal.z - e.p.z);
        let speed = if follows { 4.4 } else { 0.8 } * if matches!(e.id, 4 | 14) { 0.45 } else { 1.0 };
        let mut go = 0.0;
        if v.flat() > 0.25 && (far > near || !follows) {
            let step = v.norm() * min(v.flat(), speed * dt);
            let q = e.p + step;
            if let Some((_, h)) = self.land.ground(q.x, q.z, 1e9) {
                let up = if matches!(e.id, 6 | 15) { 1.1 + 0.25 * sin(g.time * 1.3 + e.b * 7.0) } else { 0.0 };
                if abs(h + up - e.p.y) < 1.6 {
                    e.p = v3(q.x, ease(e.p.y, h + up, 10.0, dt), q.z);
                    go = 1.0;
                }
            }
            e.yaw += turn(e.yaw, atan2(v.x, v.z)) * (1.0 - exp_neg(7.0 * dt));
        } else if far < 6.0 {
            e.yaw += turn(e.yaw, atan2(d.x, d.z)) * (1.0 - exp_neg(4.0 * dt));
        }
        e.to.x = ease(e.to.x, go, 8.0, dt);
        self.game.ents[i] = e;
    }

    // ---------------------------------------------------------------- scenes

    pub fn play3(&mut self, id: u32, fresh: bool) -> bool {
        match id {
            sp::METEOR => self.play_meteor(fresh),
            sp::DRIFT => self.play_drift(fresh),
            sp::HERD => self.play_herd(fresh),
            sp::SNORE => self.play_snore(fresh),
            sp::FORGE => self.play_beat(fresh, &HAMMER),
            sp::SONG => self.play_beat(fresh, &LULLABY8),
            sp::COUNT => self.play_beat(fresh, &FLOCK),
            sp::ERUPT => self.play_erupt(fresh),
            sp::BIRDS => self.play_birds(fresh),
            sp::DRAW => self.play_draw(fresh),
            sp::SIT => self.play_sit(fresh),
            sp::STARE => self.play_stare(fresh),
            60.. => self.play4(id, fresh),
            _ => self.play_last(fresh),
        }
    }
    pub fn retry3(&mut self) {
        self.retry4();
        let g = &mut self.game;
        match g.sp {
            sp::METEOR => g.sp_x = [0.0; 24],
            sp::SNORE => g.sp_a = 0.0,
            sp::ERUPT => {
                g.sp_x = [0.0; 24];
                g.hush_d = min(g.hush_d, g.hush_n.dot(g.pl.p) - 26.0);
            }
            _ => {}
        }
    }

    /// Stars that fall, and from the fifth on also dark ones: four at a time, each as x, z, time, kind, and
    /// how long it takes.
    fn play_meteor(&mut self, _fresh: bool) -> bool {
        let q = self.course()[0];
        let dt = self.game.dt;
        let me = self.game.pl.p;
        let all = q[3] as i32 as u32;
        self.game.sp_a -= dt;
        let quick = 1.0 - 0.35 * sat(self.game.sp_n as i32 as f32 / q[3]);
        if self.game.sp_a <= 0.0 && self.game.sp_t > 1.2 {
            self.game.sp_a = 1.55 * quick;
            for k in 0..4 {
                if self.game.sp_x[k * 5 + 2] == 0.0 {
                    let (a, r) = { let r = &mut self.game.rng; (r.range(0.0, TAU), r.f().sqrt()) };
                    let (x, z) = (q[0] + sin(a) * r * q[2], q[1] + cos(a) * r * q[2]);
                    self.game.sp_k += 1;
                    let dark = self.game.sp_n >= 4 && self.game.sp_k % 3 == 0;
                    // Dark ones fall where somebody is.
                    let (x, z) = if dark { (me.x + self.game.pl.v.x * 0.6, me.z + self.game.pl.v.z * 0.6) } else { (x, z) };
                    let o = k * 5;
                    (self.game.sp_x[o], self.game.sp_x[o + 1], self.game.sp_x[o + 2]) = (x, z, 0.001);
                    (self.game.sp_x[o + 3], self.game.sp_x[o + 4]) = (if dark { 1.0 } else { 0.0 }, if dark { 1.7 } else { 2.7 * quick });
                    self.sound(snd::FALLING);
                    break;
                }
            }
        }
        let mut best = (1e9, me);
        for k in 0..4 {
            let o = k * 5;
            let t = self.game.sp_x[o + 2];
            if t == 0.0 {
                continue;
            }
            let long = self.game.sp_x[o + 4];
            let dark = self.game.sp_x[o + 3] > 0.5;
            let p = self.on_ground(self.game.sp_x[o], self.game.sp_x[o + 1]);
            let d = (p - me).flat();
            let t2 = t + dt;
            self.game.sp_x[o + 2] = t2;
            if !dark {
                let late = max(long - t, 0.0) * 0.5 + d * 0.2;
                if late < best.0 {
                    best = (late, p);
                }
            }
            if t2 < long {
                continue;
            }
            if dark {
                self.game.sp_x[o + 2] = 0.0;
                self.burst(p + UP * 0.4, 22, 5.0, 0x8a6ad0, 0.26);
                self.sound(snd::RUMBLE);
                self.game.shake = max(self.game.shake, 0.35);
                if d < 1.7 && me.y < p.y + 2.5 {
                    self.hurt(16.0, p);
                }
            } else if d < if t < long { 1.9 } else { 1.5 } && abs(me.y - p.y) < 3.2 {
                self.game.sp_x[o + 2] = 0.0;
                self.game.sp_n += 1;
                self.sound(snd::CAUGHT);
                self.burst(me + UP * 1.4, 24, 3.4, 0xffe08a, 0.24);
                self.game.cooldown = 0.3;
            } else {
                if t < long {
                    self.sound(snd::POOF);
                    self.burst(p + UP * 0.3, 12, 2.6, 0xffe9b0, 0.2);
                }
                if t2 > long + 4.0 {
                    self.game.sp_x[o + 2] = 0.0;
                    self.burst(p + UP * 0.5, 12, 2.6, 0xffe08a, 0.18);
                }
            }
        }
        (self.game.hint, self.game.has_hint) = (best.1, if best.0 < 1e8 { 1 } else { 0 });
        self.game.hud[7] = self.game.sp_n.min(all) as i32 as f32;
        self.game.hud[8] = q[3];
        self.game.sp_n >= all
    }

    pub const LOTUSES: usize = 15;
    /// Where the lotus `k` floats beside the way of the boat.
    pub fn lotus(&self, k: usize) -> V3 {
        let (p, yaw) = along4(self.course(), (k as f32 + 1.0) / (World::LOTUSES as f32 + 1.0));
        let side = [1.5, -1.6, 0.2, -1.9, 1.9][k % 5];
        v3(p.x + cos(yaw) * side, 0.05, p.z - sin(yaw) * side)
    }
    /// A calm ride in a boat. Every lotus that it brushes sings.
    fn play_drift(&mut self, fresh: bool) -> bool {
        let way = self.course();
        let dt = self.game.dt;
        if fresh {
            self.game.ttori = 2;
            self.game.cam_p = ZERO;
            self.game.cam_yaw = along4(way, 0.02).1;
            self.game.cam_pitch = -0.2;
        }
        let mut long = 0.0;
        for k in 1..way.len() {
            long += (at4(&way[k]) - at4(&way[k - 1])).len();
        }
        let g = &mut self.game;
        g.sp_a += dt * 2.75 * smooth(0.0, 3.0, g.sp_t);
        let (p, yaw) = along4(way, g.sp_a / long);
        g.sp_x[0] = ease(g.sp_x[0], g.mx * 2.0, 2.2, dt);
        g.sp_b = clamp(g.sp_b + g.sp_x[0] * dt, -2.6, 2.6);
        let at = v3(p.x + cos(yaw) * g.sp_b, 0.04 + 0.03 * sin(g.time * 1.4), p.z - sin(yaw) * g.sp_b);
        let fwd = v3(sin(yaw), 0.0, cos(yaw));
        g.pl.p = at + UP * 0.36 - fwd * 0.5;
        g.pl.v = fwd * 2.4;
        (g.pl.grounded, g.pl.gliding, g.pl.yaw, g.pl.wet) = (1, 0, yaw, 0);
        g.pl.squash = 1.0;
        (g.sp_x[1], g.sp_x[2], g.sp_x[3], g.sp_x[4]) = (at.x, at.y, at.z, yaw);
        (g.ttori_p, g.ttori_yaw, g.pose2.sit) = (at + UP * 0.38 + fwd * 0.75, yaw + 0.5 * sin(g.time * 0.4), 1.0);
        g.hud[3] = sat(g.sp_a / long);
        if fract(g.sp_t * 1.6) < dt * 1.6 {
            self.drop_ring(at + fwd * 1.9, 0.6);
        }
        let mut next = None;
        for k in 0..World::LOTUSES {
            let q = self.lotus(k);
            let d = q - at;
            if self.game.sp_k >> k & 1 == 0 {
                if d.flat() < 1.9 {
                    self.game.sp_k |= 1 << k;
                    self.sound(VOICE[LULLABY8[self.game.sp_n as usize % 32].1 as usize]);
                    self.game.sp_n += 1;
                    self.burst(q + UP * 0.5, 16, 2.2, 0xffc0dc, 0.2);
                    self.part(spr::NOTE, q + UP * 0.8, UP * 0.9, 1.8, 0.4, 0xffe27a);
                } else if d.dot(fwd) > 0.5 && next.is_none() {
                    next = Some(d.dot(v3(cos(yaw), 0.0, -sin(yaw))));
                }
            }
        }
        self.game.tip = match next { Some(s) if s > 0.4 => tip::RIGHT, Some(s) if s < -0.4 => tip::LEFT, _ => 0 };
        self.game.has_hint = 0;
        if self.game.sp_a >= long {
            (self.game.pose2.sit, self.game.pl.v) = (0.0, ZERO);
            return true;
        }
        false
    }

    /// Sheep of cloud trot along behind whoever petted them, and jump into their pen one by one.
    fn play_herd(&mut self, fresh: bool) -> bool {
        const SAID: [&str; 10] = ["하나아……", "두우울……", "세에엣…… 하암", "넷…… 쿨. 아, 넷!", "다서엇……", "여섯…… 여섯 맞나?", "일고옵……", "여덟…… 쿠울……", "아홉! 안 잤다!", "여어얼……"];
        let list = self.course();
        let n = list.len() - 1;
        let pen = self.on_ground(list[0][0], list[0][1]);
        let r = list[0][2];
        let dt = self.game.dt;
        let time = self.game.time;
        let me = self.game.pl.p;
        if fresh {
            for (k, q) in list.iter().enumerate().skip(1) {
                let p = self.on_ground(q[0], q[1]);
                let i = self.thing(kind::SHEEP, OWN, p);
                (self.game.ents[i].id, self.game.ents[i].yaw) = (k as u32, k as f32 * 2.1);
            }
        }
        let mut line = [MAX_ENTS; 12];
        for i in 0..MAX_ENTS {
            let e = &self.game.ents[i];
            if e.kind == kind::SHEEP && e.state == 1 {
                line[(e.b as i32 as usize).min(11)] = i;
            }
        }
        // Closes gaps in the line.
        let mut count = 0;
        for k in 0..12 {
            if line[k] < MAX_ENTS {
                self.game.ents[line[k]].b = count as f32;
                line[count] = line[k];
                count += 1;
            }
        }
        let close = (me - pen).flat() < r + 5.6;
        let mut ahead = me;
        let mut last = 0.0;
        for k in 0..count {
            let i = line[k];
            let mut e = self.game.ents[i];
            let d = v3(ahead.x - e.p.x, 0.0, ahead.z - e.p.z);
            let far = d.flat();
            last = max(last, (e.p - me).flat());
            let gap = if k == 0 { 2.0 } else { 1.45 };
            if far > gap {
                e.p = e.p + d.norm() * min(far - gap, min(2.0 + far * 1.2, 6.1) * dt);
                e.p.y = self.on_ground(e.p.x, e.p.z).y;
                e.yaw += turn(e.yaw, atan2(d.x, d.z)) * (1.0 - exp_neg(9.0 * dt));
            }
            e.a = far;
            ahead = e.p;
            if far > 13.0 {
                // Left behind, and nodded off.
                e.state = 0;
                self.game.ents[i] = e;
                self.sound(snd::BAA);
                break;
            }
            if close && k == 0 && (e.p - pen).flat() < r + 9.0 && self.game.sp_b <= 0.0 {
                (e.state, e.t, e.home) = (2, 0.0, e.p);
                let (a, s) = (e.id as f32 * 2.4, r * 0.62 * fract(e.id as f32 * 0.618));
                e.to = self.on_ground(pen.x + sin(a) * s, pen.z + cos(a) * s);
                self.game.sp_b = 0.62;
                self.sound(snd::JUMP);
            }
            self.game.ents[i] = e;
        }
        self.game.sp_b -= dt;
        let mut near = (1e9, me);
        let mut done = 0;
        for i in 0..MAX_ENTS {
            let mut e = self.game.ents[i];
            if e.kind != kind::SHEEP {
                continue;
            }
            match e.state {
                0 => {
                    let d = (e.p - me).flat();
                    if d < near.0 {
                        near = (d, e.p);
                    }
                    if fract(time * 0.4 + e.id as f32 * 0.31) < dt * 0.4 {
                        self.part(spr::GLOW, e.p + UP * 1.2, v3(0.2, 0.5, 0.0), 1.6, 0.14, 0xe6ecff);
                    }
                }
                2 => {
                    e.t += dt * 1.25;
                    let t = min(e.t, 1.0);
                    e.p = mix3(e.home, e.to, t) + UP * (sin(t * PI) * 2.2);
                    let d = e.to - e.home;
                    e.yaw = atan2(d.x, d.z);
                    if e.t >= 1.0 {
                        e.state = 3;
                        let k = self.game.sp_n as usize;
                        self.game.sp_n += 1;
                        self.sound(snd::BAA);
                        self.burst(e.p + UP * 0.4, 12, 2.4, 0xffffff, 0.24);
                        self.shout(Who::Nod, 0, SAID[k.min(9)], 1.8);
                    }
                }
                3 => {
                    done += 1;
                    e.yaw += 0.4 * dt * sin(time * 0.5 + e.id as f32);
                }
                _ => {}
            }
            self.game.ents[i] = e;
        }
        self.game.hud[7] = done as i32 as f32;
        self.game.hud[8] = n as i32 as f32;
        let gate = self.on_ground(pen.x, pen.z - r - 3.6);
        let to = if count >= 3 || near.0 > 1e8 { gate } else { near.1 };
        self.guide(to);
        self.game.tip = if last > 6.5 || count > 0 && close && self.game.ents[line[0]].state == 1 && (me - gate).flat() < 2.0 { tip::STAY } else { 0 };
        done as usize >= n
    }

    /// The mountain snores, and wakes from what it hears while it does not.
    fn play_snore(&mut self, fresh: bool) -> bool {
        let list = self.course();
        let dt = self.game.dt;
        if fresh {
            self.game.sp_b = 7.4;
            self.game.sp_x[1] = 0.0;
        }
        // Each round is two breaths and a silence, whose length differs.
        let k = self.game.sp_x[2];
        let still = 2.3 + 0.9 * fract(k * 0.618);
        let t = self.game.sp_x[1];
        let t2 = t + dt;
        self.game.sp_x[1] = t2;
        let when = |s: f32| t <= s && t2 > s;
        if when(0.01) || when(3.1) {
            self.sound(snd::SNORE_IN);
        }
        if when(1.5) || when(4.6) {
            self.sound(snd::SNORE_OUT);
        }
        if when(6.0) {
            self.shout(Who::Mongi, 0, "(……멈췄다!)", 1.2);
        }
        let silent = t2 > 6.5;
        if t2 > 6.5 + still {
            (self.game.sp_x[1], self.game.sp_x[2]) = (0.0, k + 1.0);
        }
        self.game.sp_x[0] = ease(self.game.sp_x[0], if silent { 1.0 } else if t2 > 6.0 { 0.5 } else { 0.0 }, 7.0, dt);
        let me = self.game.pl.p;
        let speed = self.game.pl.v.flat();
        let loud = if silent && self.game.locked == 0 { max(speed - 3.1, 0.0) * 0.34 + if self.game.pl.grounded == 0 { 0.7 } else { 0.0 } } else { -0.22 };
        self.game.sp_a = max(self.game.sp_a + loud * dt, 0.0);
        self.game.hud[3] = sat(self.game.sp_a);
        if self.game.sp_a >= 1.0 && self.game.down_t <= 0.0 {
            self.game.sp_a = 0.0;
            self.game.shake = 1.4;
            self.sound(snd::RUMBLE);
            self.shout(Who::Mountain, 0, "크흥?! ……누구……냐……", 2.4);
            self.hurt(26.0, v3(me.x, me.y, me.z + 6.0));
        }
        let n = (self.game.sp_n as usize).min(list.len() - 1);
        let to = self.on_ground(list[n][0], list[n][1]);
        self.guide(to);
        self.game.tip = if silent || t2 > 6.2 { tip::DIM } else { 0 };
        if (me - to).flat() < list[n][2] {
            self.game.sp_n += 1;
            (self.game.check, self.game.check_yaw) = (me, self.game.cam_yaw);
            return self.game.sp_n as usize >= list.len();
        }
        false
    }

    /// One button, on the beat. The song is made of what one hits.
    pub fn play_beat(&mut self, fresh: bool, notes: &'static [(f32, u32)]) -> bool {
        let q = self.course()[0];
        let (beat, song) = (q[2], matches!(self.game.sp, sp::SONG | sp::DAWN | sp::STAGE));
        let dt = self.game.dt;
        let mid = self.on_ground(q[0], q[1]);
        if fresh {
            self.game.sp_b = -4.0 * beat;
            for k in 0..8 {
                self.game.sp_x[k] = 0.0;
            }
            if self.game.sp == sp::COUNT {
                (self.game.pl.p, self.game.pl.yaw) = (self.on_ground(q[0] - 2.9, q[1] - 6.6), 0.35);
                self.view(mid + v3(0.0, 2.5, -10.6), mid + v3(0.0, 1.1, 0.0), 1.2);
            } else if self.game.sp == sp::SONG {
                self.view(mid + v3(-6.0, 5.2, -14.6), mid + v3(0.0, 1.6, 0.6), 1.6);
            } else if song {
                let c = crate::play4::singer(6);
                (self.game.pl.p, self.game.pl.yaw, self.game.pl.v) = (self.on_ground(mid.x + c.x, mid.z + c.z), PI + 0.3, ZERO);
                self.view(mid + v3(-2.6, 3.0, -9.0), mid + v3(0.0, 1.7, 2.4), 1.6);
            } else {
                let p = mid + v3(0.0, 0.0, -1.5);
                (self.game.pl.p, self.game.pl.yaw, self.game.pl.v) = (p, 0.0, ZERO);
                self.view(mid + v3(3.7, 2.7, -4.6), mid + UP * 1.0, 1.2);
            }
        }
        let g = &mut self.game;
        g.pl.v = ZERO;
        let before = g.sp_b;
        g.sp_b += dt;
        let t = g.sp_b;
        for k in 0..8 {
            g.sp_x[k] = max(g.sp_x[k] - dt * 1.6, 0.0);
        }
        g.sp_x[9] = max(g.sp_x[9] - dt * 3.0, 0.0);
        // Four beats to count in, and a quiet one all along.
        let tick = (before / beat).floor() != (t / beat).floor();
        if tick && (t < 0.0 || !song) {
            self.sound(snd::CLICK);
        }
        let n = self.game.sp_n as usize;
        let pressed = self.game.down & (btn::JUMP | btn::USE) != 0;
        let mut said = 0;
        if n < notes.len() {
            let gap = t - notes[n].0 * beat;
            if pressed && gap > -0.26 {
                let who = notes[n].1 as usize & 7;
                self.game.sp_n += 1;
                self.game.sp_k += 1;
                self.game.sp_x[who] = 1.0;
                self.game.sp_x[9] = 1.0;
                self.game.sp_x[10] = if abs(gap) < 0.10 { 2.0 } else { 1.0 };
                self.sound(VOICE[who]);
                said = if abs(gap) < 0.10 { snd::PERFECT } else { snd::GOOD };
                if song {
                    let c = if self.game.sp == sp::SONG { v3(CHOIR[who][0], 0.0, CHOIR[who][1]) } else { v3(q[0], 0.0, q[1]) + crate::play4::singer(who) };
                    let p = self.on_ground(c.x, c.z) + UP * 2.0;
                    self.part(spr::NOTE, p, UP * 1.3, 1.6, 0.46, KIN_COLOR[who]);
                    self.burst(p, 10, 2.4, KIN_COLOR[who], 0.2);
                } else if self.game.sp == sp::COUNT {
                    self.sound(snd::BAA);
                    self.burst(mid + UP * 1.7, 12, 2.6, 0xffffff, 0.2);
                    self.game.cooldown = 0.2;
                } else {
                    self.sound(snd::HAMMER);
                    self.game.cooldown = 0.16;
                    self.game.pl.squash_v = 4.0;
                    self.game.rumble = 0.5;
                    self.game.shake = max(self.game.shake, 0.12);
                    self.burst(mid + UP * 1.15, 22, 5.0, if abs(gap) < 0.10 { 0xffe08a } else { 0xff9a4a }, 0.18);
                }
            } else if gap > 0.24 {
                // Missed: the song goes on, a little thinner.
                self.game.sp_n += 1;
                self.game.sp_x[10] = 0.0;
                said = snd::MISS;
            }
        }
        if said != 0 {
            self.sound(said);
        }
        let g = &mut self.game;
        g.hud[7] = g.sp_k as i32 as f32;
        g.hud[8] = notes.len() as i32 as f32;
        g.hud[3] = g.sp_n as i32 as f32 / notes.len() as f32;
        let next = (g.sp_n as usize).min(notes.len() - 1);
        let gap = t + dt - notes[next].0 * beat;
        g.tip = if (g.sp_n as usize) < notes.len() && gap > -0.012 { tip::JUMP } else { 0 };
        g.has_hint = 0;
        if g.sp_n as usize >= notes.len() && t > notes[notes.len() - 1].0 * beat + beat * 2.4 {
            // Each new try asks for a little less.
            let need = [0.62, 0.45, 0.25, 0.0][(g.sp_x[12] as i32 as usize).min(3)];
            if g.sp_k as i32 as f32 >= notes.len() as f32 * need {
                g.cine = 0;
                return true;
            }
            (g.sp_n, g.sp_k, g.sp_b) = (0, 0, -4.0 * beat);
            g.sp_x[12] += 1.0;
            self.text(ui::TOAST, "아깝다. 처음부터 한 번 더!");
        }
        false
    }

    /// Down the mountain, with fire at one's heels and rocks from above.
    fn play_erupt(&mut self, fresh: bool) -> bool {
        let list = self.course();
        let dt = self.game.dt;
        let me = self.game.pl.p;
        if fresh {
            let g = &mut self.game;
            (g.hush_n, g.hush_d) = (v3(0.0, 0.0, -1.0), -me.z - 26.0);
            (g.hush, g.hush_to, g.hush_fall, g.hush_d_speed) = (0.06, 0.15, 0.05, 0.0);
            g.sp_a = 1.0;
        }
        let g = &mut self.game;
        let gap = -me.z - g.hush_d;
        if g.down_t <= 0.0 && g.sp_t > 1.2 {
            g.hush_d += clamp(4.9 + (gap - 12.0) * 0.22, 3.4, 9.5) * dt;
        }
        g.shake = max(g.shake, 0.10 + 0.25 * sat(1.0 - gap * 0.06));
        g.hud[3] = sat(gap / 34.0);
        if gap < 0.5 && g.down_t <= 0.0 {
            g.pl.light -= 55.0 * dt;
        }
        g.sp_a -= dt;
        if g.sp_a <= 0.0 {
            g.sp_a = 1.15;
            for k in 0..4 {
                let o = k * 5;
                if g.sp_x[o + 2] == 0.0 {
                    let (a, r) = (g.rng.range(0.0, TAU), g.rng.range(0.0, 4.5));
                    let ahead = g.pl.v * 1.2;
                    (g.sp_x[o], g.sp_x[o + 1], g.sp_x[o + 2]) = (me.x + ahead.x + sin(a) * r, me.z + ahead.z + cos(a) * r, 0.001);
                    (g.sp_x[o + 3], g.sp_x[o + 4]) = (1.0, 1.5);
                    break;
                }
            }
        }
        for k in 0..4 {
            let o = k * 5;
            let t = self.game.sp_x[o + 2];
            if t == 0.0 {
                continue;
            }
            self.game.sp_x[o + 2] = t + dt;
            if t + dt >= 1.5 {
                self.game.sp_x[o + 2] = 0.0;
                let p = v3(self.game.sp_x[o], me.y, self.game.sp_x[o + 1]);
                let p = v3(p.x, self.land.ground(p.x, p.z, 1e9).map_or(me.y, |g| g.1), p.z);
                self.burst(p + UP * 0.3, 26, 6.0, 0xff8a3a, 0.3);
                self.sound(snd::LAVA);
                self.game.shake = max(self.game.shake, 0.5);
                if (p - me).flat() < 1.7 && abs(me.y - p.y) < 2.6 {
                    self.hurt(20.0, p);
                }
            }
        }
        let n = (self.game.sp_n as usize).min(list.len() - 1);
        let to = self.on_ground(list[n][0], list[n][1]);
        self.guide(to);
        if (me - to).flat() < 4.0 || n + 1 < list.len() && me.z < list[n][1] - 1.0 && self.game.pl.grounded != 0 && (me - to).flat() < 14.0 {
            self.game.sp_n += 1;
            (self.game.check, self.game.check_yaw) = (me, self.game.cam_yaw);
            if self.game.sp_n as usize >= list.len() {
                (self.game.hush, self.game.hush_to) = (0.0, 0.0);
                return true;
            }
        }
        false
    }

    /// Birds come to whoever stands still.
    fn play_birds(&mut self, _fresh: bool) -> bool {
        let q = self.course()[0];
        let dt = self.game.dt;
        let mid = self.on_ground(q[0], q[1]);
        let me = self.game.pl.p;
        let there = (me - mid).flat() < q[2];
        let calm = there && self.game.pl.v.flat() < 0.5 && self.game.pl.grounded != 0;
        let all = q[3] as i32 as u32;
        self.game.sp_a = if calm { self.game.sp_a + dt } else { max(self.game.sp_a - dt * 3.0, 0.0) };
        for k in 0..self.game.sp_n as usize {
            self.game.sp_x[k] = min(self.game.sp_x[k] + dt * 0.55, 1.0);
        }
        if calm && self.game.sp_a > 2.4 && self.game.sp_n < all {
            self.game.sp_x[self.game.sp_n as usize] = 0.001;
            self.game.sp_n += 1;
            self.game.sp_a = 0.0;
            self.sound(VOICE[self.game.sp_n as usize % 8]);
        }
        if self.game.pl.v.flat() > 2.4 && self.game.sp_n > 0 {
            // Off they go, two at a time.
            for _ in 0..2 {
                if self.game.sp_n > 0 {
                    self.game.sp_n -= 1;
                    self.burst(me + UP * 1.6, 8, 3.0, 0xffffff, 0.16);
                }
            }
            self.sound(snd::GLIDE);
            self.game.sp_a = -1.0;
            self.text(ui::TOAST, "새들이 놀라 날아갔다");
        }
        self.guide(mid);
        self.game.tip = if there { tip::STAY } else { 0 };
        self.game.hud[7] = self.game.sp_n as i32 as f32;
        self.game.hud[8] = q[3];
        self.game.sp_n >= all && self.game.sp_a > 2.2
    }

    /// Joins stars on the ground into a drawing, one after another.
    fn play_draw(&mut self, _fresh: bool) -> bool {
        let list = self.course();
        let n = self.game.sp_n as usize;
        self.game.hud[7] = n as i32 as f32;
        self.game.hud[8] = list.len() as i32 as f32;
        self.game.drawn = self.game.pc as u32 + 1;
        if n >= list.len() {
            self.game.sp_a += self.game.dt;
            return self.game.sp_a > 0.8;
        }
        let to = self.on_ground(list[n][0], list[n][1]);
        self.guide(to);
        let me = self.game.pl.p;
        if (me - to).flat() < 1.6 && abs(me.y - to.y) < 2.5 {
            self.game.sp_n += 1;
            self.sound(VOICE[n % 8]);
            self.burst(to + UP * 0.5, 14, 2.6, 0xffe9a8, 0.2);
        }
        false
    }

    /// Sitting down for a while, next to somebody.
    fn play_sit(&mut self, fresh: bool) -> bool {
        let q = self.course()[0];
        let to = self.on_ground(q[0], q[1]);
        let me = self.game.pl.p;
        let near = (me - to).flat() < q[2];
        if fresh {
            self.game.sp_a = 0.0;
        }
        if near && self.game.resting != 0 {
            self.game.sp_a += self.game.dt;
        } else if self.game.sp_a <= 0.0 {
            // Nobody talks before one sits.
            self.game.tell_t = 0.0;
        }
        (self.game.hint, self.game.has_hint) = (to, if near { 2 } else { 1 });
        self.game.tip = if near && self.game.resting == 0 { TIP_REST | tip::STAY } else if near { tip::STAY } else { 0 };
        self.game.hud[3] = sat(self.game.sp_a / q[3]);
        if self.game.sp_a >= q[3] {
            self.game.resting = 0;
            return true;
        }
        false
    }

    /// Somebody who holds still only while one looks.
    fn play_stare(&mut self, fresh: bool) -> bool {
        let list = self.course();
        let dt = self.game.dt;
        if fresh {
            let p = self.on_ground(list[0][0], list[0][1]);
            let i = self.thing(kind::NPC, OWN, p);
            (self.game.ents[i].id, self.game.ents[i].state) = (u32::MAX, Who::Wink as u32);
        }
        let me = self.game.pl.p;
        let fwd = v3(sin(self.game.cam_yaw), 0.0, cos(self.game.cam_yaw));
        let eye = self.game.cam_p;
        // Now and then all the lights go out for a blink.
        let blink = fract(self.game.sp_t / 5.5) > 0.90;
        self.game.sp_x[1] = ease(self.game.sp_x[1], if blink { 1.0 } else { 0.0 }, 16.0, dt);
        let mut at = me;
        let mut caught = false;
        for i in 0..MAX_ENTS {
            let mut e = self.game.ents[i];
            if e.group != OWN || e.kind != kind::NPC {
                continue;
            }
            let d = v3(e.p.x - me.x, 0.0, e.p.z - me.z);
            let seen = !blink && v3(e.p.x - eye.x, 0.0, e.p.z - eye.z).norm().dot(fwd) > 0.80;
            self.game.sp_x[0] = if seen { 1.0 } else { 0.0 };
            if seen || d.flat() > 22.0 {
                e.t = 0.0;
                e.yaw += turn(e.yaw, atan2(-d.x, -d.z)) * (1.0 - exp_neg(14.0 * dt));
            } else {
                let to = self.on_ground(list[self.game.sp_k as usize % list.len()][0], list[self.game.sp_k as usize % list.len()][1]);
                let v = v3(to.x - e.p.x, 0.0, to.z - e.p.z);
                if v.flat() < 0.6 {
                    self.game.sp_k += 1;
                    self.sound(snd::GIGGLE);
                } else {
                    e.p = e.p + v.norm() * min(v.flat(), 5.4 * dt);
                    e.p.y = self.on_ground(e.p.x, e.p.z).y;
                    e.t = v.flat();
                    e.yaw = atan2(v.x, v.z);
                }
            }
            at = e.p;
            if d.flat() < 2.1 && abs(e.p.y - me.y) < 2.5 {
                self.burst(e.p + UP, 18, 3.0, 0xffe27a, 0.2);
                self.sound(snd::FOUND);
                self.game.sp_n += 1;
                caught = true;
                if self.game.sp_n < 2 {
                    // The first time was only practice.
                    let q = list[(self.game.sp_k as usize + 2) % list.len()];
                    e.p = self.on_ground(q[0], q[1]);
                    self.burst(e.p + UP, 14, 3.0, 0xc69aff, 0.2);
                    self.shout(Who::Wink, 0, "헤헤, 방금은 연습! 이번이 진짜야!", 2.6);
                }
            }
            self.game.ents[i] = e;
        }
        (self.game.hint, self.game.has_hint) = (at, 1);
        self.game.hud[7] = self.game.sp_n as i32 as f32;
        self.game.hud[8] = 2.0;
        caught && self.game.sp_n >= 2
    }

    /// Holds its own light down until it is out.
    fn play_last(&mut self, _fresh: bool) -> bool {
        let dt = self.game.dt;
        let held = self.game.pl.dim > 0.5;
        self.game.sp_a = clamp(self.game.sp_a + dt * if held { 0.26 } else { -0.5 }, 0.0, 1.0);
        self.game.hud[3] = self.game.sp_a;
        self.game.tip = tip::DIM | tip::STAY;
        self.game.has_hint = 0;
        if self.game.sp_a >= 1.0 {
            self.sound(39);
            return true;
        }
        false
    }
}
/// The colors of the eight.
pub const KIN_COLOR: [u32; 8] = [0xe2574c, 0x5a9ad8, 0xf07aa0, 0xb088f0, 0xf0a868, 0x74c878, 0xffc65a, 0xffe27a];
fn floor2(t: f32) -> f32 {
    t.floor()
}
const _: u32 = SPARE;
