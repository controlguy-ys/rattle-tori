//! Folk and creatures of the third part, in the order of `models::id` from `FOLK3` to `THINGS3`.
//!
//! Most of them are made of `Egg`s, on whose skin faces, patches and lines are laid, so that nothing floats or sinks.

use crate::math::*;
use crate::mesh::{Meshes, Pen, mat, pen};

const HALF: f32 = PI * 0.5;
const INK: u32 = 0x1a1220;
const CREAM: u32 = 0xecd2a8;
const BLUSH: u32 = 0xf08a86;
const GOLD: u32 = 0xe0a83c;

// ---------------------------------------------------------------- shapes
/// More corners for a graphics card, but not for what is tiny: the store of vertices is shared by all models.
fn finer(m: &Meshes, n: u32) -> u32 {
    if m.fine == 0 || n < 6 { n } else { n + n / 5 + 2 }
}
fn taller(m: &Meshes, n: u32) -> u32 {
    if m.fine == 0 || n < 6 { n } else { n + n / 6 + 1 }
}
/// The part of a unit sphere between two shares of the way from its bottom to its top.
pub fn bowl(m: &mut Meshes, p: &Pen, sides: u32, rows: u32, from: f32, to: f32) {
    let (sides, rows) = (finer(m, sides), taller(m, rows));
    let first = m.nv as u32;
    for r in 0..rows + 1 {
        let a = mix(from, to, r as f32 / rows as f32) * PI;
        for s in 0..sides + 1 {
            let u = s as f32 / sides as f32;
            let n = v3(sin(u * TAU) * sin(a), -cos(a), cos(u * TAU) * sin(a));
            m.vert(p, n, n, u, a / PI, p.c);
        }
    }
    m.grid(first, rows + 1, sides + 1);
}
pub fn orb(m: &mut Meshes, p: &Pen, sides: u32, rows: u32) {
    bowl(m, p, sides, rows, 0.0, 1.0);
}
/// The front of a flattened ball that looks along z, for eyes and cheeks: its many corners are all on its outline.
pub fn disc(m: &mut Meshes, p: &Pen, sides: u32) {
    bowl(m, &p.pitch(HALF), sides, 3, 0.27, 1.0);
}
/// A ring lying flat.
pub fn ring(m: &mut Meshes, p: &Pen, big: f32, thin: f32, sides: u32, rows: u32) {
    sheet(m, p, sides, rows, |u, v| {
        let r = big + thin * cos(v * TAU);
        v3(sin(u * TAU) * r, thin * sin(v * TAU), cos(u * TAU) * r)
    });
}
/// A ball that swells with noise, for wool and clouds.
pub fn fluff(m: &mut Meshes, p: &Pen, sides: u32, rows: u32, rough: f32, freq: f32, seed: f32) {
    sheet(m, p, sides, rows, |u, v| {
        let (a, b) = (u * TAU, v * PI);
        let n = v3(sin(a) * sin(b), -cos(b), cos(a) * sin(b));
        let k = noise2(n.x * freq + seed, n.y * freq + n.z * freq * 0.7 + seed * 1.7) + noise2(n.z * freq - seed, n.x * freq * 0.6 - n.y * freq + 31.0);
        n * (1.0 + rough * (k - 1.0))
    });
}
/// A closed or open surface over the unit square, whose columns go to the left and rows up when seen from outside.
pub fn sheet(m: &mut Meshes, p: &Pen, cols: u32, rows: u32, f: impl Fn(f32, f32) -> V3) {
    let (cols, rows) = (finer(m, cols), taller(m, rows));
    let first = m.nv as u32;
    for r in 0..rows + 1 {
        let v = r as f32 / rows as f32;
        for c in 0..cols + 1 {
            let u = c as f32 / cols as f32;
            // At a pole the columns meet, so the normal is taken a little beside it.
            let (h, w) = (0.002, clamp(v, 0.005, 0.995));
            let across = f(u + h, w) - f(u - h, w);
            let along = f(u, w + h) - f(u, w - h);
            m.vert(p, f(u, v), across.cross(along).norm(), u, v, p.c);
        }
    }
    m.grid(first, rows + 1, cols + 1);
}
/// Colors the vertices from `first` on by their place in the sheet or tube.
pub fn recolor(m: &mut Meshes, first: usize, f: impl Fn(f32, f32) -> u32) {
    for k in first..m.nv {
        let c = f(m.verts[k].u, m.verts[k].v);
        m.verts[k].c = (m.verts[k].c & 0xff000000) | (hex(c) & 0xffffff);
    }
}
/// Blends two colors given as 0xRRGGBB, and gives the same.
pub fn blend(a: u32, b: u32, t: f32) -> u32 {
    hex(mix_color(hex(a), hex(b), sat(t)))
}
/// A tube along a path with round ends. `f` gives the middle and the radius.
pub fn tube(m: &mut Meshes, p: &Pen, sides: u32, rows: u32, f: impl Fn(f32) -> (V3, f32)) {
    let (sides, rows) = (finer(m, sides), taller(m, rows));
    let first = m.nv as u32;
    let caps = 2;
    let mut n = ZERO;
    for r in 0..rows + 1 + 2 * caps {
        let (t, lift) = if r < caps {
            (0.0, (r as f32 / caps as f32 - 1.0) * HALF)
        } else if r > rows + caps {
            (1.0, (r - rows - caps) as f32 / caps as f32 * HALF)
        } else {
            ((r - caps) as f32 / rows as f32, 0.0)
        };
        let (mid, w) = f(t);
        let (a, b) = (f(t - 0.004), f(t + 0.004));
        let step = b.0 - a.0;
        let d = step.norm();
        let slope = (b.1 - a.1) / (step.len() + 1e-9);
        if r == 0 {
            n = if abs(d.y) < 0.9 { UP } else { v3(0.0, 0.0, 1.0) };
        }
        n = (n - d * d.dot(n)).norm();
        let x = d.cross(n);
        let (sl, cl) = (sin(lift), cos(lift));
        for s in 0..sides + 1 {
            let u = s as f32 / sides as f32;
            let o = x * sin(u * TAU) + n * cos(u * TAU);
            m.vert(p, mid + o * (w * cl) + d * (w * sl), (o * cl + d * (sl - slope * cl)).norm(), u, t, p.c);
        }
    }
    m.grid(first, rows + 1 + 2 * caps, sides + 1);
}
/// A curve from `a` to `c`, drawn towards `b`.
pub fn bend(a: [f32; 3], b: [f32; 3], c: [f32; 3], t: f32) -> V3 {
    let (p, q, r) = (v3(a[0], a[1], a[2]), v3(b[0], b[1], b[2]), v3(c[0], c[1], c[2]));
    let k = 1.0 - t;
    p * (k * k) + q * (2.0 * k * t) + r * (t * t)
}
/// A limb: a tube along a curve whose radius goes from `w0` to `w1`.
pub fn limb(m: &mut Meshes, p: &Pen, a: [f32; 3], b: [f32; 3], c: [f32; 3], w0: f32, w1: f32) {
    tube(m, p, 7, 6, |t| (bend(a, b, c, t), mix(w0, w1, t)));
}
/// A ball too small for many corners.
pub fn bead(m: &mut Meshes, p: &Pen, at: [f32; 3], size: [f32; 3]) {
    orb(m, &p.at(at[0], at[1], at[2]).size(size[0], size[1], size[2]), 6, 4);
}
pub fn ball(m: &mut Meshes, p: &Pen, at: [f32; 3], size: [f32; 3]) {
    orb(m, &p.at(at[0], at[1], at[2]).size(size[0], size[1], size[2]), 10, 7);
}

/// An ellipsoid that may be narrower at its top (`taper` above 0) or bottom.
#[derive(Clone, Copy)]
pub struct Egg {
    c: V3,
    r: V3,
    taper: f32,
}
pub fn egg(c: [f32; 3], r: [f32; 3], taper: f32) -> Egg {
    Egg { c: v3(c[0], c[1], c[2]), r: v3(r[0], r[1], r[2]), taper }
}
impl Egg {
    /// The place `out` above the skin, `az` to the side of the front and `el` above the middle, in radians.
    pub fn point(&self, az: f32, el: f32, out: f32) -> V3 {
        let (s, k) = (sin(el), cos(el));
        let w = 1.0 - self.taper * s;
        v3(self.c.x + sin(az) * k * (self.r.x * w + out), self.c.y + s * (self.r.y + out), self.c.z + cos(az) * k * (self.r.z * w + out))
    }
    pub fn normal(&self, az: f32, el: f32) -> V3 {
        let el = clamp(el, -1.55, 1.55);
        let h = 0.004;
        (self.point(az + h, el, 0.0) - self.point(az - h, el, 0.0)).cross(self.point(az, el + h, 0.0) - self.point(az, el - h, 0.0)).norm()
    }
    /// A pen on the skin, whose z points outwards and whose y points up.
    pub fn on(&self, p: &Pen, az: f32, el: f32) -> Pen {
        let (q, n) = (self.point(az, el, 0.0), self.normal(az, el));
        p.at(q.x, q.y, q.z).yaw(atan2(n.x, n.z)).pitch(-atan2(n.y, (n.x * n.x + n.z * n.z).sqrt()))
    }
    pub fn skin(&self, m: &mut Meshes, p: &Pen, sides: u32, rows: u32) {
        let e = *self;
        sheet(m, p, sides, rows, |u, v| e.point(u * TAU, (v - 0.5) * PI, 0.0));
    }
    /// An oval laid on the skin, `lift` thick in its middle, whose edge is cut straight down.
    pub fn patch(&self, m: &mut Meshes, p: &Pen, at: [f32; 2], wide: [f32; 2], lift: f32) {
        let e = *self;
        sheet(m, p, if wide[0] + wide[1] > 1.2 { 28 } else { 18 }, 4, |u, v| {
            let (a, rim, q) = (u * TAU, sat(v * 5.0), sat((v - 0.2) * 1.25));
            let k = 1.0 - 0.02 * rim - 0.98 * q;
            e.point(at[0] + k * wide[0] * cos(a), at[1] + k * wide[1] * sin(a), mix(-0.008, lift * 0.45, rim) + lift * 0.55 * q * (2.0 - q))
        });
    }
    /// A line along the arc of an oval on the skin.
    pub fn line(&self, m: &mut Meshes, p: &Pen, at: [f32; 2], wide: [f32; 2], from: f32, to: f32, thin: f32) {
        let e = *self;
        tube(m, p, 4, 7, |t| {
            let a = mix(from, to, t);
            (e.point(at[0] + cos(a) * wide[0], at[1] + sin(a) * wide[1], thin * 0.25), thin)
        });
    }
    /// A large bright eye.
    pub fn eye(&self, m: &mut Meshes, p: &Pen, az: f32, el: f32, size: f32, glint: u32) {
        let q = self.on(p, az, el).of(mat::PLAIN).part(9);
        disc(m, &q.ink(INK).size(size * 0.76, size, size * 0.34), 16);
        disc(m, &q.ink(glint).at(0.0, -size * 0.42, size * 0.14).size(size * 0.46, size * 0.40, size * 0.20), 10);
        let w = q.ink(0xffffff).of(mat::GLOW);
        disc(m, &w.at(-size * 0.22, size * 0.36, size * 0.24).size(size * 0.29, size * 0.33, size * 0.13), 9);
        disc(m, &w.at(size * 0.26, -size * 0.28, size * 0.26).size(size * 0.13, size * 0.14, size * 0.08), 6);
    }
    pub fn eyes(&self, m: &mut Meshes, p: &Pen, az: f32, el: f32, size: f32, glint: u32) {
        self.eye(m, p, -az, el, size, glint);
        self.eye(m, p, az, el, size, glint);
    }
    /// Closed eyes: `way` is 1 for happy arches and -1 for sleeping bowls.
    pub fn shut(&self, m: &mut Meshes, p: &Pen, az: f32, el: f32, wide: [f32; 2], way: f32, thin: f32) {
        for s in [-1.0f32, 1.0] {
            self.line(m, &p.of(mat::PLAIN).part(9), [s * az, el], [wide[0], wide[1] * way], 0.15, PI - 0.15, thin);
        }
    }
    pub fn cheeks(&self, m: &mut Meshes, p: &Pen, az: f32, el: f32, size: f32) {
        for s in [-1.0f32, 1.0] {
            disc(m, &self.on(p, s * az, el).of(mat::PLAIN).part(10).size(size * 1.35, size * 0.85, size * 0.24), 13);
        }
    }
    /// A smile, and with `two` the mouth of a cat.
    pub fn smile(&self, m: &mut Meshes, p: &Pen, el: f32, wide: [f32; 2], two: bool, thin: f32) {
        let q = p.of(mat::PLAIN).part(11);
        if two {
            for s in [-1.0f32, 1.0] {
                self.line(m, &q, [s * wide[0], el], wide, PI + if s > 0.0 { 0.0 } else { 0.35 }, TAU - if s > 0.0 { 0.35 } else { 0.0 }, thin);
            }
        } else {
            self.line(m, &q, [0.0, el], wide, PI + 0.3, TAU - 0.3, thin);
        }
    }
}
/// A plump star with rounded points in the xy plane, whose first point is up.
pub fn star(m: &mut Meshes, p: &Pen, sides: u32, rows: u32, big: f32, small: f32, thick: f32) {
    sheet(m, p, sides, rows, |u, v| {
        let q = star_rim(u * TAU, big, small) * sin(v * PI);
        v3(cos(u * TAU) * q, sin(u * TAU) * q, -cos(v * PI) * thick)
    });
}
/// How far the rim of such a star is from its middle.
fn star_rim(a: f32, big: f32, small: f32) -> f32 {
    let k = 0.5 + 0.5 * cos(5.0 * (a - HALF));
    small + (big - small) * k * (0.55 + 0.45 * k)
}

