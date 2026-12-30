//! Light, by following rays. Everything here runs on a graphics card, once for each point of a picture,
//! after a translator has turned it into WGSL. `main` names the entries `api_k_`.
//!
//! Colors of surfaces are squared before light falls on them, and the root is taken at the end, so that
//! lights add up as they do in the world.

use crate::World;
use crate::bvh::*;
use crate::frame::*;
use crate::gpu::*;
use crate::math::*;
use crate::mesh::mat;
use crate::models::id;
use crate::realm3::MIRRORED;
use crate::shade::{SUN, Scene, baked};
use crate::stage::*;

/// The most points that a picture can have.
pub const MOST: usize = 2048 * 1024;
const AIR: usize = MOST / 16 + 4096;

/// What the kernels write.
#[repr(C, align(16))]
pub struct Pix {
    /// Surfaces: color and mirror strength, normal, and light of their own with roughness.
    pub skin: [[u32; 4]; MOST],
    /// Light that surfaces scatter, with the share of the sun that reaches them; then light they mirror,
    /// with how far away it comes from. Two more of each to filter in.
    pub lit: [[u32; 2]; MOST],
    pub soft: [[u32; 2]; MOST],
    pub shine: [[u32; 2]; MOST],
    /// The same gathered over the pictures so far, this one's and the last one's by turns.
    pub lit_past: [[[u32; 2]; MOST]; 2],
    pub shine_past: [[[u32; 2]; MOST]; 2],
    /// Distance and normal of each point then, and for how many pictures it has been seen.
    pub seen: [[[u32; 2]; MOST]; 2],
    pub age: [[u32; MOST]; 2],
    pub color: [[u32; 2]; MOST],
    pub whole: [[[u32; 2]; MOST]; 2],
    /// Light in the air, for every fourth point each way.
    pub air: [[u32; 2]; AIR],
    pub air_past: [[[u32; 2]; AIR]; 2],
    /// Halos of what is bright, at half size and below.
    pub halo: [[u32; 2]; MOST],
    pub show: [u32; MOST],
}

// ---------------------------------------------------------------- small things
#[inline(always)]
fn put(c: V3, a: f32) -> [u32; 2] {
    [gpu_half(c.x, c.y), gpu_half(c.z, a)]
}
#[inline(always)]
fn get(q: [u32; 2]) -> (V3, f32) {
    (v3(gpu_half_a(q[0]), gpu_half_b(q[0]), gpu_half_a(q[1])), gpu_half_b(q[1]))
}
#[inline(always)]
fn square(c: V3) -> V3 {
    c * c
}
#[inline(always)]
fn luma(c: V3) -> f32 {
    c.x * 0.30 + c.y * 0.59 + c.z * 0.11
}
/// A direction in one number.
#[inline(always)]
fn fold(n: V3) -> u32 {
    let k = 1.0 / (abs(n.x) + abs(n.y) + abs(n.z) + 1e-9);
    let (mut x, mut y) = (n.x * k, n.z * k);
    if n.y < 0.0 {
        (x, y) = ((1.0 - abs(y)) * if x < 0.0 { -1.0 } else { 1.0 }, (1.0 - abs(x)) * if y < 0.0 { -1.0 } else { 1.0 });
    }
    ((x * 0.5 + 0.5) * 65535.0 + 0.5) as i32 as u32 | (((y * 0.5 + 0.5) * 65535.0 + 0.5) as i32 as u32) << 16
}
#[inline(always)]
fn unfold(q: u32) -> V3 {
    let k = 2.0 / 65535.0;
    let (x, z) = ((q & 65535) as i32 as f32 * k - 1.0, (q >> 16) as i32 as f32 * k - 1.0);
    let y = 1.0 - abs(x) - abs(z);
    let t = max(-y, 0.0);
    v3(x + if x < 0.0 { t } else { -t }, y, z + if z < 0.0 { t } else { -t }).norm()
}
/// Numbers from 0 to 1 that differ from point to point, and fill the range evenly from picture to picture.
#[inline(always)]
fn dice(x: u32, y: u32, count: u32, salt: u32) -> (f32, f32) {
    let mut h = x.wrapping_mul(0x9E3779B1) ^ y.wrapping_mul(0x85EBCA77) ^ salt.wrapping_mul(0xC2B2AE35);
    h = (h ^ h >> 15).wrapping_mul(0x2C1B3C6D);
    h = (h ^ h >> 12).wrapping_mul(0x297A2D39);
    h ^= h >> 15;
    let a = h.wrapping_add((count & 1023).wrapping_mul(3242174889));
    let b = h.wrapping_mul(0x9E3779B1).wrapping_add((count & 1023).wrapping_mul(2447445414));
    let k = 1.0 / 65536.0;
    ((a >> 16) as i32 as f32 * k, (b >> 16) as i32 as f32 * k)
}
/// Two directions across a third.
#[inline(always)]
fn across(n: V3) -> (V3, V3) {
    let s = if n.y < 0.0 { -1.0 } else { 1.0 };
    let a = -1.0 / (s + n.y);
    let b = n.x * n.z * a;
    (v3(1.0 + s * n.x * n.x * a, -s * n.x, s * b), v3(b, -n.z, s + n.z * n.z * a))
}
#[inline(always)]
fn around(n: V3, wide: f32, d: (f32, f32)) -> V3 {
    let (a, b) = across(n);
    let (r, t) = (d.0.sqrt() * wide, d.1 * TAU);
    (n + a * (r * gpu_cos(t)) + b * (r * gpu_sin(t))).norm()
}
/// Mostly along the normal, as light leaves a dull surface.
#[inline(always)]
fn scatter(n: V3, d: (f32, f32)) -> V3 {
    let (a, b) = across(n);
    let (r, t) = (d.0.sqrt(), d.1 * TAU);
    a * (r * gpu_cos(t)) + b * (r * gpu_sin(t)) + n * max(1.0 - d.0, 0.0).sqrt()
}
#[inline(always)]
fn mirror(d: V3, n: V3) -> V3 {
    d - n * (2.0 * d.dot(n))
}
/// How strongly a surface mirrors at a slant.
#[inline(always)]
fn fresnel(gloss: f32, facing: f32) -> f32 {
    let k = 1.0 - sat(facing);
    let q = k * k;
    gloss + (1.0 - gloss) * q * q * k
}

pub fn scene(w: &World) -> Scene<'_> {
    let n = w.frame.nlamps as usize;
    Scene { f: &w.frame, land: &w.land, paint: &w.paint, shadow: &w.shadow, statics: &w.level.props, axis_r: ZERO, axis_u: ZERO, themes: &w.live.themes, discs: &[], lamps: &w.frame.lamps[..n], dream: if w.live.carved != 0 { Some(&w.dream) } else { None } }
}

// ---------------------------------------------------------------- rays
/// Holes between leaves, so that crowns let spots of sun through.
#[inline(always)]
fn leafy(w: &World, p: V3) -> bool {
    let k = |x: f32| ((x * 9.0).floor() as i32 & 255) as usize;
    let s = &w.paint.noise;
    let a = s[k(p.x + p.y * 0.37) + (k(p.z - p.y * 0.51) << 8)] >> 8 & 255;
    a > 104
}
/// The nearest thing along a ray.
#[inline(never)]
fn find(w: &World, o: V3, d: V3, far: f32, ghosts: bool) -> Hit {
    // What only mirrors show is there for them alone.
    walk(&w.woods, &w.live.moving, o, d, far, false, 0, |t, p, _, _| if t.kind == mat::SHADE { ghosts } else { t.kind != mat::LEAF || leafy(w, p) })
}
/// How much light gets along a ray, and the color it takes on where it passes through glass: most of it near
/// the middle of a ball, which gathers light, and little at the rim. The robot numbered `but` lets all through.
#[inline(never)]
fn clear(w: &World, o: V3, d: V3, far: f32, but: u32) -> (f32, u32) {
    let (mut dim, mut tint) = (1.0, 0xffffff);
    let h = walk(&w.woods, &w.live.moving, o, d, far, true, but, |t, p, det, id| {
        if t.kind == mat::LEAF {
            return leafy(w, p);
        }
        // The glass of a lamp does not stop its light.
        if t.kind == mat::LAMP || t.kind == mat::SHADE {
            return false;
        }
        let it = thing(w, id);
        if silver(it.mesh) {
            return true;
        }
        if it.key & MIRRORED != 0 {
            return false;
        }
        let n = t.e.cross(t.f);
        let m = &it.m;
        let long = (n.dot(n) * d.dot(d) / m.x.dot(m.x)).sqrt();
        let c = min(abs(det) / max(long, 1e-9), 1.0);
        dim *= 0.22 + 1.02 * c * c * c;
        tint = w.meshes.verts[w.meshes.index[t.at as usize] as usize].c & 0xffffff;
        false
    });
    if h.id == MISS { (dim, tint) } else { (0.0, 0xffffff) }
}

/// Whether rays are so dear that whatever can be looked up is looked up, as on a phone.
#[inline(always)]
fn pocket(w: &World) -> bool {
    w.live.thrift > 1
}
/// The share of the sun that something keeps which moves.
#[inline(never)]
fn passed(w: &World, o: V3, far: f32) -> f32 {
    let h = walk_some(&w.woods, &w.live.moving, o, SUN, far, true, 0, false, |t, _, _, _| t.kind != mat::LAMP && t.kind != mat::SHADE && t.kind != mat::CRYSTAL);
    if h.id == MISS { 1.0 } else { 0.0 }
}

/// A surface that a ray met.
#[derive(Clone, Copy)]
struct Spot {
    p: V3,
    n: V3,
    c: V3,
    u: f32,
    v: f32,
    kind: u32,
    id: u32,
}
#[inline(always)]
fn touch(w: &World, o: V3, d: V3, h: &Hit) -> Spot {
    let p = o + d * h.t;
    let (a, k) = (h.at as usize, 1.0 - h.u - h.v);
    let (n, c, u, v);
    if h.id & ISLE != 0 {
        let q = |i: usize| &w.land.verts[w.land.index[a + i] as usize];
        let (q0, q1, q2) = (q(0), q(1), q(2));
        n = q0.n * k + q1.n * h.u + q2.n * h.v;
        c = unpack(q0.c);
        (u, v) = (q0.dry * k + q1.dry * h.u + q2.dry * h.v, 0.0);
    } else {
        let q = |i: usize| &w.meshes.verts[w.meshes.index[a + i] as usize];
        let (q0, q1, q2) = (q(0), q(1), q(2));
        let m = &thing(w, h.id).m;
        let inv = v3(1.0 / m.x.dot(m.x), 1.0 / m.y.dot(m.y), 1.0 / m.z.dot(m.z));
        n = m.dir((q0.n * k + q1.n * h.u + q2.n * h.v) * inv);
        c = unpack(q0.c) * k + unpack(q1.c) * h.u + unpack(q2.c) * h.v;
        (u, v) = (q0.u * k + q1.u * h.u + q2.u * h.v, q0.v * k + q1.v * h.u + q2.v * h.v);
    }
    let n = n.norm();
    Spot { p, n: if n.dot(d) > 0.0 { -n } else { n }, c, u, v, kind: h.kind, id: h.id }
}

// ---------------------------------------------------------------- what surfaces are made of
#[derive(Clone, Copy)]
struct Skin {
    /// As painted, not squared.
    base: V3,
    n: V3,
    /// Light of its own, squared.
    emit: V3,
    /// How much it mirrors when faced, and how rough it is. From 0.5 up it is a metal.
    gloss: f32,
    rough: f32,
}
/// Meshes whose glass is silvered, so that it mirrors.
#[inline(always)]
fn silver(mesh: u32) -> bool {
    let m = mesh as usize;
    m == id::MIRROR || m == id::ORB_MIRROR || m == id::TALL_MIRROR
}
/// Meshes whose shells are of polished metal.
#[inline(always)]
fn brass(mesh: u32) -> bool {
    let m = mesh as usize;
    m == id::MIRROR || m == id::BEACON || m == id::GREATLAMP || m == id::LAMPROOM || m == id::ENGINE || m == id::DISH || m == id::MAST || m == id::SAILS || m == id::POD || m == id::GEAR || m == id::MUSICBOX
}

