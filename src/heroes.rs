//! The shapes of those who are on the screen the most: the robot, its little sibling, the mushroom folk and the girl.
//! They are drawn the way a child would draw a friend: a big round head, a face low on it, and small soft limbs.

use crate::folk3::*;
use crate::math::*;
use crate::mesh::{Meshes, Pen, mat, pen};

const HALF: f32 = PI * 0.5;
const SHELL: u32 = 0xfff3e2;
const CORAL: u32 = 0xf0785a;
const NUT: u32 = 0xd3935a;
const SKIN: u32 = 0xffe2cf;

/// Where the parts of a robot are joined, in the measure of the one that stands upright.
pub const HIP: f32 = 0.27;
pub const BODY_UP: f32 = 0.45;
pub const HEAD_UP: f32 = 0.60;
pub const CAP_UP: f32 = 0.265;
pub const BULB_UP: f32 = 0.70;
pub const NECK: f32 = 0.165;
pub const ARM_LONG: f32 = 0.235;
pub const LEG_LONG: f32 = 0.175;
/// The middle of the girl's head.
pub const GIRL_UP: f32 = 1.26;

fn skull() -> Egg {
    egg([0.0, 0.0, 0.0], [0.575, 0.490, 0.525], 0.09)
}
/// A place on the glass of the face: between a circle and a square, and low on the head.
fn glass(u: f32, v: f32) -> (f32, f32) {
    (u * 1.02, v * 0.66 - 0.10)
}
fn squircle(a: f32) -> (f32, f32) {
    let (c, n) = (cos(a), sin(a));
    let k = mix(1.0, 1.0 / (c * c * c * c + n * n * n * n).sqrt().sqrt(), 0.80);
    (c * k, n * k)
}

/// The rounded plate on the robot's head that shows its face.
pub fn face(m: &mut Meshes) {
    m.begin();
    let p = pen(0x141a30, mat::FACE);
    let first = m.nv as u32;
    let (rows, cols) = (8, 34);
    let e = skull();
    for r in 0..rows + 1 {
        // From the rim inwards, so that it faces out.
        let t = 1.0 - r as f32 / rows as f32;
        for s in 0..cols + 1 {
            let (c, n) = squircle(s as f32 / cols as f32 * TAU);
            let (az, el) = glass(c * t, n * t);
            m.vert(&p, e.point(az, el, 0.012), e.normal(az, el), c * t, n * t, p.c);
        }
    }
    m.grid(first, rows + 1, cols + 1);
    m.end();
}

pub fn head(m: &mut Meshes) {
    m.begin();
    let e = skull();
    e.skin(m, &pen(SHELL, mat::SHELL), 30, 18);
    // The rim of the glass.
    tube(m, &pen(0xf2d3ae, mat::SHELL).part(1), 6, 40, |t| {
        let (c, n) = squircle(t * TAU);
        let (az, el) = glass(c * 1.02, n * 1.02);
        (e.point(az, el, 0.004), 0.021)
    });
    // Ears like buttons.
    for s in [-1.0f32, 1.0] {
        let q = pen(CORAL, mat::SHELL).part(2).at(s * 0.545, -0.02, -0.02).roll(-s * 1.5708);
        m.lathe(&q, 16, &[[0.150, -0.05], [0.165, 0.01], [0.150, 0.055], [0.105, 0.075]]);
        m.lathe(&q.ink(0xffd9b8).part(3), 14, &[[0.108, 0.072], [0.085, 0.092], [0.0, 0.098]]);
    }
    m.end();
}

