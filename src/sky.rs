//! Paints the sky's clouds, the sea of clouds below and a noise texture, once, when the world starts.

use crate::math::*;

pub const SKY_W: usize = 3072;
pub const SKY_H: usize = 512;
/// The sine of the elevation at the bottom and at the top of the painting.
pub const SKY_LOW: f32 = -0.05;
pub const SKY_HIGH: f32 = 0.92;
pub const SEA: usize = 1024;
/// Meters that the sea's painting covers before it repeats.
pub const SEA_SIZE: f32 = 620.0;
pub const NOISE: usize = 256;

#[repr(C)]
pub struct Paint {
    /// Light and cover of each point.
    pub sky: [[u8; 2]; SKY_W * SKY_H],
    pub sea: [[u8; 2]; SEA * SEA],
    /// Broad noise, fine noise, brush strokes and leaves.
    pub noise: [u32; NOISE * NOISE],
}
/// Room to paint in, which only the painter needs.
#[repr(C)]
pub struct Easel {
    pub h: [f32; SKY_W * SKY_H],
    pub blobs: [Blob; MAX_BLOBS],
    pub count: usize,
}
const MAX_BLOBS: usize = 60_000;

const EMPTY: f32 = -1e9;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Blob {
    x: f32,
    y: f32,
    z: f32,
    r: f32,
}

struct Canvas<'a> {
    h: &'a mut [f32],
    w: i32,
    height: i32,
    wrap_y: bool,
}
impl Canvas<'_> {
    fn at(&self, x: i32, y: i32) -> Option<usize> {
        let x = x.rem_euclid(self.w);
        let y = if self.wrap_y { y.rem_euclid(self.height) } else { y };
        if y < 0 || y >= self.height {
            return None;
        }
        Some((y * self.w + x) as usize)
    }
    fn blob(&mut self, b: &Blob, seed: f32) {
        let r = b.r;
        let (x0, x1) = (ifloor(b.x - r - 2.0), ifloor(b.x + r + 2.0));
        let (y0, y1) = (ifloor(b.y - r - 2.0), ifloor(b.y + r + 2.0));
        for y in y0..y1 + 1 {
            for x in x0..x1 + 1 {
                let Some(i) = self.at(x, y) else { continue };
                let (dx, dy) = (x as f32 - b.x, y as f32 - b.y);
                let ragged = noise2(x as f32 * 0.16 + seed, y as f32 * 0.16) - 0.5;
                let d = (dx * dx + dy * dy).sqrt() + ragged * min(r * 0.35, 7.0);
                if d < r {
                    let z = b.z + (r * r - d * d).sqrt();
                    if z > self.h[i] {
                        self.h[i] = z;
                    }
                }
            }
        }
    }
}

/// Swells grow on swells: each blob has smaller ones on its upper rim.
fn grow(easel: &mut Easel, rng: &mut Rng, b: Blob, level: i32) {
    if level > 0 {
        let n = 5 + (rng.next() % 4) as i32;
        for _ in 0..n {
            let a = rng.range(-0.15, PI + 0.15);
            let r = b.r * rng.range(0.32, 0.55);
            let out = b.r * rng.range(0.62, 0.9);
            let child = Blob { x: b.x + cos(a) * out, y: b.y + sin(a) * out * 0.9, z: b.z + rng.range(-0.1, 0.5) * b.r, r };
            grow(easel, rng, child, level - 1);
        }
    }
    let i = easel.count;
    if i < MAX_BLOBS {
        easel.blobs[i] = b;
        easel.count = i + 1;
    }
}

