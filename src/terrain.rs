//! The floating islands: their outlines, heights, paths and meshes.

use crate::math::*;
use crate::mesh::mat;

pub const MAX_ISLES: usize = 48;
pub const HEIGHTS: usize = 200_000;
pub const SPLATS: usize = 900_000;
pub const TV_MAX: usize = 200_000;
pub const TI_MAX: usize = 900_000;
pub const CHUNKS: usize = 2048;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Isle {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub r: f32,
    /// Which colors its ground takes, and how it is shaped.
    pub theme: u32,
    pub shape: u32,
    pub seed: f32,
    /// How deep the rock below it goes.
    pub deep: f32,
    pub n: u32,
    pub h0: u32,
    pub s0: u32,
    pub c0: u32,
    pub nc: u32,
    /// The height of its water, or far below.
    pub water: f32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct GroundVert {
    pub p: V3,
    pub n: V3,
    pub c: u32,
    /// How dry the grass is.
    pub dry: f32,
}

/// A wedge of an island at one level of detail.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Chunk {
    pub v0: u32,
    pub nv: u32,
    pub i0: u32,
    pub ni: u32,
    pub center: V3,
    pub radius: f32,
    pub lod: u32,
}

#[repr(C)]
pub struct Terrain {
    pub isles: [Isle; MAX_ISLES],
    pub count: usize,
    pub heights: [f32; HEIGHTS],
    pub nh: usize,
    /// Path and shadow under things, twice as fine as the heights.
    pub splat: [u32; SPLATS],
    pub ns: usize,
    pub verts: [GroundVert; TV_MAX],
    pub nv: usize,
    pub index: [u32; TI_MAX],
    pub ni: usize,
    pub chunks: [Chunk; CHUNKS],
    pub nc: usize,
    pub sums: [V3; 8192],
}

/// How far the outline lies from the center in a direction.
#[inline]
pub fn outline(it: &Isle, dx: f32, dz: f32) -> f32 {
    let l = (dx * dx + dz * dz).sqrt() + 1e-6;
    let (c, s) = (dx / l, dz / l);
    // Harmonics of the angle, without finding it.
    let (c2, s2) = (c * c - s * s, 2.0 * s * c);
    let (c3, s3) = (c2 * c - s2 * s, s2 * c + c2 * s);
    let (c5, s5) = (c3 * c2 - s3 * s2, s3 * c2 + c3 * s2);
    let (c9, s9) = (c5 * (c2 * c2 - s2 * s2) - s5 * 2.0 * s2 * c2, s5 * (c2 * c2 - s2 * s2) + c5 * 2.0 * s2 * c2);
    let q = it.seed;
    let wave = 0.055 * (c2 * sin(q) + s2 * cos(q)) + 0.045 * (c3 * cos(q * 2.1) + s3 * sin(q * 2.1)) + 0.03 * (c5 * sin(q * 3.7) + s5 * cos(q * 3.7)) + 0.014 * (c9 * cos(q * 5.3) + s9 * sin(q * 5.3));
    it.r * (1.0 + wave)
}

/// Broad patches of paler grass.
pub fn dryness(x: f32, z: f32) -> f32 {
    sat((fbm(x * 0.045 + 7.0, z * 0.045 + 3.0, 3) - 0.5) * 1.7 + 0.5)
}