#[inline(never)]
fn skin(w: &World, s: &Spot, d: V3, far: f32) -> Skin {
    let sc = scene(w);
    let f = &w.frame;
    let m = &f.mood;
    let (p, n) = (s.p, s.n);
    let fine = sat(1.35 - far * 0.016);
    let mut k = Skin { base: s.c, n, emit: ZERO, gloss: 0.0, rough: 0.6 };
    if s.kind == mat::GROUND {
        let it = &w.land.isles[(s.id & 0xffff) as usize];
        k.base = sc.ground_color(it, p, n, fine, s.u);
        let q = sc.noise(p.x * 21.0, p.z * 21.0);
        let r = sc.noise(p.x * 5.0 + 31.0, p.z * 5.0);
        let mut b = v3(q[1] - r[1], 0.0, q[0] - r[0]) * (0.30 * fine);
        if it.theme == 9 {
            // Rain on a street: films of water, and puddles that hold the sky.
            let wide = sc.noise(p.x * 2.1, p.z * 2.1);
            let puddle = smooth(0.46, 0.56, wide[0] + (wide[2] - 0.5) * 0.2) * smooth(0.9, 0.97, n.y);
            let drop = sc.noise(p.x * 26.0 + f.time * 12.0, p.z * 26.0 - f.time * 9.0);
            b = b * (1.0 - puddle) * 0.6 + v3(drop[1] - 0.5, 0.0, drop[0] - 0.5) * (0.055 * fine);
            k.base = k.base * mix(0.80, 0.42, puddle);
            (k.gloss, k.rough) = (mix(0.045, 0.14, puddle), mix(0.26, 0.02, puddle));
        } else if it.theme == 5 {
            // Snow glitters.
            let g = sc.noise(p.x * 61.0, p.z * 61.0);
            k.emit = ONE * (smooth(0.93, 0.99, g[1] * (0.86 + 0.14 * gpu_sin(f.time * 2.0 + d.x * 90.0 + g[0] * 40.0))) * 0.9 * fine);
            b = b * 0.5;
        } else if it.theme == 13 {
            // Every patch of the quilt is stuffed.
            let (u, v) = (p.x * 0.36 + p.z * 0.08, p.z * 0.36 - p.x * 0.08);
            let (a, c) = (u - u.floor() - 0.5, v - v.floor() - 0.5);
            let puff = |t: f32| t * t * t * 9.0;
            b = b * 0.25 + v3(puff(a) * 0.36 - puff(c) * 0.08, 0.0, puff(c) * 0.36 + puff(a) * 0.08);
        } else if it.theme == 11 {
            // Cracks through which the mountain glows, breathing slowly.
            let a = sc.noise(p.x * 8.0 + q[0] * 2.0, p.z * 8.0 + q[2] * 2.0);
            let c = sc.noise(p.x * 0.9 + 40.0, p.z * 0.9);
            let line = smooth(0.045, 0.006, abs(a[0] - 0.5)) * smooth(0.52, 0.66, c[2]) * smooth(0.75, 0.9, n.y);
            let breath = 0.65 + 0.35 * gpu_sin(f.time * 1.2 + c[0] * 9.0);
            k.emit = v3(1.6, 0.36, 0.05) * (line * breath * (0.6 + 1.4 * sat(m.lamp - 1.0)));
            k.base = k.base * (1.0 - 0.6 * line);
        } else if it.theme == 6 && n.y > 0.8 {
            // Ripples that the wind left in the sand.
            let a = p.x * 5.2 + p.z * 2.3 + r[0] * 9.0;
            b = b * 0.4 + v3(gpu_cos(a), 0.0, gpu_cos(a) * 0.4) * (0.16 * fine);
        }
        if p.y < it.water + 0.35 {
            (k.gloss, k.rough) = (0.05, 0.2);
        }
        k.n = (n + b).norm();
        return k;
    }
    if s.kind == mat::BLADE {
        return k;
    }
    if s.kind == mat::ROCK && s.id & ISLE != 0 {
        let q = sc.noise((p.x + p.z) * 7.0, p.y * 15.0 + (p.x - p.z) * 2.5);
        k.base = k.base * (1.0 + (q[0] - 0.5) * 0.30);
        k.n = (n + v3(q[1] - 0.5, q[0] - 0.5, q[2] - 0.5) * 0.35).norm();
        return k;
    }
    let it = thing(w, s.id);
    let tint = (it.tint >> 24) as i32 as f32 * (1.0 / 255.0);
    if tint > 0.0 && s.kind != mat::FACE && s.kind != mat::LEAF {
        k.base = mix3(k.base, unpack(it.tint), tint);
    }
    let base = k.base;
    let facing = sat(-n.dot(d));
    match s.kind {
        mat::LEAF => {
            let q = sc.noise((p.x + p.y * 0.6) * 19.0, (p.z - p.y * 0.8) * 19.0);
            k.base = base * (0.86 + 0.28 * q[3]);
        }
        mat::ROCK => {
            let q = sc.noise((p.x + p.z) * 7.0, p.y * 15.0 + (p.x - p.z) * 2.5);
            let e = sc.noise((p.x - p.z) * 23.0, p.y * 23.0 + p.x * 9.0);
            k.base = base * (1.0 + (q[0] - 0.5) * 0.30 + (q[2] - 0.5) * 0.18 * fine);
            k.n = (n + v3(q[1] - 0.5, e[0] - 0.5, q[3] - 0.5) * (0.28 * fine)).norm();
            if n.y > 0.35 {
                k.base = mix3(k.base, f.moss, smooth(0.62, 0.74, n.y + (q[0] - 0.5) * 0.7) * 0.75);
            }
        }
        mat::SHELL => {
            if it.mesh == id::ORB_GOLD as u32 || it.mesh == id::TALL_MIRROR as u32 {
                (k.gloss, k.rough) = (0.80, 0.03);
            } else if brass(it.mesh) {
                (k.gloss, k.rough) = (0.62, 0.10);
            } else {
                (k.gloss, k.rough) = (0.10, 0.05);
            }
            k.emit = square(base) * (it.glow * 0.8);
        }
        mat::FACE => {
            k.emit = square(sc.face(it, s.u, s.v, n, d * -1.0)) * 1.25;
            k.base = v3(0.02, 0.03, 0.06);
            (k.gloss, k.rough) = (0.07, 0.0);
        }
        mat::GLOW => {
            let c = mix3(base * (0.55 + it.glow), v3(1.0, 1.0, 0.96), sat(it.glow * 0.5) * smooth(0.35, 0.95, facing));
            k.emit = square(c) * (1.0 + 1.6 * m.lamp);
            k.base = ZERO;
        }
        mat::LAMP => {
            let on = sat(it.glow);
            let hot = mix3(base, mix3(base, v3(1.0, 0.97, 0.88), 0.55), smooth(0.20, 0.95, facing));
            k.emit = square(hot) * (on * (1.9 + 2.2 * sat(m.lamp)));
            k.base = mix3(v3(0.55, 0.66, 0.72), base, 0.5) * mix(0.7, 0.2, on);
            (k.gloss, k.rough) = (0.08, 0.01);
        }
        mat::CRYSTAL => {
            let q = sc.noise((p.x + p.y) * 9.0, (p.z + p.y) * 9.0);
            let pulse = 0.85 + 0.15 * gpu_sin(f.time * 1.6 + p.x + p.z);
            // Veins of light inside, stronger where one looks along a face.
            let edge = smooth(0.2, 0.95, 1.0 - facing);
            k.emit = square(base) * ((0.16 + it.glow * 0.40) * pulse * (0.30 + 1.3 * q[0] * edge + 0.5 * edge) * (0.30 + 0.70 * sat(m.lamp)));
            (k.gloss, k.rough) = (0.09, 0.0);
            if silver(it.mesh) {
                (k.gloss, k.base, k.emit) = (0.95, v3(0.95, 0.97, 0.99), ZERO);
            }
        }
        mat::WATER => {
            if it.mesh == id::PLAZA as u32 {
                // Marble in rings of light and dark, polished until it mirrors.
                let (x, z) = (p.x - it.m.t.x, p.z - it.m.t.z);
                let r = (x * x + z * z).sqrt() * (1.0 / 1.79);
                let ring = r.floor();
                let parts = max(ring * 6.0, 1.0);
                let a = (gpu_atan2(x, z) * (1.0 / TAU) + 0.5 + ring * 0.013) * parts;
                let q = sc.noise(p.x * 6.0 + ring * 31.0, p.z * 6.0 + a.floor() * 7.0);
                let e = sc.noise(p.x * 15.0 + q[0] * 26.0, p.z * 15.0 + q[2] * 26.0);
                let dark = (ring as i32 + a.floor() as i32) & 1 == 0;
                let vein = smooth(0.06, 0.0, abs(e[0] - 0.5)) * smooth(0.35, 0.7, q[0]);
                let stone = if dark { mix3(v3(0.16, 0.17, 0.24), v3(0.24, 0.25, 0.34), q[0]) + ONE * (vein * 0.26) } else { mix3(v3(0.93, 0.90, 0.85), v3(0.82, 0.80, 0.80), q[0]) - ONE * (vein * 0.22) };
                // Thin lines of brass between the stones, as wide everywhere.
                let edge = min((0.5 - abs(fract(r) - 0.5)) * 1.79, (0.5 - abs(fract(a) - 0.5)) * TAU * r * 1.79 / parts);
                let joint = smooth(0.030, 0.018, edge);
                k.base = mix3(stone, v3(0.72, 0.56, 0.30), joint * 0.8);
                (k.gloss, k.rough) = (0.13, 0.010);
            } else if it.mesh == id::ICE_SHEET as u32 {
                // Ice: clear as glass, with cracks and drifts of snow.
                let q = sc.noise(p.x * 3.0, p.z * 3.0);
                let e = sc.noise(p.x * 13.0 + q[0] * 9.0, p.z * 13.0 + q[2] * 9.0);
                let crack = smooth(0.035, 0.0, abs(q[2] - 0.5)) * smooth(0.45, 0.6, e[0]);
                let drift = smooth(0.62, 0.76, q[0] + (e[2] - 0.5) * 0.25);
                k.base = mix3(mix3(v3(0.36, 0.60, 0.74), v3(0.55, 0.78, 0.88), e[0]), v3(0.93, 0.97, 1.0), max(drift, crack * 0.8));
                k.n = (n + v3(e[1] - 0.5, 0.0, e[0] - 0.5) * 0.02).norm();
                (k.gloss, k.rough) = (mix(0.16, 0.02, drift), mix(0.015, 0.5, drift));
            }
        }
        mat::WOOD => {
            let q = sc.noise((p.x + p.z) * 5.0, p.y * 26.0);
            k.base = base * (0.93 + 0.22 * (q[2] - 0.5) * fine + 0.10 * q[0]);
            k.n = (n + v3(q[2] - 0.5, 0.0, q[2] - 0.5) * (0.16 * fine)).norm();
        }
        mat::SHADE => {
            let q = sc.noise((p.x + p.y) * 14.0 + f.time * 9.0, (p.z - p.y) * 14.0);
            let edge = smooth(0.55, 0.8, 1.0 - facing + (q[0] - 0.5) * 0.4);
            k.emit = square(mix3(v3(0.035, 0.02, 0.07), f.edge, edge * 0.8)) + square(base) * it.glow;
            k.base = ZERO;
        }
        mat::WALL => return house_front(w, s, k, d, it.key),
        mat::PUFF => {
            k.base = mix3(base, ONE, 0.25);
            k.emit = square(base) * (0.05 + it.glow * 0.8);
        }
        _ => {
            k.emit = square(base) * it.glow;
        }
    }
    k
}