/// One heap of cloud on a flat base. `x` and `base` are in points, with `base` counted from the bottom.
fn heap(paint: &mut [[u8; 2]], easel: &mut Easel, rng: &mut Rng, x: f32, base: f32, width: f32, tall: f32, sun: f32, haze: f32) {
    easel.count = 0;
    let n = 7 + (width / 26.0) as i32;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
        let hill = 1.0 - t * t;
        let peak = tall * hill * rng.range(0.55, 1.0);
        let r = max(width * 0.17 * (0.5 + 0.7 * hill), 7.0);
        let mut y = r * 0.3;
        loop {
            let b = Blob {
                x: x + t * width * 0.5 + rng.range(-0.3, 0.3) * r,
                y: base + y,
                z: rng.range(-0.5, 0.5) * r,
                r: r * rng.range(0.7, 1.05) * (1.0 - 0.35 * y / (tall + 1.0)),
            };
            grow(easel, rng, b, if r > 16.0 { 2 } else { 1 });
            y += r * 0.85;
            if y > peak {
                break;
            }
        }
    }
    let Easel { h, blobs, count } = easel;
    let blobs = &blobs[..*count];
    let (mut x0, mut x1, mut y1) = (1e9, -1e9, 0.0);
    for b in blobs {
        x0 = min(x0, b.x - b.r - 4.0);
        x1 = max(x1, b.x + b.r + 4.0);
        y1 = max(y1, b.y + b.r + 4.0);
    }
    let (x0, x1) = (ifloor(x0), ifloor(x1));
    let (y0, y1) = (ifloor(base) - 6, ifloor(min(y1, SKY_H as f32 - 1.0)));
    let mut canvas = Canvas { h: &mut h[..], w: SKY_W as i32, height: SKY_H as i32, wrap_y: false };
    for y in y0 - 1..y1 + 2 {
        for x in x0 - 1..x1 + 2 {
            if let Some(i) = canvas.at(x, y) {
                canvas.h[i] = EMPTY;
            }
        }
    }
    let seed = rng.range(0.0, 90.0);
    for b in blobs {
        canvas.blob(b, seed);
    }
    for y in y0..y1 + 1 {
        for x in x0..x1 + 1 {
            let Some(i) = canvas.at(x, y) else { continue };
            let here = canvas.h[i];
            if here == EMPTY {
                continue;
            }
            let near = |dx: i32, dy: i32| match canvas.at(x + dx, y + dy) {
                Some(k) if canvas.h[k] != EMPTY => canvas.h[k],
                _ => here - 9.0,
            };
            let gx = (near(-2, 0) - near(2, 0)) * 0.25;
            let gy = (near(0, -2) - near(0, 2)) * 0.25;
            let n = v3(gx, gy, 1.0).norm();
            let l = n.dot(v3(sun * 0.62, 0.66, 0.42));
            let up = sat((y as f32 - base) / (tall + 30.0));
            let l = l + 0.32 * up - 0.10;
            // Three flat tones with soft joins, as a background painter lays them.
            let tone = 0.10 + 0.34 * smooth(0.02, 0.22, l) + 0.32 * smooth(0.34, 0.5, l) + 0.24 * smooth(0.68, 0.86, l);
            let covered = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter(|(a, b)| match canvas.at(x + a, y + b) { Some(k) => canvas.h[k] != EMPTY, None => true }).count();
            let foot = smooth(-6.0, 26.0, y as f32 - base + 8.0 * (noise2(x as f32 * 0.03, seed) - 0.5));
            let a = (0.4 + 0.15 * covered as f32) * foot * (1.0 - haze);
            let old = paint[i];
            let (ol, oa) = (old[0] as f32 / 255.0, old[1] as f32 / 255.0);
            let na = a + oa * (1.0 - a);
            let nl = if na > 0.001 { (tone * a + ol * oa * (1.0 - a)) / na } else { 0.0 };
            paint[i] = [(nl * 255.0) as u8, (na * 255.0) as u8];
        }
    }
}

