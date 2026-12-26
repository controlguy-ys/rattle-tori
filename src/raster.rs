//! Turns triangles into a picture of which triangle covers each point. Colors come later.

use crate::frame::{Frame, Inst};
use crate::math::*;
use crate::mesh::{Meshes, mat};
use crate::shade::Scene;
use crate::terrain::{Terrain, dryness, outline};

pub const MAX_W: usize = 1600;
pub const MAX_H: usize = 900;
pub const POINTS: usize = MAX_W * MAX_H;
pub const MAX_TV: usize = 260_000;
pub const MAX_TRIS: usize = 260_000;
const NEAR: f32 = 0.12;

/// A vertex as seen from the camera, with what shading needs of it.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Seen {
    pub x: f32,
    pub y: f32,
    /// One over the depth, or 0 behind the camera.
    pub iw: f32,
    pub p: V3,
    pub n: V3,
    pub u: f32,
    pub v: f32,
    pub c: u32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Tri {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    /// The instance, or the island for ground.
    pub inst: u32,
    pub key: u32,
}

#[repr(C)]
pub struct Buffers {
    pub depth: [f32; POINTS],
    pub cover: [u32; POINTS],
    pub color: [u32; POINTS],
    pub out: [u32; POINTS],
    pub seen: [Seen; MAX_TV],
    pub nseen: usize,
    pub tris: [Tri; MAX_TRIS],
    pub ntris: usize,
    pub w: usize,
    pub h: usize,
    /// Rows that this worker draws: 1 for its own, 2 for those that only its filters read.
    pub rows: [u8; MAX_H],
}

/// The camera, ready for projecting.
#[derive(Clone, Copy)]
pub struct Lens {
    pub cam: V3,
    pub r: V3,
    pub u: V3,
    pub f: V3,
    pub cx: f32,
    pub cy: f32,
    pub w: f32,
    pub h: f32,
    pub k: f32,
    /// How steep the view's sides are, for culling.
    pub sx: f32,
    pub sy: f32,
    /// The rows that this worker draws, with a margin.
    pub top: f32,
    pub bottom: f32,
}
impl Lens {
    pub fn new(f: &Frame, w: usize, h: usize) -> Lens {
        let (w, h) = (w as f32, h as f32);
        let k = f.focal * h;
        Lens { cam: f.cam, r: f.right, u: f.up, f: f.fwd, cx: w * 0.5, cy: h * 0.5, w, h, k, sx: w * 0.5 / k, sy: h * 0.5 / k, top: 0.0, bottom: h }
    }
    /// Whether a ball may be in view, and its size on the screen.
    #[inline]
    pub fn sees(&self, c: V3, r: f32) -> Option<f32> {
        let d = c - self.cam;
        let z = d.dot(self.f);
        if z < -r {
            return None;
        }
        let (x, y) = (abs(d.dot(self.r)), abs(d.dot(self.u)));
        let nx = (1.0 + self.sx * self.sx).sqrt();
        let ny = (1.0 + self.sy * self.sy).sqrt();
        if x > z * self.sx + r * nx || y > z * self.sy + r * ny {
            return None;
        }
        let size = r * self.k / max(z, NEAR);
        // Another worker draws what lies wholly above or below these rows.
        if z > r * 1.6 {
            let row = self.cy - d.dot(self.u) * self.k / z;
            if row + size * 1.35 + 2.0 < self.top || row - size * 1.35 - 2.0 > self.bottom {
                return None;
            }
        }
        Some(size)
    }
}

impl Buffers {
    pub fn reset(&mut self) {
        let (w, h) = (self.w, self.h);
        for y in 0..h {
            if self.rows[y] != 0 {
                self.depth[y * w..(y + 1) * w].fill(0.0);
                self.cover[y * w..(y + 1) * w].fill(0);
            }
        }
        self.nseen = 0;
        self.ntris = 1;
    }