/// An acorn's cup, worn as a cap.
pub fn cap(m: &mut Meshes) {
    m.begin();
    let first = m.nv;
    // Its scales are lozenges between two sets of slanting lines.
    let quilt = |a: f32, v: f32| {
        let (p, q) = (a * 8.0 + v * 9.0, a * 8.0 - v * 9.0);
        let k = abs(sin(p) * sin(q));
        k * (2.0 - k)
    };
    sheet(m, &pen(0xb97a45, mat::PLAIN), 96, 20, |u, v| {
        let (a, el) = (u * TAU, v * HALF);
        let out = 0.030 * quilt(a, v) * sat(cos(el) * 2.2);
        let (c, s) = (cos(el), sin(el));
        // Plumper than half a ball.
        let c = max(c, 0.0).sqrt() * 0.35 + c * 0.65;
        v3(sin(a) * c * (0.520 + out), s * (0.370 + out), cos(a) * c * (0.500 + out))
    });
    recolor(m, first, |u, v| blend(blend(0x7a4526, 0xbd7c48, smooth(0.0, 0.80, quilt(u * TAU, v))), 0x8f5530, 0.35 * (1.0 - v)));
    ring(m, &pen(0x9a5c34, mat::PLAIN).part(1).size(1.0, 1.0, 0.965), 0.525, 0.060, 30, 8);
    // The stem bends a little, which makes the light nod.
    tube(m, &pen(0x6f9a48, mat::PLAIN).part(5), 8, 6, |t| (bend([0.0, 0.33, 0.0], [0.0, 0.50, 0.02], [0.0, 0.61, -0.03], t), mix(0.055, 0.032, t)));
    m.end();
}
/// The little one's chestnut.
pub fn chestnut(m: &mut Meshes) {
    m.begin();
    let first = m.nv;
    sheet(m, &pen(0x8a4a30, mat::SHELL), 30, 12, |u, v| {
        let (a, el) = (u * TAU, v * HALF);
        let tip = smooth(0.72, 1.0, v);
        let c = max(cos(el), 0.0).sqrt() * 0.4 + cos(el) * 0.6;
        v3(sin(a) * c * 0.525, sin(el) * 0.36 + tip * 0.07, cos(a) * c * 0.505)
    });
    recolor(m, first, |_, v| blend(0x6f3422, 0xa65c36, smooth(0.15, 0.9, v)));
    ring(m, &pen(0xf0cf9c, mat::PLAIN).part(1).size(1.0, 1.05, 0.965), 0.520, 0.066, 30, 8);
    tube(m, &pen(0xf0cf9c, mat::PLAIN).part(2), 7, 5, |t| (bend([0.0, 0.40, 0.0], [0.0, 0.50, 0.03], [0.0, 0.62, -0.02], t), mix(0.06, 0.03, t)));
    m.end();
}
pub fn bulb(m: &mut Meshes) {
    m.begin();
    sheet(m, &pen(0xffd35a, mat::LAMP), 16, 10, |u, v| {
        let (a, b) = (u * TAU, v * PI);
        // A drop.
        let r = sin(b) * (1.0 - 0.28 * v * v);
        v3(sin(a) * r * 0.128, -cos(b) * 0.140, cos(a) * r * 0.128)
    });
    m.end();
}
/// A pear with a star on its front, cream above and like the smooth side of an acorn below.
pub fn body(m: &mut Meshes) {
    m.begin();
    m.lathe(&pen(NUT, mat::SHELL), 24, &[[0.0, -0.250], [0.13, -0.247], [0.235, -0.215], [0.305, -0.145], [0.330, -0.055], [0.331, -0.028]]);
    m.lathe(&pen(SHELL, mat::SHELL).part(1), 24, &[[0.331, -0.030], [0.322, 0.03], [0.290, 0.095], [0.240, 0.155], [0.185, 0.200], [0.10, 0.225]]);
    m.torus(&pen(0xfff8ec, mat::SHELL).part(2).at(0.0, -0.028, 0.0), 0.326, 0.020, 26, 6);
    star(m, &pen(0xffc83c, mat::SHELL).part(3).at(0.0, 0.055, 0.308).pitch(-0.32), 30, 7, 0.078, 0.042, 0.026);
    m.end();
}
pub fn arm(m: &mut Meshes) {
    m.begin();
    tube(m, &pen(SHELL, mat::SHELL), 10, 6, |t| (bend([0.0, 0.0, 0.0], [0.0, -0.10, 0.0], [0.0, -ARM_LONG + 0.02, 0.012], t), mix(0.074, 0.068, t)));
    m.end();
}
pub fn hand(m: &mut Meshes) {
    m.begin();
    let p = pen(SHELL, mat::SHELL);
    m.torus(&pen(CORAL, mat::SHELL).part(1).at(0.0, 0.055, 0.0), 0.070, 0.030, 14, 6);
    m.ball(&p.at(0.0, -0.030, 0.010).size(0.098, 0.105, 0.105), 14, 9);
    m.ball(&p.part(2).at(0.0, -0.005, 0.095).size(0.044, 0.050, 0.044), 9, 6);
    m.end();
}
pub fn leg(m: &mut Meshes) {
    m.begin();
    m.lathe(&pen(0xc07f4a, mat::SHELL), 12, &[[0.0, -0.20], [0.085, -0.19], [0.092, -0.08], [0.105, 0.02], [0.0, 0.08]]);
    m.end();
}
/// A boot that a child could step into without help.
pub fn foot(m: &mut Meshes) {
    m.begin();
    let boot = |u: f32, v: f32, out: f32| {
        let (a, b) = (u * TAU, v * PI);
        let (s, c) = (sin(b), -cos(b));
        let z = cos(a) * s;
        v3(sin(a) * s * (0.132 + out) * (1.0 + 0.10 * z), max(0.012 + c * (0.112 + out) * (1.0 - 0.18 * max(z, 0.0)), -0.058), 0.046 + z * (0.182 + out))
    };
    sheet(m, &pen(CORAL, mat::SHELL), 20, 11, |u, v| boot(u, v, 0.0));
    m.lathe(&pen(0x8a4a38, mat::SHELL).part(1).at(0.0, -0.092, 0.046).size(1.0, 1.0, 1.36), 18, &[[0.0, 0.0], [0.125, 0.0], [0.142, 0.018], [0.138, 0.042], [0.120, 0.050]]);
    m.torus(&pen(0xffe0c0, mat::SHELL).part(2).at(0.0, 0.088, -0.005), 0.088, 0.032, 16, 6);
    m.end();
}
/// What it carries on its back: a round satchel with a flap, a star to close it and a rolled blanket on top.
pub fn bag(m: &mut Meshes) {
    m.begin();
    let hide = pen(0xb06a3e, mat::CLOTH);
    m.lump(&hide.size(0.215, 0.200, 0.125), 18, 12, 0.0, 1.0, 0.0);
    let flap = hide.ink(0x8a4e30).part(1).at(0.0, 0.020, -0.012);
    sheet(m, &flap, 26, 8, |u, v| {
        // It ends in a round lip, lower in the middle.
        let (a, t) = (u * TAU, v);
        let back = max(-cos(a), 0.0);
        let el = mix(-0.35 * back, HALF, t);
        v3(sin(a) * cos(el) * 0.228, sin(el) * 0.200, cos(a) * cos(el) * 0.130)
    });
    star(m, &pen(0xffc83c, mat::SHELL).part(2).at(0.0, -0.030, -0.142), 24, 6, 0.056, 0.031, 0.020);
    let roll = pen(0x67b7c4, mat::CLOTH).part(3);
    tube(m, &roll, 12, 6, |t| (v3(mix(-0.175, 0.175, t), 0.232, -0.010), 0.066));
    for s in [-1.0f32, 1.0] {
        ring(m, &roll.ink(0xfff0d0).part(4).at(s * 0.095, 0.232, -0.010).roll(HALF), 0.067, 0.012, 16, 5);
        for (r, c) in [(0.045f32, 0xfff0d0u32), (0.024, 0x67b7c4)] {
            orb(m, &roll.ink(c).part(5).at(s * (0.238 + 0.006 * (0.05 - r) * 20.0), 0.232, -0.010).size(0.006, r, r), 10, 5);
        }
    }
    m.end();
}
/// A thick knitted scarf, with one short end in front.
pub fn scarf(m: &mut Meshes) {
    m.begin();
    let red = pen(0xee4a50, mat::CLOTH);
    let knit = |u: f32| 1.0 + 0.045 * sin(u * TAU * 16.0);
    sheet(m, &red, 64, 9, |u, v| {
        let (a, b) = (u * TAU, v * TAU);
        let thick = 0.088 * knit(u + 0.03 * sin(b));
        let r = 0.238 + thick * cos(b);
        v3(sin(a) * r, thick * 0.95 * sin(b) + 0.020 * cos(a), cos(a) * r)
    });
    let q = red.part(1).at(0.155, -0.045, 0.265).roll(0.22).pitch(0.10);
    m.ball(&q.size(0.072, 0.066, 0.055), 12, 8);
    let first = m.nv;
    sheet(m, &q.part(2), 14, 10, |u, v| {
        let a = u * TAU;
        let end = sat((1.0 - v) * 9.0).sqrt() * sat(v * 9.0 + 0.4);
        v3(cos(a) * mix(0.045, 0.082, v) * end, -0.02 - 0.215 * v, 0.030 * v + sin(a) * 0.026 * end)
    });
    recolor(m, first, |_, v| if v > 0.60 && v < 0.82 { 0xffe9c8 } else { 0xee4a50 });
    m.end();
}
/// One length of the scarf's long end.
pub fn strip(m: &mut Meshes) {
    m.begin();
    sheet(m, &pen(0xee4a50, mat::CLOTH), 12, 4, |u, v| {
        let a = u * TAU;
        let (c, s) = (cos(a), sin(a));
        v3(c * 0.098, s * 0.024, mix(-0.03, 1.03, v))
    });
    m.end();
}
pub fn coat(m: &mut Meshes) {
    m.begin();
    let yellow = pen(0xffcf38, mat::CLOTH);
    // It swings out below and has soft folds.
    sheet(m, &yellow, 40, 9, |u, v| {
        let (a, t) = (u * TAU, v);
        let r = mix(0.455, 0.175, t) + 0.055 * sin(t * PI);
        let fold = 0.020 * cos(a * 7.0) * (1.0 - t) * (1.0 - t);
        v3(sin(a) * (r + fold), mix(-0.215, 0.225, t), cos(a) * (r + fold))
    });
    ring(m, &yellow.ink(0xf3b32a).part(1).at(0.0, -0.215, 0.0), 0.447, 0.030, 30, 6);
    // The hood hangs down behind.
    ring(m, &yellow.ink(0xffdc62).part(2).at(0.0, 0.205, -0.02).pitch(0.10), 0.215, 0.080, 24, 8);
    m.lump(&yellow.ink(0xffdc62).part(3).at(0.0, 0.135, -0.27).size(0.20, 0.15, 0.12), 14, 8, 0.05, 1.5, 1.0);
    for (y, z) in [(0.085f32, 0.335f32), (-0.055, 0.420)] {
        m.ball(&pen(0xffffff, mat::SHELL).part(4).at(0.0, y, z).size(0.040, 0.040, 0.022), 10, 6);
    }
    // A pocket with a leaf.
    star(m, &pen(0x7fd05e, mat::PLAIN).part(5).at(0.20, -0.09, 0.375).yaw(0.5).pitch(-0.25), 20, 5, 0.052, 0.030, 0.018);
    m.end();
}