/// Rows of windows, with rooms behind the glass.
#[inline(always)]
fn house_front(w: &World, s: &Spot, mut k: Skin, d: V3, key: u32) -> Skin {
    let (p, n) = (s.p, s.n);
    let side = abs(n.x) > abs(n.z);
    let along = if side { p.z } else { p.x };
    let (a, b) = (along * 0.55, p.y * 0.40);
    let (ia, ib) = (a.floor(), b.floor());
    let (u, v) = (a - ia - 0.5, b - ib - 0.5);
    let pane = smooth(0.34, 0.31, abs(u)) * smooth(0.32, 0.29, abs(v)) * smooth(0.6, 0.5, abs(n.y));
    k.base = k.base * (1.0 - 0.10 * smooth(0.44, 0.47, abs(v)));
    (k.gloss, k.rough) = (0.03, 0.30);
    if pane < 0.5 {
        return k;
    }
    // Rounded, so that a window is as lit in a mirror as it is on its wall.
    let which = |v: f32| (v * 2.0 + 8.5) as i32 - 8;
    let h = hash2(ia as i32 + (key >> 4) as i32 * 13 + which(n.x) * 7, ib as i32 * 31 + which(n.z));
    let tone = unit(h.wrapping_mul(0x9E3779B1));
    let shine = if tone < 0.62 { v3(1.0, 0.78, 0.42) } else if tone < 0.84 { v3(0.55, 0.85, 1.0) } else { v3(1.0, 0.55, 0.75) };
    // The room is a box behind the pane: where does the view meet it?
    let (dx, dy, dz) = (if side { d.z } else { d.x } * 0.55, d.y * 0.40, max(abs(if side { d.x } else { d.z }), 0.05) * 0.40);
    let tx = (if dx > 0.0 { 0.42 } else { -0.42 } - u) / if abs(dx) < 1e-4 { 1e-4 } else { dx };
    let ty = (if dy > 0.0 { 0.42 } else { -0.42 } - v) / if abs(dy) < 1e-4 { 1e-4 } else { dy };
    let tz = 0.8 / dz;
    let t = min(tx, min(ty, tz));
    let (ru, rv, rz) = (u + dx * t, v + dy * t, dz * t);
    let wall = if t == tz { 0.9 } else if t == tx { 0.65 } else if dy > 0.0 { 1.0 } else { 0.42 };
    let lamp = 0.35 / (0.12 + ru * ru + (rv - 0.30) * (rv - 0.30) + (rz - 0.4) * (rz - 0.4));
    let cloth = smooth(0.18, 0.24, abs(u)) * if h >> 4 & 3 == 0 { 1.0 } else { 0.0 };
    let bar = max(smooth(0.02, 0.012, abs(u)), smooth(0.016, 0.008, abs(v)));
    let on = if unit(h) < 0.38 { sat(w.frame.mood.lamp) } else { 0.03 };
    k.emit = square(shine) * (min(wall * lamp, 2.2) * mix(1.0, 0.35, cloth) * on * (1.0 - bar) * 1.3);
    k.base = k.base * 0.12;
    (k.gloss, k.rough) = (0.09, 0.0);
    k
}

// ---------------------------------------------------------------- light
/// The sky as light, with a sun that is truly bright.
#[inline(never)]
fn heaven(w: &World, d: V3) -> V3 {
    let c = square(scene(w).sky(d, false));
    let m = &w.frame.mood;
    c + square(m.glow) * (smooth(0.9984, 0.9992, d.dot(SUN)) * m.sun_disc * 7.0)
}
/// The light that comes from everywhere, seen in one direction.
#[inline(always)]
fn dome(w: &World, d: V3) -> V3 {
    let m = &w.frame.mood;
    let dull = square(m.shade) + m.sky_light * 0.35;
    let hue = square(mix3(m.low, m.mid, sat(d.y * 1.4)));
    let hue = hue * (luma(dull) / (luma(hue) + 1e-3));
    mix3(dull, hue, 0.45) * mix(0.55, 1.15, sat(d.y * 0.7 + 0.45))
}
#[inline(always)]
fn veil(w: &World, c: V3, d: V3, far: f32) -> V3 {
    let m = &w.frame.mood;
    let g = sat(d.dot(SUN));
    let air = square(mix3(m.low, m.mid, 0.35) + m.glow * (0.16 * g * g * g * g * m.sun_disc));
    mix3(c, air, (1.0 - exp_neg(max(far - 24.0, 0.0) * m.haze * 0.62)) * 0.86)
}
#[inline(always)]
fn sunshine(w: &World) -> V3 {
    square(w.frame.mood.sun) * 1.02
}
/// How much of the sun a surface takes: nearly flat, with a soft edge, as in a drawing.
#[inline(always)]
fn ramp(kind: u32, l: f32) -> f32 {
    if kind == mat::LEAF || kind == mat::BLADE || kind == mat::CLOTH {
        smooth(-0.30, 0.45, l) * (0.80 + 0.20 * sat(l))
    } else if kind == mat::PUFF {
        smooth(-0.35, 0.60, l)
    } else {
        smooth(0.0, 0.24, l) * (0.78 + 0.22 * sat(l))
    }
}
#[inline(always)]
fn lamp_power(w: &World) -> f32 {
    let k = w.frame.mood.lamp;
    k * k * 1.05 + 0.01
}
/// How much light of a lamp reaches a place that faces it.
#[inline(always)]
fn fall(l: &Lamp, p: V3, n: V3, kind: u32) -> f32 {
    let to = l.p - p;
    let d2 = to.dot(to);
    if d2 >= l.r * l.r {
        return 0.0;
    }
    let d = d2.sqrt();
    let t = 1.0 - d / l.r;
    let face = to.dot(n) / (d + 0.02);
    let face = if kind == mat::LEAF || kind == mat::BLADE || kind == mat::PUFF { sat(face * 0.6 + 0.4) } else { sat(face * 0.92 + 0.08) };
    t * t * (0.35 + 2.0 / (1.0 + d2 * 0.45)) * face
}
/// Bright lines that waves cast on the ground below them.
#[inline(always)]
fn ripples(w: &World, p: V3) -> f32 {
    let sc = scene(w);
    let t = w.frame.time;
    let a = sc.noise(p.x * 8.0 + t * 4.0, p.z * 8.0 + t * 1.5);
    let b = sc.noise(p.x * 6.0 - t * 3.0, p.z * 7.0 + t * 2.6);
    let k = 1.0 - sat(abs(a[0] - b[2]) * 4.5);
    if w.level.realm == 7 {
        // Hardly any water stands on the lake's bed.
        let d = p - w.frame.cam;
        return 0.92 + 0.55 * k * k * k * k / (1.0 + d.dot(d) * 0.004);
    }
    0.55 + 2.6 * k * k * k * k
}

/// What a ray brings back: the light that leaves whatever it met.
#[inline(never)]
fn glance(w: &World, o: V3, d: V3, h: &Hit, wet: bool) -> V3 {
    if h.id == MISS {
        return heaven(w, d);
    }
    let s = touch(w, o, d, h);
    let k = skin(w, &s, d, h.t + 6.0);
    let l = ramp(s.kind, k.n.dot(SUN));
    let mut light = dome(w, k.n) * 0.72;
    if l > 0.0 {
        let (k, tint) = if wet { (ripples(w, s.p), 0xffffff) } else if pocket(w) { (baked(&w.shadow, s.p, s.n), 0xffffff) } else { clear(w, s.p + s.n * 0.05 + SUN * if s.kind == mat::LEAF { 0.5 } else { 0.03 }, SUN, 260.0, 0) };
        light = light + sunshine(w) * square(unpack(tint)) * (l * k);
    }
    light = light + lamps_flat(w, s.p, k.n, s.kind) * 0.75;
    let mut c = square(k.base) * light * if k.gloss > 0.5 { 0.35 } else { 1.0 } + k.emit;
    // What it mirrors in turn is only the sky.
    if k.gloss > 0.02 {
        let r = mirror(d, k.n);
        let sky = dome(w, r) * 1.6 + square(w.frame.mood.low) * 0.3;
        c = c + sky * (fresnel(k.gloss, -d.dot(k.n)) * (1.0 - k.rough)) * if k.gloss > 0.5 { square(k.base) } else { ONE };
    }
    veil(w, c, d, h.t)
}
/// The same for light that is about to be scattered, where only broad colors matter. Lamps are left out,
/// since they have rays of their own.
#[inline(never)]
fn glimpse(w: &World, o: V3, d: V3, h: &Hit) -> V3 {
    if h.id == MISS {
        return dome(w, d);
    }
    let s = touch(w, o, d, h);
    let m = &w.frame.mood;
    let (mut base, mut emit) = (s.c, ZERO);
    if s.kind == mat::GROUND {
        base = scene(w).ground_color(&w.land.isles[(s.id & 0xffff) as usize], s.p, s.n, 0.0, s.u);
    } else if s.id & ISLE == 0 {
        let it = thing(w, s.id);
        let tint = (it.tint >> 24) as i32 as f32 * (1.0 / 255.0);
        if s.kind != mat::FACE && s.kind != mat::LEAF {
            base = mix3(base, unpack(it.tint), tint);
        }
        let c = square(base);
        if s.kind == mat::GLOW {
            (base, emit) = (ZERO, c * ((0.4 + it.glow) * (1.0 + 1.6 * m.lamp)));
        } else if s.kind == mat::CRYSTAL {
            emit = c * (0.10 + it.glow * 0.35);
        } else if s.kind == mat::WALL {
            emit = v3(0.50, 0.34, 0.20) * (0.16 * sat(m.lamp));
        } else if s.kind == mat::FACE {
            (base, emit) = (ZERO, v3(0.05, 0.14, 0.13));
        } else if s.kind != mat::LAMP {
            emit = c * (it.glow * 0.6);
        }
    }
    let l = ramp(s.kind, s.n.dot(SUN));
    let mut light = dome(w, s.n) * 0.72;
    if l > 0.0 {
        light = light + sunshine(w) * (l * if pocket(w) { baked(&w.shadow, s.p, s.n) } else { clear(w, s.p + s.n * 0.05 + SUN * if s.kind == mat::LEAF { 0.5 } else { 0.03 }, SUN, 260.0, 0).0 });
    }
    square(base) * (light + lamps_flat(w, s.p, s.n, s.kind) * 0.75) + emit
}

/// Bends a ray at a surface, or gives nothing where it is thrown back.
#[inline(always)]
fn bend(d: V3, n: V3, k: f32) -> Option<V3> {
    let c = -d.dot(n);
    let q = 1.0 - k * k * (1.0 - c * c);
    if q < 0.0 { None } else { Some((d * k + n * (k * c - q.sqrt())).norm()) }
}

/// How waves tilt the surface of water.
#[inline(always)]
fn waves(w: &World, p: V3, far: f32) -> (V3, f32) {
    let sc = scene(w);
    let t = w.frame.time;
    let a = sc.noise(p.x * 9.0 + t * 5.0, p.z * 9.0 + t * 2.0);
    let b = sc.noise(p.x * 5.0 - t * 3.0, p.z * 6.0 + t * 3.5);
    // The lake of the third part is so calm that it is a mirror.
    let calm = if w.level.realm == 7 { 0.16 } else { 1.0 } / (1.0 + far * 0.03);
    // Rings that run out from every step.
    let (mut x, mut z) = ((a[0] - b[0]) * 0.075 * calm, (a[1] - b[1]) * 0.06 * calm);
    let mut k = 0;
    while k < w.frame.ndrops {
        let q = &w.frame.drops[k as usize];
        let (dx, dz) = (p.x - q[0], p.z - q[1]);
        let d = (dx * dx + dz * dz).sqrt();
        let s = d - q[2] * 1.7;
        let high = q[3] * exp_neg(q[2] * 1.5 + s * s * 5.0) * 0.20 * gpu_sin(s * 10.0) / (d + 0.2);
        x += dx * high;
        z += dz * high;
        k += 1;
    }
    (v3(x, 1.0, z).norm(), a[0])
}
/// What water makes of its bed: tinted with depth, with foam where it laps at the shore.
#[inline(always)]
fn depths(w: &World, bed: V3, h: &Hit, steep: f32, tint: V3, lap: f32) -> V3 {
    let m = &w.frame.mood;
    let deep = if h.id == MISS { if w.level.realm == 7 { 0.1 } else { 40.0 } } else { h.t };
    let keep = |c: f32| exp_neg((1.0 - c) * deep * 0.55);
    let body = square(tint) * (square(m.shade) * 0.55 + square(m.sun) * 0.30);
    let pass = v3(keep(tint.x), keep(tint.y), keep(tint.z));
    let c = bed * pass + body * (ONE - pass);
    let shore = if w.level.realm == 7 { 0.0 } else { 1.0 } * smooth(0.55, 0.0, deep * steep + 0.20 * gpu_sin(w.frame.time * 1.4 + lap * 7.0));
    let line = smooth(0.35, 0.45, shore) * (1.0 - smooth(0.62, 0.72, shore)) + smooth(0.86, 0.92, shore);
    mix3(c, square(m.cloud_lit) * (square(m.sun) * 0.6 + square(m.shade) * 0.4), line * 0.75)
}

