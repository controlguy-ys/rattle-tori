//! Colors each point: flat tones with sharp joins, inked edges, painted sky, and the Hush.

use crate::frame::*;
use crate::math::*;
use crate::mesh::mat;
use crate::raster::{Buffers, Lens, Seen};
use crate::cloud::{Dream, FINE_H, FINE_W};
use crate::sky::*;
use crate::terrain::{Isle, Terrain};

/// The way to the sun, which never moves, so that shadows need drawing only once.
pub const SUN: V3 = V3 { x: -0.4313, y: 0.6470, z: -0.6287 };

pub const SHADOW: usize = 3072;
const SHADOW_CELL: f32 = 0.20;
const SHADOW_DEEP: f32 = 70.0;

#[repr(C)]
pub struct Shadow {
    pub near: [u16; SHADOW * SHADOW],
}

/// The plane across the sun's light, around the middle of the world.
pub fn sun_axes() -> (V3, V3) {
    let r = UP.cross(SUN).norm();
    (r, SUN.cross(r))
}
/// How much sun gets past what stands still, from the shadows that were drawn once: 1 for all of it.
#[inline(never)]
pub fn baked(s: &Shadow, p: V3, n: V3) -> f32 {
    let slope = 1.0 - sat(n.dot(SUN));
    let d = p + n * (0.10 + 0.34 * slope) + SUN * (0.12 + 0.30 * slope) - MIDDLE;
    let (r, u) = sun_axes();
    let k = 1.0 / SHADOW_CELL;
    let (x, y) = (d.dot(r) * k + SHADOW as f32 * 0.5 - 0.5, d.dot(u) * k + SHADOW as f32 * 0.5 - 0.5);
    if x < 1.0 || y < 1.0 || x > SHADOW as f32 - 3.0 || y > SHADOW as f32 - 3.0 {
        return 1.0;
    }
    let z = d.dot(SUN) * SHADOW_DEEP + 32768.0;
    let (xi, yi) = (x as i32, y as i32);
    let (fx, fy) = (x - xi as f32, y - yi as f32);
    let o = yi as usize * SHADOW + xi as usize;
    let t = |i: usize| if s.near[i] as i32 as f32 > z { 0.0 } else { 1.0 };
    smooth(0.25, 0.75, mix(mix(t(o), t(o + 1), fx), mix(t(o + SHADOW), t(o + SHADOW + 1), fx), fy))
}
pub const MIDDLE: V3 = V3 { x: 15.0, y: 12.0, z: 150.0 };

impl Shadow {
    pub fn clear(&mut self) {
        self.near.fill(0);
    }
    pub fn fill(&mut self, a: V3, b: V3, c: V3) {
        let (r, u) = sun_axes();
        let put = |p: V3| {
            let d = p - MIDDLE;
            let k = 1.0 / SHADOW_CELL;
            v3(d.dot(r) * k + SHADOW as f32 * 0.5, d.dot(u) * k + SHADOW as f32 * 0.5, d.dot(SUN) * SHADOW_DEEP + 32768.0)
        };
        let (a, b, c) = (put(a), put(b), put(c));
        let area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
        if abs(area) < 1e-6 {
            return;
        }
        let inv = 1.0 / area;
        let (y0, y1) = (ifloor(min(a.y, min(b.y, c.y)) + 0.5).max(0), ifloor(max(a.y, max(b.y, c.y)) + 0.5).min(SHADOW as i32));
        let (x0, x1) = (ifloor(min(a.x, min(b.x, c.x)) + 0.5).max(0), ifloor(max(a.x, max(b.x, c.x)) + 0.5).min(SHADOW as i32));
        for y in y0..y1 {
            let py = y as f32 + 0.5;
            for x in x0..x1 {
                let px = x as f32 + 0.5;
                let v = ((px - a.x) * (c.y - a.y) - (c.x - a.x) * (py - a.y)) * inv;
                let w = ((b.x - a.x) * (py - a.y) - (px - a.x) * (b.y - a.y)) * inv;
                if v < 0.0 || w < 0.0 || v + w > 1.0 {
                    continue;
                }
                let z = clamp(a.z + (b.z - a.z) * v + (c.z - a.z) * w, 1.0, 65535.0) as i32 as u16;
                let s = &mut self.near[y as usize * SHADOW + x as usize];
                if z > *s {
                    *s = z;
                }
            }
        }
    }
}

/// What shading reads besides the picture.
pub struct Scene<'a> {
    pub f: &'a Frame,
    pub land: &'a Terrain,
    pub paint: &'a Paint,
    pub shadow: &'a Shadow,
    pub statics: &'a [Inst],
    pub axis_r: V3,
    pub axis_u: V3,
    pub themes: &'a [[V3; 6]; 14],
    /// The balls that cast moving shadows, on the plane across the sun's light: place, height, radius squared.
    pub discs: &'a [[f32; 4]],
    /// The lamps whose light can reach these rows.
    pub lamps: &'a [Lamp],
    /// The carved clouds, where a graphics card has made them.
    pub dream: Option<&'a Dream>,
}

pub fn near_lamps(f: &Frame, lens: &Lens) -> ([Lamp; MAX_LAMPS], usize) {
    let mut out = f.lamps;
    let mut n = 0;
    for l in &f.lamps[..f.nlamps as usize] {
        if lens.sees(l.p, l.r * 1.1).is_some() {
            out[n] = *l;
            n += 1;
        }
    }
    (out, n)
}

/// Projects the balls that can matter in this view.
pub fn discs(f: &Frame) -> ([[f32; 4]; MAX_BALLS], usize) {
    let (r, u) = sun_axes();
    let mut out = [[0.0; 4]; MAX_BALLS];
    let mut n = 0;
    for b in &f.balls[..f.nballs as usize] {
        let far = b.p - f.cam;
        if far.dot(f.fwd) > -6.0 && far.len() < 60.0 {
            let d = b.p - MIDDLE;
            out[n] = [d.dot(r), d.dot(u), d.dot(SUN), b.r * b.r];
            n += 1;
        }
    }
    (out, n)
}

/// Four tones of grass, then a path, then a cliff.
pub fn theme(id: u32) -> [V3; 6] {
    let t = match id {
        0 => [0x5fbf4a, 0x86d455, 0x3f9d52, 0xb7e36a, 0xe2c38c, 0x9a8478],
        1 => [0x79bd4e, 0xa6d159, 0x52994e, 0xd8dd74, 0xe6c594, 0x9c8173],
        2 => [0x6fcf8a, 0xa2e08c, 0x46ad86, 0xe6ee9a, 0xeadcb0, 0xa99d94],
        5 => [0xccdaee, 0xdde8f6, 0xb2c6e4, 0xeaf2fb, 0xa9b9d2, 0x8596b6],
        6 => [0xe6be7c, 0xf0d298, 0xd2a468, 0xf8e2b0, 0xc99c6c, 0xb27e5a],
        7 => [0x56683f, 0x74743f, 0x3b4c42, 0xb07a38, 0x6b5a58, 0x4c4460],
        8 => [0x3a7a80, 0x4f9a90, 0x2a5a70, 0x7ad0b0, 0x8a9ea2, 0x3a4c6c],
        9 => [0x4c5164, 0x575d72, 0x424759, 0x646a80, 0x9698a6, 0x565b72],
        // A bed of salt under a hand of water, a volcano's side, a valley that glows, and a quilt.
        10 => [0xe0c8a0, 0xead2a8, 0xd2b48c, 0xf0dcb4, 0xf0d8ac, 0xb89c80],
        11 => [0x4a4048, 0x584a4c, 0x382f3c, 0x7a5244, 0x8a6a58, 0x3a3240],
        12 => [0x2f7a5c, 0x46936a, 0x205a58, 0x8fc46a, 0x7a6a72, 0x3e4660],
        13 => [0x33407e, 0x3e4d92, 0x28336a, 0x5a62ac, 0xd8b878, 0x2c2f62],
        3 => [0x3f8f8c, 0x57b3a0, 0x2d6d84, 0x7fd6c0, 0x8f93b8, 0x62689a],
        _ => [0x86b98a, 0xb2d3a0, 0x64987f, 0xdde8c0, 0xd9d3c4, 0x8b8c9c],
    };
    [color(t[0]), color(t[1]), color(t[2]), color(t[3]), color(t[4]), color(t[5])]
}

pub fn themes() -> [[V3; 6]; 14] {
    [theme(0), theme(1), theme(2), theme(3), theme(4), theme(5), theme(6), theme(7), theme(8), theme(9), theme(10), theme(11), theme(12), theme(13)]
}