// ---------------------------------------------------------------- the mushroom folk
pub fn folk(m: &mut Meshes, elder: bool) {
    m.begin();
    let skin = pen(0xfff0da, mat::PLAIN);
    let e = if elder { egg([0.0, 0.390, 0.0], [0.315, 0.390, 0.290], 0.10) } else { egg([0.0, 0.345, 0.0], [0.315, 0.345, 0.290], 0.10) };
    e.skin(m, &skin, 24, 14);
    if elder {
        e.shut(m, &pen(0x3a2a30, mat::PLAIN), 0.42, 0.34, [0.150, 0.11], 1.0, 0.016);
        e.cheeks(m, &pen(0xff9f98, mat::PLAIN), 0.74, 0.20, 0.050);
        // A beard in curls, from ear to ear.
        let wool = pen(0xffffff, mat::PUFF).part(4);
        for (x, y, r) in [(0.0f32, 0.265f32, 0.135f32), (0.125, 0.310, 0.100), (0.070, 0.165, 0.095), (0.205, 0.370, 0.062)] {
            for s in [-1.0f32, 1.0] {
                if x > 0.0 || s > 0.0 {
                    fluff(m, &wool.at(s * x, y, 0.250 - x * 0.45).size(r, r * 0.95, r * 0.70), 12, 8, 0.10, 2.0, x * 9.0 + s);
                }
            }
        }
        // A moustache and brows.
        for s in [-1.0f32, 1.0] {
            limb(m, &wool.part(5), [s * 0.012, 0.420, 0.300], [s * 0.09, 0.430, 0.310], [s * 0.150, 0.375, 0.275], 0.032, 0.013);
            limb(m, &wool.part(5), [s * 0.065, 0.625, 0.235], [s * 0.125, 0.655, 0.225], [s * 0.190, 0.605, 0.185], 0.024, 0.015);
        }
        ball(m, &skin.part(6), [0.0, 0.462, 0.300], [0.034, 0.028, 0.026]);
        // The staff, whose lantern is a bud.
        tube(m, &pen(0x8f6446, mat::WOOD).part(7), 7, 10, |t| (bend([0.40, 0.0, 0.17], [0.44, 0.7, 0.14], [0.40, 1.12, 0.17], t) + v3(0.012 * sin(t * 14.0), 0.0, 0.0), mix(0.030, 0.024, t)));
        tube(m, &pen(0x8f6446, mat::WOOD).part(7), 6, 8, |t| (v3(0.40 - 0.075 * sin(t * PI), 1.12 + 0.17 * t, 0.17 + 0.05 * sin(t * PI)), 0.020));
        ball(m, &pen(0xffd27a, mat::GLOW).part(8), [0.405, 1.185, 0.175], [0.052, 0.062, 0.052]);
    } else {
        e.eyes(m, &skin, 0.42, 0.10, 0.070, 0x8a5a48);
        e.cheeks(m, &pen(0xff9f98, mat::PLAIN), 0.74, -0.14, 0.050);
        e.smile(m, &pen(0x7a3a3c, mat::PLAIN), -0.06, [0.075, 0.075], false, 0.011);
        // A bow.
        for s in [-1.0f32, 1.0] {
            orb(m, &pen(0x59b8a8, mat::CLOTH).part(5).at(s * 0.060, 0.190, 0.278).yaw(s * 0.22).roll(s * 0.22).size(0.055, 0.040, 0.026), 10, 6);
        }
        ball(m, &pen(0xffc83c, mat::SHELL).part(6), [0.0, 0.188, 0.292], [0.026, 0.026, 0.020]);
    }
    for s in [-1.0f32, 1.0] {
        limb(m, &skin.part(3), [s * 0.275, 0.350, 0.04], [s * 0.375, 0.300, 0.07], [s * if elder && s > 0.0 { 0.405 } else { 0.365 }, if elder && s > 0.0 { 0.30 } else { 0.200 }, 0.14], 0.058, 0.066);
        m.ball(&pen(0xb9714e, mat::SHELL).part(3).at(s * 0.135, 0.030, 0.075).size(0.115, 0.075, 0.155), 12, 7);
    }
    m.end();
    // The cap: round, with its rim rolled in, and gills below.
    m.begin();
    let (big, tall, low) = if elder { (0.56f32, 0.40f32, 0.745f32) } else { (0.510, 0.405, 0.685) };
    let first = m.nv;
    let hat = pen(if elder { 0x8f62b0 } else { 0xf05a4a }, mat::PLAIN);
    let shape = |az: f32, el: f32, out: f32| {
        let (c, s) = (cos(el), sin(el));
        let flat = max(c, 0.0).sqrt() * 0.12 + c * 0.88;
        // The brim of the old one droops and waves.
        let wave = if elder { 0.030 * cos(az * 5.0 + 0.6) * c * c } else { 0.0 };
        v3(sin(az) * flat * (big + out), low + s * (tall + out) - if elder { 0.05 * c * c * c } else { 0.0 } + wave, cos(az) * flat * (big * 0.97 + out))
    };
    sheet(m, &hat, 30, 13, |u, v| shape(u * TAU, mix(-0.30, HALF, v), 0.0));
    recolor(m, first, |_, v| if elder { blend(0x6f4796, 0xb283cc, v) } else { blend(0xd8433c, 0xff7a62, v) });
    m.lathe(&pen(0xffe6cc, mat::PLAIN).part(1), 24, &[[big * 0.90, low - tall * 0.27], [big * 0.80, low - tall * 0.16], [0.30, low - 0.02], [0.16, low + 0.02]]);
    for k in 0..7 {
        let (az, el, r) = [(0.25f32, 0.62f32, 0.25f32), (1.25, 0.42, 0.20), (2.25, 0.70, 0.24), (3.25, 0.40, 0.21), (4.20, 0.72, 0.23), (5.25, 0.38, 0.22), (0.5, 1.40, 0.20)][k];
        // Spots lie in the skin of the cap, higher in their middle.
        sheet(m, &pen(0xfffaf0, mat::PLAIN).part(2), 16, 4, |u, v| {
            let (a, q) = (u * TAU, 1.0 - v * 0.98);
            let y = el + sin(a) * r * q;
            shape(az + cos(a) * r * q / max(cos(el), 0.30), min(y, 1.5), mix(-0.008, 0.016, sat(v * 4.0)))
        });
    }
    m.end();
}

