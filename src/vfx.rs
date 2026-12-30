//! Effects that every chapter shares. `effects` watches what happens in a step of the game, by its sounds and by
//! what gets lit, and answers with waves, sparks, light and small movements of the camera. `show_effects` draws
//! what is still there of them, and what the air of each world is full of.

use crate::World;
use crate::draw2::Lights;
use crate::frame::*;
use crate::game::*;
use crate::math::*;
use crate::shade::SUN;
use crate::story::*;

/// What the script can ask for by name.
pub mod fx {
    /// A great light goes on.
    pub const BLOOM: u32 = 1;
    /// Only the column of light of it.
    pub const PILLAR: u32 = 2;
    /// Lightning from the sky.
    pub const BOLT: u32 = 3;
    /// Shooting stars, for as many seconds as its size.
    pub const COMETS: u32 = 4;
    /// Small lights rise from the ground, for as many seconds as its size.
    pub const RISE: u32 = 5;
    /// The ground trembles and dust comes down.
    pub const QUAKE: u32 = 6;
    /// A wave of light through the whole sky.
    pub const NOVA: u32 = 7;
    /// Fire and ashes shoot up, for as many seconds as its size.
    pub const PLUME: u32 = 8;
    /// Lights fly away to all sides.
    pub const SCATTER: u32 = 9;
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Shock {
    pub p: V3,
    pub age: f32,
    pub life: f32,
    pub r: f32,
    pub k: f32,
}
/// Something that lies on the ground and grows. Before its time has come its age is below zero.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Decal {
    pub p: V3,
    pub age: f32,
    pub life: f32,
    pub from: f32,
    pub to: f32,
    pub c: u32,
    pub kind: u32,
    pub k: f32,
}
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Bolt {
    pub p: V3,
    pub age: f32,
    pub q: V3,
    pub life: f32,
    pub seed: u32,
    pub c: u32,
    pub wide: f32,
}
/// A light on its way from one place to another, or to the bulb of the robot.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Mote {
    pub from: V3,
    pub age: f32,
    pub to: V3,
    pub life: f32,
    pub side: V3,
    pub c: u32,
    pub home: u32,
}
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Pillar {
    pub p: V3,
    pub age: f32,
    pub life: f32,
    pub r: f32,
    pub c: u32,
}
/// A shell of the fireworks, or a shooting star.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Shell {
    pub p: V3,
    pub left: f32,
    pub v: V3,
    pub full: f32,
    pub c: u32,
    pub shape: u32,
}

const TIPS: usize = 18;
#[repr(C)]
pub struct Vfx {
    pub shocks: [Shock; MAX_SHOCKS],
    pub decals: [Decal; 16],
    pub bolts: [Bolt; 5],
    pub motes: [Mote; 80],
    pub pillars: [Pillar; 3],
    pub shells: [Shell; 8],
    pub comets: [Shell; 6],
    pub shock_at: usize,
    pub decal_at: usize,
    pub bolt_at: usize,
    pub mote_at: usize,
    pub pillar_at: usize,
    pub shell_at: usize,
    pub comet_at: usize,
    /// Where the tips of the leaves have been in the air.
    pub tips: [[V3; 2]; TIPS],
    pub ntips: usize,
    pub tips_k: f32,
    /// What was lit a step ago, and in which chapter that was.
    pub was: [u8; MAX_ENTS],
    pub was_chapter: u32,
    pub was_fest: u32,
    pub was_glide: u32,
    pub settled: f32,
    pub sinking: f32,
    pub was_yaw: f32,
    /// The camera: where it was, how fast it goes, and what pushes it.
    pub eye: V3,
    pub eye_v: V3,
    pub kick: V3,
    pub kick_v: V3,
    pub roll: f32,
    pub roll_to: f32,
    pub bank: f32,
    pub zoom: f32,
    pub zoom_to: f32,
    pub zoom_rate: f32,
    /// How long the picture stays as it was asked for.
    pub hold: f32,
    /// What the story had changed a step ago.
    pub was_moon: f32,
    pub was_tower: f32,
    pub was_lights: u32,
    pub was_giant: u32,
    pub was_k: u32,
    pub punch: f32,
    pub punch_v: f32,
    pub rush: f32,
    pub split: f32,
    pub glare: f32,
    pub flare: f32,
    /// How well the sun is seen.
    pub sun: f32,
    pub storm: f32,
    pub thunder: f32,
    pub star: f32,
    /// What goes on for a while: shooting stars, rising lights, a mountain that spits.
    pub comet_t: f32,
    pub rise_t: f32,
    pub rise_p: V3,
    pub plume_t: f32,
    pub plume_p: V3,
}

/// What can be lit.
fn burns(k: u32) -> bool {
    matches!(k, kind::LANTERN | kind::BEACON | kind::MILL | kind::FIRE | kind::BIGLAMP | kind::SWITCH | kind::TARGET)
}
/// How high above its foot the light of a thing is.
fn wick(k: u32) -> f32 {
    match k { kind::LANTERN => 1.56, kind::BEACON => 4.2, kind::MILL => 7.6, kind::FIRE => 0.7, kind::BIGLAMP => 2.7, kind::SWITCH => 2.95, _ => 1.8 }
}

impl World {
    /// Phones draw fewer of what there are many of.
    fn many(&self) -> f32 {
        if self.live.thrift > 1 { 0.5 } else { 1.0 }
    }
    fn still_view(&self) -> bool {
        self.game.assist & 2 != 0
    }
    fn soft_light(&self) -> f32 {
        if self.game.assist & 4 != 0 { 0.3 } else { 1.0 }
    }
    pub fn shock(&mut self, p: V3, r: f32, k: f32, life: f32) {
        if self.still_view() {
            return;
        }
        let g = &mut self.game.fx;
        let i = g.shock_at % MAX_SHOCKS;
        g.shocks[i] = Shock { p, age: 0.0, life, r, k };
        g.shock_at = i + 1;
    }
    /// Lays something on the ground below a place.
    pub fn decal(&mut self, kind: u32, p: V3, from: f32, to: f32, life: f32, wait: f32, c: u32, k: f32) {
        let y = self.floor(p + UP * 0.5, 0.6).0;
        let y = if y < p.y - 9.0 || y > p.y + 1.2 { p.y } else { y };
        let g = &mut self.game.fx;
        let i = g.decal_at % 16;
        g.decals[i] = Decal { p: v3(p.x, y + 0.10, p.z), age: -wait, life, from, to, c, kind, k };
        g.decal_at = i + 1;
    }
    pub fn bolt(&mut self, p: V3, q: V3, c: u32, wide: f32, life: f32) {
        let seed = self.game.rng.next();
        let g = &mut self.game.fx;
        let i = g.bolt_at % 5;
        g.bolts[i] = Bolt { p, age: 0.0, q, life, seed, c, wide };
        g.bolt_at = i + 1;
    }
    /// Lights fly from one place to another in curves, or home to the robot.
    pub fn stream(&mut self, from: V3, to: V3, n: u32, home: bool, c: u32, life: f32) {
        for _ in 0..n {
            let (a, b, s, w) = { let r = &mut self.game.rng; (r.range(-1.0, 1.0), r.range(0.1, 1.0), r.range(-1.0, 1.0), r.f()) };
            let long = clamp((to - from).len() * 0.45, 0.5, 6.0);
            let g = &mut self.game.fx;
            let i = g.mote_at % 80;
            g.motes[i] = Mote { from, age: -w * life * 0.45, to, life: life * mix(0.75, 1.1, b), side: v3(a, b * 1.2, s) * long, c, home: home as u32 };
            g.mote_at = i + 1;
        }
    }
    pub fn pillar(&mut self, p: V3, r: f32, c: u32, life: f32) {
        let g = &mut self.game.fx;
        let i = g.pillar_at % 3;
        g.pillars[i] = Pillar { p, age: 0.0, life, r, c };
        g.pillar_at = i + 1;
    }
    /// The bulb on the cap.
    fn bulb(&self) -> V3 {
        self.game.pl.p + UP * 1.75
    }
    pub fn stars(&mut self, p: V3, n: u32, speed: f32, c: u32, size: f32) {
        for k in 0..n {
            let (a, s) = { let r = &mut self.game.rng; (r.range(0.0, TAU), r.range(0.55, 1.0)) };
            let c = if k % 3 == 0 { 0xfff4d0 } else { c };
            self.part(spr::STAR, p, v3(sin(a) * speed * s, speed * 0.9 * s, cos(a) * speed * s), 1.0 * s + 0.35, size * s, c);
        }
    }
    pub fn embers(&mut self, p: V3, n: u32, wide: f32, c: u32) {
        for _ in 0..n {
            let (a, r, u, l) = { let r = &mut self.game.rng; (r.range(0.0, TAU), r.range(0.2, 1.0), r.range(0.4, 2.2), r.range(0.9, 2.2)) };
            self.part(spr::EMBER, p + v3(sin(a), 0.0, cos(a)) * (wide * r), v3(cos(a) * 0.7, u, -sin(a) * 0.7), l, 0.075, c);
        }
    }

