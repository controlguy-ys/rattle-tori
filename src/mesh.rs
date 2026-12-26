//! Meshes made of rounded shapes. Every model in the world is built here from code.

use crate::math::*;

/// How a surface takes light. It travels in the top byte of a vertex's color.
pub mod mat {
    pub const PLAIN: u32 = 0;
    pub const GROUND: u32 = 1;
    pub const LEAF: u32 = 2;
    pub const ROCK: u32 = 3;
    pub const SHELL: u32 = 4;
    pub const FACE: u32 = 5;
    pub const GLOW: u32 = 6;
    pub const CRYSTAL: u32 = 7;
    pub const WATER: u32 = 8;
    pub const WOOD: u32 = 9;
    pub const BLADE: u32 = 10;
    pub const CLOTH: u32 = 11;
    pub const SHADE: u32 = 12;
    pub const LAMP: u32 = 13;
    pub const PUFF: u32 = 14;
    pub const WALL: u32 = 15;
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Vert {
    pub p: V3,
    pub n: V3,
    pub u: f32,
    pub v: f32,
    pub c: u32,
}

pub const MAX_VERTS: usize = 620_000;
pub const MAX_INDICES: usize = 3_000_000;
pub const MAX_MESHES: usize = 260;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Mesh {
    pub v0: u32,
    pub nv: u32,
    pub i0: u32,
    pub ni: u32,
    /// The farthest vertex from the origin.
    pub radius: f32,
    /// Seen from both sides.
    pub two: u32,
}

#[repr(C)]
pub struct Meshes {
    pub verts: [Vert; MAX_VERTS],
    pub index: [u32; MAX_INDICES],
    pub mesh: [Mesh; MAX_MESHES],
    pub nv: usize,
    pub ni: usize,
    pub nm: usize,
    /// 1 makes everything rounder, for a graphics card.
    pub fine: u32,
    /// Scratch for smoothing.
    pub sums: [V3; MAX_VERTS],
}

/// The transform and color of the shapes to come.
#[derive(Clone, Copy)]
pub struct Pen {
    pub m: M34,
    pub c: u32,
    pub mat: u32,
    /// Parts of one model with different numbers get an ink line between them.
    pub part: u32,
}
pub fn pen(c: u32, mat: u32) -> Pen {
    Pen { m: IDENT, c: hex(c), mat, part: 0 }
}
impl Pen {
    pub fn at(self, x: f32, y: f32, z: f32) -> Pen {
        Pen { m: self.m.moved(v3(x, y, z)), ..self }
    }
    pub fn size(self, x: f32, y: f32, z: f32) -> Pen {
        Pen { m: self.m.scaled(v3(x, y, z)), ..self }
    }
    pub fn yaw(self, a: f32) -> Pen {
        Pen { m: self.m.then(&M34::yaw(a, ZERO)), ..self }
    }
    pub fn pitch(self, a: f32) -> Pen {
        Pen { m: self.m.then(&M34::pitch(a)), ..self }
    }
    pub fn roll(self, a: f32) -> Pen {
        Pen { m: self.m.then(&M34::roll(a)), ..self }
    }
    pub fn ink(self, c: u32) -> Pen {
        Pen { c: hex(c), ..self }
    }
    pub fn of(self, mat: u32) -> Pen {
        Pen { mat, ..self }
    }
    pub fn part(self, part: u32) -> Pen {
        Pen { part: part & 15, ..self }
    }
}

impl Meshes {
    fn round(&self, sides: u32) -> u32 {
        // Four sides or fewer are meant to have corners.
        if self.fine == 0 || sides < 5 { sides } else { sides + sides / 4 + 6 }
    }
    fn rows(&self, rows: u32) -> u32 {
        if self.fine == 0 { rows } else { rows + rows / 2 + 1 }
    }
    pub fn vert(&mut self, pen: &Pen, p: V3, n: V3, u: f32, v: f32, c: u32) -> u32 {
        let i = self.nv;
        let m = &pen.m;
        // Normals go by the inverse transpose, which for scaled axes divides by their squares.
        let s = v3(1.0 / m.x.dot(m.x), 1.0 / m.y.dot(m.y), 1.0 / m.z.dot(m.z));
        self.verts[i] = Vert { p: m.point(p), n: m.dir(n * s).norm(), u, v, c: (c & 0xffffff) | pen.mat << 24 | pen.part << 28 };
        self.nv = i + 1;
        i as u32
    }
    pub fn tri(&mut self, a: u32, b: u32, c: u32) {
        let i = self.ni;
        self.index[i] = a;
        self.index[i + 1] = b;
        self.index[i + 2] = c;
        self.ni = i + 3;
    }
    pub fn begin(&mut self) {
        let m = self.nm;
        self.mesh[m] = Mesh { v0: self.nv as u32, nv: 0, i0: self.ni as u32, ni: 0, radius: 0.0, two: 0 };
    }
    /// Closes the open mesh and gives its number.
    pub fn end(&mut self) -> usize {
        let id = self.nm;
        let (v0, i0) = (self.mesh[id].v0 as usize, self.mesh[id].i0 as usize);
        let mut r = 0.0;
        for k in v0..self.nv {
            r = max(r, self.verts[k].p.len());
        }
        let m = &mut self.mesh[id];
        m.nv = (self.nv - v0) as u32;
        m.ni = (self.ni - i0) as u32;
        m.radius = r;
        self.nm = id + 1;
        id
    }