// ---------------------------------------------------------------- the girl
fn brow() -> Egg {
    egg([0.0, 0.0, 0.0], [0.315, 0.300, 0.290], -0.05)
}
pub fn dress(m: &mut Meshes) {
    m.begin();
    let navy = pen(0x33479a, mat::CLOTH);
    let first = m.nv;
    // A dress like a bell, in deep folds.
    sheet(m, &navy, 60, 12, |u, v| {
        let (a, t) = (u * TAU, v);
        let r = mix(0.440, 0.140, t.sqrt() * 0.35 + t * 0.65) + 0.030 * sin(t * PI);
        let fold = 0.034 * cos(a * 9.0) * (1.0 - t) * (1.0 - t);
        v3(sin(a) * (r + fold), mix(0.30, 1.02, t), cos(a) * (r + fold) * 0.92)
    });
    recolor(m, first, |_, v| blend(0x27356f, 0x4660c4, smooth(0.0, 0.8, v)));
    sheet(m, &pen(0xffd884, mat::CLOTH).part(1), 60, 6, |u, v| {
        let (a, b) = (u * TAU, v * TAU);
        let r = 0.440 + 0.034 * cos(a * 9.0) + 0.021 * cos(b);
        v3(sin(a) * r, 0.302 + 0.024 * sin(b), cos(a) * r * 0.92)
    });
    // Little stars on the cloth.
    for (a, t) in [(0.45f32, 0.16f32), (-0.50, 0.24), (0.02, 0.34), (1.25, 0.26), (-1.30, 0.14), (2.2, 0.20), (3.1, 0.30), (-2.2, 0.22)] {
        let r = mix(0.440, 0.140, t.sqrt() * 0.35 + t * 0.65) + 0.030 * sin(t * PI) + 0.034 * cos(a * 9.0) * (1.0 - t) * (1.0 - t) + 0.006;
        star(m, &pen(0xffe7a0, mat::PLAIN).part(2).at(sin(a) * r, mix(0.30, 1.02, t), cos(a) * r * 0.92).yaw(a).pitch(-0.40), 20, 5, 0.034, 0.018, 0.012);
    }
    // A short cape with a hood that lies on her back.
    let cape = pen(0x25336c, mat::CLOTH).part(3);
    sheet(m, &cape, 40, 8, |u, v| {
        let (a, t) = (u * TAU, v);
        let r = mix(0.310, 0.115, t * t * 0.4 + t * 0.6) + 0.040 * sin(t * PI);
        v3(sin(a) * r * 1.05, mix(0.770, 1.015, t) + 0.018 * cos(a * 8.0) * (1.0 - t), cos(a) * r * 0.95)
    });
    ring(m, &pen(0xf4f0ff, mat::CLOTH).part(4).at(0.0, 0.995, -0.01).pitch(0.10), 0.150, 0.050, 22, 7);
    m.lump(&cape.at(0.0, 0.915, -0.225).size(0.185, 0.150, 0.105), 14, 8, 0.05, 1.5, 1.0);
    star(m, &pen(0xffc83c, mat::SHELL).part(5).at(0.0, 0.925, 0.238).pitch(-0.45), 24, 6, 0.056, 0.031, 0.020);
    for s in [-1.0f32, 1.0] {
        limb(m, &navy.part(6), [s * 0.190, 0.900, 0.02], [s * 0.310, 0.780, 0.03], [s * 0.325, 0.640, 0.10], 0.058, 0.082);
        ring(m, &pen(0xffd884, mat::CLOTH).part(1).at(s * 0.327, 0.632, 0.104).pitch(0.30), 0.066, 0.018, 14, 5);
        ball(m, &pen(SKIN, mat::PLAIN).part(7), [s * 0.330, 0.590, 0.118], [0.050, 0.056, 0.052]);
        // Stockings and boots.
        limb(m, &pen(0xffffff, mat::CLOTH).part(8), [s * 0.105, 0.42, 0.0], [s * 0.105, 0.28, 0.0], [s * 0.105, 0.14, 0.0], 0.062, 0.056);
        m.ball(&pen(0x9a5a3e, mat::SHELL).part(9).at(s * 0.108, 0.062, 0.035).size(0.080, 0.070, 0.125), 12, 8);
        m.lathe(&pen(0x9a5a3e, mat::SHELL).part(9).at(s * 0.105, 0.06, 0.0), 12, &[[0.074, 0.0], [0.072, 0.10], [0.080, 0.115], [0.066, 0.12]]);
        ring(m, &pen(0xffe6cc, mat::CLOTH).part(10).at(s * 0.105, 0.180, 0.0), 0.066, 0.022, 14, 5);
    }
    m.end();
}
pub fn girl_head(m: &mut Meshes) {
    m.begin();
    let skin = pen(SKIN, mat::PLAIN);
    let e = brow();
    e.skin(m, &skin, 24, 16);
    m.lathe(&skin.at(0.0, -0.36, -0.01), 10, &[[0.075, 0.0], [0.070, 0.12]]);
    e.eyes(m, &skin, 0.43, -0.13, 0.082, 0x5f9ff0);
    // Lashes, brows, cheeks and a small smile.
    for s in [-1.0f32, 1.0] {
        e.line(m, &pen(0x3a2a3c, mat::PLAIN).part(9), [s * 0.43, -0.13], [0.235, 0.30], if s > 0.0 { 0.10 } else { PI * 0.30 }, if s > 0.0 { PI * 0.70 } else { PI - 0.10 }, 0.011);
        e.line(m, &pen(0xd9b98c, mat::PLAIN).part(12), [s * 0.43, 0.24], [0.17, 0.07], 0.35, PI - 0.35, 0.009);
    }
    e.cheeks(m, &pen(0xffa098, mat::PLAIN), 0.72, -0.40, 0.046);
    e.smile(m, &pen(0xa8484c, mat::PLAIN), -0.42, [0.095, 0.085], false, 0.0095);
    bead(m, &pen(0xf7c3ae, mat::PLAIN).part(13), [0.0, -0.088, 0.294], [0.014, 0.010, 0.010]);
    for s in [-1.0f32, 1.0] {
        ball(m, &skin.part(14), [s * 0.312, -0.05, 0.02], [0.035, 0.060, 0.045]);
    }
    m.end();
}
pub fn girl_hair(m: &mut Meshes) {
    m.begin();
    let fair = 0xfff0cc;
    let tips = 0xffb9a0;
    let hair = pen(fair, mat::CLOTH);
    let e = egg([0.0, 0.012, -0.012], [0.345, 0.335, 0.325], -0.03);
    // Over the top and down to the nape; the face stays free.
    sheet(m, &hair, 40, 14, |u, v| {
        let az = (u - 0.5) * TAU + PI;
        let side = abs(if az > PI { az - TAU } else { az });
        let edge = mix(0.52, -1.05, smooth(0.80, 1.45, side));
        e.point(az, mix(edge, HALF, v), 0.0)
    });
    // Down her back.
    let first = m.nv;
    sheet(m, &hair.part(1), 34, 14, |u, v| {
        let (a, t) = (u * TAU, 1.0 - v);
        let w = sin(min(t * 1.05 + 0.05, 1.0) * PI * 0.72 + 0.62);
        let wave = 1.0 + 0.07 * cos(a * 7.0) * t;
        v3(sin(a) * 0.300 * w * wave + 0.02 * sin(t * 5.0), 0.12 - 0.80 * t, -0.150 - 0.05 * t + cos(a) * 0.150 * w * wave)
    });
    recolor(m, first, |_, v| blend(tips, fair, smooth(0.05, 0.60, v)));
    // The fringe, in soft petals.
    for (k, az) in [-0.78f32, -0.42, -0.06, 0.32, 0.70].iter().enumerate() {
        let first = m.nv;
        let az = *az;
        let long = [0.36, 0.33, 0.27, 0.31, 0.36][k];
        sheet(m, &hair.part(2 + k as u32 % 3), 14, 8, |u, v| {
            let (a, t) = (u * TAU, v);
            let w = sin(sat(t * 0.94 + 0.06) * PI * 0.94).sqrt() * mix(0.27, 0.17, 1.0 - t);
            e.point(az + 0.10 * (1.0 - t) * if az < 0.0 { -1.0 } else { 1.0 } - cos(a) * w, mix(0.62 - long * 1.35, 0.95, t), 0.012 + 0.024 * sin(a) + 0.012 * sin(t * PI))
        });
        recolor(m, first, |_, v| blend(0xffe2b4, fair, smooth(0.0, 0.5, v)));
    }
    // A lock on each side.
    for s in [-1.0f32, 1.0] {
        let first = m.nv;
        tube(m, &hair.part(6), 10, 10, |t| (bend([s * 0.300, 0.10, 0.080], [s * 0.385, -0.16, 0.130], [s * 0.285, -0.44, 0.150], t), 0.060 * sin(sat(t * 0.9 + 0.12) * PI * 0.97).sqrt() + 0.004));
        recolor(m, first, |_, v| blend(fair, tips, smooth(0.35, 1.0, v)));
    }
    // One hair that never lies down, and a star to hold the rest.
    limb(m, &hair.part(7), [0.0, 0.33, 0.02], [0.03, 0.46, 0.0], [0.13, 0.43, 0.06], 0.022, 0.006);
    star(m, &pen(0xffc83c, mat::SHELL).part(8).at(0.265, 0.185, 0.195).yaw(0.85).pitch(-0.45).roll(0.2), 26, 6, 0.070, 0.038, 0.024);
    m.end();
}