pub fn paint_noise(p: &mut Paint) {
    let n = NOISE as i32;
    // Noise that repeats, from a lattice of `cells` cells.
    let tiled = |x: f32, y: f32, cx: i32, cy: i32, seed: i32| {
        let (gx, gy) = (x / n as f32 * cx as f32, y / n as f32 * cy as f32);
        let (ix, iy) = (ifloor(gx), ifloor(gy));
        let (fx, fy) = (gx - ix as f32, gy - iy as f32);
        let (u, v) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
        let at = |a: i32, b: i32| unit(hash2((ix + a).rem_euclid(cx) + seed * 977, (iy + b).rem_euclid(cy) + seed * 131));
        mix(mix(at(0, 0), at(1, 0), u), mix(at(0, 1), at(1, 1), u), v)
    };
    for y in 0..n {
        for x in 0..n {
            let (fx, fy) = (x as f32, y as f32);
            let broad = 0.55 * tiled(fx, fy, 6, 6, 1) + 0.3 * tiled(fx, fy, 13, 13, 2) + 0.15 * tiled(fx, fy, 29, 29, 3);
            let fine = 0.6 * tiled(fx, fy, 40, 40, 4) + 0.4 * tiled(fx, fy, 85, 85, 5);
            let bend = 10.0 * tiled(fx, fy, 5, 5, 6);
            let stroke = 0.65 * tiled(fx + bend, fy, 56, 9, 7) + 0.35 * tiled(fx + bend, fy, 90, 16, 8);
            // Leaves: the nearest of scattered points, longer than wide.
            let cells = 20;
            let (gx, gy) = (fx / n as f32 * cells as f32, fy / n as f32 * cells as f32);
            let mut best = 9.0;
            for j in -1..2 {
                for i in -1..2 {
                    let (cx, cy) = (ifloor(gx) + i, ifloor(gy) + j);
                    let h = hash2(cx.rem_euclid(cells) + 71, cy.rem_euclid(cells) + 13);
                    let (px, py) = (cx as f32 + unit(h), cy as f32 + unit(h.wrapping_mul(0x9E3779B1)));
                    let a = unit(h.wrapping_mul(0x85EBCA77)) * PI;
                    let (dx, dy) = (gx - px, gy - py);
                    let (s, c) = (sin(a), cos(a));
                    let (u, v) = (dx * c + dy * s, dy * c - dx * s);
                    best = min(best, (u * u * 0.6 + v * v * 2.4).sqrt());
                }
            }
            let q = |t: f32| (sat(t) * 255.0) as i32 as u32;
            p.noise[(y * n + x) as usize] = q((broad - 0.5) * 1.7 + 0.5) | q((fine - 0.5) * 1.5 + 0.5) << 8 | q((stroke - 0.5) * 1.8 + 0.5) << 16 | q(best * 1.3) << 24;
        }
    }
}

/// The heaps around the horizon, far ones first.
fn paint_heaps(p: &mut Paint, easel: &mut Easel) {
    let mut rng = Rng::new(20261224);
    let horizon = -SKY_LOW / (SKY_HIGH - SKY_LOW) * SKY_H as f32;
    // Thin high streaks.
    for y in 0..SKY_H {
        for x in 0..SKY_W {
            let up = (y as f32 - horizon) / SKY_H as f32;
            let u = x as f32 / SKY_W as f32 * 24.0;
            // Blend the seam where the painting meets itself.
            let streak = |u: f32| fbm(u * 1.4 + up * 4.0, up * 26.0 + u * 0.25, 4);
            let edge = smooth(22.0, 24.0, u);
            let s = mix(streak(u), streak(u - 24.0), edge);
            let a = smooth(0.52, 0.80, s) * smooth(0.12, 0.42, up) * 0.62;
            p.sky[y * SKY_W + x] = [225, (a * 255.0) as u8];
        }
    }
    let w = SKY_W as f32;
    let sun_side = |x: f32| if fract(x / w + 0.5 - 0.63) < 0.5 { -1.0 } else { 1.0 };
    for layer in 0..3 {
        let (count, wide, tall, lift, haze) = match layer {
            0 => (22, 190.0, 34.0, -4.0, 0.42),
            1 => (15, 230.0, 74.0, -8.0, 0.14),
            _ => (7, 300.0, 128.0, -14.0, 0.0),
        };
        for i in 0..count {
            let x = (i as f32 + rng.range(0.1, 0.9)) / count as f32 * w;
            let k = rng.range(0.6, 1.35);
            heap(&mut p.sky, easel, &mut rng, x, horizon + lift, wide * k, tall * k, sun_side(x), haze);
        }
    }
    // Three towers that the eye can hold on to.
    for (at, wide, tall) in [(0.52, 420.0, 250.0), (0.10, 350.0, 190.0), (0.80, 380.0, 215.0)] {
        heap(&mut p.sky, easel, &mut rng, at * w, horizon - 16.0, wide, tall, sun_side(at * w), 0.0);
    }
    // Small ones that float higher.
    for i in 0..16 {
        let x = (i as f32 + rng.range(0.1, 0.9)) / 16.0 * w;
        let y = horizon + rng.range(120.0, 300.0);
        let (wide, tall) = (rng.range(60.0, 130.0), rng.range(12.0, 24.0));
        heap(&mut p.sky, easel, &mut rng, x, y, wide, tall, sun_side(x), 0.12);
    }
}

