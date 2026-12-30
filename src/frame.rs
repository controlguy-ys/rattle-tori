//! What the game hands to the renderer for one picture. It is plain numbers, so a page can copy it
//! into the memory of each worker.

use crate::math::*;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Inst {
    pub m: M34,
    pub mesh: u32,
    /// A color that the surface is mixed with, by the share in the top byte.
    pub tint: u32,
    pub glow: f32,
    /// Surfaces with different keys get an ink line between them.
    pub key: u32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Lamp {
    pub p: V3,
    pub r: f32,
    pub c: V3,
    /// How well it clears the Hush.
    pub clears: f32,
}

pub mod spr {
    pub const GLOW: u32 = 0;
    pub const SPARK: u32 = 1;
    pub const PETAL: u32 = 2;
    pub const PUFF: u32 = 3;
    pub const RING: u32 = 4;
    pub const WISP: u32 = 5;
    pub const EYES: u32 = 6;
    pub const BEAM: u32 = 7;
    pub const NOTE: u32 = 8;
    pub const DISC: u32 = 9;
    pub const HEART: u32 = 10;
    pub const FLAME: u32 = 11;
    pub const STAR: u32 = 12;
    pub const SMOKE: u32 = 13;
    /// A stretch of a ribbon, whose ends meet those of the next.
    pub const RIBBON: u32 = 14;
    pub const HOOP: u32 = 15;
    // From here on they lie flat on the ground.
    pub const SHOCK: u32 = 16;
    pub const RUNE: u32 = 17;
    pub const DUST: u32 = 18;
    // From here on only particles have them, which are drawn as something of the above.
    pub const STREAK: u32 = 32;
    pub const EMBER: u32 = 33;
    pub const DROP: u32 = 34;
    pub const FIRE: u32 = 35;
    pub const HALO: u32 = 36;
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Sprite {
    pub p: V3,
    pub size: f32,
    /// The other end of a beam.
    pub q: V3,
    pub kind: u32,
    /// Red, green, blue and strength.
    pub c: u32,
    pub spin: f32,
    pub size2: f32,
    pub pad: f32,
}

/// The colors of a time and place.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Mood {
    pub top: V3,
    pub mid: V3,
    pub low: V3,
    pub cloud_lit: V3,
    pub cloud_shade: V3,
    pub sun: V3,
    pub shade: V3,
    pub sky_light: V3,
    pub glow: V3,
    pub sea: V3,
    pub stars: f32,
    pub haze: f32,
    pub sat: f32,
    pub aurora: f32,
    pub lamp: f32,
    pub sun_disc: f32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Ball {
    pub p: V3,
    pub r: f32,
}

pub const MAX_INST: usize = 640;
pub const MAX_SPRITES: usize = 2600;
pub const MAX_SHOCKS: usize = 4;
pub const MAX_LAMPS: usize = 16;
pub const MAX_BALLS: usize = 24;
pub const MAX_WAVES: usize = 6;
pub const MAX_FLAGS: usize = 1024;

#[repr(C)]
pub struct Frame {
    pub cam: V3,
    pub right: V3,
    pub up: V3,
    pub fwd: V3,
    /// The distance to a screen one unit high.
    pub focal: f32,
    pub time: f32,
    pub wind: f32,
    pub mood: Mood,
    /// The Hush lies below this height, and behind this plane.
    pub hush_y: f32,
    pub hush_n: V3,
    pub hush_d: f32,
    pub hush: f32,
    /// Balls in which color has come back, or beyond whose radius it has not.
    pub waves: [Ball; MAX_WAVES],
    pub nwaves: u32,
    /// How bright the front of each wave is.
    pub rims: [f32; MAX_WAVES],
    pub balls: [Ball; MAX_BALLS],
    pub nballs: u32,
    /// How much color is left where no wave has been.
    pub drain: f32,
    /// How low the sea lies, and the colors of the Hush: its body and its veins.
    pub sea_y: f32,
    pub dark: V3,
    pub vein: V3,
    /// What lies on stones: moss, snow or sand. And the edge of shades.
    pub moss: V3,
    pub edge: V3,
    pub fade: V3,
    pub fade_by: f32,
    pub vignette: f32,
    pub grass: f32,
    pub focus: V3,
    pub lamps: [Lamp; MAX_LAMPS],
    pub nlamps: u32,
    pub insts: [Inst; MAX_INST],
    pub ninsts: u32,
    pub sprites: [Sprite; MAX_SPRITES],
    pub nsprites: u32,
    pub flags: [u8; MAX_FLAGS],
    /// Rings on the water: x, z, age and strength.
    pub drops: [[f32; 4]; 10],
    pub ndrops: u32,
    /// How much hot air trembles.
    pub heat: f32,
    /// How soft everything gets that is nearer or farther than this.
    pub blur: f32,
    pub blur_at: f32,
    /// Waves that bend the picture: where on the screen, in its heights from the middle, how wide, and how much.
    pub shocks: [[f32; 4]; MAX_SHOCKS],
    pub nshocks: u32,
    /// How much the edges of the picture rush past, and away from where.
    pub rush: f32,
    pub rush_x: f32,
    pub rush_y: f32,
    /// How far its colors come apart.
    pub split: f32,
    /// How much brighter it is than usual, and how long the streaks of its lights are.
    pub expose: f32,
    pub flare: f32,
}

impl Frame {
    pub fn clear(&mut self) {
        self.ninsts = 0;
        self.nsprites = 0;
        self.nlamps = 0;
        self.nballs = 0;
        self.nwaves = 0;
    }
    pub fn add(&mut self, mesh: usize, m: M34, key: u32) -> usize {
        let i = self.ninsts as usize;
        if i >= MAX_INST {
            return MAX_INST - 1;
        }
        self.insts[i] = Inst { m, mesh: mesh as u32, tint: 0, glow: 0.0, key };
        self.ninsts = i as u32 + 1;
        i
    }
    pub fn sprite(&mut self, kind: u32, p: V3, size: f32, c: u32, strength: f32) -> usize {
        let i = self.nsprites as usize;
        if i >= MAX_SPRITES {
            return MAX_SPRITES - 1;
        }
        let a = (sat(strength) * 255.0) as u32;
        self.sprites[i] = Sprite { p, size, q: ZERO, kind, c: hex(c) | a << 24, spin: 0.0, size2: 0.0, pad: 0.0 };
        self.nsprites = i as u32 + 1;
        i
    }
    pub fn beam(&mut self, p: V3, q: V3, a: f32, b: f32, c: u32, strength: f32) {
        let i = self.sprite(spr::BEAM, p, a, c, strength);
        self.sprites[i].q = q;
        self.sprites[i].size2 = b;
    }
    pub fn ribbon(&mut self, p: V3, q: V3, a: f32, b: f32, c: u32, strength: f32) {
        let i = self.sprite(spr::RIBBON, p, a, c, strength);
        self.sprites[i].q = q;
        self.sprites[i].size2 = b;
    }
    pub fn turned(&mut self, kind: u32, p: V3, size: f32, c: u32, strength: f32, spin: f32) {
        let i = self.sprite(kind, p, size, c, strength);
        self.sprites[i].spin = spin;
    }
    pub fn lamp(&mut self, p: V3, r: f32, c: V3, clears: f32) {
        let i = self.nlamps as usize;
        if i < MAX_LAMPS {
            self.lamps[i] = Lamp { p, r, c, clears };
            self.nlamps = i as u32 + 1;
        }
    }
    pub fn ball(&mut self, p: V3, r: f32) {
        let i = self.nballs as usize;
        if i < MAX_BALLS {
            self.balls[i] = Ball { p, r };
            self.nballs = i as u32 + 1;
        }
    }
    pub fn wave(&mut self, p: V3, r: f32, rim: f32) {
        let i = self.nwaves as usize;
        if i < MAX_WAVES {
            self.rims[i] = rim;
            self.waves[i] = Ball { p, r };
            self.nwaves = i as u32 + 1;
        }
    }
}

impl Mood {
    pub fn mix(&self, o: &Mood, t: f32) -> Mood {
        Mood {
            top: mix3(self.top, o.top, t),
            mid: mix3(self.mid, o.mid, t),
            low: mix3(self.low, o.low, t),
            cloud_lit: mix3(self.cloud_lit, o.cloud_lit, t),
            cloud_shade: mix3(self.cloud_shade, o.cloud_shade, t),
            sun: mix3(self.sun, o.sun, t),
            shade: mix3(self.shade, o.shade, t),
            sky_light: mix3(self.sky_light, o.sky_light, t),
            glow: mix3(self.glow, o.glow, t),
            sea: mix3(self.sea, o.sea, t),
            stars: mix(self.stars, o.stars, t),
            haze: mix(self.haze, o.haze, t),
            sat: mix(self.sat, o.sat, t),
            aurora: mix(self.aurora, o.aurora, t),
            lamp: mix(self.lamp, o.lamp, t),
            sun_disc: mix(self.sun_disc, o.sun_disc, t),
        }
    }
}

pub fn mood(id: u32) -> Mood {
    let c = color;
    match id {
        // Noon over the meadow.
        0 => Mood { top: c(0x1f6fd0), mid: c(0x4fa8ec), low: c(0xc4ecf6), cloud_lit: c(0xfffdf6), cloud_shade: c(0x86aee0), sun: v3(1.08, 1.04, 0.93), shade: v3(0.50, 0.60, 0.84), sky_light: v3(0.05, 0.08, 0.12), glow: c(0xfff2cf), sea: c(0xeaf6ff), stars: 0.0, haze: 0.0021, sat: 1.0, aurora: 0.0, lamp: 0.08, sun_disc: 1.0 },
        // Late afternoon in the village.
        1 => Mood { top: c(0x3a6fc4), mid: c(0x8fb4e2), low: c(0xffe2b0), cloud_lit: c(0xfff0d2), cloud_shade: c(0xb79fce), sun: v3(1.13, 1.0, 0.80), shade: v3(0.58, 0.55, 0.80), sky_light: v3(0.09, 0.07, 0.10), glow: c(0xffdf9a), sea: c(0xffeede), stars: 0.0, haze: 0.0025, sat: 1.0, aurora: 0.0, lamp: 0.22, sun_disc: 1.0 },
        // Sunset.
        2 => Mood { top: c(0x43408f), mid: c(0xd9718f), low: c(0xffc06a), cloud_lit: c(0xffd19a), cloud_shade: c(0x8c5a9c), sun: v3(1.16, 0.84, 0.62), shade: v3(0.52, 0.42, 0.68), sky_light: v3(0.12, 0.05, 0.09), glow: c(0xffb45c), sea: c(0xffc9b0), stars: 0.12, haze: 0.0030, sat: 1.05, aurora: 0.0, lamp: 0.34, sun_disc: 1.0 },
        // A clear night.
        3 => Mood { top: c(0x0a1038), mid: c(0x1b2c6a), low: c(0x4a6cae), cloud_lit: c(0x8ea6dc), cloud_shade: c(0x26356f), sun: v3(0.50, 0.60, 0.95), shade: v3(0.21, 0.26, 0.52), sky_light: v3(0.02, 0.03, 0.08), glow: c(0x9fc4ff), sea: c(0x5f78bb), stars: 1.0, haze: 0.0026, sat: 0.96, aurora: 0.25, lamp: 1.3, sun_disc: 0.0 },
        // The crystal ruins, where the sky has its own light.
        4 => Mood { top: c(0x0c0c34), mid: c(0x2b2468), low: c(0x3f7fa8), cloud_lit: c(0x86c6d8), cloud_shade: c(0x2e2c70), sun: v3(0.50, 0.66, 0.98), shade: v3(0.24, 0.24, 0.55), sky_light: v3(0.03, 0.05, 0.10), glow: c(0x8ff2e4), sea: c(0x5486b0), stars: 1.0, haze: 0.0032, sat: 1.05, aurora: 1.0, lamp: 1.35, sun_disc: 0.0 },
        // The Hush rises.
        5 => Mood { top: c(0x0b0a1c), mid: c(0x2a2140), low: c(0x6d4a66), cloud_lit: c(0x8b6a86), cloud_shade: c(0x231b38), sun: v3(0.56, 0.48, 0.64), shade: v3(0.25, 0.22, 0.40), sky_light: v3(0.03, 0.01, 0.05), glow: c(0xc06a80), sea: c(0x2a2138), stars: 0.1, haze: 0.0060, sat: 0.62, aurora: 0.0, lamp: 1.5, sun_disc: 0.0 },
        // The windy heights.
        6 => Mood { top: c(0x1580c8), mid: c(0x54c4e6), low: c(0xe2fbee), cloud_lit: c(0xffffff), cloud_shade: c(0x7cc0dc), sun: v3(1.10, 1.07, 0.94), shade: v3(0.44, 0.63, 0.80), sky_light: v3(0.05, 0.10, 0.11), glow: c(0xfffbe0), sea: c(0xeafffb), stars: 0.0, haze: 0.0019, sat: 1.05, aurora: 0.0, lamp: 0.08, sun_disc: 1.0 },
        // Dawn after everything.
        7 => Mood { top: c(0x3b62b8), mid: c(0xf0a8b8), low: c(0xffe9bd), cloud_lit: c(0xfff6e4), cloud_shade: c(0xd58fae), sun: v3(1.18, 1.0, 0.82), shade: v3(0.62, 0.54, 0.80), sky_light: v3(0.12, 0.08, 0.08), glow: c(0xffe09a), sea: c(0xffe6dc), stars: 0.15, haze: 0.0022, sat: 1.05, aurora: 0.0, lamp: 0.12, sun_disc: 1.0 },
        // Drained of color.
        8 => Mood { top: c(0x5d7089), mid: c(0x93a2b2), low: c(0xd2d6d6), cloud_lit: c(0xe9e9e4), cloud_shade: c(0x8b93a6), sun: v3(0.92, 0.92, 0.90), shade: v3(0.52, 0.56, 0.68), sky_light: v3(0.04, 0.05, 0.07), glow: c(0xe8e4d8), sea: c(0xd8dce0), stars: 0.0, haze: 0.0034, sat: 0.22, aurora: 0.0, lamp: 0.6, sun_disc: 0.3 },
        // Snow at noon.
        10 => Mood { top: c(0x5f8fc8), mid: c(0xa8cbe8), low: c(0xe6f0f8), cloud_lit: c(0xffffff), cloud_shade: c(0x93acd4), sun: v3(0.98, 0.98, 1.0), shade: v3(0.56, 0.66, 0.90), sky_light: v3(0.04, 0.06, 0.10), glow: c(0xfff6e0), sea: c(0xf4f9ff), stars: 0.0, haze: 0.0042, sat: 0.95, aurora: 0.0, lamp: 0.35, sun_disc: 0.7 },
        // Snow under the aurora.
        11 => Mood { top: c(0x081238), mid: c(0x16386a), low: c(0x5a86b0), cloud_lit: c(0x9fb8e0), cloud_shade: c(0x25386c), sun: v3(0.52, 0.64, 0.96), shade: v3(0.27, 0.35, 0.62), sky_light: v3(0.02, 0.05, 0.09), glow: c(0x9fffe0), sea: c(0x7f9cc8), stars: 1.0, haze: 0.0032, sat: 1.0, aurora: 1.5, lamp: 1.3, sun_disc: 0.0 },
        // A blizzard.
        12 => Mood { top: c(0x3a4a66), mid: c(0x71829c), low: c(0xa9b6c6), cloud_lit: c(0xb4c0d0), cloud_shade: c(0x5a6880), sun: v3(0.58, 0.64, 0.78), shade: v3(0.38, 0.44, 0.62), sky_light: v3(0.03, 0.04, 0.07), glow: c(0xd0e0f0), sea: c(0xa0b0c8), stars: 0.0, haze: 0.0260, sat: 0.8, aurora: 0.0, lamp: 1.3, sun_disc: 0.0 },
        // The desert by day.
        13 => Mood { top: c(0x2f86c8), mid: c(0x8fcbe0), low: c(0xffe6b8), cloud_lit: c(0xf8dcae), cloud_shade: c(0xc98f6e), sun: v3(1.16, 1.03, 0.82), shade: v3(0.64, 0.50, 0.62), sky_light: v3(0.08, 0.05, 0.05), glow: c(0xfff0c0), sea: c(0xf0c888), stars: 0.0, haze: 0.0026, sat: 1.0, aurora: 0.0, lamp: 0.08, sun_disc: 1.0 },
        // The desert after dark.
        14 => Mood { top: c(0x14103c), mid: c(0x4c3270), low: c(0xd88a6a), cloud_lit: c(0xb0787c), cloud_shade: c(0x43305e), sun: v3(0.66, 0.54, 0.74), shade: v3(0.32, 0.27, 0.52), sky_light: v3(0.05, 0.02, 0.06), glow: c(0xffc890), sea: c(0x9a7086), stars: 1.0, haze: 0.0030, sat: 1.0, aurora: 0.0, lamp: 1.15, sun_disc: 0.0 },
        // A sandstorm.
        15 => Mood { top: c(0x7a5030), mid: c(0xa87444), low: c(0xc89058), cloud_lit: c(0xd8a870), cloud_shade: c(0x8a5a38), sun: v3(0.84, 0.66, 0.46), shade: v3(0.52, 0.39, 0.34), sky_light: v3(0.05, 0.03, 0.01), glow: c(0xffd090), sea: c(0xc08a58), stars: 0.0, haze: 0.0300, sat: 0.9, aurora: 0.0, lamp: 1.0, sun_disc: 0.0 },
        // The haunted wood.
        16 => Mood { top: c(0x120a2c), mid: c(0x2c1f56), low: c(0x5f7a4c), cloud_lit: c(0x7a6aa6), cloud_shade: c(0x1c1636), sun: v3(0.50, 0.57, 0.60), shade: v3(0.23, 0.24, 0.42), sky_light: v3(0.02, 0.04, 0.03), glow: c(0xc8ff9a), sea: c(0x4a6a50), stars: 0.5, haze: 0.0085, sat: 1.0, aurora: 0.0, lamp: 1.4, sun_disc: 0.0 },
        // Its feast.
        17 => Mood { top: c(0x1c0f3c), mid: c(0x5a2a5e), low: c(0xe07a48), cloud_lit: c(0xc07a86), cloud_shade: c(0x2c1840), sun: v3(0.72, 0.56, 0.58), shade: v3(0.34, 0.25, 0.44), sky_light: v3(0.06, 0.03, 0.05), glow: c(0xffb060), sea: c(0x7a4a5a), stars: 0.7, haze: 0.0050, sat: 1.08, aurora: 0.0, lamp: 1.2, sun_disc: 0.0 },
        // Under the clouds, as in deep water.
        18 => Mood { top: c(0x0a4a68), mid: c(0x07304a), low: c(0x0a4456), cloud_lit: c(0x2a8a90), cloud_shade: c(0x052236), sun: v3(0.46, 0.80, 0.88), shade: v3(0.17, 0.36, 0.50), sky_light: v3(0.01, 0.05, 0.08), glow: c(0x7affe8), sea: c(0x0a3a4c), stars: 0.0, haze: 0.0105, sat: 1.05, aurora: 0.7, lamp: 1.5, sun_disc: 0.0 },
        // The city at night, in the rain.
        19 => Mood { top: c(0x0a0f24), mid: c(0x1a2444), low: c(0x40406c), cloud_lit: c(0xffcf78), cloud_shade: c(0x141a34), sun: v3(0.46, 0.52, 0.74), shade: v3(0.25, 0.28, 0.47), sky_light: v3(0.03, 0.03, 0.07), glow: c(0xff9ad0), sea: c(0x2c3258), stars: 0.0, haze: 0.0075, sat: 1.05, aurora: 0.0, lamp: 1.5, sun_disc: 0.0 },
        // Thunder over it.
        20 => Mood { top: c(0x070812), mid: c(0x151a2c), low: c(0x3a3550), cloud_lit: c(0x8a7058), cloud_shade: c(0x0e1020), sun: v3(0.40, 0.44, 0.62), shade: v3(0.21, 0.22, 0.38), sky_light: v3(0.02, 0.02, 0.05), glow: c(0xc0a0ff), sea: c(0x1c1c34), stars: 0.0, haze: 0.0105, sat: 0.85, aurora: 0.0, lamp: 1.5, sun_disc: 0.0 },
        // Morning after the rain.
        21 => Mood { top: c(0x5a8fd0), mid: c(0xe8b4b0), low: c(0xffe6b0), cloud_lit: c(0xffe6c0), cloud_shade: c(0x7a84b0), sun: v3(1.12, 1.0, 0.86), shade: v3(0.60, 0.56, 0.80), sky_light: v3(0.09, 0.07, 0.09), glow: c(0xfff0b8), sea: c(0xe8c8c8), stars: 0.0, haze: 0.0040, sat: 1.05, aurora: 0.0, lamp: 0.2, sun_disc: 1.0 },
        // The third part: a night without sleep, the evening that stays, mist over the lake.
        22 => Mood { top: c(0x181244), mid: c(0x3a3486), low: c(0x8a7ab8), cloud_lit: c(0xb8a8e0), cloud_shade: c(0x342c70), sun: v3(0.58, 0.58, 0.90), shade: v3(0.28, 0.27, 0.54), sky_light: v3(0.03, 0.03, 0.09), glow: c(0xffe0a8), sea: c(0x7a70b8), stars: 0.45, haze: 0.0024, sat: 1.0, aurora: 0.0, lamp: 1.25, sun_disc: 0.0 },
        23 => Mood { top: c(0x3458b8), mid: c(0xc890c0), low: c(0xffc490), cloud_lit: c(0xffe0c8), cloud_shade: c(0x8f6cb4), sun: v3(1.20, 0.88, 0.64), shade: v3(0.60, 0.46, 0.68), sky_light: v3(0.13, 0.06, 0.09), glow: c(0xffbe66), sea: c(0xf0b0a0), stars: 0.12, haze: 0.0022, sat: 1.08, aurora: 0.0, lamp: 0.5, sun_disc: 1.0 },
        24 => Mood { top: c(0x2c2c5c), mid: c(0x6a6494), low: c(0xa89ab8), cloud_lit: c(0xa8a0c8), cloud_shade: c(0x4a4476), sun: v3(0.62, 0.60, 0.80), shade: v3(0.34, 0.32, 0.52), sky_light: v3(0.03, 0.03, 0.06), glow: c(0xc8b8f0), sea: c(0x8a84a8), stars: 0.05, haze: 0.0170, sat: 0.72, aurora: 0.0, lamp: 1.4, sun_disc: 0.0 },
        // The valley of fireflies, and the same deep in the night.
        25 => Mood { top: c(0x0c1a48), mid: c(0x1e4a78), low: c(0x58a898), cloud_lit: c(0x8ad0c8), cloud_shade: c(0x20406c), sun: v3(0.52, 0.72, 0.90), shade: v3(0.22, 0.34, 0.50), sky_light: v3(0.02, 0.06, 0.08), glow: c(0xb0ffd8), sea: c(0x4a8a98), stars: 1.0, haze: 0.0042, sat: 1.08, aurora: 0.35, lamp: 1.35, sun_disc: 0.0 },
        26 => Mood { top: c(0x0a0c2c), mid: c(0x1e2458), low: c(0x44508c), cloud_lit: c(0x7a80b8), cloud_shade: c(0x1c1e4c), sun: v3(0.46, 0.52, 0.84), shade: v3(0.19, 0.22, 0.44), sky_light: v3(0.02, 0.03, 0.07), glow: c(0xc0b0ff), sea: c(0x40487c), stars: 0.8, haze: 0.0060, sat: 1.0, aurora: 0.0, lamp: 1.4, sun_disc: 0.0 },
        // The mountain asleep, and awake.
        27 => Mood { top: c(0x241a38), mid: c(0x5c3450), low: c(0xe08a5c), cloud_lit: c(0xd89a86), cloud_shade: c(0x4a2c48), sun: v3(0.84, 0.64, 0.60), shade: v3(0.36, 0.28, 0.42), sky_light: v3(0.06, 0.03, 0.04), glow: c(0xffa060), sea: c(0xa06a68), stars: 0.35, haze: 0.0046, sat: 1.02, aurora: 0.0, lamp: 1.25, sun_disc: 0.0 },
        28 => Mood { top: c(0x1a0a14), mid: c(0x5a1a1c), low: c(0xf0602a), cloud_lit: c(0xd86a3a), cloud_shade: c(0x34121c), sun: v3(0.96, 0.54, 0.36), shade: v3(0.40, 0.22, 0.26), sky_light: v3(0.09, 0.02, 0.01), glow: c(0xff7a34), sea: c(0xa8401e), stars: 0.0, haze: 0.0085, sat: 1.05, aurora: 0.0, lamp: 1.5, sun_disc: 0.0 },
        // Lights out.
        29 => Mood { top: c(0x080a26), mid: c(0x14205a), low: c(0x36508c), cloud_lit: c(0x7488c0), cloud_shade: c(0x1a2456), sun: v3(0.42, 0.50, 0.86), shade: v3(0.17, 0.21, 0.44), sky_light: v3(0.02, 0.03, 0.07), glow: c(0xa8c0ff), sea: c(0x4a5c98), stars: 1.7, haze: 0.0022, sat: 0.98, aurora: 0.15, lamp: 0.0, sun_disc: 0.0 },
        // The dream, what frightens it, and the night as it should be.
        30 => Mood { top: c(0x141040), mid: c(0x4a3a90), low: c(0xf0b0b8), cloud_lit: c(0xffe2cc), cloud_shade: c(0x6a5aa8), sun: v3(0.86, 0.78, 0.98), shade: v3(0.40, 0.37, 0.68), sky_light: v3(0.05, 0.04, 0.10), glow: c(0xffe8c0), sea: c(0xb8a0d8), stars: 1.2, haze: 0.0026, sat: 1.05, aurora: 0.45, lamp: 1.1, sun_disc: 0.0 },
        31 => Mood { top: c(0x08061a), mid: c(0x241a48), low: c(0x5a3a72), cloud_lit: c(0x7a5a94), cloud_shade: c(0x1c1438), sun: v3(0.52, 0.44, 0.74), shade: v3(0.25, 0.21, 0.42), sky_light: v3(0.03, 0.01, 0.06), glow: c(0xb06ae0), sea: c(0x38285c), stars: 0.3, haze: 0.0070, sat: 0.82, aurora: 0.0, lamp: 1.5, sun_disc: 0.0 },
        32 => Mood { top: c(0x050a2a), mid: c(0x101e58), low: c(0x2c5488), cloud_lit: c(0x86a4d8), cloud_shade: c(0x18265c), sun: v3(0.44, 0.56, 0.94), shade: v3(0.18, 0.24, 0.50), sky_light: v3(0.02, 0.04, 0.09), glow: c(0xa8d8ff), sea: c(0x4c6aa8), stars: 1.6, haze: 0.0018, sat: 1.05, aurora: 1.0, lamp: 0.15, sun_disc: 0.0 },
        // Morning at last.
        33 => Mood { top: c(0x4a8ad8), mid: c(0xa8dcec), low: c(0xffeecb), cloud_lit: c(0xfffaf0), cloud_shade: c(0xb0a8dc), sun: v3(1.20, 1.08, 0.90), shade: v3(0.62, 0.62, 0.86), sky_light: v3(0.10, 0.09, 0.10), glow: c(0xffeeb4), sea: c(0xfff0e6), stars: 0.0, haze: 0.0021, sat: 1.08, aurora: 0.0, lamp: 0.08, sun_disc: 1.0 },
        // The fourth part: the blue hour before the sun, a golden morning, and noon behind the Night.
        34 => Mood { top: c(0x1d2c78), mid: c(0x5d74c4), low: c(0xf2b7b0), cloud_lit: c(0xc9c4ee), cloud_shade: c(0x4a5298), sun: v3(0.66, 0.66, 0.92), shade: v3(0.36, 0.40, 0.70), sky_light: v3(0.05, 0.05, 0.10), glow: c(0xffc8b8), sea: c(0xc4b4dc), stars: 0.45, haze: 0.0030, sat: 1.0, aurora: 0.0, lamp: 0.85, sun_disc: 0.0 },
        35 => Mood { top: c(0x3f86d8), mid: c(0x9cc8ee), low: c(0xffe6b8), cloud_lit: c(0xfff2d8), cloud_shade: c(0xb4a8d8), sun: v3(1.20, 1.02, 0.78), shade: v3(0.54, 0.56, 0.82), sky_light: v3(0.08, 0.07, 0.10), glow: c(0xffe2a0), sea: c(0xfff0e0), stars: 0.0, haze: 0.0024, sat: 1.05, aurora: 0.0, lamp: 0.16, sun_disc: 1.0 },
        36 => Mood { top: c(0x0b0d30), mid: c(0x2c2f70), low: c(0xf0935a), cloud_lit: c(0xb79ac0), cloud_shade: c(0x2b2a62), sun: v3(0.40, 0.42, 0.66), shade: v3(0.24, 0.24, 0.50), sky_light: v3(0.05, 0.03, 0.07), glow: c(0xffcf9a), sea: c(0x9a6a86), stars: 0.9, haze: 0.0026, sat: 1.0, aurora: 0.0, lamp: 1.25, sun_disc: 0.0 },
        // The fall between worlds.
        _ => Mood { top: c(0x080a26), mid: c(0x3a2a86), low: c(0xe58ac0), cloud_lit: c(0xffc8e0), cloud_shade: c(0x4b3a96), sun: v3(0.9, 0.8, 1.0), shade: v3(0.45, 0.38, 0.75), sky_light: v3(0.06, 0.03, 0.10), glow: c(0xffd0f0), sea: c(0xc08ad8), stars: 1.0, haze: 0.0022, sat: 1.1, aurora: 0.7, lamp: 1.0, sun_disc: 0.0 },
    }
}