// ---------------------------------------------------------------- friends of the second part
/// An eye on something flat that looks along z.
fn flat_eye(m: &mut Meshes, p: &Pen, x: f32, y: f32, z: f32, size: f32, glint: u32) {
    let q = p.of(mat::PLAIN).part(9).at(x, y, z);
    disc(m, &q.ink(0x1a1220).size(size * 0.78, size, size * 0.34), 16);
    disc(m, &q.ink(glint).at(0.0, -size * 0.42, size * 0.14).size(size * 0.46, size * 0.40, size * 0.20), 10);
    let w = q.ink(0xffffff).of(mat::GLOW);
    disc(m, &w.at(-size * 0.22, size * 0.36, size * 0.24).size(size * 0.30, size * 0.34, size * 0.13), 9);
    disc(m, &w.at(size * 0.26, -size * 0.28, size * 0.26).size(size * 0.13, size * 0.14, size * 0.08), 6);
}
pub fn snowman(m: &mut Meshes) {
    m.begin();
    let snow = pen(0xf8fbff, mat::PLAIN);
    let e = egg([0.0, 0.50, 0.0], [0.640, 0.560, 0.620], 0.06);
    e.skin(m, &snow, 24, 14);
    let h = egg([0.0, 1.32, 0.0], [0.510, 0.450, 0.480], 0.04);
    h.skin(m, &snow.part(1), 24, 14);
    h.eyes(m, &snow, 0.40, 0.06, 0.088, 0x6f8fd0);
    h.cheeks(m, &pen(0xffb0b4, mat::PLAIN), 0.74, -0.24, 0.070);
    h.smile(m, &pen(0x5a4a5c, mat::PLAIN), -0.26, [0.17, 0.16], false, 0.015);
    tube(m, &pen(0xf5923e, mat::PLAIN).part(2), 10, 6, |t| (v3(0.02 * t, 1.29 - 0.03 * t, 0.46 + 0.27 * t), mix(0.070, 0.016, t)));
    // A thick scarf with one end down in front.
    sheet(m, &pen(0xee4a50, mat::CLOTH).part(3).at(0.0, 0.985, 0.0), 56, 9, |u, v| {
        let (a, b) = (u * TAU, v * TAU);
        let thick = 0.105 * (1.0 + 0.045 * sin(a * 14.0));
        v3(sin(a) * (0.400 + thick * cos(b)), thick * 0.95 * sin(b), cos(a) * (0.385 + thick * cos(b)))
    });
    limb(m, &pen(0xee4a50, mat::CLOTH).part(4), [0.24, 0.97, 0.43], [0.32, 0.78, 0.60], [0.30, 0.58, 0.63], 0.085, 0.095);
    // Buttons, arms of twigs with mittens, and a knitted cap.
    for (el, s) in [(0.28f32, 0.050f32), (-0.02, 0.050)] {
        disc(m, &e.on(&pen(0x4a5a80, mat::SHELL).part(5), 0.0, el).size(s, s, 0.030), 12);
    }
    for s in [-1.0f32, 1.0] {
        limb(m, &pen(0x7a5642, mat::WOOD).part(6), [s * 0.52, 0.74, 0.0], [s * 0.76, 0.82, 0.06], [s * 0.90, 1.06, 0.10], 0.032, 0.024);
        ball(m, &pen(0x58b7c4, mat::CLOTH).part(7), [s * 0.925, 1.13, 0.11], [0.095, 0.110, 0.085]);
        ball(m, &pen(0x58b7c4, mat::CLOTH).part(7), [s * 0.845, 1.13, 0.14], [0.040, 0.052, 0.040]);
    }
    let first = m.nv;
    sheet(m, &pen(0x3f74c8, mat::CLOTH).part(8), 40, 9, |u, v| {
        let (a, el) = (u * TAU, v * HALF);
        let r = 0.440 * cos(el) * (1.0 + 0.02 * cos(a * 18.0));
        v3(sin(a) * r, 1.600 + 0.330 * sin(el) - 0.05 * cos(a) * cos(el), cos(a) * r - 0.03)
    });
    recolor(m, first, |_, v| if v > 0.35 && v < 0.55 { 0xfff4e0 } else { 0x3f74c8 });
    ring(m, &pen(0xfff4e0, mat::CLOTH).part(10).at(0.0, 1.585, -0.02).pitch(0.10), 0.440, 0.072, 30, 7);
    fluff(m, &pen(0xffffff, mat::PUFF).part(11).at(0.0, 1.965, -0.03).size(0.125, 0.120, 0.125), 14, 9, 0.12, 3.0, 2.0);
    m.end();
}
pub fn ghost(m: &mut Meshes) {
    m.begin();
    let p = pen(0xf6f6ff, mat::PUFF);
    // A round top that widens into a hem of soft scallops.
    sheet(m, &p, 48, 16, |u, v| {
        let (a, t) = (u * TAU, v);
        let hem = (1.0 - smooth(0.0, 0.45, t)) * cos(a * 6.0);
        let r = if t < 0.5 { mix(0.500, 0.430, smooth(0.0, 0.5, t)) } else { 0.430 * max(1.0 - (t - 0.5) * (t - 0.5) * 4.0, 0.0).sqrt() } + 0.050 * hem;
        v3(sin(a) * r, 0.02 + t * 1.230 + 0.075 * hem, cos(a) * r)
    });
    let e = egg([0.0, 0.66, 0.0], [0.430, 0.58, 0.430], 0.0);
    e.eyes(m, &p, 0.38, 0.26, 0.078, 0x8f7fe0);
    e.cheeks(m, &pen(0xffb3c4, mat::PLAIN), 0.72, 0.09, 0.054);
    disc(m, &e.on(&pen(0x4a3a5c, mat::PLAIN).part(11), 0.0, 0.08).size(0.034, 0.042, 0.018), 12);
    for s in [-1.0f32, 1.0] {
        limb(m, &p.part(3), [s * 0.36, 0.66, 0.06], [s * 0.50, 0.64, 0.10], [s * 0.53, 0.52, 0.18], 0.080, 0.062);
    }
    let k = m.end();
    m.mesh[k].two = 1;
}
pub fn penguin(m: &mut Meshes) {
    m.begin();
    let coat = pen(0x3a4c86, mat::PLAIN);
    let e = egg([0.0, 0.535, 0.0], [0.405, 0.535, 0.365], 0.17);
    e.skin(m, &coat, 24, 16);
    let white = pen(0xfffaf2, mat::PLAIN).part(1);
    e.patch(m, &white, [0.0, -0.32], [0.62, 0.62], 0.012);
    for s in [-1.0f32, 1.0] {
        e.patch(m, &white, [s * 0.30, 0.56], [0.40, 0.25], 0.012);
    }
    e.eyes(m, &coat, 0.36, 0.565, 0.070, 0x7f8fc0);
    e.cheeks(m, &pen(0xffa8a0, mat::PLAIN), 0.66, 0.40, 0.050);
    // A short beak, and a tuft.
    let b = e.on(&pen(0xf9a83c, mat::PLAIN).part(2), 0.0, 0.46);
    m.ball(&b.at(0.0, 0.0, 0.028).size(0.068, 0.040, 0.075), 12, 7);
    for a in [-0.5f32, 0.0, 0.5] {
        limb(m, &coat.part(3), [0.0, 1.05, 0.0], [sin(a) * 0.06, 1.12, 0.0], [sin(a) * 0.15, 1.15 + 0.02 * cos(a * 3.0), -0.03], 0.024, 0.008);
    }
    for s in [-1.0f32, 1.0] {
        m.ball(&coat.part(3).at(s * 0.425, 0.46, 0.02).roll(s * 0.42).size(0.062, 0.235, 0.130), 12, 9);
        m.ball(&pen(0xf9a83c, mat::PLAIN).part(4).at(s * 0.155, 0.035, 0.150).size(0.125, 0.050, 0.165), 12, 6);
    }
    // A woolen scarf.
    sheet(m, &pen(0xffffff, mat::CLOTH).part(5).at(0.0, 0.715, 0.0), 48, 8, |u, v| {
        let (a, b) = (u * TAU, v * TAU);
        let thick = 0.062 * (1.0 + 0.05 * sin(a * 14.0));
        v3(sin(a) * (0.352 + thick * cos(b)), thick * sin(b), cos(a) * (0.318 + thick * cos(b)))
    });
    limb(m, &pen(0xf26a5c, mat::CLOTH).part(6), [0.17, 0.70, 0.335], [0.20, 0.58, 0.385], [0.19, 0.46, 0.385], 0.052, 0.058);
    m.end();
}
/// The fox of the desert, who keeps the books.
pub fn fennec(m: &mut Meshes) {
    m.begin();
    let fur = pen(0xf6d6a2, mat::PLAIN);
    let robe = pen(0x2f8f9c, mat::CLOTH);
    let first = m.nv;
    sheet(m, &robe, 44, 10, |u, v| {
        let (a, t) = (u * TAU, v);
        let r = mix(0.385, 0.150, t) + 0.045 * sin(t * PI) + 0.024 * cos(a * 8.0) * (1.0 - t) * (1.0 - t);
        v3(sin(a) * r, mix(0.07, 0.72, t), cos(a) * r)
    });
    recolor(m, first, |_, v| blend(0x24707e, 0x46b4bc, v));
    ring(m, &pen(0xffd884, mat::CLOTH).part(1).at(0.0, 0.075, 0.0), 0.385, 0.030, 30, 6);
    ring(m, &pen(0xfff4e0, mat::PUFF).part(2).at(0.0, 0.705, 0.0), 0.165, 0.060, 22, 7);
    let e = egg([0.0, 0.985, 0.02], [0.385, 0.315, 0.330], 0.05);
    e.skin(m, &fur.part(3), 26, 15);
    e.patch(m, &pen(0xfffaf0, mat::PLAIN).part(4), [0.0, -0.44], [0.62, 0.40], 0.012);
    let nose = e.on(&fur, 0.0, -0.20);
    m.ball(&nose.ink(0xfffaf0).part(4).at(0.0, -0.012, 0.022).size(0.095, 0.062, 0.070), 12, 8);
    m.ball(&nose.ink(0x2b2434).part(5).at(0.0, 0.022, 0.088).size(0.034, 0.026, 0.022), 9, 6);
    e.eyes(m, &fur, 0.44, 0.02, 0.076, 0xc07a3c);
    e.cheeks(m, &pen(0xffa390, mat::PLAIN), 0.86, -0.24, 0.050);
    e.smile(m, &pen(0x7a4a3c, mat::PLAIN), -0.40, [0.07, 0.06], true, 0.009);
    for s in [-1.0f32, 1.0] {
        // Large round glasses.
        ring(m, &e.on(&pen(0xf2b83c, mat::SHELL).part(7), s * 0.44, 0.02).at(0.0, 0.0, 0.045).pitch(HALF), 0.112, 0.012, 26, 5);
        // Ears as long as the head.
        let ear = |m: &mut Meshes, p: &Pen, w: f32, h: f32, z: f32, dent: f32| {
            sheet(m, &p.at(s * 0.205, 1.19, z).roll(-s * 0.36), 18, 10, |u, v| {
                let (a, t) = (u * TAU, v);
                let k = max(sin(PI * (0.10 + 0.90 * t.sqrt() * 0.98 + 0.0)), 0.0).sqrt() * (1.0 - 0.30 * t);
                v3(sin(a) * w * k, h * t, cos(a) * 0.055 * k - dent * (1.0 - t) * 0.0)
            });
        };
        ear(m, &fur.part(8), 0.170, 0.560, -0.02, 0.0);
        ear(m, &pen(0xffb6a8, mat::PLAIN).part(9), 0.105, 0.440, 0.020, 0.0);
        limb(m, &robe.part(10), [s * 0.185, 0.60, 0.06], [s * 0.300, 0.50, 0.14], [s * 0.210, 0.40, 0.29], 0.060, 0.076);
        ball(m, &fur.part(11), [s * 0.185, 0.395, 0.330], [0.062, 0.058, 0.056]);
        m.ball(&fur.part(11).at(s * 0.13, 0.035, 0.11).size(0.095, 0.050, 0.130), 11, 6);
    }
    limb(m, &pen(0xf2b83c, mat::SHELL).part(7), [-0.055, 1.00, 0.385], [0.0, 1.02, 0.395], [0.055, 1.00, 0.385], 0.010, 0.010);
    // A tail like a brush, white at its end.
    let first = m.nv;
    tube(m, &fur.part(12), 14, 12, |t| (bend([0.0, 0.16, -0.30], [0.05, 0.14, -0.72], [0.16, 0.62, -0.66], t), 0.040 + 0.120 * sin(sat(t) * PI * 0.86)));
    recolor(m, first, |_, v| if v > 0.72 { 0xfffaf0 } else { 0xf6d6a2 });
    // An open book.
    for s in [-1.0f32, 1.0] {
        m.cube(&pen(0xc84a40, mat::PLAIN).part(13).at(s * 0.115, 0.420, 0.385).roll(s * 0.16).pitch(-0.75).size(0.118, 0.014, 0.115));
        m.cube(&pen(0xfffaf0, mat::PLAIN).part(14).at(s * 0.110, 0.438, 0.388).roll(s * 0.16).pitch(-0.75).size(0.102, 0.012, 0.100));
    }
    m.end();
}
/// A robot of the city, all odds and ends.
pub fn scrapbot(m: &mut Meshes) {
    m.begin();
    let tin = pen(0xd2c6ae, mat::SHELL);
    let gray = pen(0x8d97a8, mat::SHELL);
    // A cushion with flat sides.
    let block = |m: &mut Meshes, p: &Pen, c: [f32; 3], r: [f32; 3]| {
        sheet(m, p, 32, 18, |u, v| {
            let (a, b) = (u * TAU, v * PI);
            let q = v3(sin(a) * sin(b), -cos(b), cos(a) * sin(b));
            let k = 1.0 / (q.x * q.x * q.x * q.x + q.y * q.y * q.y * q.y + q.z * q.z * q.z * q.z).sqrt().sqrt();
            let k = mix(1.0, k, 0.78);
            v3(c[0] + q.x * k * r[0], c[1] + q.y * k * r[1], c[2] + q.z * k * r[2])
        });
    };
    block(m, &tin.part(1), [0.0, 0.985, 0.0], [0.390, 0.300, 0.325]);
    block(m, &pen(0x18203a, mat::SHELL).part(2), [0.0, 0.975, 0.200], [0.300, 0.205, 0.150]);
    // One eye is from another robot.
    for (x, r, c) in [(-0.125f32, 0.078f32, 0x8ff5d8u32), (0.125, 0.092, 0xffd06a)] {
        disc(m, &pen(c, mat::GLOW).part(3).at(x, 0.995, 0.338).size(r * 0.88, r, 0.018), 18);
        disc(m, &pen(0x18203a, mat::PLAIN).part(4).at(x, 0.997, 0.350).size(r * 0.50, r * 0.60, 0.012), 14);
        disc(m, &pen(0xffffff, mat::GLOW).part(5).at(x - r * 0.24, 0.997 + r * 0.34, 0.358).size(r * 0.26, r * 0.28, 0.008), 9);
    }
    limb(m, &pen(0x8ff5d8, mat::GLOW).part(3), [-0.045, 0.868, 0.338], [0.0, 0.838, 0.342], [0.045, 0.868, 0.338], 0.011, 0.011);
    for s in [-1.0f32, 1.0] {
        m.ball(&pen(0xff8f8a, mat::PLAIN).part(6).at(s * 0.225, 0.880, 0.318).size(0.036, 0.020, 0.012), 9, 5);
        m.lathe(&gray.part(7).at(s * 0.375, 0.985, 0.0).roll(-s * HALF), 12, &[[0.105, 0.0], [0.105, 0.045], [0.060, 0.060], [0.0, 0.062]]);
    }
    // A belly like a kettle, with a patch and a dial.
    m.lathe(&tin, 20, &[[0.0, 0.160], [0.190, 0.165], [0.290, 0.225], [0.325, 0.345], [0.300, 0.500], [0.225, 0.620], [0.130, 0.690]]);
    m.torus(&gray.part(8).at(0.0, 0.345, 0.0), 0.322, 0.022, 24, 5);
    m.ball(&pen(0xf26a5c, mat::SHELL).part(9).at(0.0, 0.500, 0.295).pitch(-0.35).size(0.056, 0.052, 0.020), 12, 6);
    m.cube(&pen(0x6fb0c4, mat::SHELL).part(10).at(-0.175, 0.420, 0.258).yaw(-0.60).pitch(-0.12).roll(0.2).size(0.062, 0.050, 0.012));
    for s in [-1.0f32, 1.0] {
        limb(m, &gray.part(11), [s * 0.270, 0.560, 0.0], [s * 0.420, 0.500, 0.02], [s * 0.410, 0.330, 0.08], 0.046, 0.042);
        ball(m, &tin.part(12), [s * 0.410, 0.275, 0.095], [0.080, 0.080, 0.080]);
        m.lathe(&gray.part(13).at(s * 0.150, 0.0, 0.0), 10, &[[0.055, 0.06], [0.055, 0.22]]);
        m.dome(&pen(0xf0a04a, mat::SHELL).part(14).at(s * 0.155, 0.0, 0.045).size(0.125, 0.120, 0.165), 14, 6, 0.5, 1.0);
    }
    // An aerial, a little bent.
    tube(m, &gray.part(15), 6, 6, |t| (bend([0.10, 1.26, 0.0], [0.09, 1.42, 0.0], [0.17, 1.50, 0.0], t), 0.014));
    m.ball(&pen(0xf26a5c, mat::GLOW).part(9).at(0.175, 1.530, 0.0).size(0.055, 0.055, 0.055), 11, 7);
    m.end();
}
/// The conductor: a stout clock in a cap.
pub fn conductor(m: &mut Meshes) {
    m.begin();
    let navy = pen(0x34509c, mat::CLOTH);
    let gold = pen(0xf2c04a, mat::SHELL);
    let cream = pen(0xfffaec, mat::PLAIN);
    m.lathe(&navy, 24, &[[0.0, 0.06], [0.340, 0.07], [0.450, 0.17], [0.485, 0.36], [0.450, 0.58], [0.350, 0.78], [0.200, 0.90]]);
    m.torus(&gold.part(1).at(0.0, 0.150, 0.0), 0.436, 0.022, 28, 5);
    for k in 0..3 {
        for s in [-1.0f32, 1.0] {
            let y = 0.32 + k as f32 * 0.15;
            m.ball(&gold.part(1).at(s * 0.105, y, 0.468 - 0.050 * k as f32 * (0.4 + 0.45 * k as f32)).size(0.036, 0.036, 0.022), 10, 6);
        }
    }
    // The clock: a golden rim, a face, and marks for the hours.
    let c = 1.275;
    m.ball(&gold.part(2).at(0.0, c, -0.05).size(0.490, 0.480, 0.190), 28, 14);
    m.torus(&gold.part(3).at(0.0, c, 0.115).pitch(HALF).size(1.0, 1.1, 0.98), 0.438, 0.052, 34, 8);
    disc(m, &cream.part(4).at(0.0, c, 0.105).size(0.425, 0.415, 0.090), 34);
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        disc(m, &pen(0xc99a50, mat::PLAIN).part(5).at(sin(a) * 0.352, c + cos(a) * 0.344, 0.145).roll(-a).size(if k % 3 == 0 { 0.017 } else { 0.011 }, if k % 3 == 0 { 0.034 } else { 0.022 }, 0.012), 8);
    }
    for s in [-1.0f32, 1.0] {
        flat_eye(m, &cream, s * 0.140, c + 0.035, 0.172, 0.080, 0x5f86d0);
        disc(m, &pen(0xffa8a0, mat::PLAIN).part(10).at(s * 0.245, c - 0.075, 0.160).size(0.052, 0.034, 0.012), 12);
        // A moustache like the hands at a quarter to three.
        let first = m.nv;
        tube(m, &pen(0x7a4e38, mat::PLAIN).part(11), 9, 9, |t| (bend([s * 0.008, c - 0.085, 0.215], [s * 0.130, c - 0.165, 0.215], [s * 0.225, c - 0.055, 0.185], t), 0.046 * (1.0 - 0.80 * t)));
        recolor(m, first, |_, v| blend(0x8a5a40, 0x6a4030, v));
        // Bells on top would not fit below a cap, so they are at its sides.
        m.dome(&gold.part(6).at(s * 0.415, c + 0.265, -0.02).roll(-s * 0.85).size(0.120, 0.110, 0.120), 14, 6, 0.42, 1.0);
        limb(m, &navy.part(8), [s * 0.330, 0.700, 0.02], [s * 0.520, 0.600, 0.05], [s * 0.545, 0.420, 0.12], 0.090, 0.086);
        ring(m, &gold.part(1).at(s * 0.546, 0.405, 0.125), 0.076, 0.018, 16, 5);
        ball(m, &pen(0xffffff, mat::PLAIN).part(9), [s * 0.548, 0.335, 0.145], [0.086, 0.086, 0.086]);
        m.ball(&pen(0x26304c, mat::SHELL).part(10).at(s * 0.180, 0.045, 0.070).size(0.140, 0.085, 0.195), 13, 7);
    }
    ball(m, &pen(0xffc8a8, mat::PLAIN).part(12), [0.0, c - 0.030, 0.205], [0.042, 0.036, 0.034]);
    // The cap.
    m.lathe(&navy.part(6).at(0.0, 1.655, -0.03).pitch(-0.10), 26, &[[0.330, 0.0], [0.345, 0.09], [0.440, 0.185], [0.420, 0.245], [0.250, 0.285], [0.0, 0.295]]);
    m.torus(&gold.part(7).at(0.0, 1.675, -0.03).pitch(-0.10), 0.340, 0.024, 28, 5);
    m.ball(&pen(0x1c2438, mat::SHELL).part(13).at(0.0, 1.660, 0.235).pitch(0.28).size(0.285, 0.026, 0.185), 18, 6);
    star(m, &gold.part(14).at(0.0, 1.765, 0.345).pitch(-0.15), 20, 6, 0.060, 0.033, 0.020);
    m.end();
}

