//! Small vector math, value noise and cheap trigonometry.

use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy)]
#[repr(C)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[inline(always)]
pub fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}

pub const ZERO: V3 = V3 { x: 0.0, y: 0.0, z: 0.0 };
pub const UP: V3 = V3 { x: 0.0, y: 1.0, z: 0.0 };
pub const ONE: V3 = V3 { x: 1.0, y: 1.0, z: 1.0 };
pub const PI: f32 = 3.14159265;
pub const TAU: f32 = 6.2831853;

impl Add for V3 {
    type Output = V3;
    #[inline(always)]
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for V3 {
    type Output = V3;
    #[inline(always)]
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f32> for V3 {
    type Output = V3;
    #[inline(always)]
    fn mul(self, k: f32) -> V3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
}
impl Mul<V3> for V3 {
    type Output = V3;
    #[inline(always)]
    fn mul(self, o: V3) -> V3 {
        v3(self.x * o.x, self.y * o.y, self.z * o.z)
    }
}
impl Neg for V3 {
    type Output = V3;
    #[inline(always)]
    fn neg(self) -> V3 {
        v3(-self.x, -self.y, -self.z)
    }
}

impl V3 {
    #[inline(always)]
    pub fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    #[inline(always)]
    pub fn cross(self, o: V3) -> V3 {
        v3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    #[inline(always)]
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    #[inline(always)]
    pub fn norm(self) -> V3 {
        self * (1.0 / (self.dot(self) + 1e-12).sqrt())
    }
    /// The horizontal length.
    #[inline(always)]
    pub fn flat(self) -> f32 {
        (self.x * self.x + self.z * self.z).sqrt()
    }
    /// The way it leads over the ground, one long.
    pub fn flat_dir(self) -> V3 {
        let l = max(self.flat(), 1e-4);
        v3(self.x / l, 0.0, self.z / l)
    }
}

#[inline(always)]
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
#[inline(always)]
pub fn mix3(a: V3, b: V3, t: f32) -> V3 {
    a + (b - a) * t
}
#[inline(always)]
pub fn clamp(x: f32, a: f32, b: f32) -> f32 {
    if x < a {
        a
    } else if x > b {
        b
    } else {
        x
    }
}
#[inline(always)]
pub fn sat(x: f32) -> f32 {
    clamp(x, 0.0, 1.0)
}
#[inline(always)]
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = sat((x - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}
#[inline(always)]
pub fn abs(x: f32) -> f32 {
    if x < 0.0 { -x } else { x }
}
#[inline(always)]
pub fn min(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}
#[inline(always)]
pub fn max(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}
/// Moves `a` towards `b` at `rate` per second, whatever the frame rate.
#[inline(always)]
pub fn ease(a: f32, b: f32, rate: f32, dt: f32) -> f32 {
    a + (b - a) * (1.0 - exp_neg(rate * dt))
}
#[inline(always)]
pub fn ease3(a: V3, b: V3, rate: f32, dt: f32) -> V3 {
    a + (b - a) * (1.0 - exp_neg(rate * dt))
}

/// `e^-x` for `x >= 0`, within about one percent.
#[inline(always)]
pub fn exp_neg(x: f32) -> f32 {
    let t = 1.0 + x * (0.125 + x * (0.0078125 + x * 0.00032552));
    let t = t * t;
    let t = t * t;
    1.0 / (t * t)
}

#[inline(always)]
pub fn ifloor(x: f32) -> i32 {
    x.floor() as i32
}
#[inline(always)]
pub fn fract(x: f32) -> f32 {
    x - x.floor()
}

#[inline(always)]
pub fn sin(x: f32) -> f32 {
    let t = x * (1.0 / TAU);
    let t = t - (t + 0.5).floor();
    let y = 16.0 * t * (0.5 - abs(t));
    // One refinement of the parabola.
    y * (0.775 + 0.225 * abs(y))
}
#[inline(always)]
pub fn cos(x: f32) -> f32 {
    sin(x + 0.5 * PI)
}
/// The angle of `(x, y)`, in radians.
pub fn atan2(y: f32, x: f32) -> f32 {
    let (ax, ay) = (abs(x), abs(y));
    let big = max(ax, ay) + 1e-12;
    let a = min(ax, ay) / big;
    let s = a * a;
    let mut r = ((-0.0464964749 * s + 0.15931422) * s - 0.327622764) * s * a + a;
    if ay > ax {
        r = 0.5 * PI - r;
    }
    if x < 0.0 {
        r = PI - r;
    }
    if y < 0.0 { -r } else { r }
}
/// The signed difference of two angles, within half a turn.
pub fn turn(from: f32, to: f32) -> f32 {
    let t = (to - from) * (1.0 / TAU);
    (t - (t + 0.5).floor()) * TAU
}

#[inline(always)]
pub fn hash2(x: i32, y: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E3779B1) ^ (y as u32).wrapping_mul(0x85EBCA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B3C6D);
    h ^= h >> 13;
    h = h.wrapping_mul(0x297A2D39);
    h ^ (h >> 16)
}
#[inline(always)]
pub fn unit(h: u32) -> f32 {
    (h >> 8) as f32 * (1.0 / 16777216.0)
}

/// A stream of repeatable random numbers.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Rng {
    pub s: u32,
}
impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng { s: seed.wrapping_mul(0x9E3779B1) | 1 }
    }
    #[inline]
    pub fn next(&mut self) -> u32 {
        self.s ^= self.s << 13;
        self.s ^= self.s >> 17;
        self.s ^= self.s << 5;
        self.s.wrapping_mul(0x2545F491)
    }
    #[inline]
    pub fn f(&mut self) -> f32 {
        unit(self.next())
    }
    #[inline]
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

/// Smooth value noise in 0..1.
pub fn noise2(x: f32, y: f32) -> f32 {
    let (xi, yi) = (ifloor(x), ifloor(y));
    let (fx, fy) = (x - xi as f32, y - yi as f32);
    let (u, v) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let a = unit(hash2(xi, yi));
    let b = unit(hash2(xi + 1, yi));
    let c = unit(hash2(xi, yi + 1));
    let d = unit(hash2(xi + 1, yi + 1));
    mix(mix(a, b, u), mix(c, d, u), v)
}
pub fn fbm(x: f32, y: f32, octaves: i32) -> f32 {
    let (mut s, mut a, mut n) = (0.0, 0.5, 0.0);
    let (mut x, mut y) = (x, y);
    for _ in 0..octaves {
        s += a * noise2(x, y);
        n += a;
        a *= 0.5;
        x = x * 2.03 + 17.1;
        y = y * 2.03 + 9.7;
    }
    s / n
}

/// Three axes and a position: `p.x * x + p.y * y + p.z * z + t`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct M34 {
    pub x: V3,
    pub y: V3,
    pub z: V3,
    pub t: V3,
}
pub const IDENT: M34 = M34 {
    x: V3 { x: 1.0, y: 0.0, z: 0.0 },
    y: V3 { x: 0.0, y: 1.0, z: 0.0 },
    z: V3 { x: 0.0, y: 0.0, z: 1.0 },
    t: ZERO,
};
impl M34 {
    #[inline(always)]
    pub fn point(&self, p: V3) -> V3 {
        self.x * p.x + self.y * p.y + self.z * p.z + self.t
    }
    #[inline(always)]
    pub fn dir(&self, p: V3) -> V3 {
        self.x * p.x + self.y * p.y + self.z * p.z
    }
    /// `self` after `o`.
    pub fn then(&self, o: &M34) -> M34 {
        M34 { x: self.dir(o.x), y: self.dir(o.y), z: self.dir(o.z), t: self.point(o.t) }
    }
    pub fn at(t: V3) -> M34 {
        M34 { t, ..IDENT }
    }
    /// A turn about the vertical, then a move.
    pub fn yaw(a: f32, t: V3) -> M34 {
        let (s, c) = (sin(a), cos(a));
        M34 { x: v3(c, 0.0, -s), y: UP, z: v3(s, 0.0, c), t }
    }
    pub fn pitch(a: f32) -> M34 {
        let (s, c) = (sin(a), cos(a));
        M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, c, s), z: v3(0.0, -s, c), t: ZERO }
    }
    pub fn roll(a: f32) -> M34 {
        let (s, c) = (sin(a), cos(a));
        M34 { x: v3(c, s, 0.0), y: v3(-s, c, 0.0), z: v3(0.0, 0.0, 1.0), t: ZERO }
    }
    pub fn scaled(&self, s: V3) -> M34 {
        M34 { x: self.x * s.x, y: self.y * s.y, z: self.z * s.z, t: self.t }
    }
    pub fn moved(&self, p: V3) -> M34 {
        M34 { t: self.point(p), ..*self }
    }
}