// ---------------------------------------------------------------- a point of the picture
struct Point {
    i: usize,
    /// One over the distance is 0 for the sky.
    far: f32,
    p: V3,
    d: V3,
    n: V3,
    kind: u32,
    id: u32,
}
#[inline(always)]
fn ray(w: &World, x: f32, y: f32) -> V3 {
    let e = &w.live.eye;
    let k = 1.0 / e.k;
    e.f + e.r * ((x - e.jx - w.live.w as i32 as f32 * 0.5) * k) + e.u * ((w.live.h as i32 as f32 * 0.5 - y + e.jy) * k)
}
#[inline(always)]
fn point(w: &World, x: u32, y: u32) -> Point {
    let z = gpu_far(x, y);
    let q = ray(w, x as i32 as f32 + 0.5, y as i32 as f32 + 0.5);
    let far = if z > 0.0 { NEAR / z } else { 0.0 };
    let word = gpu_mark(2, x, y);
    Point { i: (y * w.live.w + x) as usize, far, p: w.live.eye.cam + q * far, d: q.norm(), n: unfold(gpu_mark(1, x, y)), kind: gpu_mark(0, x, y) >> 24 & 15, id: word & 0xfffff }
}
/// Whether the rays are switched off here, to compare.
#[inline(always)]
fn plain(w: &World, x: u32) -> bool {
    w.live.mode == 1 || x as i32 as f32 + 0.5 < w.live.wipe * w.live.w as i32 as f32
}

/// First: what each point is made of.
pub fn surfaces(w: &World, p: &mut Pix, x: u32, y: u32) {
    let q = point(w, x, y);
    if q.far == 0.0 {
        p.skin[q.i] = [0, fold(UP), 0, 0];
        return;
    }
    let uv = gpu_mark(3, x, y);
    let n = if q.n.dot(q.d) > 0.0 && (q.kind == mat::CLOTH || q.kind == mat::LEAF || q.kind == mat::PLAIN) { -q.n } else { q.n };
    let s = Spot { p: q.p, n, c: unpack(gpu_mark(0, x, y)), u: gpu_half_a(uv), v: gpu_half_b(uv), kind: q.kind, id: q.id };
    let k = skin(w, &s, q.d, q.far);
    p.skin[q.i] = [pack(k.base) & 0xffffff | ((sat(k.gloss) * 255.0 + 0.5) as i32 as u32) << 24, fold(k.n), gpu_half(k.emit.x, k.emit.y), gpu_half(k.emit.z, k.rough)];
}

/// Second: the light that each point scatters. A ray to the sun, one to a lamp, and one to wherever
/// light may come from after it fell on something else.
pub fn light(w: &World, p: &mut Pix, x: u32, y: u32) {
    let q = point(w, x, y);
    if q.far == 0.0 {
        p.lit[q.i] = put(ZERO, 1.0);
        return;
    }
    let n = unfold(p.skin[q.i][1]);
    let kind = q.kind;
    let grass = kind == mat::BLADE;
    if plain(w, x) {
        // As without rays: an even dimness, and no shadows.
        p.lit[q.i] = put(dome(w, UP) * 0.8 + lamps_flat(w, q.p, n, kind), 1.0);
        return;
    }
    if kind == mat::FACE || kind == mat::GLOW || kind == mat::SHADE || kind == mat::WATER && p.skin[q.i][0] >> 24 == 0 {
        p.lit[q.i] = put(ZERO, 1.0);
        return;
    }
    let count = w.live.count;
    let lift = 0.012 + q.far * 0.0012 + if grass { 0.10 } else if kind == mat::LEAF { 0.10 } else if kind == mat::GROUND { 0.03 } else { 0.0 };
    let o = q.p + q.n * lift;
    // One lamp stands for all, picked by how bright it is here.
    let mut sum = 0.0;
    let mut pick = 0;
    let mut best = 0.0;
    let (r, r2) = dice(x, y, count, 2);
    let mut r = r;
    // Of every four points one asks for them; its neighbours do on the next pictures.
    let thrift = w.live.thrift != 0;
    let skip = (x & 1 | (y & 1) << 1) != (count & 1) * 3 ^ (count >> 1 & 1);
    // And where rays are dear, every other point asks for the sun.
    let dark = thrift && (x + y + (count >> 2)) & 1 == 1;
    let lamps = if skip { 0 } else { w.frame.nlamps };
    let mut i = 0;
    while i < lamps {
        let l = &w.frame.lamps[i as usize];
        let k = fall(l, q.p, n, kind) * luma(square(l.c));
        if k > 0.0 {
            sum += k;
            let share = k / sum;
            if r < share {
                (pick, best) = (i, k);
                r /= share;
            } else {
                r = (r - share) / (1.0 - share);
            }
        }
        i += 1;
    }
    // A ray to the sun, which is a little larger than life for soft shadows, and one to that lamp.
    let (mut sun, mut c) = (0.0, ZERO);
    let mut turn = 0;
    while turn < w.live.two {
        let (mut o, mut to, mut far, mut but) = (o, ZERO, 0.0, 0);
        if turn == 0 {
            if !dark && ramp(kind, n.dot(SUN)) > 0.0 {
                (to, far) = (around(SUN, 0.022, dice(x, y, count, 1)), 320.0);
                if kind == mat::LEAF {
                    o = o + SUN * 0.35;
                }
            }
        } else if sum > 0.0005 {
            let wide = w.live.size[pick as usize];
            let (a, b) = (r2 * TAU, r * 2.0 - 1.0);
            let ring = max(1.0 - b * b, 0.0).sqrt() * wide;
            let way = w.frame.lamps[pick as usize].p + v3(gpu_cos(a) * ring, b * wide, gpu_sin(a) * ring) - o;
            far = way.len();
            to = way * (1.0 / far);
            far -= 0.04;
            but = w.live.holder[pick as usize];
        }
        if far > 0.0 {
            let (k, tint) = clear(w, o, to, far, but);
            let glass = square(unpack(tint));
            if turn == 0 {
                // The share that all colors have in common is kept apart, and stays sharper.
                let least = min(glass.x, min(glass.y, glass.z));
                sun = k * least;
                if !skip {
                    c = sunshine(w) * (glass - ONE * least) * (k * ramp(kind, n.dot(SUN)));
                }
            } else if k > 0.0 {
                let l = &w.frame.lamps[pick as usize];
                // Snow and sand are so pale that they need less.
                let pale = if kind == mat::GROUND && w.land.isles[(q.id & 63) as usize].theme == 5 { 0.40 } else { 1.0 };
                c = c + square(l.c) * glass * (k * fall(l, q.p, n, kind) * lamp_power(w) * sum / best * pale);
            }
        }
        turn += 1;
    }
    if dark {
        sun = -1.0;
    }
    if skip {
        p.lit[q.i] = put(v3(-1.0, 0.0, 0.0), sun);
        return;
    }
    // Light that comes by way of other things.
    let d = scatter(if grass { UP } else { n }, dice(x, y, count, 3));
    let h = find(w, o, d, 90.0, false);
    let mut b = glimpse(w, o, d, &h);
    let most = max(b.x, max(b.y, b.z));
    if most > 3.5 {
        b = b * (3.5 / most);
    }
    p.lit[q.i] = put(c + b, sun);
}
/// On a phone rays go out in close ranks: a card works on many points at once, and all of them wait for the
/// one that sends a ray. So one kernel does what every point needs, without rays of its own, and two others
/// run only for the points whose turn it is.
///
/// The first of them: the sun, from shadows that were drawn once, less what moving things keep of it.
pub fn plainly(w: &World, p: &mut Pix, x: u32, y: u32) {
    let q = point(w, x, y);
    let k = p.skin[q.i];
    let water = q.kind == mat::WATER && k[0] >> 24 == 0;
    let mirrors = q.far > 0.0 && (water || q.kind == mat::CRYSTAL && k[0] >> 24 < 128 || k[0] >> 24 > 5 && gpu_half_b(k[3]) <= 0.12);
    p.shine[q.i] = if mirrors { put(ZERO, -1.0) } else { [0, 0] };
    if q.far == 0.0 || q.kind == mat::FACE || q.kind == mat::GLOW || q.kind == mat::SHADE || water {
        p.lit[q.i] = put(ZERO, 1.0);
        return;
    }
    let n = unfold(k[1]);
    let mut sun = 0.0;
    if ramp(q.kind, n.dot(SUN)) > 0.0 {
        sun = baked(&w.shadow, q.p, n);
        if sun > 0.0 && q.far < 40.0 {
            sun *= passed(w, q.p + q.n * (0.03 + q.far * 0.0012), 24.0);
        }
    }
    p.lit[q.i] = put(v3(-1.0, 0.0, 0.0), sun);
}
/// Whose turn it is in every field of four by two points.
#[inline(always)]
fn turn_of(count: u32) -> (u32, u32) {
    let k = count & 7;
    (0x1302_3120 >> (k * 4) & 3, 0x66 >> k & 1)
}
/// The second, for one point of eight: a ray to a lamp and one to wherever else light may come from.
pub fn few(w: &World, p: &mut Pix, x: u32, y: u32) {
    let (ox, oy) = turn_of(w.live.count);
    let (x, y) = (x * 4 + ox, y * 2 + oy);
    if x >= w.live.w || y >= w.live.h {
        return;
    }
    let q = point(w, x, y);
    let (now, sun) = get(p.lit[q.i]);
    if q.far == 0.0 || now.x >= 0.0 {
        return;
    }
    let n = unfold(p.skin[q.i][1]);
    let kind = q.kind;
    let count = w.live.count;
    let o = q.p + q.n * (0.012 + q.far * 0.0012 + if kind == mat::BLADE || kind == mat::LEAF { 0.10 } else if kind == mat::GROUND { 0.03 } else { 0.0 });
    let (mut sum, mut best, mut pick) = (0.0, 0.0, 0);
    let (mut r, r2) = dice(x, y, count, 2);
    let mut i = 0;
    while i < w.frame.nlamps {
        let l = &w.frame.lamps[i as usize];
        let k = fall(l, q.p, n, kind) * luma(square(l.c));
        if k > 0.0 {
            sum += k;
            let share = k / sum;
            if r < share {
                (pick, best) = (i, k);
                r /= share;
            } else {
                r = (r - share) / (1.0 - share);
            }
        }
        i += 1;
    }
    let mut c = ZERO;
    if sum > 0.0005 {
        let l = &w.frame.lamps[pick as usize];
        let way = l.p + v3(gpu_cos(r2 * TAU), r * 2.0 - 1.0, gpu_sin(r2 * TAU)) * (w.live.size[pick as usize] * 0.7) - o;
        let far = way.len();
        let (k, _) = clear(w, o, way * (1.0 / far), far - 0.04, w.live.holder[pick as usize]);
        c = square(l.c) * (k * fall(l, q.p, n, kind) * lamp_power(w) * sum / best);
    }
    let d = scatter(if kind == mat::BLADE { UP } else { n }, dice(x, y, count, 3));
    let h = find(w, o, d, 40.0, false);
    let b = glimpse(w, o, d, &h);
    let most = max(b.x, max(b.y, b.z));
    p.lit[q.i] = put(c + if most > 2.5 { b * (2.5 / most) } else { b }, sun);
}
/// The third, for every other point: what it mirrors.
pub fn half(w: &World, p: &mut Pix, x: u32, y: u32) {
    let x = x * 2 + ((y ^ w.live.count) & 1);
    if x < w.live.w {
        shine(w, p, x, y);
    }
}
#[inline(never)]
fn lamps_flat(w: &World, p: V3, n: V3, kind: u32) -> V3 {
    let mut c = ZERO;
    let mut i = 0;
    while i < w.frame.nlamps {
        let l = &w.frame.lamps[i as usize];
        c = c + square(l.c) * (fall(l, p, n, kind) * lamp_power(w));
        i += 1;
    }
    c
}

