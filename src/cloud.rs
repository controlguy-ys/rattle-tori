//! Clouds as solid as they look: heaps that a graphics card carves out of noise once for each world, and the
//! sea of clouds below, whose swells it follows for every picture.

use crate::World;
use crate::gpu::*;
use crate::math::*;
use crate::shade::{SUN, Scene};
use crate::sky::{SKY_HIGH, SKY_LOW};

pub const FINE_W: usize = 4096;
pub const FINE_H: usize = 1024;

/// The sky's clouds all around: light, cover, how thin they are, and how far away.
#[repr(C, align(16))]
pub struct Dream {
    pub sky: [u32; FINE_W * FINE_H],
}

#[inline(always)]
fn hash3(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E3779B1) ^ (y as u32).wrapping_mul(0x85EBCA77) ^ (z as u32).wrapping_mul(0xC2B2AE3D);
    h = (h ^ h >> 15).wrapping_mul(0x2C1B3C6D);
    ((h ^ h >> 13) >> 8) as i32 as f32 * (1.0 / 16777216.0)
}
/// Noise in space, from 0 to 1.
#[inline(always)]
fn noise3(p: V3) -> f32 {
    let (x, y, z) = (p.x.floor(), p.y.floor(), p.z.floor());
    let (ix, iy, iz) = (x as i32, y as i32, z as i32);
    let s = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (a, b, c) = (s(p.x - x), s(p.y - y), s(p.z - z));
    let e = |j: i32, k: i32| mix(hash3(ix, iy + j, iz + k), hash3(ix + 1, iy + j, iz + k), a);
    mix(mix(e(0, 0), e(1, 0), b), mix(e(0, 1), e(1, 1), b), c)
}

/// Slopes instead of heights at the corners, which hides the grid. From -1 to 1, mostly near 0.
#[inline(always)]
fn swirl(p: V3) -> f32 {
    let (x, y, z) = (p.x.floor(), p.y.floor(), p.z.floor());
    let (ix, iy, iz) = (x as i32, y as i32, z as i32);
    let (fx, fy, fz) = (p.x - x, p.y - y, p.z - z);
    let s = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (a, b, c) = (s(fx), s(fy), s(fz));
    let g = |i: i32, j: i32, k: i32| {
        let mut h = ((ix + i) as u32).wrapping_mul(0x9E3779B1) ^ ((iy + j) as u32).wrapping_mul(0x85EBCA77) ^ ((iz + k) as u32).wrapping_mul(0xC2B2AE3D);
        h = (h ^ h >> 15).wrapping_mul(0x2C1B3C6D);
        h ^= h >> 13;
        let q = |v: u32| (v & 1023) as i32 as f32 * (1.0 / 511.5) - 1.0;
        q(h) * (fx - i as f32) + q(h >> 10) * (fy - j as f32) + q(h >> 20) * (fz - k as f32)
    };
    let e = |j: i32, k: i32| mix(g(0, j, k), g(1, j, k), a);
    mix(mix(e(0, 0), e(1, 0), b), mix(e(0, 1), e(1, 1), b), c)
}