// ---------------------------------------------------------------- the weaver
fn otter(m: &mut Meshes, p: &Pen, afloat: bool) {
    let fur = p.ink(0x8a5a3e);
    let cream = p.ink(CREAM);
    let dark = p.ink(0x5e3a2c);
    let body = egg([0.0, 0.335, 0.0], [0.245, 0.325, 0.215], 0.16);
    body.skin(m, &fur, 20, 12);
    body.patch(m, &cream.part(1), [0.0, -0.02], [0.78, 0.98], 0.016);
    // The scarf in the colors of the evening.
    for (k, c) in [0x7a4fb0u32, 0xe2506a, 0xf5943a].iter().enumerate() {
        ring(m, &p.ink(*c).of(mat::CLOTH).part(4 + k as u32).at(0.0, 0.540 + 0.036 * k as f32, 0.01).size(1.0, 1.0, 0.95), 0.180 - 0.008 * k as f32, 0.036, 14, 5);
    }
    let first = m.nv;
    tube(m, &p.of(mat::CLOTH).part(7).at(0.0, 0.0, 0.1).size(1.0, 1.0, 0.4), 8, 14, |t| (bend([0.11, 0.56, 0.25], [0.17, 0.5, 0.42], [0.19, 0.36, 0.36], t), 0.046 + 0.014 * t));
    recolor(m, first, |_, v| [0xf5943a, 0xe2506a, 0x7a4fb0, 0xf5c04a][min(v * 4.0, 3.0) as usize]);
    // Head, which looks towards the toes when it floats.
    let h = if afloat { p.at(0.0, 0.58, -0.02).pitch(0.62).at(0.0, -0.58, 0.02) } else { *p };
    let (fur2, cream2) = (h.ink(0x8a5a3e), h.ink(CREAM));
    let head = egg([0.0, 0.79, 0.02], [0.285, 0.235, 0.25], 0.06);
    head.skin(m, &fur2.part(2), 22, 13);
    head.patch(m, &cream2.part(3), [0.0, -0.40], [0.80, 0.46], 0.006);
    for s in [-1.0f32, 1.0] {
        orb(m, &cream2.part(if s < 0.0 { 12 } else { 13 }).at(s * 0.055, 0.735, 0.248).size(0.078, 0.058, 0.055), 11, 7);
        orb(m, &fur2.part(2).at(s * 0.225, 0.955, -0.01).size(0.068, 0.068, 0.045), 11, 7);
        orb(m, &h.ink(0xe0a184).part(3).at(s * 0.23, 0.957, 0.025).size(0.040, 0.040, 0.020), 9, 6);
        for k in 0..2 {
            let y = 0.012 - 0.030 * k as f32;
            limb(m, &h.ink(0xfff4e0).part(14), [s * 0.115, 0.735 + y * 0.6, 0.27], [s * 0.2, 0.745 + y, 0.28], [s * 0.285, 0.735 + y * 2.4, 0.25], 0.0045, 0.003);
        }
    }
    orb(m, &h.ink(0xb8433f).part(8).at(0.0, 0.688, 0.248).size(0.034, 0.030, 0.026), 9, 6);
    orb(m, &h.ink(INK).of(mat::SHELL).part(14).at(0.0, 0.780, 0.290).size(0.044, 0.030, 0.026), 11, 7);
    if afloat {
        head.shut(m, &h.ink(INK), 0.50, 0.10, [0.17, 0.17], 1.0, 0.0085);
    } else {
        head.eyes(m, &h, 0.47, 0.14, 0.050, 0x7a4a34);
    }
    head.cheeks(m, &h.ink(BLUSH), 0.88, -0.16, 0.036);
    // The shuttle behind an ear.
    let q = h.at(0.262, 0.905, -0.045).roll(-1.05).pitch(0.15);
    m.lathe(&q.ink(0xe2a860).of(mat::WOOD).part(5), 9, &[[0.0, -0.17], [0.026, -0.11], [0.034, 0.0], [0.026, 0.11], [0.0, 0.17]]);
    m.lathe(&q.ink(0xe2506a).of(mat::CLOTH).part(6), 9, &[[0.034, -0.05], [0.046, -0.03], [0.048, 0.03], [0.034, 0.05]]);
    // Paws and tail.
    let hold = if afloat { 0.045 } else { 0.0 };
    for s in [-1.0f32, 1.0] {
        limb(m, &fur.part(7), [s * 0.19, 0.49, 0.05], [s * 0.33, 0.36, 0.13], [s * (0.095 + hold), 0.365 + hold, 0.232 + hold], 0.062, 0.050);
        ball(m, &dark.part(8), [s * (0.075 + hold), 0.372 + hold, 0.246 + hold], [0.052, 0.046, 0.042]);
        let toe = if afloat { [0.075, 0.115, 0.045] } else { [0.095, 0.046, 0.140] };
        ball(m, &dark.part(9), if afloat { [s * 0.13, 0.03, 0.12] } else { [s * 0.125, 0.046, 0.12] }, toe);
    }
    if afloat {
        tube(m, &fur.part(10), 12, 9, |t| (bend([0.0, 0.10, -0.05], [0.0, -0.12, -0.08], [0.07, -0.34, 0.0], t), 0.095 - 0.055 * t * t));
        // The ball of thread, wound every way.
        let q = p.at(0.0, 0.43, 0.315).of(mat::GLOW).part(11);
        orb(m, &q.ink(0xffb24a).size(0.105, 0.105, 0.105), 14, 9);
        for k in 0..5 {
            ring(m, &q.ink(if k % 2 == 0 { 0xffdc8c } else { 0xff8f4e }).part(12 + k % 2).yaw(k as f32 * 1.3).pitch(0.5 + k as f32 * 0.75), 0.101, 0.0085, 16, 4);
        }
        tube(m, &q.ink(0xffdc8c), 5, 12, |t| (v3(0.09 + 0.16 * t, 0.02 - 0.15 * t + 0.03 * sin(t * 9.0), 0.02 - 0.16 * t * t + 0.03 * cos(t * 9.0)), 0.007));
    } else {
        tube(m, &fur.part(10), 12, 9, |t| (bend([0.0, 0.17, -0.13], [0.0, 0.0, -0.42], [0.15, 0.10, -0.56], t), 0.105 - 0.060 * t * t));
    }
}

// ---------------------------------------------------------------- the blacksmith
fn mole(m: &mut Meshes) {
    let fur = pen(0x4c4866, mat::PLAIN);
    let pink = pen(0xec8f8c, mat::PLAIN);
    let body = egg([0.0, 0.345, 0.0], [0.315, 0.335, 0.275], 0.10);
    body.skin(m, &fur, 20, 12);
    let head = egg([0.0, 0.645, 0.035], [0.300, 0.255, 0.265], 0.10);
    head.skin(m, &fur, 22, 13);
    // Snout, nose, one tooth.
    head.patch(m, &pen(0xe6c3a2, mat::PLAIN).part(1), [0.0, -0.22], [0.50, 0.40], 0.012);
    tube(m, &pen(0xe6c3a2, mat::PLAIN).part(1), 12, 5, |t| (v3(0.0, 0.600 + 0.022 * t, 0.24 + 0.135 * t), 0.105 - 0.045 * t));
    orb(m, &pen(0xf0607a, mat::SHELL).part(2).at(0.0, 0.640, 0.432).size(0.058, 0.048, 0.044), 13, 8);
    let snout = egg([0.0, 0.600, 0.25], [0.105, 0.105, 0.18], 0.0);
    snout.smile(m, &pen(0x5a2c34, mat::PLAIN), -0.36, [0.46, 0.34], false, 0.0085);
    head.eyes(m, &fur, 0.44, 0.17, 0.040, 0x5a4a80);
    head.cheeks(m, &pen(BLUSH, mat::PLAIN), 0.80, -0.14, 0.036);
    for s in [-1.0f32, 1.0] {
        orb(m, &head.on(&pen(0xb9b2c8, mat::PUFF).part(12), s * 0.42, 0.44).roll(-s * 0.22).size(0.062, 0.021, 0.024), 9, 5);
    }
    // Goggles on the forehead, on a strap.
    tube(m, &pen(0x6a4030, mat::CLOTH).part(3), 5, 26, |t| {
        let a = t * TAU;
        (head.point(a, 0.50 + 0.38 * cos(a), 0.004), 0.021)
    });
    for s in [-1.0f32, 1.0] {
        let q = head.on(&pen(GOLD, mat::SHELL).part(4), s * 0.36, 0.86);
        m.lathe(&q.at(0.0, 0.0, -0.01).pitch(HALF), 14, &[[0.078, 0.0], [0.084, 0.02], [0.078, 0.052], [0.060, 0.052]]);
        disc(m, &q.ink(0x4fc3c9).part(5).at(0.0, 0.0, 0.022).size(0.062, 0.062, 0.026), 16);
        disc(m, &q.ink(0xffffff).of(mat::GLOW).part(5).at(-0.018, 0.022, 0.043).size(0.016, 0.011, 0.006), 8);
    }
    // A leather apron with a pocket for the small hammer.
    let hide = pen(0x8c4a26, mat::PLAIN).part(6);
    body.patch(m, &hide, [0.0, -0.28], [0.92, 0.74], 0.016);
    body.patch(m, &hide, [0.0, 0.18], [0.56, 0.46], 0.018);
    body.patch(m, &pen(0xb87038, mat::PLAIN).part(7), [0.0, -0.22], [0.40, 0.26], 0.034);
    body.line(m, &pen(0xf0d090, mat::PLAIN).part(8), [0.0, -0.20], [0.33, 0.20], PI + 0.1, TAU - 0.1, 0.0055);
    let q = pen(0x8a5a3a, mat::WOOD).part(9).at(0.045, 0.355, 0.318).roll(-0.22).pitch(-0.10);
    m.lathe(&q, 7, &[[0.014, -0.08], [0.014, 0.085], [0.0, 0.09]]);
    m.lathe(&q.ink(0x8d94aa).of(mat::SHELL).part(10).at(-0.05, 0.085, 0.0).roll(-HALF), 9, &[[0.0, 0.0], [0.026, 0.004], [0.026, 0.09], [0.0, 0.096]]);
    // Hands made for digging.
    for s in [-1.0f32, 1.0] {
        limb(m, &fur, [s * 0.24, 0.47, 0.03], [s * 0.36, 0.43, 0.05], [s * 0.385, 0.37, 0.13], 0.085, 0.066);
        let q = pink.part(11).at(s * 0.405, 0.325, 0.185).roll(-s * 0.30).pitch(0.62);
        orb(m, &q.size(0.122, 0.112, 0.060), 12, 7);
        for k in 0..4 {
            let a = (k as f32 - 1.5) * 0.44;
            m.lathe(&q.ink(0xe8c890).of(mat::SHELL).part(12).at(sin(a) * 0.104, -cos(a) * 0.090, 0.004).roll(PI + a), 6, &[[0.026, 0.0], [0.023, 0.040], [0.0, 0.078]]);
        }
        ball(m, &pink.part(13), [s * 0.145, 0.040, 0.13], [0.100, 0.042, 0.130]);
    }
    limb(m, &pink.part(13), [0.0, 0.12, -0.24], [0.0, 0.08, -0.34], [0.05, 0.13, -0.38], 0.026, 0.012);
}

