//! The state of the game, how the robot moves, and how the camera follows.

use crate::World;
use crate::actors::{Pose, look};
use crate::frame::*;
use crate::level::*;
use crate::math::*;
use crate::story::*;

pub const MAX_ENTS: usize = 280;
pub const MAX_PARTS: usize = 1100;

pub mod kind {
    pub const NONE: u32 = 0;
    pub const LANTERN: u32 = 1;
    pub const BEACON: u32 = 2;
    pub const SEED: u32 = 3;
    pub const SHARD: u32 = 4;
    pub const ITEM: u32 = 5;
    pub const FOLK: u32 = 6;
    pub const KID: u32 = 7;
    pub const SHADE: u32 = 8;
    pub const MILL: u32 = 9;
    pub const DRAFT: u32 = 10;
    pub const RING: u32 = 11;
    pub const MIRROR: u32 = 12;
    pub const SOURCE: u32 = 13;
    pub const TARGET: u32 = 14;
    pub const CHIME: u32 = 15;
    pub const STATUE: u32 = 16;
    pub const LOOK: u32 = 17;
    pub const TEAR: u32 = 18;
    pub const CATCH: u32 = 19;
    /// Somebody of the second part, who says the lines of the command that put them there.
    pub const NPC: u32 = 20;
    /// Something to look at, in the same way.
    pub const SPOT: u32 = 21;
    pub const FIRE: u32 = 22;
    /// Picked up by touching it.
    pub const ORB: u32 = 23;
    pub const SWITCH: u32 = 24;
    /// Only for the eye.
    pub const DECOR: u32 = 25;
    /// The lamp that turns the mast into a lighthouse.
    pub const BIGLAMP: u32 = 26;
    /// An animal that likes to be petted.
    pub const CRITTER: u32 = 27;
    pub const SHEEP: u32 = 28;
    /// Where a star flower can grow.
    pub const PLOT: u32 = 29;
}

/// Sounds, by the numbers that the page plays.
pub mod snd {
    pub const JUMP: u32 = 1;
    pub const LAND: u32 = 2;
    pub const STEP: u32 = 3;
    pub const SEED: u32 = 4;
    pub const LIGHT: u32 = 5;
    pub const SPRING: u32 = 6;
    pub const HURT: u32 = 7;
    pub const NEXT: u32 = 8;
    pub const ITEM: u32 = 9;
    pub const RUMBLE: u32 = 10;
    pub const FANFARE: u32 = 11;
    pub const TWINKLE: u32 = 12;
    pub const VANISH: u32 = 13;
    pub const PULSE: u32 = 15;
    pub const GLIDE: u32 = 16;
    pub const RING: u32 = 17;
    pub const FOUND: u32 = 18;
    pub const FAIL: u32 = 19;
    pub const NOTE: u32 = 20;
    pub const CLICK: u32 = 25;
    pub const POOF: u32 = 26;
    pub const SHARD: u32 = 27;
    pub const OUT: u32 = 28;
    // The third part.
    pub const SNORE_IN: u32 = 31;
    pub const SNORE_OUT: u32 = 32;
    pub const BAA: u32 = 33;
    pub const HAMMER: u32 = 34;
    pub const SPLASH: u32 = 35;
    pub const FALLING: u32 = 36;
    pub const CAUGHT: u32 = 37;
    pub const GIGGLE: u32 = 38;
    pub const PET: u32 = 40;
    pub const BUBBLE: u32 = 41;
    pub const POP: u32 = 47;
    pub const LAVA: u32 = 48;
    pub const WHEELS: u32 = 49;
    pub const STEP_SNOW: u32 = 51;
    pub const STEP_SAND: u32 = 52;
    pub const STEP_WATER: u32 = 53;
    pub const STEP_WOOD: u32 = 54;
    pub const THREAD: u32 = 56;
    pub const PERFECT: u32 = 57;
    pub const GOOD: u32 = 58;
    pub const MISS: u32 = 59;
}

pub mod btn {
    pub const JUMP: u32 = 1;
    pub const USE: u32 = 2;
    pub const PULSE: u32 = 4;
    pub const DIM: u32 = 8;
    pub const NEXT: u32 = 16;
    pub const LEFT: u32 = 32;
    pub const RIGHT: u32 = 64;
    pub const REST: u32 = 128;
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Ent {
    pub kind: u32,
    pub group: u32,
    /// Lit, found, taken or solved.
    pub on: u32,
    pub id: u32,
    pub p: V3,
    pub yaw: f32,
    pub t: f32,
    pub a: f32,
    pub b: f32,
    pub state: u32,
    pub home: V3,
    pub to: V3,
}
const NO_ENT: Ent = Ent { kind: 0, group: 0, on: 0, id: 0, p: ZERO, yaw: 0.0, t: 0.0, a: 0.0, b: 0.0, state: 0, home: ZERO, to: ZERO };

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Part {
    pub p: V3,
    pub life: f32,
    pub v: V3,
    pub full: f32,
    pub c: u32,
    pub kind: u32,
    pub size: f32,
    pub spin: f32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Player {
    pub p: V3,
    pub v: V3,
    pub yaw: f32,
    pub grounded: u32,
    pub coyote: f32,
    pub buffer: f32,
    pub air_time: f32,
    pub gliding: u32,
    pub light: f32,
    pub squash: f32,
    pub squash_v: f32,
    pub hurt: f32,
    pub dim: f32,
    pub pulse: f32,
    pub pulse_wait: f32,
    pub wet: u32,
    pub on_tag: u32,
    pub safe: V3,
    pub stride: f32,
    /// After being caught one stands still for a moment, and does not glide before Jump was let go.
    pub hold: f32,
    pub tired: u32,
    /// How long one has been sinking below a place that cannot be reached any more.
    pub missed: f32,
    /// Where one was caught last, and how often in a row.
    pub again: V3,
    pub times: u32,
}

/// Text that the page shows: where it starts, how long it is, and a number that changes with it.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Text {
    pub at: usize,
    pub len: usize,
    pub rev: usize,
}
pub mod ui {
    pub const NAME: usize = 0;
    pub const LINE: usize = 1;
    pub const GOAL: usize = 2;
    pub const KEYS: usize = 3;
    pub const TITLE: usize = 4;
    pub const SUB: usize = 5;
    pub const TOAST: usize = 6;
    pub const PROMPT: usize = 7;
    pub const PICK_A: usize = 8;
    pub const PICK_B: usize = 9;
    /// A page of the journal.
    pub const PAGE: usize = 10;
}

#[repr(C)]
pub struct Game {
    pub texts: [Text; 14],
    pub hud: [f32; 64],
    pub sounds: [u32; 32],
    pub nsounds: u32,

    pub mx: f32,
    pub mz: f32,
    pub held: u32,
    pub down: u32,
    pub time: f32,
    pub dt: f32,
    pub pl: Player,
    pub pose: Pose,

    pub cam_yaw: f32,
    pub cam_pitch: f32,
    pub cam_far: f32,
    /// How far the camera may be while something stands in between, and for how long it has.
    pub cam_near: f32,
    pub cam_hid: f32,
    pub cam_p: V3,
    pub cam_at: V3,
    pub cam_idle: f32,
    /// How far the camera has gone over to a view of two who talk, where the other one stands, from which side it looks,
    /// and to whose face it leans. `kept` is what it would look at otherwise.
    pub shot: f32,
    pub shot_at: V3,
    pub shot_side: f32,
    pub shot_up: f32,
    pub shot_lean: f32,
    pub kept: V3,
    /// How long the robot has had nothing to do, and how long ago it stopped facing the camera.
    pub idle_t: f32,
    pub facing: f32,
    pub swing: f32,
    /// How long it still beams, and how much it is afraid.
    pub joy: f32,
    pub fright: f32,
    /// The small shade: see `World::pal`.
    pub pal: u32,
    pub pal_p: V3,
    pub pal_yaw: f32,
    pub pal_t: f32,
    pub pal_run: f32,
    /// How many follow behind, and the last places where the robot has been.
    pub crew: u32,
    /// The thing that tells its lines, and the next of them.
    pub tells: u32,
    pub tells_i: u32,
    pub steps: [V3; 40],
    /// The colors of a painted square, and how many pancakes are on the robot's head.
    pub cells: [u8; 128],
    pub flapjacks: u32,
    /// 0 follows the robot, 1 moves between two views.
    pub cine: u32,
    pub cine_t: f32,
    pub cine_len: f32,
    pub cine_from: [V3; 2],
    pub cine_to: [V3; 2],
    /// The view that the story asked for, and how many lines have been spoken in it.
    pub wide: [V3; 2],
    pub close: u32,
    pub bars: f32,
    pub locked: u32,
    pub shake: f32,

    pub pc: usize,
    pub step_t: f32,
    pub entered: u32,
    pub chapter: u32,
    pub save_rev: u32,
    pub powers: u32,
    /// A talk outside the story: which list, and the line.
    pub talk: u32,
    pub talk_a: u32,
    pub talk_b: u32,
    pub talk_i: u32,
    pub line_auto: f32,
    pub line_look: u32,
    pub line_who: u32,

    pub ents: [Ent; MAX_ENTS],
    pub parts: [Part; MAX_PARTS],
    pub part_at: usize,
    pub seeds: u32,
    pub shards: u32,