    #[inline(always)]
    pub fn see(&mut self, lens: &Lens, p: V3, n: V3, u: f32, v: f32, c: u32) -> u32 {
        let i = self.nseen;
        if i >= MAX_TV {
            return 0;
        }
        let d = p - lens.cam;
        let z = d.dot(lens.f);
        let (mut x, mut y, mut iw) = (0.0, 0.0, 0.0);
        if z > NEAR {
            iw = 1.0 / z;
            x = lens.cx + d.dot(lens.r) * iw * lens.k;
            y = lens.cy - d.dot(lens.u) * iw * lens.k;
        }
        self.seen[i] = Seen { x, y, iw, p, n, u, v, c };
        self.nseen = i + 1;
        i as u32
    }

    /// Draws a triangle, cut where it comes too close to the camera.
    #[inline(always)]
    pub fn face(&mut self, lens: &Lens, a: u32, b: u32, c: u32, inst: u32, key: u32, two: bool) {
        let behind = (self.seen[a as usize].iw == 0.0) as u32 + (self.seen[b as usize].iw == 0.0) as u32 + (self.seen[c as usize].iw == 0.0) as u32;
        if behind == 0 {
            self.fill(a, b, c, inst, key, two);
        } else if behind < 3 {
            self.cut(lens, [a, b, c], inst, key, two);
        }
    }

    #[inline(never)]
    fn cut(&mut self, lens: &Lens, t: [u32; 3], inst: u32, key: u32, two: bool) {
        let mut out = [0u32; 4];
        let mut n = 0;
        for i in 0..3 {
            let (a, b) = (self.seen[t[i] as usize], self.seen[t[(i + 1) % 3] as usize]);
            if a.iw != 0.0 {
                out[n] = t[i];
                n += 1;
            }
            if (a.iw != 0.0) != (b.iw != 0.0) {
                let (za, zb) = ((a.p - lens.cam).dot(lens.f), (b.p - lens.cam).dot(lens.f));
                let k = (NEAR * 1.02 - za) / (zb - za);
                out[n] = self.see(lens, mix3(a.p, b.p, k), mix3(a.n, b.n, k), mix(a.u, b.u, k), mix(a.v, b.v, k), a.c);
                n += 1;
            }
        }
        for i in 2..n {
            if self.seen[out[0] as usize].iw != 0.0 && self.seen[out[i - 1] as usize].iw != 0.0 && self.seen[out[i] as usize].iw != 0.0 {
                self.fill(out[0], out[i - 1], out[i], inst, key, two);
            }
        }
    }

    #[inline(always)]
    fn fill(&mut self, ia: u32, ib: u32, ic: u32, inst: u32, key: u32, two: bool) {
        let (a, b, c) = (&self.seen[ia as usize], &self.seen[ib as usize], &self.seen[ic as usize]);
        let (ax, ay, bx, by, cx, cy) = (a.x, a.y, b.x, b.y, c.x, c.y);
        let area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
        if !(area > 0.0) && !(two && area < 0.0) {
            return;
        }
        let top = min(ay, min(by, cy));
        let bottom = max(ay, max(by, cy));
        let (w, h) = (self.w as f32, self.h as f32);
        if bottom < 0.0 || top >= h || max(ax, max(bx, cx)) < 0.0 || min(ax, min(bx, cx)) >= w {
            return;
        }
        let y0 = (max(top, 0.0) + 0.5).floor() as i32;
        let y1 = (min(bottom, h) + 0.5).floor() as i32;
        if y0 >= y1 {
            return;
        }
        // The plane of 1/depth.
        let inv = 1.0 / area;
        let (za, zb, zc) = (a.iw, b.iw, c.iw);
        let dzdx = ((zb - za) * (cy - ay) - (zc - za) * (by - ay)) * inv;
        let dzdy = ((zc - za) * (bx - ax) - (zb - za) * (cx - ax)) * inv;

        // From top to bottom, so that two triangles find the same points on the edge they share.
        let (mut t, mut m, mut e) = ((ax, ay), (bx, by), (cx, cy));
        if m.1 < t.1 {
            (t, m) = (m, t);
        }
        if e.1 < t.1 {
            (t, e) = (e, t);
        }
        if e.1 < m.1 {
            (m, e) = (e, m);
        }
        let long = (e.0 - t.0) / max(e.1 - t.1, 1e-6);
        let upper = (m.0 - t.0) / max(m.1 - t.1, 1e-6);
        let lower = (e.0 - m.0) / max(e.1 - m.1, 1e-6);
        let long_is_left = t.0 + (m.1 - t.1) * long < m.0;

        let id = self.ntris;
        if id >= MAX_TRIS {
            return;
        }
        let stride = self.w;
        let mut drawn = false;
        for y in y0..y1 {
            if self.rows[y as usize] == 0 {
                continue;
            }
            let yc = y as f32 + 0.5;
            let xl = t.0 + (yc - t.1) * long;
            let xs = if yc < m.1 { t.0 + (yc - t.1) * upper } else { m.0 + (yc - m.1) * lower };
            let (l, r) = if long_is_left { (xl, xs) } else { (xs, xl) };
            let x0 = (clamp(l, 0.0, w) + 0.5).floor() as usize;
            let x1 = (clamp(r, 0.0, w) + 0.5).floor() as usize;
            if x0 >= x1 {
                continue;
            }
            drawn = true;
            let mut z = za + (x0 as f32 + 0.5 - ax) * dzdx + (yc - ay) * dzdy;
            let o = y as usize * stride;
            let depth = &mut self.depth[o + x0..o + x1];
            let cover = &mut self.cover[o + x0..o + x1];
            for (d, v) in depth.iter_mut().zip(cover.iter_mut()) {
                if z > *d {
                    *d = z;
                    *v = id as u32;
                }
                z += dzdx;
            }
        }
        if drawn {
            self.tris[id] = Tri { a: ia, b: ib, c: ic, inst, key };
            self.ntris = id + 1;
        }
    }