/// How deep inside the clouds a place is, in units of a hundred meters, and how far out it swells there: 0 in
/// a crease between two swells, 1 on top of one. Outside, the depth is below 0.
#[inline(never)]
fn heaps(p: V3, fine: f32) -> (f32, f32) {
    // Where heaps stand, and how high they reach there.
    let q = v3(p.x * 0.062 + 3.0, 0.0, p.z * 0.062 - 8.0);
    let n = noise3(q) * 0.60 + noise3(q * 2.7 + v3(5.2, 1.0, 9.1)) * 0.40;
    let far = (p.x * p.x + p.z * p.z).sqrt();
    // Three great towers for the eye to hold on to.
    let tower = |a: f32, d: f32, r: f32, h: f32| {
        let (x, z) = (p.x - gpu_sin(a) * d, p.z - gpu_cos(a) * d);
        h * smooth(r, r * 0.12, (x * x + z * z).sqrt())
    };
    let tall = smooth(0.47, 0.74, n) * 6.2 + max(tower(0.50, 30.0, 9.0, 13.0), max(tower(-2.3, 32.0, 8.5, 12.0), tower(2.6, 27.0, 7.0, 9.0)));
    let tall = tall * smooth(13.0, 19.0, far);
    // Round swells upon swells: creases where noise crosses its middle.
    // Every size is turned another way.
    let q1 = v3(p.x * 0.80 + p.z * 0.60, p.y, p.z * 0.80 - p.x * 0.60);
    let q2 = v3(p.x * 0.36 - p.y * 0.80 + p.z * 0.48, p.x * 0.48 + p.y * 0.60 + p.z * 0.64, p.z * 0.60 - p.x * 0.80);
    let q3 = v3(q2.x * 0.80 + q2.y * 0.60, q2.y * 0.80 - q2.x * 0.60, q2.z);
    let puff = |q: V3, s: f32| {
        let t = sat(abs(swirl(q * s + v3(3.7 * s, 9.1, s))) * 2.6);
        t * (2.0 - t)
    };
    let (a, b) = (puff(q1, 0.20), puff(q2, 0.46));
    let (c, d) = (puff(q3, 1.05), puff(q1, 2.3));
    let e = if fine > 0.5 { puff(q2, 5.0) } else { 0.5 };
    let rough = a * 2.6 + b * 1.45 + c * 0.66 + d * 0.30 + e * 0.13;
    let deep = min(tall * 0.92 - (p.y + 1.5) - 2.4 + rough * smooth(0.02, 1.6, tall), (p.y + 1.6) * 2.0) * 0.50;
    (deep, a * 0.16 + b * 0.24 + c * 0.26 + d * 0.20 + e * 0.14)
}

/// Works out one point of the painting.
pub fn carve(w: &World, x: u32, y: u32) -> u32 {
    let a = (x as i32 as f32 + 0.5) / FINE_W as f32 * TAU;
    let v = SKY_LOW + (y as i32 as f32 + 0.5) / FINE_H as f32 * (SKY_HIGH - SKY_LOW);
    let flat = max(1.0 - v * v, 0.0).sqrt();
    let d = v3(gpu_sin(a) * flat, v, gpu_cos(a) * flat);
    // Lit from above and from the side of the sun, as a painter would have it.
    let side = v3(d.z, 0.0, -d.x);
    let from = (UP * 0.62 + side * if side.dot(SUN) > 0.0 { 0.62 } else { -0.62 } + SUN * 0.25 - d * 0.28).norm();
    let mut t = 13.0 + hash3(x as i32, y as i32, 7) * 0.15;
    let (mut light, mut cover, mut thin, mut deep) = (0.0, 0.0, 0.0, 0.0);
    let mut steps = 0;
    while steps < 130 * w.live.two.max(2) && t < 58.0 && cover < 0.985 {
        steps += 1;
        let p = d * t;
        if p.y > 17.0 && d.y > 0.0 {
            break;
        }
        let soft = 0.030 + t * 0.0016;
        let (f, bump) = heaps(p, 1.0);
        if f > -soft {
            let dense = smooth(-soft, soft * 1.6, f);
            let e = 0.16;
            let n = v3(f - heaps(p + v3(e, 0.0, 0.0), 1.0).0, f - heaps(p + UP * e, 1.0).0, f - heaps(p + v3(0.0, 0.0, e), 1.0).0).norm();
            // Whether a larger swell stands between here and the light.
            let block = max(heaps(p + from * 0.9, 0.0).0, 0.0) + max(heaps(p + from * 2.2, 0.0).0, 0.0) * 0.7;
            let l = (n.dot(from) * 0.48 + 0.36) * mix(0.40, 1.20, smooth(0.20, 0.80, bump)) * exp_neg(block * 1.7) + 0.012 * p.y;
            let tone = 0.06 + 0.30 * smooth(0.06, 0.24, l) + 0.32 * smooth(0.30, 0.46, l) + 0.32 * smooth(0.52, 0.72, l);
            let k = dense * (1.0 - cover);
            light += tone * k;
            thin += (1.0 - dense) * k;
            deep += t * k;
            cover += k;
            t += max(f * 0.6, soft * 0.8);
        } else {
            t += clamp(-f * 0.45, soft, 0.55);
        }
    }
    let inv = 1.0 / max(cover, 1e-4);
    // Thin high streaks behind them.
    let streak = {
        let h = 60.0 / max(d.y, 0.02);
        let q = v3(d.x * h * 0.02, d.z * h * 0.09, 4.0);
        let n = noise3(q) * 0.5 + noise3(q * 2.1 + ONE * 3.0) * 0.28 + noise3(q * 4.6) * 0.15 + noise3(q * 9.7) * 0.07;
        smooth(0.50, 0.80, n) * smooth(0.10, 0.40, d.y) * 0.60
    };
    let all = cover + streak * (1.0 - cover);
    let l = (light * inv * cover + 0.90 * streak * (1.0 - cover)) / max(all, 1e-4);
    let q = |v: f32| (sat(v) * 255.0 + 0.5) as i32 as u32;
    q(l) | q(all) << 8 | q(thin * inv) << 16 | q(deep * inv * (1.0 / 58.0)) << 24
}