    /// Something begins to shine: 0 a lantern, 1 a fire or a machine, 2 a beacon or the last lamp of many.
    pub fn glory(&mut self, p: V3, high: f32, big: u32, c: u32) {
        let top = p + UP * high;
        let soft = self.soft_light();
        let near = (top - self.game.pl.p).len();
        if near < 22.0 {
            let from = self.bulb();
            self.stream(from, top, [9, 12, 20][big.min(2) as usize], false, 0xffe6a0, 0.55);
        }
        match big {
            0 => {
                self.decal(spr::RUNE, p, 0.4, 1.9, 1.8, 0.12, 0xffd27a, 0.75);
                self.decal(spr::SHOCK, p, 0.3, 5.2, 0.75, 0.12, 0xffdf9a, 0.8);
                self.shock(top, 3.4, 0.34, 0.55);
                self.embers(top, 9, 0.35, 0xffc860);
                self.stars(top, 5, 2.4, 0xffd870, 0.17);
            }
            1 => {
                self.decal(spr::RUNE, p, 0.6, 3.0, 2.2, 0.0, 0xffc870, 0.8);
                self.decal(spr::SHOCK, p, 0.5, 8.0, 0.95, 0.0, 0xffcf8a, 0.9);
                self.shock(top, 5.0, 0.5, 0.65);
                self.embers(top, 22, 0.9, 0xffb050);
                self.stars(top, 9, 3.4, 0xffd870, 0.22);
                self.game.fx.glare = max(self.game.fx.glare, 0.22 * soft);
            }
            _ => {
                self.decal(spr::RUNE, p, 1.0, 5.6, 3.6, 0.05, 0xffd27a, 0.9);
                for (k, r) in [13.0, 19.0, 27.0].iter().enumerate() {
                    self.decal(spr::SHOCK, p, 0.6, *r, 1.25, 0.14 * k as f32, 0xffdf9a, 0.95 - 0.2 * k as f32);
                }
                self.pillar(p, 1.0, c, 3.4);
                self.shock(top, 15.0, 0.9, 1.0);
                self.embers(top, 40, 2.4, 0xffc860);
                self.stars(top, 16, 5.4, 0xffd870, 0.30);
                self.spray(top, 34, 8.0, c, 0.05);
                let g = &mut self.game;
                g.fx.glare = max(g.fx.glare, if g.flash > 0.2 { 0.10 } else { 0.32 } * soft);
                g.fx.flare = 1.0;
                if near < 40.0 {
                    g.fx.punch_v -= 0.55;
                    g.shake = max(g.shake, 0.28);
                    (g.slow, g.slow_t) = (0.32, 0.42);
                }
            }
        }
    }
    /// Sparks that leave streaks and fall.
    pub fn spray(&mut self, p: V3, n: u32, speed: f32, c: u32, size: f32) {
        for _ in 0..n {
            let (a, u, s, l) = { let r = &mut self.game.rng; (r.range(0.0, TAU), r.range(-0.2, 1.0), r.range(0.45, 1.0), r.range(0.45, 1.0)) };
            let k = (1.0 - u * u).max(0.0).sqrt();
            self.part(spr::STREAK, p, v3(sin(a) * k, u + 0.45, cos(a) * k) * (speed * s), l, size, c);
        }
    }

    /// What the script asks for.
    pub fn script_fx(&mut self, kind: u32, p: V3, size: f32) {
        let soft = self.soft_light();
        match kind {
            fx::BLOOM => self.glory(p, size, 2, 0xffe0a0),
            fx::PILLAR => self.pillar(p, size, 0xffe0a0, 4.0),
            fx::BOLT => {
                let (a, b) = { let r = &mut self.game.rng; (r.range(-14.0, 14.0), r.range(-14.0, 14.0)) };
                self.bolt(p + v3(a, 62.0, b), p, 0xc8b8ff, 0.5, 0.55);
                self.decal(spr::SHOCK, p, 0.4, 6.0 * size, 0.6, 0.0, 0xc8b8ff, 0.9);
                self.spray(p, 26, 7.0, 0xdcd0ff, 0.045);
                self.shock(p, 9.0, 0.8, 0.7);
                let g = &mut self.game;
                g.fx.glare = max(g.fx.glare, 0.7 * soft);
                g.shake = max(g.shake, 0.6);
            }
            fx::COMETS => self.game.fx.comet_t = size,
            fx::RISE => (self.game.fx.rise_t, self.game.fx.rise_p) = (size, p),
            fx::QUAKE => {
                self.game.shake = max(self.game.shake, size);
                self.dusts((26.0 * size) as i32 as u32);
            }
            fx::NOVA => {
                self.shock(p, 90.0 * size, 1.2, 1.8);
                for k in 0..3 {
                    self.part(spr::HALO, p, ZERO, 2.4 + 0.5 * k as f32, (26.0 + 22.0 * k as f32) * size, if k == 1 { 0xd8c8ff } else { 0xfff0d0 });
                }
                self.spray(p, 60, 34.0 * size, 0xfff0d0, 0.35 * size);
                let g = &mut self.game;
                (g.fx.glare, g.fx.flare) = (max(g.fx.glare, 0.8 * soft), 1.0);
                g.fx.punch_v -= 0.9;
            }
            fx::PLUME => (self.game.fx.plume_t, self.game.fx.plume_p) = (size, p),
            _ => {
                for k in 0..26 {
                    let a = k as f32 * 2.39996;
                    let far = mix(9.0, 24.0, fract(k as f32 * 0.618)) * size;
                    self.stream(p, p + v3(sin(a) * far, 3.0 + 5.0 * fract(k as f32 * 0.37), cos(a) * far), 1, false, if k % 3 == 0 { 0xfff4d0 } else { 0xffc860 }, 2.2);
                }
            }
        }
    }
    /// Dust and small stones come down around the robot.
    fn dusts(&mut self, n: u32) {
        let at = self.game.cam_at;
        for k in 0..n {
            let (a, b, u) = { let r = &mut self.game.rng; (r.range(-8.0, 8.0), r.range(-8.0, 8.0), r.range(3.0, 7.0)) };
            let p = at + v3(a, u, b);
            if k % 5 == 0 && self.game.cam_at.y < self.game.cam_p.y + 1.0 {
                self.part(spr::SMOKE, p, v3(0.0, -2.2, 0.0), 1.2, 0.40, 0xb8ac9c);
            } else {
                self.part(spr::DROP, p, v3(a * 0.05, -3.0, b * 0.05), 1.1, 0.035, 0x9a8f80);
            }
        }
    }

