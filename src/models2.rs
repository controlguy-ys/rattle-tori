//! The models of the second part, in the order of the numbers in `id` after `POND`.

use crate::math::*;
use crate::mesh::{Meshes, Pen, mat, pen};

/// Two dark eyes, and cheeks unless `cheek` is 0.
fn eyes(m: &mut Meshes, p: &Pen, wide: f32, y: f32, z: f32, size: f32, cheek: u32) {
    for s in [-1.0f32, 1.0] {
        m.ball(&p.ink(0x2b2434).of(mat::PLAIN).part(9).at(s * wide, y, z).size(size * 0.62, size, size * 0.4), 9, 6);
        m.ball(&p.ink(0xffffff).of(mat::GLOW).part(9).at(s * wide - size * 0.2, y + size * 0.36, z + size * 0.34).size(size * 0.2, size * 0.24, size * 0.14), 6, 4);
        if cheek != 0 {
            m.ball(&p.ink(cheek).of(mat::PLAIN).part(10).at(s * (wide + size * 1.3), y - size * 1.2, z - size * 0.5).size(size * 0.75, size * 0.42, size * 0.3), 8, 5);
        }
    }
}
fn block(m: &mut Meshes, p: &Pen, x: f32, y: f32, z: f32, a: f32, b: f32, c: f32) {
    m.cube(&p.at(x, y, z).size(a, b, c));
}