impl Terrain {
    /// Forgets every island.
    pub fn reset(&mut self) {
        self.splat[..self.ns].fill(0);
        (self.count, self.nh, self.ns, self.nv, self.ni, self.nc) = (0, 0, 0, 0, 0, 0);
    }
    pub fn isle(&mut self, x: f32, y: f32, z: f32, r: f32, theme: u32, shape: u32) -> usize {
        let i = self.count;
        let n = clamp(r * 2.3 / 0.8, 26.0, 170.0) as u32;
        let deep = r * 0.95 + 6.0;
        self.isles[i] = Isle { x, y, z, r, theme, shape, seed: 1.7 + i as f32 * 2.399, deep, n, h0: self.nh as u32, s0: self.ns as u32, c0: 0, nc: 0, water: -999.0 };
        self.nh += (n * n) as usize;
        self.ns += (4 * n * n) as usize;
        self.count = i + 1;
        i
    }
    /// Fills the grid of heights from a function of the place relative to the center.
    pub fn raise(&mut self, i: usize, f: impl Fn(f32, f32) -> f32) {
        let it = self.isles[i];
        let n = it.n as usize;
        let cell = it.r * 2.3 / (n - 1) as f32;
        for b in 0..n {
            for a in 0..n {
                let (dx, dz) = (a as f32 * cell - it.r * 1.15, b as f32 * cell - it.r * 1.15);
                let rim = (dx * dx + dz * dz).sqrt() / outline(&it, dx, dz);
                // The ground bows down a little at the rim.
                let bow = smooth(0.86, 1.02, rim);
                self.heights[it.h0 as usize + b * n + a] = f(dx, dz) - if it.theme == 10 { 0.0 } else { bow * bow * 0.9 };
            }
        }
    }
    /// The height relative to the island, whether or not the place is on it.
    #[inline]
    pub fn local(&self, it: &Isle, dx: f32, dz: f32) -> f32 {
        let n = it.n as i32;
        let k = (n - 1) as f32 / (it.r * 2.3);
        let (gx, gz) = (clamp((dx + it.r * 1.15) * k, 0.0, n as f32 - 1.01), clamp((dz + it.r * 1.15) * k, 0.0, n as f32 - 1.01));
        let (ix, iz) = (gx as i32, gz as i32);
        let (fx, fz) = (gx - ix as f32, gz - iz as f32);
        let o = it.h0 as usize + (iz * n + ix) as usize;
        let n = n as usize;
        mix(mix(self.heights[o], self.heights[o + 1], fx), mix(self.heights[o + n], self.heights[o + n + 1], fx), fz)
    }
    /// The island under a place, and the height of its ground there.
    pub fn ground(&self, x: f32, z: f32, below: f32) -> Option<(usize, f32)> {
        let mut best: Option<(usize, f32)> = None;
        for i in 0..self.count {
            let it = self.isles[i];
            let (dx, dz) = (x - it.x, z - it.z);
            if abs(dx) > it.r * 1.2 || abs(dz) > it.r * 1.2 {
                continue;
            }
            if (dx * dx + dz * dz).sqrt() < outline(&it, dx, dz) {
                let h = it.y + self.local(&it, dx, dz);
                if h <= below && best.map_or(true, |b| h > b.1) {
                    best = Some((i, h));
                }
            }
        }
        best
    }
    pub fn normal(&self, it: &Isle, dx: f32, dz: f32) -> V3 {
        let e = 0.8;
        let gx = self.local(it, dx + e, dz) - self.local(it, dx - e, dz);
        let gz = self.local(it, dx, dz + e) - self.local(it, dx, dz - e);
        v3(-gx, 2.0 * e, -gz).norm()
    }
    #[inline]
    pub fn splat_index(it: &Isle, dx: f32, dz: f32) -> Option<usize> {
        let n = it.n as i32 * 2;
        let k = n as f32 / (it.r * 2.3);
        let (ix, iz) = (ifloor((dx + it.r * 1.15) * k), ifloor((dz + it.r * 1.15) * k));
        if ix < 0 || iz < 0 || ix >= n - 1 || iz >= n - 1 {
            return None;
        }
        Some(it.s0 as usize + (iz * n + ix) as usize)
    }
    /// Paints a soft disc into one of the two channels.
    pub fn dab(&mut self, i: usize, channel: usize, x: f32, z: f32, r: f32, strength: f32) {
        let it = self.isles[i];
        let n = it.n as i32 * 2;
        let cell = it.r * 2.3 / n as f32;
        let (dx, dz) = (x - it.x + it.r * 1.15, z - it.z + it.r * 1.15);
        let (x0, x1) = (ifloor((dx - r) / cell), ifloor((dx + r) / cell) + 1);
        let (z0, z1) = (ifloor((dz - r) / cell), ifloor((dz + r) / cell) + 1);
        for b in z0.max(0)..z1.min(n - 1) + 1 {
            for a in x0.max(0)..x1.min(n - 1) + 1 {
                let (px, pz) = (a as f32 * cell - dx, b as f32 * cell - dz);
                let d = (px * px + pz * pz).sqrt() / r;
                let v = (1.0 - smooth(0.35, 1.0, d)) * strength * 255.0;
                let s = &mut self.splat[it.s0 as usize + (b * n + a) as usize];
                let shift = channel as u32 * 8;
                if v > (*s >> shift & 255) as f32 {
                    *s = *s & !(255 << shift) | (v as i32 as u32) << shift;
                }
            }
        }
    }
    /// Treads a path along a bent line between two places.
    pub fn path(&mut self, i: usize, a: [f32; 2], b: [f32; 2], bend: f32, width: f32) {
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let len = (dx * dx + dz * dz).sqrt() + 1e-6;
        let steps = (len / 0.6) as i32 + 1;
        for k in 0..steps + 1 {
            let t = k as f32 / steps as f32;
            let off = bend * sin(t * PI) + 0.5 * sin(t * len * 0.45);
            let (x, z) = (a[0] + dx * t - dz / len * off, a[1] + dz * t + dx / len * off);
            self.dab(i, 0, x, z, width * (0.85 + 0.3 * noise2(x * 0.5, z * 0.5)), 1.0);
        }
    }