    /// Watches a step of the game.
    pub fn effects(&mut self) {
        let dt = self.game.dt;
        let rich = self.many();
        let soft = self.soft_light();
        let still = self.still_view();
        self.settle();
        let me = self.game.pl.p;
        let v = self.game.pl.v;
        let realm = self.level.realm;
        let fresh = self.game.fx.settled < 0.4 || self.game.fade > 0.6;

        // ---- What one hears.
        let n = self.game.nsounds as usize;
        let heard: [u32; 32] = self.game.sounds;
        for s in &heard[..n.min(32)] {
            match *s {
                snd::LAND => {
                    let hard = sat((-self.game.fx.sinking - 9.0) / 14.0);
                    let c = if realm == 1 { 0xffffff } else if realm == 2 { 0xe8c88a } else if self.game.pl.wet != 0 { 0xd8f4ff } else { 0xe9e2d0 };
                    self.decal(spr::DUST, me, 0.4, 1.7 + 2.2 * hard, 0.55 + 0.3 * hard, 0.0, c, 0.45 + 0.3 * hard);
                    if hard > 0.15 {
                        for _ in 0..(3.0 + 10.0 * hard) as i32 {
                            let (a, s) = { let r = &mut self.game.rng; (r.range(0.0, TAU), r.range(1.6, 3.6)) };
                            self.part(spr::SMOKE, me + UP * 0.12, v3(sin(a) * s, 0.7, cos(a) * s), 0.7, 0.34, c);
                        }
                        self.game.fx.kick_v.y -= 1.6 * hard;
                    }
                }
                snd::SPRING => {
                    self.decal(spr::SHOCK, me, 0.4, 3.6, 0.5, 0.0, 0xffe0f0, 0.9);
                    self.spray(me + UP * 0.3, 14, 6.0, 0xffd0e4, 0.035);
                    self.stars(me + UP * 0.4, 4, 3.0, 0xffb0d0, 0.18);
                    self.shock(me + UP * 0.5, 3.0, 0.4, 0.45);
                    self.game.fx.punch_v -= 0.35;
                }
                snd::GLIDE => {
                    self.decal(spr::SHOCK, me + UP * 0.2, 0.3, 2.2, 0.4, 0.0, 0xe4fff0, 0.5);
                    for k in 0..7 {
                        let a = k as f32 * 0.9;
                        self.part(spr::PETAL, self.bulb(), v3(sin(a) * 2.2, 0.6, cos(a) * 2.2), 1.1, 0.10, 0xb8f08a);
                    }
                }
                snd::PULSE => {
                    self.shock(me + UP * 0.8, 8.5, 0.75, 0.6);
                    self.decal(spr::SHOCK, me, 0.4, 8.4, 0.62, 0.0, 0xbff2ff, 1.0);
                    self.decal(spr::RUNE, me, 0.5, 2.6, 0.9, 0.0, 0x9ae8ff, 0.8);
                    self.spray(self.bulb(), 12, 5.0, 0xcff6ff, 0.035);
                    self.game.fx.punch_v -= 0.30;
                }
                snd::HURT => {
                    self.game.fx.split = 1.0;
                    self.shock(me + UP * 0.9, 4.0, 0.7, 0.45);
                    self.spray(me + UP * 0.9, 16, 6.0, 0xff8ab0, 0.045);
                    self.game.fx.kick_v = self.game.fx.kick_v + v.flat_dir() * 2.2;
                }
                snd::FAIL => {
                    self.game.fx.split = 1.0;
                    self.stream(self.bulb(), me + UP * 5.0, 14, false, 0xffd890, 1.3);
                }
                snd::ITEM | snd::SHARD => {
                    self.decal(spr::RUNE, me, 0.5, 2.4, 1.8, 0.0, if *s == snd::SHARD { 0xff9ae0 } else { 0xffe08a }, 0.85);
                    self.decal(spr::SHOCK, me, 0.4, 5.0, 0.7, 0.0, 0xfff0c0, 0.8);
                    self.shock(self.bulb(), 4.0, 0.45, 0.6);
                    self.stars(self.bulb(), 9, 3.6, if *s == snd::SHARD { 0xffb0e8 } else { 0xffd870 }, 0.22);
                    self.game.fx.flare = max(self.game.fx.flare, 0.6);
                    self.game.fx.glare = max(self.game.fx.glare, 0.16 * soft);
                }
                snd::FANFARE => {
                    self.game.fx.flare = 1.0;
                    self.game.fx.glare = max(self.game.fx.glare, 0.12 * soft);
                    for k in 0..(26.0 * rich) as i32 {
                        let (a, r, u) = { let r = &mut self.game.rng; (r.range(0.0, TAU), r.range(1.0, 5.0), r.range(2.5, 6.5)) };
                        self.part(spr::STAR, self.game.cam_at + v3(sin(a) * r, u, cos(a) * r), v3(0.0, -1.2, 0.0), 2.4, 0.16, [0xffd870, 0xffb0d0, 0xa8e0ff, 0xfff4d0][k as usize % 4]);
                    }
                }
                snd::FOUND => self.stars(self.game.cam_at + UP * 0.8, 6, 2.6, 0xffb0c8, 0.18),
                snd::PERFECT => self.stars(self.bulb(), 3, 2.6, 0xffe27a, 0.17),
                snd::SPLASH => {
                    for _ in 0..12 {
                        let (a, s, u) = { let r = &mut self.game.rng; (r.range(0.0, TAU), r.range(0.8, 2.4), r.range(3.0, 6.5)) };
                        self.part(spr::DROP, me + UP * 0.1, v3(sin(a) * s, u, cos(a) * s), 0.8, 0.04, 0xe4faff);
                    }
                }
                snd::RUMBLE => {
                    if !fresh {
                        self.dusts((14.0 * rich) as i32 as u32);
                    }
                }
                snd::STEP_SNOW | snd::STEP_SAND | snd::STEP_WATER => {
                    let c = if *s == snd::STEP_SNOW { 0xffffff } else if *s == snd::STEP_SAND { 0xe8cc94 } else { 0xe0f8ff };
                    let back = v.flat_dir() * -1.0;
                    for _ in 0..3 {
                        let (a, u) = { let r = &mut self.game.rng; (r.range(-1.0, 1.0), r.range(0.9, 2.0)) };
                        self.part(spr::DROP, me + UP * 0.06, back * 1.5 + v3(a, u, -a * 0.6), 0.45, 0.028, c);
                    }
                }
                snd::STEP => {
                    if realm == 9 && self.game.pl.wet == 0 {
                        // The moss of the valley answers to every step.
                        self.decal(spr::SHOCK, me, 0.15, 1.1, 1.2, 0.0, 0x8affc0, 0.55);
                        self.embers(me + UP * 0.1, 1, 0.4, 0xb8ffa0);
                    }
                }
                _ => {}
            }
            if realm == 10 && matches!(*s, snd::STEP | snd::JUMP) {
                self.stars(me + UP * 0.1, 1, 1.1, 0xe0d0ff, 0.12);
            }
        }

        // ---- What begins to shine.
        let mut lit = 0;
        for i in 0..MAX_ENTS {
            let e = self.game.ents[i];
            let now = if burns(e.kind) { 1 + (e.on != 0) as u8 } else { 0 };
            let was = self.game.fx.was[i];
            self.game.fx.was[i] = now;
            if was == 1 && now == 2 && !fresh && lit < 4 && (e.p - self.game.cam_p).len() < 75.0 {
                lit += 1;
                let mut all = 0;
                let mut dark = 0;
                for o in &self.game.ents {
                    if o.group == e.group && o.kind == e.kind {
                        all += 1;
                        dark += (o.on == 0) as u32;
                    }
                }
                let big = if e.kind == kind::BEACON || e.kind == kind::BIGLAMP || e.kind == kind::LANTERN && all > 2 && dark == 0 { 2 } else if e.kind == kind::LANTERN || e.kind == kind::SWITCH { 0 } else { 1 };
                self.glory(e.p, wick(e.kind), big, if e.kind == kind::TARGET { 0x9aeaff } else { 0xffe0a0 });
            }
        }

        // ---- The festival.
        if self.game.fest & 1 != 0 && self.game.fx.was_fest & 1 == 0 {
            // Two crackers, one at each side.
            let side = (self.game.cam_at - self.game.cam_p).cross(UP).flat_dir();
            for s in [-1.0f32, 1.0] {
                let p = self.game.cam_at + side * (4.2 * s) - UP * 0.6;
                for k in 0..(34.0 * rich) as i32 {
                    let (a, u, b) = { let r = &mut self.game.rng; (r.range(1.5, 6.5), r.range(5.0, 11.0), r.range(-2.4, 2.4)) };
                    let c = [0xff8ab0, 0xffd45a, 0x7ad0ff, 0x8ff0a0, 0xc69aff][k as usize % 5];
                    self.part(if k % 4 == 0 { spr::STAR } else if k % 4 == 1 { spr::STREAK } else { spr::PETAL }, p, side * (-s * a) + v3(b * 0.4, u, b), 2.6, if k % 4 == 0 { 0.20 } else if k % 4 == 1 { 0.045 } else { 0.13 }, c);
                }
            }
        }
        let first = self.game.fest & 2 != 0 && self.game.fx.was_fest & 2 == 0;
        self.game.fx.was_fest = self.game.fest;
        for _ in 0..if first { 3 } else { 0 } {
            self.fireworks(0.0, true);
        }
        self.fireworks(dt, false);

        self.turns(fresh, soft);
        self.rides(dt, rich);

        // ---- What goes on.
        let gliding = self.game.pl.gliding != 0;
        if gliding {
            let right = v3(cos(self.game.pl.yaw), 0.0, -sin(self.game.pl.yaw));
            let two = [self.bulb() + right * 0.86 + UP * 0.12, self.bulb() - right * 0.86 + UP * 0.12];
            let g = &mut self.game.fx;
            g.tips_k = min(g.tips_k + dt * 4.0, 1.0);
            if g.ntips == 0 || (g.tips[0][0] - two[0]).len() > 0.24 {
                for k in (1..TIPS).rev() {
                    g.tips[k] = g.tips[k - 1];
                }
                g.ntips = (g.ntips + 1).min(TIPS);
            }
            g.tips[0] = two;
        } else {
            let g = &mut self.game.fx;
            g.tips_k = max(g.tips_k - dt * 2.2, 0.0);
            if g.tips_k <= 0.0 {
                g.ntips = 0;
            }
        }
        if v.flat() > 5.0 && self.game.pl.grounded != 0 && self.game.pl.dim < 0.3 && self.game.rng.f() < dt * 5.0 {
            // A little light is left behind by whoever runs with a bulb on the cap.
            let p = self.bulb();
            self.part(spr::EMBER, p, v3(0.0, 0.3, 0.0) + v * 0.2, 1.1, 0.05, 0xffdc90);
        }
        if realm == 4 && self.game.pl.v.len() > 1.4 && self.game.rng.f() < dt * 26.0 * rich {
            // The sea lights up where something moves.
            let (a, b, c) = { let r = &mut self.game.rng; (r.range(-0.6, 0.6), r.range(0.1, 1.7), r.range(-0.6, 0.6)) };
            self.part(spr::GLOW, me + v3(a, b, c), v * 0.15 + UP * 0.2, 1.5, 0.11, if a > 0.0 { 0x7af0ff } else { 0x9affd8 });
        }
        if realm == 8 {
            for (x, z, r) in crate::realm3::LAVA_POOLS {
                if (x - me.x) * (x - me.x) + (z - me.z) * (z - me.z) < 2500.0 && self.game.rng.f() < dt * 3.4 * rich {
                    let p = self.on_ground(x, z);
                    let a = self.game.rng.range(0.0, TAU);
                    self.embers(p + v3(sin(a), 0.1, cos(a)) * (r * 0.6), 2, 0.6, 0xff9040);
                    if self.game.rng.f() < 0.12 {
                        self.spray(p + UP * 0.2, 9, 6.5, 0xffa040, 0.05);
                    }
                }
            }
        }
        {
            let g = &mut self.game.fx;
            if g.rise_t > 0.0 {
                g.rise_t -= dt;
                let p = g.rise_p;
                if self.game.rng.f() < dt * 34.0 * rich {
                    let (a, r, l) = { let r = &mut self.game.rng; (r.range(0.0, TAU), r.range(1.0, 13.0), r.range(3.0, 5.5)) };
                    let q = self.on_ground(p.x + sin(a) * r, p.z + cos(a) * r);
                    let q = if q.y < p.y - 6.0 { v3(q.x, p.y - 1.0, q.z) } else { q };
                    let c = [0xffe08a, 0xfff4d0, 0xffc0d8][(self.game.rng.next() >> 9) as usize % 3];
                    self.part(spr::EMBER, q, UP * 1.5, l, 0.10, c);
                }
            }
        }
        if self.game.fx.plume_t > 0.0 {
            self.game.fx.plume_t -= dt;
            let p = self.game.fx.plume_p;
            for _ in 0..2 {
                if self.game.rng.f() < dt * 44.0 * rich {
                    let (a, s, u) = { let r = &mut self.game.rng; (r.range(0.0, TAU), r.range(1.0, 11.0), r.range(17.0, 36.0)) };
                    self.part(spr::FIRE, p, v3(sin(a) * s, u, cos(a) * s), 2.7, 0.46, if u > 28.0 { 0xffd070 } else { 0xff7a30 });
                    if s < 2.8 {
                        self.part(spr::SMOKE, p + UP * 3.0, v3(sin(a) * 2.6, 13.0, cos(a) * 2.6), 4.2, 5.2, 0x3a2a30);
                    }
                }
            }
        }
        self.sky_things(dt, rich, soft);

        // ---- What moves the camera.
        let g = &mut self.game;
        let c = &mut g.fx;
        let was = c.eye;
        let went = g.cam_p - was;
        c.eye = g.cam_p;
        // A cut is no movement.
        let speed = if went.len() > 3.0 || dt < 1e-4 { c.eye_v } else { went * (1.0 / dt) };
        c.eye_v = if went.len() > 3.0 { ZERO } else { ease3(c.eye_v, speed, 6.0, dt) };
        let quick = c.eye_v.len();
        let ride = matches!(g.sp, sp::FALL | sp::WHALE | sp::DASH | sp::SLIDE | sp::MAILTRAIN | sp::PARASOL);
        let want = if g.locked != 0 && !ride || g.talk != 0 { 0.0 } else if g.sp == sp::FALL { 0.55 } else { smooth(if ride { 8.0 } else { 9.5 }, 24.0, quick) * 0.75 };
        c.rush = ease(c.rush, if still { 0.0 } else { want }, 3.0, dt);
        // Leans into turns, in the air most of all.
        let turned = if dt > 1e-4 { clamp(turn(c.was_yaw, g.pl.yaw) / dt, -4.0, 4.0) } else { 0.0 };
        c.was_yaw = g.pl.yaw;
        let lean = if still || g.locked != 0 || g.cine != 0 { 0.0 } else if gliding { clamp(-turned * 0.05, -0.13, 0.13) } else { clamp(-turned * 0.006, -0.02, 0.02) };
        c.bank = ease(c.bank, lean, 2.4, dt);
        // While the dark is near and people only look on, the ground does not seem level.
        let uneasy = if g.hush > 0.02 && g.cine != 0 && g.locked != 0 { 0.045 * sin(g.time * 0.43) } else { 0.0 };
        let rate = max(c.zoom_rate, 0.6);
        c.roll = ease(c.roll, if still { 0.0 } else { c.roll_to + uneasy }, rate, dt);
        c.zoom = ease(c.zoom, if still { 0.0 } else { c.zoom_to }, rate, dt);
        // Springs.
        let h = min(dt, 0.034);
        c.kick_v = c.kick_v + (c.kick * -190.0 - c.kick_v * 17.0) * h;
        c.kick = c.kick + c.kick_v * h;
        c.punch_v += (c.punch * -120.0 - c.punch_v * 13.0) * h;
        c.punch += c.punch_v * h;
        if still {
            (c.kick, c.kick_v, c.punch, c.punch_v, c.split) = (ZERO, ZERO, 0.0, 0.0, 0.0);
        }
        c.split = max(c.split - dt * 2.4, 0.0);
        // Eyes get used to brightness fast, and to the dark slowly.
        c.glare = if c.glare > 0.0 { max(c.glare - dt * (0.5 + c.glare * 1.6), 0.0) } else { min(c.glare + dt * 0.10, 0.0) };
        if c.hold > 0.0 {
            c.hold -= dt;
            if c.hold <= 0.0 {
                (c.roll_to, c.zoom_to, c.zoom_rate) = (0.0, 0.0, 0.8);
            }
        }
        c.flare = max(c.flare - dt * 0.42, 0.0);
    }