    pub mood_a: Mood,
    pub mood_b: Mood,
    pub mood_t: f32,
    pub mood_len: f32,
    pub mood_now: Mood,
    pub drain: f32,

    pub hush: f32,
    pub hush_to: f32,
    pub hush_fall: f32,
    pub hush_y: f32,
    pub hush_y_to: f32,
    pub hush_y_speed: f32,
    pub hush_n: V3,
    pub hush_d: f32,
    pub hush_d_speed: f32,

    pub waves: [Ball; 6],
    pub nwaves: usize,
    pub wave_speed: f32,

    pub fade: f32,
    pub fade_to: f32,
    pub fade_speed: f32,
    pub fade_white: u32,
    pub music: u32,

    pub mongi: u32,
    pub mongi_p: V3,
    pub girl: u32,
    pub girl_mask: u32,
    pub girl_p: V3,
    pub girl_yaw: f32,
    pub whale: u32,
    pub whale_p: V3,
    pub whale_yaw: f32,
    pub whale_roll: f32,

    /// The special scene that runs.
    pub sp: u32,
    pub sp_t: f32,
    pub sp_n: u32,
    pub sp_k: u32,
    pub sp_a: f32,
    pub sp_b: f32,
    pub sp_x: [f32; 24],
    /// A high place that one cannot climb back to.
    pub perch: V3,
    /// Where the light went out last, and how often in a row: after the second time it all hurts less.
    pub out_at: V3,
    pub outs: u32,
    /// `has_hint` of the frame before, for whatever runs before the scene sets it anew.
    pub had_hint: u32,
    pub check: V3,
    pub check_yaw: f32,
    pub fails: u32,
    pub down_t: f32,
    pub path: [u8; 40],
    pub path_n: usize,
    pub path_i: usize,
    pub path_for: V3,
    pub hint: V3,
    pub has_hint: u32,
    pub cooldown: f32,
    pub rng: Rng,
    pub played: f32,
    /// Which beacons burn, and whether the great lamp does.
    pub beacons: u32,
    pub tower: f32,
    pub reach_of_grass: f32,
    /// The camera is to turn towards the hint, once.
    pub aim: u32,

    /// The world that the things of the game belong to, plus 1, and the one that the page is to load.
    pub realm: u32,
    pub want: u32,
    /// What an automatic player should press.
    pub tip: u32,
    /// Under water, how fast the cold bites, and what the wind does.
    pub swim: u32,
    pub cold: f32,
    pub push: V3,
    pub on_ice: u32,
    /// The little one that follows, and how it stands.
    pub ttori: u32,
    pub ttori_p: V3,
    pub ttori_yaw: f32,
    pub ttori_look: u32,
    pub pose2: Pose,
    pub trail: [V3; 32],
    pub trail_at: usize,
    pub train: u32,
    pub train_p: V3,
    pub train_yaw: f32,
    pub train_v: f32,
    /// The noise around whoever makes it.
    pub noise: f32,
    pub noise_p: V3,
    pub flash: f32,
    pub duck: f32,
    /// Which of two sets of platforms stands.
    pub flip: u32,
    pub nameless: u32,
    /// Which calls come by themselves, plus 1, and since when.
    pub tell: u32,
    pub tell_t: f32,
    /// So cold that a fire comes first.
    pub chill: u32,

    // ---- The third part.
    /// Shades and hunters are seen in mirrors only.
    pub unseen: u32,
    /// The eyes of the Night: how they are, where, how large, and how far open.
    pub giant: u32,
    pub giant_p: V3,
    pub giant_s: f32,
    pub giant_lid: f32,
    pub tower2: f32,
    /// Which robots have put out their lights.
    pub lights: u32,
    pub fest: u32,
    pub moon: f32,
    /// How many of the ghosts have been painted.
    pub paint: u32,
    pub moon_to: f32,
    pub snap: f32,
    /// Time goes slower for a moment: how much, and for how long.
    pub slow: f32,
    pub slow_t: f32,
    /// Creatures that have been petted, and star flowers that grow.
    pub pets: u32,
    pub garden: u32,
    /// Whether the robot sits, how long, and how far it has sat down.
    pub resting: u32,
    pub rest_t: f32,
    /// Rings on the water: place, age and strength.
    pub drops: [[f32; 4]; 10],
    pub drop_at: usize,
    /// Which command drew a picture that stays, plus 1.
    pub drawn: u32,
    pub ambience: u32,
    pub rumble: f32,
    /// 1 the light does not run down, 2 no shaking, 4 soft flashes.
    pub assist: u32,
    /// The shape of the picture where it is known, and 0 where not.
    pub narrow: f32,
    pub wet_t: f32,
    pub fx: crate::vfx::Vfx,
}

pub const GRAVITY: f32 = 24.0;

/// Places to walk through between islands, in chains. The last number tells the chain, and chains
/// meet where they share a place.
pub const NODE_COUNT: usize = 89;
pub const NODES: [[f32; 4]; NODE_COUNT] = [
    [0.0, 8.0, 40.0, 0.0], [2.0, 3.6, 49.0, 0.0], [2.4, 3.4, 53.6, 0.0], [5.0, 3.6, 59.0, 0.0],
    [3.6, 3.6, 67.0, 0.0], [0.6, 3.9, 70.8, 0.0], [-4.0, 3.4, 76.5, 0.0], [-4.4, 3.4, 81.0, 0.0],
    [-2.0, 2.4, 92.0, 0.0], [0.0, 2.6, 112.0, 0.0], [0.0, 2.6, 112.0, 1.0], [-13.0, 2.6, 133.0, 1.0],
    [-28.0, 2.6, 143.0, 1.0], [-53.0, 2.4, 145.0, 1.0], [-60.5, 3.2, 146.0, 1.0], [-64.0, 3.7, 148.0, 1.0],
    [-72.0, 4.0, 149.5, 1.0], [-92.0, 4.2, 155.0, 1.0], [-97.2, 5.4, 157.6, 1.0], [-100.4, 6.8, 159.0, 1.0],
    [-103.2, 8.2, 161.2, 1.0], [-104.8, 9.6, 164.4, 1.0], [-104.4, 11.0, 168.0, 1.0], [-104.8, 12.4, 171.4, 1.0],
    [-112.0, 14.0, 171.0, 1.0], [-129.5, 14.0, 171.0, 1.0], [-129.5, 31.0, 171.0, 1.0], [-148.0, 26.0, 163.0, 1.0], [-164.0, 26.0, 171.0, 1.0],
    [-166.2, 27.0, 177.0, 1.0], [-166.2, 45.0, 177.0, 1.0], [-168.0, 40.0, 200.0, 1.0], [-158.0, 40.0, 211.0, 1.0], [-152.0, 41.0, 212.5, 1.0], [-152.0, 58.0, 212.5, 1.0],
    [-128.0, 52.0, 220.0, 1.0], [0.0, 2.6, 112.0, 2.0], [13.0, 2.6, 133.0, 2.0], [28.0, 2.6, 143.0, 2.0],
    [51.5, 2.4, 145.0, 2.0], [56.6, 2.8, 145.4, 2.0], [60.5, 3.0, 146.0, 2.0], [64.8, 3.0, 147.5, 2.0],
    [68.8, 2.8, 148.5, 2.0], [76.0, 2.4, 149.5, 2.0], [92.0, 2.0, 151.0, 2.0], [97.6, 2.2, 152.0, 2.0],
    [101.4, 1.6, 153.0, 2.0], [109.0, 0.5, 153.5, 2.0], [134.0, 0.6, 143.5, 2.0], [140.0, 1.1, 146.0, 2.0],
    [147.0, -1.1, 153.6, 2.0], [150.4, -1.1, 156.6, 2.0], [153.6, -0.6, 159.2, 2.0], [160.0, 0.8, 165.0, 2.0],
    [168.4, -1.0, 168.8, 2.0], [171.6, -1.1, 171.2, 2.0], [174.6, -0.7, 173.6, 2.0], [183.0, -0.1, 181.0, 2.0],
    [172.0, 0.0, 196.0, 2.0], [160.0, 0.0, 201.0, 2.0], [-13.0, 2.6, 133.0, 3.0], [-13.0, 2.6, 148.0, 3.0],
    [0.0, 3.0, 155.0, 3.0], [13.0, 2.6, 133.0, 4.0], [13.0, 2.6, 148.0, 4.0], [0.0, 3.0, 155.0, 4.0],
    [0.0, 3.0, 155.0, 5.0], [0.0, 5.4, 194.0, 5.0], [0.2, 5.4, 199.4, 5.0], [1.6, 6.5, 202.8, 5.0],
    [0.4, 7.5, 206.2, 5.0], [1.4, 8.3, 209.4, 5.0], [2.6, 8.8, 226.0, 5.0], [6.6, 10.0, 232.0, 5.0],
    [9.8, 11.4, 234.0, 5.0], [12.6, 12.8, 236.8, 5.0], [13.8, 14.1, 240.2, 5.0], [8.0, 15.0, 246.0, 5.0],
    [6.0, 16.4, 254.6, 5.0], [3.8, 17.3, 257.0, 5.0], [1.0, 18.2, 262.0, 5.0], [0.0, 18.0, 286.0, 5.0],
    [-28.0, 2.6, 143.0, 6.0], [-28.0, 2.6, 152.0, 6.0],
    [-148.0, 26.0, 163.0, 7.0], [-140.0, 24.0, 158.0, 7.0], [-138.0, 17.5, 166.0, 7.0], [-129.5, 14.0, 171.0, 7.0],
];
impl Game {
    /// How much of a blow is felt, by how often the light went out here.
    fn mercy(&self) -> f32 {
        if self.outs < 2 || (self.check - self.out_at).len() > 1.0 { 1.0 } else if self.outs < 4 { 0.65 } else { 0.45 }
    }
}

impl World {
    pub fn text(&mut self, slot: usize, s: &'static str) {
        let t = &mut self.game.texts[slot];
        t.at = s.as_ptr() as usize;
        t.len = s.len();
        t.rev += 1;
    }
    pub fn sound(&mut self, id: u32) {
        let g = &mut self.game;
        if g.nsounds < 32 {
            g.sounds[g.nsounds as usize] = id;
            g.nsounds += 1;
        }
    }
    pub fn part(&mut self, kind: u32, p: V3, v: V3, life: f32, size: f32, c: u32) {
        let g = &mut self.game;
        let i = g.part_at;
        let spin = g.rng.range(0.0, TAU);
        g.parts[i] = Part { p, life, v, full: life, c, kind, size, spin };
        g.part_at = (i + 1) % MAX_PARTS;
    }
    pub fn burst(&mut self, p: V3, n: u32, speed: f32, c: u32, size: f32) {
        for i in 0..n {
            let (a, u, s, l) = {
                let r = &mut self.game.rng;
                (r.range(0.0, TAU), r.range(-0.3, 1.0), r.range(0.4, 1.0), r.range(0.5, 1.2))
            };
            let k = (1.0 - u * u).max(0.0).sqrt();
            // Some of them leave a streak.
            let v = v3(sin(a) * k, u + 0.3, cos(a) * k) * (speed * s);
            if i % 5 < 2 {
                self.part(spr::STREAK, p, v * 1.35, l * 0.8, size * 0.17, c);
            } else {
                self.part(spr::SPARK, p, v, l, size, c);
            }
        }
        if n >= 12 {
            self.part(spr::GLOW, p, ZERO, 0.26, size * 9.0, c);
        }
        if n >= 22 {
            self.part(spr::HALO, p, ZERO, 0.5, speed * 0.7, c);
            self.stars(p, n / 7, speed * 0.8, c, size);
            self.shock(p, speed, 0.32, 0.5);
        }
    }