/// Third: what each point mirrors, or shows through itself. One ray for the mirror image, and for water and
/// crystals another that is bent on its way in, thrown about inside, and bent again on its way out.
pub fn shine(w: &World, p: &mut Pix, x: u32, y: u32) {
    let q = point(w, x, y);
    let k = p.skin[q.i];
    let gloss = (k[0] >> 24) as i32 as f32 * (1.0 / 255.0);
    let water = q.kind == mat::WATER && k[0] >> 24 == 0;
    let glass = q.kind == mat::CRYSTAL && gloss < 0.5;
    let clear = water || glass;
    let rough = gpu_half_b(k[3]);
    if q.far == 0.0 || !clear && (gloss < 0.02 || rough > if w.live.thrift != 0 { 0.12 } else { 0.35 }) {
        p.shine[q.i] = [0, 0];
        return;
    }
    let base = unpack(k[0]);
    let n = unfold(k[1]);
    if plain(w, x) {
        let r = mirror(q.d, n);
        let c = if water { flat_water(w, q.d, base) } else if glass { square(base) * 0.45 } else { dome(w, r) * 1.6 };
        p.shine[q.i] = put(c, 400.0);
        return;
    }
    let (mut up, mut lap) = (n, 0.0);
    if water {
        (up, lap) = waves(w, q.p, q.far);
    }
    let up = if up.dot(q.d) > 0.0 && clear { -up } else { up };
    let mut r = mirror(q.d, up);
    if rough > 0.012 && !clear {
        r = around(r, rough * 0.9, dice(x, y, w.live.count, 4));
    }
    // Not into the surface itself.
    let face = if q.n.dot(q.d) > 0.0 { -q.n } else { q.n };
    let below = r.dot(face);
    if below < 0.02 {
        r = (r + face * (0.02 - below)).norm();
    }
    let lift = 0.012 + q.far * 0.001;
    let (mut o, mut d) = (q.p + face * lift, r);
    let (mut image, mut inner, mut far) = (ZERO, ZERO, 400.0);
    let turns = if clear { 2 } else { 1 };
    let mut turn = 0;
    while turn < turns {
        let (mut long, mut dim) = (0.0, 1.0);
        if turn == 1 {
            let k = if water { if q.d.y > 0.0 { 1.33 } else { 0.752 } } else { 1.0 / 1.52 };
            match bend(q.d, up, k) {
                Some(b) => (o, d) = (q.p - face * lift, b),
                None => {
                    inner = image;
                    break;
                }
            }
        }
        let mut inside = turn == 1 && glass;
        let mut bounces = 0;
        let mut h;
        loop {
            h = find(w, o, d, if water && turn == 1 { 40.0 } else { 240.0 }, true);
            bounces += 1;
            // From one mirror to the next, some times over.
            if !inside && h.id != MISS && h.kind == mat::CRYSTAL && bounces < if pocket(w) { 3 } else { 7 } && silver(thing(w, h.id).mesh) {
                let s = touch(w, o, d, &h);
                d = mirror(d, s.n);
                o = s.p + s.n * 0.012;
                dim = dim * 0.90;
                continue;
            }
            // Out at last, or something else stands in the way.
            if !inside || h.id != q.id || h.kind != mat::CRYSTAL || bounces > 6 {
                break;
            }
            long += h.t;
            let s = touch(w, o, d, &h);
            // `touch` turns normals towards the ray, which here is inwards.
            match bend(d, s.n, 1.52) {
                Some(b) => {
                    d = b;
                    o = s.p - s.n * 0.006;
                    inside = false;
                }
                None => {
                    d = mirror(d, s.n);
                    o = s.p + s.n * 0.006;
                }
            }
        }
        let c = if water && turn == 1 && h.id == MISS { if w.level.realm == 7 { dome(w, UP) * 0.42 } else { ZERO } } else { glance(w, o, d, &h, water && turn == 1 && q.d.y < 0.0) * dim };
        if turn == 0 {
            image = c;
            far = if h.id == MISS { 400.0 } else { h.t };
        } else if water {
            inner = depths(w, c, &h, abs(d.y), base, lap);
        } else {
            let t = square(base);
            let keep = |x: f32| exp_neg((1.0 - x) * long * 0.45);
            inner = c * v3(keep(t.x), keep(t.y), keep(t.z));
        }
        turn += 1;
    }
    let mut c = image;
    if clear {
        c = mix3(inner, image, fresnel(if water { if w.level.realm == 7 { 0.40 } else { 0.03 } } else { 0.06 }, -q.d.dot(up)) * 0.96);
        far = 60.0;
    }
    let most = max(c.x, max(c.y, c.z));
    p.shine[q.i] = put(if most > 24.0 { c * (24.0 / most) } else { c }, min(far, 400.0));
}
#[inline(always)]
fn flat_water(w: &World, d: V3, tint: V3) -> V3 {
    let r = v3(d.x, abs(d.y), d.z);
    mix3(square(tint) * square(w.frame.mood.sun) * 0.6, dome(w, r) * 1.5, fresnel(0.05, abs(d.y)))
}

// ---------------------------------------------------------------- from few rays to a calm picture
/// Where a place was on the last picture, in points, and how far from the camera.
#[inline(always)]
fn before(w: &World, p: V3) -> (f32, f32, f32) {
    let e = &w.live.past;
    let d = p - e.cam;
    let z = d.dot(e.f);
    let k = e.k / max(z, 0.01);
    (w.live.w as i32 as f32 * 0.5 + d.dot(e.r) * k, w.live.h as i32 as f32 * 0.5 - d.dot(e.u) * k, z)
}
/// Where a point of a thing was a picture ago.
#[inline(always)]
fn carried(w: &World, p: V3, id: u32, kind: u32) -> V3 {
    if id >= MAX_INST as u32 || kind == mat::BLADE {
        return p;
    }
    let (m, o) = (&w.frame.insts[id as usize].m, &w.live.old[id as usize]);
    let d = p - m.t;
    let q = v3(d.dot(m.x) / m.x.dot(m.x), d.dot(m.y) / m.y.dot(m.y), d.dot(m.z) / m.z.dot(m.z));
    o.point(q)
}

/// Fourth: joins this picture's light with what earlier ones gathered at the same places.
pub fn blend(w: &World, p: &mut Pix, x: u32, y: u32) {
    let q = point(w, x, y);
    let i = q.i;
    let (now, old) = ((w.live.count & 1) as usize, (w.live.count & 1 ^ 1) as usize);
    p.seen[now][i] = [q.far.to_bits(), fold(q.n)];
    if q.far == 0.0 {
        p.age[now][i] = 0;
        p.lit_past[now][i] = p.lit[i];
        p.shine_past[now][i] = [0, 0];
        return;
    }
    let (wide, tall) = (w.live.w as i32, w.live.h as i32);
    let was = carried(w, q.p, q.id, q.kind);
    let (sx, sy, z) = before(w, was);
    let loose = if q.kind == mat::BLADE || q.kind == mat::LEAF { 0.12 } else { 0.03 };
    let (mut c, mut a, mut g, mut ga, mut sum, mut age) = (ZERO, 0.0, ZERO, 0.0, 0.0, 0.0);
    if w.live.since > 0 {
        let (fx, fy) = (sx - 0.5, sy - 0.5);
        let (ix, iy) = (ifloor(fx), ifloor(fy));
        let (tx, ty) = (fx - ix as f32, fy - iy as f32);
        let mut k = 0;
        while k < 4 {
            let (ox, oy) = (k & 1, k >> 1);
            let (px, py) = (ix + ox, iy + oy);
            if px >= 0 && py >= 0 && px < wide && py < tall {
                let j = (py * wide + px) as usize;
                let s = p.seen[old][j];
                let far = f32::from_bits(s[0]);
                if abs(far - z) < z * loose + 0.03 && unfold(s[1]).dot(q.n) > 0.55 {
                    let e = (if ox == 0 { 1.0 - tx } else { tx }) * (if oy == 0 { 1.0 - ty } else { ty });
                    let (h, ha) = get(p.lit_past[old][j]);
                    let (s, sa) = get(p.shine_past[old][j]);
                    c = c + h * e;
                    a += ha * e;
                    g = g + s * e;
                    ga += sa * e;
                    age += p.age[old][j] as i32 as f32 * e;
                    sum += e;
                }
            }
            k += 1;
        }
    }
    let (mut lit, mut sun) = get(p.lit[i]);
    let (mut shine, mut dist) = get(p.shine[i]);
    if dist < 0.0 {
        // The mirror image between those of its four neighbours, which all asked.
        let (mut c, mut far, mut sum) = (ZERO, 0.0, 0.0001);
        let mut k = 0;
        while k < 4 {
            let (px, py) = (x as i32 + if k == 0 { -1 } else if k == 1 { 1 } else { 0 }, y as i32 + if k == 2 { -1 } else if k == 3 { 1 } else { 0 });
            k += 1;
            if px < 0 || py < 0 || px >= wide || py >= tall {
                continue;
            }
            let (s, d) = get(p.shine[(py * wide + px) as usize]);
            let z = gpu_far(px as u32, py as u32);
            if z == 0.0 || d <= 0.0 {
                continue;
            }
            let e = max(unfold(gpu_mark(1, px as u32, py as u32)).dot(q.n), 0.0) * exp_neg(abs(NEAR / z - q.far) / (q.far * 0.03 + 0.02)) + 0.001;
            (c, far, sum) = (c + s * e, far + d * e, sum + e);
        }
        (shine, dist) = (c * (1.0 / sum), far / sum);
    }
    if pocket(w) && lit.x < 0.0 {
        // From those whose turn it was in the fields around.
        let (ox, oy) = turn_of(w.live.count);
        let (mut c, mut sum) = (ZERO, 0.0);
        let mut k = 0;
        while k < 9 {
            let (px, py) = (((x as i32 >> 2) + k % 3 - 1) * 4 + ox as i32, ((y as i32 >> 1) + k / 3 - 1) * 2 + oy as i32);
            k += 1;
            if px < 0 || py < 0 || px >= wide || py >= tall {
                continue;
            }
            let (s, _) = get(p.lit[(py * wide + px) as usize]);
            let z = gpu_far(px as u32, py as u32);
            if z == 0.0 || s.x < 0.0 {
                continue;
            }
            let e = 0.004 + max(unfold(gpu_mark(1, px as u32, py as u32)).dot(q.n), 0.0) * exp_neg(abs(NEAR / z - q.far) / (q.far * 0.03 + 0.02));
            c = c + s * e;
            sum += e;
        }
        lit = if sum > 0.0 { c * (1.0 / sum) } else { dome(w, q.n) * 0.7 };
    }
    if lit.x < 0.0 || sun < 0.0 {
        // This point did not ask; what its neighbours found has to do.
        let (mut c, mut sum, mut a, mut suma) = (ZERO, 0.0001, 0.0, 0.0001);
        let mut k = 0;
        while k < 9 {
            let (px, py) = (x as i32 + k % 3 - 1, y as i32 + k / 3 - 1);
            k += 1;
            if px < 0 || py < 0 || px >= wide || py >= tall {
                continue;
            }
            let (s, sa) = get(p.lit[(py * wide + px) as usize]);
            let z = gpu_far(px as u32, py as u32);
            if z == 0.0 {
                continue;
            }
            let e = 0.02 + max(unfold(gpu_mark(1, px as u32, py as u32)).dot(q.n), 0.0) * exp_neg(abs(NEAR / z - q.far) / (q.far * 0.02 + 0.01));
            if s.x >= 0.0 {
                c = c + s * e;
                sum += e;
            }
            if sa >= 0.0 {
                a += sa * e;
                suma += e;
            }
        }
        if lit.x < 0.0 {
            // Nobody near asked this time: what was gathered before has to do, or else an even dimness.
            lit = if sum > 0.001 { c * (1.0 / sum) } else { ONE * -1.0 };
        }
        if sun < 0.0 {
            sun = a / suma;
        }
    }
    if sum < 0.05 {
        p.age[now][i] = 1;
        p.lit_past[now][i] = put(if lit.x < 0.0 { dome(w, q.n) * 0.7 } else { lit }, sun);
        p.shine_past[now][i] = put(shine, dist);
        return;
    }
    let e = 1.0 / sum;
    (c, a, g, ga) = (c * e, a * e, g * e, ga * e);
    // Where all neighbours agree about the sun, or about a reflection, the past has no say.
    let (mut lo, mut hi, mut g0, mut g1) = (1.0f32, 0.0f32, v3(1e9, 1e9, 1e9), ZERO);
    let mut k = 0;
    while k < 9 {
        let (px, py) = ((x as i32 + k % 3 - 1).clamp(0, wide - 1), (y as i32 + k / 3 - 1).clamp(0, tall - 1));
        let j = (py * wide + px) as usize;
        let v = gpu_half_b(p.lit[j][1]);
        if v >= 0.0 {
            (lo, hi) = (min(lo, v), max(hi, v));
        }
        let (s, d) = get(p.shine[j]);
        k += 1;
        if d < 0.0 {
            continue;
        }
        g0 = v3(min(g0.x, s.x), min(g0.y, s.y), min(g0.z, s.z));
        g1 = v3(max(g1.x, s.x), max(g1.y, s.y), max(g1.z, s.z));
    }
    a = if lo <= hi { clamp(a, lo, hi) } else { a };
    let n = min(age * e + 1.0, 30.0);
    let t = max(1.0 / n, 0.034);
    p.age[now][i] = (n + 0.5) as i32 as u32;
    p.lit_past[now][i] = put(if lit.x < 0.0 { c } else { mix3(c, lit, t) }, mix(a, sun, max(1.0 / n, if pocket(w) { 0.5 } else { 0.10 })));
    let rough = gpu_half_b(p.skin[i][3]);
    if rough > 0.012 && dist > 0.0 {
        let g = v3(clamp(g.x, g0.x, g1.x), clamp(g.y, g0.y, g1.y), clamp(g.z, g0.z, g1.z));
        let t = max(1.0 / n, 0.12);
        p.shine_past[now][i] = put(mix3(g, shine, t), mix(ga, dist, t));
    } else {
        p.shine_past[now][i] = put(shine, dist);
    }
}