impl Scene<'_> {
    /// Four kinds of noise at once. Two channels share each multiplication.
    #[inline(always)]
    pub fn noise(&self, x: f32, y: f32) -> [f32; 4] {
        let (qx, qy) = ((x * 256.0).floor() as i32 as u32, (y * 256.0).floor() as i32 as u32);
        let (xi, yi) = ((qx >> 8 & 255) as usize, (qy >> 8 & 255) as usize);
        let (fx, fy) = (qx & 255, qy & 255);
        let (xj, yj) = ((xi + 1) & 255, (yi + 1) & 255);
        let s = &self.paint.noise;
        let (a, b, c, d) = (s[yi << 8 | xi], s[yi << 8 | xj], s[yj << 8 | xi], s[yj << 8 | xj]);
        const M: u32 = 0xff00ff;
        let lerp = |a: u32, b: u32, t: u32| (a.wrapping_mul(256u32.wrapping_sub(t)).wrapping_add(b.wrapping_mul(t)) >> 8) & M;
        let even = lerp(lerp(a & M, b & M, fx), lerp(c & M, d & M, fx), fy);
        let odd = lerp(lerp(a >> 8 & M, b >> 8 & M, fx), lerp(c >> 8 & M, d >> 8 & M, fx), fy);
        let k = 1.0 / 255.0;
        [(even & 255) as i32 as f32 * k, (odd & 255) as i32 as f32 * k, (even >> 16) as i32 as f32 * k, (odd >> 16) as i32 as f32 * k]
    }
    /// How much sun reaches a place, from what stands still and from what moves.
    #[inline(always)]
    fn sunlight(&self, p: V3, n: V3) -> f32 {
        let slope = 1.0 - sat(n.dot(SUN));
        let q = p + n * (0.10 + 0.34 * slope) + SUN * (0.12 + 0.30 * slope);
        let d = q - MIDDLE;
        let k = 1.0 / SHADOW_CELL;
        let (across, along) = (d.dot(self.axis_r), d.dot(self.axis_u));
        let (x, y) = (across * k + SHADOW as f32 * 0.5 - 0.5, along * k + SHADOW as f32 * 0.5 - 0.5);
        let deep = d.dot(SUN);
        let mut lit = 1.0;
        if x > 1.0 && y > 1.0 && x < SHADOW as f32 - 3.0 && y < SHADOW as f32 - 3.0 {
            let z = deep * SHADOW_DEEP + 32768.0;
            let (xi, yi) = (x as i32, y as i32);
            let (fx, fy) = (x - xi as f32, y - yi as f32);
            let o = yi as usize * SHADOW + xi as usize;
            let s = &self.shadow.near;
            let t = |i: usize| if s[i] as i32 as f32 > z { 0.0 } else { 1.0 };
            let v = mix(mix(t(o), t(o + 1), fx), mix(t(o + SHADOW), t(o + SHADOW + 1), fx), fy);
            lit = smooth(0.32, 0.68, v);
        }
        if lit > 0.0 {
            for b in self.discs {
                let (dx, dy) = (b[0] - across, b[1] - along);
                let d2 = dx * dx + dy * dy;
                if d2 < b[3] && b[2] > deep && b[2] < deep + 9.0 {
                    lit = min(lit, smooth(0.82, 0.98, (d2 / b[3]).sqrt()));
                }
            }
        }
        lit
    }

    /// The sky in a direction, with the sea of clouds below it.
    #[inline(always)]
    pub fn sky(&self, d: V3, water: bool) -> V3 {
        let m = &self.f.mood;
        let len = d.dot(d).sqrt();
        let d = d * (1.0 / len);
        let v = d.y;
        let toward = sat(d.dot(SUN));
        let up = max(v, 0.0);
        let mut c = if up < 0.22 { mix3(m.low, m.mid, smooth(-0.04, 0.24, up)) } else { mix3(m.mid, m.top, smooth(0.16, 0.86, up)) };
        let g2 = toward * toward;
        let g8 = g2 * g2 * g2 * g2;
        c = c + m.glow * (0.10 * g2 * m.sun_disc + 0.26 * g8 * m.sun_disc);
        if m.stars > 0.01 && up > 0.02 && !water {
            c = c + self.stars(d) * (m.stars * smooth(0.02, 0.25, up));
        }
        if m.aurora > 0.01 && up > 0.05 {
            let az = d.x * 1.4 + d.z * 0.5;
            let w = self.noise(az * 40.0 + self.f.time * 0.9, up * 10.0 + self.f.time * 0.4);
            let band = 0.42 + 0.22 * (w[0] - 0.5) * 2.0;
            let curtain = smooth(band - 0.02, band + 0.03, up) * (1.0 - smooth(band + 0.05, band + 0.42, up));
            let rays = 0.45 + 0.55 * w[2];
            c = c + mix3(v3(0.10, 0.75, 0.62), v3(0.55, 0.25, 0.85), sat((up - band) * 3.0)) * (curtain * rays * m.aurora * 0.55);
        }
        // The great ringed moon and its small friend.
        let moon = v3(0.36, 0.42, 0.833);
        let cm = d.dot(moon);
        if cm > 0.955 {
            c = self.moon(d, moon, cm, c);
        }
        let disc = d.dot(SUN);
        if disc > 0.9985 && m.sun_disc > 0.0 {
            c = mix3(c, v3(1.0, 0.99, 0.94), smooth(0.9985, 0.9989, disc) * m.sun_disc);
        }
        if v > SKY_LOW {
            if let Some(dream) = self.dream {
                let c = self.carved(dream, d, v, g8, c);
                return if v < 0.0 { mix3(c, self.cloud_sea(d, c), smooth(0.0, -0.030, v)) } else { c };
            }
            let az = atan2(d.x, d.z) * (1.0 / TAU) + self.f.time * 0.00035 + 1.0;
            let x = fract(az) * SKY_W as f32;
            let y = (v - SKY_LOW) * (1.0 / (SKY_HIGH - SKY_LOW)) * SKY_H as f32;
            if y < SKY_H as f32 - 1.5 {
                let (xi, yi) = (x as i32 as usize, y as i32 as usize);
                let (fx, fy) = (x - xi as f32, y - yi as f32);
                let xa = if xi >= SKY_W { 0 } else { xi };
                let xb = if xa + 1 == SKY_W { 0 } else { xa + 1 };
                let s = &self.paint.sky;
                let (a, b) = (s[yi * SKY_W + xa], s[yi * SKY_W + xb]);
                let (e, g) = (s[(yi + 1) * SKY_W + xa], s[(yi + 1) * SKY_W + xb]);
                let get = |k: usize| mix(mix(a[k] as i32 as f32, b[k] as i32 as f32, fx), mix(e[k] as i32 as f32, g[k] as i32 as f32, fx), fy) * (1.0 / 255.0);
                let (light, cover) = (get(0), get(1));
                if cover > 0.004 {
                    let mut q = mix3(m.cloud_shade, m.cloud_lit, light);
                    q = q + m.glow * (0.10 * g8 * light * m.sun_disc);
                    // Far heaps sink into the haze at their feet.
                    q = mix3(q, m.low, 0.55 * (1.0 - smooth(-0.02, 0.17, v)));
                    c = mix3(c, q, cover);
                }
            }
        }
        if v < 0.0 {
            c = mix3(c, self.sea(d, c), smooth(0.0, -0.035, v));
        }
        c
    }

    /// The carved clouds in a direction.
    #[inline(always)]
    fn carved(&self, dream: &Dream, d: V3, v: f32, g8: f32, c: V3) -> V3 {
        let m = &self.f.mood;
        let az = crate::gpu::gpu_atan2(d.x, d.z) * (1.0 / TAU) + self.f.time * 0.0002 + 1.0;
        let x = fract(az) * FINE_W as f32 - 0.5;
        let y = clamp((v - SKY_LOW) * (1.0 / (SKY_HIGH - SKY_LOW)) * FINE_H as f32 - 0.5, 0.0, FINE_H as f32 - 1.01);
        let (xi, yi) = (ifloor(x), y as i32);
        let (fx, fy) = (x - xi as f32, y - yi as f32);
        let at = |a: i32, b: i32| {
            let x = (xi + a) & (FINE_W as i32 - 1);
            // Two halves, one after the other.
            dream.sky[((x >> 11) * 2048 * FINE_H as i32 + (yi + b) * 2048 + (x & 2047)) as usize]
        };
        let (a, b, e, g) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1));
        let get = |k: u32| mix(mix((a >> k & 255) as i32 as f32, (b >> k & 255) as i32 as f32, fx), mix((e >> k & 255) as i32 as f32, (g >> k & 255) as i32 as f32, fx), fy) * (1.0 / 255.0);
        let cover = get(8) * smooth(SKY_HIGH, SKY_HIGH - 0.12, v);
        if cover < 0.004 {
            return c;
        }
        let (light, thin, deep) = (get(0), get(16), get(24));
        let mut q = mix3(m.cloud_shade, m.cloud_lit, light);
        // Edges against the sun are rimmed with light.
        q = q + m.glow * ((0.10 * light + 0.85 * thin) * g8 * m.sun_disc);
        q = mix3(q, m.low, 0.50 * (1.0 - smooth(-0.02, 0.15, v)) + 0.18 * deep);
        mix3(c, q, cover)
    }

    #[inline(never)]
    fn moon(&self, d: V3, moon: V3, cm: f32, c: V3) -> V3 {
        let m = &self.f.mood;
        let r = UP.cross(moon).norm();
        let u = moon.cross(r);
        let (x, y) = (d.dot(r) / cm * 7.0, d.dot(u) / cm * 7.0);
        let pale = mix3(m.mid, m.cloud_lit, 0.5);
        let show = 0.45 + 0.5 * m.stars;
        let mut c = c;
        let q = (x * x + y * y).sqrt();
        // The ring, tilted.
        let (a, b) = (x * 0.94 + y * 0.34, (y * 0.94 - x * 0.34) * 3.6);
        let ring = (a * a + b * b).sqrt();
        let band = smooth(1.22, 1.26, ring) * (1.0 - smooth(1.74, 1.78, ring)) * if ring > 1.46 && ring < 1.52 { 0.25 } else { 1.0 };
        let front = b < 0.0;
        if !front {
            c = mix3(c, pale, band * show * 0.75);
        }
        if q < 0.86 {
            let z = (0.7396 - q * q).sqrt();
            let l = (v3(x, y, z) * 1.163).dot(v3(-0.72, 0.48, 0.5));
            let w = self.noise(x * 18.0 + y * 8.0, y * 46.0)[0];
            let tone = mix3(m.cloud_shade, m.cloud_lit, 0.25 + 0.6 * smooth(-0.02, 0.10, l + (w - 0.5) * 0.12));
            let tone = mix3(tone, m.glow, 0.18 * smooth(0.45, 0.55, w));
            c = mix3(c, tone, show * (1.0 - smooth(0.845, 0.86, q)));
        }
        if front {
            c = mix3(c, pale, band * show * 0.75);
        }
        let (x2, y2) = (x - 1.45, y - 0.92);
        let q2 = (x2 * x2 + y2 * y2).sqrt();
        if q2 < 0.15 {
            c = mix3(c, m.cloud_lit, show * 0.8 * (1.0 - smooth(0.13, 0.145, q2)));
        }
        c
    }

    #[inline(never)]
    fn stars(&self, d: V3) -> V3 {
        let mut sum = ZERO;
        // Cells on a cube around the camera.
        let (ax, ay, az) = (abs(d.x), abs(d.y), abs(d.z));
        let (u, v, face) = if ay > ax && ay > az { (d.x / ay, d.z / ay, 0) } else if ax > az { (d.z / ax, d.y / ax, if d.x > 0.0 { 1 } else { 2 }) } else { (d.x / az, d.y / az, if d.z > 0.0 { 3 } else { 4 }) };
        for (scale, bright) in [(34.0, 1.0), (75.0, 0.55)] {
            let (x, y) = (u * scale, v * scale);
            let (ix, iy) = (ifloor(x), ifloor(y));
            let h = hash2(ix + face * 1000, iy);
            if h & 3 == 0 {
                let (px, py) = (0.2 + 0.6 * unit(h), 0.2 + 0.6 * unit(h.wrapping_mul(0x9E3779B1)));
                let (dx, dy) = (x - ix as f32 - px, y - iy as f32 - py);
                let r = (dx * dx + dy * dy).sqrt();
                let twinkle = 0.65 + 0.35 * sin(self.f.time * (1.0 + unit(h >> 2) * 3.0) + unit(h) * 90.0);
                let size = 0.05 + 0.07 * unit(h.wrapping_mul(0x85EBCA77));
                let s = (1.0 - smooth(size * 0.4, size, r)) * twinkle * bright;
                sum = sum + mix3(v3(1.0, 0.92, 0.8), v3(0.75, 0.88, 1.0), unit(h >> 4)) * s;
            }
        }
        sum
    }

    #[inline(always)]
    fn sea(&self, d: V3, far: V3) -> V3 {
        let m = &self.f.mood;
        let level = self.f.sea_y;
        let t = (self.f.cam.y - level) / max(-d.y, 0.0005);
        let (x, z) = (self.f.cam.x + d.x * t, self.f.cam.z + d.z * t);
        let k = SEA as f32 / SEA_SIZE;
        let (u, v) = ((x + self.f.time * 1.6) * k, (z + self.f.time * 0.5) * k);
        let (xi, yi) = (ifloor(u), ifloor(v));
        let (fx, fy) = (u - xi as f32, v - yi as f32);
        let w = SEA as i32 - 1;
        let at = |a: i32, b: i32| self.paint.sea[((yi + b) & w) as usize * SEA + ((xi + a) & w) as usize];
        let (a, b, c, e) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1));
        let get = |k: usize| mix(mix(a[k] as i32 as f32, b[k] as i32 as f32, fx), mix(c[k] as i32 as f32, e[k] as i32 as f32, fx), fy) * (1.0 / 255.0);
        let (light, cover) = (get(0), get(1));
        let haze = 1.0 - exp_neg(t * 0.0016);
        let light = mix(light, 0.62, haze);
        let lit = mix3(m.sea * m.sun, m.cloud_lit, 0.5);
        let mut q = mix3(m.cloud_shade, lit, light);
        q = mix3(mix3(m.mid, m.cloud_shade, 0.6), q, 0.35 + 0.65 * cover);
        mix3(q, far, haze * 0.9)
    }

    /// Lamplight on a surface, in two flat steps.
    #[inline(always)]
    fn lamps(&self, p: V3, n: V3, spread: f32) -> V3 {
        let mut sum = ZERO;
        let k = self.f.mood.lamp;
        for l in self.lamps {
            let to = l.p - p;
            let d2 = to.dot(to);
            if d2 < l.r * l.r {
                let d = d2.sqrt();
                let t = 1.0 - d / l.r;
                let face = sat(to.dot(n) / (d + 0.05) * (1.0 - spread) + spread);
                let step = 0.45 * smooth(0.0, 0.10, t) + 0.3 * smooth(0.34, 0.42, t) + 0.35 * smooth(0.66, 0.74, t) + 0.35 * t * t;
                sum = sum + l.c * (step * (0.35 + 0.65 * smooth(0.05, 0.35, face)) * k);
            }
        }
        // Many lamps, or a near one, glow rather than burn out.
        let l = max(sum.x, max(sum.y, sum.z));
        if l > 0.0 { sum * (0.86 * (1.0 - exp_neg(l)) / l) } else { sum }
    }

    /// The dark between the camera and a place, from 0 to 1.
    #[inline(always)]
    pub fn hush(&self, p: V3, far: f32) -> f32 {
        let f = self.f;
        let c = f.cam;
        // Well clear of it, there is nothing to work out.
        let margin = 2.0 + 4.6 * (1.0 + far * 0.02);
        if c.y > f.hush_y && p.y > f.hush_y + margin * 0.5 && f.hush_n.dot(c) > f.hush_d && f.hush_n.dot(p) > f.hush_d + margin {
            return 0.0;
        }
        let w = self.noise(p.x * 1.9 + f.time * 5.0, p.z * 1.9 - f.time * 3.0);
        let w2 = self.noise(p.x * 0.6 - f.time * 1.1, (p.z + p.y * 1.5) * 0.6);
        let ripple = ((w[0] - 0.5) * 2.2 + (w2[0] - 0.5) * 7.0) * (1.0 + far * 0.02);
        let share = |a: f32, b: f32| {
            // `a` and `b` tell how deep the camera and the place are.
            if a <= 0.0 && b <= 0.0 { 0.0 } else if a > 0.0 && b > 0.0 { 1.0 } else { max(a, b) / (abs(a) + abs(b) + 1e-4) }
        };
        let by_height = share(f.hush_y - c.y, f.hush_y + ripple * 0.5 - p.y);
        let by_front = share(f.hush_d - f.hush_n.dot(c), f.hush_d + ripple - f.hush_n.dot(p));
        let s = max(by_height, by_front);
        if s <= 0.0 {
            return 0.0;
        }
        let mut a = 1.0 - exp_neg(min(far * s, 60.0) * f.hush);
        for l in self.lamps {
            let to = l.p - p;
            let d2 = to.dot(to);
            if l.clears > 0.0 && d2 < l.r * l.r * 1.2 {
                let d = d2.sqrt();
                a *= 1.0 - l.clears * (1.0 - smooth(l.r * 0.45, l.r * 0.8, d + (w[1] - 0.5) * 1.2));
            }
        }
        a
    }

    #[inline(always)]
    pub fn ground_color(&self, it: &Isle, p: V3, n: V3, fine: f32, dry: f32) -> V3 {
        let t = &self.themes[it.theme as usize % 14];
        let wide = self.noise(p.x * 3.4, p.z * 3.4);
        let near = self.noise(p.x * 17.0 + wide[0] * 12.0, p.z * 17.0);
        let detail = (near[2] - 0.5) * fine;
        let mut c = mix3(t[2], t[0], smooth(0.40, 0.52, wide[0] + detail * 0.30));
        c = mix3(c, t[1], smooth(0.62, 0.70, wide[2] + detail * 0.45) * 0.85);
        c = mix3(c, t[3], smooth(0.58, 0.72, dry + detail * 0.25) * 0.55);
        c = c * (1.0 + detail * 0.10);
        if it.theme == 13 {
            c = self.quilt(p, n, t);
        }
        if it.theme == 10 {
            // Sand on the islets, and a dim bed below the water.
            c = mix3(c, v3(0.50, 0.45, 0.57) * (0.94 + 0.12 * near[0]), smooth(0.22, 0.02, p.y));
        }
        let (dx, dz) = (p.x - it.x, p.z - it.z);
        let k = it.n as i32 as f32 * 2.0 / (it.r * 2.3);
        let (gx, gz) = ((dx + it.r * 1.15) * k, (dz + it.r * 1.15) * k);
        let w = it.n as i32 * 2;
        let (ix, iz) = (gx as i32, gz as i32);
        if ix >= 0 && iz >= 0 && ix < w - 1 && iz < w - 1 {
            let (fx, fz) = (gx - ix as f32, gz - iz as f32);
            let i = it.s0 as usize + (iz * w + ix) as usize;
            let s = &self.land.splat;
            let w = w as usize;
            let (a, b, e, g) = (s[i], s[i + 1], s[i + w], s[i + w + 1]);
            if (a | b | e | g) != 0 {
                let get = |k: u32| mix(mix((a >> k & 255) as i32 as f32, (b >> k & 255) as i32 as f32, fx), mix((e >> k & 255) as i32 as f32, (g >> k & 255) as i32 as f32, fx), fz) * (1.0 / 255.0);
                c = c * (1.0 - 0.42 * smooth(0.12, 0.8, get(8) + detail * 0.2));
                let path = smooth(0.42, 0.56, get(0) + (near[1] - 0.5) * 0.34 * fine + (wide[2] - 0.5) * 0.1);
                if path > 0.0 {
                    let pebble = smooth(0.70, 0.78, near[3] + (near[1] - 0.5) * 0.3);
                    c = mix3(c, t[4] * ((0.94 + 0.12 * near[0]) * (1.0 - 0.10 * pebble * fine)), path);
                }
            }
        }
        let steep = smooth(0.80, 0.70, n.y + detail * 0.10);
        if steep > 0.0 {
            c = mix3(c, t[5] * (0.86 + 0.25 * near[1]), steep);
        }
        if p.y < it.water + 0.7 {
            let wet = smooth(it.water + 0.7, it.water + 0.1, p.y + detail);
            c = mix3(c, t[4] * 0.92, wet);
        }
        c
    }

    /// A quilt for the ground of the dream: patches of cloth, some with dots, joined by pale stitches.
    fn quilt(&self, p: V3, n: V3, t: &[V3; 6]) -> V3 {
        let (u, v) = (p.x * 0.36 + p.z * 0.08, p.z * 0.36 - p.x * 0.08);
        let (iu, iv) = (u.floor(), v.floor());
        let (a, b) = (u - iu - 0.5, v - iv - 0.5);
        let h = hash2(iu as i32, iv as i32) >> 9;
        let k = h & 7;
        let base = if k < 2 { t[0] } else if k == 2 { t[3] } else if k == 3 { v3(0.56, 0.44, 0.66) } else if k == 4 { v3(0.80, 0.62, 0.70) } else if k == 5 { v3(0.42, 0.56, 0.78) } else if k == 6 { v3(0.86, 0.80, 0.72) } else { t[1] };
        // Dots, stripes, or plain cloth.
        let form = h >> 4 & 3;
        let mark = if form == 0 {
            let (x, y) = (fract(a * 4.0 + 0.5) - 0.5, fract(b * 4.0 + 0.5) - 0.5);
            smooth(0.070, 0.050, x * x + y * y)
        } else if form == 1 {
            smooth(0.18, 0.22, abs(fract(a * 5.0) - 0.5)) * 0.6
        } else {
            0.0
        };
        let c = mix3(base, mix3(base, v3(0.95, 0.92, 0.88), 0.55), mark * 0.55);
        let edge = 0.5 - max(abs(a), abs(b));
        let along = if abs(a) > abs(b) { b } else { a };
        let stitch = smooth(0.012, 0.006, abs(edge - 0.045)) * smooth(0.10, 0.16, abs(fract(along * 9.0) - 0.5));
        let c = c * mix(0.62, 1.0, smooth(0.0, 0.05, edge));
        mix3(c, v3(0.98, 0.94, 0.86), stitch * 0.8 * sat(n.y * 1.5 - 0.4))
    }

    /// The color of a tuft, lit at its root, so that blades are cheap to draw.
    pub fn tuft_color(&self, i: usize, root: V3, dry: f32) -> V3 {
        let base = self.ground_color(&self.land.isles[i], root, UP, 0.0, dry);
        self.light(base, self.sunlight(root + UP * 0.2, UP), UP) + base * self.lamps(root, UP, 0.6)
    }

    /// The color of a surface, or of the sky where `cover` is 0.
    #[inline(always)]
    fn point(&self, b: &Buffers, lens: &Lens, x: f32, y: f32, i: usize) -> V3 {
        let f = self.f;
        let ray = lens.f + lens.r * ((x - lens.cx) / lens.k) + lens.u * ((lens.cy - y) / lens.k);
        let id = b.cover[i];
        let m = &f.mood;
        let mut c;
        let p;
        let depth;
        if id == 0 {
            c = self.sky(ray, false);
            depth = 420.0;
            p = lens.cam + ray * depth;
        } else {
            let t = b.tris[id as usize];
            let (s0, s1, s2): (&Seen, &Seen, &Seen) = (&b.seen[t.a as usize], &b.seen[t.b as usize], &b.seen[t.c as usize]);
            let (e1x, e1y, e2x, e2y) = (s1.x - s0.x, s1.y - s0.y, s2.x - s0.x, s2.y - s0.y);
            let inv = 1.0 / (e1x * e2y - e1y * e2x);
            let (qx, qy) = (x - s0.x, y - s0.y);
            depth = 1.0 / b.depth[i];
            let k1 = (qx * e2y - e2x * qy) * inv * s1.iw * depth;
            let k2 = (e1x * qy - qx * e1y) * inv * s2.iw * depth;
            let k0 = 1.0 - k1 - k2;
            p = lens.cam + ray * depth;
            let mut n = s0.n * k0 + s1.n * k1 + s2.n * k2;
            let kind = s0.c >> 24 & 15;
            if n.dot(ray) > 0.0 && (kind == mat::CLOTH || kind == mat::LEAF) {
                n = -n;
            }
            n = n * (1.0 / (n.dot(n) + 1e-9).sqrt());
            c = self.surface(t.inst, kind, s0, s1, s2, k0, k1, k2, p, n, ray, depth);
        }

        // Air between here and there takes the color of the horizon.
        if id != 0 {
            let toward = sat(ray.dot(SUN) / (ray.dot(ray)).sqrt());
            let g = toward * toward;
            let air = mix3(m.low, m.mid, 0.35) + m.glow * (0.16 * g * g * m.sun_disc);
            c = mix3(c, air, (1.0 - exp_neg(max(depth - 14.0, 0.0) * m.haze)) * 0.92);
        }

        // Where color was stolen, and where it has come back.
        // Whoever carries light keeps their colors.
        let mut s = if id == 0 || (b.tris[id as usize].inst & 0x10000 == 0 && b.tris[id as usize].key >= 42000) { m.sat } else { m.sat * f.drain };
        if f.nwaves > 0 {
            for (w, rim) in f.waves[..f.nwaves as usize].iter().zip(&f.rims) {
                let d = (p - w.p).len();
                s = max(s, mix(m.sat * f.drain, m.sat, smooth(w.r + 4.0, w.r - 4.0, d)));
                if *rim > 0.0 && id != 0 {
                    c = c + v3(1.0, 0.86, 0.5) * ((1.0 - smooth(0.0, 3.5, abs(d - w.r))) * 0.55 * *rim);
                }
            }
        }
        if s != 1.0 {
            let l = c.x * 0.30 + c.y * 0.56 + c.z * 0.14;
            c = v3(mix(l * 0.98, c.x, s), mix(l * 0.99, c.y, s), mix(l * 1.05, c.z, s));
        }

        if f.hush > 0.0 {
            let a = self.hush(p, depth);
            if a > 0.0 {
                let w = self.noise(p.x * 2.3 + f.time * 4.0, (p.y + p.z) * 2.3 - f.time * 6.0);
                let deep = mix3(f.dark, f.dark * 0.3, sat(a * 1.3 - 0.3));
                let vein = smooth(0.70, 0.84, w[0]) * (1.0 - a) * a * 1.6;
                // Slow folds in the distance, so that it is never flat.
                let q = self.noise(ray.x * 26.0 / ray.dot(ray).sqrt() + f.time * 0.8, ray.y * 60.0 - f.time * 1.6);
                let fold = f.dark * 2.1 * (smooth(0.46, 0.86, q[0]) * sat(depth * 0.012));
                c = mix3(c, deep + fold + f.vein * vein, a);
            }
        }
        c
    }

    #[inline(always)]
    fn surface(&self, inst: u32, kind: u32, s0: &Seen, s1: &Seen, s2: &Seen, k0: f32, k1: f32, k2: f32, p: V3, n: V3, ray: V3, depth: f32) -> V3 {
        let f = self.f;
        let m = &f.mood;
        let flat = n.dot(SUN);
        let fine = sat(1.35 - depth * 0.022);
        if kind == mat::GROUND {
            let it = &self.land.isles[inst as usize];
            let base = self.ground_color(it, p, n, fine, s0.u * k0 + s1.u * k1 + s2.u * k2);
            let lit = smooth(0.10, 0.24, flat) * self.sunlight(p, n);
            let c = self.light(base, lit, n) + base * self.lamps(p, n, 0.35) * if it.theme == 5 { 0.42 } else if it.theme == 6 { 0.7 } else { 1.0 };
            return if it.theme == 9 { self.wet(p, n, ray, c) } else { c };
        }
        if kind == mat::BLADE {
            return unpack(s0.c) * k0 + unpack(s1.c) * k1 + unpack(s2.c) * k2;
        }
        let mut base = unpack(s0.c);
        if s1.c != s0.c || s2.c != s0.c {
            base = base * k0 + unpack(s1.c) * k1 + unpack(s2.c) * k2;
        }
        let it = if inst & 0x10000 != 0 { &self.statics[(inst & 0xffff) as usize] } else { &f.insts[(inst & 0xffff) as usize] };
        let tint = (it.tint >> 24) as i32 as f32 * (1.0 / 255.0);
        if tint > 0.0 && kind != mat::ROCK || tint > 0.0 && inst & 0x20000 == 0 {
            base = mix3(base, unpack(it.tint), tint);
        }
        let len = ray.dot(ray).sqrt();
        let view = ray * (-1.0 / len);
        let facing = sat(n.dot(view));
        match kind {
            mat::LEAF => {
                let w = self.noise((p.x + p.y * 0.6) * 19.0, (p.z - p.y * 0.8) * 19.0);
                let leaf = (w[3] - 0.5) * 0.42 * fine + (w[0] - 0.5) * 0.25;
                let sun = self.sunlight(p + n * 0.25 + SUN * min(0.25 + depth * 0.03, 1.5), n);
                let l = flat + leaf;
                let lit = smooth(0.02, 0.14, l) * mix(0.25, 1.0, sun);
                let mut c = self.light(base, lit, n);
                c = mix3(c, base * m.sun * 1.18 + v3(0.05, 0.05, 0.0), smooth(0.52, 0.62, l) * sun * 0.7);
                // Light through the leaves when the sun is behind them.
                let through = sat(-view.dot(SUN)) * (1.0 - facing);
                c = c + v3(0.35, 0.42, 0.08) * (through * through * 0.7 * m.sun_disc);
                c + base * self.lamps(p, n, 0.5)
            }
            mat::ROCK => {
                let w = self.noise((p.x + p.z) * 7.0, p.y * 15.0 + (p.x - p.z) * 2.5);
                let layer = (w[0] - 0.5) * 0.30 + (w[2] - 0.5) * 0.18 * fine;
                base = base * (1.0 + layer);
                let l = flat + (w[1] - 0.5) * 0.22 * fine;
                let lit = smooth(0.08, 0.20, l) * self.sunlight(p, n);
                let mut c = self.light(base, lit, n);
                if n.y > 0.35 && inst & 0x20000 == 0 {
                    // Moss where rain would lie.
                    let moss = smooth(0.62, 0.74, n.y + (w[0] - 0.5) * 0.7);
                    c = mix3(c, self.light(f.moss, lit, n), moss * 0.75);
                }
                c + base * self.lamps(p, n, 0.25)
            }
            mat::SHELL => {
                let lit = smooth(0.0, 0.10, flat) * self.sunlight(p, n);
                let mut c = self.light(base, lit, n);
                let h = (view + SUN).norm().dot(n);
                c = c + v3(1.0, 0.98, 0.9) * (smooth(0.972, 0.982, h) * lit * 0.55);
                let rim = smooth(0.62, 0.78, 1.0 - facing) * sat(0.6 + n.y * 0.5);
                c = c + (m.sky_light * 1.6 + m.sun * 0.10) * rim;
                c + base * self.lamps(p, n, 0.2) + base * it.glow
            }
            mat::FACE => self.face(it, s0.u * k0 + s1.u * k1 + s2.u * k2, s0.v * k0 + s1.v * k1 + s2.v * k2, n, view),
            mat::GLOW => {
                let c = base * (0.55 + it.glow);
                mix3(c, v3(1.0, 1.0, 0.96), sat(it.glow * 0.5) * smooth(0.35, 0.95, facing))
            }
            mat::LAMP => {
                // Glass: dull until it is lit.
                let on = sat(it.glow);
                let glass = self.light(mix3(base, v3(0.62, 0.74, 0.80), 0.5) * 0.75, smooth(0.0, 0.2, flat), n);
                let hot = mix3(base * 1.15, v3(1.0, 0.99, 0.90), smooth(0.30, 0.90, facing));
                let spec = smooth(0.97, 0.98, (view + SUN).norm().dot(n)) * 0.5;
                mix3(glass, hot, on) + v3(spec, spec, spec)
            }
            mat::CRYSTAL => {
                let w = self.noise((p.x + p.y) * 9.0, (p.z + p.y) * 9.0);
                let deep = base * (0.30 + 0.35 * m.sun.y);
                let edge = smooth(0.25, 0.9, 1.0 - facing);
                let glint = smooth(0.55, 0.62, fract(facing * 2.3 + w[0] * 0.35 + (n.x + n.z) * 0.7)) * 0.35;
                let pulse = 0.85 + 0.15 * sin(f.time * 1.6 + p.x + p.z);
                let up = sat((p.y - it.m.t.y) * 0.25);
                deep + base * (edge * 0.75 + glint + it.glow * pulse * (0.45 + 0.4 * up)) + v3(1.0, 1.0, 1.0) * (smooth(0.9, 0.97, (view + SUN).norm().dot(n)) * 0.6) + base * self.lamps(p, n, 0.4)
            }
            mat::WATER => self.water(p, view, depth, base),
            mat::WOOD => {
                let w = self.noise((p.x + p.z) * 5.0, p.y * 26.0);
                base = base * (0.93 + 0.18 * (w[2] - 0.5) * fine + 0.10 * w[0]);
                let lit = smooth(0.04, 0.14, flat) * self.sunlight(p, n);
                self.light(base, lit, n) + base * self.lamps(p, n, 0.25)
            }
            mat::CLOTH => {
                let lit = smooth(-0.05, 0.08, flat) * self.sunlight(p, n);
                self.light(base, lit, n) + base * self.lamps(p, n, 0.4)
            }
            mat::SHADE => {
                // A creature of the Hush: no light on it, only a thin edge.
                let w = self.noise((p.x + p.y) * 14.0 + f.time * 9.0, (p.z - p.y) * 14.0);
                let edge = smooth(0.55, 0.8, 1.0 - facing + (w[0] - 0.5) * 0.4);
                mix3(v3(0.035, 0.02, 0.07), f.edge, edge * 0.8) + base * it.glow
            }
            mat::WALL => {
                // A house front: rows of windows, some of them lit.
                let along = if abs(n.x) > abs(n.z) { p.z } else { p.x };
                let (a, b) = (along * 0.55, p.y * 0.40);
                let (ia, ib) = (ifloor(a), ifloor(b));
                let (u, v) = (abs(a - ia as f32 - 0.5), abs(b - ib as f32 - 0.5));
                let pane = smooth(0.34, 0.31, u) * smooth(0.32, 0.29, v) * smooth(0.6, 0.5, abs(n.y));
                let h = hash2(ia + (it.key >> 4) as i32 * 13 + (n.x * 2.0) as i32 * 7, ib * 31 + (n.z * 2.0) as i32);
                let on = unit(h) < 0.34;
                let tone = unit(h.wrapping_mul(0x9E3779B1));
                let shine = if tone < 0.62 { v3(1.0, 0.78, 0.42) } else if tone < 0.84 { v3(0.55, 0.85, 1.0) } else { v3(1.0, 0.55, 0.75) };
                let bar = smooth(0.03, 0.02, u) + smooth(0.02, 0.012, v);
                let night = sat(m.lamp);
                let glass = if on { mix3(base * 0.6, shine * (0.75 + 0.25 * tone), night) } else { mix3(v3(0.10, 0.13, 0.22), m.low * 0.55, 0.25 + 0.3 * (1.0 - facing)) };
                let lit = smooth(0.04, 0.15, flat) * self.sunlight(p, n);
                let course = 1.0 - 0.10 * smooth(0.44, 0.47, v);
                let c = self.light(base * course, lit, n) + base * self.lamps(p, n, 0.25);
                mix3(c, glass * (1.0 - 0.5 * sat(bar)), pane)
            }
            mat::PUFF => {
                // Cloud folk.
                let l = n.dot(v3(-0.45, 0.75, -0.48)) + n.y * 0.15;
                let lit = smooth(0.0, 0.35, l);
                let c = mix3(mix3(base, m.cloud_shade, 0.45), mix3(base, v3(1.0, 1.0, 1.0), 0.45) * mix3(ONE, m.sun, 0.5), lit);
                c + base * it.glow + base * (self.lamps(p, n, 0.6) * 0.6)
            }
            _ => {
                let lit = smooth(0.04, 0.15, flat) * self.sunlight(p, n);
                let mut c = self.light(base, lit, n);
                let rim = smooth(0.66, 0.80, 1.0 - facing);
                c = c + m.sky_light * rim;
                c + base * self.lamps(p, n, 0.25) + base * it.glow
            }
        }
    }

    /// Rain on a street: puddles that hold the sky, and long reflections of the lamps.
    #[inline(never)]
    fn wet(&self, p: V3, n: V3, ray: V3, c: V3) -> V3 {
        let m = &self.f.mood;
        let d = ray * (1.0 / ray.dot(ray).sqrt());
        let w = self.noise(p.x * 2.1, p.z * 2.1);
        let ring = self.noise(p.x * 24.0 + self.f.time * 11.0, p.z * 24.0 - self.f.time * 9.0);
        let puddle = smooth(0.50, 0.58, w[0] + (w[2] - 0.5) * 0.2);
        let n = (n + v3(ring[1] - 0.5, 0.0, ring[0] - 0.5) * (0.05 + 0.05 * (1.0 - puddle))).norm();
        let r = d - n * (2.0 * d.dot(n));
        let sheen = (0.22 + 0.5 * puddle) * smooth(0.0, 0.9, 1.0 + d.y);
        let mut c = mix3(c, mix3(m.low, m.mid, sat(r.y * 1.6)), sheen * 0.55);
        let out = r.x * r.x + r.z * r.z;
        // Every lamp counts, not only those near these rows, or the strips would not match.
        for l in &self.f.lamps[..self.f.nlamps as usize] {
            let to = l.p - p;
            let dot = to.x * r.x + to.z * r.z;
            let flat = to.x * to.x + to.z * to.z;
            if dot <= 0.0 || dot * dot < 0.970 * flat * out {
                continue;
            }
            let far = to.len();
            // Stretched upright, as reflections on wet ground are.
            let side = dot / (flat * out).sqrt();
            let tall = abs(to.y / (far + 0.01) - r.y);
            c = c + l.c * (smooth(0.985, 1.0, side) * smooth(0.55, 0.0, tall) * sheen * 0.9 / (1.0 + far * 0.06));
        }
        c
    }

    /// The two tones of a color, in the sun and out of it.
    #[inline(always)]
    fn light(&self, base: V3, lit: f32, n: V3) -> V3 {
        let m = &self.f.mood;
        let dark = base * m.shade + m.sky_light * (0.5 + 0.5 * n.y);
        mix3(dark, base * m.sun, lit)
    }

    #[inline(never)]
    fn water(&self, p: V3, view: V3, depth: f32, base: V3) -> V3 {
        let f = self.f;
        let m = &f.mood;
        let t = f.time;
        let a = self.noise(p.x * 9.0 + t * 5.0, p.z * 9.0 + t * 2.0);
        let b = self.noise(p.x * 5.0 - t * 3.0, p.z * 6.0 + t * 3.5);
        let calm = 1.0 / (1.0 + depth * 0.03);
        let n = v3((a[0] - b[0]) * 0.08 * calm, 1.0, (a[1] - b[1]) * 0.06 * calm).norm();
        let d = view * -1.0;
        let r = d - n * (2.0 * d.dot(n));
        let r = v3(r.x, max(r.y, 0.02), r.z);
        let mirror = self.sky(r, true);
        let bed = match self.land.ground(p.x, p.z, p.y + 2.0) { Some((_, h)) => p.y - h, None => 3.0 };
        let deep = smooth(0.0, 2.6, bed);
        let body = mix3(mix3(base, v3(0.75, 0.95, 0.90), 0.45), base * 0.75, deep) * mix3(m.shade, m.sun, 0.55);
        let fresnel = 0.12 + 0.62 * smooth(0.55, 0.05, sat(view.y));
        let mut c = mix3(body, mirror, fresnel);
        let shore = smooth(0.62, 0.0, bed + 0.22 * sin(t * 1.4 + a[0] * 7.0));
        let line = smooth(0.35, 0.45, shore) * (1.0 - smooth(0.62, 0.72, shore)) + smooth(0.86, 0.92, shore);
        c = mix3(c, m.cloud_lit, line * 0.75);
        let spark = smooth(0.80, 0.86, a[1] * b[1] * 2.1) * smooth(0.02, 0.3, view.y);
        c = c + m.glow * (spark * 0.45);
        c + base * (self.lamps(p, UP, 0.8) * 0.8)
    }

    /// The robot's screen. `glow` holds its expression, and the tint how far its eyes are open.
    #[inline(never)]
    pub fn face(&self, it: &Inst, u: f32, v: f32, n: V3, view: V3) -> V3 {
        let look = it.glow as i32;
        let open = (it.tint & 255) as i32 as f32 * (1.0 / 255.0);
        let gx = ((it.tint >> 8 & 255) as i32 as f32 - 128.0) * (1.0 / 640.0);
        let gy = ((it.tint >> 16 & 255) as i32 as f32 - 128.0) * (1.0 / 640.0);
        // The eyes are large, far apart and low, which is what makes a face young.
        let (x, y) = (u - gx, v - 0.02 - gy);
        let mid = if x < 0.0 { -0.43 } else { 0.43 };
        let rx = x - mid;
        // To the outside is positive on both sides.
        let ex = if x < 0.0 { -rx } else { rx };
        let glass = mix3(v3(0.050, 0.065, 0.15), v3(0.11, 0.17, 0.33), smooth(-0.8, 0.9, v));
        let ink = match look { 3 => v3(0.66, 1.0, 0.72), 4 => v3(0.58, 0.80, 1.0), 5 => v3(1.0, 0.84, 0.38), _ => v3(0.52, 0.98, 0.95) };
        let oval = |px: f32, py: f32, cx: f32, cy: f32, wx: f32, wy: f32| {
            let (a, b) = ((px - cx) / wx, (py - cy) / wy);
            1.0 - smooth(0.86, 1.0, (a * a + b * b).sqrt())
        };
        let (mut lit, mut dark, mut glint) = (0.0, 0.0, 0.0);
        match look {
            // Happy: two arches.
            1 => {
                let q = (ex * ex * 1.60 + (y + 0.15) * (y + 0.15)).sqrt();
                lit = (1.0 - smooth(0.062, 0.088, abs(q - 0.300))) * smooth(-0.15, -0.10, y);
            }
            // Hurt: > <
            2 => {
                let a = abs(abs(y) * 0.95 - ex - 0.10);
                lit = (1.0 - smooth(0.055, 0.085, a)) * (1.0 - smooth(0.20, 0.23, abs(y)));
            }
            // Asleep: two bowls.
            6 => {
                lit = (1.0 - smooth(0.024, 0.046, abs(y + 0.06 - ex * ex * 1.5))) * (1.0 - smooth(0.19, 0.22, abs(ex)));
            }
            _ => {
                let wide = if look == 7 { 1.10 } else { 1.0 };
                let tall = max(open, 0.07);
                lit = oval(ex, y, 0.0, 0.0, 0.285 * wide, 0.425 * wide * tall);
                if open > 0.5 {
                    // A dark pupil in the light, and two highlights that make it look alive.
                    let small = if look == 7 { 0.62 } else { 1.0 };
                    dark = oval(rx, y, 0.0, 0.045, 0.206 * small, 0.310 * tall * small);
                    glint = max(oval(rx, y, -0.072, 0.150, 0.100, 0.116), oval(rx, y, 0.084, -0.128, 0.050, 0.057));
                    if look == 5 {
                        // Stars in its eyes.
                        let star = (abs(rx) * 6.2).sqrt() + (abs(y - 0.01) * 4.2).sqrt();
                        glint = max(1.0 - smooth(0.90, 1.0, star), oval(rx, y, 0.085, -0.17, 0.030, 0.034));
                    }
                }
                if look == 4 {
                    // Sad lids slope outward.
                    lit *= smooth(0.0, 0.03, 0.225 - y - ex * 0.42);
                }
                if look == 3 {
                    lit *= smooth(0.0, 0.03, 0.250 - y + ex * 0.45);
                }
            }
        }
        // A small mouth between the eyes.
        let my = v + 0.41;
        let mx = u - gx;
        let mut tongue = 0.0;
        let mouth = match look {
            1 | 5 => {
                // Laughing.
                let inside = (1.0 - smooth(0.115, 0.135, (mx * mx + my * my * 0.85).sqrt())) * (1.0 - smooth(0.030, 0.045, my));
                tongue = inside * oval(mx, my, 0.0, -0.105, 0.085, 0.062);
                inside
            }
            2 | 4 => (1.0 - smooth(0.018, 0.036, abs(my + 0.02 + mx * mx * 3.4))) * (1.0 - smooth(0.085, 0.10, abs(mx))),
            7 => 1.0 - smooth(0.060, 0.080, (mx * mx * 1.3 + my * my).sqrt()),
            6 => 0.0,
            3 => (1.0 - smooth(0.016, 0.034, abs(my + mx * mx * 1.2))) * (1.0 - smooth(0.06, 0.075, abs(mx))),
            // The mouth of a cat.
            _ => (1.0 - smooth(0.015, 0.033, abs(my + 0.030 - (abs(mx) - 0.052) * (abs(mx) - 0.052) * 11.0))) * (1.0 - smooth(0.096, 0.108, abs(mx))),
        };
        let scan = 0.95 + 0.05 * sin(v * 95.0);
        let bx = abs(mx) - 0.770;
        let blush = (1.0 - smooth(0.55, 1.0, (bx * bx * 36.0 + (v + 0.39) * (v + 0.39) * 92.0).sqrt())) * if look == 1 || look == 5 { 0.95 } else { 0.72 };
        let mut c = glass + ink * (0.07 * (1.0 - smooth(0.0, 1.0, (x * x + y * y).sqrt())));
        c = mix3(c, v3(1.0, 0.42, 0.50), blush);
        // The light of an eye is brighter below, where it would gather in a real one.
        let shine = ink * (scan * mix(0.72, 1.08, smooth(0.25, -0.28, y)));
        c = mix3(c, shine, lit);
        c = mix3(c, v3(0.045, 0.090, 0.20) + ink * (0.42 * smooth(0.06, -0.24, y)), dark * lit * 0.94);
        c = mix3(c, v3(1.05, 1.05, 1.0), glint * lit);
        c = mix3(c, ink * scan, mouth);
        c = mix3(c, v3(1.0, 0.45, 0.46), tongue);
        // The room reflected in the glass.
        let sheen = smooth(0.30, 0.34, u * 0.5 + v) * (1.0 - smooth(0.52, 0.56, u * 0.5 + v)) * 0.09 + smooth(0.70, 0.95, 1.0 - sat(n.dot(view))) * 0.22;
        c + self.f.mood.cloud_lit * sheen
    }
}