/// A shade of the Hush: a drop of the dark with a tip that hangs over, a hem that melts, and arms that reach.
pub fn shade(m: &mut Meshes) {
    m.begin();
    let p = pen(0x0c0818, mat::SHADE);
    sheet(m, &p, 30, 18, |u, v| {
        let (a, t) = (u * TAU, v);
        let hem = (1.0 - smooth(0.0, 0.30, t)) * (0.5 + 0.5 * cos(a * 6.0));
        // Wide below, a round head, and a thin tip.
        let r = if t < 0.62 { mix(0.600, 0.455, smooth(0.0, 0.42, t)) + 0.030 * sin(smooth(0.35, 0.62, t) * PI) } else { 0.455 * pow_down((1.0 - t) / 0.38) };
        let r = r + 0.110 * hem;
        let tip = smooth(0.66, 1.0, t);
        v3(sin(a) * r + 0.10 * tip * tip, t * 1.98 - 0.16 * tip * tip * tip, cos(a) * r - 0.44 * tip * tip)
    });
    for s in [-1.0f32, 1.0] {
        tube(m, &p.part(1), 8, 7, |t| (bend([s * 0.36, 0.86, 0.10], [s * 0.66, 0.98, 0.22], [s * 0.60, 1.16, 0.52], t), mix(0.090, 0.062, t)));
        for k in [-1.0f32, 0.0, 1.0] {
            limb(m, &p.part(2), [s * 0.60, 1.16, 0.52], [s * (0.60 + 0.03 * k), 1.24 + 0.03 * k, 0.60], [s * (0.58 + 0.075 * k), 1.27 + 0.02 * k, 0.68], 0.032, 0.008);
        }
    }
    m.end();
}
/// From 1 to 0 as a drop narrows.
fn pow_down(t: f32) -> f32 {
    let t = sat(t);
    t * (0.55 + 0.45 * t) * 0.62 + 0.38 * t.sqrt()
}