/// Fifth, some times over with growing strides: shares light between points of the same surface.
/// `turn` 0 reads what was gathered; later ones read what the one before wrote.
pub fn calm(w: &World, p: &mut Pix, x: u32, y: u32, turn: u32) {
    let i = (y * w.live.w + x) as usize;
    let now = (w.live.count & 1) as usize;
    let load = |p: &Pix, j: usize| if turn == 0 { p.lit_past[now][j] } else if turn & 1 == 1 { p.lit[j] } else { p.soft[j] };
    let me = p.seen[now][i];
    let far = f32::from_bits(me[0]);
    let mine = load(p, i);
    let mut out = mine;
    if far > 0.0 {
        let n = unfold(me[1]);
        let (c, a) = get(mine);
        let age = p.age[now][i] as i32 as f32;
        let (wide, tall) = (w.live.w as i32, w.live.h as i32);
        let stride = 1 << turn;
        let l = luma(c);
        let near = 1.0 / (l * 0.30 + 0.02 + 1.6 / (age + 0.5));
        let hard = if turn < 3 { 1.5 + age * 0.28 } else { 60.0 };
        let slope = 1.0 / (far * 0.010 * (1.0 + stride as f32 * 0.5) + 0.02);
        let (mut sum, mut col) = (0.25, c * 0.25);
        let (mut suma, mut cola) = (0.25, a * 0.25);
        let mut k = 0;
        while k < 9 {
            let (dx, dy) = (k % 3 - 1, k / 3 - 1);
            k += 1;
            let (px, py) = (x as i32 + dx * stride, y as i32 + dy * stride);
            if dx == 0 && dy == 0 || px < 0 || py < 0 || px >= wide || py >= tall {
                continue;
            }
            let j = (py * wide + px) as usize;
            let s = p.seen[now][j];
            let z = f32::from_bits(s[0]);
            let f = n.dot(unfold(s[1]));
            if z == 0.0 || f < 0.1 {
                continue;
            }
            let f = f * f;
            let f = f * f;
            let e = if dx == 0 || dy == 0 { 0.125 } else { 0.0625 } * f * f * exp_neg(abs(z - far) * slope * 0.35);
            let (q, qa) = get(load(p, j));
            let t = e * exp_neg(abs(luma(q) - l) * near);
            sum += t;
            col = col + q * t;
            let t = e * exp_neg(abs(qa - a) * hard);
            suma += t;
            cola += qa * t;
        }
        out = put(col * (1.0 / sum), cola / suma);
    }
    if turn & 1 == 0 {
        p.lit[i] = out;
    } else {
        p.soft[i] = out;
    }
}

/// Light on its way through the air, for every fourth point: shafts of sun between leaves, and lamps in mist.
pub fn air(w: &World, p: &mut Pix, x: u32, y: u32) {
    let wide = (w.live.w + 3) / 4;
    let (px, py) = ((x * 4 + 2).min(w.live.w - 1), (y * 4 + 2).min(w.live.h - 1));
    let i = (y * wide + x) as usize;
    let f = &w.frame;
    let m = &f.mood;
    let z = gpu_far(px, py);
    let d = ray(w, px as i32 as f32 + 0.5, py as i32 as f32 + 0.5);
    let cam = w.live.eye.cam;
    let far = min(if z > 0.0 { NEAR / z } else { 70.0 }, 70.0);
    let count = w.live.count;
    let (r, r2) = dice(x, y, count, 9);
    let toward = d.dot(SUN) / d.dot(d).sqrt();
    let phase = 0.35 + 1.9 * smooth(0.2, 1.0, toward) * smooth(0.2, 1.0, toward);
    let thick = 0.0003 + m.haze * 0.30;
    let mut sun = 0.0;
    let mut glow = ZERO;
    let lamps = w.frame.nlamps;
    let mut k = 0;
    // Steps for the sun, then steps for the lamps.
    while k < w.live.two * 5 {
        let sunny = k < 6;
        let t = if sunny { (k as i32 as f32 + r) / 6.0 } else { ((k - 6) as i32 as f32 + r2) / 4.0 };
        let reach = if sunny { far } else { min(far, 30.0) };
        let s = reach * t * t;
        let long = reach * 2.0 * t / if sunny { 6.0 } else { 4.0 };
        let q = cam + d * s;
        let (mut to, mut e, mut but, mut c) = (SUN, 160.0, 0, ZERO);
        if !sunny {
            e = 0.0;
            if lamps > 0 {
                let n = lamps as i32 as f32;
                let j = min(fract(r + k as i32 as f32 * 0.618) * n, n - 1.0) as i32 as u32;
                let l = &w.frame.lamps[j as usize];
                let way = l.p - q;
                let d2 = way.dot(way);
                if d2 < l.r * l.r {
                    e = d2.sqrt();
                    to = way * (1.0 / e);
                    let t = 1.0 - e / l.r;
                    c = square(l.c) * (t * t / (0.4 + d2) * long * n);
                    e -= 0.05;
                    but = w.live.holder[j as usize];
                }
            }
        }
        if e > 0.0 {
            let (k, _) = clear(w, q, to, e, but);
            if sunny {
                sun += k * long * exp_neg(s * thick);
            } else {
                glow = glow + c * k;
            }
        }
        k += 1;
    }
    let c = square(m.sun) * square(mix3(ONE, m.glow, 0.6)) * (sun * thick * phase * (0.35 + 0.65 * m.sun_disc)) + glow * (lamp_power(w) * (0.010 + m.haze * 1.6));
    let (now, old) = ((count & 1) as usize, (count & 1 ^ 1) as usize);
    let (sx, sy, _) = before(w, cam + d * min(far, 25.0));
    let (hx, hy) = ((sx * 0.25) as i32, (sy * 0.25) as i32);
    let tall = (w.live.h + 3) / 4;
    let c = if w.live.since > 0 && hx >= 0 && hy >= 0 && hx < wide as i32 && hy < tall as i32 {
        let (h, _) = get(p.air_past[old][(hy as u32 * wide + hx as u32) as usize]);
        mix3(h, c, 0.09)
    } else {
        c
    };
    p.air_past[now][i] = put(c, far);
}
/// Smooths that a little.
pub fn mist(w: &World, p: &mut Pix, x: u32, y: u32) {
    let (wide, tall) = ((w.live.w + 3) as i32 / 4, (w.live.h + 3) as i32 / 4);
    let now = (w.live.count & 1) as usize;
    let i = (y as i32 * wide + x as i32) as usize;
    let (_, z) = get(p.air_past[now][i]);
    let (mut c, mut sum) = (ZERO, 0.0);
    let mut k = 0;
    while k < 25 {
        let (px, py) = (x as i32 + k % 5 - 2, y as i32 + k / 5 - 2);
        k += 1;
        if px < 0 || py < 0 || px >= wide || py >= tall {
            continue;
        }
        let (q, far) = get(p.air_past[now][(py * wide + px) as usize]);
        let e = exp_neg(abs(far - z) * 0.25);
        c = c + q * e;
        sum += e;
    }
    p.air[i] = put(c * (1.0 / max(sum, 1e-4)), z);
}

// ---------------------------------------------------------------- the picture
/// An inked line on the nearer side of an edge.
#[inline(always)]
fn ink(w: &World, x: u32, y: u32, q: &Point) -> f32 {
    if q.kind == mat::BLADE || q.kind == mat::LEAF && gpu_mark(2, x, y) >> 20 & 1 != 0 {
        return 0.0;
    }
    let (wide, tall) = (w.live.w, w.live.h);
    let mine = gpu_mark(0, x, y) >> 28 | q.id << 4;
    let mut edge = 0.0;
    let mut k = 0;
    while k < 4 {
        let (px, py) = match k { 0 => (x.wrapping_sub(1), y), 1 => (x + 1, y), 2 => (x, y.wrapping_sub(1)), _ => (x, y + 1) };
        k += 1;
        if px >= wide || py >= tall {
            continue;
        }
        let z = gpu_far(px, py);
        let z = if z > 0.0 { NEAR / z } else { 1e6 };
        let other = gpu_mark(0, px, py) >> 28 | (gpu_mark(2, px, py) & 0xfffff) << 4;
        let step = z / q.far;
        if step > 1.30 || other != mine && step > 1.0005 {
            edge = max(edge, if step > 2.0 { 1.0 } else { 0.55 + 0.45 * smooth(1.0, 1.10, step) });
        }
    }
    let weight = match q.kind { mat::GROUND => 0.22, mat::LEAF => 0.0, mat::ROCK => 0.42, mat::GLOW | mat::LAMP | mat::SHADE => 0.10, mat::CRYSTAL | mat::WATER => 0.06, mat::PUFF => 0.30, _ => 0.62 };
    edge * weight * (0.25 + 0.75 * sat(30.0 / q.far - 0.10))
}