trait Sum2 {
    fn powi2_sum(self, o: f32) -> f32;
}
impl Sum2 for f32 {
    #[inline(always)]
    fn powi2_sum(self, o: f32) -> f32 {
        (self * self + o * o).sqrt()
    }
}

/// What a point shows: 0 for sky, and 1 where every point needs its own color, as on the robot and in grass.
#[inline(always)]
fn sort_of(b: &Buffers, i: usize) -> u32 {
    let id = b.cover[i];
    if id == 0 {
        return 0;
    }
    let key = b.tris[id as usize].key;
    if key == 0 || key >= 58000 { 1 } else { key }
}

/// Shades the rows that this worker needs. Within one surface every other point is the mean of its
/// neighbours, and only the lines are drawn at each point.
pub fn shade(b: &mut Buffers, scene: &Scene, lens: &Lens) {
    let (w, h) = (b.w, b.h);
    for y in 0..h {
        if b.rows[y] == 0 {
            continue;
        }
        let row = y * w;
        let v = y as f32 + 0.5;
        let mut x = 0;
        let mut sort = sort_of(b, row);
        let mut last = scene.point(b, lens, 0.5, v, row);
        b.color[row] = pack(ink(b, 0, y, row, last));
        while x + 1 < w {
            let i = row + x;
            let next = sort_of(b, i + 1);
            if x + 2 < w && next == sort && sort != 1 && sort_of(b, i + 2) == sort {
                let c = scene.point(b, lens, x as f32 + 2.5, v, i + 2);
                let m = (last + c) * 0.5;
                if sort == 0 {
                    b.color[i + 1] = pack(m);
                    b.color[i + 2] = pack(c);
                } else {
                    b.color[i + 1] = pack(ink(b, x + 1, y, i + 1, m));
                    b.color[i + 2] = pack(ink(b, x + 2, y, i + 2, c));
                }
                last = c;
                x += 2;
            } else {
                last = scene.point(b, lens, x as f32 + 1.5, v, i + 1);
                b.color[i + 1] = pack(ink(b, x + 1, y, i + 1, last));
                sort = next;
                x += 1;
            }
        }
    }
}