// ---------------------------------------------------------------- the shepherd
fn snail(m: &mut Meshes) {
    let flesh = pen(0xcf8258, mat::PLAIN);
    // A long foot, and a neck that rises from it.
    tube(m, &flesh, 16, 10, |t| {
        let w = 0.05 + 0.27 * smooth(0.0, 0.6, t);
        (v3(0.0, w * 0.94, -1.28 + 1.84 * t), w)
    });
    tube(m, &flesh, 16, 7, |t| (bend([0.0, 0.34, 0.20], [0.0, 0.34, 0.80], [0.0, 0.86, 0.90], t), 0.300 + 0.030 * t));
    orb(m, &flesh.ink(0xe6a97e).part(1).at(0.0, 0.075, -0.18).size(0.44, 0.085, 1.10), 22, 6);
    let head = egg([0.0, 0.870, 0.93], [0.470, 0.385, 0.395], 0.08);
    head.skin(m, &flesh, 22, 12);
    let top = flesh.at(0.0, -0.150, 0.0);
    // Eyes on short stalks, half asleep.
    for s in [-1.0f32, 1.0] {
        limb(m, &top, [s * 0.21, 1.26, 0.95], [s * 0.25, 1.42, 0.98], [s * 0.285, 1.56, 0.98], 0.100, 0.085);
        let q = top.ink(0xfff4e4).part(2).at(s * 0.295, 1.660, 1.000);
        orb(m, &q.size(0.180, 0.180, 0.170), 16, 9);
        disc(m, &q.ink(0x241634).part(3).at(-s * 0.016, -0.048, 0.092).size(0.112, 0.112, 0.082), 18);
        disc(m, &q.ink(0x8a64c8).part(3).at(-s * 0.016, -0.096, 0.122).size(0.066, 0.040, 0.046), 12);
        disc(m, &q.ink(0xffffff).of(mat::GLOW).part(3).at(-0.050, -0.030, 0.166).size(0.028, 0.026, 0.012), 10);
        bowl(m, &top.part(4).at(s * 0.295, 1.660, 1.000).pitch(0.04).roll(-s * 0.17).size(0.196, 0.196, 0.188), 16, 5, 0.50, 1.0);
        ring(m, &top.ink(0xa85e40).part(4).at(s * 0.295, 1.660, 1.000).pitch(0.04).roll(-s * 0.17).size(1.0, 1.0, 0.96), 0.190, 0.013, 16, 4);
    }
    head.cheeks(m, &pen(0xf0686a, mat::PLAIN), 0.66, -0.02, 0.070);
    head.smile(m, &pen(0x6a2a30, mat::PLAIN), 0.08, [0.24, 0.22], false, 0.016);
    // The nightcap.
    ring(m, &top.ink(0xfff6ea).of(mat::PUFF).part(6).at(0.0, 1.355, 0.90).pitch(-0.10), 0.135, 0.044, 12, 5);
    let first = m.nv;
    tube(m, &top.of(mat::CLOTH).part(5), 10, 18, |t| (bend([0.0, 1.39, 0.90], [-0.02, 2.16, 0.78], [0.035, 1.66, 1.10], t), 0.135 * (1.0 - t * 0.84)));
    recolor(m, first, |_, v| blend(0x2a55b8, 0x4a86e0, v));
    orb(m, &top.ink(0xffc02c).of(mat::PUFF).part(6).at(0.036, 1.605, 1.120).size(0.072, 0.072, 0.072), 9, 6);
    // The shell: a tube wound around itself, whose turns sit deep in one another.
    let first = m.nv;
    let mid = v3(0.0, 1.140, -0.420);
    let turns = 2.5;
    sheet(m, &pen(0x6a58b8, mat::SHELL).part(7), 16, 48, |u, v| {
        let a = -0.55 + v * turns * TAU;
        let big = 0.700 * exp_neg(max(v, 0.0) * turns * 0.86);
        // Round at its mouth and at its heart.
        let end = max((v - 0.94) / 0.06, (0.03 - v) / 0.05);
        let grow = sat(1.0 - max(end, 0.0) * max(end, 0.0)).sqrt();
        let round = u * TAU;
        let far = big + 0.55 * big * cos(round) * grow;
        mid + v3(sin(round) * (0.49 + 0.09 * v) * grow, sin(a) * far, cos(a) * far)
    });
    recolor(m, first, |_, v| {
        let band = 0.5 + 0.5 * sin(v * turns * TAU * 2.5);
        blend(blend(0x3f3a98, 0xc8487c, v * 1.5), 0xeeb04c, smooth(0.80, 0.94, band) * 0.85)
    });
    // A round window on each side, where somebody left the light on.
    for s in [-1.0f32, 1.0] {
        let q = pen(0xffc65a, mat::GLOW).part(8).at(s * 0.462, 1.610, -0.585).yaw(s * HALF).pitch(-0.10);
        orb(m, &q.size(0.120, 0.120, 0.060), 14, 6);
        let q = q.ink(0xb8743c).of(mat::PLAIN).part(9).at(0.0, 0.0, 0.034);
        ring(m, &q.pitch(HALF), 0.128, 0.026, 16, 5);
        m.cube(&q.at(0.0, 0.0, 0.024).size(0.013, 0.118, 0.012));
        m.cube(&q.at(0.0, 0.0, 0.024).size(0.118, 0.013, 0.012));
    }
    // The lantern on its hook.
    let brass = pen(GOLD, mat::SHELL).part(10);
    tube(m, &brass.ink(0x6a4632).of(mat::WOOD), 6, 12, |t| (bend([0.28, 1.76, 0.00], [0.58, 2.36, 0.26], [0.80, 1.90, 0.30], t), 0.026 - 0.008 * t));
    let q = brass.at(0.802, 1.615, 0.302);
    ring(m, &q.at(0.0, 0.262, 0.0).pitch(HALF), 0.032, 0.009, 10, 4);
    m.lathe(&q, 10, &[[0.115, 0.115], [0.100, 0.150], [0.045, 0.195], [0.030, 0.235], [0.0, 0.240]]);
    orb(m, &q.ink(0xffce6a).of(mat::LAMP).part(11).at(0.0, 0.020, 0.0).size(0.098, 0.105, 0.098), 12, 7);
    m.lathe(&q.part(12), 10, &[[0.0, -0.112], [0.085, -0.105], [0.090, -0.075], [0.062, -0.062]]);
}

// ---------------------------------------------------------------- small folk of the valley
fn sheep(m: &mut Meshes) {
    let pen = |c: u32, mat: u32| pen(c, mat).size(1.12, 1.12, 1.12).at(0.0, -0.055, 0.0);
    let wool = pen(0xded8f0, mat::PUFF);
    fluff(m, &wool.at(0.0, 0.42, -0.07).size(0.27, 0.235, 0.28), 14, 9, 0.10, 1.6, 1.0);
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU + 0.39;
        fluff(m, &wool.part(1 + k as u32 % 2).at(sin(a) * 0.185, 0.36 + 0.10 * (k % 2) as f32, -0.07 + cos(a) * 0.19).size(0.142, 0.135, 0.142), 10, 7, 0.12, 2.0, k as f32);
    }
    for (k, b) in [[0.0f32, 0.61, -0.02, 0.150], [0.115, 0.57, -0.15, 0.135], [-0.115, 0.57, -0.15, 0.135], [0.0, 0.42, -0.36, 0.085]].iter().enumerate() {
        fluff(m, &wool.part(3 + k as u32 % 2).at(b[0], b[1], b[2]).size(b[3], b[3] * 0.95, b[3]), 10, 7, 0.12, 2.0, k as f32 + 9.0);
    }
    let dark = pen(0x3d3550, mat::PLAIN);
    let face = egg([0.0, 0.475, 0.235], [0.150, 0.155, 0.125], -0.06);
    face.skin(m, &dark.part(5), 18, 11);
    for (k, b) in [[0.0f32, 0.640, 0.245, 0.088], [0.082, 0.615, 0.225, 0.070], [-0.082, 0.615, 0.225, 0.070]].iter().enumerate() {
        fluff(m, &wool.part(6 + k as u32 % 2).at(b[0], b[1], b[2]).size(b[3], b[3] * 0.85, b[3]), 10, 7, 0.12, 2.0, k as f32 + 20.0);
    }
    face.shut(m, &pen(0xffeccc, mat::PLAIN), 0.46, 0.10, [0.23, 0.20], -1.0, 0.0085);
    face.cheeks(m, &pen(0xe07a8c, mat::PLAIN), 0.74, -0.28, 0.026);
    orb(m, &face.on(&pen(0xf0a0a4, mat::PLAIN).part(8), 0.0, -0.20).size(0.022, 0.015, 0.012), 9, 6);
    face.smile(m, &pen(0xffeccc, mat::PLAIN), -0.40, [0.12, 0.11], true, 0.0055);
    for s in [-1.0f32, 1.0] {
        orb(m, &dark.part(9).at(s * 0.182, 0.490, 0.215).roll(-s * 0.55).size(0.072, 0.036, 0.030), 10, 6);
        orb(m, &pen(0xe08c98, mat::PLAIN).part(8).at(s * 0.188, 0.488, 0.234).roll(-s * 0.55).size(0.044, 0.018, 0.018), 8, 5);
        tube(m, &pen(0xd89c4c, mat::SHELL).part(10), 7, 12, |t| {
            let (a, r) = (2.2 - t * 6.2, 0.062 * (1.0 - 0.55 * t));
            (v3(s * (0.150 + 0.055 * t), 0.600 + sin(a) * r, 0.200 + cos(a) * r), 0.031 * (1.0 - 0.6 * t))
        });
        for z in [-0.17f32, 0.06] {
            m.lathe(&dark.part(11).at(s * 0.115, 0.055, z), 9, &[[0.0, 0.0], [0.046, 0.006], [0.048, 0.05], [0.040, 0.19]]);
        }
    }
    // A bell at its throat.
    orb(m, &pen(0xe5564d, mat::CLOTH).part(12).at(0.0, 0.335, 0.300).size(0.060, 0.020, 0.030), 9, 5);
    orb(m, &pen(0xf0b83c, mat::SHELL).part(13).at(0.0, 0.300, 0.325).size(0.034, 0.034, 0.030), 10, 7);
}
/// The body of a sleep thief: a drop of night whose tip bends over. Up to the middle it is `IMP_EGG`.
fn drop(t: f32) -> (V3, f32) {
    if t < 0.45 {
        let a = max(t, 0.0) / 0.45 * HALF;
        return (v3(0.0, 0.245 - 0.195 * cos(a), 0.0), 0.225 * sin(a));
    }
    let q = (t - 0.45) / 0.55;
    let k = q * q * (3.0 - 2.0 * q);
    let over = max(q - 0.45, 0.0);
    (v3(0.36 * over * over, 0.245 + 0.300 * q - 0.12 * over * over, 0.0), 0.225 * (1.0 - k) + 0.018 * k)
}
fn imp(m: &mut Meshes) {
    let night = pen(0xb9a8e6, mat::PLAIN);
    tube(m, &night, 22, 24, drop);
    let tip = drop(1.0).0;
    star(m, &pen(0xffb82e, mat::GLOW).part(1).at(tip.x + 0.02, tip.y + 0.016, 0.0).roll(-0.35), 30, 8, 0.090, 0.042, 0.038);
    let e = egg([0.0, 0.245, 0.0], [0.225, 0.195, 0.225], 0.0);
    e.smile(m, &pen(0x4a3872, mat::PLAIN), -0.44, [0.115, 0.12], false, 0.0075);
    e.cheeks(m, &pen(0xf28ab0, mat::PLAIN), 0.66, -0.42, 0.027);
    for s in [-1.0f32, 1.0] {
        limb(m, &night.part(4), [s * 0.195, 0.235, 0.03], [s * 0.255, 0.225, 0.05], [s * 0.280, 0.185, 0.075], 0.043, 0.036);
        ball(m, &night.part(5), [s * 0.090, 0.036, 0.055], [0.066, 0.040, 0.088]);
    }
}
fn imp_eyes(m: &mut Meshes) {
    for s in [-1.0f32, 1.0] {
        // The whites follow the body, and the irises look ahead.
        let q = pen(0xffffff, mat::PLAIN).at(s * 0.094, 0.290, 0.160);
        orb(m, &q.part(9).yaw(s * 0.36).pitch(-0.14).size(0.094, 0.104, 0.064), 16, 9);
        let q = q.at(-s * 0.010, 0.0, 0.0);
        disc(m, &q.ink(0xe08a1e).part(10).at(0.0, 0.0, 0.030).yaw(s * 0.14).pitch(-0.10).size(0.069, 0.077, 0.044), 20);
        disc(m, &q.ink(0xffc83c).part(10).at(0.0, -0.032, 0.044).size(0.044, 0.034, 0.034), 14);
        disc(m, &q.ink(INK).part(11).at(0.0, 0.004, 0.058).size(0.028, 0.033, 0.024), 14);
        disc(m, &q.ink(0xffffff).of(mat::GLOW).part(12).at(-0.026, 0.036, 0.062).size(0.020, 0.024, 0.014), 11);
        disc(m, &q.ink(0xffffff).of(mat::GLOW).part(12).at(0.024, -0.030, 0.072).size(0.010, 0.011, 0.008), 8);
    }
}