/// Sixth: puts surfaces, light and air together.
pub fn compose(w: &World, p: &mut Pix, x: u32, y: u32) {
    let q = point(w, x, y);
    let f = &w.frame;
    let m = &f.mood;
    let sc = scene(w);
    let i = q.i;
    let off = plain(w, x);
    let mut c;
    if q.far == 0.0 {
        c = heaven(w, q.d);
    } else {
        let k = p.skin[i];
        let base = square(unpack(k[0]));
        let gloss = (k[0] >> 24) as i32 as f32 * (1.0 / 255.0);
        let n = unfold(k[1]);
        let emit = v3(gpu_half_a(k[2]), gpu_half_b(k[2]), gpu_half_a(k[3]));
        let rough = gpu_half_b(k[3]);
        let (light, sun) = get(p.soft[i]);
        let (shine, _) = get(p.shine_past[(w.live.count & 1) as usize][i]);
        let facing = sat(-n.dot(q.d));
        let l = ramp(q.kind, n.dot(SUN));
        let bright = sunshine(w);
        let metal = gloss > 0.5;
        if w.live.mode >= 2 && !off {
            // One kind of ray at a time.
            c = match w.live.mode { 2 => ONE * (0.04 + 0.75 * sun * l), 3 => light * 0.9, _ => shine };
        } else if q.kind == mat::WATER && k[0] >> 24 == 0 || q.kind == mat::CRYSTAL && !metal {
            c = shine + emit;
        } else {
            let mut lit = light + bright * (l * sun);
            // Skin and shell glow a little along the edge of the shade.
            let edge = l * (1.0 - l) * sun;
            lit = lit + bright * v3(0.42, 0.10, 0.04) * (edge * if q.kind == mat::PLAIN || q.kind == mat::SHELL || q.kind == mat::PUFF { 1.0 } else { 0.0 });
            c = base * lit * if metal { 0.25 } else { 1.0 } + emit;
            // Sun behind leaves and grass shines through them.
            if q.kind == mat::LEAF || q.kind == mat::BLADE || q.kind == mat::CLOTH {
                let back = sat(q.d.dot(SUN) * 0.8 + 0.2);
                let share = if q.kind == mat::BLADE { gpu_half_a(gpu_mark(3, x, y)) * 0.8 } else { 0.8 };
                c = c + base * v3(1.25, 1.15, 0.45) * bright * (back * back * sun * share * (0.35 + 0.65 * m.sun_disc));
            }
            if gloss > 0.02 {
                let tint = if metal { base } else { ONE };
                c = c + shine * tint * fresnel(gloss, facing);
                // The sun itself, drawn out by roughness.
                let h = (SUN - q.d).norm().dot(n);
                let tight = 1.0 / (rough * rough + 0.0012);
                c = c + bright * tint * (gpu_exp2((h - 1.0) * tight * 1.9) * min(tight * 0.012, 2.6) * sun * l * (0.4 + 2.0 * gloss));
            }
            let rim = smooth(0.62, 0.95, 1.0 - facing) * sat(0.55 + n.y * 0.5);
            if q.kind != mat::GROUND && q.kind != mat::BLADE && q.kind != mat::FACE {
                c = c + light * (base * 0.7 + ONE * 0.04) * (rim * 0.6);
            }
        }
        if w.live.mode < 2 || off {
            let line = ink(w, x, y, &q);
            c = c * mix3(ONE, v3(0.10, 0.06, 0.14), line);
            c = veil(w, c, q.d, q.far);
        }
    }
    let shown = w.live.mode < 2 || off;
    if !off && shown {
        // Shafts of light, from the coarser grid.
        let (wide, tall) = ((w.live.w + 3) as i32 / 4, (w.live.h + 3) as i32 / 4);
        let (gx, gy) = ((x as i32 as f32 - 1.5) * 0.25, (y as i32 as f32 - 1.5) * 0.25);
        let (ix, iy) = (ifloor(gx), ifloor(gy));
        let (tx, ty) = (gx - ix as f32, gy - iy as f32);
        let here = if q.far == 0.0 { 70.0 } else { min(q.far, 70.0) };
        let (mut a, mut sum) = (ZERO, 0.0);
        let mut k = 0;
        while k < 4 {
            let (px, py) = ((ix + (k & 1)).clamp(0, wide - 1), (iy + (k >> 1)).clamp(0, tall - 1));
            let (s, z) = get(p.air[(py * wide + px) as usize]);
            let e = (if k & 1 == 0 { 1.0 - tx } else { tx } * if k >> 1 == 0 { 1.0 - ty } else { ty } + 0.01) * exp_neg(abs(z - here) * 0.4);
            a = a + s * e;
            sum += e;
            k += 1;
        }
        c = c + a * (1.0 / max(sum, 1e-5));
    }
    // Where color was stolen, and where it has come back.
    let place = if q.far == 0.0 { w.live.eye.cam + ray(w, x as i32 as f32, y as i32 as f32) * 420.0 } else { q.p };
    let holds = q.far != 0.0 && q.id < MAX_INST as u32 && q.kind != mat::BLADE && f.insts[(q.id & 1023) as usize].key >= 42000;
    let mut s = if q.far == 0.0 || holds { m.sat } else { m.sat * f.drain };
    let mut k = 0;
    while k < f.nwaves {
        let b = &f.waves[k as usize];
        let rim = f.rims[k as usize];
        let d = (place - b.p).len();
        s = max(s, mix(m.sat * f.drain, m.sat, smooth(b.r + 4.0, b.r - 4.0, d)));
        if rim > 0.0 && q.far != 0.0 {
            c = c + v3(1.0, 0.74, 0.25) * ((1.0 - smooth(0.0, 3.5, abs(d - b.r))) * 0.9 * rim);
        }
        k += 1;
    }
    if s != 1.0 {
        let l = luma(c);
        c = v3(max(mix(l * 0.96, c.x, s), 0.0), max(mix(l * 0.98, c.y, s), 0.0), max(mix(l * 1.10, c.z, s), 0.0));
    }
    if f.hush > 0.0 && shown {
        let far = if q.far == 0.0 { 420.0 } else { q.far };
        let a = sc.hush(place, far);
        if a > 0.0 {
            let t = f.time;
            let v = sc.noise(place.x * 2.3 + t * 4.0, (place.y + place.z) * 2.3 - t * 6.0);
            let deep = mix3(f.dark * 1.25, f.dark * 0.55, sat(a * 1.3 - 0.3));
            let vein = smooth(0.70, 0.84, v[0]) * (1.0 - a) * a * 1.6;
            let e = sc.noise(q.d.x * 26.0 + t * 0.8, q.d.y * 60.0 - t * 1.6);
            let fold = f.dark * 2.1 * (smooth(0.46, 0.86, e[0]) * sat(far * 0.012));
            c = mix3(c, square(deep + fold + f.vein * vein), a);
        }
    }
    p.color[i] = put(c, 1.0);
}

/// To a range where bright points do not drown their neighbours, and back.
#[inline(always)]
fn tame(c: V3) -> V3 {
    let k = 1.0 / (1.0 + max(c.x, max(c.y, c.z)));
    v3(c.y + (c.x - c.z) * 0.0, c.x - c.y, c.z - c.y) * k
}
#[inline(always)]
fn wild(q: V3) -> V3 {
    let c = v3(q.x + q.y, q.x, q.x + q.z);
    let k = 1.0 / max(1.0 - max(c.x, max(c.y, c.z)), 0.02);
    v3(max(c.x, 0.0), max(c.y, 0.0), max(c.z, 0.0)) * k
}

/// Seventh: joins pictures that looked at slightly different points into one that has more points than any of
/// them, and smooth edges.
pub fn steady(w: &World, p: &mut Pix, x: u32, y: u32) {
    let (wide, tall) = (w.live.w as i32, w.live.h as i32);
    let (ow, oh) = (w.live.ow as i32, w.live.oh as i32);
    let i = (y as i32 * ow + x as i32) as usize;
    let (now, old) = ((w.live.count & 1) as usize, (w.live.count & 1 ^ 1) as usize);
    let e = &w.live.eye;
    // This point among those that were looked at, whose places are a little off their centers.
    let (rx, ry) = (wide as f32 / ow as f32, tall as f32 / oh as f32);
    let (cx, cy) = ((x as i32 as f32 + 0.5) * rx, (y as i32 as f32 + 0.5) * ry);
    let (ix, iy) = (ifloor(cx + e.jx).clamp(0, wide - 1), ifloor(cy + e.jy).clamp(0, tall - 1));
    // The spread of colors around here, the nearest point, whose motion counts, and what lies closest.
    let (mut m1, mut m2) = (ZERO, ZERO);
    let (mut nx, mut ny, mut nz) = (ix as u32, iy as u32, 0.0);
    let (mut mine, mut sum) = (ZERO, 0.0);
    let mut k = 0;
    while k < 9 {
        let (gx, gy) = (ix + k % 3 - 1, iy + k / 3 - 1);
        let (px, py) = (gx.clamp(0, wide - 1), gy.clamp(0, tall - 1));
        let c = tame(get(p.color[(py * wide + px) as usize]).0);
        m1 = m1 + c;
        m2 = m2 + c * c;
        let (dx, dy) = ((gx as f32 + 0.5 - e.jx - cx) / rx, (gy as f32 + 0.5 - e.jy - cy) / ry);
        let t = gpu_exp2((dx * dx + dy * dy) * -1.7);
        mine = mine + c * t;
        sum += t;
        let z = gpu_far(px as u32, py as u32);
        if z > nz {
            (nx, ny, nz) = (px as u32, py as u32, z);
        }
        k += 1;
    }
    mine = mine * (1.0 / max(sum, 1e-6));
    let mean = m1 * (1.0 / 9.0);
    let v = m2 * (1.0 / 9.0) - mean * mean;
    let dev = v3(max(v.x, 0.0).sqrt(), max(v.y, 0.0).sqrt(), max(v.z, 0.0).sqrt()) * 1.2;
    let q = point(w, nx, ny);
    let (sx, sy, _) = if q.far == 0.0 {
        before(w, e.cam + ray(w, nx as i32 as f32 + 0.5, ny as i32 as f32 + 0.5) * 5000.0)
    } else {
        before(w, carried(w, q.p, q.id, q.kind))
    };
    let (sx, sy) = ((cx + sx - (nx as i32 as f32 + 0.5 - e.jx)) / rx, (cy + sy - (ny as i32 as f32 + 0.5 - e.jy)) / ry);
    let mut out = mine;
    if w.live.since > 0 && sx > 0.5 && sy > 0.5 && sx < ow as f32 - 0.5 && sy < oh as f32 - 0.5 {
        // A curve through sixteen points keeps the past sharp.
        let (fx, fy) = (sx - 0.5, sy - 0.5);
        let (ix, iy) = (ifloor(fx), ifloor(fy));
        let (wx, wy) = (curve(fx - ix as f32), curve(fy - iy as f32));
        let mut h = ZERO;
        let mut b = 0;
        while b < 4 {
            let py = (iy + b - 1).clamp(0, oh - 1);
            let ky = pick4(wy, b);
            let mut a = 0;
            while a < 4 {
                let px = (ix + a - 1).clamp(0, ow - 1);
                h = h + get(p.whole[old][(py * ow + px) as usize]).0 * (ky * pick4(wx, a));
                a += 1;
            }
            b += 1;
        }
        let d = h - mean;
        let e = max(abs(d.x) / (dev.x + 1e-4), max(abs(d.y) / (dev.y + 1e-4), abs(d.z) / (dev.z + 1e-4)));
        if e > 1.0 {
            h = mean + d * (1.0 / e);
        }
        // What lies far from this point counts for little.
        out = mix3(h, mine, clamp(sum * 0.085, 0.012, 0.12));
    }
    p.whole[now][i] = put(out, 1.0);
}
type Four = (f32, f32, f32, f32);
#[inline(always)]
fn curve(t: f32) -> Four {
    let (t2, t3) = (t * t, t * t * t);
    (-0.5 * t + t2 - 0.5 * t3, 1.0 - 2.5 * t2 + 1.5 * t3, 0.5 * t + 2.0 * t2 - 1.5 * t3, -0.5 * t2 + 0.5 * t3)
}
#[inline(always)]
fn pick4(q: Four, k: i32) -> f32 {
    if k == 0 { q.0 } else if k == 1 { q.1 } else if k == 2 { q.2 } else { q.3 }
}

/// The size of a level of halos, and where it begins.
#[inline(always)]
fn level(w: &World, k: u32) -> (i32, i32, u32) {
    let (mut a, mut b, mut at) = ((w.live.ow + 1) / 2, (w.live.oh + 1) / 2, 0);
    let mut i = 0;
    while i < k {
        at += a * b;
        a = (a + 1) / 2;
        b = (b + 1) / 2;
        i += 1;
    }
    (a as i32, b as i32, at)
}
/// The finished light of a point, with sprites over it.
#[inline(always)]
fn finished(w: &World, p: &Pix, x: i32, y: i32) -> V3 {
    let c = wild(get(p.whole[(w.live.count & 1) as usize][(y * w.live.ow as i32 + x) as usize]).0);
    let (x, y) = (x as u32, y as u32);
    c * (1.0 - gpu_glow(3, x, y)) + v3(gpu_glow(0, x, y), gpu_glow(1, x, y), gpu_glow(2, x, y))
}
/// Eighth: halves the picture again and again, keeping what is bright.
pub fn shrink(w: &World, p: &mut Pix, x: u32, y: u32, k: u32) {
    let (a, b, at) = level(w, k);
    if x as i32 >= a || y as i32 >= b {
        return;
    }
    let (wa, wb, from) = if k == 0 { (w.live.ow as i32, w.live.oh as i32, 0) } else { level(w, k - 1) };
    let (mut c, mut sum) = (ZERO, 0.0);
    let mut i = 0;
    while i < 16 {
        let (ox, oy) = (i & 3, i >> 2);
        let (px, py) = ((x as i32 * 2 + ox - 1).clamp(0, wa - 1), (y as i32 * 2 + oy - 1).clamp(0, wb - 1));
        let q = if k == 0 {
            let q = finished(w, p, px, py);
            let l = max(q.x, max(q.y, q.z));
            // Only what is brighter than a sunlit wall.
            q * (max(l - 0.92, 0.0) / (l + 1e-4)) * (1.0 / (1.0 + l * 0.12))
        } else {
            get(p.halo[(from as i32 + py * wa + px) as usize]).0
        };
        let e = (if ox == 0 || ox == 3 { 1.0 } else { 3.0 }) * (if oy == 0 || oy == 3 { 1.0 } else { 3.0 });
        c = c + q * e;
        sum += e;
        i += 1;
    }
    p.halo[(at as i32 + y as i32 * a + x as i32) as usize] = put(c * (1.0 / sum), 0.0);
}
/// Ninth: adds each level of halos to the one twice its size.
pub fn spread(w: &World, p: &mut Pix, x: u32, y: u32, k: u32) {
    let (a, b, at) = level(w, k);
    if x as i32 >= a || y as i32 >= b {
        return;
    }
    let i = (at as i32 + y as i32 * a + x as i32) as usize;
    let c = get(p.halo[i]).0 + halo(w, p, (x as i32 as f32 + 0.5) * 0.5, (y as i32 as f32 + 0.5) * 0.5, k + 1) * 0.85;
    p.halo[i] = put(c, 0.0);
}
/// Reads a level between its points.
#[inline(always)]
fn halo(w: &World, p: &Pix, x: f32, y: f32, k: u32) -> V3 {
    let (a, b, at) = level(w, k);
    let (fx, fy) = (x - 0.5, y - 0.5);
    let (ix, iy) = (ifloor(fx), ifloor(fy));
    let (tx, ty) = (fx - ix as f32, fy - iy as f32);
    let q = |ox: i32, oy: i32| get(p.halo[(at as i32 + (iy + oy).clamp(0, b - 1) * a + (ix + ox).clamp(0, a - 1)) as usize]).0;
    mix3(mix3(q(0, 0), q(1, 0), tx), mix3(q(0, 1), q(1, 1), tx), ty)
}