    /// Makes the meshes of one island: its top as rings around the center, and the rock below.
    pub fn build(&mut self, i: usize) {
        let it = self.isles[i];
        let wedges: usize = if it.r > 30.0 { 10 } else if it.r > 14.0 { 5 } else { 2 };
        let rings = (clamp(it.r / 1.35, 6.0, 44.0) as usize + 3) / 4 * 4;
        let per = ((clamp(it.r * TAU / 1.7, 24.0, 240.0) as usize / wedges + 3) / 4 * 4).max(8);
        let sides = per * wedges;
        let under = 8;
        self.isles[i].c0 = self.nc as u32;
        for w in 0..wedges {
            for lod in 0..3 {
                let step = 1usize << lod;
                let v0 = self.nv;
                let i0 = self.ni;
                let (cols, rows) = (per / step + 1, rings / step + 1);
                for r in 0..rows {
                    // Rings lie closer together near the rim, where the ground bends.
                    let t = (r * step) as f32 / rings as f32;
                    let t = t * (1.25 - 0.25 * t);
                    for c in 0..cols {
                        let a = (w * per + c * step) as f32 / sides as f32 * TAU;
                        let (dx, dz) = (sin(a), cos(a));
                        let d = outline(&it, dx, dz) * t;
                        let (px, pz) = (dx * d, dz * d);
                        let n = self.normal(&it, px, pz);
                        let p = v3(it.x + px, it.y + self.local(&it, px, pz), it.z + pz);
                        self.push(p, n, rgb(0, 0, 0) | mat::GROUND << 24);
                    }
                }
                self.weave(v0, rows, cols, false);
                // The rock hangs from the rim in rings that shrink and waver.
                let first = self.nv;
                let rows = under / step + 1;
                for r in 0..rows {
                    let t = (r * step) as f32 / under as f32;
                    for c in 0..cols {
                        let a = (w * per + c * step) as f32 / sides as f32 * TAU;
                        let (dx, dz) = (sin(a), cos(a));
                        let rim = outline(&it, dx, dz);
                        let q = it.seed * 3.0;
                        let rough = fbm(dx * 2.6 + q + t * 1.5, dz * 2.6 - q + t * 2.2, 3) - 0.5;
                        let ridge = fbm(dx * 7.0 + q, dz * 7.0 + t * 1.1, 2) - 0.5;
                        let shrink = (1.0 - t).max(0.0);
                        let keep = shrink.sqrt() * (0.55 + 0.45 * shrink);
                        let swell = if r == 0 { 0.0 } else { rough * 0.42 + ridge * 0.22 };
                        let d = rim * max(keep + swell * smooth(0.0, 0.3, t), 0.0) * if t >= 1.0 { 0.0 } else { 1.0 };
                        let top = self.local(&it, dx * rim, dz * rim);
                        let y = if r == 0 { top } else { mix(top, -it.deep, t * t * 0.55 + t * 0.45) - rough * it.deep * 0.35 * smooth(0.1, 0.6, t) };
                        let tone = mix_color(hex(0x8f7d72), hex(0x5b5a78), smooth(0.05, 0.6, t));
                        self.push(v3(it.x + dx * d, it.y + y, it.z + dz * d), v3(dx, -0.2, dz), (tone & 0xffffff) | mat::ROCK << 24);
                    }
                }
                // The lake has no edge to look over.
                if it.theme != 10 {
                    self.weave(first, rows, cols, true);
                }
                self.face(first, i0);
                let (mut lo, mut hi) = (v3(1e9, 1e9, 1e9), v3(-1e9, -1e9, -1e9));
                for k in v0..self.nv {
                    let p = self.verts[k].p;
                    lo = v3(min(lo.x, p.x), min(lo.y, p.y), min(lo.z, p.z));
                    hi = v3(max(hi.x, p.x), max(hi.y, p.y), max(hi.z, p.z));
                }
                let center = (lo + hi) * 0.5;
                let k = self.nc;
                self.chunks[k] = Chunk { v0: v0 as u32, nv: (self.nv - v0) as u32, i0: i0 as u32, ni: (self.ni - i0) as u32, center, radius: (hi - center).len(), lod: lod as u32 };
                self.nc = k + 1;
            }
        }
        self.isles[i].nc = self.nc as u32 - self.isles[i].c0;
    }
    fn push(&mut self, p: V3, n: V3, c: u32) {
        let k = self.nv;
        self.verts[k] = GroundVert { p, n, c, dry: dryness(p.x, p.z) };
        self.nv = k + 1;
    }
    /// Rows go outward for the top, and down for the rock.
    fn weave(&mut self, first: usize, rows: usize, cols: usize, down: bool) {
        for r in 0..rows - 1 {
            for c in 0..cols - 1 {
                let a = (first + r * cols + c) as u32;
                let b = a + cols as u32;
                let list = if down { [a, b, b + 1, a, b + 1, a + 1] } else { [a, b, b + 1, a, b + 1, a + 1] };
                for v in list {
                    let k = self.ni;
                    self.index[k] = v;
                    self.ni = k + 1;
                }
            }
        }
    }
    /// Takes the rock's normals from its faces.
    fn face(&mut self, first: usize, from: usize) {
        self.sums[..self.nv - first].fill(ZERO);
        let mut i = from;
        while i < self.ni {
            let t = [self.index[i] as usize, self.index[i + 1] as usize, self.index[i + 2] as usize];
            if t[0] >= first {
                let (a, b, c) = (self.verts[t[0]].p, self.verts[t[1]].p, self.verts[t[2]].p);
                let n = (b - a).cross(c - a);
                for k in t {
                    self.sums[k - first] = self.sums[k - first] + n;
                }
            }
            i += 3;
        }
        for k in first..self.nv {
            if self.sums[k - first].len() > 1e-9 {
                self.verts[k].n = self.sums[k - first].norm();
            }
        }
    }
}