    /// Great turns of the story.
    fn turns(&mut self, fresh: bool, soft: f32) {
        let g = &self.game;
        let c = &g.fx;
        let cam = g.cam_p;
        let (moon, tower, lights, giant) = (g.moon, g.tower, g.lights, g.giant);
        let (was_moon, was_tower, was_lights, was_giant, was_k) = (c.was_moon, c.was_tower, c.was_lights, c.was_giant, c.was_k);
        let top = v3(crate::level::TOWER.x, crate::level::TOWER_TOP + 3.4, crate::level::TOWER.z);
        if !fresh {
            // The last bead of the sun goes out, and comes back.
            if moon >= 0.985 && was_moon < 0.985 || moon < 0.97 && was_moon >= 0.97 {
                let back = moon < was_moon;
                self.shock(cam + SUN * 120.0, 95.0, 1.1, 2.2);
                let c = &mut self.game.fx;
                (c.flare, c.glare) = (1.6, if back { 0.75 * soft } else { -0.35 });
                c.punch_v -= 0.6;
                if !back {
                    c.comet_t = 5.0;
                }
            }
            if self.level.realm == 0 {
                if tower >= 0.5 && was_tower < 0.5 {
                    self.shock(top, 60.0, 1.1, 1.6);
                    self.stars(top, 24, 13.0, 0xffe0a0, 1.0);
                    self.spray(top, 50, 24.0, 0xffe8b0, 0.22);
                    self.pillar(top, 2.2, 0xffe8b0, 4.5);
                    let c = &mut self.game.fx;
                    (c.flare, c.glare, c.comet_t) = (1.5, max(c.glare, 0.45 * soft), 8.0);
                    self.game.shake = max(self.game.shake, 0.4);
                } else if tower < 0.5 && was_tower >= 0.5 {
                    // The great light goes out. It takes the eyes a while to see what it had hidden.
                    for k in 0..22 {
                        let a = k as f32 * 2.39996;
                        self.stream(top, top + v3(sin(a) * 34.0, 14.0 + (k % 7) as f32 * 4.0, cos(a) * 34.0), 1, false, 0xffe0a0, 3.0);
                    }
                    let c = &mut self.game.fx;
                    (c.glare, c.comet_t) = (-0.55, 16.0);
                }
            }
            // A robot puts out its light, and the light becomes a star.
            if lights != 255 && lights & !was_lights != 0 && self.game.sp == 0 {
                let at = self.game.cam_at + UP * 0.6;
                self.stream(at, at + v3(sin(lights as f32) * 9.0, 38.0, 22.0), 9, false, 0xffe8b0, 3.2);
                self.embers(at, 10, 1.4, 0xffe0a0);
            }
            if giant == 1 && was_giant != 1 {
                let (p, s) = (self.game.giant_p, self.game.giant_s);
                self.shock(p, s * 2.6, 0.9, 1.7);
                self.game.fx.punch_v += 0.5;
            }
            // The heart of the Hush gives in.
            if self.game.sp == sp::HEART && self.game.sp_k == 3 && was_k == 2 {
                self.script_fx(fx::NOVA, top + UP * 8.0, 0.5);
                (self.game.slow, self.game.slow_t) = (0.25, 0.7);
            }
        }
        let g = &mut self.game;
        (g.fx.was_moon, g.fx.was_tower, g.fx.was_lights, g.fx.was_giant, g.fx.was_k) = (moon, tower, lights, giant, if g.sp == sp::HEART { g.sp_k } else { 0 });
    }