    /// The highest thing to stand on that is not above `p.y + step`.
    pub fn floor(&self, p: V3, step: f32) -> (f32, u32, u32) {
        let mut best = (-1e9f32, 0u32, 0u32);
        if let Some((i, h)) = self.land.ground(p.x, p.z, p.y + step) {
            best = (h, 0, 0);
            let water = self.land.isles[i].water;
            if h < water - 0.55 && water - 0.55 <= p.y + step {
                best = (water - 0.55, 9, 0);
            }
        }
        for s in &self.level.solids[..self.level.ns] {
            let (dx, dz) = (p.x - s.p.x, p.z - s.p.z);
            let d2 = dx * dx + dz * dz;
            if s.kind == 5 {
                if abs(dx) > s.r || abs(dz) > s.r || s.state < 0.0 {
                    continue;
                }
            } else if d2 > s.r * s.r || s.kind == 3 || s.state < 0.0 {
                continue;
            }
            let y = if s.kind == 1 || s.kind == 2 { s.p.y + s.h * (1.0 - d2 / (s.r * s.r)).sqrt() } else { s.p.y + s.h };
            if y <= p.y + step && y > best.0 {
                best = (y, s.kind, s.tag);
            }
        }
        best
    }
    /// Pushes a place out of whatever it is inside.
    fn push_out(&self, p: V3) -> V3 {
        let mut p = p;
        for s in &self.level.solids[..self.level.ns] {
            if s.state < 0.0 || s.kind == 4 || s.kind == 1 {
                continue;
            }
            let (dx, dz) = (p.x - s.p.x, p.z - s.p.z);
            let reach = s.r + 0.3;
            if abs(dx) > reach || abs(dz) > reach {
                continue;
            }
            let top = s.p.y + s.h;
            if s.kind == 2 {
                continue;
            }
            if p.y > top - if s.kind == 3 { 0.05 } else { 0.46 } || p.y + 1.35 < s.p.y {
                continue;
            }
            if s.kind == 5 {
                if reach - abs(dx) < reach - abs(dz) {
                    p.x = s.p.x + if dx < 0.0 { -reach } else { reach };
                } else {
                    p.z = s.p.z + if dz < 0.0 { -reach } else { reach };
                }
                continue;
            }
            let d = (dx * dx + dz * dz).sqrt();
            if d < reach {
                let k = reach / max(d, 0.01);
                p.x = s.p.x + dx * k;
                p.z = s.p.z + dz * k;
            }
        }
        p
    }