/// Draws a line on the nearer side of an edge, in a darker shade of the surface itself.
#[inline(always)]
fn ink(b: &Buffers, x: usize, y: usize, i: usize, c: V3) -> V3 {
    let id = b.cover[i];
    if id == 0 {
        return c;
    }
    let (w, h) = (b.w, b.h);
    let key = b.tris[id as usize].key;
    if key == 0 {
        return c;
    }
    let z = b.depth[i];
    let mut edge = 0.0;
    let mut look = |k: usize| {
        let other = b.cover[k];
        if other == id {
            return;
        }
        let oz = b.depth[k];
        let okey = b.tris[other as usize].key;
        if other == 0 || (okey != key && z > oz * 1.0005) || z > oz * 1.35 {
            let gap = if other == 0 { 1.0 } else { smooth(1.0, 1.10, z / oz) * 0.45 + 0.55 };
            let gap = if okey == 0 && other != 0 { 0.0 } else { gap };
            edge = max(edge, gap);
        }
    };
    if x > 0 { look(i - 1); }
    if x + 1 < w { look(i + 1); }
    if y > 0 && b.rows[y - 1] != 0 { look(i - w); }
    if y + 1 < h && b.rows[y + 1] != 0 { look(i + w); }
    if edge == 0.0 {
        return c;
    }
    // Lines thin out with distance.
    let far = sat(z * 30.0 - 0.10);
    let kind = b.seen[b.tris[id as usize].a as usize].c >> 24 & 15;
    let weight = match kind { mat::GROUND => 0.40, mat::LEAF => 0.42, mat::ROCK => 0.55, mat::GLOW | mat::LAMP | mat::SHADE => 0.12, mat::CRYSTAL => 0.2, mat::PUFF => 0.35, _ => 0.78 };
    let dark = v3(c.x * 0.30 + 0.02, c.y * 0.24 + 0.01, c.z * 0.34 + 0.04);
    mix3(c, dark, edge * weight * (0.25 + 0.75 * far))
}