    pub fn mesh(&mut self, lens: &Lens, meshes: &Meshes, it: &Inst, inst: u32, sway: f32, time: f32) {
        let mesh = meshes.mesh[it.mesh as usize];
        let m = &it.m;
        let scale = max(m.x.dot(m.x), max(m.y.dot(m.y), m.z.dot(m.z))).sqrt();
        let Some(size) = lens.sees(m.t, mesh.radius * scale) else { return };
        if size < 1.6 {
            return;
        }
        let first = self.nseen;
        if first + mesh.nv as usize >= MAX_TV {
            return;
        }
        let inv = v3(1.0 / m.x.dot(m.x), 1.0 / m.y.dot(m.y), 1.0 / m.z.dot(m.z));
        let phase = m.t.x * 0.21 + m.t.z * 0.17 + time * 1.7;
        for v in &meshes.verts[mesh.v0 as usize..(mesh.v0 + mesh.nv) as usize] {
            let mut p = m.point(v.p);
            if sway > 0.0 && (v.c >> 24 & 15) == mat::LEAF {
                let k = sway * (v.p.y * 0.030);
                p.x += k * (sin(phase + v.p.y * 0.5) + 0.5 * sin(phase * 2.7 + v.p.x * 2.0));
                p.z += k * 0.6 * sin(phase * 1.3 + v.p.z);
            }
            let n = m.dir(v.n * inv).norm();
            self.see(lens, p, n, v.u, v.v, v.c);
        }
        let base = |k: u32| first as u32 + (k - mesh.v0);
        let two = mesh.two != 0;
        let list = &meshes.index[mesh.i0 as usize..(mesh.i0 + mesh.ni) as usize];
        for t in list.chunks_exact(3) {
            // The part of the model is in the top half of the byte that holds the material.
            let part = meshes.verts[t[0] as usize].c >> 28;
            self.face(lens, base(t[0]), base(t[1]), base(t[2]), inst, it.key + part, two);
        }
    }