#[inline(always)]
pub fn rgb(r: u32, g: u32, b: u32) -> u32 {
    r | (g << 8) | (b << 16)
}
/// A color as `0xRRGGBB`.
#[inline(always)]
pub fn hex(c: u32) -> u32 {
    rgb(c >> 16 & 255, c >> 8 & 255, c & 255)
}
#[inline(always)]
pub fn unpack(c: u32) -> V3 {
    let k = 1.0 / 255.0;
    v3((c & 255) as i32 as f32 * k, (c >> 8 & 255) as i32 as f32 * k, (c >> 16 & 255) as i32 as f32 * k)
}
#[inline(always)]
pub fn pack(c: V3) -> u32 {
    let r = clamp(c.x * 255.0 + 0.5, 0.0, 255.0) as i32 as u32;
    let g = clamp(c.y * 255.0 + 0.5, 0.0, 255.0) as i32 as u32;
    let b = clamp(c.z * 255.0 + 0.5, 0.0, 255.0) as i32 as u32;
    r | (g << 8) | (b << 16)
}
/// `0xRRGGBB` as a vector.
pub fn color(c: u32) -> V3 {
    unpack(hex(c))
}
pub fn mix_color(a: u32, b: u32, t: f32) -> u32 {
    pack(mix3(unpack(a), unpack(b), t))
}