impl Scene<'_> {
    /// How high the sea of clouds swells at a place.
    #[inline(always)]
    fn swell(&self, x: f32, z: f32) -> f32 {
        let t = self.f.time;
        let (x, z) = (x + t * 1.6, z + t * 0.5);
        let a = self.noise(x * 0.34, z * 0.34);
        let b = self.noise(z * 0.93 + 40.0, x * 0.93 - 11.0);
        let c = self.noise(x * 2.3 + z * 0.6, z * 2.3 - x * 0.6);
        let r = |v: f32| abs(v * 2.0 - 1.0);
        a[0] * 0.75 + r(b[0]) * 0.42 + r(c[0]) * 0.17 + (c[1] - 0.5) * 0.06
    }
    /// The sea of clouds, seen from above, with its swells in front of one another.
    #[inline(always)]
    pub fn cloud_sea(&self, d: V3, far: V3) -> V3 {
        let m = &self.f.mood;
        let cam = self.f.cam;
        let high = 40.0;
        let floor = self.f.sea_y - 26.0;
        let down = max(-d.y, 0.0006);
        let mut t = max((cam.y - floor - high) / down, 0.0);
        let end = max((cam.y - floor) / down, 1.0);
        let end = min(end, 4200.0);
        let step = (end - t) / 20.0;
        let mut k = 0;
        let mut last = 1.0;
        while k < 20 {
            t += step;
            let (x, z) = (cam.x + d.x * t, cam.z + d.z * t);
            let gap = cam.y + d.y * t - floor - self.swell(x, z) * high;
            if gap < 0.0 {
                t -= step * (-gap / (last - gap));
                break;
            }
            last = gap;
            k += 1;
        }
        let t = min(t, end);
        let (x, z) = (cam.x + d.x * t, cam.z + d.z * t);
        let e = 1.6 + t * 0.012;
        let h = self.swell(x, z);
        let n = v3((h - self.swell(x + e, z)) * high, e, (h - self.swell(x, z + e)) * high).norm();
        let haze = 1.0 - exp_neg(t * 0.0013);
        let l = sat(n.dot(SUN) * 1.15 + 0.04) * 0.66 + smooth(0.40, 1.0, h) * 0.52 - 0.10;
        let tone = 0.10 + 0.30 * smooth(0.05, 0.30, l) + 0.32 * smooth(0.34, 0.58, l) + 0.28 * smooth(0.64, 0.92, l);
        let tone = mix(tone, 0.62, haze);
        let lit = mix3(m.sea * m.sun, m.cloud_lit, 0.5);
        let q = mix3(m.cloud_shade, lit, tone);
        // Light comes through the crests towards the sun.
        let toward = sat(d.dot(SUN) * 0.5 + 0.5);
        let q = q + m.glow * (0.16 * smooth(0.6, 1.0, h) * toward * m.sun_disc * (1.0 - haze));
        mix3(q, far, haze * 0.88)
    }
}
