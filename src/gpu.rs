//! What a graphics card does by itself. The translator to WGSL puts its own instructions in place of
//! calls to these functions; the bodies here are what the processor runs, so that both can be compared.

use crate::math;
use std::cell::UnsafeCell;

macro_rules! same {
    ($($name:ident($($a:ident),*) = $e:expr;)*) => { $(#[inline(never)] pub fn $name($($a: f32),*) -> f32 { $e })* };
}
same! {
    gpu_sin(x) = math::sin(x);
    gpu_cos(x) = math::cos(x);
    gpu_exp2(x) = exp2(x);
    gpu_log2(x) = log2(x);
    gpu_pow(x, y) = if x <= 0.0 { 0.0 } else { exp2(y * log2(x)) };
    gpu_atan2(y, x) = math::atan2(y, x);
}

fn exp2(x: f32) -> f32 {
    let x = math::clamp(x, -126.0, 127.0);
    let i = x.floor();
    let t = x - i;
    let p = 1.0 + t * (0.6931472 + t * (0.2402265 + t * (0.0555041 + t * (0.0096181 + t * 0.0013333))));
    p * f32::from_bits(((i as i32 + 127) << 23) as u32)
}
fn log2(x: f32) -> f32 {
    let b = x.to_bits();
    let e = (b >> 23) as i32 - 127;
    let m = f32::from_bits(b & 0x7fffff | 0x3f800000);
    let t = (m - 1.0) / (m + 1.0);
    let q = t * t;
    e as f32 + t * (2.8853900 + q * (0.9618007 + q * (0.5768 + q * 0.4342)))
}

/// Two half floats in one number.
#[inline(never)]
pub fn gpu_half(a: f32, b: f32) -> u32 {
    half(a) | half(b) << 16
}
fn half(x: f32) -> u32 {
    let b = x.to_bits();
    let s = b >> 16 & 0x8000;
    let e = (b >> 23 & 255) as i32 - 112;
    if e <= 0 { s } else if e >= 31 { s | 0x7bff } else { s | (e as u32) << 10 | b >> 13 & 0x3ff }
}
fn full(h: u32) -> f32 {
    let e = h >> 10 & 31;
    if e == 0 { 0.0 } else { f32::from_bits((h & 0x8000) << 16 | (e + 112) << 23 | (h & 0x3ff) << 13) }
}
#[inline(never)]
pub fn gpu_half_a(h: u32) -> f32 {
    full(h & 0xffff)
}
#[inline(never)]
pub fn gpu_half_b(h: u32) -> f32 {
    full(h >> 16)
}

/// A stack for walking trees. A card keeps it in memory of its own.
struct Tree(UnsafeCell<[u32; 64]>);
unsafe impl Sync for Tree {}
static TREE: Tree = Tree(UnsafeCell::new([0; 64]));
#[inline(never)]
pub fn gpu_push(at: u32, v: u32) {
    unsafe { (*TREE.0.get())[(at & 63) as usize] = v }
}
#[inline(never)]
pub fn gpu_pop(at: u32) -> u32 {
    unsafe { (*TREE.0.get())[(at & 63) as usize] }
}

/// What the drawing passes left for a point: its color and material, normal, thing and texture place,
/// and one over its distance. On the processor there are no such passes.
#[inline(never)]
pub fn gpu_mark(n: u32, x: u32, y: u32) -> u32 {
    std::hint::black_box(n + x + y) & 0
}
#[inline(never)]
pub fn gpu_far(x: u32, y: u32) -> f32 {
    (std::hint::black_box(x + y) & 0) as i32 as f32
}
/// The light of sprites at a point: red, green, blue, and how much they cover.
#[inline(never)]
pub fn gpu_glow(n: u32, x: u32, y: u32) -> f32 {
    (std::hint::black_box(n + x + y) & 0) as i32 as f32
}
/// Hands a number on from a vertex to the points of its triangles.
#[inline(never)]
pub fn gpu_out(i: u32, v: f32) {
    std::hint::black_box((i, v));
}