/// How far what a point of the finished picture shows is.
#[inline(always)]
fn distance(w: &World, p: &Pix, x: i32, y: i32) -> f32 {
    let (a, b) = ((x as u32 * w.live.w) / w.live.ow, (y as u32 * w.live.h) / w.live.oh);
    let z = f32::from_bits(p.seen[(w.live.count & 1) as usize][(b * w.live.w + a) as usize][0]);
    if z == 0.0 { 900.0 } else { z }
}
/// The picture as a lens sees it: what is nearer or farther than the one who talks goes soft, and hot air
/// trembles.
#[inline(always)]
fn lens(w: &World, p: &Pix, x: i32, y: i32) -> V3 {
    let f = &w.frame;
    let (wide, tall) = (w.live.ow as i32, w.live.oh as i32);
    let (mut x, mut y) = (x, y);
    let mut z = distance(w, p, x, y);
    if f.heat > 0.0 {
        let k = f.heat * smooth(7.0, 45.0, z) * tall as f32 * 0.0021;
        let (u, v) = (x as f32 / tall as f32, y as f32 / tall as f32);
        let a = gpu_sin(v * 46.0 + f.time * 5.1 + 2.0 * gpu_sin(u * 17.0 + f.time)) + 0.6 * gpu_sin(v * 97.0 - f.time * 7.3 + u * 31.0);
        x = (x + (a * k + 100.5) as i32 - 100).clamp(0, wide - 1);
        y = (y + (a * k * 0.5 + 100.5) as i32 - 100).clamp(0, tall - 1);
    }
    // Waves of force bend what is seen through them.
    if f.nshocks > 0 {
        let (u, v) = ((x as f32 + 0.5 - wide as f32 * 0.5) / tall as f32, (tall as f32 * 0.5 - y as f32 - 0.5) / tall as f32);
        let (mut ox, mut oy) = (0.0, 0.0);
        let mut k = 0;
        while k < f.nshocks && k < 4 {
            let s = f.shocks[k as usize];
            let (dx, dy) = (u - s[0], v - s[1]);
            let d = (dx * dx + dy * dy).sqrt();
            let e = (d - s[2]) / (0.035 + 0.30 * s[2]);
            if abs(e) < 1.0 {
                let b = (1.0 - e * e) * (1.0 - e * e) * s[3] / (d + 0.01);
                ox -= dx * b;
                oy += dy * b;
            }
            k += 1;
        }
        x = (x + (ox * tall as f32 + 1000.5) as i32 - 1000).clamp(0, wide - 1);
        y = (y + (oy * tall as f32 + 1000.5) as i32 - 1000).clamp(0, tall - 1);
    }
    let most = f.blur * tall as f32 * 0.0105;
    if (f.rush > 0.0 || f.split > 0.0) && most <= 0.5 {
        return rushed(w, p, x, y);
    }
    let soft = |z: f32| most * sat((abs(1.0 - f.blur_at / z) - 0.16) * 1.35);
    let mut n = 1;
    let mut mine = 0.0;
    if most > 0.5 {
        z = distance(w, p, x, y);
        mine = soft(z);
        if mine > 0.6 {
            n = if w.live.thrift != 0 { 9 } else { 24 };
        }
    }
    let (mut c, mut sum) = (ZERO, 0.0);
    let mut i = 0;
    while i < n {
        let r = (i as f32 / n as f32).sqrt() * mine;
        let a = i as f32 * 2.39996;
        let (px, py) = ((x + (gpu_cos(a) * r + 100.5) as i32 - 100).clamp(0, wide - 1), (y + (gpu_sin(a) * r + 100.5) as i32 - 100).clamp(0, tall - 1));
        let mut k = 1.0;
        if i > 0 {
            // What is sharp does not bleed into what is soft behind it.
            let q = distance(w, p, px, py);
            k = if q > z - 0.6 { 1.0 } else { sat(soft(q) - r + 1.0) };
        }
        let q = finished(w, p, px, py);
        // Lights bloom into little discs.
        k *= 1.0 + min(max(q.x, max(q.y, q.z)), 4.0) * 0.8;
        c = c + q * k;
        sum += k;
        i += 1;
    }
    c * (1.0 / sum)
}

/// What is seen a share of the way from a point to the middle.
#[inline(always)]
fn toward(w: &World, p: &Pix, x: i32, y: i32, dx: f32, dy: f32, k: f32) -> V3 {
    finished(w, p, (x + (1000.5 - dx * k) as i32 - 1000).clamp(0, w.live.ow as i32 - 1), (y + (1000.5 - dy * k) as i32 - 1000).clamp(0, w.live.oh as i32 - 1))
}
/// The edges of the picture rush by, or its colors come apart.
fn rushed(w: &World, p: &Pix, x: i32, y: i32) -> V3 {
    let f = &w.frame;
    let (wide, tall) = (w.live.ow as i32, w.live.oh as i32);
    let high = tall as f32;
    let (dx, dy) = (x as f32 + 0.5 - wide as f32 * 0.5 - f.rush_x * high, y as f32 + 0.5 - high * 0.5 + f.rush_y * high);
    let out = (dx * dx + dy * dy).sqrt() / high;
    // Nothing moves in the middle, where one looks.
    let far = smooth(0.20, 0.85, out);
    let (n, reach) = (if w.live.thrift != 0 { 5 } else { 9 }, f.rush * 0.16 * far);
    let part = f.split * 0.016 * (0.25 + far);
    if reach * high * out < 0.7 && part * high * out < 0.5 {
        return finished(w, p, x, y);
    }
    let (jitter, _) = dice(x as u32, y as u32, w.live.count, 23);
    let (mut c, mut sum) = (ZERO, 0.0);
    let mut i = 0;
    while i < n {
        let t = (i as f32 + jitter) / n as f32;
        let k = 1.0 - 0.5 * t;
        // Red comes from farther out than blue.
        let q = toward(w, p, x, y, dx, dy, reach * t);
        let q = if part > 0.0 { v3(toward(w, p, x, y, dx, dy, reach * t - part).x, q.y, toward(w, p, x, y, dx, dy, reach * t + part).z) } else { q };
        c = c + q * k;
        sum += k;
        i += 1;
    }
    c * (1.0 / sum)
}

/// Last: from light to the colors of a screen.
pub fn develop(w: &World, p: &mut Pix, x: u32, y: u32) {
    let f = &w.frame;
    let (wide, tall) = (w.live.ow as i32 as f32, w.live.oh as i32 as f32);
    let i = (y * w.live.ow + x) as usize;
    let mut c = lens(w, p, x as i32, y as i32);
    if w.live.mode < 2 {
        c = c + halo(w, p, (x as i32 as f32 + 0.5) * 0.5, (y as i32 as f32 + 0.5) * 0.5, 0) * 0.15;
        if f.flare > 0.01 {
            // Lights draw streaks across the glass.
            let (a, b, at) = level(w, 2);
            let (px, py) = (x as i32 as f32 * 0.125, y as i32 as f32 * 0.125 - 0.5);
            let iy = ifloor(py);
            let ty = py - iy as f32;
            let mut s = ZERO;
            let mut n = -8;
            while n <= 8 {
                let far = n as f32 * a as f32 * 0.046;
                let k = 1.0 - abs(n as f32) / 9.0;
                let ix = (px + far) as i32;
                if ix >= 0 && ix < a {
                    let q = mix3(get(p.halo[(at as i32 + iy.clamp(0, b - 1) * a + ix) as usize]).0, get(p.halo[(at as i32 + (iy + 1).clamp(0, b - 1) * a + ix) as usize]).0, ty);
                    s = s + q * (k * k);
                }
                n += 1;
            }
            c = c + v3(s.x * 0.55, s.y * 0.80, s.z * 1.15) * (f.flare * 0.030);
        }
    }
    c = c * f.expose;
    let (vx, vy) = ((x as i32 as f32 + 0.5) / wide * 2.0 - 1.0, (y as i32 as f32 + 0.5) / tall * 2.0 - 1.0);
    let dim = 1.0 - f.vignette * 0.62 * smooth(0.7, 2.0, vx * vx + vy * vy);
    // What is too bright for a screen turns pale instead of being cut off.
    let l = max(c.x, max(c.y, c.z));
    let c = mix3(c, ONE * l, sat((l - 1.0) * 0.16) * 0.7);
    let shoulder = |v: f32| {
        let v = v.sqrt();
        if v < 0.66 { v } else { 0.66 + 0.34 * (1.0 - exp_neg((v - 0.66) * 2.3)) }
    };
    let c = v3(shoulder(c.x), shoulder(c.y), shoulder(c.z));
    // A little more contrast, and color where it is quiet.
    let l = luma(c);
    let c = mix3(ONE * l, c, 1.16);
    let c = v3(grade(c.x), grade(c.y), grade(c.z)) * dim;
    let c = mix3(c, f.fade, f.fade_by);
    let line = if w.live.wipe > 0.0 && w.live.wipe < 1.0 && abs(x as i32 as f32 + 0.5 - w.live.wipe * wide) < 1.0 { 1.0 } else { 0.0 };
    let c = mix3(c, ONE, line * 0.8);
    let (g, _) = dice(x, y, w.live.count, 11);
    p.show[i] = pack(c + ONE * ((g - 0.5) * (1.0 / 255.0))) | 0xff000000;
}
#[inline(always)]
fn grade(v: f32) -> f32 {
    let v = sat(v);
    mix(v, v * v * (3.0 - 2.0 * v), 0.16)
}

/// Reads the finished picture between its points, along a curve that keeps edges crisp.
pub fn show(w: &World, p: &Pix, x: f32, y: f32) -> u32 {
    let (wide, tall) = (w.live.ow as i32, w.live.oh as i32);
    let (fx, fy) = (x - 0.5, y - 0.5);
    let (ix, iy) = (ifloor(fx), ifloor(fy));
    let (wx, wy) = (curve(fx - ix as f32), curve(fy - iy as f32));
    let (mut c, mut lo, mut hi) = (ZERO, ONE, ZERO);
    let mut b = 0;
    while b < 4 {
        let py = (iy + b - 1).clamp(0, tall - 1);
        let ky = pick4(wy, b);
        let mut a = 0;
        while a < 4 {
            let px = (ix + a - 1).clamp(0, wide - 1);
            let q = unpack(p.show[(py * wide + px) as usize]);
            c = c + q * (ky * pick4(wx, a));
            if (a == 1 || a == 2) && (b == 1 || b == 2) {
                lo = v3(min(lo.x, q.x), min(lo.y, q.y), min(lo.z, q.z));
                hi = v3(max(hi.x, q.x), max(hi.y, q.y), max(hi.z, q.z));
            }
            a += 1;
        }
        b += 1;
    }
    // A hint of the curve's overshoot is what looks sharp; more of it would ring.
    let e = (hi - lo) * 0.12;
    pack(v3(clamp(c.x, lo.x - e.x, hi.x + e.x), clamp(c.y, lo.y - e.y, hi.y + e.y), clamp(c.z, lo.z - e.z, hi.z + e.z)))
}

pub fn probe(w: &World, p: &mut Pix, x: u32, y: u32) {
    let d = ray(w, x as i32 as f32 + 0.5, y as i32 as f32 + 0.5).norm();
    let h = find(w, w.live.eye.cam, d, 400.0, true);
    let c = glance(w, w.live.eye.cam, d, &h, false);
    p.show[(y * w.live.w + x) as usize] = pack(v3(c.x.sqrt(), c.y.sqrt(), c.z.sqrt())) | 0xff000000;
}