    pub fn move_player(&mut self) {
        let dt = self.game.dt;
        let g = &mut self.game;
        g.pl.hold = max(g.pl.hold - dt, 0.0);
        // Whoever presses Jump knows where they want to go, but not after the third fall: then one is about to be carried.
        if g.pl.hold > 0.0 && g.pl.hold < 0.45 && g.pl.times < 3 && g.down & btn::JUMP != 0 {
            g.pl.hold = 0.0;
        }
        if g.held & btn::JUMP == 0 {
            g.pl.tired = 0;
        }
        let free = g.locked == 0 && g.down_t <= 0.0 && g.pl.hold <= 0.0;
        let (mx, mz) = if free { (g.mx, g.mz) } else { (0.0, 0.0) };
        let (held, down) = if free { (g.held, g.down) } else { (0, 0) };
        // One gets up by wanting to go somewhere.
        if g.resting != 0 && (abs(mx) + abs(mz) > 0.3 || down & (btn::JUMP | btn::USE | btn::PULSE) != 0 || !free) {
            g.resting = 0;
        }
        let f = v3(sin(g.cam_yaw), 0.0, cos(g.cam_yaw));
        let r = v3(f.z, 0.0, -f.x);
        let wish = f * mz + r * mx;
        let amount = min(wish.flat(), 1.0);
        let dir = if amount > 0.05 { wish * (1.0 / wish.flat()) } else { ZERO };
        let mut pl = g.pl;
        let dim_to = if held & btn::DIM != 0 && g.powers & 4 != 0 { 1.0 } else { 0.0 };
        pl.dim = ease(pl.dim, dim_to, 8.0, dt);
        let mut speed = mix(7.0, 2.9, pl.dim);
        if pl.gliding != 0 {
            speed = 9.4;
        }
        if pl.wet != 0 {
            speed *= 0.62;
        }
        if g.resting != 0 {
            speed = 0.0;
        }
        if g.powers & 8 != 0 {
            speed = 10.0;
        }
        if g.swim == 1 {
            speed = mix(6.4, 2.6, pl.dim);
        }
        if g.on_ice != 0 {
            speed = 11.5;
        }
        if g.sp == sp::HOME {
            // Whoever holds small hands does not run.
            speed = min(speed, 4.3);
        }
        let rate = if g.swim == 1 { 3.2 } else if g.on_ice != 0 && pl.grounded != 0 { 1.5 } else if pl.grounded != 0 { 13.0 } else if pl.gliding != 0 { 2.6 } else { 6.0 };
        let to = dir * (speed * amount);
        pl.v.x = ease(pl.v.x, to.x, rate, dt);
        pl.v.z = ease(pl.v.z, to.z, rate, dt);
        if amount > 0.05 {
            pl.yaw += turn(pl.yaw, atan2(dir.x, dir.z)) * (1.0 - exp_neg(12.0 * dt));
        }

        let fingers = g.assist & 8 != 0;
        pl.buffer = if down & btn::JUMP != 0 { if fingers { 0.22 } else { 0.13 } } else { max(pl.buffer - dt, 0.0) };
        pl.coyote = if pl.grounded != 0 { if fingers { 0.22 } else { 0.12 } } else { max(pl.coyote - dt, 0.0) };
        let mut sounds = [0u32; 4];
        if pl.buffer > 0.0 && pl.coyote > 0.0 {
            pl.v.y = 9.3;
            pl.grounded = 0;
            pl.buffer = 0.0;
            pl.coyote = 0.0;
            pl.air_time = 0.0;
            pl.squash_v = 5.0;
            sounds[0] = snd::JUMP;
        }
        // Wind that lifts.
        let mut lift = 0.0;
        for e in &g.ents {
            if e.kind == kind::DRAFT && e.on != 0 {
                let d = v3(pl.p.x - e.p.x, 0.0, pl.p.z - e.p.z).flat();
                if d < e.a && pl.p.y > e.p.y - 7.0 && pl.p.y < e.b {
                    lift = max(lift, 1.0 - smooth(e.b - 3.0, e.b, pl.p.y) * 0.8);
                }
            }
        }
        let was = pl.gliding;
        let can = g.powers & 1 != 0 && pl.grounded == 0 && held & btn::JUMP != 0 && g.swim != 1 && pl.tired == 0;
        pl.gliding = (can && (pl.v.y < 1.0 || lift > 0.0) && (pl.air_time > 0.16)) as u32;
        if pl.gliding != 0 && was == 0 {
            sounds[1] = snd::GLIDE;
        }
        if g.swim == 1 {
            let to = if held & btn::JUMP != 0 { 4.6 } else { -2.4 };
            if down & btn::JUMP != 0 {
                pl.v.y = max(pl.v.y, 3.4);
                pl.squash_v = 4.0;
                pl.grounded = 0;
                sounds[0] = snd::GLIDE;
            }
            pl.v.y = ease(pl.v.y, to + lift * 6.0, 3.0, dt);
        } else if pl.gliding != 0 {
            let to = if lift > 0.0 { 9.5 * lift } else { -2.0 };
            pl.v.y = ease(pl.v.y, to, if lift > 0.0 { 3.2 } else { 7.0 }, dt);
        } else {
            let heavy = if pl.v.y > 0.0 && held & btn::JUMP == 0 && pl.air_time < 0.5 && pl.v.y < 9.4 { 1.9 } else { 1.0 };
            pl.v.y = max(pl.v.y - GRAVITY * heavy * dt, -26.0);
        }
        g.pl = pl;

        // Whoever would miss a stone by a hand's breadth is drawn towards it.
        if self.game.assist & 8 != 0 && pl.grounded == 0 && pl.v.y < 1.0 && self.game.swim != 1 {
            let mut best = 1.1;
            let mut pull = ZERO;
            for s in &self.level.solids[..self.level.ns] {
                let d = v3(s.p.x - pl.p.x, 0.0, s.p.z - pl.p.z);
                let (gap, top) = (d.flat() - s.r + 0.25, s.p.y + s.h);
                if s.r > 0.8 && s.r < 3.2 && s.kind != 3 && s.kind != 5 && s.state >= 0.0 && gap > 0.0 && gap < best && top < pl.p.y + 0.35 && top > pl.p.y - 3.0 {
                    best = gap;
                    pull = d * (1.0 / max(d.flat(), 0.01));
                }
            }
            pl.p = pl.p + pull * (3.4 * dt);
        }

        // Move, a little at a time where it is fast.
        let steps = if pl.v.len() * dt > 0.25 { 3 } else { 1 };
        let part = dt / steps as f32;
        let falling = pl.v.y;
        let was_grounded = pl.grounded;
        let mut landed = 0;
        let mut under = (0.0, 0, 0);
        for _ in 0..steps {
            let mut q = pl.p + (v3(pl.v.x, 0.0, pl.v.z) + self.game.push) * part;
            // Cliffs stop the robot.
            if let Some((_, h)) = self.land.ground(q.x, q.z, 1e9) {
                let run = v3(q.x - pl.p.x, 0.0, q.z - pl.p.z).flat();
                if h > pl.p.y + 0.05 && h - pl.p.y > run * 1.35 + 0.03 && h - pl.p.y < 14.0 {
                    let slide_x = v3(q.x, pl.p.y, pl.p.z);
                    let slide_z = v3(pl.p.x, pl.p.y, q.z);
                    let ok = |s: V3, run: f32, w: &World| w.land.ground(s.x, s.z, 1e9).map_or(true, |g| g.1 - pl.p.y <= run * 1.35 + 0.03 || g.1 - pl.p.y > 14.0);
                    if ok(slide_x, abs(slide_x.x - pl.p.x), self) {
                        q = slide_x;
                    } else if ok(slide_z, abs(slide_z.z - pl.p.z), self) {
                        q = slide_z;
                    } else {
                        q = pl.p;
                    }
                }
            }
            q.y = pl.p.y + pl.v.y * part;
            q = self.push_out(q);
            let step = if was_grounded != 0 || pl.v.y <= 0.0 { 0.48 } else { 0.05 };
            let floor = self.floor(v3(q.x, max(q.y, pl.p.y - 0.4), q.z), step);
            let snap = if was_grounded != 0 && pl.v.y <= 0.0 { 0.30 } else { 0.0 };
            if pl.v.y <= 0.0 && q.y <= floor.0 + snap {
                q.y = floor.0;
                landed = 1;
                under = floor;
                pl.v.y = 0.0;
            }
            pl.p = q;
        }
        pl.wet = (landed != 0 && under.1 == 9) as u32;
        pl.on_tag = if landed != 0 { under.2 } else { 0 };
        let sled = self.game.swim == 2 && (landed == 0 || under.2 == 0);
        self.game.on_ice = (sled || self.level.nice > 0 && (landed == 0 && self.game.on_ice != 0 || landed != 0 && under.2 == 0 && self.level.ice[..self.level.nice].iter().any(|c| (pl.p.x - c[0]) * (pl.p.x - c[0]) + (pl.p.z - c[1]) * (pl.p.z - c[1]) < c[2] * c[2]))) as u32;
        if landed != 0 && under.1 == 1 {
            // A springy cap.
            pl.v.y = 17.4;
            landed = 0;
            pl.squash_v = 8.0;
            pl.air_time = 0.0;
            sounds[2] = snd::SPRING;
        } else if landed != 0 && was_grounded == 0 {
            pl.squash_v = max(falling * 0.55, -9.0);
            if falling < -3.0 {
                sounds[2] = snd::LAND;
            }
        }
        pl.grounded = landed;
        pl.air_time = if landed != 0 { 0.0 } else { pl.air_time + dt };
        if landed != 0 && under.1 == 0 && (pl.on_tag < CLIMB || pl.on_tag == crate::realm3::GLASS_STEP || pl.on_tag == crate::realm3::DIM_STEP) && (self.game.sp == 0 || self.level.realm != 0) {
            // Somewhere to come back to after a fall.
            // Every stone on the way counts.
            let island = self.land.ground(pl.p.x, pl.p.z, pl.p.y + 0.5).is_some_and(|g| g.1 > pl.p.y - 0.3);
            if self.game.step_t > 0.2 {
                let far = if self.level.realm >= 7 || !island { 2.6 } else { 7.0 };
                if (pl.safe - pl.p).len() > far {
                    pl.safe = pl.p;
                    // The middle of a stone, not the edge where one happened to come down.
                    for s in &self.level.solids[..self.level.ns] {
                        if s.r < 2.6 && s.tag == pl.on_tag && abs(s.p.y + s.h - pl.p.y) < 0.12 && v3(s.p.x - pl.p.x, 0.0, s.p.z - pl.p.z).flat() < s.r + 0.3 {
                            let mid = v3(s.p.x, pl.p.y, s.p.z);
                            // Not where a lamp or a post stands.
                            if (self.push_out(mid + UP * 0.05) - mid).flat() < 0.05 {
                                pl.safe = mid;
                            }
                        }
                    }
                }
            }
        }

        // Springy squash and stretch.
        pl.squash_v += (1.0 - pl.squash) * 190.0 * dt - pl.squash_v * 13.0 * dt;
        pl.squash = clamp(pl.squash + pl.squash_v * dt, 0.62, 1.32);
        pl.hurt = max(pl.hurt - dt, 0.0);
        let moved = pl.v.flat() * dt;
        if pl.grounded != 0 && pl.v.flat() > 0.6 {
            pl.stride += moved * 1.45;
            let before = ((pl.stride - moved * 1.45) / PI) as i32;
            if (pl.stride / PI) as i32 != before {
                sounds[3] = self.step_sound(pl.p);
            }
        }
        self.game.pl = pl;
        for s in sounds {
            if s != 0 {
                self.sound(s);
            }
        }
        if sounds[2] == snd::LAND || (sounds[3] != 0 && self.game.pl.dim < 0.5) {
            let n = if sounds[2] == snd::LAND { 7 } else { 1 };
            for _ in 0..n {
                let (a, s) = (self.game.rng.range(0.0, TAU), self.game.rng.range(0.4, 1.4));
                let wet = self.game.pl.wet != 0;
                self.part(spr::PUFF, pl.p + UP * 0.08, v3(sin(a) * s, 0.5, cos(a) * s), 0.45, 0.16, if wet { 0xd8f4ff } else { 0xe9e2d0 });
            }
        }
        if self.game.pl.gliding != 0 && self.game.rng.f() < dt * 22.0 {
            let side = r * self.game.rng.range(-0.8, 0.8);
            self.part(spr::GLOW, pl.p + UP * 1.6 + side, v3(0.0, -0.4, 0.0) - pl.v * 0.05, 0.6, 0.10, 0xeafff0);
        }
    }

    /// Whether the dark can reach a place.
    pub fn in_hush(&self, p: V3) -> bool {
        let g = &self.game;
        if g.hush < 0.01 {
            return false;
        }
        if p.y > g.hush_y && g.hush_n.dot(p) > g.hush_d {
            return false;
        }
        !g.ents.iter().any(|e| (e.kind == kind::LANTERN || e.kind == kind::BEACON || e.kind == kind::FIRE) && e.on != 0 && (e.p - p).len() < if e.kind == kind::BEACON { 9.0 } else { 5.6 })
    }

    pub fn hurt(&mut self, by: f32, from: V3) {
        let g = &mut self.game;
        if g.pl.hurt > 0.0 || g.down_t > 0.0 {
            return;
        }
        g.pl.light -= by * if g.assist & 1 != 0 { 0.4 } else { g.mercy() };
        g.rumble = 1.0;
        (g.slow, g.slow_t) = (0.18, 0.09);
        g.pl.hurt = 1.3;
        g.shake = max(g.shake, 0.5);
        let away = v3(g.pl.p.x - from.x, 0.0, g.pl.p.z - from.z).norm();
        g.pl.v = away * 7.0 + UP * 4.5;
        g.pl.grounded = 0;
        self.sound(snd::HURT);
    }