/// Paints the sky of a realm.
pub fn paint_sky(p: &mut Paint, easel: &mut Easel, realm: u32) {
    p.sky.fill([0, 0]);
    match realm {
        // The garden of light hangs in the sky of the isles, and three more worlds see heaps of cloud.
        0 | 6 | 7 | 10 => paint_heaps(p, easel),
        8 => {
            // Cones that smoke, one behind another.
            streaks(p, 0.62);
            ridge(p, 21.0, 116.0, 0.66, 0.26, 0);
            ridge(p, 25.0, 60.0, 0.90, 0.08, 0);
        }
        9 => {
            // Soft hills with trees along their backs.
            paint_heaps(p, easel);
            ridge(p, 17.0, 64.0, 0.80, 0.10, 2);
            thicket(p, 0.9, 40.0, 21);
        }
        1 => {
            // Snowy ranges, one behind another.
            streaks(p, 0.35);
            ridge(p, 3.0, 92.0, 0.62, 0.30, 0);
            ridge(p, 7.0, 62.0, 0.84, 0.12, 0);
            ridge(p, 13.0, 34.0, 1.0, 0.0, 0);
        }
        2 => {
            // Flat mountains and three pyramids.
            streaks(p, 0.30);
            ridge(p, 2.0, 46.0, 0.86, 0.35, 1);
            pyramids(p);
            ridge(p, 6.0, 20.0, 1.0, 0.05, 2);
        }
        3 => {
            // Ragged clouds behind bare trees.
            let mut rng = Rng::new(31);
            streaks(p, 0.55);
            for i in 0..14 {
                let x = (i as f32 + rng.range(0.1, 0.9)) / 14.0 * SKY_W as f32;
                let (y, wide, tall) = (rng.range(50.0, 210.0), rng.range(120.0, 260.0), rng.range(10.0, 26.0));
                heap(&mut p.sky, easel, &mut rng, x, y, wide, tall, 1.0, 0.25);
            }
            thicket(p, 0.55, 74.0, 5);
            thicket(p, 1.0, 46.0, 9);
        }
        4 => {
            ridge(p, 5.0, 70.0, 0.5, 0.2, 0);
            thicket(p, 0.8, 120.0, 15);
        }
        _ => skyline(p),
    }
}

const HORIZON: f32 = -SKY_LOW / (SKY_HIGH - SKY_LOW) * SKY_H as f32;