// ---------------------------------------------------------------- caps for the robot, whose lamp sits on their stem
fn stem(m: &mut Meshes, c: u32) {
    m.lathe(&pen(c, mat::WOOD).part(15).at(0.0, 0.40, 0.0).pitch(-0.22), 8, &[[0.075, 0.0], [0.05, 0.08], [0.042, 0.2]]);
}
/// The upper part of an egg, from `low` on.
fn hood(m: &mut Meshes, p: &Pen, e: &Egg, low: f32) {
    let e = *e;
    sheet(m, p, 26, 10, |u, v| e.point(u * TAU, mix(low, HALF, v), 0.0));
}
/// A leaf with some thickness that reaches out along +z and hangs down by `curl`. A `full` one has a round end.
pub fn pad(m: &mut Meshes, p: &Pen, long: f32, wide: f32, thick: f32, curl: f32, full: bool) {
    sheet(m, p, 8, 7, |u, v| {
        // The rows crowd together at a round end.
        let t = if full { 1.0 - (1.0 - v) * (1.0 - v) } else { clamp(v, 0.0, 1.0) };
        let w = if full { max(sin(PI * t * (0.45 + 0.55 * t)), 0.0).sqrt() * (0.35 + 0.65 * t) } else { t.sqrt() * (1.0 - t) * 2.6 };
        v3(cos(u * TAU) * wide * w, sin(u * TAU) * thick * w.sqrt() - curl * t * t, long * t)
    });
}
fn caps(m: &mut Meshes) {
    // A pine cone.
    m.begin();
    let e = egg([0.0, 0.0, 0.0], [0.50, 0.43, 0.48], 0.0);
    hood(m, &pen(0x5a3420, mat::WOOD), &e, -0.08);
    for (row, (el, n)) in [(0.02f32, 12), (0.27, 12), (0.52, 11), (0.77, 8), (1.03, 6)].iter().enumerate() {
        for k in 0..*n {
            let a = (k as f32 + 0.5 * (row % 2) as f32) / *n as f32 * TAU;
            let first = m.nv;
            let big = 1.0 - 0.06 * row as f32;
            orb(m, &e.on(&pen(0x9a6236, mat::WOOD).part(1 + (row as u32 * 2 + k as u32 % 2) % 12), a, *el).at(0.0, 0.0, 0.030).pitch(0.50).size(0.128 * big, 0.098 * big, 0.036), 8, 5);
            recolor(m, first, |_, v| blend(0x8a5229, 0xe0aa68, smooth(0.45, 0.85, v)));
        }
    }
    for k in 0..7 {
        let a = k as f32 / 7.0 * TAU + 0.2;
        limb(m, &pen(0x3f9a5c, mat::PLAIN).part(13), [0.0, 0.45, 0.0], [sin(a) * 0.12, 0.56, cos(a) * 0.12], [sin(a) * 0.25, 0.50 + 0.03 * (k % 2) as f32, cos(a) * 0.25], 0.018, 0.008);
    }
    stem(m, 0x6a4028);
    m.end();
    // Half a walnut shell.
    m.begin();
    let e = egg([0.0, 0.0, 0.0], [0.545, 0.440, 0.525], 0.0);
    let first = m.nv;
    sheet(m, &pen(0xb87a44, mat::PLAIN), 36, 11, |u, v| {
        let (az, el) = (u * TAU, mix(-0.06, HALF, v));
        e.point(az, el, 0.013 * sin(az * 7.0 + 3.0 * sin(el * 5.0)) * cos(el) * (0.5 + 0.5 * cos(el * 9.0)))
    });
    recolor(m, first, |_, v| blend(0x98602c, 0xb47a3e, v));
    // Its seam, and furrows that wander from the seam to the rim.
    tube(m, &pen(0xcf9450, mat::PLAIN).part(2), 7, 22, |t| (e.point(0.0, mix(0.02, PI - 0.02, t), 0.004), 0.030));
    for k in 0..16 {
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        let j = (k / 2) as f32;
        let z = (j - 3.5) / 4.0;
        let long = if k % 3 == 0 { 0.62 } else { 0.95 };
        let from = if k % 4 == 1 { 0.36 } else { 0.12 };
        tube(m, &pen(0x5c3216, mat::PLAIN).part(3), 4, 10, |t| {
            // `a` goes down the side, away from the seam.
            let a = mix(from, from + long * 1.35, t);
            let w = z * 0.90 + 0.055 * sin(t * 8.0 + j * 2.3 + s) + 0.05 * z * t;
            let ring = (1.0 - min(w * w, 0.96)).sqrt();
            (v3(s * sin(min(a, 1.52)) * ring * 0.548, cos(min(a, 1.52)) * ring * 0.443, w * 0.527), 0.0115 * (0.35 + 0.65 * sin(sat(t) * PI)))
        });
    }
    ring(m, &pen(0xd49a5c, mat::PLAIN).part(1).size(1.0, 0.8, 0.97), 0.535, 0.050, 24, 6);
    stem(m, 0x5a3420);
    m.end();
    // A strawberry.
    m.begin();
    let e = egg([0.0, 0.03, 0.0], [0.555, 0.430, 0.535], 0.06);
    hood(m, &pen(0xd42c3a, mat::SHELL), &e, -0.16);
    for (row, (el, n)) in [(0.10f32, 13), (0.40, 12), (0.70, 9)].iter().enumerate() {
        for k in 0..*n {
            let a = (k as f32 + 0.5 * (row % 2) as f32) / *n as f32 * TAU;
            orb(m, &e.on(&pen(0xffd878, mat::PLAIN).part(1), a, *el).size(0.017, 0.028, 0.012), 6, 4);
        }
    }
    for k in 0..6 {
        pad(m, &pen(if k % 2 == 0 { 0x4c9c46 } else { 0x62b456 }, mat::PLAIN).part(2 + k % 2).at(0.0, 0.462, 0.0).yaw(k as f32 / 6.0 * TAU + 0.52), 0.40, 0.115, 0.020, 0.115, false);
    }
    stem(m, 0x4f9a46);
    m.end();
    // A clover on a green cap.
    m.begin();
    let e = egg([0.0, 0.0, 0.0], [0.530, 0.400, 0.510], 0.0);
    hood(m, &pen(0x2c7448, mat::CLOTH), &e, 0.0);
    ring(m, &pen(0xf0d9a4, mat::CLOTH).part(1).size(1.0, 0.95, 0.97), 0.525, 0.050, 26, 7);
    for k in 0..4 {
        // A heart laid over the cap, its point at the stem.
        let first = m.nv;
        let turn = k as f32 * HALF;
        sheet(m, &pen(0x68c850, mat::PLAIN).part(2 + k % 2), 28, 5, |u, v| {
            let (t, q) = (u * TAU, 1.0 - max(v * 1.25 - 0.25, 0.0));
            let st = sin(t);
            let (x, z) = (16.0 * st * st * st * q * 0.0150, 0.300 + (13.0 * cos(t) - 5.0 * cos(2.0 * t) - 2.0 * cos(3.0 * t) - cos(4.0 * t)) * q * 0.0150);
            let (x, z) = (x * cos(turn) + z * sin(turn), z * cos(turn) - x * sin(turn));
            let far = min(x * x / 0.281 + z * z / 0.260, 0.97);
            v3(x, 0.400 * (1.0 - far).sqrt() + if v < 0.1 { -0.02 + v * 0.35 } else { 0.015 + 0.026 * (1.0 - q * q) }, z)
        });
        recolor(m, first, |_, v| blend(0x5cbc48, 0xc8ec90, smooth(0.36, 0.50, v) * smooth(0.82, 0.64, v)));
    }
    stem(m, 0x5aa04c);
    m.end();
    // The shell of a snail, worn askew like a helmet: one spiral shows from the front, the other from behind.
    m.begin();
    let e = egg([0.0, 0.0, 0.0], [0.520, 0.380, 0.505], 0.0);
    hood(m, &pen(0x4f49a8, mat::SHELL).part(2), &e, 0.0);
    let turns = 2.6;
    let first = m.nv;
    sheet(m, &pen(0, mat::SHELL).part(2).yaw(0.72), 18, 54, |u, v| {
        let n = v * turns;
        // Over the head it keeps its size, and winds in on both sides from there.
        let big = 0.265 * exp_neg(0.78 * max(n - 0.42, 0.0));
        let end = max((v - 0.95) / 0.05, 0.0);
        let grow = sat(1.0 - end * end).sqrt();
        let (a, round) = (n * TAU - 0.30, u * TAU);
        let far = big + if cos(round) > 0.0 { 1.04 } else { 0.62 } * big * cos(round) * grow;
        v3(sin(round) * (0.530 + 0.085 * v) * grow, max(0.125 + 0.79 * sin(a) * far, -0.04), cos(a) * far - 0.015)
    });
    recolor(m, first, |_, v| {
        let band = 0.5 + 0.5 * sin(v * turns * TAU * 4.0 - 0.4);
        blend(blend(0x3f3a98, 0xd04a80, v * 1.7), 0xf0b04c, smooth(0.74, 0.90, band))
    });
    ring(m, &pen(0xf0c070, mat::SHELL).part(1).at(0.0, -0.015, 0.0).size(1.0, 0.9, 0.975), 0.535, 0.045, 26, 6);
    stem(m, 0xe0a04c);
    m.end();
    // A bellflower turned over.
    m.begin();
    let first = m.nv;
    sheet(m, &pen(0x6f62d6, mat::CLOTH), 40, 14, |u, v| {
        let a = u * TAU;
        let (k, far) = (0.5 - 0.5 * cos(5.0 * a), sat(1.0 - v * 1.35));
        let edge = far * far * far;
        let el = v * HALF;
        let r = 0.500 * cos(el) * (1.0 + 0.10 * sin(el * 2.0)) + edge * (0.05 + 0.150 * k);
        v3(sin(a) * r, 0.02 + 0.440 * sin(el) - edge * 0.030 * k, cos(a) * r * 0.97)
    });
    recolor(m, first, |u, v| {
        let k = 0.5 - 0.5 * cos(5.0 * u * TAU);
        blend(blend(0xa796f4, 0x5a4cc4, sat(v * 1.6)), 0xd6c8ff, smooth(0.90, 1.0, k) * sat(1.0 - v * 1.2) * 0.8)
    });
    for k in 0..5 {
        pad(m, &pen(0x5aa850, mat::PLAIN).part(1 + k % 2).at(0.0, 0.468, 0.0).yaw((k as f32 + 0.5) / 5.0 * TAU), 0.30, 0.070, 0.018, 0.075, false);
    }
    stem(m, 0x4f9a46);
    let k = m.end();
    m.mesh[k].two = 1;
}

