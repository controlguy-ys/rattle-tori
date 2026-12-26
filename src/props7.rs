//! Things for the plays of `play7`: a crane over a pool, a stove, pancakes, and paint.

use crate::folk3::*;
use crate::math::*;
use crate::mesh::{Meshes, mat, pen};

const HALF: f32 = PI * 0.5;

pub fn make(m: &mut Meshes) {
    let wood = pen(0xa8693c, mat::WOOD);
    let dark = pen(0x6b4128, mat::WOOD);
    let gold = pen(0xf2c14e, mat::SHELL);
    // CRANE: two posts and a rail between them, high over a pool.
    m.begin();
    for s in [-1.0f32, 1.0] {
        let x = s * 6.0;
        for z in [-1.0f32, 1.0] {
            limb(m, &wood, [x + s * 0.25, 0.0, z * 0.95], [x + s * 0.1, 2.3, z * 0.55], [x, 4.6, z * 0.12], 0.17, 0.13);
        }
        m.cube(&dark.part(1).at(x + s * 0.08, 1.5, 0.0).size(0.09, 0.10, 0.80));
        m.cube(&dark.part(1).at(x, 4.62, 0.0).size(0.22, 0.16, 0.34));
        m.lathe(&gold.part(2).at(x, 4.62, -0.42).pitch(HALF), 12, &[[0.0, 0.0], [0.30, 0.0], [0.30, 0.10], [0.0, 0.12]]);
    }
    m.cube(&wood.part(3).at(0.0, 4.55, 0.0).size(6.0, 0.12, 0.13));
    m.cube(&pen(0x8f98a8, mat::SHELL).part(4).at(0.0, 4.40, 0.0).size(5.9, 0.035, 0.09));
    for k in 0..7 {
        m.cube(&dark.part(5).at(-5.1 + 1.7 * k as f32, 4.55, 0.0).size(0.07, 0.15, 0.16));
    }
    m.end();
    // PULLEY: runs along the rail.
    m.begin();
    m.cube(&gold.part(1).at(0.0, 0.22, 0.0).size(0.34, 0.13, 0.20));
    for s in [-1.0f32, 1.0] {
        m.lathe(&dark.part(2).at(s * 0.22, 0.40, -0.13).pitch(HALF), 12, &[[0.0, 0.0], [0.15, 0.0], [0.15, 0.08], [0.0, 0.10]]);
    }
    m.ball(&pen(0xff6a5a, mat::GLOW).part(3).at(0.0, 0.40, 0.0).size(0.09, 0.09, 0.09), 10, 6);
    m.end();
    // JAW: one of three fingers, hung at its upper end.
    m.begin();
    limb(m, &pen(0xaab4c4, mat::SHELL), [0.0, 0.0, 0.10], [0.0, -0.36, 0.62], [0.0, -0.86, 0.20], 0.085, 0.055);
    ball(m, &gold.part(1), [0.0, 0.0, 0.12], [0.11, 0.11, 0.11]);
    ball(m, &pen(0xff8a6a, mat::SHELL).part(2), [0.0, -0.86, 0.20], [0.09, 0.09, 0.09]);
    m.end();
    // MAGNET: the head of the claw, with a sleepy face, because everybody here is sleepy.
    m.begin();
    let e = egg([0.0, 0.42, 0.0], [0.36, 0.26, 0.36], 0.0);
    let red = pen(0xe8604c, mat::SHELL);
    e.skin(m, &red, 18, 10);
    for s in [-1.0f32, 1.0] {
        e.shut(m, &pen(0x4a2030, mat::PLAIN).part(1), PI + s * 0.42, 0.10, [0.16, 0.07], -1.0, 0.018);
    }
    m.lathe(&gold.part(2).at(0.0, 0.64, 0.0), 12, &[[0.13, 0.0], [0.13, 0.10], [0.0, 0.12]]);
    m.lathe(&pen(0xdfe6f0, mat::SHELL).part(3).at(0.0, 0.14, 0.0), 14, &[[0.0, 0.0], [0.26, 0.0], [0.30, 0.10], [0.0, 0.12]]);
    m.end();
    // ROD: a rope or a stick, one meter long from its lower end.
    m.begin();
    m.lathe(&pen(0x4a3a34, mat::PLAIN), 6, &[[1.0, 0.0], [1.0, 1.0]]);
    m.end();
    // OVEN: a round stove with a pan on it. Its door looks along z.
    m.begin();
    m.lathe(&pen(0xe07a5a, mat::SHELL), 20, &[[0.80, 0.0], [0.90, 0.12], [0.86, 0.72], [0.74, 0.84], [0.0, 0.86]]);
    for a in [0.6f32, 2.5, 3.8, 5.7] {
        ball(m, &gold.part(1), [sin(a) * 0.72, 0.03, cos(a) * 0.72], [0.12, 0.08, 0.12]);
    }
    m.cube(&pen(0x5a3a3a, mat::SHELL).part(2).at(0.0, 0.40, 0.82).size(0.34, 0.24, 0.07));
    m.cube(&pen(0xffa040, mat::GLOW).part(3).at(0.0, 0.38, 0.88).size(0.26, 0.15, 0.03));
    for k in 0..3 {
        m.cube(&pen(0x5a3a3a, mat::SHELL).part(2).at(-0.15 + 0.15 * k as f32, 0.38, 0.91).size(0.02, 0.16, 0.02));
    }
    m.lathe(&pen(0x3a3a48, mat::SHELL).part(4).at(0.0, 0.88, 0.0), 20, &[[0.0, 0.0], [0.60, 0.0], [0.70, 0.13], [0.66, 0.13], [0.57, 0.04], [0.0, 0.04]]);
    limb(m, &dark.part(5), [0.66, 0.98, 0.0], [0.95, 1.02, 0.0], [1.30, 1.06, 0.0], 0.055, 0.075);
    limb(m, &pen(0xe07a5a, mat::SHELL).part(6), [-0.52, 0.80, -0.46], [-0.58, 1.40, -0.52], [-0.52, 1.95, -0.50], 0.13, 0.12);
    m.lathe(&gold.part(7).at(-0.52, 1.92, -0.50), 12, &[[0.20, 0.0], [0.20, 0.06], [0.03, 0.18], [0.0, 0.18]]);
    m.end();
    // PANCAKE: golden at both sides, pale around.
    m.begin();
    m.lathe(&pen(0xffe3a8, mat::PLAIN), 20, &[[0.40, 0.0], [0.50, 0.03], [0.50, 0.08], [0.40, 0.11]]);
    m.lathe(&pen(0xd9914a, mat::PLAIN).part(1), 20, &[[0.0, -0.002], [0.43, 0.004]]);
    m.lathe(&pen(0xe0994e, mat::PLAIN).part(2), 20, &[[0.43, 0.106], [0.30, 0.116], [0.0, 0.118]]);
    m.end();
    // BUTTER: on top, with syrup running down and a strawberry.
    m.begin();
    m.lathe(&pen(0xb8622a, mat::SHELL), 16, &[[0.36, 0.0], [0.34, 0.025], [0.0, 0.032]]);
    for (a, l) in [(0.4f32, 0.24f32), (1.9, 0.15), (3.1, 0.30), (4.4, 0.18), (5.5, 0.26)] {
        let (x, z) = (sin(a), cos(a));
        limb(m, &pen(0xb8622a, mat::SHELL).part(1), [x * 0.33, 0.01, z * 0.33], [x * 0.52, 0.0, z * 0.52], [x * 0.52, -l, z * 0.52], 0.05, 0.065);
    }
    m.cube(&pen(0xfff0a0, mat::PLAIN).part(2).at(0.10, 0.07, 0.04).yaw(0.5).size(0.12, 0.045, 0.12));
    ball(m, &pen(0xf0485a, mat::PLAIN).part(3), [-0.14, 0.12, -0.02], [0.115, 0.13, 0.115]);
    ball(m, &pen(0x5ab04a, mat::PLAIN).part(4), [-0.14, 0.245, -0.02], [0.09, 0.025, 0.09]);
    m.end();
    // BREAD: a slice, lying flat, in white so that it can take the color of how well it is done.
    m.begin();
    let w = pen(0xffffff, mat::PLAIN);
    m.cube(&w.at(0.0, 0.055, 0.03).size(0.30, 0.052, 0.27));
    for s in [-1.0f32, 1.0] {
        m.lathe(&w.at(s * 0.155, 0.003, -0.24), 14, &[[0.0, 0.0], [0.175, 0.0], [0.185, 0.05], [0.175, 0.104], [0.0, 0.106]]);
    }
    m.cube(&w.part(1).at(0.0, 0.110, 0.03).size(0.24, 0.006, 0.21));
    m.end();
    // STUMP_TABLE: a stump with a plate on it.
    m.begin();
    m.lathe(&wood, 14, &[[0.46, 0.0], [0.38, 0.10], [0.36, 0.44], [0.40, 0.50], [0.0, 0.52]]);
    m.lathe(&pen(0xf3ddb4, mat::WOOD).part(1).at(0.0, 0.505, 0.0), 14, &[[0.36, 0.0], [0.0, 0.02]]);
    m.lathe(&pen(0xeaf2ff, mat::SHELL).part(2).at(0.0, 0.53, 0.0), 18, &[[0.0, 0.0], [0.22, 0.0], [0.40, 0.06], [0.38, 0.07], [0.20, 0.02], [0.0, 0.02]]);
    m.end();
    // SPLAT: a drop of paint that has met the ground.
    m.begin();
    let w = pen(0xffffff, mat::PLAIN);
    m.lathe(&w, 14, &[[1.0, 0.0], [0.94, 0.020], [0.0, 0.026]]);
    for (a, r, s) in [(0.3f32, 1.02f32, 0.30f32), (1.7, 1.08, 0.22), (2.6, 0.98, 0.34), (4.1, 1.06, 0.26), (5.4, 1.10, 0.20)] {
        m.lathe(&w.at(sin(a) * r, 0.0, cos(a) * r), 8, &[[s, 0.0], [s * 0.85, 0.015], [0.0, 0.019]]);
    }
    m.end();
}