pub fn make(m: &mut Meshes) {
    let stone = pen(0xcfc6b8, mat::ROCK);
    // ---------------------------------------------------------------- snow
    for far in [false, true] {
        m.begin();
        let sides = if far { 7 } else { 13 };
        m.lathe(&pen(0x5d4a48, mat::WOOD), if far { 5 } else { 8 }, &[[0.4, -0.3], [0.25, 0.8], [0.12, 5.0]]);
        for k in 0..4 {
            let (y, r) = (1.3 + k as f32 * 1.35, 1.8 - k as f32 * 0.38);
            let q = pen(0x3c6f72, mat::LEAF).part(1 + k as u32).at(0.0, y, 0.0).yaw(k as f32);
            m.lathe(&q, sides, &[[r * 0.35, 0.25], [r, -0.1], [r * 0.94, 0.12]]);
            m.lathe(&q.ink(0xf4f9ff).of(mat::PLAIN).part(6 + k as u32), sides, &[[r * 0.98, 0.06], [r * 0.90, 0.30], [r * 0.52, 1.02], [r * 0.2, 1.78], [0.0, 2.05]]);
        }
        m.end();
    }
    // Spikes of ice.
    m.begin();
    for (k, a) in [[0.0f32, 0.0, 0.0, 2.6, 0.42], [0.55, 0.2, -0.38, 1.7, 0.30], [-0.5, 0.1, 0.42, 1.5, 0.28], [0.1, 0.5, 0.2, 1.1, 0.22]].iter().enumerate() {
        m.gem(&pen(0xa9dcf6, mat::CRYSTAL).part(k as u32).at(a[0], -0.2, a[1]).roll(a[2]), a[3], a[4]);
    }
    m.end();
    // A sheet of ice, one wide.
    m.begin();
    m.lathe(&pen(0x9fd4ea, mat::WATER), 44, &[[1.0, 0.0], [0.7, 0.0], [0.4, 0.0], [0.0, 0.0]]);
    let first = m.mesh[m.nm].v0 as usize;
    for k in first..m.nv {
        m.verts[k].n = UP;
    }
    m.end();
    // A cabin under a hood of snow.
    m.begin();
    let log = pen(0x8a5f46, mat::WOOD);
    for k in 0..6 {
        let y = 0.25 + k as f32 * 0.46;
        block(m, &log.part(k & 1), 0.0, y, 0.0, 2.3 + 0.05 * (k & 1) as f32, 0.23, 1.9);
    }
    for s in [-1.0f32, 1.0] {
        m.cube(&pen(0x6e4a3a, mat::WOOD).part(2).at(s * 1.35, 3.55, 0.0).roll(-s * 0.72).size(1.95, 0.12, 2.4));
        m.lump(&pen(0xf6faff, mat::PLAIN).part(3).at(s * 1.35, 3.78, 0.0).roll(-s * 0.72).size(2.05, 0.26, 2.55), 16, 8, 0.12, 1.4, 3.0 + s);
    }
    m.lathe(&log.part(1).at(0.0, 2.75, 1.86).pitch(1.5708), 3, &[[2.35, 0.0], [0.0, 0.02]]);
    m.dome(&pen(0x5d86b8, mat::WOOD).part(4).at(0.0, 0.9, 1.84).size(0.62, 1.0, 0.2), 12, 7, 0.0, 1.0);
    for s in [-1.0f32, 1.0] {
        let q = pen(0xffd27a, mat::GLOW).part(5).at(s * 1.5, 1.6, 1.9);
        block(m, &q, 0.0, 0.0, 0.0, 0.4, 0.4, 0.06);
        block(m, &q.ink(0xf6faff).of(mat::PLAIN).part(6), 0.0, 0.0, 0.08, 0.04, 0.42, 0.03);
        block(m, &q.ink(0xf6faff).of(mat::PLAIN).part(6), 0.0, 0.0, 0.08, 0.42, 0.04, 0.03);
        block(m, &q.ink(0xf6faff).of(mat::PLAIN).part(6), 0.0, -0.46, 0.1, 0.5, 0.07, 0.14);
    }
    m.lathe(&pen(0x9c8b8b, mat::ROCK).part(7).at(1.3, 3.4, -1.0), 8, &[[0.36, 0.0], [0.34, 1.7], [0.46, 1.75], [0.46, 1.95], [0.0, 2.02]]);
    m.end();
    crate::heroes::snowman(m);
    // A campfire without its flame.
    m.begin();
    for k in 0..8 {
        let a = k as f32 * 0.785;
        m.lump(&pen(0x8d889a, mat::ROCK).part(k & 3).at(sin(a) * 0.72, 0.06, cos(a) * 0.72).size(0.22, 0.18, 0.22), 8, 5, 0.4, 1.6, k as f32);
    }
    for k in 0..4 {
        let a = k as f32 * 1.57 + 0.4;
        m.lathe(&pen(0x6b4636, mat::WOOD).part(4 + k).at(sin(a) * 0.5, 0.05, cos(a) * 0.5).yaw(a + PI).pitch(0.95), 6, &[[0.09, 0.0], [0.08, 0.8], [0.0, 0.82]]);
    }
    m.end();
    // Rails, eight long, along x.
    m.begin();
    for k in 0..8 {
        block(m, &pen(0x6b4a3a, mat::WOOD), k as f32 - 3.5, 0.02, 0.0, 0.16, 0.07, 1.15);
    }
    for s in [-1.0f32, 1.0] {
        block(m, &pen(0xffe9b0, mat::GLOW).part(1), 0.0, 0.15, s * 0.78, 4.0, 0.05, 0.06);
    }
    m.end();
    // The star train's engine, its nose towards +z.
    m.begin();
    let blue = pen(0x35548f, mat::SHELL);
    let gold = pen(0xe8bd5a, mat::SHELL);
    m.lathe(&blue.at(0.0, 1.75, -0.6).pitch(1.5708), 20, &[[0.0, -0.2], [1.02, -0.2], [1.05, 0.0], [1.05, 2.9], [0.98, 3.1], [0.0, 3.14]]);
    for z in [0.3f32, 1.3, 2.2] {
        m.torus(&gold.part(1).at(0.0, 1.75, z - 0.6).pitch(1.5708), 1.07, 0.05, 22, 5);
    }
    m.lathe(&gold.part(2).at(0.0, 2.6, 1.9), 12, &[[0.24, 0.0], [0.2, 0.7], [0.36, 1.1], [0.36, 1.22], [0.0, 1.0]]);
    m.ball(&pen(0xffe39a, mat::LAMP).part(3).at(0.0, 1.95, 2.62).size(0.34, 0.34, 0.2), 14, 8);
    m.torus(&gold.part(3).at(0.0, 1.95, 2.58).pitch(1.5708), 0.36, 0.07, 16, 5);
    block(m, &blue.part(4), 0.0, 2.0, -1.8, 1.2, 1.25, 1.0);
    block(m, &gold.part(5), 0.0, 3.36, -1.8, 1.4, 0.12, 1.25);
    for s in [-1.0f32, 1.0] {
        block(m, &pen(0xffd98c, mat::GLOW).part(6), s * 1.19, 2.45, -1.8, 0.04, 0.42, 0.55);
        for z in [-1.7f32, -0.3, 1.1, 2.1] {
            m.lathe(&pen(0x2b3350, mat::SHELL).part(7).at(s * 0.86, 0.66, z).roll(-s * 1.5708), 14, &[[0.5, 0.0], [0.5, 0.18], [0.36, 0.2], [0.12, 0.2], [0.1, 0.27], [0.0, 0.27]]);
        }
        block(m, &gold.part(8), s * 1.12, 0.66, 0.2, 0.05, 0.07, 1.5);
    }
    block(m, &pen(0x2b3350, mat::SHELL).part(9), 0.0, 1.0, 0.0, 1.0, 0.18, 2.8);
    m.lathe(&gold.part(10).at(0.0, 0.42, 2.7).yaw(0.785), 4, &[[1.1, -0.2], [0.9, 0.2], [0.45, 0.75]]);
    m.end();
    // A car, whose flat roof is at 3.4.
    m.begin();
    block(m, &pen(0x7a3f5c, mat::SHELL), 0.0, 1.95, 0.0, 1.2, 0.95, 3.4);
    block(m, &gold.part(1), 0.0, 1.05, 0.0, 1.24, 0.07, 3.45);
    block(m, &pen(0x35548f, mat::SHELL).part(2), 0.0, 3.15, 0.0, 1.42, 0.25, 3.65);
    for s in [-1.0f32, 1.0] {
        for k in 0..4 {
            block(m, &pen(0xffd98c, mat::GLOW).part(3), s * 1.19, 2.2, -2.4 + k as f32 * 1.6, 0.04, 0.42, 0.52);
        }
        for z in [-2.3f32, -1.2, 1.2, 2.3] {
            m.lathe(&pen(0x2b3350, mat::SHELL).part(4).at(s * 0.86, 0.5, z).roll(-s * 1.5708), 12, &[[0.42, 0.0], [0.42, 0.16], [0.1, 0.2], [0.0, 0.24]]);
        }
    }
    block(m, &pen(0x2b3350, mat::SHELL).part(5), 0.0, 0.85, 0.0, 1.0, 0.14, 3.3);
    m.end();
    // The roof and clock of a station.
    m.begin();
    for x in [-3.6f32, 0.0, 3.6] {
        m.lathe(&pen(0x3f6f7c, mat::SHELL).at(x, 0.0, 0.0), 8, &[[0.3, -0.3], [0.3, 0.2], [0.14, 0.4], [0.12, 3.2], [0.4, 3.6]]);
    }
    for s in [-1.0f32, 1.0] {
        m.cube(&pen(0xc4604e, mat::PLAIN).part(1).at(0.0, 3.86, s * 1.0).pitch(s * 0.34).size(5.2, 0.09, 1.15));
    }
    m.lathe(&gold.part(2).at(0.0, 4.9, 0.0).pitch(1.5708), 18, &[[0.0, -0.18], [0.66, -0.16], [0.7, 0.0], [0.66, 0.16], [0.0, 0.18]]);
    m.lathe(&pen(0xfff8e6, mat::PLAIN).part(3).at(0.0, 4.9, 0.17).pitch(1.5708), 18, &[[0.56, 0.0], [0.0, 0.03]]);
    block(m, &pen(0x2b2434, mat::PLAIN).part(4), 0.0, 5.08, 0.22, 0.03, 0.2, 0.02);
    block(m, &pen(0x2b2434, mat::PLAIN).part(4), 0.13, 4.9, 0.22, 0.14, 0.03, 0.02);
    m.end();
    // Star coal.
    m.begin();
    m.gem(&pen(0x3d3560, mat::CRYSTAL).at(0.0, -0.2, 0.0), 0.72, 0.3);
    m.gem(&pen(0xffb45c, mat::GLOW).part(1).at(0.12, -0.1, 0.12).roll(-0.5), 0.5, 0.13);
    m.end();
    // A heap of letters.
    m.begin();
    for k in 0..34 {
        let a = k as f32 * 2.4;
        let r = 1.25 * (1.0 - (k as f32 / 34.0) * 0.85) * (0.4 + 0.6 * unit(hash2(k, 5)));
        let y = 0.06 + 1.05 * (k as f32 / 34.0) * (1.0 - 0.25 * r);
        let q = pen(if k % 5 == 0 { 0xdcebf8 } else { 0xfff6e2 }, mat::PLAIN).part(k as u32 % 7).at(sin(a) * r, y, cos(a) * r).yaw(a * 1.7).pitch(1.35 + 0.25 * sin(a));
        block(m, &q, 0.0, 0.0, 0.0, 0.28, 0.19, 0.02);
        m.ball(&q.ink(0xe5484d).part(8).at(0.0, 0.0, 0.025).size(0.045, 0.045, 0.02), 6, 4);
    }
    m.end();
    // ---------------------------------------------------------------- desert
    m.begin();
    let green = pen(0x5f9e5c, mat::LEAF);
    m.lathe(&green, 11, &[[0.4, -0.3], [0.46, 0.6], [0.46, 2.6], [0.34, 3.1], [0.0, 3.3]]);
    for s in [-1.0f32, 1.0] {
        let y = if s < 0.0 { 1.2 } else { 1.7 };
        m.lathe(&green.part(1).at(s * 0.3, y, 0.0).roll(-s * 1.4), 9, &[[0.26, 0.0], [0.26, 0.6], [0.0, 0.8]]);
        m.lathe(&green.part(2).at(s * 0.92, y + 0.02, 0.0), 9, &[[0.0, -0.2], [0.26, 0.0], [0.25, 0.9], [0.0, 1.15]]);
    }
    m.ball(&pen(0xff8fb0, mat::PLAIN).part(3).at(0.0, 3.32, 0.0).size(0.2, 0.14, 0.2), 9, 5);
    m.end();
    // A palm.
    m.begin();
    for k in 0..6 {
        let t = k as f32;
        m.lathe(&pen(0xa87c54, mat::WOOD).part(k & 1).at(0.05 * t * t, t * 0.78, 0.0).roll(-0.03 * t), 8, &[[0.27 - 0.02 * t, -0.1], [0.22 - 0.02 * t, 0.7], [0.26 - 0.02 * t, 0.84]]);
    }
    for k in 0..8 {
        let a = k as f32 * 0.785;
        let q = pen(if k % 2 == 0 { 0x4f9a4c } else { 0x74b85a }, mat::LEAF).part(2 + k % 5).at(1.3, 4.75, 0.0).yaw(a);
        for j in 0..3 {
            let t = j as f32;
            m.lump(&q.at(0.0, 0.18 - 0.26 * t * t, 0.55 + t * 0.72).pitch(0.05 + 0.38 * t).size(0.34 - 0.07 * t, 0.06, 0.52), 8, 5, 0.1, 1.0, t);
        }
    }
    for s in [-1.0f32, 1.0] {
        m.ball(&pen(0x8c5a38, mat::WOOD).part(8).at(1.3 + s * 0.2, 4.5, 0.12).size(0.17, 0.19, 0.17), 8, 6);
    }
    m.end();
    // The ribs of something large.
    m.begin();
    let bone = pen(0xf2e8d2, mat::PLAIN);
    for k in 0..5 {
        for s in [-1.0f32, 1.0] {
            m.torus(&bone.part(k & 3).at(s * 0.1, -0.2, k as f32 * 1.25 - 2.5).yaw(1.5708).pitch(1.5708).size(1.0, 1.0, 1.0), 1.7 - 0.12 * abs(k as f32 - 2.0) * 2.0, 0.1, 20, 5);
        }
    }
    m.end();
    // A square pillar with a band of blue.
    m.begin();
    let sand = pen(0xdcb27c, mat::ROCK);
    block(m, &sand, 0.0, 0.1, 0.0, 0.95, 0.4, 0.95);
    m.lathe(&sand.part(1).yaw(0.785), 4, &[[0.98, 0.4], [0.88, 4.6]]);
    block(m, &pen(0x3f8fa8, mat::PLAIN).part(2), 0.0, 4.0, 0.0, 0.70, 0.16, 0.70);
    block(m, &sand.part(3), 0.0, 4.85, 0.0, 0.92, 0.28, 0.92);
    m.end();
    // An hourglass as tall as a person.
    m.begin();
    for y in [0.0f32, 2.3] {
        m.lathe(&gold.at(0.0, y, 0.0), 14, &[[0.0, 0.0], [0.8, 0.02], [0.84, 0.12], [0.8, 0.24], [0.0, 0.26]]);
    }
    for k in 0..3 {
        let a = k as f32 * 2.094;
        m.lathe(&gold.part(1).at(sin(a) * 0.68, 0.2, cos(a) * 0.68), 6, &[[0.06, 0.0], [0.05, 2.15]]);
    }
    m.lathe(&pen(0xbfe9f5, mat::CRYSTAL).part(2), 16, &[[0.5, 0.26], [0.56, 0.5], [0.4, 0.95], [0.07, 1.28], [0.4, 1.6], [0.56, 2.05], [0.5, 2.3]]);
    m.lathe(&pen(0xffc95c, mat::GLOW).part(3), 14, &[[0.58, 0.27], [0.5, 0.62], [0.0, 0.95]]);
    m.end();
    // Shelves of books.
    m.begin();
    let wood = pen(0x7a5238, mat::WOOD);
    for s in [-1.0f32, 1.0] {
        block(m, &wood, s * 1.5, 1.8, 0.0, 0.09, 1.8, 0.4);
    }
    for r in 0..5 {
        block(m, &wood.part(1), 0.0, 0.06 + r as f32 * 0.86, 0.0, 1.5, 0.05, 0.4);
        if r < 4 {
            for b in 0..12 {
                let h = hash2(b, r * 7 + 3);
                let (t, w) = (0.24 + 0.12 * unit(h), 0.085 + 0.03 * unit(h >> 7));
                let c = [0xb8483c, 0x3f6f9a, 0xd9a441, 0x4f8a5c, 0x7a4a8c, 0xe6d3b0][(h >> 13) as usize % 6];
                if h & 7 != 0 {
                    block(m, &pen(c, mat::PLAIN).part(2 + b as u32 % 5), b as f32 * 0.235 - 1.3, 0.12 + r as f32 * 0.86 + t, 0.05, w, t, 0.26);
                }
            }
        }
    }
    m.end();
    // An obelisk with a star.
    m.begin();
    m.lathe(&sand.yaw(0.785), 4, &[[1.5, -0.4], [1.5, 0.3], [1.0, 0.32], [0.62, 6.4], [0.0, 7.3]]);
    m.ball(&pen(0xffd98c, mat::GLOW).part(1).at(0.0, 7.2, 0.0).size(0.22, 0.3, 0.22), 9, 6);
    m.end();
    // A striped tent.
    m.begin();
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let c = if k % 2 == 0 { 0xf6ead3 } else { 0xd9604f };
        let first = m.nv as u32;
        let p = pen(c, mat::CLOTH).part(k & 1);
        for r in 0..6 {
            let t = r as f32 / 5.0;
            let rad = 2.5 * (1.0 - t) * (1.0 - 0.35 * sin(t * PI) * 0.6) + 0.02;
            for s in 0..2 {
                let q = a + s as f32 / 12.0 * TAU;
                m.vert(&p, v3(sin(q) * rad, t * 3.6 - 0.1, cos(q) * rad), v3(sin(q), 0.6, cos(q)), t, s as f32, p.c);
            }
        }
        if k != 0 {
            m.grid(first, 6, 2);
        }
    }
    m.lathe(&pen(0x7a5642, mat::WOOD).part(3), 6, &[[0.07, 0.0], [0.05, 4.1], [0.0, 4.2]]);
    let k = m.end();
    m.mesh[k].two = 1;
    // A jar.
    m.begin();
    m.lathe(&pen(0xc9744c, mat::PLAIN), 13, &[[0.24, 0.0], [0.42, 0.3], [0.44, 0.62], [0.24, 0.95], [0.2, 1.05], [0.3, 1.14], [0.18, 1.1]]);
    m.torus(&pen(0x3f8fa8, mat::PLAIN).part(1).at(0.0, 0.62, 0.0), 0.44, 0.04, 16, 5);
    m.end();
    // A slab of sandstone whose top is at the origin; and the same as it is when time runs the other way.
    for c in [0xe0b985, 0x8fd6e6] {
        m.begin();
        m.lathe(&pen(c, if c == 0xe0b985 { mat::ROCK } else { mat::CRYSTAL }), 8, &[[0.0, -0.8], [0.7, -0.6], [0.95, -0.3], [1.0, -0.06], [0.95, 0.0], [0.0, 0.0]]);
        m.torus(&gold.part(1).size(1.0, 0.3, 1.0), 0.62, 0.05, 16, 5);
        m.end();
    }
    // ---------------------------------------------------------------- haunted wood
    for far in [false, true] {
        m.begin();
        let bark = pen(0x453a4c, mat::WOOD);
        m.lathe(&bark, if far { 5 } else { 9 }, &[[0.72, -0.3], [0.42, 0.3], [0.32, 1.4], [0.27, 2.8], [0.12, 4.6], [0.0, 5.6]]);
        for k in 0..if far { 4 } else { 8 } {
            let a = k as f32 * 2.3;
            let y = 1.9 + k as f32 * 0.42;
            let q = bark.part(1 + k % 3).at(0.0, y, 0.0).yaw(a).pitch(0.95);
            m.lathe(&q, 5, &[[0.14, 0.0], [0.09, 1.0], [0.05, 1.7]]);
            m.lathe(&q.at(0.0, 1.6, 0.0).pitch(-0.9), 4, &[[0.055, 0.0], [0.0, 1.0]]);
            if !far {
                m.lathe(&q.at(0.0, 1.0, 0.0).roll(0.8), 4, &[[0.05, 0.0], [0.0, 0.8]]);
            }
        }
        if !far {
            for s in [-1.0f32, 1.0] {
                m.ball(&pen(0x1a1424, mat::PLAIN).part(5).at(s * 0.13, 1.5, 0.28).roll(s * 0.4).size(0.07, 0.11, 0.05), 8, 5);
            }
            m.ball(&pen(0x1a1424, mat::PLAIN).part(5).at(0.0, 1.18, 0.3).size(0.12, 0.07, 0.05), 8, 5);
        }
        m.end();
    }
    // Pumpkins: one that grins and one that frowns.
    for grin in [true, false] {
        m.begin();
        for k in 0..8 {
            let a = k as f32 * 0.785;
            m.ball(&pen(0xf08a2c, mat::PLAIN).part(k & 1).at(sin(a) * 0.32, 0.5, cos(a) * 0.32).yaw(a).size(0.26, 0.5, 0.34), 10, 8);
        }
        m.lathe(&pen(0x5f7a3c, mat::WOOD).part(2).at(0.0, 0.92, 0.0).pitch(-0.25), 7, &[[0.13, 0.0], [0.07, 0.14], [0.06, 0.34], [0.0, 0.36]]);
        let fire = pen(0xffd45a, mat::GLOW).part(3);
        for s in [-1.0f32, 1.0] {
            m.lathe(&fire.at(s * 0.2, 0.56, 0.60).yaw(s * 0.3).pitch(1.5708), 3, &[[0.13, 0.0], [0.0, 0.05]]);
        }
        for k in -3..4 {
            let x = k as f32 * 0.085;
            let y = if grin { 0.27 + x * x * 1.7 } else { 0.40 - x * x * 1.7 };
            m.cube(&fire.at(x, y, 0.655 - x * x * 0.6).roll(if k & 1 == 0 { 0.3 } else { -0.3 }).size(0.055, 0.05, 0.03));
        }
        m.end();
    }
    // A stone with a letter carved on it.
    m.begin();
    m.cube(&pen(0x8f8a9c, mat::ROCK).at(0.0, 0.5, 0.0).size(0.5, 0.6, 0.14));
    m.lathe(&pen(0x8f8a9c, mat::ROCK).at(0.0, 1.1, -0.14).pitch(1.5708), 16, &[[0.0, 0.0], [0.5, 0.0], [0.5, 0.28], [0.0, 0.28]]);
    block(m, &pen(0xe8e2f0, mat::PLAIN).part(1), 0.0, 0.95, 0.15, 0.2, 0.13, 0.015);
    m.ball(&pen(0x9a3f4a, mat::PLAIN).part(2).at(0.0, 0.95, 0.17).size(0.04, 0.04, 0.02), 7, 4);
    m.end();
    // A crooked house.
    m.begin();
    let wall = pen(0x5b4a70, mat::PLAIN);
    m.lathe(&wall.yaw(0.785), 4, &[[3.6, -0.6], [3.4, 0.4], [3.1, 3.4], [3.5, 3.7]]);
    m.lathe(&pen(0x322844, mat::WOOD).part(1).yaw(0.785), 4, &[[4.2, 3.5], [3.0, 4.6], [1.0, 6.6], [0.4, 8.4], [0.0, 9.4]]);
    m.lathe(&wall.part(2).at(2.3, 0.0, 1.6).roll(-0.06), 9, &[[1.2, -0.4], [1.05, 0.4], [0.95, 5.0], [1.2, 5.3]]);
    m.lathe(&pen(0x322844, mat::WOOD).part(3).at(2.6, 5.2, 1.6).roll(-0.06), 9, &[[1.5, 0.0], [0.7, 1.3], [0.2, 2.8], [0.0, 3.6]]);
    m.dome(&pen(0x2a1f38, mat::WOOD).part(4).at(-0.3, 1.0, 2.42).size(0.75, 1.15, 0.2), 12, 7, 0.0, 1.0);
    for (x, y, z) in [(-1.7f32, 2.0f32, 2.36f32), (1.0, 2.2, 2.36), (2.35, 3.4, 2.52), (0.0, 4.9, 1.95)] {
        m.ball(&pen(0xffc24a, mat::GLOW).part(5).at(x, y, z).size(0.36, 0.46, 0.12), 10, 6);
        block(m, &pen(0x2a1f38, mat::WOOD).part(6), x, y, z + 0.1, 0.035, 0.46, 0.04);
        block(m, &pen(0x2a1f38, mat::WOOD).part(6), x, y, z + 0.1, 0.36, 0.035, 0.04);
    }
    m.end();
    // A lamp on a crooked pole; its light hangs at 2.2, 0.7 in front.
    m.begin();
    let iron = pen(0x3a3348, mat::SHELL);
    m.lathe(&iron, 7, &[[0.24, -0.3], [0.2, 0.15], [0.08, 0.3], [0.06, 2.5]]);
    m.torus(&iron.part(1).at(0.0, 2.5, 0.35).yaw(1.5708).pitch(1.5708), 0.35, 0.05, 16, 5);
    m.ball(&pen(0xffb84a, mat::LAMP).part(2).at(0.0, 2.2, 0.7).size(0.2, 0.25, 0.2), 11, 7);
    m.lathe(&iron.part(3).at(0.0, 2.4, 0.7), 8, &[[0.28, 0.0], [0.12, 0.16], [0.0, 0.24]]);
    m.end();
    crate::heroes::ghost(m);
    // A tile of the dance floor, one wide.
    m.begin();
    block(m, &pen(0xffffff, mat::GLOW), 0.0, 0.0, 0.0, 0.94, 0.06, 0.94);
    m.end();
    // ---------------------------------------------------------------- deep water
    for c in [0xff7f8a, 0xffb46a, 0xb07af0] {
        m.begin();
        let p = pen(c, mat::PLAIN);
        for k in 0..6 {
            let a = k as f32 * 1.05;
            let q = p.part(k & 3).yaw(a).pitch(0.35 + 0.1 * (k & 1) as f32);
            m.lathe(&q, 7, &[[0.24, -0.2], [0.17, 0.8], [0.19, 1.3], [0.0, 1.5]]);
            m.lathe(&q.at(0.0, 0.8, 0.0).roll(0.7), 6, &[[0.12, 0.0], [0.13, 0.7], [0.0, 0.85]]);
            m.lathe(&q.at(0.0, 1.0, 0.0).pitch(0.8), 6, &[[0.11, 0.0], [0.12, 0.6], [0.0, 0.75]]);
        }
        m.end();
    }
    // Kelp.
    m.begin();
    for k in 0..5 {
        let a = k as f32 * 1.3;
        for j in 0..7 {
            let t = j as f32;
            let q = pen(if k & 1 == 0 { 0x3f9a6c } else { 0x5fb87a }, mat::LEAF).part(k & 3).at(sin(a) * 0.35 + 0.18 * sin(t * 0.9 + a), t * 0.85, cos(a) * 0.35 + 0.14 * cos(t * 0.8 + a)).yaw(a + t * 0.6);
            m.lump(&q.at(0.0, 0.4, 0.0).size(0.2 - 0.018 * t, 0.55, 0.045), 7, 5, 0.1, 1.0, t);
        }
    }
    m.end();
    // A clam with a pearl.
    m.begin();
    let pink = pen(0xf0b0c4, mat::SHELL);
    m.dome(&pink.at(0.0, 0.35, 0.0).size(0.9, 0.5, 0.75), 16, 5, 0.0, 0.5);
    m.dome(&pink.part(1).at(0.0, 0.5, -0.55).pitch(-0.75).at(0.0, 0.0, 0.6).size(0.9, 0.5, 0.75), 16, 5, 0.5, 1.0);
    m.ball(&pen(0xfff6e8, mat::GLOW).part(2).at(0.0, 0.5, 0.15).size(0.24, 0.24, 0.24), 12, 8);
    let k = m.end();
    m.mesh[k].two = 1;
    // Half of a ship.
    m.begin();
    {
        let hull = pen(0x6b4f44, mat::WOOD);
        for s in [-1.0f32, 1.0] {
            for r in 0..6 {
                for k in 0..7 {
                    if (r + k * 3) % 11 == 7 {
                        continue;
                    }
                    let (z, y) = (k as f32 * 2.0 - 6.0, r as f32 * 0.72);
                    let w = 1.1 + y * 0.42 - (z * 0.12) * (z * 0.12) * 1.2;
                    m.cube(&hull.part(r & 1).at(s * w, y + 0.2, z).roll(-s * 0.38).size(0.1, 0.38, 1.02));
                }
            }
        }
        block(m, &hull.part(2), 0.0, 3.0, -1.0, 2.0, 0.08, 4.6);
        m.lathe(&hull.part(3).at(0.0, 0.2, -1.0).roll(0.12), 8, &[[0.3, 0.0], [0.24, 5.0], [0.18, 8.6], [0.0, 8.7]]);
        m.cube(&hull.part(4).at(-0.8, 6.8, -1.0).roll(0.12).size(2.4, 0.1, 0.1));
        m.cube(&pen(0xb9b0a0, mat::CLOTH).part(5).at(-0.5, 5.6, -0.95).roll(0.12).size(1.9, 1.1, 0.03));
    }
    m.end();
    // A jellyfish that glows.
    m.begin();
    m.dome(&pen(0x9ff0ff, mat::GLOW).size(0.7, 0.62, 0.7), 16, 7, 0.48, 1.0);
    m.dome(&pen(0xffc2ee, mat::GLOW).part(1).at(0.0, 0.02, 0.0).size(0.66, 0.2, 0.66), 16, 4, 0.0, 0.5);
    for k in 0..6 {
        let a = k as f32 * 1.047;
        for j in 0..4 {
            let t = j as f32;
            m.lathe(&pen(0xc6f6ff, mat::GLOW).part(2 + k % 2).at(sin(a) * 0.4 + 0.08 * sin(t * 1.7 + a), -0.12 - 0.4 * t, cos(a) * 0.4 + 0.08 * cos(t * 1.7 + a)), 5, &[[0.03, -0.4], [0.045, 0.0]]);
        }
    }
    m.end();
    // The eye of the deep, one wide, looking along +z.
    m.begin();
    m.ball(&pen(0xe9e4c8, mat::SHELL), 26, 16);
    m.dome(&pen(0xf0a030, mat::GLOW).part(1).pitch(1.5708).size(1.02, 1.02, 1.02), 26, 6, 0.74, 1.0);
    m.ball(&pen(0x120a18, mat::PLAIN).part(2).at(0.0, 0.0, 0.93).size(0.13, 0.46, 0.14), 14, 9);
    m.end();
    // Its lid.
    m.begin();
    m.dome(&pen(0x1c2a3c, mat::SHELL).size(1.12, 1.12, 1.12), 26, 9, 0.5, 1.0);
    let k = m.end();
    m.mesh[k].two = 1;
    // ---------------------------------------------------------------- city
    // Blocks one wide and one high, from the ground up.
    for c in [0x565d7c, 0x6b5670, 0x4a6472] {
        m.begin();
        m.cube(&pen(c, mat::WALL).at(0.0, 0.5, 0.0).size(1.0, 0.5, 1.0));
        for (y, h) in [(0.985f32, 0.022f32), (0.012, 0.02)] {
            m.cube(&pen(0x3c4260, mat::PLAIN).part(1).at(0.0, y, 0.0).size(1.03, h, 1.03));
        }
        m.end();
    }
    // A street lamp, whose light is at 4.1.
    m.begin();
    m.lathe(&iron.ink(0x2f3850), 8, &[[0.26, -0.3], [0.26, 0.2], [0.1, 0.4], [0.075, 3.7]]);
    m.torus(&iron.ink(0x2f3850).part(1).at(0.0, 3.7, 0.0), 0.2, 0.05, 12, 5);
    m.ball(&pen(0xffd98c, mat::LAMP).part(2).at(0.0, 4.1, 0.0).size(0.32, 0.36, 0.32), 13, 8);
    m.lathe(&iron.ink(0x2f3850).part(3).at(0.0, 4.36, 0.0), 10, &[[0.4, 0.0], [0.14, 0.22], [0.0, 0.42]]);
    m.end();
    // A vending machine.
    m.begin();
    block(m, &pen(0xd9504f, mat::SHELL), 0.0, 1.0, 0.0, 0.55, 1.0, 0.42);
    block(m, &pen(0xcdf3ff, mat::GLOW).part(1), 0.0, 1.35, 0.42, 0.44, 0.48, 0.02);
    for r in 0..2 {
        for k in 0..4 {
            m.lathe(&pen([0xf2c14e, 0x5fbf7a, 0xe5484d, 0x6a8ff0][(r + k) as usize % 4], mat::PLAIN).part(2).at(k as f32 * 0.21 - 0.315, 1.02 + r as f32 * 0.44, 0.46), 7, &[[0.06, 0.0], [0.065, 0.26], [0.0, 0.28]]);
        }
    }
    block(m, &pen(0x2b2434, mat::PLAIN).part(3), 0.0, 0.45, 0.42, 0.4, 0.14, 0.02);
    m.end();
    // Pipes that steam.
    m.begin();
    for (x, h) in [(-0.4f32, 1.8f32), (0.0, 1.2), (0.42, 2.3)] {
        m.lathe(&pen(0x7f8796, mat::SHELL).part((h * 10.0) as i32 as u32 & 3).at(x, 0.0, 0.0), 10, &[[0.2, -0.2], [0.17, 0.1], [0.17, h], [0.24, h + 0.05], [0.24, h + 0.2], [0.1, h + 0.2]]);
    }
    m.end();
    // The radio mast, 46 tall.
    m.begin();
    {
        let steel = pen(0x8c4048, mat::SHELL);
        for k in 0..4 {
            let a = k as f32 * 1.5708 + 0.785;
            let (x, z) = (sin(a), cos(a));
            for j in 0..11 {
                let (y, r, q) = (j as f32 * 4.0, 5.6 * (1.0 - j as f32 * 0.085), 5.6 * (1.0 - (j + 1) as f32 * 0.085));
                let d = v3(x * (q - r), 4.0, z * (q - r));
                m.lathe(&steel.ink(if j & 1 == 0 { 0xa8464c } else { 0xe8e0d8 }).at(x * r, y, z * r).then(d), 6, &[[0.22, 0.0], [0.2, d.len()]]);
            }
        }
        for j in 1..11 {
            let r = 5.6 * (1.0 - j as f32 * 0.085) * 0.7071;
            for k in 0..4 {
                m.cube(&steel.part(1).at(0.0, j as f32 * 4.0, 0.0).yaw(k as f32 * 1.5708).at(0.0, 0.0, r).size(r, 0.1, 0.1));
            }
        }
        m.lathe(&steel.part(2).at(0.0, 44.0, 0.0), 6, &[[0.2, 0.0], [0.06, 7.0]]);
        m.ball(&pen(0xff5a5a, mat::GLOW).part(3).at(0.0, 51.0, 0.0).size(0.35, 0.35, 0.35), 9, 6);
    }
    m.end();
    // An umbrella, held at the origin.
    m.begin();
    m.dome(&pen(0xf2c14e, mat::CLOTH).at(0.0, 0.62, 0.0).size(0.72, 0.42, 0.72), 16, 5, 0.52, 1.0);
    m.lathe(&pen(0x6b4636, mat::WOOD).part(1), 6, &[[0.022, -0.25], [0.022, 1.02], [0.0, 1.14]]);
    m.torus(&pen(0x6b4636, mat::WOOD).part(1).at(0.07, -0.25, 0.0).pitch(1.5708), 0.07, 0.022, 12, 5);
    let k = m.end();
    m.mesh[k].two = 1;
    // A glowing board.
    m.begin();
    block(m, &pen(0x20243c, mat::PLAIN), 0.0, 0.0, 0.0, 1.25, 0.52, 0.09);
    for k in 0..4 {
        let (x, y) = if k < 2 { (0.0, if k == 0 { 0.44 } else { -0.44 }) } else { (if k == 2 { 1.16 } else { -1.16 }, 0.0) };
        block(m, &pen(0xffffff, mat::GLOW).part(1), x, y, 0.1, if k < 2 { 1.16 } else { 0.035 }, if k < 2 { 0.035 } else { 0.44 }, 0.02);
    }
    for k in 0..5 {
        block(m, &pen(0xffffff, mat::GLOW).part(1), k as f32 * 0.38 - 0.76, 0.05 * (k % 2) as f32, 0.1, 0.11, 0.22 - 0.05 * (k % 3) as f32, 0.02);
    }
    m.end();
    // A heap of scrap.
    m.begin();
    m.lump(&pen(0x7c7f8e, mat::ROCK).at(0.0, 0.4, 0.0).size(1.9, 1.0, 1.6), 14, 8, 0.6, 1.8, 5.0);
    for k in 0..12 {
        let a = k as f32 * 2.1;
        let r = 1.0 + 0.4 * sin(a * 1.7);
        let c = [0x9a6a4c, 0x6f7f94, 0xc4604e, 0xd9a441][k % 4];
        let q = pen(c, mat::SHELL).part(1 + k as u32 % 6).at(sin(a) * r, 0.75 + 0.25 * cos(a * 2.0), cos(a) * r).yaw(a).pitch(a * 0.4);
        if k % 3 == 0 { m.torus(&q, 0.34, 0.09, 12, 5) } else if k % 3 == 1 { m.cube(&q.size(0.3, 0.2, 0.26)) } else { m.lathe(&q, 7, &[[0.12, -0.5], [0.12, 0.5], [0.2, 0.5], [0.0, 0.56]]) }
    }
    m.end();
    // A bus stop: a roof, a bench and a sign.
    m.begin();
    for s in [-1.0f32, 1.0] {
        block(m, &iron.ink(0x4a6a86), s * 1.7, 1.25, -0.5, 0.06, 1.3, 0.06);
    }
    m.cube(&pen(0x6fb0c4, mat::SHELL).part(1).at(0.0, 2.6, 0.0).pitch(-0.12).size(2.0, 0.06, 0.95));
    block(m, &pen(0xc4935f, mat::WOOD).part(2), 0.0, 0.5, -0.25, 1.3, 0.06, 0.3);
    for s in [-1.0f32, 1.0] {
        block(m, &iron.ink(0x4a6a86).part(3), s * 1.0, 0.24, -0.25, 0.06, 0.24, 0.22);
    }
    m.lathe(&iron.ink(0x4a6a86).part(4).at(2.3, 0.0, 0.3), 6, &[[0.05, 0.0], [0.05, 2.4]]);
    m.lathe(&pen(0xf2c14e, mat::SHELL).part(5).at(2.3, 2.5, 0.27).pitch(1.5708), 14, &[[0.0, 0.0], [0.36, 0.0], [0.36, 0.06], [0.0, 0.06]]);
    m.end();
    // A plate that carries people, whose top is at the origin.
    m.begin();
    m.cube(&pen(0x6f7a92, mat::SHELL).at(0.0, -0.13, 0.0).size(1.0, 0.13, 1.0));
    for k in 0..4 {
        m.cube(&pen(0xffc24a, mat::GLOW).part(1).yaw(k as f32 * 1.5708).at(0.0, -0.05, 0.97).size(0.9, 0.05, 0.05));
    }
    m.end();
    // ---------------------------------------------------------------- people
    crate::heroes::penguin(m);
    crate::heroes::fennec(m);
    crate::heroes::scrapbot(m);
    crate::heroes::conductor(m);
    crate::heroes::chestnut(m);
    crate::heroes::coat(m);
    // A dish that listens.
    m.begin();
    m.lathe(&iron.ink(0x7f8796), 8, &[[0.4, -0.2], [0.3, 0.2], [0.1, 0.4], [0.1, 1.5]]);
    m.dome(&pen(0xe8edf4, mat::SHELL).part(1).at(0.0, 2.2, 0.3).pitch(1.1).size(1.2, 0.75, 1.2), 20, 5, 0.0, 0.42);
    m.lathe(&gold.part(2).at(0.0, 1.8, 0.1).pitch(1.1), 6, &[[0.04, 0.0], [0.04, 0.95], [0.12, 1.0], [0.0, 1.1]]);
    let k = m.end();
    m.mesh[k].two = 1;
    // A bed, a door frame with marks, and a desk: what is left of a home.
    m.begin();
    block(m, &pen(0x9a6a4c, mat::WOOD), 0.0, 0.25, 0.0, 0.62, 0.12, 1.1);
    m.lump(&pen(0xf2ead8, mat::CLOTH).part(1).at(0.0, 0.42, 0.0).size(0.58, 0.12, 1.02), 12, 7, 0.08, 1.5, 1.0);
    m.lump(&pen(0x5a8fd0, mat::CLOTH).part(2).at(0.0, 0.5, 0.3).size(0.6, 0.12, 0.72), 12, 7, 0.15, 1.8, 4.0);
    m.lump(&pen(0xffffff, mat::CLOTH).part(3).at(0.0, 0.56, -0.7).size(0.34, 0.1, 0.22), 10, 6, 0.1, 1.5, 2.0);
    block(m, &pen(0x9a6a4c, mat::WOOD).part(4), 0.0, 0.5, -1.08, 0.62, 0.4, 0.06);
    m.end();
    // An ember in a lantern to carry.
    m.begin();
    m.gem(&pen(0xffa040, mat::GLOW).at(0.0, -0.2, 0.0), 0.6, 0.17);
    m.torus(&gold.part(1).at(0.0, -0.22, 0.0), 0.2, 0.035, 14, 5);
    m.torus(&gold.part(1).at(0.0, 0.42, 0.0), 0.12, 0.03, 12, 5);
    m.end();
    // A flame, one high.
    m.begin();
    for (k, a) in [[0.0f32, 0.0, 0.0, 1.0, 0.27], [0.18, 0.08, -0.3, 0.66, 0.17], [-0.17, -0.05, 0.32, 0.6, 0.16]].iter().enumerate() {
        m.lathe(&pen(0xff8a30, mat::GLOW).part(k as u32).at(a[0], 0.0, a[1]).roll(a[2]), 9, &[[0.0, -0.05], [a[4], 0.14 * a[3]], [a[4] * 0.8, 0.42 * a[3]], [a[4] * 0.3, 0.8 * a[3]], [0.0, a[3]]]);
    }
    m.lathe(&pen(0xffe680, mat::GLOW).part(3).at(0.0, 0.0, 0.16), 9, &[[0.0, 0.0], [0.15, 0.12], [0.10, 0.34], [0.0, 0.62]]);
    m.end();
    // Balls on stone stands: a mirror, polished gold, clear glass. Their middle is 1.75 up.
    let stone = pen(0xcfc6b8, mat::ROCK);
    for (c, kind) in [(0xf4f8ff, mat::CRYSTAL), (0xffc45a, mat::SHELL), (0xf2fbff, mat::CRYSTAL)] {
        m.begin();
        m.lathe(&stone, 14, &[[0.62, -0.3], [0.62, 0.16], [0.44, 0.26], [0.30, 0.5], [0.34, 0.72], [0.46, 0.8], [0.30, 0.82]]);
        m.ball(&pen(c, kind).part(1).at(0.0, 1.75, 0.0), 34, 22);
        m.end();
    }
    // A round floor of polished marble, one wide, whose top is at the origin.
    m.begin();
    m.lathe(&pen(0xf0ece4, mat::WATER), 72, &[[1.0, 0.0], [0.75, 0.0], [0.5, 0.0], [0.25, 0.0], [0.0, 0.0]]);
    let first = m.mesh[m.nm].v0 as usize;
    for k in first..m.nv {
        m.verts[k].n = UP;
    }
    m.torus(&pen(0xc9a45c, mat::SHELL).part(1), 1.0, 0.006, 72, 6);
    m.end();
    // A mirror as tall as a door, in a gilded frame.
    m.begin();
    m.cube(&pen(0xf4f8ff, mat::CRYSTAL).at(0.0, 2.0, 0.0).size(1.5, 1.9, 0.05));
    for s in [-1.0f32, 1.0] {
        block(m, &pen(0xd9a94c, mat::SHELL).part(1), s * 1.56, 2.0, 0.0, 0.10, 2.06, 0.12);
        m.cube(&pen(0xd9a94c, mat::SHELL).part(1).at(0.0, 2.0 + s * 1.96, 0.0).size(1.62, 0.10, 0.12));
        m.ball(&pen(0xd9a94c, mat::SHELL).part(2).at(s * 1.56, 4.2, 0.0).size(0.16, 0.2, 0.16), 14, 9);
    }
    m.end();
    // A prism lying on two small feet.
    m.begin();
    {
        let p = pen(0xeafcff, mat::CRYSTAL).at(0.0, 1.15, 0.0);
        for k in 0..3 {
            let (a, b) = (k as f32 / 3.0 * TAU, (k + 1) as f32 / 3.0 * TAU);
            let c = |t: f32, x: f32| v3(x, cos(t) * 0.75, sin(t) * 0.75);
            let q = (a + b) * 0.5;
            let n = v3(0.0, cos(q), sin(q));
            let i = m.vert(&p, c(a, -1.3), n, 0.0, 0.0, p.c);
            m.vert(&p, c(a, 1.3), n, 1.0, 0.0, p.c);
            m.vert(&p, c(b, 1.3), n, 1.0, 1.0, p.c);
            m.vert(&p, c(b, -1.3), n, 0.0, 1.0, p.c);
            m.tri(i, i + 2, i + 1);
            m.tri(i, i + 3, i + 2);
        }
        for s in [-1.0f32, 1.0] {
            let n = v3(s, 0.0, 0.0);
            let c = |k: u32| v3(s * 1.3, cos(k as f32 / 3.0 * TAU) * 0.75, sin(k as f32 / 3.0 * TAU) * 0.75);
            let i = m.vert(&p, c(0), n, 0.0, 0.0, p.c);
            m.vert(&p, c(1), n, 1.0, 0.0, p.c);
            m.vert(&p, c(2), n, 0.5, 1.0, p.c);
            if s > 0.0 { m.tri(i, i + 1, i + 2) } else { m.tri(i, i + 2, i + 1) }
        }
    }
    for s in [-0.8f32, 0.8] {
        block(m, &stone.part(1), s, 0.35, 0.0, 0.16, 0.42, 0.5);
    }
    m.end();
    crate::heroes::kkami(m);
}

trait Lean {
    fn then(self, d: V3) -> Pen;
}
impl Lean for Pen {
    /// Leans its upright axis along `d`.
    fn then(self, d: V3) -> Pen {
        let y = d.norm();
        let x = y.cross(v3(0.0, 0.0, 1.0)).norm();
        Pen { m: self.m.then(&M34 { x, y, z: x.cross(y), t: ZERO }), ..self }
    }
}