    pub fn ground(&mut self, lens: &Lens, land: &Terrain) {
        for i in 0..land.count {
            let it = &land.isles[i];
            let center = v3(it.x, it.y - it.deep * 0.4, it.z);
            if lens.sees(center, it.r * 1.25 + it.deep * 0.4).is_none() {
                continue;
            }
            let gap = max((v3(it.x, it.y, it.z) - lens.cam).len() - it.r, 0.0);
            let lod = if gap < 24.0 { 0 } else if gap < 80.0 { 1 } else { 2 };
            for chunk in &land.chunks[it.c0 as usize..(it.c0 + it.nc) as usize] {
                if chunk.lod != lod || lens.sees(chunk.center, chunk.radius).is_none() {
                    continue;
                }
                let first = self.nseen;
                if first + chunk.nv as usize >= MAX_TV {
                    return;
                }
                for v in &land.verts[chunk.v0 as usize..(chunk.v0 + chunk.nv) as usize] {
                    self.see(lens, v.p, v.n, v.dry, 0.0, v.c);
                }
                let base = |k: u32| first as u32 + (k - chunk.v0);
                let list = &land.index[chunk.i0 as usize..(chunk.i0 + chunk.ni) as usize];
                for t in list.chunks_exact(3) {
                    let key = 16 + i as u32 * 16 + (land.verts[t[0] as usize].c >> 24 & 15);
                    self.face(lens, base(t[0]), base(t[1]), base(t[2]), i as u32, key, false);
                }
            }
        }
    }

    /// Grows blades of grass around the camera, always the same ones in the same places.
    pub fn grass(&mut self, lens: &Lens, scene: &Scene) {
        let (land, f) = (scene.land, scene.f);
        let reach = f.grass;
        if reach < 1.0 {
            return;
        }
        let cell = 0.44;
        let c = lens.cam;
        let ahead = v3(lens.f.x, 0.0, lens.f.z).norm();
        for i in 0..land.count {
            let it = &land.isles[i];
            // Snow, sand and streets are bare.
            if matches!(it.theme, 5 | 6 | 9 | 10 | 11 | 13) {
                continue;
            }
            let gap = v3(c.x - it.x, 0.0, c.z - it.z).flat();
            if gap > it.r * 1.15 + reach || abs(c.y - it.y) > reach + 14.0 {
                continue;
            }
            let (x0, x1) = (ifloor(max(c.x - reach, it.x - it.r * 1.1) / cell), ifloor(min(c.x + reach, it.x + it.r * 1.1) / cell));
            let (z0, z1) = (ifloor(max(c.z - reach, it.z - it.r * 1.1) / cell), ifloor(min(c.z + reach, it.z + it.r * 1.1) / cell));
            for gz in z0..z1 + 1 {
                for gx in x0..x1 + 1 {
                    let h = hash2(gx, gz);
                    let x = (gx as f32 + unit(h)) * cell;
                    let z = (gz as f32 + unit(h.wrapping_mul(0x9E3779B1))) * cell;
                    let (rx, rz) = (x - c.x, z - c.z);
                    let d2 = rx * rx + rz * rz;
                    if d2 > reach * reach || rx * ahead.x + rz * ahead.z < -2.0 {
                        continue;
                    }
                    let (dx, dz) = (x - it.x, z - it.z);
                    let Some(s) = Terrain::splat_index(it, dx, dz) else { continue };
                    let thick = noise2(x * 0.11, z * 0.11);
                    // Farther out there are fewer tufts.
                    let far = d2.sqrt() / reach;
                    if (land.splat[s] & 255) > 90 || unit(h.wrapping_mul(0x85EBCA77)) > (thick * 1.4 + 0.25) * (1.15 - far * 0.75) {
                        continue;
                    }
                    let edge = outline(it, dx, dz);
                    if dx * dx + dz * dz > edge * edge * 0.97 {
                        continue;
                    }
                    let y = it.y + land.local(it, dx, dz);
                    if y < it.water + 0.15 {
                        continue;
                    }
                    let root = v3(x, y, z);
                    if lens.sees(root, 0.6).is_none() || land.normal(it, dx, dz).y < 0.8 {
                        continue;
                    }
                    let base = scene.tuft_color(i, root, dryness(x, z));
                    self.tuft(lens, f, i as u32, root, h, 1.0 - smooth(0.62, 1.0, far), thick, base);
                }
            }
        }
    }