    /// Light runs down in the dark and comes back outside it.
    pub fn keep_light(&mut self) {
        let dt = self.game.dt;
        let p = self.game.pl.p + UP * 0.7;
        let dark = self.in_hush(p);
        let near_lamp = self.game.ents.iter().any(|e| (e.kind == kind::LANTERN || e.kind == kind::BEACON || e.kind == kind::FIRE) && e.on != 0 && (e.p - p).len() < 5.0);
        let low = if self.level.realm == 7 { -5.0 } else { self.level.sea_y + 10.0 };
        // Nobody has to sink through all of the sky: below the last foothold, with nothing underneath, one is caught.
        let p0 = self.game.pl.p;
        let deep = self.level.realm >= 1 && matches!(self.game.sp, 0 | sp::SIT | sp::DRAW | sp::BIRDS | sp::CARRY | sp::HERD) && self.game.swim != 1 && p0.y < self.game.pl.safe.y - 13.0 && self.game.whale == 0 && self.land.ground(p0.x, p0.z, p0.y + 1.0).is_none();
        let low = if deep || self.missed(dt) { p0.y + 1.0 } else { low };
        // Nobody can climb back to a balcony.
        let fell = self.game.perch.y > 1.0 && matches!(self.game.sp, 0 | sp::SIMON) && self.game.locked == 0 && p0.y < self.game.perch.y - 5.0;
        if fell && self.game.down_t <= 0.0 {
            let at = self.game.perch;
            self.game.pl.safe = at;
            return self.caught(at, 6.0);
        }
        self.carry_on();
        let g = &mut self.game;
        if g.down_t > 0.0 {
            // The light went out: a dark moment, then back at the last lamp.
            let before = g.down_t;
            g.down_t -= dt;
            if before > 0.9 && g.down_t <= 0.9 {
                g.fails += 1;
                g.outs = if (g.check - g.out_at).len() < 1.0 { g.outs + 1 } else { 1 };
                g.out_at = g.check;
                g.pl.p = g.check + UP * 0.1;
                (g.pl.v, g.pl.safe, g.path_n) = (ZERO, g.check, 0);
                g.pl.light = 100.0;
                g.pl.grounded = 1;
                g.pl.yaw = g.check_yaw;
                g.pl.gliding = 0;
                g.cam_yaw = g.check_yaw;
                g.cam_p = ZERO;
                g.fade_to = 0.0;
                g.fade_speed = 1.4;
                self.retry();
            }
            return;
        }
        if g.pl.light <= 0.0 {
            // Out already, whoever put it out.
        } else if dark && g.locked == 0 {
            g.pl.light -= 21.0 * dt * if g.assist & 1 != 0 { 0.25 } else { g.mercy() };
        } else if g.cold > 0.0 && g.locked == 0 && !near_lamp {
            g.pl.light -= g.cold * dt * if g.assist & 1 != 0 { 0.25 } else { g.mercy() };
        } else if g.pl.light < 100.0 {
            g.pl.light = min(g.pl.light + if near_lamp { 45.0 } else if g.resting != 0 { 22.0 } else { 7.0 } * dt, 100.0);
        }
        let lost = g.pl.p.y < low || (g.pl.p.y < 40.0 && g.sp == sp::HEART);
        if lost && !matches!(g.sp, sp::FALL | sp::WHALE | sp::DASH | sp::DRIFT) {
            // On the road to the lighthouse those who walked it before hold one up.
            let road = g.mongi == 3 && g.sp == 0 && self.level.realm == 0;
            if g.hush > 0.01 && !road || g.sp != 0 && !matches!(g.sp, sp::NOTES | sp::MOON | sp::COURSE | sp::THIEF | sp::SEEK | sp::BOARD) && self.level.realm == 0 {
                g.pl.light = 0.0;
            } else {
                // Caught by the cloud friend.
                let at = g.pl.safe;
                g.pl.times = if (at - g.pl.again).len() < 1.0 { g.pl.times + 1 } else { 1 };
                g.pl.again = at;
                self.caught(at, 20.0);
                return;
            }
        }
        if g.pl.light <= 0.0 {
            g.pl.light = 0.0;
            g.down_t = 1.9;
            g.fade_to = 1.0;
            g.fade_speed = 1.6;
            g.fade_white = 0;
            self.sound(snd::FAIL);
        }
    }

    /// The cloud friend catches whoever falls, and sets them down on their feet.
    pub fn caught(&mut self, at: V3, cost: f32) {
        let g = &mut self.game;
        g.pl.p = at + UP * 0.3;
        (g.pl.v, g.pl.gliding, g.pl.tired, g.pl.hold, g.pl.missed) = (ZERO, 0, 1, 0.55, 0.0);
        g.pl.light = max(g.pl.light - cost, 20.0);
        g.cam_p = ZERO;
        // The way is looked for anew from here.
        g.path_n = 0;
        self.burst(at + UP * 0.3, 14, 3.0, 0xffffff, 0.3);
        self.sound(snd::VANISH);
        self.text(ui::TOAST, if self.game.mongi == 3 { "먼저 걸어간 형제들의 빛이 받쳐 줬다" /*= The light of those who walked before held you up */ } else { "몽이가 붙잡아 줬다!" });
    }
    /// Whether one is sinking right below the next foothold, with no way up again: nobody has to wait for the end of that.
    fn missed(&mut self, dt: f32) -> bool {
        let g = &self.game;
        let (p, h) = (g.pl.p, g.hint);
        let hopeless = g.pl.grounded == 0
            && g.pl.v.y < 0.0
            && g.swim != 1
            && g.whale == 0
            && g.powers & 8 == 0
            && g.had_hint != 0
            && (matches!(g.sp, 0 | sp::NOTES | sp::MOON | sp::THIEF | sp::SEEK | sp::BOARD) || self.level.realm != 0 && !matches!(g.sp, sp::FALL | sp::WHALE | sp::DASH | sp::DRIFT | sp::COURSE | sp::FLEDGE | sp::LIFT))
            && p.y < g.pl.safe.y - 3.5
            && h.y > p.y + 3.0
            && (h - p).flat() < 18.0
            && !g.ents.iter().any(|e| e.kind == kind::DRAFT && e.on != 0 && (e.p - p).flat() < 18.0 && p.y > e.p.y - 7.0)
            && self.floor(p, 0.4).0 < p.y - 25.0;
        self.game.pl.missed = if hopeless { self.game.pl.missed + dt } else { 0.0 };
        self.game.pl.missed > 0.45
    }
    /// After the third fall at one place the friend carries one over to the next foothold.
    fn carry_on(&mut self) {
        let g = &self.game;
        if g.pl.times < 3 || g.pl.hold <= 0.0 || g.pl.hold > 0.3 || g.had_hint != 1 || (g.pl.p - g.pl.again).len() > 1.5 {
            return;
        }
        let h = g.hint;
        let d = h - g.pl.p;
        let floor = self.floor(h + UP * 0.4, 0.5);
        if d.len() < 1.5 || d.len() > 24.0 || abs(floor.0 - h.y) > 1.2 || floor.1 == 1 || floor.1 == 9 {
            return;
        }
        let at = v3(h.x, floor.0, h.z);
        (self.game.pl.times, self.game.pl.safe) = (0, at);
        self.caught(at, 0.0);
        self.text(ui::TOAST, "몽이가 다음 발판까지 데려다 줬다!" /*= Mongi carried you to the next step! */);
    }