    /// Whatever flies off when one is fast.
    fn rides(&mut self, dt: f32, rich: f32) {
        let me = self.game.pl.p;
        let v = self.game.pl.v;
        let realm = self.level.realm;
        let sp = self.game.sp;
        let some = |w: &mut World, rate: f32| w.game.rng.f() < dt * rate * rich;
        let back = v3(-sin(self.game.pl.yaw), 0.0, -cos(self.game.pl.yaw));
        let side = v3(back.z, 0.0, -back.x);
        match sp {
            sp::FALL => {
                for _ in 0..2 {
                    if some(self, 40.0) {
                        let (a, b, c) = { let r = &mut self.game.rng; (r.range(-0.5, 0.5), r.range(0.6, 2.2), r.range(-0.5, 0.5)) };
                        self.part(spr::EMBER, me + v3(a, b, c), v3(a, 3.0, c), 1.5, 0.11, if a > 0.0 { 0xffd890 } else { 0xffb0d8 });
                    }
                }
            }
            sp::SLIDE | sp::SNOWBALL if self.game.pl.grounded != 0 && v.flat() > 3.0 || sp == sp::SLIDE => {
                for s in [-1.0f32, 1.0] {
                    if some(self, 34.0) {
                        let (a, u) = { let r = &mut self.game.rng; (r.range(0.8, 3.2), r.range(1.0, 3.4)) };
                        self.part(spr::SMOKE, me + side * (0.4 * s) + UP * 0.1, side * (s * a) + back * 2.0 + UP * u, 0.8, 0.34, 0xffffff);
                        self.part(spr::DROP, me + side * (0.4 * s) + UP * 0.1, side * (s * a * 1.3) + UP * (u * 1.4), 0.7, 0.04, 0xffffff);
                    }
                }
            }
            sp::DASH => {
                // Wheels on rails.
                for s in [-1.0f32, 1.0] {
                    if some(self, 46.0) {
                        let (a, u, b) = { let r = &mut self.game.rng; (r.range(0.4, 2.6), r.range(0.8, 4.0), r.range(3.0, 8.0)) };
                        let c = if realm == 8 { 0xffa84a } else if realm == 1 { 0xffffff } else { 0xffd890 };
                        self.part(spr::STREAK, me + side * (0.75 * s) + back * 0.6 - UP * 0.3, side * (s * a) + back * b + UP * u, 0.55, 0.04, c);
                    }
                }
            }
            sp::ERUPT => {
                let g = &mut self.game.fx;
                if g.plume_t < 0.5 {
                    let p = self.on_ground(0.0, 277.0);
                    (self.game.fx.plume_t, self.game.fx.plume_p) = (1.0, p + UP * 6.0);
                }
                self.game.shake = max(self.game.shake, 0.16);
            }
            sp::SEND => {
                // Each light that arrives makes the lamp ring.
                let top = v3(crate::level::TOWER.x, crate::level::TOWER_TOP + 3.4, crate::level::TOWER.z);
                for k in 0..crate::things::LANTERNS.len() {
                    if self.at_times(1.6 + k as f32 * 0.36 + 2.94) {
                        self.shock(top, 9.0, 0.5, 0.6);
                        self.stars(top, 4, 7.0, 0xffe0a0, 0.55);
                        self.part(spr::HALO, top, ZERO, 0.8, 7.0, 0xffe8b0);
                        self.game.fx.flare = max(self.game.fx.flare, 0.8);
                    }
                }
            }
            _ => {}
        }
    }

    /// Lets everything grow older, and forgets it all when another chapter begins.
    fn settle(&mut self) {
        let dt = self.game.dt;
        let g = &mut self.game;
        let c = &mut g.fx;
        if c.was_chapter != g.chapter + 1 {
            c.was_chapter = g.chapter + 1;
            c.settled = 0.0;
            for s in &mut c.shocks { s.life = 0.0; }
            for s in &mut c.decals { s.life = 0.0; }
            for s in &mut c.bolts { s.life = 0.0; }
            for s in &mut c.motes { s.life = 0.0; }
            for s in &mut c.pillars { s.life = 0.0; }
            for s in &mut c.shells { s.left = 0.0; }
            (c.ntips, c.comet_t, c.rise_t, c.plume_t, c.roll_to, c.zoom_to) = (0, 0.0, 0.0, 0.0, 0.0, 0.0);
            (c.storm, c.thunder, c.star) = (3.0, 7.0, 4.0);
        }
        c.settled += dt;
        for s in &mut c.shocks { s.age += dt; }
        for s in &mut c.decals { s.age += dt; }
        for s in &mut c.bolts { s.age += dt; }
        for s in &mut c.motes { s.age += dt; }
        for s in &mut c.pillars { s.age += dt; }
    }

    /// Shells go up, burst into shapes, and light the ground for a moment.
    fn fireworks(&mut self, dt: f32, first: bool) {
        if self.game.fest & 2 != 0 && (self.game.rng.f() < dt * 1.9 || first) {
            // In the upper part of the picture, wherever the camera looks.
            let d = (self.game.cam_at - self.game.cam_p).norm();
            let side = UP.cross(d).norm();
            let (a, b, h, t) = { let r = &mut self.game.rng; (r.range(-0.55, 0.55), r.range(55.0, 95.0), r.range(0.16, 0.40), r.range(0.8, 1.2)) };
            let goal = self.game.cam_p + (d + side * a + d.cross(side) * h) * b;
            let h = 26.0;
            let from = goal - UP * h;
            let n = self.game.rng.next() >> 7;
            let c = [0xff8ab0, 0xffd45a, 0x7ad0ff, 0x8ff0a0, 0xc69aff, 0xffa060][n as usize % 6];
            let g = &mut self.game.fx;
            let i = g.shell_at % 8;
            g.shells[i] = Shell { p: from, left: t, v: UP * (h / t), full: t, c, shape: n >> 4 & 7 };
            g.shell_at = i + 1;
        }
        for i in 0..8 {
            let s = self.game.fx.shells[i];
            if s.left <= 0.0 {
                continue;
            }
            let p = s.p + s.v * dt;
            (self.game.fx.shells[i].p, self.game.fx.shells[i].left) = (p, s.left - dt);
            self.part(spr::EMBER, p, v3(sin(s.left * 40.0), -1.0, cos(s.left * 33.0)), 0.7, 0.30, 0xffd8a0);
            if s.left > dt {
                continue;
            }
            self.sound(snd::POP);
            let to = (self.game.cam_p - p).flat_dir();
            let side = v3(to.z, 0.0, -to.x);
            let n = (72.0 * self.many()) as i32;
            for k in 0..n {
                let u = k as f32 / n as f32;
                let a = u * TAU;
                let d = match s.shape {
                    // A heart, a star, a ring with a ball in it, and balls.
                    0 | 1 => {
                        let x = sin(a) * sin(a) * sin(a);
                        side * (x * 1.05) + UP * ((13.0 * cos(a) - 5.0 * cos(2.0 * a) - 2.0 * cos(3.0 * a) - cos(4.0 * a)) / 16.0)
                    }
                    2 | 3 => {
                        let t = abs(fract(u * 5.0 + 0.5) - 0.5) * 2.0;
                        (side * sin(a) + UP * cos(a)) * mix(1.1, 0.46, t)
                    }
                    4 if k % 2 == 0 => (side * sin(a) + UP * (cos(a) * 0.35) + to * (cos(a) * 0.9)) * 1.15,
                    _ => {
                        let y = 1.0 - 2.0 * fract(u * 1.0 + 0.003);
                        let r = (1.0 - y * y).max(0.0).sqrt();
                        let b = k as f32 * 2.39996;
                        (side * sin(b) + to * cos(b)) * r + UP * y
                    }
                };
                let c = if s.shape == 4 && k % 2 == 0 { 0xfff4d0 } else if s.shape > 5 && k % 3 == 0 { 0xffffff } else { s.c };
                self.part(spr::FIRE, p, d * 15.0, 1.7 + 0.35 * fract(u * 7.3), 0.20, c);
            }
            self.part(spr::GLOW, p, ZERO, 0.45, 26.0, s.c);
            self.game.fx.glare = max(self.game.fx.glare, 0.10 * self.soft_light());
        }
    }