    fn tuft(&mut self, lens: &Lens, f: &Frame, isle: u32, root: V3, h: u32, share: f32, thick: f32, base: V3) {
        if self.nseen + 40 >= MAX_TV {
            return;
        }
        let gust = noise2(root.x * 0.07 - f.time * 0.9, root.z * 0.07 - f.time * 0.35);
        let push = f.wind * (0.10 + 0.42 * gust * gust);
        // Grass leans away from feet.
        let away = v3(root.x - f.focus.x, 0.0, root.z - f.focus.z);
        let near = 1.0 - sat(away.flat() * 1.1);
        let near = if abs(root.y - f.focus.y) < 1.0 { near } else { 0.0 };
        let foot_color = pack(base * 0.94) | mat::BLADE << 24;
        let bright = 1.10 + 0.22 * gust;
        for k in 0..4 {
            let q = h.wrapping_mul(0x9E3779B1u32.wrapping_mul(k + 1) | 1);
            let a = unit(q) * TAU;
            let tall = (0.13 + 0.20 * unit(q.wrapping_mul(0x85EBCA77)) + 0.17 * thick) * share * (1.0 - 0.6 * near);
            if tall < 0.04 {
                continue;
            }
            // Blades turn their broad side to the camera, more or less.
            let side = (lens.r + v3(cos(a), 0.0, sin(a)) * 0.6).norm();
            let foot = root + v3(cos(a * 3.0), 0.0, sin(a * 5.0)) * 0.24;
            let lean = v3(cos(a), 0.0, sin(a)) * (0.28 + 0.2 * unit(q >> 5)) + v3(push, 0.0, push * 0.45) + away * (near * 0.5);
            let flutter = sin(f.time * 4.2 + root.x * 2.0 + k as f32) * 0.03 * f.wind;
            let tip = foot + UP * tall + lean * tall * 1.4 + side * flutter;
            let wide = (0.050 + 0.025 * unit(q >> 3)) * (0.5 + 0.5 * share);
            let tip_color = pack(base * bright + v3(0.02, 0.03, 0.0)) | mat::BLADE << 24;
            let i = self.see(lens, foot - side * wide, UP, 0.0, 0.0, foot_color);
            self.see(lens, foot + side * wide, UP, 0.0, 0.0, foot_color);
            self.see(lens, tip, UP, 0.0, 0.0, tip_color);
            self.face(lens, i, i + 1, i + 2, isle, 0, true);
            if q % 97 == 0 && share > 0.4 {
                self.flower(lens, isle, tip + UP * 0.05, base, q);
            }
        }
    }

    /// Five petals and a heart.
    fn flower(&mut self, lens: &Lens, isle: u32, p: V3, base: V3, q: u32) {
        let pale = [v3(1.0, 0.99, 0.95), v3(1.0, 0.86, 0.36), v3(1.0, 0.66, 0.76), v3(0.76, 0.70, 1.0)][(q >> 12 & 3) as usize];
        // As light as the grass that it stands in.
        let light = clamp((base.x + base.y + base.z) * 0.75, 0.25, 1.05);
        let c = pack(pale * light) | mat::BLADE << 24;
        let heart = pack(v3(1.0, 0.78, 0.25) * light) | mat::BLADE << 24;
        let up = (UP + lens.u * 0.8).norm();
        let m = self.see(lens, p, UP, 0.0, 0.0, heart);
        for k in 0..5 {
            let a = k as f32 * 1.2566 + unit(q) * 3.0;
            let (d, e) = (a - 0.5, a + 0.5);
            let i = self.see(lens, p + lens.r * (cos(d) * 0.062) + up * (sin(d) * 0.062), UP, 0.0, 0.0, c);
            self.see(lens, p + lens.r * (cos(a) * 0.088) + up * (sin(a) * 0.088), UP, 0.0, 0.0, c);
            self.see(lens, p + lens.r * (cos(e) * 0.062) + up * (sin(e) * 0.062), UP, 0.0, 0.0, c);
            self.face(lens, m, i, i + 1, isle, 0, true);
            self.face(lens, m, i + 1, i + 2, isle, 0, true);
        }
    }
}