/// The small shade: a drop of the dark with a tuft like a flame, eyes as large as saucers, and feet that patter.
pub fn kkami(m: &mut Meshes) {
    m.begin();
    let p = pen(0x0c0818, mat::SHADE);
    let e = egg([0.0, 0.345, 0.0], [0.330, 0.315, 0.300], 0.10);
    e.skin(m, &p, 24, 15);
    // The tuft leans back.
    tube(m, &p.part(1), 10, 8, |t| (bend([0.0, 0.58, 0.0], [0.02, 0.80, -0.02], [0.10, 0.86, -0.17], t), 0.125 * (1.0 - t).sqrt() * (0.55 + 0.45 * (1.0 - t)) + 0.006));
    for s in [-1.0f32, 1.0] {
        limb(m, &p.part(2), [s * 0.285, 0.330, 0.06], [s * 0.390, 0.310, 0.13], [s * 0.350, 0.370, 0.235], 0.062, 0.050);
        m.ball(&p.part(3).at(s * 0.135, 0.040, 0.050).size(0.100, 0.055, 0.130), 11, 6);
        // Eyes that shine by themselves, with a pupil and a glint.
        let q = e.on(&p, s * 0.40, 0.18);
        disc(m, &q.ink(0xfff2d0).of(mat::GLOW).part(9).size(0.098, 0.110, 0.034), 18);
        disc(m, &q.ink(0x24182e).of(mat::PLAIN).part(9).at(-s * 0.010, -0.006, 0.020).size(0.060, 0.074, 0.026), 14);
        disc(m, &q.ink(0xffffff).of(mat::GLOW).part(9).at(-0.022, 0.030, 0.036).size(0.024, 0.027, 0.014), 9);
        disc(m, &e.on(&p, s * 0.76, -0.06).ink(0xff8f9a).of(mat::GLOW).part(10).size(0.046, 0.028, 0.012), 12);
    }
    e.smile(m, &pen(0xffd8c0, mat::GLOW), -0.10, [0.090, 0.085], false, 0.0125);
    m.end();
}