// ---------------------------------------------------------------- critters
fn bunny(m: &mut Meshes) {
    let fur = pen(0xe2a8bc, mat::PUFF);
    let cloud = pen(0xf4ecf8, mat::PUFF);
    let pink = pen(0xea6f8c, mat::PLAIN);
    egg([0.0, 0.150, -0.02], [0.150, 0.145, 0.155], 0.12).skin(m, &fur, 16, 9);
    let head = egg([0.0, 0.335, 0.03], [0.160, 0.130, 0.140], 0.04);
    head.skin(m, &fur.part(1), 16, 9);
    // One ear up, one that gave in.
    let up = |t: f32| (bend([-0.065, 0.430, 0.0], [-0.095, 0.510, 0.0], [-0.090, 0.580, -0.03], t), 0.026 + 0.024 * sin(t * 2.6));
    let over = |t: f32| (bend([0.065, 0.430, 0.0], [0.105, 0.625, -0.01], [0.215, 0.450, 0.02], t), 0.026 + 0.024 * sin(t * 2.6));
    let q = fur.part(2).size(1.0, 1.0, 0.72);
    tube(m, &q, 9, 8, up);
    tube(m, &q, 9, 10, over);
    let q = pink.part(3).at(0.0, 0.0, 0.026).size(1.0, 1.0, 0.40);
    tube(m, &q, 7, 6, |t| (up(0.15 + 0.75 * t).0, 0.027 * sin(0.5 + t * 2.0)));
    tube(m, &q, 7, 8, |t| (over(0.15 + 0.78 * t).0 + v3(0.0, 0.0, 0.004), 0.027 * sin(0.5 + t * 2.0)));
    head.eyes(m, &fur, 0.48, 0.02, 0.033, 0x8a4a8a);
    head.cheeks(m, &pink.ink(0xf0708a), 0.82, -0.26, 0.024);
    head.patch(m, &cloud.part(12), [0.0, -0.26], [0.34, 0.26], 0.012);
    orb(m, &head.on(&pink.part(4), 0.0, -0.10).at(0.0, 0.0, 0.010).size(0.017, 0.012, 0.011), 8, 5);
    let near = egg([0.0, 0.335, 0.03], [0.170, 0.140, 0.151], 0.04);
    near.smile(m, &pen(0x7a3a5a, mat::PLAIN), -0.24, [0.10, 0.10], true, 0.0050);
    // A collar and a tail of cloud.
    for k in 0..7 {
        let a = k as f32 / 7.0 * TAU;
        fluff(m, &cloud.part(5 + k as u32 % 2).at(sin(a) * 0.085, 0.222, 0.005 + cos(a) * 0.085).size(0.055, 0.042, 0.055), 8, 5, 0.12, 2.0, k as f32);
    }
    fluff(m, &cloud.part(7).at(0.0, 0.110, -0.185).size(0.066, 0.064, 0.060), 9, 6, 0.14, 2.0, 3.0);
    for s in [-1.0f32, 1.0] {
        ball(m, &cloud.part(7), [s * 0.085, 0.030, 0.095], [0.046, 0.030, 0.075]);
        ball(m, &fur.part(8), [s * 0.052, 0.135, 0.128], [0.030, 0.038, 0.028]);
    }
}
fn frog(m: &mut Meshes) {
    let skin = pen(0x5aa83e, mat::PLAIN);
    let pale = pen(0xe4dc96, mat::PLAIN);
    let body = egg([0.0, 0.110, -0.01], [0.150, 0.110, 0.140], 0.10);
    body.skin(m, &skin, 16, 9);
    body.patch(m, &pale.part(1), [0.0, 0.0], [0.80, 0.90], 0.006);
    let head = egg([0.0, 0.225, 0.025], [0.185, 0.108, 0.150], 0.14);
    head.skin(m, &skin.part(2), 20, 10);
    head.patch(m, &pale.part(1), [0.0, -0.50], [0.95, 0.42], 0.005);
    for s in [-1.0f32, 1.0] {
        let e = egg([s * 0.098, 0.305, 0.055], [0.058, 0.056, 0.055], 0.0);
        e.skin(m, &skin.part(2), 12, 7);
        e.eye(m, &skin, s * 0.16, 0.06, 0.040, 0x8a5a20);
        limb(m, &skin.part(4), [s * 0.115, 0.120, 0.06], [s * 0.165, 0.070, 0.12], [s * 0.120, 0.022, 0.150], 0.030, 0.024);
        ball(m, &skin.part(5), [s * 0.150, 0.062, -0.02], [0.060, 0.060, 0.090]);
        ball(m, &skin.part(6), [s * 0.185, 0.018, 0.065], [0.052, 0.018, 0.060]);
    }
    head.line(m, &pen(0x2c4a26, mat::PLAIN).part(11), [0.0, -0.02], [0.62, 0.34], PI + 0.12, TAU - 0.12, 0.0060);
    head.cheeks(m, &pen(0xf08a7a, mat::PLAIN), 0.86, -0.02, 0.028);
    // A lily leaf for a hat, with a small flower.
    let q = pen(0x2f8a5c, mat::PLAIN).part(7).at(0.0, 0.366, 0.000).pitch(0.10).roll(0.07);
    let first = m.nv;
    sheet(m, &q, 26, 5, |u, v| {
        // Around once but for a notch, over the top and back below.
        let a = 0.22 + u * (TAU - 0.44) + 2.5;
        let r = sin(v * PI) * 0.195;
        v3(sin(a) * r, 0.032 - 0.95 * r * r - 0.011 * cos(v * PI) + 0.004 * sin(a * 7.0) * (r * 5.0), cos(a) * r)
    });
    recolor(m, first, |u, v| blend(0x3a9c58, 0xa4dc84, smooth(0.6, 1.0, cos(u * TAU * 9.0)) * 0.7 * sat(v * 4.0 - 2.0)));
    for (e, a, el, r) in [(&head, 2.45f32, 0.34, 0.15), (&body, -2.70, 0.42, 0.24), (&body, 2.95, 0.02, 0.17), (&body, -2.85, -0.22, 0.13)] {
        e.patch(m, &pen(0x3f8a34, mat::PLAIN).part(10), [a, el], [r, r * 1.1], 0.004);
    }
    let q = pen(0xf08ab0, mat::PLAIN).part(8).at(0.055, 0.392, 0.045).pitch(0.30);
    for k in 0..6 {
        pad(m, &q.part(12 + k % 2).yaw(k as f32 / 6.0 * TAU).pitch(-0.75), 0.066, 0.024, 0.008, -0.010, false);
    }
    orb(m, &q.ink(0xffc83c).at(0.0, 0.020, 0.0).size(0.017, 0.018, 0.017), 8, 5);
}
fn duck(m: &mut Meshes) {
    let down = pen(0xf0b424, mat::PLAIN);
    let bill = pen(0xe8702a, mat::PLAIN);
    egg([0.0, 0.150, -0.02], [0.155, 0.125, 0.185], 0.10).skin(m, &down, 16, 9);
    // The tail points up.
    tube(m, &down, 10, 6, |t| (bend([0.0, 0.17, -0.12], [0.0, 0.17, -0.22], [0.0, 0.27, -0.255], t), 0.082 * (1.0 - 0.80 * t)));
    let head = egg([0.0, 0.350, 0.055], [0.135, 0.125, 0.130], 0.0);
    head.skin(m, &down.part(1), 16, 9);
    head.eyes(m, &down, 0.62, 0.10, 0.030, 0x8a5a20);
    head.cheeks(m, &pen(0xf07a50, mat::PLAIN), 0.88, -0.20, 0.024);
    orb(m, &bill.part(3).at(0.0, 0.322, 0.170).pitch(0.10).size(0.056, 0.020, 0.062), 12, 7);
    orb(m, &bill.ink(0xc4502a).part(4).at(0.0, 0.304, 0.166).pitch(0.22).size(0.042, 0.013, 0.048), 10, 6);
    // Three feathers that never lie down.
    for (k, a) in [-0.45f32, 0.0, 0.45].iter().enumerate() {
        limb(m, &down.part(1), [0.0, 0.465, 0.03], [sin(*a) * 0.03, 0.515, 0.03], [sin(*a) * 0.075, 0.520 + 0.016 * (k % 2) as f32, 0.055], 0.014, 0.006);
    }
    for s in [-1.0f32, 1.0] {
        pad(m, &down.ink(0xe09a1c).part(5).at(s * 0.140, 0.185, 0.075).yaw(PI - s * 0.16).pitch(-0.22).roll(-s * HALF), 0.215, 0.078, 0.026, 0.0, false);
        orb(m, &bill.part(6).at(s * 0.068, 0.014, 0.045).yaw(s * 0.22).size(0.044, 0.014, 0.066), 9, 5);
        limb(m, &bill.part(6), [s * 0.064, 0.060, 0.0], [s * 0.066, 0.03, 0.0], [s * 0.066, 0.016, 0.01], 0.015, 0.015);
    }
    // A blue kerchief.
    let blue = pen(0x3f86d0, mat::CLOTH).part(7);
    ring(m, &blue.at(0.0, 0.250, 0.035).pitch(0.10), 0.098, 0.026, 14, 5);
    for s in [-1.0f32, 1.0] {
        pad(m, &blue.part(8).at(0.0, 0.246, 0.140).yaw(s * 1.15).pitch(0.35), 0.082, 0.030, 0.014, 0.0, true);
    }
    ball(m, &blue.ink(0xffffff).part(9), [0.0, 0.246, 0.146], [0.018, 0.018, 0.014]);
}
fn hedgehog(m: &mut Meshes) {
    let skin = pen(0xe0b084, mat::PLAIN);
    let coat = pen(0x6a4032, mat::PLAIN);
    let body = egg([0.0, 0.155, -0.03], [0.170, 0.145, 0.185], 0.0);
    body.skin(m, &coat, 16, 9);
    let face = egg([0.0, 0.130, 0.075], [0.135, 0.112, 0.118], 0.0);
    face.skin(m, &skin.part(1), 16, 9);
    tube(m, &skin.part(1), 9, 4, |t| (v3(0.0, 0.118 + 0.016 * t, 0.15 + 0.075 * t), 0.056 - 0.030 * t));
    orb(m, &pen(INK, mat::SHELL).part(2).at(0.0, 0.140, 0.240).size(0.024, 0.021, 0.020), 9, 6);
    face.eyes(m, &skin, 0.56, 0.16, 0.028, 0x7a4a30);
    face.cheeks(m, &pen(BLUSH, mat::PLAIN), 0.84, -0.18, 0.022);
    egg([0.0, 0.118, 0.160], [0.056, 0.056, 0.062], 0.0).smile(m, &pen(0x5a2c34, mat::PLAIN), -0.40, [0.42, 0.30], false, 0.0050);
    // Rows of spines from the brow to the ground behind.
    for row in 0..6 {
        let slant = row as f32 * 0.50 - 0.42;
        for k in 0..9 {
            let side = (k as f32 - 4.0) / 4.0 * 1.38 + if row % 2 == 0 { 0.0 } else { 0.17 };
            // Around the axis from ear to ear.
            let d = v3(sin(side), cos(side) * cos(slant), -cos(side) * sin(slant));
            if d.y < -0.50 {
                continue;
            }
            let (az, el) = (atan2(d.x, d.z), atan2(d.y, (d.x * d.x + d.z * d.z).sqrt()));
            let first = m.nv;
            sheet(m, &body.on(&coat.part(3 + (row as u32 + k as u32) % 3), az, el).pitch(HALF - 0.42), 6, 3, |u, v| {
                let r = 0.041 * (1.0 - v * v * (0.45 + 0.55 * v));
                v3(sin(u * TAU) * r, 0.108 * v - 0.016, cos(u * TAU) * r)
            });
            recolor(m, first, |_, v| blend(0x5e3628, 0xd8a070, smooth(0.35, 1.0, v)));
        }
    }
    for s in [-1.0f32, 1.0] {
        orb(m, &skin.part(6).at(s * 0.108, 0.215, 0.088).yaw(s * 0.5).size(0.032, 0.032, 0.016), 9, 6);
        ball(m, &skin.part(7), [s * 0.075, 0.016, 0.105], [0.036, 0.018, 0.048]);
        ball(m, &skin.part(8), [s * 0.060, 0.070, 0.178], [0.022, 0.026, 0.020]);
    }
    // What stuck to it on the way: a leaf and two berries.
    pad(m, &pen(0x5cae46, mat::PLAIN).part(9).at(-0.015, 0.345, -0.045).yaw(-0.9).pitch(-0.16), 0.160, 0.054, 0.012, 0.030, false);
    for (k, b) in [[0.030f32, 0.352, -0.030], [0.072, 0.334, 0.004]].iter().enumerate() {
        orb(m, &pen(0xd8303c, mat::SHELL).part(10 + k as u32).at(b[0], b[1], b[2]).size(0.034, 0.034, 0.034), 10, 6);
    }
}
/// A line over the back of an egg at `z` from its middle, between two angles from the top.
fn hoop(m: &mut Meshes, p: &Pen, e: &Egg, z: f32, from: f32, to: f32, thin: f32) {
    let e = *e;
    tube(m, p, 5, 8, |t| {
        let (a, k) = (mix(from, to, t), (1.0 - z * z).sqrt());
        (v3(e.c.x + sin(a) * k * (e.r.x + thin * 0.1), e.c.y + cos(a) * k * (e.r.y + thin * 0.1), e.c.z + z * e.r.z), thin * (0.35 + 0.65 * sin(sat(t) * PI)))
    });
}
fn cat(m: &mut Meshes) {
    let fur = pen(0xd8802e, mat::PLAIN);
    let dark = pen(0xa04e1c, mat::PLAIN);
    let cream = pen(CREAM, mat::PLAIN);
    // A loaf.
    let body = egg([0.0, 0.118, -0.045], [0.160, 0.122, 0.215], 0.16);
    body.skin(m, &fur, 18, 11);
    for z in [-0.62f32, -0.28, 0.06] {
        hoop(m, &dark.part(1), &body, z, -1.0, 1.0, 0.017);
    }
    let head = egg([0.0, 0.228, 0.135], [0.142, 0.115, 0.118], 0.06);
    head.skin(m, &fur.part(2), 16, 9);
    for s in [-1.0f32, 1.0] {
        let q = fur.part(2).at(s * 0.088, 0.305, 0.125).roll(-s * 0.32);
        m.lathe(&q.size(1.0, 1.0, 0.55), 8, &[[0.050, -0.01], [0.036, 0.040], [0.007, 0.080], [0.0, 0.084]]);
        m.lathe(&q.ink(0xf0a090).part(3).at(0.0, 0.0, 0.014).size(1.0, 1.0, 0.45), 7, &[[0.032, 0.0], [0.022, 0.034], [0.004, 0.062], [0.0, 0.064]]);
        orb(m, &cream.part(4 + if s < 0.0 { 0 } else { 1 }).at(s * 0.027, 0.196, 0.238).size(0.036, 0.027, 0.026), 9, 6);
        ball(m, &cream.part(6), [s * 0.052, 0.026, 0.150], [0.040, 0.027, 0.046]);
        for k in 0..2 {
            limb(m, &pen(0xfff4e0, mat::PLAIN).part(7), [s * 0.055, 0.200 - 0.010 * k as f32, 0.244], [s * 0.10, 0.206 - 0.018 * k as f32, 0.240], [s * 0.150, 0.208 - 0.034 * k as f32, 0.215], 0.0028, 0.0018);
        }
    }
    orb(m, &pen(0xe06a74, mat::PLAIN).part(8).at(0.0, 0.216, 0.260).size(0.015, 0.010, 0.010), 8, 5);
    head.shut(m, &pen(INK, mat::PLAIN), 0.50, 0.04, [0.19, 0.20], 1.0, 0.0058);
    head.cheeks(m, &pen(0xf07a6a, mat::PLAIN), 0.86, -0.22, 0.022);
    for (a, long) in [(-0.17f32, 0.18), (0.0, 0.26), (0.17, 0.18)] {
        head.line(m, &dark.part(1), [a, 0.74], [0.0, long], -HALF, HALF, 0.0075);
    }
    // The tail comes around to the front.
    let first = m.nv;
    tube(m, &fur.part(9), 9, 16, |t| {
        let a = PI + 0.25 - t * 2.35;
        (v3(sin(a) * -0.195, 0.042 + 0.012 * t, -0.045 + cos(a) * 0.235), 0.040 - 0.004 * t)
    });
    recolor(m, first, |_, v| if v > 0.80 { CREAM } else if fract(v * 6.0) < 0.36 { 0xa04e1c } else { 0xd8802e });
}
fn squirrel(m: &mut Meshes) {
    let fur = pen(0xb4562a, mat::PLAIN);
    let cream = pen(CREAM, mat::PLAIN);
    let body = egg([0.0, 0.155, 0.0], [0.115, 0.145, 0.110], 0.16);
    body.skin(m, &fur, 16, 10);
    body.patch(m, &cream.part(1), [0.0, 0.02], [0.78, 0.95], 0.006);
    let head = egg([0.0, 0.345, 0.030], [0.138, 0.115, 0.122], 0.08);
    head.skin(m, &fur.part(2), 16, 9);
    head.patch(m, &cream.part(3), [0.0, -0.46], [0.86, 0.46], 0.004);
    head.eyes(m, &fur, 0.52, 0.08, 0.032, 0x7a4a30);
    head.cheeks(m, &pen(BLUSH, mat::PLAIN), 0.86, -0.20, 0.024);
    orb(m, &head.on(&pen(INK, mat::SHELL).part(4), 0.0, -0.08).size(0.017, 0.012, 0.012), 8, 5);
    egg([0.0, 0.345, 0.030], [0.142, 0.119, 0.126], 0.08).smile(m, &pen(0x5a2c34, mat::PLAIN), -0.23, [0.10, 0.10], true, 0.0050);
    for s in [-1.0f32, 1.0] {
        let q = fur.part(2).at(s * 0.082, 0.425, 0.015).roll(-s * 0.22);
        m.lathe(&q.size(1.0, 1.0, 0.6), 8, &[[0.040, -0.01], [0.036, 0.035], [0.012, 0.085], [0.0, 0.112]]);
        m.lathe(&q.ink(0xf0b48c).part(3).at(0.0, 0.004, 0.014).size(1.0, 1.0, 0.5), 7, &[[0.026, 0.0], [0.022, 0.028], [0.0, 0.064]]);
        limb(m, &fur.part(5), [s * 0.090, 0.225, 0.03], [s * 0.140, 0.165, 0.09], [s * 0.056, 0.172, 0.140], 0.030, 0.023);
        ball(m, &fur.part(6), [s * 0.090, 0.060, 0.045], [0.050, 0.060, 0.070]);
        ball(m, &fur.ink(0x8a3e20).part(7), [s * 0.080, 0.018, 0.090], [0.036, 0.018, 0.058]);
    }
    // The tail, larger than its owner.
    let first = m.nv;
    tube(m, &fur.part(8).size(1.15, 1.0, 1.0), 14, 18, |t| {
        (v3(0.0, 0.055 + 0.42 * t - 0.03 * t * t * t, -0.085 - 0.175 * sin(t * 2.3) - 0.10 * t * t * t), 0.042 + 0.082 * sin(sat(t * 0.90 + 0.02) * PI))
    });
    recolor(m, first, |u, v| blend(blend(0xa84c24, 0xd07a3c, v), 0xf4c890, smooth(0.60, 0.98, -cos(u * TAU)) * 0.9 * smooth(0.05, 0.25, v)));
    // An acorn for later.
    let q = pen(0xc87f30, mat::SHELL).part(9).at(0.0, 0.196, 0.160).pitch(0.10);
    m.lathe(&q, 11, &[[0.0, -0.052], [0.010, -0.046], [0.036, -0.018], [0.040, 0.014], [0.030, 0.022]]);
    bowl(m, &q.ink(0x6a4026).of(mat::PLAIN).part(10).at(0.0, 0.010, 0.0).size(0.048, 0.036, 0.048), 11, 4, 0.42, 1.0);
    limb(m, &q.ink(0x6a4026).of(mat::PLAIN).part(10), [0.0, 0.040, 0.0], [0.0, 0.055, 0.0], [0.006, 0.066, 0.0], 0.007, 0.006);
}
fn turtle(m: &mut Meshes) {
    let skin = pen(0x6cbc92, mat::PLAIN);
    let head = egg([0.0, 0.200, 0.245], [0.112, 0.098, 0.105], 0.0);
    head.skin(m, &skin, 16, 9);
    limb(m, &skin, [0.0, 0.10, 0.10], [0.0, 0.10, 0.19], [0.0, 0.165, 0.225], 0.070, 0.062);
    head.eyes(m, &skin, 0.54, 0.12, 0.029, 0x7a5a20);
    head.cheeks(m, &pen(0xf08a7a, mat::PLAIN), 0.82, -0.18, 0.022);
    head.smile(m, &pen(0x2a5a4a, mat::PLAIN), -0.16, [0.22, 0.22], false, 0.0050);
    for s in [-1.0f32, 1.0] {
        for (z, a) in [(0.125f32, 0.5), (-0.150, 2.5)] {
            limb(m, &skin.part(1), [s * 0.115, 0.080, z * 0.8], [s * 0.175, 0.070, z], [s * (0.175 + 0.01 * a), 0.034, z * 1.15], 0.050, 0.044);
        }
    }
    limb(m, &skin.part(1), [0.0, 0.070, -0.18], [0.0, 0.060, -0.25], [0.0, 0.080, -0.285], 0.028, 0.010);
    orb(m, &pen(0xe6cc8c, mat::PLAIN).part(2).at(0.0, 0.092, -0.030).size(0.182, 0.055, 0.205), 16, 6);
    // The shell and its plates.
    let shell = egg([0.0, 0.098, -0.030], [0.205, 0.165, 0.228], 0.0);
    let e = shell;
    sheet(m, &pen(0x5a7a34, mat::PLAIN).part(3), 24, 7, |u, v| e.point(u * TAU, mix(-0.08, HALF, v), 0.0));
    ring(m, &pen(0xc89a4a, mat::PLAIN).part(4).at(0.0, 0.094, -0.030).size(1.0, 0.9, 1.11), 0.202, 0.024, 22, 5);
    for k in 0..7 {
        let a = (k as f32 + 0.5) / 7.0 * TAU;
        shell.patch(m, &pen(if k % 2 == 0 { 0x8aac44 } else { 0x9cba50 }, mat::PLAIN).part(5 + k % 2), [a, 0.46], [0.36, 0.27], 0.010);
    }
    // A garden: grass, a red mushroom, two flowers and a young tree.
    fluff(m, &pen(0x54ae42, mat::PLAIN).part(7).at(0.0, 0.250, -0.030).size(0.118, 0.036, 0.130), 14, 6, 0.16, 2.6, 4.0);
    let q = pen(0xf4e4c4, mat::PLAIN).part(8).at(0.060, 0.270, 0.022).roll(-0.10);
    m.lathe(&q, 7, &[[0.014, 0.0], [0.012, 0.045]]);
    bowl(m, &q.ink(0xd8362e).part(9).at(0.0, 0.034, 0.0).size(0.040, 0.036, 0.040), 11, 5, 0.42, 1.0);
    for k in 0..3 {
        let a = k as f32 * 2.1 + 0.5;
        bead(m, &q.ink(0xffffff).part(10), [sin(a) * 0.024, 0.060, cos(a) * 0.024], [0.0075, 0.005, 0.0075]);
    }
    for (x, z, c) in [(-0.066f32, 0.030, 0xf070a0), (0.010, 0.078, 0xffffff)] {
        let q = pen(c, mat::PLAIN).part(11).at(x, 0.300, z).pitch(0.45);
        limb(m, &q.ink(0x3f8a3c), [0.0, 0.0, 0.0], [0.0, -0.02, 0.0], [0.0, -0.04, -0.01], 0.005, 0.005);
        for j in 0..5 {
            let a = j as f32 / 5.0 * TAU;
            orb(m, &q.part(12).at(sin(a) * 0.016, 0.004, cos(a) * 0.016).size(0.012, 0.006, 0.012), 5, 3);
        }
        orb(m, &q.ink(0xffc02c).part(13).at(0.0, 0.008, 0.0).size(0.009, 0.007, 0.009), 6, 4);
    }
    let q = pen(0x7a5236, mat::PLAIN).part(13).at(-0.012, 0.268, -0.062);
    limb(m, &q, [0.0, 0.0, 0.0], [0.010, 0.05, 0.0], [0.0, 0.085, 0.0], 0.013, 0.009);
    for (k, b) in [[0.0f32, 0.125, 0.0, 0.052], [0.036, 0.098, 0.012, 0.036], [-0.036, 0.100, -0.008, 0.038]].iter().enumerate() {
        fluff(m, &q.ink([0x6cc04a, 0x58ac40, 0x58ac40][k]).part(14 + k as u32 % 2).at(b[0], b[1], b[2]).size(b[3], b[3] * 0.9, b[3]), 9, 6, 0.15, 2.0, k as f32);
    }
}
fn crab(m: &mut Meshes) {
    let red = pen(0xd8482c, mat::PLAIN);
    let body = egg([0.0, 0.130, 0.0], [0.190, 0.108, 0.140], 0.12);
    body.skin(m, &red, 20, 10);
    body.patch(m, &pen(0xf2b27a, mat::PLAIN).part(1), [0.0, -0.52], [0.90, 0.44], 0.005);
    for s in [-1.0f32, 1.0] {
        limb(m, &red.part(2), [s * 0.062, 0.215, 0.050], [s * 0.066, 0.245, 0.055], [s * 0.070, 0.268, 0.060], 0.022, 0.020);
        let e = egg([s * 0.072, 0.290, 0.062], [0.044, 0.046, 0.042], 0.0);
        e.skin(m, &pen(0xfff4e4, mat::PLAIN).part(3), 10, 6);
        e.eye(m, &red, s * 0.06, 0.0, 0.034, 0x7a3a30);
        // The claw: a fat finger and a thin one.
        limb(m, &red.part(4), [s * 0.165, 0.130, 0.055], [s * 0.245, 0.110, 0.085], [s * 0.250, 0.190, 0.095], 0.026, 0.024);
        orb(m, &red.part(5).at(s * 0.262, 0.225, 0.100).size(0.060, 0.056, 0.042), 11, 7);
        limb(m, &red.part(5), [s * 0.292, 0.235, 0.100], [s * 0.345, 0.305, 0.100], [s * 0.262, 0.345, 0.105], 0.038, 0.009);
        limb(m, &red.part(6), [s * 0.232, 0.245, 0.100], [s * 0.200, 0.300, 0.100], [s * 0.236, 0.330, 0.105], 0.026, 0.007);
        for k in 0..3 {
            let z = 0.045 - 0.065 * k as f32;
            let out = 0.265 - 0.018 * k as f32;
            limb(m, &red.ink(0xc03c26).part(7 + k as u32 % 2), [s * 0.145, 0.095, z * 0.9], [s * out, 0.120, z * 1.3], [s * out, 0.014, z * 1.55], 0.020, 0.010);
        }
    }
    body.smile(m, &pen(0x6a1c1c, mat::PLAIN), 0.06, [0.18, 0.24], false, 0.0058);
    body.cheeks(m, &pen(0xf88a70, mat::PLAIN), 0.52, 0.02, 0.026);
    // Freckles, and a starfish that sits where it likes.
    for (a, e) in [(2.4f32, 0.70), (-2.6, 0.55), (3.1, 0.30)] {
        body.patch(m, &pen(0xf08a50, mat::PLAIN).part(8), [a, e], [0.13, 0.15], 0.003);
    }
    star(m, &body.on(&pen(0xf6c040, mat::PLAIN).part(9), -0.90, 1.02).at(0.0, 0.0, 0.006).roll(0.3), 25, 6, 0.050, 0.024, 0.016);
}
fn owl(m: &mut Meshes) {
    let brown = pen(0x7c5240, mat::PLAIN);
    let cream = pen(CREAM, mat::PLAIN);
    let body = egg([0.0, 0.225, 0.0], [0.175, 0.205, 0.160], 0.08);
    body.skin(m, &brown, 16, 9);
    body.patch(m, &cream.part(1), [0.0, -0.50], [0.86, 0.62], 0.005);
    // The face is a heart of two discs.
    for s in [-1.0f32, 1.0] {
        body.patch(m, &cream.part(2), [s * 0.36, 0.42], [0.46, 0.40], 0.012);
        let q = body.on(&pen(0xf0a426, mat::SHELL).part(3), s * 0.37, 0.42).at(0.0, 0.0, 0.010);
        disc(m, &q.size(0.056, 0.058, 0.020), 18);
        disc(m, &q.ink(INK).of(mat::PLAIN).part(4).at(-s * 0.003, 0.0, 0.009).size(0.038, 0.041, 0.018), 16);
        disc(m, &q.ink(0xffffff).of(mat::GLOW).part(4).at(-0.013, 0.016, 0.023).size(0.012, 0.013, 0.007), 9);
        disc(m, &q.ink(0xffffff).of(mat::GLOW).part(4).at(0.012, -0.014, 0.024).size(0.006, 0.006, 0.005), 6);
        // Tufts, wings and feet.
        m.lathe(&brown.part(5).at(s * 0.095, 0.385, 0.030).roll(-s * 0.55).pitch(-0.10).size(1.0, 1.0, 0.6), 8, &[[0.050, -0.02], [0.038, 0.030], [0.013, 0.066], [0.0, 0.078]]);
        pad(m, &brown.ink(0x5e3a30).part(6).at(s * 0.158, 0.300, 0.020).yaw(PI).pitch(1.32).roll(HALF).yaw(s * 0.06), 0.235, 0.088, 0.026, 0.0, false);
        for k in 0..3 {
            bead(m, &pen(0xe89030, mat::PLAIN).part(7 + k % 2), [s * 0.062 + (k as f32 - 1.0) * 0.024, 0.014, 0.088], [0.014, 0.014, 0.034]);
        }
        bead(m, &pen(0xe89030, mat::PLAIN).part(7), [s * 0.062, 0.040, 0.062], [0.026, 0.030, 0.026]);
    }
    m.lathe(&body.on(&pen(0xe88a24, mat::SHELL).part(8), 0.0, 0.28).at(0.0, 0.014, 0.006).pitch(2.75), 8, &[[0.024, 0.0], [0.019, 0.022], [0.0, 0.052]]);
    for a in [-0.42f32, 0.42, 0.0] {
        pad(m, &brown.ink(if a == 0.0 { 0x5e3a30 } else { 0x6c4638 }).part(if a == 0.0 { 11 } else { 12 }).at(0.0, 0.105, -0.115).yaw(PI + a).pitch(0.62), 0.135, 0.036, 0.012, 0.0, true);
    }
    // Feathers on its chest.
    for (el, n) in [(-0.22f32, 3), (-0.48, 4), (-0.74, 3)] {
        for k in 0..n {
            body.line(m, &pen(0xa06a48, mat::PLAIN).part(9), [(k as f32 - (n as f32 - 1.0) * 0.5) * 0.34, el], [0.085, 0.085], PI + 0.2, TAU - 0.2, 0.0058);
        }
    }
    body.cheeks(m, &pen(BLUSH, mat::PLAIN), 0.52, 0.10, 0.024);
}
fn salamander(m: &mut Meshes) {
    let red = pen(0xb83a34, mat::PLAIN);
    let spine = |t: f32| {
        // From the neck back, with a long tail that swings aside and up.
        let far = smooth(0.42, 1.0, t);
        let w = mix(0.074, 0.090, smooth(0.0, 0.25, t)) * (1.0 - 0.80 * smooth(0.36, 1.0, t));
        (v3(0.20 * sin(far * 4.4) * (0.35 + 0.65 * far), 0.088 + 0.185 * far * far * far - 0.040 * smooth(0.38, 0.72, t), 0.160 - 0.860 * t + 0.10 * far * far * far), w)
    };
    tube(m, &red, 14, 20, spine);
    let head = egg([0.0, 0.142, 0.235], [0.128, 0.090, 0.140], 0.04);
    head.skin(m, &red, 16, 9);
    head.patch(m, &pen(0xf2c08a, mat::PLAIN).part(1), [0.0, -0.62], [1.05, 0.44], 0.002);
    for s in [-1.0f32, 1.0] {
        let e = egg([s * 0.080, 0.196, 0.255], [0.040, 0.040, 0.042], 0.0);
        e.skin(m, &red, 10, 6);
        e.eye(m, &red, s * 0.38, 0.06, 0.029, 0xc06a20);
        for (z, fore) in [(0.085f32, 1.0f32), (-0.185, -1.0)] {
            limb(m, &red.part(2), [s * 0.050, 0.080, z], [s * 0.120, 0.090, z + 0.02 * fore], [s * 0.135, 0.022, z + 0.045 * fore], 0.032, 0.024);
            for k in 0..3 {
                let a = (k as f32 - 1.0) * 0.6;
                bead(m, &pen(0xffb43a, mat::GLOW).part(3), [s * (0.150 + 0.026 * cos(a)), 0.013, z + 0.050 * fore + 0.034 * sin(a)], [0.015, 0.012, 0.015]);
            }
        }
    }
    egg([0.0, 0.142, 0.235], [0.131, 0.093, 0.143], 0.04).smile(m, &pen(0x5a1418, mat::PLAIN), -0.04, [0.36, 0.26], false, 0.0055);
    head.cheeks(m, &pen(0xf4785a, mat::PLAIN), 0.80, -0.06, 0.022);
    // Spots of ember along its back, and one at the tip of its tail.
    let spot = pen(0xffae34, mat::GLOW).part(7);
    for k in 0..7 {
        let (c, w) = spine(0.12 + 0.105 * k as f32);
        let a = if k % 2 == 0 { 0.42 } else { -0.42 };
        orb(m, &spot.at(c.x + sin(a) * w * 0.93, c.y + cos(a) * w * 0.93, c.z).roll(-a).size(0.030 - 0.0025 * k as f32, 0.010, 0.034 - 0.0025 * k as f32), 9, 5);
    }
    for (a, el, r) in [(0.0f32, 1.20, 0.019), (2.6, 0.95, 0.017), (-2.6, 0.95, 0.017)] {
        orb(m, &head.on(&spot, a, el).size(r, r * 1.2, 0.007), 8, 5);
    }
    let tip = spine(1.0).0;
    fluff(m, &spot.ink(0xffc850).at(tip.x, tip.y + 0.010, tip.z).size(0.036, 0.042, 0.036), 9, 6, 0.10, 1.6, 2.0);
}
fn fish(m: &mut Meshes) {
    let gold = pen(0xe2520f, mat::PLAIN);
    let fin = pen(0xf8b04c, mat::CLOTH);
    let body = egg([0.0, 0.0, 0.03], [0.108, 0.130, 0.170], 0.0);
    body.skin(m, &gold, 16, 9);
    // Rear end, narrowing to the tail.
    tube(m, &gold.size(0.78, 1.0, 1.0), 14, 6, |t| (v3(0.0, 0.004, -0.02 - 0.170 * t), mix(0.122, 0.034, t * (2.0 - t))));
    // White on its belly and saddle, as koi wear it.
    body.patch(m, &pen(0xf6ead6, mat::PLAIN).part(1), [0.0, -0.85], [1.30, 0.62], 0.004);
    body.patch(m, &pen(0xf6ead6, mat::PLAIN).part(1), [2.2, 0.95], [0.75, 0.40], 0.004);
    body.eyes(m, &gold, 0.80, 0.16, 0.034, 0x3f7ac0);
    body.cheeks(m, &pen(0xf87a6a, mat::PLAIN), 0.74, -0.20, 0.024);
    ring(m, &pen(0xf49a7a, mat::PLAIN).part(2).at(0.0, -0.012, 0.198).pitch(HALF).size(1.0, 1.0, 0.85), 0.018, 0.0105, 10, 5);
    ball(m, &pen(0x7a2420, mat::PLAIN).part(3), [0.0, -0.012, 0.194], [0.017, 0.014, 0.008]);
    // Fins like silk.
    let flat = fin.part(4).roll(HALF);
    for (a, long) in [(0.62f32, 0.230), (0.0, 0.180), (-0.62, 0.230)] {
        let first = m.nv;
        pad(m, &flat.part(if a == 0.0 { 5 } else { 4 }).at(0.0, 0.0, -0.150).yaw(PI + a), long, 0.062, 0.010, 0.0, true);
        recolor(m, first, |_, v| blend(0xf0802c, 0xffe0a0, v));
    }
    for (k, a) in [0.95f32, 0.55, 0.20].iter().enumerate() {
        let first = m.nv;
        pad(m, &flat.part(6 + k as u32 % 2).at(0.100, 0.0, 0.050 - 0.055 * k as f32).yaw(HALF + *a), 0.125 - 0.014 * k as f32, 0.040, 0.009, 0.0, true);
        recolor(m, first, |_, v| blend(0xf0802c, 0xffe0a0, v));
    }
    for s in [-1.0f32, 1.0] {
        let first = m.nv;
        pad(m, &fin.part(8).at(s * 0.092, -0.040, 0.060).yaw(s * 2.25).pitch(0.45), 0.135, 0.044, 0.009, 0.10, true);
        pad(m, &fin.part(8).at(s * 0.040, -0.108, 0.020).yaw(s * 2.70).pitch(0.85), 0.085, 0.028, 0.008, 0.10, true);
        recolor(m, first, |_, v| blend(0xf0802c, 0xffe0a0, v));
        for (a, el) in [(1.45f32, 0.10), (1.72, 0.32), (1.72, -0.12), (2.0, 0.10)] {
            body.line(m, &pen(0xf89a4a, mat::PLAIN).part(9), [s * a, el], [0.10 * s, 0.13], -1.2, 1.2, 0.0035);
        }
    }
}
fn bird(m: &mut Meshes) {
    let snow = pen(0xeedcc8, mat::PLAIN);
    let dusk = pen(0x4e3c48, mat::PLAIN);
    let body = egg([0.0, 0.160, 0.0], [0.148, 0.138, 0.146], 0.05);
    body.skin(m, &snow, 16, 9);
    body.patch(m, &pen(0x8a6470, mat::PLAIN).part(1), [PI, 0.30], [1.15, 0.72], 0.004);
    for s in [-1.0f32, 1.0] {
        body.eye(m, &snow, s * 0.50, 0.16, 0.021, 0x4a3a5a);
        body.patch(m, &dusk.part(2), [s * 1.62, 0.12], [0.36, 0.30], 0.005);
        for k in 0..3 {
            limb(m, &pen(0xc87a50, mat::PLAIN).part(5), [s * 0.045, 0.020, 0.02], [s * 0.045, 0.008, 0.03], [s * 0.045 + (k as f32 - 1.0) * 0.020, 0.006, 0.062], 0.007, 0.005);
        }
    }
    body.cheeks(m, &pen(0xf08a88, mat::PLAIN), 0.76, -0.06, 0.022);
    m.lathe(&body.on(&pen(0x3a2c30, mat::PLAIN).part(3), 0.0, 0.08).pitch(HALF + 0.20).size(1.15, 1.0, 0.9), 7, &[[0.015, -0.004], [0.010, 0.012], [0.0, 0.025]]);
    // A tail longer than the rest of it.
    for (k, a) in [0.16f32, -0.16, 0.0].iter().enumerate() {
        pad(m, &pen(if k == 2 { 0x40323e } else { 0xeadcd4 }, mat::PLAIN).part(6 + k as u32).at(0.0, 0.175 + 0.004 * k as f32, -0.110).yaw(PI + *a).pitch(-0.42), 0.215, 0.030, 0.008, 0.0, true);
    }
}
fn wings(m: &mut Meshes) {
    // The wing of the bird: three rows of feathers.
    m.begin();
    let q = pen(0x4a3a48, mat::PLAIN).yaw(HALF);
    for (k, (a, long, c)) in [(0.34f32, 0.185, 0x40323e), (0.62, 0.160, 0x4c3c48), (0.92, 0.130, 0x5a4854)].iter().enumerate() {
        pad(m, &q.ink(*c).part(1 + k as u32).yaw(*a), *long, 0.036, 0.007, 0.0, true);
    }
    pad(m, &q.ink(0x9a6e78).part(4).at(0.0, 0.004, 0.0).yaw(0.16), 0.165, 0.040, 0.011, 0.0, true);
    pad(m, &q.ink(0xf0e4da).part(5).at(0.0, 0.007, 0.0).yaw(0.02), 0.120, 0.026, 0.011, 0.0, true);
    let k = m.end();
    m.mesh[k].two = 1;
    // The wing of the butterfly: a large lobe ahead and a small one behind.
    m.begin();
    for (part, from, to, long) in [(1u32, 1.50f32, -0.12f32, 0.225f32), (2, 0.10, -1.45, 0.155)] {
        let first = m.nv;
        sheet(m, &pen(0xffffff, mat::CLOTH).part(part), 14, 9, |u, v| {
            let t = clamp(u, 0.0, 1.0);
            let a = mix(from, to, t);
            let r = long * v * (0.50 + 0.50 * sin(t * PI).sqrt()) * (1.0 + 0.030 * cos(t * PI * 8.0) * v);
            v3(cos(a) * r, 0.020 * sin(v * 2.4) - 0.004 * part as f32, sin(a) * r)
        });
        recolor(m, first, |u, v| {
            let side = 1.0 - smooth(0.0, 0.10, min(u, 1.0 - u));
            let edge = max(smooth(0.74, 0.86, v), side * smooth(0.2, 0.5, v));
            let vein = smooth(0.80, 1.0, cos(u * TAU * 4.0)) * smooth(0.15, 0.45, v) * 0.5;
            let dot = smooth(0.35, 0.75, -cos(u * TAU * 4.0)) * smooth(0.84, 0.90, v) * smooth(1.0, 0.95, v);
            let inner = blend(0xfff0c0, 0xffffff, v * 1.3);
            blend(blend(inner, 0x9a8cb4, max(edge, vein)), 0xffffff, dot)
        });
    }
    let k = m.end();
    m.mesh[k].two = 1;
}
/// A sleeping baby star, around its own middle.
fn starbaby(m: &mut Meshes) {
    let (big, small, thick) = (0.285, 0.185, 0.135);
    let first = m.nv;
    star(m, &pen(0xffcf52, mat::PLAIN), 45, 14, big, small, thick);
    recolor(m, first, |_, v| blend(0xf0a838, 0xffd868, v * 1.2));
    let at = |x: f32, y: f32, out: f32| {
        let r = star_rim(atan2(y, x), big, small);
        v3(x, y, thick * (1.0 - min((x * x + y * y) / (r * r), 0.95)).sqrt() + out)
    };
    let on = |p: Pen, x: f32, y: f32| {
        let c = at(x, y, 0.0);
        let n = (at(x + 0.004, y, 0.0) - at(x - 0.004, y, 0.0)).cross(at(x, y + 0.004, 0.0) - at(x, y - 0.004, 0.0)).norm();
        p.at(c.x, c.y, c.z).yaw(atan2(n.x, n.z)).pitch(-atan2(n.y, (n.x * n.x + n.z * n.z).sqrt()))
    };
    for s in [-1.0f32, 1.0] {
        tube(m, &pen(0x5a3424, mat::PLAIN).part(9), 5, 9, |t| {
            let a = mix(PI + 0.12, TAU - 0.12, t);
            (at(s * 0.074 + cos(a) * 0.030, 0.022 + sin(a) * 0.024, 0.002), 0.0062)
        });
        disc(m, &on(pen(0xf4766a, mat::PLAIN).part(10), s * 0.122, -0.026).size(0.030, 0.019, 0.007), 13);
    }
    tube(m, &pen(0x8a3a34, mat::PLAIN).part(11), 5, 8, |t| {
        let a = mix(PI + 0.25, TAU - 0.25, t);
        (at(cos(a) * 0.020, -0.028 + sin(a) * 0.017, 0.002), 0.0052)
    });
    // A nightcap on its topmost point.
    let q = pen(0x5b7fd8, mat::CLOTH).at(0.0, 0.175, 0.0).roll(-0.06);
    ring(m, &q.ink(0xfff6ea).of(mat::PUFF).part(12).size(1.0, 1.0, 0.88), 0.088, 0.024, 16, 5);
    let first = m.nv;
    tube(m, &q.part(13).size(1.0, 1.0, 0.88), 12, 16, |t| (bend([0.0, 0.0, 0.0], [-0.010, 0.250, 0.0], [0.150, 0.075, 0.03], t), 0.092 * (1.0 - 0.84 * t)));
    recolor(m, first, |_, v| if fract(v * 3.5) < 0.5 { 0x4a6cc8 } else { 0x8fb0f2 });
    orb(m, &q.ink(0xfff6ea).of(mat::PUFF).part(12).at(0.156, 0.062, 0.027).size(0.034, 0.034, 0.034), 9, 6);
}

/// One model for each of the functions, in their order.
pub fn make(m: &mut Meshes) {
    m.begin();
    otter(m, &pen(0, mat::PLAIN), false);
    m.end();
    m.begin();
    otter(m, &pen(0, mat::PLAIN).at(0.0, 0.12, 0.42).pitch(-HALF), true);
    m.end();
    m.begin();
    mole(m);
    m.end();
    m.begin();
    snail(m);
    m.end();
    m.begin();
    sheep(m);
    m.end();
    m.begin();
    imp(m);
    m.end();
    m.begin();
    imp_eyes(m);
    m.end();
    caps(m);
    for k in 0..12 {
        m.begin();
        match k {
            0 => bunny(m),
            1 => frog(m),
            2 => duck(m),
            3 => hedgehog(m),
            4 => cat(m),
            5 => squirrel(m),
            6 => turtle(m),
            7 => crab(m),
            8 => owl(m),
            9 => salamander(m),
            10 => fish(m),
            _ => bird(m),
        }
        m.end();
    }
    wings(m);
    m.begin();
    starbaby(m);
    m.end();
}