    /// Lightning in the dark and over the city, and shooting stars.
    fn sky_things(&mut self, dt: f32, rich: f32, soft: f32) {
        let g = &self.game;
        let (cam, d) = (g.cam_p, (g.cam_at - g.cam_p).flat_dir());
        let side = v3(d.z, 0.0, -d.x);
        if g.hush > 0.02 && g.fade < 0.5 {
            self.game.fx.storm -= dt;
            if self.game.fx.storm <= 0.0 {
                let (a, b, w, up) = { let r = &mut self.game.rng; (r.range(-26.0, 26.0), r.range(18.0, 52.0), r.range(1.4, 4.4), r.range(5.0, 15.0)) };
                self.game.fx.storm = w;
                let g = &self.game;
                let teal = self.level.realm != 0 || g.chapter >= 8;
                let c = if teal { 0x8affea } else { 0xd07aff };
                // Out of its surface, wherever that is.
                let q = if g.hush_d > -900.0 {
                    let at = g.hush_n * (g.hush_d - 1.0) + v3(g.hush_n.z, 0.0, -g.hush_n.x) * (cam.dot(v3(g.hush_n.z, 0.0, -g.hush_n.x)) + a);
                    v3(at.x, g.pl.p.y - 2.0, at.z)
                } else {
                    let at = cam + d * b + side * a;
                    v3(at.x, g.hush_y - 1.0, at.z)
                };
                if (q - cam).len() < 95.0 && (q - cam).len() > 7.0 {
                    self.bolt(q, q + v3(a * 0.12, up, b * 0.05), c, 0.16, 0.42);
                    self.game.fx.glare = max(self.game.fx.glare, 0.10 * soft);
                }
            }
        }
        let mood = self.game.mood_now;
        if self.level.realm == 5 && mood.sun_disc < 0.5 {
            self.game.fx.thunder -= dt;
            if self.game.fx.thunder <= 0.0 && self.game.fade < 0.5 {
                let (a, w, b) = { let r = &mut self.game.rng; (r.range(-130.0, 130.0), r.range(9.0, 19.0), r.range(-24.0, 24.0)) };
                self.game.fx.thunder = w;
                let q = cam + d * 230.0 + side * a;
                self.bolt(v3(q.x + b, cam.y + 130.0, q.z), v3(q.x, cam.y - 6.0, q.z), 0xb8c8ff, 1.3, 0.6);
                self.game.fx.glare = max(self.game.fx.glare, 0.26 * soft);
            }
        }
        // Shooting stars.
        let shower = self.game.fx.comet_t > 0.0;
        if shower {
            self.game.fx.comet_t -= dt;
        }
        if mood.stars > 0.6 && !matches!(self.level.realm, 4 | 6) || shower {
            self.game.fx.star -= dt * if shower { 14.0 } else { 1.0 };
            if self.game.fx.star <= 0.0 {
                let (a, u, w, s) = { let r = &mut self.game.rng; (r.range(-0.85, 0.85), r.range(0.22, 0.72), r.range(3.5, 9.0), r.range(0.8, 1.5)) };
                self.game.fx.star = w;
                let p = cam + (d + side * a + UP * u).norm() * 420.0;
                let g = &mut self.game.fx;
                let i = g.comet_at % 6;
                let way = if a > 0.0 { -1.0 } else { 1.0 };
                g.comets[i] = Shell { p, left: 1.2 * s, v: (side * way - UP * 0.42) * (150.0 * s), full: 1.2 * s, c: if i % 3 == 0 { 0xffe8c0 } else { 0xcfe4ff }, shape: 0 };
                g.comet_at = i + 1;
            }
        }
        for s in &mut self.game.fx.comets {
            s.left -= dt;
            s.p = s.p + s.v * dt;
        }
        // Whether the sun looks into the lens.
        let up = SUN.dot((self.game.cam_at - self.game.cam_p).norm());
        let seen = if mood.sun_disc > 0.5 && up > 0.35 && self.game.moon < 0.3 {
            let mut free = crate::bvh::reach(&self.woods, cam, SUN, 90.0) > 89.0;
            for k in 1..9 {
                let q = cam + SUN * (k as f32 * k as f32 * 1.6);
                free &= self.land.ground(q.x, q.z, 1e9).map_or(true, |g| g.1 < q.y);
            }
            if free { 1.0 } else { 0.0 }
        } else { 0.0 };
        self.game.fx.sun = ease(self.game.fx.sun, seen, 7.0, dt);
        let _ = rich;
    }

    /// One step of a particle that is more than a dot. Tells whether it was one.
    pub fn fly(p: &mut Part, dt: f32, time: f32) -> bool {
        match p.kind {
            spr::STREAK => {
                p.v = p.v * (1.0 - min(1.1 * dt, 0.9));
                p.v.y -= 11.0 * dt;
            }
            spr::DROP => p.v.y -= 13.0 * dt,
            spr::FIRE => {
                p.v = p.v * (1.0 - min(1.5 * dt, 0.9));
                p.v.y -= 2.6 * dt;
            }
            spr::EMBER => {
                p.v = p.v * (1.0 - min(1.2 * dt, 0.9)) + v3(sin(time * 2.1 + p.spin * 3.0) * 2.2, 1.5, cos(time * 1.7 + p.spin * 5.0) * 2.2) * dt;
                return true;
            }
            spr::STAR => {
                p.v = p.v * (1.0 - min(1.6 * dt, 0.9));
                p.v.y -= 2.2 * dt;
                p.spin += dt * 1.6;
            }
            spr::SMOKE => {
                p.v = p.v * (1.0 - min(1.5 * dt, 0.9));
                p.v.y += 0.4 * dt;
                p.spin += dt * 0.3;
            }
            _ => return false,
        }
        true
    }
    /// Draws a particle.
    pub fn spark(f: &mut Frame, p: &Part, time: f32) {
        let t = p.life / p.full;
        match p.kind {
            spr::STREAK | spr::DROP => {
                let tail = p.v * if p.kind == spr::DROP { 0.022 } else { 0.05 };
                f.beam(p.p - tail, p.p + p.v * 0.008, p.size * 0.3, p.size, p.c, min(t * 2.4, 1.0));
                if p.kind == spr::STREAK {
                    f.sprite(spr::GLOW, p.p, p.size * 4.2, p.c, 0.55 * t);
                }
            }
            spr::FIRE => {
                let fade = min(t * 1.8, 1.0) * if t < 0.35 { 0.5 + 0.5 * sin(time * 47.0 + p.spin * 9.0) } else { 1.0 };
                f.beam(p.p - p.v * 0.11, p.p, p.size * 0.12, p.size, p.c, 0.8 * fade);
                if f.mood.stars < 0.4 && f.mood.lamp < 0.6 {
                    // By day light alone would not be seen.
                    f.sprite(spr::DISC, p.p, p.size * 1.15, p.c, fade);
                    return;
                }
                f.sprite(spr::GLOW, p.p, p.size * 3.4, p.c, 0.8 * fade);
            }
            spr::EMBER => {
                let k = min(t * 3.0, 1.0) * min((1.0 - t) * 8.0, 1.0) * (0.72 + 0.28 * sin(time * 9.0 + p.spin * 7.0));
                f.sprite(spr::GLOW, p.p, p.size * 2.6, p.c, 0.60 * k);
                f.sprite(spr::GLOW, p.p, p.size * 0.9, 0xfff6dc, k);
            }
            spr::STAR => f.turned(spr::STAR, p.p, p.size * min((1.0 - t) * 7.0, 1.0) * (0.55 + 0.45 * t), p.c, min(t * 2.5, 1.0), p.spin),
            spr::SMOKE => {
                // Not right before the lens.
                let near = smooth(1.2, 1.2 + p.size * 7.0, (p.p - f.cam).len());
                f.turned(spr::SMOKE, p.p, p.size * (2.3 - 1.3 * t), p.c, 0.55 * t * near * min((1.0 - t) * 6.0, 1.0), p.spin);
            }
            spr::HALO => {
                let _ = f.sprite(spr::HOOP, p.p, p.size * (1.0 - t * t), p.c, 0.7 * t);
            }
            _ => {}
        }
    }

    /// How the effects move the camera, after it has found its place.
    pub fn sway(&self, f: &mut Frame) {
        let g = &self.game;
        let c = &g.fx;
        let time = g.time;
        let still = self.still_view();
        // Someone holds it, and walks up slowly to what has been looked at for a while.
        let film = g.cine != 0 && g.locked != 0;
        let push = if film && !still { 0.055 * smooth(0.0, 9.0, g.cine_t - g.cine_len) } else { 0.0 };
        if film && !still {
            f.fwd = (f.fwd + f.right * (0.0035 * sin(time * 0.71)) + f.up * (0.0028 * sin(time * 0.93 + 1.0))).norm();
        }
        let mut roll = c.roll + c.bank;
        if g.shake > 0.0 && !still {
            roll += g.shake * 0.022 * sin(time * 37.0);
            f.cam = f.cam + (f.right * sin(time * 31.0) + f.up * sin(time * 27.0 + 2.0)) * (0.035 * min(g.shake, 1.5));
        }
        f.cam = f.cam + c.kick;
        f.right = UP.cross(f.fwd).norm();
        f.up = f.fwd.cross(f.right);
        if roll != 0.0 {
            let (s, k) = (sin(roll), cos(roll));
            let (r, u) = (f.right, f.up);
            (f.right, f.up) = (r * k + u * s, u * k - r * s);
        }
        f.focal *= (1.0 + push + c.zoom + c.punch) * (1.0 - 0.13 * c.rush);
        (f.rush, f.rush_x, f.rush_y) = (if c.rush < 0.03 { 0.0 } else { c.rush }, 0.0, 0.0);
        if c.eye_v.len() > 2.0 {
            // Everything flies away from where one is going.
            let d = c.eye_v.norm();
            let z = d.dot(f.fwd);
            if z > 0.3 {
                (f.rush_x, f.rush_y) = (clamp(d.dot(f.right) / z * f.focal, -0.5, 0.5) * 0.7, clamp(d.dot(f.up) / z * f.focal, -0.4, 0.4) * 0.7);
            }
        }
        // The heart beats faster as the light runs down.
        let danger = max(1.0 - g.pl.light * 0.018, 0.0);
        let b = max(sin(time * 6.6), 0.0);
        let beat = if g.locked == 0 { danger * b * b * b * b } else { 0.0 };
        f.vignette += 0.30 * beat;
        f.split = if still { 0.0 } else { c.split * c.split + 0.22 * beat };
        f.expose = 1.0 + c.glare;
        f.flare = max(c.flare * 1.2, if g.bars > 0.5 { 0.30 } else { 0.0 });
        f.nshocks = 0;
        for s in &c.shocks {
            if s.age >= s.life {
                continue;
            }
            let d = s.p - f.cam;
            let z = d.dot(f.fwd);
            if z < 0.6 {
                continue;
            }
            let t = s.age / s.life;
            let k = f.focal / z;
            let i = f.nshocks as usize;
            f.shocks[i] = [d.dot(f.right) * k, d.dot(f.up) * k, s.r * (1.0 - (1.0 - t) * (1.0 - t)) * k, s.k * 0.075 * (1.0 - t) * (1.0 - t)];
            f.nshocks += 1;
        }
    }