/// The bookworm: its head, with round glasses and a scholar's cap, and one of the books that it is made of.
pub fn worm(m: &mut Meshes) {
    m.begin();
    let skin = pen(0x9ad65c, mat::PLAIN);
    let e = egg([0.0, 0.74, 0.0], [0.660, 0.620, 0.640], 0.06);
    e.skin(m, &skin, 24, 15);
    e.eyes(m, &skin, 0.42, 0.14, 0.130, 0x6f9a3c);
    e.cheeks(m, &pen(0xffa390, mat::PLAIN), 0.84, -0.16, 0.090);
    e.smile(m, &pen(0x4a6a2c, mat::PLAIN), -0.22, [0.17, 0.16], false, 0.022);
    for s in [-1.0f32, 1.0] {
        ring(m, &e.on(&pen(0x5a3a2a, mat::SHELL).part(7), s * 0.42, 0.14).at(0.0, 0.0, 0.055).pitch(HALF), 0.205, 0.022, 26, 5);
        limb(m, &skin.part(8), [s * 0.22, 1.28, 0.05], [s * 0.34, 1.58, 0.05], [s * 0.46, 1.62, 0.16], 0.040, 0.030);
        ball(m, &pen(0xffd35a, mat::PLAIN).part(8), [s * 0.48, 1.64, 0.18], [0.085, 0.085, 0.085]);
        m.ball(&pen(0x6fae3c, mat::PLAIN).part(9).at(s * 0.34, 0.10, 0.24).size(0.17, 0.12, 0.22), 11, 6);
    }
    limb(m, &pen(0x5a3a2a, mat::SHELL).part(7), [-0.08, 0.86, 0.71], [0.0, 0.89, 0.73], [0.08, 0.86, 0.71], 0.018, 0.018);
    // The cap: a board, a band and a tassel.
    m.lathe(&pen(0x2f3f72, mat::CLOTH).part(10).at(0.0, 1.24, -0.06).pitch(-0.12), 18, &[[0.40, 0.0], [0.38, 0.17], [0.0, 0.18]]);
    m.cube(&pen(0x2f3f72, mat::CLOTH).part(11).at(0.0, 1.45, -0.09).pitch(-0.12).yaw(0.785).size(0.44, 0.030, 0.44));
    limb(m, &pen(0xf2c14e, mat::CLOTH).part(12), [0.0, 1.50, -0.09], [0.40, 1.52, 0.06], [0.50, 1.20, 0.10], 0.018, 0.026);
    m.end();
    m.begin();
    // A round green back between two covers, so that it looks like a book that has grown legs.
    orb(m, &skin.at(0.0, 0.56, 0.0).size(0.50, 0.50, 0.46), 18, 11);
    for s in [-1.0f32, 1.0] {
        m.cube(&pen(0xffffff, mat::PLAIN).part(1).at(s * 0.255, 0.98, 0.0).roll(-s * 0.36).size(0.250, 0.075, 0.40));
        m.cube(&pen(0xffffff, mat::CLOTH).part(2).at(s * 0.280, 0.895, 0.0).roll(-s * 0.36).size(0.300, 0.022, 0.45));
        m.ball(&pen(0x6fae3c, mat::PLAIN).part(3).at(s * 0.32, 0.09, 0.05).size(0.15, 0.10, 0.18), 10, 6);
        for k in 0..3 {
            m.cube(&pen(0x8a7a6a, mat::PLAIN).part(4).at(s * 0.262, 1.050, -0.20 + 0.18 * k as f32).roll(-s * 0.36).size(0.165, 0.006, 0.022));
        }
    }
    m.end();
}