    pub fn follow(&mut self, look_x: f32, look_y: f32) {
        let dt = self.game.dt;
        let g = &mut self.game;
        if g.shot > 0.0 {
            g.cam_at = g.kept;
        }
        g.bars = ease(g.bars, if g.locked != 0 { 1.0 } else { 0.0 }, 5.0, dt);
        g.shake = max(g.shake - dt * 0.9, 0.0);
        if g.aim != 0 && g.has_hint == 1 && g.cine == 0 {
            g.aim = 0;
            let d = g.hint - g.pl.p;
            if d.flat() > 1.0 {
                g.cam_yaw = atan2(d.x, d.z);
            }
        }
        if g.cine != 0 {
            g.cine_t += dt;
            let k = if g.cine_len <= 0.0 { 1.0 } else { smooth(0.0, 1.0, g.cine_t / g.cine_len) };
            g.cam_p = mix3(g.cine_from[0], g.cine_to[0], k);
            // Walks around the robot where the straight way would lead through its head.
            let c = g.pl.p + UP * 1.1;
            let (a, b) = (g.cine_from[0] - c, g.cine_to[0] - c);
            let way = b - a;
            let nearest = (a + way * clamp(-a.dot(way) / max(way.dot(way), 1e-4), 0.0, 1.0)).len();
            if nearest < min(1.9, min(a.len(), b.len()) * 0.9) {
                let y = atan2(a.x, a.z) + turn(atan2(a.x, a.z), atan2(b.x, b.z)) * k;
                let r = mix(a.flat(), b.flat(), k);
                g.cam_p = c + v3(sin(y) * r, mix(a.y, b.y, k), cos(y) * r);
            }
            g.cam_at = mix3(g.cine_from[1], g.cine_to[1], k);
            return;
        }
        if g.locked == 0 {
            g.cam_yaw += look_x;
            g.cam_pitch = clamp(g.cam_pitch + look_y, -0.95, 0.75);
            g.cam_idle = if abs(look_x) + abs(look_y) > 0.0001 { 0.0 } else { g.cam_idle + dt };
            // What one runs after stays in view, and what comes is looked at first.
            let watch = matches!(g.sp, sp::THIEF | sp::BOARD) || g.sp == sp::SIEGE && g.sp_x[5] == 1.0 && g.sp_x[2] >= 5.0;
            if watch && g.cam_idle > 0.35 && g.had_hint == 1 {
                let d = g.hint - g.pl.p;
                if d.flat() > 1.6 {
                    g.cam_yaw += turn(g.cam_yaw, atan2(d.x, d.z)) * (1.0 - exp_neg(2.4 * dt));
                }
            }
            // Drifts behind a robot that runs, if the player leaves the camera alone.
            // With one's fingers on a screen there is seldom one to spare for the view.
            let fingers = g.assist & 8 != 0;
            if !watch && g.cam_idle > if fingers { 0.4 } else { 1.0 } && g.pl.v.flat() > 2.0 {
                let to = turn(g.cam_yaw, atan2(g.pl.v.x, g.pl.v.z));
                if abs(to) < 2.4 {
                    g.cam_yaw += to * (1.0 - exp_neg(if fingers { 1.9 } else { 0.9 } * dt));
                }
                g.cam_pitch = ease(g.cam_pitch, if g.pl.gliding != 0 { -0.32 } else { -0.17 }, 0.7, dt);
            }
        }
        let far = if g.crew > 0 { 5.8 + match self.level.realm { 1 => 0.7, 4 => 0.3, _ => 0.0 } * g.crew as f32 } else if g.pl.gliding != 0 { 7.2 } else if g.sp == sp::CLIMB { 7.6 } else if g.sp == sp::HEART { 9.0 } else if g.sp == sp::SIEGE || g.sp == sp::DRIFT { 7.4 } else if g.resting != 0 { 6.8 } else if g.sp == sp::ERUPT { 7.0 } else { 5.6 };
        if g.resting != 0 && g.cam_idle > 1.6 {
            // Looks around by itself.
            g.cam_yaw += 0.05 * dt;
            g.cam_pitch = ease(g.cam_pitch, -0.06, 0.5, dt);
            // Whoever stands between the camera and the robot is walked around, not looked at from behind.
            let (y, at, far) = (g.cam_yaw, g.cam_at, g.cam_far);
            let mut swing = 0.0;
            let mut clear = |p: V3| {
                let (x, z) = (p.x - at.x, p.z - at.z);
                let near = -(x * sin(y) + z * cos(y));
                let side = x * cos(y) - z * sin(y);
                if near > 0.7 && near < far + 1.2 && abs(side) < 1.5 {
                    swing += if side < 0.0 { -1.0 } else { 1.0 } * (1.5 - abs(side));
                }
            };
            for e in &g.ents {
                if e.kind == kind::NPC {
                    clear(e.p);
                }
            }
            if g.ttori != 0 {
                clear(g.ttori_p);
            }
            g.cam_yaw += clamp(swing, -1.0, 1.0) * 0.9 * dt;
        }
        g.cam_far = ease(g.cam_far, far, 2.5, dt);
        let to = g.pl.p + UP * 1.35;
        let jump = (to - g.cam_at).len() > 12.0 || g.cam_p.len() < 0.001;
        g.cam_at = if jump { to } else { v3(ease(g.cam_at.x, to.x, 16.0, dt), ease(g.cam_at.y, to.y, 9.0, dt), ease(g.cam_at.z, to.z, 16.0, dt)) };
        let (y, p) = (g.cam_yaw, g.cam_pitch);
        let d = v3(sin(y) * cos(p), sin(p), cos(y) * cos(p));
        let (at, far) = (g.cam_at, g.cam_far);
        // Comes closer rather than go into the ground or a wall.
        let mut free = far;
        for k in 1..9 {
            let s = far * k as f32 / 8.0;
            let q = at - d * s;
            let ground = self.land.ground(q.x, q.z, q.y + 3.0).map_or(-1e9, |g| g.1);
            let blocked = self.level.solids[..self.level.ns].iter().any(|c| c.kind != 1 && c.kind != 4 && c.r > 0.6 && c.h > 1.5 && q.y > c.p.y && q.y < c.p.y + c.h && c.state >= 0.0 && if c.kind == 5 { abs(q.x - c.p.x) < c.r + 0.25 && abs(q.z - c.p.z) < c.r + 0.25 } else { (q.x - c.p.x) * (q.x - c.p.x) + (q.z - c.p.z) * (q.z - c.p.z) < (c.r + 0.25) * (c.r + 0.25) });
            if blocked {
                free = max(s - far / 8.0, 2.3);
                break;
            }
            if ground > q.y - 0.3 && s > 1.0 {
                free = max(s - far / 8.0, 2.3);
                break;
            }
        }
        let mut q = at - d * free;
        // Never inside a wall.
        for c in &self.level.solids[..self.level.ns] {
            let (dx, dz) = (q.x - c.p.x, q.z - c.p.z);
            let r = c.r + 0.45;
            if c.kind != 1 && c.kind != 4 && c.kind != 5 && c.r > 0.6 && c.h > 1.5 && q.y > c.p.y - 0.3 && q.y < c.p.y + c.h + 0.3 && dx * dx + dz * dz < r * r {
                let k = r / max((dx * dx + dz * dz).sqrt(), 0.05);
                (q.x, q.z) = (c.p.x + dx * k, c.p.z + dz * k);
            }
        }
        // A cap or a crown in between: comes in front of it at once, and goes back slowly when the view is free.
        let long = (q - at).len();
        let r = crate::bvh::reach(&self.woods, at, (q - at) * (1.0 / max(long, 0.01)), long);
        let g = &mut self.game;
        if g.cam_near < 0.1 || jump {
            (g.cam_near, g.cam_hid) = (long, 0.0);
        }
        // What is right behind the robot passes by, or cannot be helped.
        let hid = r < long - 0.05 && r > 1.5;
        g.cam_hid = if hid { g.cam_hid + dt } else { 0.0 };
        let to = if g.cam_hid > 0.06 || jump && hid { max(r - 0.45, 2.1) } else { long };
        // A distance and not a share of it, since the whole way gets shorter in front of a wall, too.
        let now = min(g.cam_near, long);
        g.cam_near = ease(now, to, if to < now { 16.0 } else { 2.2 }, dt);
        q = at + (q - at) * (clamp(g.cam_near, min(2.1, long), long) / max(long, 0.01));
        let low = self.land.ground(q.x, q.z, q.y + 3.0).map_or(-1e9, |g| g.1) + 0.35;
        self.game.cam_p = v3(q.x, max(q.y, low), q.z);
        self.two_shot();
    }
    /// Someone who talks with the robot is seen from the side, together with it, and the camera leans to the face of
    /// the one who speaks.
    fn two_shot(&mut self) {
        let g = &self.game;
        let on = g.talk != 0 && (g.shot_at - g.pl.p).flat() < 6.0;
        if !on && g.shot <= 0.0 {
            return;
        }
        let dt = g.dt;
        let (a, b) = (g.pl.p, g.shot_at);
        let d = b - a;
        let long = max(d.flat(), 0.6);
        let n = v3(d.x / long, 0.0, d.z / long);
        let upright = g.narrow > 0.0 && g.narrow < 1.0;
        let mid = a + d * 0.5 + UP * 0.95;
        let far = max(2.8, long * 1.05 + 1.45) * if upright { 1.25 } else { 1.0 };
        let way = |side: f32, lean: f32, up: f32| {
            let t = lean * if upright { 0.70 } else { 0.48 };
            (v3(n.z * side, 0.0, -n.x * side) * cos(t) + n * sin(t) + UP * up).norm()
        };
        if g.shot <= 0.0 {
            // From the side on which the camera is, and from low, unless something stands before one of the faces.
            let near = if (g.cam_p - mid).dot(v3(n.z, 0.0, -n.x)) < 0.0 { -1.0 } else { 1.0 };
            let mut best = (2.6, 0.0, 0.14);
            for (side, up, more) in [(near, 0.14, 0.7), (-near, 0.14, 0.35), (near, 0.46, 0.3), (-near, 0.46, 0.0)] {
                let mut score = more;
                for lean in [-1.0f32, 1.0] {
                    let q = mid + way(side, lean, up) * far;
                    for face in [a + UP * 1.05, b + UP * 0.8] {
                        // From the camera, since the one that is looked at may be a still thing itself.
                        let to = face - q;
                        let l = max(to.len(), 0.1);
                        score += if crate::bvh::reach(&self.woods, q, to * (1.0 / l), l) > l - 0.9 && self.land.ground(q.x, q.z, q.y + 3.0).map_or(true, |g| g.1 < q.y + 0.3) { 1.0 } else { 0.0 };
                    }
                }
                if score > best.0 {
                    best = (score, side, up);
                }
            }
            (self.game.shot_side, self.game.shot_up, self.game.shot_lean) = (best.1, best.2, 0.0);
            if best.1 == 0.0 {
                // Nowhere to look from: stays as it is until the next talk.
                self.game.shot_at = v3(0.0, -1e6, 1e6);
                return;
            }
        }
        let g = &mut self.game;
        g.shot = clamp(g.shot + dt * if on { 1.5 } else { -1.8 }, 0.0, 1.0);
        g.shot_lean = ease(g.shot_lean, if g.line_who == Who::Tori as u32 { 1.0 } else { -1.0 }, 2.4, dt);
        let dir = way(g.shot_side, g.shot_lean, g.shot_up);
        let q = mid + dir * far;
        let low = self.land.ground(q.x, q.z, q.y + 3.0).map_or(-1e9, |g| g.1) + 0.45;
        let g = &mut self.game;
        let k = smooth(0.0, 1.0, g.shot);
        g.kept = g.cam_at;
        g.cam_p = mix3(g.cam_p, v3(q.x, max(q.y, low), q.z), k);
        g.cam_at = mix3(g.cam_at, mid - UP * 0.22, k);
    }