fn lay(p: &mut Paint, x: usize, y: usize, light: f32, cover: f32) {
    let i = y * SKY_W + x;
    let old = p.sky[i];
    let (ol, oa) = (old[0] as f32 / 255.0, old[1] as f32 / 255.0);
    let a = cover + oa * (1.0 - cover);
    let l = if a > 0.001 { (light * cover + ol * oa * (1.0 - cover)) / a } else { 0.0 };
    p.sky[i] = [(sat(l) * 255.0) as u8, (sat(a) * 255.0) as u8];
}
/// Noise around the whole horizon, without a seam.
fn around(x: f32, freq: f32, seed: f32, octaves: i32) -> f32 {
    let a = x / SKY_W as f32 * TAU;
    fbm(sin(a) * freq + seed, cos(a) * freq - seed * 1.7, octaves)
}
fn streaks(p: &mut Paint, strength: f32) {
    for y in 0..SKY_H {
        let up = (y as f32 - HORIZON) / SKY_H as f32;
        for x in 0..SKY_W {
            let u = x as f32 / SKY_W as f32 * 24.0;
            let s = mix(fbm(u * 1.2 + up * 3.0, up * 22.0, 3), fbm((u - 24.0) * 1.2 + up * 3.0, up * 22.0, 3), smooth(21.0, 24.0, u));
            let a = smooth(0.50, 0.80, s) * smooth(0.06, 0.3, up) * strength;
            p.sky[y * SKY_W + x] = [215, (a * 255.0) as u8];
        }
    }
}
/// A range of mountains: 0 sharp, 1 with flat tops, 2 rolling.
fn ridge(p: &mut Paint, seed: f32, tall: f32, cover: f32, pale: f32, form: u32) {
    let top = |x: f32| {
        let n = around(x, 7.0, seed, 5);
        let h = match form {
            1 => {
                let q = n * 5.0;
                (q.floor() + smooth(0.55, 0.95, q - q.floor())) / 5.0
            }
            2 => around(x, 4.0, seed, 2),
            _ => 1.0 - abs(n - 0.5) * 3.2 + 0.25 * around(x, 30.0, seed, 3),
        };
        HORIZON + tall * max(h - 0.15, 0.0)
    };
    for x in 0..SKY_W {
        let (h, side) = (top(x as f32), top(x as f32 + 5.0) - top(x as f32 - 5.0));
        for y in 0..(h as usize + 1).min(SKY_H) {
            let deep = h - y as f32;
            let crack = around(x as f32 + deep * 1.4, 26.0, seed + 3.0, 3) - 0.5;
            let l = side * 0.14 + crack * 2.6;
            let tone = 0.22 + 0.40 * smooth(-0.10, 0.12, l) + 0.32 * smooth(0.5, 0.7, l + (1.0 - deep / tall) * 0.4);
            lay(p, x, y, mix(tone, 0.7, pale), cover * sat(deep));
        }
    }
}
fn pyramids(p: &mut Paint) {
    for (at, tall) in [(0.03f32, 120.0f32), (0.075, 74.0), (0.56, 96.0)] {
        let mid = at * SKY_W as f32;
        for d in -(tall * 1.5) as i32..(tall * 1.5) as i32 {
            let h = tall - abs(d as f32) / 1.5;
            let x = (mid as i32 + d).rem_euclid(SKY_W as i32) as usize;
            for y in 0..(HORIZON + h) as usize {
                let step = ((HORIZON + h - y as f32) * 0.16).floor();
                let l = if (d as f32) < h * 0.25 { 0.86 } else { 0.24 };
                lay(p, x, y, l + 0.05 * fract(step * 0.37), sat(HORIZON + h - y as f32));
            }
        }
    }
}
/// Bare trunks and branches, or weeds in deep water.
fn thicket(p: &mut Paint, cover: f32, tall: f32, seed: u32) {
    let mut rng = Rng::new(seed);
    for x in 0..SKY_W {
        let h = HORIZON + tall * 0.34 * around(x as f32, 24.0, seed as f32, 4);
        for y in 0..h as usize {
            lay(p, x, y, 0.06, cover * sat(h - y as f32));
        }
    }
    for _ in 0..150 {
        let (mut x, lean) = (rng.range(0.0, SKY_W as f32), rng.range(-0.25, 0.25));
        let (h, wide, bend) = (tall * rng.range(0.5, 1.25), rng.range(1.6, 4.4), rng.range(0.0, 9.0));
        let mut y = HORIZON - 6.0;
        while y < HORIZON + h {
            let k = (y - HORIZON) / h;
            x += lean + 0.5 * sin(y * 0.09 + bend);
            let w = wide * (1.0 - k * 0.85);
            for d in -(w as i32) - 1..w as i32 + 2 {
                let c = sat(w + 0.5 - abs(d as f32));
                lay(p, (x as i32 + d).rem_euclid(SKY_W as i32) as usize, y as usize, 0.05, cover * c);
            }
            if k > 0.35 && (y as i32) % 13 == 0 {
                let dir = if rng.f() < 0.5 { -1.0 } else { 1.0 };
                for s in 0..(24.0 * (1.2 - k)) as i32 {
                    let (bx, by) = (x + dir * s as f32, y + s as f32 * 0.7 + 2.0 * sin(s as f32 * 0.4));
                    if (by as usize) < SKY_H {
                        lay(p, (bx as i32).rem_euclid(SKY_W as i32) as usize, by as usize, 0.05, cover * 0.9);
                    }
                }
            }
            y += 1.0;
        }
    }
}
/// Towers with lit windows, two rows deep.
fn skyline(p: &mut Paint) {
    let mut rng = Rng::new(88);
    for y in 0..SKY_H {
        let up = (y as f32 - HORIZON) / SKY_H as f32;
        for x in 0..SKY_W {
            let n = around(x as f32, 5.0, up * 6.0 + 2.0, 4);
            p.sky[y * SKY_W + x] = [(10.0 + 34.0 * smooth(0.45, 0.7, n)) as u8, (210.0 * smooth(0.36, 0.6, n) * smooth(0.0, 0.12, up)) as u8];
        }
    }
    for layer in 0..2 {
        let mut x = 0;
        while x < SKY_W as i32 {
            let w = rng.range(26.0, 74.0) as i32;
            let h = (HORIZON + rng.range(28.0, 104.0) * if layer == 0 { 1.25 } else { 0.8 }) as i32;
            let (cell, lit) = (if layer == 0 { 5 } else { 7 }, rng.range(0.18, 0.6));
            for a in x..(x + w).min(SKY_W as i32) {
                for y in 0..h {
                    let (cx, cy) = ((a - x) / cell, y / cell);
                    let (ix, iy) = ((a - x) % cell, y % cell);
                    let window = ix > 0 && ix < cell - 1 && iy > 1 && iy < cell - 1 && (a - x) > 2 && a < x + w - 3 && y < h - 5;
                    let on = window && unit(hash2(cx + x * 31, cy + layer * 977)) < lit;
                    lay(p, a as usize, y as usize, if on { if layer == 0 { 0.55 } else { 0.95 } } else { 0.10 - 0.06 * layer as f32 }, 1.0);
                }
            }
            x += w + if rng.f() < 0.3 { rng.range(4.0, 20.0) as i32 } else { 0 };
        }
    }
}

