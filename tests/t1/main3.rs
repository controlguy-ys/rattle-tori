mod math;
use math::*;
/// The way to the sun, which never moves, so that shadows need drawing only once.
pub const SUN: V3 = V3 { x: -0.4313, y: 0.6470, z: -0.6287 };

pub const SHADOW: usize = 3072;
const SHADOW_CELL: f32 = 0.24;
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
pub const MIDDLE: V3 = V3 { x: 5.0, y: 10.0, z: 165.0 };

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


#[repr(C)]
pub struct T { pub out: [u32; 4096], pub m: M34, pub verts: [V3; 3], pub sh: Shadow }
#[inline(never)]
pub fn api_run(t: &mut T, seed: u32) {
    let mut r = Rng::new(seed);
    for k in 0..300 {
        t.m = M34::yaw(r.range(0.0, 6.0), MIDDLE + v3(r.range(-90.0, 90.0), r.range(-10.0, 10.0), r.range(-90.0, 90.0))).scaled(v3(1.3, 1.3, 1.3));
        for i in 0..3 { t.verts[i] = v3(r.range(-5.0, 5.0), r.range(-5.0, 5.0), r.range(-5.0, 5.0)); }
        let T { m, verts, sh, .. } = t;
        let p = |i: usize| m.point(verts[i]);
        if k == 0 { for i in 0..3 { let q = p(i); t.out[1100 + i * 3] = q.x.to_bits(); t.out[1101 + i * 3] = q.y.to_bits(); t.out[1102 + i * 3] = q.z.to_bits(); t.out[1110 + i * 3] = verts[i].x.to_bits(); t.out[1111 + i * 3] = verts[i].y.to_bits(); t.out[1112 + i * 3] = verts[i].z.to_bits(); } let q = [m.x.x, m.x.y, m.x.z, m.y.x, m.y.y, m.y.z, m.z.x, m.z.y, m.z.z, m.t.x, m.t.y, m.t.z]; for i in 0..12 { t.out[1120 + i] = q[i].to_bits(); } }
        if k % 2 == 0 { sh.fill(p(0), p(1), p(2)); } else { sh.fill(verts[0] + m.t, verts[1] + m.t, verts[2] + m.t); }
        if k == 0 { let mut n = 0; let mut o = 1000; for q in 1000..2000 { let row = q * SHADOW; for x in 0..SHADOW { if t.sh.near[row + x] != 0 { n += 1; if o + 3 < 4096 { t.out[o] = q as u32; t.out[o + 1] = x as u32; t.out[o + 2] = t.sh.near[row + x] as u32; o += 3; } } } } t.out[999] = n; }
        let mut s = 0u32;
        for q in 1000..2000 { let row = q * SHADOW; for v in &t.sh.near[row..row + SHADOW] { s = s.wrapping_mul(31).wrapping_add(*v as u32); } }
        t.out[k] = s;
    }
}
fn main() {
    let t: &mut T = unsafe { &mut *(std::alloc::alloc_zeroed(std::alloc::Layout::new::<T>()) as *mut T) };
    api_run(t, std::env::args().count() as u32);
    for v in &t.out[..1140] { println!("{}", v); }
}