/// Softens stair-steps, and writes the finished rows.
pub fn finish(b: &mut Buffers, f: &Frame, wide: f32) {
    let (w, h) = (b.w, b.h);
    let fade = f.fade * 255.0;
    for y in 0..h {
        if b.rows[y] != 1 {
            continue;
        }
        let up = if y > 0 { w } else { 0 };
        let down = if y + 1 < h { w } else { 0 };
        let vy = (y as f32 / h as f32 - 0.5) * 2.0;
        let luma = |c: u32| (c & 255) * 2 + (c >> 8 & 255) * 5 + (c >> 16 & 255);
        let mut c = b.color[y * w];
        let mut l = c;
        let (mut lc, mut ll) = (luma(c), luma(c));
        for x in 0..w {
            let i = y * w + x;
            let r = b.color[if x + 1 < w { i + 1 } else { i }];
            let lr = luma(r);
            let (u, d) = (b.color[i - up], b.color[i + down]);
            let (lu, ld) = (luma(u), luma(d));
            let hi = lc.max(ll).max(lr).max(lu).max(ld);
            let lo = lc.min(ll).min(lr).min(lu).min(ld);
            let mut out = c;
            if hi - lo > 150 + hi / 10 {
                // Mostly along the edge, a little across it.
                let across = (ll as i32 - lr as i32).abs() > (lu as i32 - ld as i32).abs();
                let (p, q) = if across { (l, r) } else { (u, d) };
                let ch = |s: u32| ((c >> s & 255) * 4 + (p >> s & 255) * 2 + (q >> s & 255) * 2 + 4) >> 3;
                out = ch(0) | ch(8) << 8 | ch(16) << 16;
            }
            if wide > 0.0 || f.fade_by > 0.0 {
                let vx = (x as f32 / w as f32 - 0.5) * 2.0;
                let k = 1.0 - wide * smooth(0.55, 1.9, vx * vx + vy * vy);
                let q = v3((out & 255) as i32 as f32 * k, (out >> 8 & 255) as i32 as f32 * k, (out >> 16 & 255) as i32 as f32 * k);
                let q = mix3(q, fade, f.fade_by);
                out = (q.x as i32 as u32) | (q.y as i32 as u32) << 8 | (q.z as i32 as u32) << 16;
            }
            b.out[i] = out | 0xff000000;
            (l, ll, c, lc) = (c, lc, r, lr);
        }
    }
}