    /// A turned shape: `profile` lists radius and height from the bottom up.
    pub fn lathe(&mut self, pen: &Pen, sides: u32, profile: &[[f32; 2]]) {
        let n = profile.len();
        let first = self.nv as u32;
        if self.fine != 0 && sides >= 5 {
            return self.turned(pen, self.round(sides), profile);
        }
        for k in 0..n {
            let a = profile[if k > 0 { k - 1 } else { 0 }];
            let b = profile[if k + 1 < n { k + 1 } else { n - 1 }];
            let (dr, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = (dr * dr + dy * dy).sqrt() + 1e-9;
            let (nr, ny) = (dy / len, -dr / len);
            for s in 0..sides + 1 {
                let t = s as f32 / sides as f32;
                let (sn, cs) = (sin(t * TAU), cos(t * TAU));
                let [r, y] = profile[k];
                self.vert(pen, v3(sn * r, y, cs * r), v3(sn * nr, ny, cs * nr), t, k as f32 / (n - 1) as f32, pen.c);
            }
        }
        self.grid(first, n as u32, sides + 1);
    }
    /// The same with a curve through the points of the profile.
    fn turned(&mut self, pen: &Pen, sides: u32, profile: &[[f32; 2]]) {
        let n = profile.len();
        let first = self.nv as u32;
        let unit = |x: f32, y: f32| {
            let l = (x * x + y * y).sqrt() + 1e-9;
            [x / l, y / l]
        };
        let chord = |a: usize, b: usize| unit(profile[b][0] - profile[a][0], profile[b][1] - profile[a][1]);
        // At its ends the curve keeps bending as it did, so that domes close and cones stay sharp.
        let slope = |k: usize| {
            if n < 3 {
                return chord(0, n - 1);
            }
            if k > 0 && k + 1 < n {
                return chord(k - 1, k + 1);
            }
            let (c, m) = if k == 0 { (chord(0, 1), chord(0, 2)) } else { (chord(n - 2, n - 1), chord(n - 3, n - 1)) };
            unit(2.0 * c[0] - m[0], 2.0 * c[1] - m[1])
        };
        let mut rows = 0;
        for k in 0..n {
            let steps = if k + 1 < n { 3 } else { 1 };
            for q in 0..steps {
                let t = q as f32 / 3.0;
                let (p, m) = (profile[k], slope(k));
                let (mut at, mut way) = (p, m);
                if q > 0 {
                    let (e, f) = (profile[k + 1], slope(k + 1));
                    let long = ((e[0] - p[0]) * (e[0] - p[0]) + (e[1] - p[1]) * (e[1] - p[1])).sqrt();
                    let (t2, t3) = (t * t, t * t * t);
                    let c = |a: f32, ma: f32, b: f32, mb: f32| (2.0 * t3 - 3.0 * t2 + 1.0) * a + (t3 - 2.0 * t2 + t) * ma * long + (3.0 * t2 - 2.0 * t3) * b + (t3 - t2) * mb * long;
                    let d = |a: f32, ma: f32, b: f32, mb: f32| (6.0 * t2 - 6.0 * t) * a + (3.0 * t2 - 4.0 * t + 1.0) * ma * long + (6.0 * t - 6.0 * t2) * b + (3.0 * t2 - 2.0 * t) * mb * long;
                    at = [max(c(p[0], m[0], e[0], f[0]), 0.0), c(p[1], m[1], e[1], f[1])];
                    way = [d(p[0], m[0], e[0], f[0]), d(p[1], m[1], e[1], f[1])];
                }
                let l = (way[0] * way[0] + way[1] * way[1]).sqrt() + 1e-9;
                let (nr, ny) = (way[1] / l, -way[0] / l);
                for s in 0..sides + 1 {
                    let u = s as f32 / sides as f32;
                    let (sn, cs) = (sin(u * TAU), cos(u * TAU));
                    self.vert(pen, v3(sn * at[0], at[1], cs * at[0]), v3(sn * nr, ny, cs * nr), u, (k as f32 + t) / (n - 1) as f32, pen.c);
                }
                rows += 1;
            }
        }
        self.grid(first, rows, sides + 1);
    }
    /// Joins `rows` rows of `cols` vertices, whose rows go up and whose columns go around to the left.
    pub fn grid(&mut self, first: u32, rows: u32, cols: u32) {
        for r in 0..rows - 1 {
            for c in 0..cols - 1 {
                let a = first + r * cols + c;
                let b = a + cols;
                self.tri(a, a + 1, b + 1);
                self.tri(a, b + 1, b);
            }
        }
    }
    pub fn ball(&mut self, pen: &Pen, sides: u32, rows: u32) {
        self.dome(pen, sides, rows, 0.0, 1.0);
    }
    /// The part of a unit sphere between two shares of the way from its bottom to its top.
    pub fn dome(&mut self, pen: &Pen, sides: u32, rows: u32, from: f32, to: f32) {
        let first = self.nv as u32;
        let (sides, rows) = (self.round(sides), self.rows(rows));
        for r in 0..rows + 1 {
            let t = mix(from, to, r as f32 / rows as f32);
            let (y, ring) = (-cos(t * PI), sin(t * PI));
            for s in 0..sides + 1 {
                let u = s as f32 / sides as f32;
                let n = v3(sin(u * TAU) * ring, y, cos(u * TAU) * ring);
                self.vert(pen, n, n, u, t, pen.c);
            }
        }
        self.grid(first, rows + 1, sides + 1);
    }
    /// A ball whose surface swells with noise, for leaves, rocks and clouds.
    pub fn lump(&mut self, pen: &Pen, sides: u32, rows: u32, rough: f32, freq: f32, seed: f32) {
        let first = self.nv as u32;
        // Sprays of leaves cover crowns, whose rays are quicker with fewer faces.
        let (sides, rows) = if pen.mat == mat::LEAF { (sides, rows) } else { (self.round(sides), self.rows(rows)) };
        for r in 0..rows + 1 {
            let t = r as f32 / rows as f32;
            let (y, ring) = (-cos(t * PI), sin(t * PI));
            for s in 0..sides + 1 {
                let u = (s % sides) as f32 / sides as f32;
                let n = v3(sin(u * TAU) * ring, y, cos(u * TAU) * ring);
                let k = noise2(n.x * freq + seed, n.y * freq + n.z * freq * 0.7 + seed * 1.7)
                    + noise2(n.z * freq - seed, n.x * freq * 0.6 - n.y * freq + 31.0);
                let q = 1.0 + rough * (k - 1.0);
                self.vert(pen, n * q, n, u, t, pen.c);
            }
        }
        self.grid(first, rows + 1, sides + 1);
        self.soften(first, 0.55);
    }
    /// Blends the normals of the vertices from `first` on towards those of the faces around them.
    pub fn soften(&mut self, first: u32, share: f32) {
        let start = {
            let mut i = self.ni;
            while i >= 3 && self.index[i - 3] >= first {
                i -= 3;
            }
            i
        };
        self.sums[..self.nv - first as usize].fill(ZERO);
        let mut i = start;
        while i < self.ni {
            let (a, b, c) = (self.index[i] as usize, self.index[i + 1] as usize, self.index[i + 2] as usize);
            let (pa, pb, pc) = (self.verts[a].p, self.verts[b].p, self.verts[c].p);
            let n = (pb - pa).cross(pc - pa);
            for k in [a, b, c] {
                self.sums[k - first as usize] = self.sums[k - first as usize] + n;
            }
            i += 3;
        }
        for k in first as usize..self.nv {
            let s = self.sums[k - first as usize];
            if s.len() > 1e-9 {
                self.verts[k].n = mix3(self.verts[k].n, s.norm(), share).norm();
            }
        }
    }
    /// A box with flat faces, from -1 to 1 on each axis.
    pub fn cube(&mut self, pen: &Pen) {
        for axis in 0..3 {
            for side in 0..2 {
                let s = if side == 0 { 1.0 } else { -1.0 };
                let (n, a, b) = match axis {
                    0 => (v3(s, 0.0, 0.0), v3(0.0, 0.0, -s), UP),
                    1 => (v3(0.0, s, 0.0), v3(s, 0.0, 0.0), v3(0.0, 0.0, -1.0)),
                    _ => (v3(0.0, 0.0, s), v3(s, 0.0, 0.0), UP),
                };
                let i = self.vert(pen, n - a - b, n, 0.0, 0.0, pen.c);
                self.vert(pen, n + a - b, n, 1.0, 0.0, pen.c);
                self.vert(pen, n + a + b, n, 1.0, 1.0, pen.c);
                self.vert(pen, n - a + b, n, 0.0, 1.0, pen.c);
                self.tri(i, i + 1, i + 2);
                self.tri(i, i + 2, i + 3);
            }
        }
    }
    /// A six-sided crystal with flat faces, standing on the origin.
    pub fn gem(&mut self, pen: &Pen, height: f32, radius: f32) {
        for s in 0..6 {
            let (a, b) = (s as f32 / 6.0 * TAU, (s + 1) as f32 / 6.0 * TAU);
            let m = (a + b) * 0.5;
            let rim = |t: f32, r: f32, y: f32| v3(sin(t) * r, y, cos(t) * r);
            let side = v3(sin(m), 0.08, cos(m)).norm();
            let cap = v3(sin(m), 0.75, cos(m)).norm();
            let h = height * 0.72;
            let i = self.vert(pen, rim(a, radius * 0.8, 0.0), side, 0.0, 0.0, pen.c);
            self.vert(pen, rim(b, radius * 0.8, 0.0), side, 1.0, 0.0, pen.c);
            self.vert(pen, rim(b, radius, h), side, 1.0, 0.7, pen.c);
            self.vert(pen, rim(a, radius, h), side, 0.0, 0.7, pen.c);
            self.tri(i, i + 1, i + 2);
            self.tri(i, i + 2, i + 3);
            let j = self.vert(pen, rim(a, radius, h), cap, 0.0, 0.7, pen.c);
            self.vert(pen, rim(b, radius, h), cap, 1.0, 0.7, pen.c);
            self.vert(pen, v3(0.0, height, 0.0), cap, 0.5, 1.0, pen.c);
            self.tri(j, j + 1, j + 2);
        }
    }
    /// A ring lying flat, of the given radii.
    pub fn torus(&mut self, pen: &Pen, big: f32, thin: f32, sides: u32, rows: u32) {
        let first = self.nv as u32;
        let (sides, rows) = (self.round(sides), self.round(rows));
        for r in 0..rows + 1 {
            let a = r as f32 / rows as f32 * TAU;
            for s in 0..sides + 1 {
                let t = s as f32 / sides as f32 * TAU;
                let out = v3(sin(t), 0.0, cos(t));
                let n = out * cos(a) + UP * sin(a);
                self.vert(pen, out * big + n * thin, n, s as f32 / sides as f32, r as f32 / rows as f32, pen.c);
            }
        }
        self.grid(first, rows + 1, sides + 1);
    }
    /// Shades the vertices from `first` on by their height, from `low` to `high`.
    pub fn tint_by_height(&mut self, first: usize, low: u32, high: u32) {
        let (mut a, mut b) = (1e9, -1e9);
        for k in first..self.nv {
            a = min(a, self.verts[k].p.y);
            b = max(b, self.verts[k].p.y);
        }
        for k in first..self.nv {
            let t = (self.verts[k].p.y - a) / (b - a + 1e-6);
            let c = mix_color(hex(low), hex(high), t);
            self.verts[k].c = (self.verts[k].c & 0xff000000) | (c & 0xffffff);
        }
    }
}
