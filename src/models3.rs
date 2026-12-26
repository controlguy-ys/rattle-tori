//! Models of the third part, in the order of the numbers in `models::id` from `FOLK3` on.

use crate::math::*;
use crate::mesh::{Meshes, mat, pen};
use crate::models::id;

pub fn make(m: &mut Meshes) {
    crate::folk3::make(m);
    fill(m, id::THINGS3);
    crate::things3::make(m);
    fill(m, id::NIGHT_EYE);
    extras(m);
    fill(m, id::ALL);
}
fn extras(m: &mut Meshes) {
    // NIGHT_EYE: a round and gentle eye, as large as a meter from its middle, that looks along z.
    let p = pen(0xcfc8e6, mat::GLOW);
    m.begin();
    m.ball(&p.size(1.0, 1.0, 0.55).part(1), 28, 18);
    m.ball(&pen(0x5a48a8, mat::GLOW).at(0.0, -0.06, 0.30).size(0.60, 0.64, 0.30).part(2), 24, 14);
    m.ball(&pen(0x120c28, mat::GLOW).at(0.0, -0.06, 0.42).size(0.36, 0.40, 0.21).part(3), 20, 12);
    m.ball(&pen(0xffffff, mat::GLOW).at(-0.24, 0.24, 0.52).size(0.17, 0.19, 0.08).part(4), 12, 8);
    m.ball(&pen(0xffffff, mat::GLOW).at(0.20, -0.30, 0.54).size(0.08, 0.09, 0.05).part(5), 10, 6);
    m.end();
    // SKEIN: thread of sunset, wound up and glowing.
    m.begin();
    for k in 0..5 {
        let a = k as f32 * 0.42 - 0.84;
        let c = [0xff9a5a, 0xffc06a, 0xff7a8a, 0xffd890, 0xf08ab0][k];
        m.torus(&pen(c, mat::GLOW).at(a * 0.10, 0.0, a * 0.05).roll(a * 0.35).yaw(a * 0.3).part(k as u32 + 1), 0.26, 0.05, 22, 8);
    }
    m.torus(&pen(0xfff0c0, mat::GLOW).yaw(1.57).size(1.0, 0.45, 1.0).part(7), 0.13, 0.035, 14, 6);
    m.end();
    // CART_TRACK: two rails and sleepers, four meters along z.
    m.begin();
    for s in [-1.0f32, 1.0] {
        m.cube(&pen(0x9a8a8c, mat::SHELL).at(s * 0.62, 0.06, 0.0).size(0.05, 0.06, 2.0).part(if s < 0.0 { 1 } else { 2 }));
    }
    for k in 0..5 {
        m.cube(&pen(0x6a4a38, mat::WOOD).at(0.0, -0.04, k as f32 * 0.8 - 1.6).size(0.95, 0.05, 0.14).part(3 + k as u32));
    }
    m.end();
    // NIGHT_SKIN and after it SNOWBALL.
    // NIGHT_SKIN: the lid over that eye, half a ball of night.
    m.begin();
    m.dome(&pen(0xffffff, mat::PLAIN).part(1), 30, 12, 0.5, 1.0);
    m.end();
    // SNOWBALL: a little uneven, so that one sees it roll.
    m.begin();
    m.lump(&pen(0xf6faff, mat::PLAIN).part(1), 22, 14, 0.07, 3.0, 1.7);
    for (a, h, s) in [(0.4f32, 0.3f32, 0.20f32), (2.4, -0.4, 0.16), (4.1, 0.55, 0.14), (5.2, -0.1, 0.18)] {
        let c = (1.0 - h * h).sqrt();
        m.ball(&pen(0xdfe9f8, mat::PLAIN).at(sin(a) * c * 0.93, h * 0.93, cos(a) * c * 0.93).size(s, s, s).part(2), 9, 6);
    }
    m.end();
    crate::heroes::worm(m);
    crate::props7::make(m);
}
/// Boxes hold the places of models that are still to come.
fn fill(m: &mut Meshes, to: usize) {
    while m.nm < to {
        m.begin();
        m.cube(&pen(0xc0c0c0, mat::PLAIN).at(0.0, 0.5, 0.0).size(0.5, 0.5, 0.5));
        m.end();
    }
    let _ = ZERO;
}