/// Light, dust and petals, drawn over the shaded picture before it is softened.
pub fn sprites(b: &mut Buffers, f: &Frame, lens: &Lens) {
    for s in &f.sprites[..f.nsprites as usize] {
        if s.kind == spr::BEAM || s.kind == spr::RIBBON {
            beam(b, lens, s);
        } else {
            dot(b, f, lens, s);
        }
    }
}

#[inline(always)]
fn blend(b: &mut Buffers, i: usize, c: V3, a: f32, add: bool) {
    let old = unpack(b.color[i]);
    b.color[i] = pack(if add { old + c * a } else { mix3(old, c, a) });
}

fn dot(b: &mut Buffers, f: &Frame, lens: &Lens, s: &Sprite) {
    let d = s.p - lens.cam;
    let z = d.dot(lens.f);
    if z < 0.25 {
        return;
    }
    let iw = 1.0 / z;
    let (cx, cy) = (lens.cx + d.dot(lens.r) * iw * lens.k, lens.cy - d.dot(lens.u) * iw * lens.k);
    let r = s.size * iw * lens.k;
    if r < 0.4 || cx + r < 0.0 || cy + r < 0.0 || cx - r > lens.w || cy - r > lens.h {
        return;
    }
    let c = unpack(s.c);
    let strength = (s.c >> 24) as i32 as f32 / 255.0 * sat(z * 0.8);
    let add = matches!(s.kind, spr::GLOW | spr::SPARK | spr::RING | spr::NOTE | spr::EYES | spr::HEART | spr::FLAME | spr::STAR | spr::HOOP | spr::SHOCK | spr::RUNE);
    // What lies on the ground is seen at a slant.
    let flat = if s.kind >= spr::SHOCK { clamp(abs(d.y) / max(d.len(), 0.01), 0.08, 1.0) } else { 1.0 };
    let (sn, cs) = (sin(s.spin), cos(s.spin));
    let inv = 1.0 / r;
    let (y0, y1) = (ifloor(max(cy - r * flat, 0.0)), ifloor(min(cy + r * flat + 1.0, lens.h)));
    let (x0, x1) = (ifloor(max(cx - r, 0.0)) as usize, ifloor(min(cx + r + 1.0, lens.w)) as usize);
    // Round things fade where they meet a surface.
    let soft = 1.0 / (s.size * 0.7 + 0.05);
    for y in y0..y1 {
        if b.rows[y as usize] == 0 {
            continue;
        }
        let v = (cy - y as f32 - 0.5) * inv / flat;
        for x in x0..x1 {
            let i = y as usize * b.w + x;
            let front = if b.depth[i] == 0.0 { 1.0 } else { sat((1.0 / b.depth[i] - z) * soft + 0.35) };
            if front <= 0.0 {
                continue;
            }
            let u = (x as f32 + 0.5 - cx) * inv;
            let (a, e) = (u * cs + v * sn, v * cs - u * sn);
            let q = (u * u + v * v).sqrt();
            if q >= 1.0 && s.kind != spr::PETAL {
                continue;
            }
            let k = match s.kind {
                spr::FLAME..=spr::DUST => crate::stage::shape_at(f.time, s.kind, u, v, s.spin),
                spr::GLOW => {
                    let t = 1.0 - q;
                    t * t * (0.55 + 0.45 * t)
                }
                spr::SPARK => {
                    let (a, e) = (abs(a), abs(e));
                    let t = sat(1.0 - (a * e * 60.0 + (a + e) * 1.0));
                    t * t + sat(1.0 - q * 5.0)
                }
                spr::PETAL => {
                    let w = 0.42 * (1.0 - a * a) * (1.0 - 0.3 * a);
                    1.0 - smooth(w * 0.8, w + 0.02, abs(e))
                }
                spr::PUFF => (1.0 - smooth(0.75, 0.98, q + 0.10 * sin(a * 7.0 + s.spin) * sin(e * 6.0))) * 0.9,
                spr::RING => smooth(0.80, 0.88, q) * (1.0 - smooth(0.92, 1.0, q)) + 0.10 * (1.0 - q),
                spr::WISP => (1.0 - q) * (1.0 - q * 0.4) * (0.8 + 0.2 * sin(a * 3.0 + f.time * 2.0 + s.spin)),
                spr::EYES => {
                    let (ex, ey) = ((abs(u) - 0.42) * 3.4, (v - 0.08 * (1.0 - abs(u))) * 5.4);
                    1.0 - smooth(0.7, 1.0, (ex * ex + ey * ey).sqrt())
                }
                spr::NOTE => {
                    let head = 1.0 - smooth(0.8, 1.0, ((u + 0.18) * 3.6).powi2_sum((v + 0.5) * 4.6));
                    let stem = if abs(u - 0.06) < 0.05 && v > -0.5 && v < 0.62 { 1.0 } else { 0.0 };
                    let flag = if u > 0.04 && u < 0.42 && abs(v - 0.62 + (u - 0.04) * 0.9) < 0.11 { 1.0 } else { 0.0 };
                    max(head, max(stem, flag))
                }
                spr::HEART => {
                    let (hx, hy) = (abs(u) * 1.15, v * 1.15 + 0.15 - abs(u) * 0.75);
                    1.0 - smooth(0.68, 0.76, (hx * hx + hy * hy).sqrt())
                }
                _ => 1.0 - smooth(0.90, 1.0, q),
            };
            let k = k * strength * if matches!(s.kind, spr::GLOW | spr::PUFF | spr::WISP | spr::FLAME | spr::SMOKE | spr::SHOCK | spr::RUNE | spr::DUST) { front } else if front > 0.3 { 1.0 } else { 0.0 };
            if k > 0.003 {
                blend(b, i, c, min(k, 1.0), add);
            }
        }
    }
}