    pub fn show_effects(&self, f: &mut Frame, lights: &mut Lights) {
        let g = &self.game;
        let c = &g.fx;
        let time = g.time;
        let cam = f.cam;
        for d in &c.decals {
            if d.age <= 0.0 || d.age >= d.life {
                continue;
            }
            let t = d.age / d.life;
            let grown = 1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t);
            let (k, spin) = if d.kind == spr::RUNE { (min(t * 7.0, 1.0) * (1.0 - smooth(0.55, 1.0, t)), time * 0.7) } else { ((1.0 - t) * (1.0 - t * 0.5), d.p.x + d.p.z) };
            f.turned(d.kind, d.p, mix(d.from, d.to, grown), d.c, d.k * k, spin);
        }
        for m in &c.motes {
            if m.age <= 0.0 || m.age >= m.life {
                continue;
            }
            let to = if m.home != 0 { g.pl.p + UP * 1.5 } else { m.to };
            let at = |t: f32| {
                let t = sat(t);
                let s = t * t * (3.0 - 2.0 * t);
                mix3(m.from, to, s) + m.side * (4.0 * t * (1.0 - t) * (1.0 - t))
            };
            let t = m.age / m.life;
            let p = at(t);
            f.ribbon(at(t - 0.16), p, 0.004, 0.045, m.c, 0.7);
            f.sprite(spr::GLOW, p, 0.24, m.c, 0.85);
            f.sprite(spr::GLOW, p, 0.09, 0xffffff, 1.0);
        }
        for p in &c.pillars {
            if p.age >= p.life {
                continue;
            }
            let t = p.age / p.life;
            let k = min(t * 9.0, 1.0) * (1.0 - smooth(0.45, 1.0, t));
            let high = 75.0 * smooth(0.0, 0.16, t);
            f.beam(p.p - UP * 0.5, p.p + UP * high, 1.5 * p.r, 3.4 * p.r, p.c, 0.34 * k);
            f.beam(p.p - UP * 0.5, p.p + UP * high, 0.42 * p.r, 1.2 * p.r, 0xffffff, 0.45 * k);
            // Two strands of light wind around it.
            for n in 0..44 {
                let u = n as f32 / 44.0;
                let y = fract(u + p.age * 0.32) * 17.0;
                let a = y * 0.72 + p.age * 2.4 + if n % 2 == 0 { 0.0 } else { PI };
                let r = (1.5 + 0.06 * y) * p.r;
                f.sprite(spr::GLOW, p.p + v3(sin(a) * r, y, cos(a) * r), 0.24, if n % 4 < 2 { p.c } else { 0xffffff }, 0.85 * k * (1.0 - y / 17.0));
            }
            lights.add(p.p + UP * 4.0, 26.0, unpack(hex(p.c)) * (1.5 * k), 0.8);
        }
        for b in &c.bolts {
            if b.age < b.life {
                self.draw_bolt(f, lights, b);
            }
        }
        for s in &c.shells {
            if s.left > 0.0 {
                f.sprite(spr::SPARK, s.p, 1.5, 0xfff0d0, 1.0);
            }
        }
        for s in &c.comets {
            if s.left > 0.0 {
                let t = s.left / s.full;
                let k = min(t * 3.0, 1.0) * min((1.0 - t) * 5.0, 1.0) * if f.mood.stars > 0.3 { 1.0 } else { 0.5 };
                f.ribbon(s.p - s.v * 0.42, s.p, 0.1, 1.1, s.c, 0.8 * k);
                f.sprite(spr::GLOW, s.p, 5.5, s.c, 0.9 * k);
                f.sprite(spr::SPARK, s.p, 6.5, 0xffffff, 0.9 * k);
            }
        }
        if c.plume_t > 0.0 {
            // The throat of the mountain.
            let k = min(c.plume_t, 1.0) * (0.8 + 0.2 * sin(time * 23.0));
            f.beam(c.plume_p - UP * 3.0, c.plume_p + UP * 26.0, 2.6, 5.0, 0xff6a24, 0.55 * k);
            f.beam(c.plume_p - UP * 3.0, c.plume_p + UP * 17.0, 1.3, 2.0, 0xffe08a, 0.8 * k);
            f.sprite(spr::GLOW, c.plume_p + UP * 4.0, 19.0, 0xff7a30, 0.55 * k);
            lights.add(c.plume_p + UP * 7.0, 60.0, v3(1.0, 0.36, 0.12) * (2.0 * k), 0.0);
        }
        if g.sp == sp::FALL {
            // A shooting star with an acorn on its head.
            let p = g.pl.p + UP * 1.5;
            for (w, long, col, s) in [(0.72, 6.0, 0xffa060, 0.24), (0.38, 8.0, 0xffd890, 0.34), (0.14, 3.6, 0xffffff, 0.5)] {
                f.ribbon(p, p + v3(0.5 * sin(time * 3.0), long, 0.5 * cos(time * 2.3)), w, 0.02, col, s);
            }
        }
        if g.sp == sp::STAGE {
            // Beams that sweep the sky behind the stage.
            for k in 0..6 {
                let q = self.on_ground(-10.0 + 4.0 * k as f32, 166.0);
                let a = 0.55 * sin(time * 0.9 + k as f32 * 1.3);
                let d = v3(sin(a), 1.0, -0.25 + 0.2 * cos(time * 0.7 + k as f32)).norm();
                f.beam(q, q + d * 34.0, 0.12, 1.7, [0xff8ab0, 0xffd45a, 0x7ad0ff, 0x8ff0a0, 0xc69aff, 0xffa060][k], 0.26);
            }
        }
        // Two threads of air behind the leaves.
        for i in 1..c.ntips {
            let u = i as f32 / c.ntips as f32;
            for s in 0..2 {
                let near = smooth(1.5, 4.5, (c.tips[i][s] - cam).len());
                f.ribbon(c.tips[i][s], c.tips[i - 1][s], 0.045 * (1.0 - u), 0.045 * (1.0 - u) + 0.003, 0xe8fff4, 0.50 * (1.0 - u) * near * c.tips_k);
            }
        }
        self.show_wind(f);
        self.show_air(f, lights);
        self.show_sun(f);
    }

    fn draw_bolt(&self, f: &mut Frame, lights: &mut Lights, b: &Bolt) {
        let t = b.age / b.life;
        let beat = (b.age * 17.0) as i32;
        let flicker = 0.45 + 0.55 * unit(hash2(beat, b.seed as i32 & 0xffff));
        let k = (1.0 - t) * flicker;
        let along = b.q - b.p;
        let long = along.len();
        let side = along.cross(if abs(along.y) > long * 0.8 { v3(1.0, 0.0, 0.3) } else { UP }).norm();
        let other = along.norm().cross(side);
        let mut last = b.p;
        for i in 1..13 {
            let u = i as f32 / 12.0;
            let h = hash2(i + beat / 3 * 64, b.seed as i32 & 0xffff);
            let (x, y) = (unit(h) - 0.5, unit(h.wrapping_mul(0x9E3779B1)) - 0.5);
            let loose = long * 0.16 * sin(u * PI) + long * 0.02;
            let p = if i == 12 { b.q } else { b.p + along * u + (side * x + other * y) * loose };
            f.ribbon(last, p, b.wide * 0.34, b.wide * 0.34, 0xffffff, k);
            f.ribbon(last, p, b.wide * 2.4, b.wide * 2.4, b.c, 0.38 * k);
            if i == 4 || i == 7 || i == 9 {
                // It branches.
                let q = p + (along * 0.16 + (side * y + other * x) * (long * 0.42));
                let m = mix3(p, q, 0.5) + side * (x * long * 0.07);
                f.ribbon(p, m, b.wide * 0.22, b.wide * 0.16, 0xffffff, 0.7 * k);
                f.ribbon(m, q, b.wide * 0.16, 0.0, 0xffffff, 0.6 * k);
                f.ribbon(p, q, b.wide * 1.4, 0.0, b.c, 0.26 * k);
            }
            last = p;
        }
        f.sprite(spr::GLOW, b.q, b.wide * 9.0, b.c, 0.7 * k);
        f.sprite(spr::GLOW, b.p, b.wide * 9.0, b.c, 0.5 * k);
        lights.add(mix3(b.p, b.q, 0.6), clamp(long * 0.9, 8.0, 40.0), unpack(hex(b.c)) * (1.6 * k), 0.0);
    }

    /// Air that rushes by.
    fn show_wind(&self, f: &mut Frame) {
        let c = &self.game.fx;
        if c.rush < 0.06 || c.eye_v.len() < 3.0 {
            return;
        }
        let d = c.eye_v.norm();
        let long = clamp(c.eye_v.len() * 0.075, 0.5, 2.2);
        let wrap = |v: f32, s: f32| (fract(v / s) - 0.5) * s;
        let n = (46.0 * self.many() * sat(c.rush * 1.6)) as i32;
        for k in 0..n {
            let h = hash2(k, 401);
            let (a, b, e) = (unit(h), unit(h.wrapping_mul(0x9E3779B1)), unit(h.wrapping_mul(0x85EBCA77)));
            let o = f.cam + d * 5.0;
            let p = o + v3(wrap(a * 14.0 - o.x, 14.0), wrap(b * 10.0 - o.y, 10.0), wrap(e * 14.0 - o.z, 14.0));
            // Not through the middle of the picture.
            let to = p - f.cam;
            let off = (to - f.fwd * to.dot(f.fwd)).len();
            if to.len() < 1.6 || off < 1.7 {
                continue;
            }
            f.beam(p, p + d * long, 0.012, 0.012, 0xffffff, 0.55 * c.rush * mix(0.4, 1.0, a));
        }
    }

    /// Small lights that the sun throws into the lens.
    fn show_sun(&self, f: &mut Frame) {
        let k = self.game.fx.sun * f.mood.sun_disc * (1.0 - f.fade_by);
        if k < 0.02 {
            return;
        }
        let z = SUN.dot(f.fwd);
        if z < 0.3 {
            return;
        }
        let (x, y) = (SUN.dot(f.right) / z * f.focal, SUN.dot(f.up) / z * f.focal);
        let edge = 1.0 - smooth(0.75, 1.2, (x * x * 0.6 + y * y).sqrt() * 1.4);
        if edge <= 0.0 {
            return;
        }
        for (m, size, c, s, ring) in [(0.62, 0.050, 0xffd890, 0.16, false), (0.34, 0.095, 0x8ad8ff, 0.10, true), (-0.18, 0.040, 0xffb0c0, 0.16, false), (-0.42, 0.13, 0xa8ffc8, 0.09, true), (-0.74, 0.21, 0xffe0a0, 0.09, false), (-0.96, 0.07, 0xb8a8ff, 0.14, false)] {
            let p = f.cam + (f.fwd + f.right * (x * m / f.focal) + f.up * (y * m / f.focal)) * 1.6;
            f.sprite(if ring { spr::RING } else { spr::GLOW }, p, size * 1.6, c, s * k * edge * if ring { 1.0 } else { 1.8 });
        }
    }

    /// What the air and the ground of each world are full of.
    fn show_air(&self, f: &mut Frame, lights: &mut Lights) {
        let g = &self.game;
        let time = g.time;
        let cam = f.cam;
        let rich = self.many();
        if matches!(g.sp, sp::FALL | sp::DREAM | sp::CREDITS | sp::ROLL) {
            return;
        }
        let wrap = |v: f32, s: f32| (fract(v / s) - 0.5) * s;
        let ahead = cam + v3(f.fwd.x, 0.0, f.fwd.z).flat_dir() * 8.0;
        let ground = |x: f32, z: f32| self.land.ground(x, z, g.pl.p.y + 3.0).map(|q| q.1);
        match self.level.realm {
            1 => {
                // Snow that glitters.
                for k in 0..(44.0 * rich) as i32 {
                    let h = hash2(k, 911);
                    let (a, b, e) = (unit(h), unit(h.wrapping_mul(0x9E3779B1)), unit(h.wrapping_mul(0x85EBCA77)));
                    let (x, z) = (ahead.x + wrap(a * 20.0 - ahead.x, 20.0), ahead.z + wrap(b * 20.0 - ahead.z, 20.0));
                    let s = max(sin(time * (0.7 + e) + e * 40.0 + (cam.x + cam.z) * 1.7), 0.0);
                    let s = s * s * s * s;
                    if s < 0.08 {
                        continue;
                    }
                    if let Some(y) = ground(x, z) {
                        f.sprite(spr::SPARK, v3(x, y + 0.05, z), 0.17, if k % 3 == 0 { 0xcfe8ff } else { 0xffffff }, 0.9 * s);
                    }
                }
                // Wisps of it run over the ground.
                self.gusts(f, 0xffffff, 0.10, 0.7);
            }
            2 => self.gusts(f, 0xf4d49a, 0.13, 1.0),
            3 => {
                // Will-o'-the-wisps, that keep their distance.
                for k in 0..6 {
                    let h = hash2(k, 77);
                    let (a, b) = (unit(h), unit(h.wrapping_mul(0x9E3779B1)));
                    let (x, z) = (ahead.x + wrap(a * 46.0 - ahead.x + 2.0 * sin(time * 0.31 + a * 9.0), 46.0), ahead.z + wrap(b * 46.0 - ahead.z + 2.0 * cos(time * 0.27 + b * 9.0), 46.0));
                    let near = (v3(x, 0.0, z) - v3(g.pl.p.x, 0.0, g.pl.p.z)).len();
                    let s = smooth(4.0, 7.5, near) * (1.0 - smooth(17.0, 23.0, near));
                    if s < 0.03 {
                        continue;
                    }
                    if let Some(y) = ground(x, z) {
                        let p = v3(x, y + 1.0 + 0.3 * sin(time * 1.3 + a * 20.0), z);
                        let c = if k % 3 == 0 { 0xb890ff } else { 0x7ae8ff };
                        f.turned(spr::FLAME, p, 0.42, c, 0.95 * s, a * 9.0);
                        f.turned(spr::FLAME, p - UP * 0.08, 0.22, 0xffffff, 0.9 * s, a * 9.0 + 1.0);
                        f.sprite(spr::GLOW, p, 1.5, c, 0.34 * s);
                        if near < 14.0 {
                            lights.add(p, 4.0, unpack(hex(c)) * (0.55 * s), 0.0);
                        }
                    }
                }
            }
            4 => {
                // Shafts of light from the surface, far above.
                for k in 0..(8.0 * rich) as i32 {
                    let h = hash2(k, 313);
                    let (a, b) = (unit(h), unit(h.wrapping_mul(0x9E3779B1)));
                    let (x, z) = (ahead.x + wrap(a * 44.0 - ahead.x, 44.0), ahead.z + wrap(b * 44.0 - ahead.z, 44.0));
                    let p = v3(x, g.pl.p.y - 3.0, z);
                    let far = (p - cam).flat();
                    let s = smooth(4.0, 9.0, far) * (1.0 - smooth(16.0, 22.0, far)) * (0.6 + 0.4 * sin(time * 0.6 + a * 20.0));
                    if s > 0.02 {
                        f.beam(p, p + v3(5.0, 26.0, 3.0), 1.5, 0.7, 0x9af0ff, 0.12 * s);
                    }
                }
            }
            5 if f.mood.sun_disc < 0.5 => {
                // Every drop leaves a ring.
                for k in 0..(46.0 * rich) as i32 {
                    let t = time * 1.7 + k as f32 * 0.618;
                    let h = hash2(k, ifloor(t));
                    let t = fract(t);
                    let (a, b) = (unit(h) - 0.5, unit(h.wrapping_mul(0x9E3779B1)) - 0.5);
                    let (x, z) = (ahead.x + a * 19.0, ahead.z + b * 19.0);
                    if let Some(y) = ground(x, z) {
                        f.sprite(spr::SHOCK, v3(x, y + 0.05, z), 0.05 + 0.30 * t, 0xcfe0ff, 0.75 * (1.0 - t));
                        if t < 0.22 {
                            f.beam(v3(x, y, z), v3(x, y + 0.24 * (1.0 - t * 3.0), z), 0.012, 0.004, 0xe8f2ff, 0.8);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    /// Snow or sand that the wind drives low over the ground.
    fn gusts(&self, f: &mut Frame, c: u32, strength: f32, long: f32) {
        let g = &self.game;
        let time = g.time;
        let wrap = |v: f32, s: f32| (fract(v / s) - 0.5) * s;
        let o = f.cam + v3(f.fwd.x, 0.0, f.fwd.z).flat_dir() * 9.0;
        for k in 0..(20.0 * self.many()) as i32 {
            let h = hash2(k, 517);
            let (a, b) = (unit(h), unit(h.wrapping_mul(0x9E3779B1)));
            let (x, z) = (o.x + wrap(a * 26.0 + time * mix(5.0, 9.0, b) - o.x, 26.0), o.z + wrap(b * 26.0 + time * 0.9 - o.z, 26.0));
            if let Some(q) = self.land.ground(x, z, g.pl.p.y + 3.0) {
                let wave = 0.10 + 0.08 * sin(x * 0.9 + time * 2.0);
                let edge = (v3(x, 0.0, z) - v3(o.x, 0.0, o.z)).len();
                let s = strength * (0.4 + 0.6 * max(sin(time * 0.8 + b * 20.0), 0.0)) * (1.0 - smooth(9.0, 13.0, edge));
                f.beam(v3(x, q.1 + wave, z), v3(x + 2.6 * long, q.1 + wave + 0.06, z + 0.35), 0.15, 0.06, c, s);
            }
        }
    }
}