/// The clouds under the islands, as seen from above.
pub fn paint_sea(p: &mut Paint, easel: &mut Easel, realm: u32) {
    if realm == 2 {
        // Dunes, whose crests wander.
        let k = TAU / SEA as f32;
        for y in 0..SEA {
            for x in 0..SEA {
                let (u, v) = (x as f32 * k, y as f32 * k);
                let wave = |u: f32, v: f32| {
                    let q = 9.0 * v + 1.6 * sin(2.0 * u) + 0.8 * sin(5.0 * u + 1.0) + 0.7 * sin(3.0 * v + u);
                    let s = fract(q / TAU);
                    if s < 0.72 { s / 0.72 } else { (1.0 - s) / 0.28 }
                };
                let slope = wave(u, v + 2.0 * k) - wave(u, v - 2.0 * k);
                let fine = 0.06 * sin(70.0 * v + 4.0 * sin(6.0 * u));
                p.sea[y * SEA + x] = [(sat(0.62 + slope * 5.0 + fine) * 255.0) as u8, 255];
            }
        }
        return;
    }
    let n = SEA as i32;
    let mut rng = Rng::new(77);
    for v in easel.h[..SEA * SEA].iter_mut() {
        *v = EMPTY;
    }
    let mut canvas = Canvas { h: &mut easel.h[..SEA * SEA], w: n, height: n, wrap_y: true };
    for i in 0..900 {
        let r = if i < 60 { rng.range(48.0, 90.0) } else if i < 300 { rng.range(20.0, 44.0) } else { rng.range(8.0, 20.0) };
        let (x, y) = (rng.range(0.0, n as f32), rng.range(0.0, n as f32));
        let z = if i < 60 { 0.0 } else { match canvas.at(ifloor(x), ifloor(y)) { Some(k) if canvas.h[k] != EMPTY => canvas.h[k] - r * 0.6, _ => -30.0 } };
        canvas.blob(&Blob { x, y, z, r }, i as f32);
    }
    for y in 0..n {
        for x in 0..n {
            let get = |a: i32, b: i32| {
                let v = canvas.h[canvas.at(x + a, y + b).unwrap()];
                if v == EMPTY { -40.0 } else { v }
            };
            let here = get(0, 0);
            let nrm = v3((get(-2, 0) - get(2, 0)) * 0.25, (get(0, -2) - get(0, 2)) * 0.25, 1.0).norm();
            let l = nrm.dot(v3(-0.55, -0.45, 0.7)) + here * 0.003;
            let tone = 0.12 + 0.4 * smooth(0.05, 0.4, l) + 0.3 * smooth(0.5, 0.72, l) + 0.18 * smooth(0.86, 0.98, l);
            let a = smooth(-40.0, 14.0, here);
            p.sea[(y * n + x) as usize] = [(tone * 255.0) as u8, (a * 255.0) as u8];
        }
    }
}