/// A shaft of light between two places, wider at one end if asked.
fn beam(b: &mut Buffers, lens: &Lens, s: &Sprite) {
    let put = |p: V3| {
        let d = p - lens.cam;
        (d.dot(lens.r), d.dot(lens.u), d.dot(lens.f))
    };
    let (mut p, mut q) = (put(s.p), put(s.q));
    if p.2 < 0.2 && q.2 < 0.2 {
        return;
    }
    let (mut ra, mut rb) = (s.size, s.size2);
    if p.2 < 0.2 {
        let t = (0.2 - p.2) / (q.2 - p.2);
        p = (mix(p.0, q.0, t), mix(p.1, q.1, t), 0.2);
        ra = mix(ra, rb, t);
    }
    if q.2 < 0.2 {
        let t = (0.2 - q.2) / (p.2 - q.2);
        q = (mix(q.0, p.0, t), mix(q.1, p.1, t), 0.2);
        rb = mix(rb, ra, t);
    }
    let (ip, iq) = (1.0 / p.2, 1.0 / q.2);
    let (ax, ay) = (lens.cx + p.0 * ip * lens.k, lens.cy - p.1 * ip * lens.k);
    let (bx, by) = (lens.cx + q.0 * iq * lens.k, lens.cy - q.1 * iq * lens.k);
    let (wa, wb) = (max(ra * ip * lens.k, 0.8), max(rb * iq * lens.k, 0.8));
    let r = max(wa, wb);
    let c = unpack(s.c);
    let strength = (s.c >> 24) as i32 as f32 / 255.0;
    let (dx, dy) = (bx - ax, by - ay);
    let l2 = dx * dx + dy * dy + 1e-6;
    let (y0, y1) = (ifloor(clamp(min(ay, by) - r, 0.0, lens.h)), ifloor(clamp(max(ay, by) + r + 1.0, 0.0, lens.h)));
    let len = l2.sqrt();
    for y in y0..y1 {
        if b.rows[y as usize] == 0 {
            continue;
        }
        let py = y as f32 + 0.5 - ay;
        // Only the stretch of the row that the beam can cross.
        let (x0, x1) = if abs(dy) > 0.5 {
            let reach = r * len / abs(dy) + 1.0;
            let m = ax + dx * clamp(py / dy, 0.0, 1.0);
            (m - reach, m + reach)
        } else {
            (min(ax, bx) - r, max(ax, bx) + r)
        };
        let (x0, x1) = (ifloor(clamp(x0, 0.0, lens.w)) as usize, ifloor(clamp(x1 + 1.0, 0.0, lens.w)) as usize);
        for x in x0..x1 {
            let i = y as usize * b.w + x;
            let px = x as f32 + 0.5 - ax;
            let t = clamp((px * dx + py * dy) / l2, 0.0, 1.0);
            let (ox, oy) = (px - dx * t, py - dy * t);
            let w = mix(wa, wb, t);
            let d = (ox * ox + oy * oy).sqrt() / w;
            if d >= 1.0 {
                continue;
            }
            let iz = mix(ip, iq, t);
            if b.depth[i] > iz * 1.01 {
                continue;
            }
            let k = (1.0 - d) * (1.0 - d * 0.4);
            blend(b, i, c, k * strength, true);
        }
    }
}