    /// Poses the robot from how it moves.
    pub fn animate(&mut self) {
        let dt = self.game.dt;
        let g = &mut self.game;
        let pl = g.pl;
        let q = &mut g.pose;
        q.p = pl.p;
        q.phase = pl.stride;
        let speed = pl.v.flat();
        // One who has nothing to do turns round to the player, waves, hums and hops. So does one who speaks while it stands.
        let still = speed < 0.25 && pl.grounded != 0 && g.locked == 0 && g.cine == 0 && g.resting == 0 && g.sp == 0 && g.hush < 0.01 && pl.hurt <= 0.0 && g.down_t <= 0.0;
        g.idle_t = if still { g.idle_t + dt } else { 0.0 };
        let speaks = g.line_who == Who::Tori as u32 && g.texts[ui::LINE].len > 0 && speed < 0.25 && pl.grounded != 0 && g.sp == 0;
        let to_cam = atan2(g.cam_p.x - pl.p.x, g.cam_p.z - pl.p.z);
        let aim = if g.cine != 0 { 0 } else if g.talk != 0 { 2 } else if g.idle_t > 1.6 || speaks && g.locked == 0 { 1 } else { 0 };
        if aim != 0 {
            g.facing = 0.4;
            let to = if aim == 1 { to_cam + 0.30 } else { pl.yaw + clamp(turn(pl.yaw, to_cam), -0.72, 0.72) };
            q.yaw += turn(q.yaw, to) * (1.0 - exp_neg(6.0 * dt));
        } else if g.facing > 0.0 {
            g.facing -= dt;
            q.yaw += turn(q.yaw, pl.yaw) * (1.0 - exp_neg(16.0 * dt));
        } else {
            q.yaw = pl.yaw;
        }
        let round = if g.idle_t > 1.6 { (g.idle_t - 1.6) - ((g.idle_t - 1.6) / 13.0).floor() * 13.0 } else { 99.0 };
        let (waves, hops, hums) = (round > 0.4 && round < 2.6, round > 6.0 && round < 7.6, round > 8.6 && round < 11.6);
        // Something good has just happened: stars in the eyes, and a hop where it stands.
        if (0..g.nsounds as usize).any(|k| matches!(g.sounds[k], snd::LIGHT | snd::ITEM | snd::FOUND | snd::FANFARE | snd::SHARD | snd::PERFECT)) {
            g.joy = 1.5;
        }
        g.joy = max(g.joy - dt, 0.0);
        if g.joy > 0.7 && still {
            q.p.y += 0.30 * abs(sin((1.5 - g.joy) * PI * 2.5));
        }
        // And something bad comes: it gasps and trembles.
        let me = pl.p;
        let afraid = g.sp == sp::SLIDE || g.locked == 0 && g.ents.iter().any(|e| e.kind == kind::SHADE && e.state == 1 && (e.p - me).len() < 7.5);
        g.fright = ease(g.fright, if afraid { 1.0 } else { 0.0 }, 7.0, dt);
        q.p.x += 0.014 * g.fright * sin(g.time * 61.0);
        let waves = waves || g.joy > 0.9 && still;
        q.wave = ease(q.wave, if waves { 1.0 } else { 0.0 }, 9.0, dt);
        q.beat = g.time;
        if hops {
            q.p.y += 0.16 * abs(sin((round - 6.0) * PI * 1.875));
        }
        g.swing = ease(g.swing, if hums { 0.13 * sin((round - 8.6) * 4.2) } else { 0.0 }, 8.0, dt);
        if g.swing != 0.0 {
            q.roll = if abs(g.swing) < 0.001 && !hums { 0.0 } else { g.swing };
            if q.roll == 0.0 {
                g.swing = 0.0;
            }
        }
        q.run = ease(q.run, sat(speed / 6.0), 12.0, dt);
        q.lean = ease(q.lean, if pl.gliding != 0 { 0.62 } else { q.run * 0.20 + if pl.grounded == 0 { clamp(-pl.v.y * 0.018, -0.2, 0.25) } else { 0.0 } }, 8.0, dt);
        q.squash = pl.squash;
        q.air = ease(q.air, if pl.grounded != 0 { 0.0 } else { 1.0 }, 14.0, dt);
        q.glide = ease(q.glide, pl.gliding as i32 as f32, 9.0, dt);
        q.spin += dt * mix(0.6, 26.0, q.glide);
        q.sit = ease(q.sit, if g.resting != 0 || g.sp == sp::DRIFT || g.sp == sp::PARASOL && self.level.realm == 10 { 1.0 } else { 0.0 }, 6.0, dt);
        q.light = mix(1.0, 0.25, pl.dim) * mix(0.35, 1.0, pl.light * 0.01) * if fract(g.time * 7.0) < 0.2 && pl.light < 35.0 { 0.4 } else { 1.0 };
        q.has_leaf = g.powers & 1;
        q.reach = ease(q.reach, if g.cooldown > 0.0 { 1.0 } else { 0.0 }, 9.0, dt);
        // Faces: what the story says, or what the moment does.
        let blink = fract(g.time * 0.27) < 0.035 || fract(g.time * 0.27 + 0.4) < 0.02;
        q.look = if g.line_look != 0 && (g.line_who == Who::Tori as u32 || g.locked != 0) { g.line_look } else if pl.hurt > 0.3 || g.down_t > 0.0 { look::HURT } else if g.resting != 0 { if g.rest_t > 9.0 { look::SLEEP } else { look::HAPPY } } else if g.fright > 0.5 { look::GASP } else if g.joy > 0.0 { if g.joy > 0.6 { look::STAR } else { look::HAPPY } } else if g.hush > 0.01 || g.sp == sp::SIEGE { look::FIRM } else if pl.gliding != 0 { look::STAR } else if waves || hops || hums { look::HAPPY } else { look::CALM };
        q.open = ease(q.open, if blink { 0.0 } else if q.look == look::GASP { 1.12 } else { 1.0 }, 40.0, dt);
        q.gaze_x = ease(q.gaze_x, 0.6 * sin(g.time * 0.43) * sat(1.0 - q.run), 4.0, dt);
        q.gaze_y = 0.25 * sin(g.time * 0.61);
        let talking = g.line_who == Who::Tori as u32 && g.texts[ui::LINE].len > 0;
        q.nod = ease(q.nod, if talking { 0.07 * sin(g.time * 9.0) } else { 0.0 }, 10.0, dt);
        // The scarf trails.
        let back = v3(-sin(q.yaw), 0.0, -cos(q.yaw));
        q.scarf[0] = q.p + UP * (0.65 * q.squash) + back * 0.24;
        let wind = v3(0.25, 0.0, 0.12) * (1.0 + 0.6 * sin(g.time * 2.3));
        for k in 1..6 {
            let rest = q.scarf[k - 1];
            let mut d = q.scarf[k] - rest;
            if d.len() > 3.0 || d.len() < 0.001 {
                d = back;
            }
            let flap = v3(sin(g.time * 6.0 + k as f32), 0.4 * sin(g.time * 7.3 + k as f32 * 0.8), cos(g.time * 5.1 + k as f32)) * (0.05 + 0.02 * speed);
            d = d + (UP * (-0.9 + 0.09 * speed) + wind + flap - pl.v * 0.10 + back * 0.35) * (dt * 3.4);
            q.scarf[k] = rest + d.norm() * 0.17;
        }
    }

    pub fn weather(&mut self) {
        let dt = self.game.dt;
        let g = &mut self.game;
        g.mood_t += dt;
        let k = if g.mood_len <= 0.0 { 1.0 } else { smooth(0.0, 1.0, g.mood_t / g.mood_len) };
        g.mood_now = g.mood_a.mix(&g.mood_b, k);
        if g.chapter == 21 {
            // In the garden of light the hours go by.
            const HOURS: [u32; 6] = [4, 7, 0, 1, 2, 3];
            let k = (g.time / 24.0) as i32 as usize;
            if g.mood_t > 23.0 {
                g.mood_a = g.mood_now;
                g.mood_b = mood(HOURS[(k + 1) % 6]);
                (g.mood_t, g.mood_len) = (0.0, 7.0);
            }
        }
        let ground = g.hush_y_to;
        let step = g.hush_y_speed * dt;
        g.hush_y = if abs(ground - g.hush_y) < step { ground } else if ground > g.hush_y { g.hush_y + step } else { g.hush_y - step };
        g.hush_d += g.hush_d_speed * dt;
        g.hush = if g.hush < g.hush_to { min(g.hush + dt * 0.08, g.hush_to) } else { max(g.hush - dt * g.hush_fall, g.hush_to) };
        if g.hush <= 0.0 && g.hush_to <= 0.0 {
            g.hush_y = -60.0;
            g.hush_y_to = -60.0;
            g.hush_d = -9999.0;
            g.hush_d_speed = 0.0;
        }
        for w in &mut g.waves[..g.nwaves] {
            // `r` holds the goal in its sign: a growing wave is kept in `sp_x`-free form below.
            let _ = w;
        }
        for i in 0..g.nwaves {
            let to = g.waves[i].p.y;
            if g.waves[i].r < to {
                g.waves[i].r = min(g.waves[i].r + g.wave_speed * dt, to);
            }
        }
        if g.fade != g.fade_to {
            let s = g.fade_speed * dt;
            g.fade = if abs(g.fade_to - g.fade) < s { g.fade_to } else if g.fade_to > g.fade { g.fade + s } else { g.fade - s };
        }
        for p in &mut g.parts {
            if p.life > 0.0 {
                p.life -= dt;
                p.p = p.p + p.v * dt;
                if World::fly(p, dt, g.time) {
                    continue;
                }
                p.v = p.v * (1.0 - min(1.8 * dt, 0.9));
                p.spin += dt * 2.0;
                if p.kind == spr::SPARK {
                    p.v.y -= 2.4 * dt;
                }
            }
        }
    }

    // ---------------------------------------------------------------- finding the way

    /// Whether one can get from `a` to `b` directly. The last chain only goes down.
    fn joined(&self, a: usize, b: usize) -> bool {
        let l = &self.level;
        let near = l.nodes[a][3] == l.nodes[b][3] && (b == a + 1 || (a == b + 1 && l.nodes[a][3] != 7.0));
        near || (self.node(a) - self.node(b)).len() < 0.6 || l.realm != 0 && l.node_isle[a] != 255 && l.node_isle[a] == l.node_isle[b]
    }
    pub fn node(&self, i: usize) -> V3 {
        let n = self.level.nodes[i];
        v3(n[0], n[1], n[2])
    }
    /// The way between two places on different islands, as a list of nodes.
    fn plan(&mut self, from: V3, to: V3) {
        let mut cost = [1e9f32; MAX_NODES];
        let mut next = [255u8; MAX_NODES];
        let mut done = [false; MAX_NODES];
        let count = self.level.nn;
        let home = self.land.ground(to.x, to.z, to.y + 3.0).map_or(255, |g| g.0 as u8);
        for i in 0..count {
            let d = self.node(i) - to;
            let l = d.len() + 3.0 * abs(d.y) + if self.level.realm != 0 && home != 255 && self.level.node_isle[i] != home { 60.0 } else { 0.0 };
            let near = if self.level.realm == 0 { 45.0 } else { 100.0 };
            if l < near {
                cost[i] = l * 1.6;
            }
        }
        for _ in 0..count {
            let mut at = count;
            for i in 0..count {
                if !done[i] && cost[i] < 1e8 && (at == count || cost[i] < cost[at]) {
                    at = i;
                }
            }
            if at == count {
                break;
            }
            done[at] = true;
            for i in 0..count {
                if !done[i] && self.joined(i, at) {
                    let c = cost[at] + (self.node(i) - self.node(at)).len();
                    if c < cost[i] {
                        cost[i] = c;
                        next[i] = at as u8;
                    }
                }
            }
        }
        let start = self.land.ground(from.x, from.z, from.y + 1.5).map_or(255, |g| g.0 as u8);
        let mut first = count;
        let mut best = 1e9;
        for i in 0..count {
            let d = self.node(i) - from;
            let here = self.level.realm != 0 && start != 255 && self.level.node_isle[i] == start;
            // A stop that no jump reaches from here cannot be the first one, if there is any other.
            let reach = if self.level.realm == 0 { 40.0 } else { 14.0 };
            let q = self.node(i);
            let far = (d.y > 2.6 || d.flat() > reach) && !here && (start == 255 || self.land.ground(q.x, q.z, q.y + 1.5).map_or(true, |g| g.0 as u8 != start));
            let c = cost[i] + (d.len() + 2.0 * abs(d.y)) * if here { 1.0 } else { 1.6 } + if self.level.realm >= 7 && start != 255 && !here || far { 300.0 } else { 0.0 };
            if cost[i] < 1e8 && c < best {
                best = c;
                first = i;
            }
        }
        let g = &mut self.game;
        g.path_n = 0;
        g.path_i = 0;
        g.path_for = to;
        let mut at = first;
        while at < count && g.path_n < 40 {
            g.path[g.path_n] = at as u8;
            g.path_n += 1;
            at = if next[at] == 255 { count } else { next[at] as usize };
        }
    }
    /// Points the hint at a place, or at the next stop on the way there.
    pub fn guide(&mut self, to: V3) {
        self.game.has_hint = 1;
        let p = self.game.pl.p;
        if self.level.realm == 7 {
            if let Some((h, sure)) = self.glass_way(to) {
                self.game.hint = h;
                self.game.has_hint = if sure || self.game.step_t > 22.0 { 1 } else { 2 };
                return;
            }
        }
        let here = self.land.ground(p.x, p.z, p.y + 1.5).map(|g| g.0);
        let there = self.land.ground(to.x, to.z, to.y + 3.0).map(|g| g.0);
        if here.is_some() && here == there || (to - p).len() < 6.0 {
            self.game.path_n = 0;
            self.game.hint = to;
            // On a roof that only the wind reaches? Then by way of the rising air, until gliding is enough.
            if self.game.swim != 1 && to.y > self.on_ground(to.x, to.z).y + 5.0 {
                let mut best = 90.0;
                for e in &self.game.ents {
                    let d = v3(e.p.x - to.x, 0.0, e.p.z - to.z).flat();
                    let rising = (e.p - p).flat() < e.a + 1.5 && p.y < to.y + 0.22 * d + 1.0;
                    if e.kind == kind::DRAFT && e.on != 0 && d < best && e.b > to.y + 0.22 * d + 1.0 && (rising || to.y > p.y + 3.0) {
                        best = d;
                        self.game.hint = v3(e.p.x, to.y + 0.22 * d + 1.5, e.p.z);
                    }
                }
                if best < 90.0 {
                    return;
                }
            }
            // Up high? Then by way of a springy cap.
            let v = self.game.pl.v.y;
            let apex = p.y + if v > 0.0 { v * v / (2.0 * GRAVITY) } else { 0.0 };
            if to.y > apex + 2.4 && to.y > p.y + 1.0 && self.game.pl.gliding == 0 {
                let mut best = 99.0;
                let mut cap = None;
                for s in &self.level.solids[..self.level.ns] {
                    let d = (s.p - to).flat();
                    if s.kind != 1 || d > 22.0 {
                        continue;
                    }
                    // Rather one that can be hopped onto from the ground beside it.
                    let top = s.p.y + s.h;
                    let hop = (0..6).any(|k| {
                        let a = k as f32 * 1.047;
                        self.land.ground(s.p.x + sin(a) * (s.r + 0.6), s.p.z + cos(a) * (s.r + 0.6), top).is_some_and(|g| top - g.1 < 2.0)
                    });
                    let d = if hop { d } else { d + 40.0 };
                    if d < best {
                        best = d;
                        cap = Some((s.p, s.r, s.h));
                    }
                }
                if let Some((c, r, h)) = cap {
                    self.game.hint = c + UP * h;
                    // Whoever stands under the cap has to step out first, to where the ground is highest.
                    if self.game.pl.grounded != 0 && p.y < c.y + h - 1.0 && v3(p.x - c.x, 0.0, p.z - c.z).flat() < r + 0.3 {
                        let mut high = -1e9;
                        for k in 0..12 {
                            let a = k as f32 * 0.5236;
                            let q = v3(c.x + sin(a) * (r + 1.6), 0.0, c.z + cos(a) * (r + 1.6));
                            if let Some((_, y)) = self.land.ground(q.x, q.z, c.y + h) {
                                let y0 = y - 0.12 * (q - v3(p.x, 0.0, p.z)).flat();
                                if y0 > high {
                                    high = y0;
                                    self.game.hint = v3(q.x, y, q.z);
                                }
                            }
                        }
                    }
                }
            }
            return;
        }
        if (self.game.path_for - to).len() > 3.0 || self.game.path_n == 0 {
            self.plan(p, to);
        }
        while self.game.path_i < self.game.path_n {
            let i = self.game.path_i;
            let n = self.node(self.game.path[i] as usize);
            let m = if i + 1 < self.game.path_n { self.node(self.game.path[i + 1] as usize) } else { n };
            let g = &mut self.game;
            let d = n - p;
            if d.flat() < 2.0 && d.y < 1.1 && d.y > -7.0 && (g.pl.grounded != 0 || g.swim == 1 || g.ents.iter().any(|e| e.kind == kind::DRAFT && (e.p - n).flat() < 1.5)) {
                g.path_i += 1;
                continue;
            }
            // Past it already?
            if g.path_i + 1 < g.path_n {
                if (m - p).len() < (m - n).len() * 0.8 && p.y > m.y - 1.2 && g.sp != sp::FLIP {
                    g.path_i += 1;
                    continue;
                }
            }
            g.hint = n;
            if d.len() > if self.level.realm == 0 { 40.0 } else { 130.0 } && g.pl.grounded != 0 {
                g.path_n = 0;
            }
            return;
        }
        self.game.hint = to;
    }
}

pub fn blank() -> Ent {
    NO_ENT
}
