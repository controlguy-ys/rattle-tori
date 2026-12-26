#[repr(C)]
#[derive(Clone, Copy)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
impl core::ops::Add for V3 { type Output = V3; #[inline] fn add(self, o: V3) -> V3 { V3 { x: self.x + o.x, y: self.y + o.y, z: self.z + o.z } } }
static TABLE: [f32; 5] = [1.0, 2.5, 3.5, -4.0, 9.0];
pub struct World { pub px: [u32; 4096], pub h: [f32; 4096], pub n: usize, pub v: V3 }
#[inline(never)]
pub fn api_fill(w: &mut World, c: u32, k: f32) -> u32 {
    let mut s = 0u32;
    for i in 0..w.n {
        let x = i as f32 * 0.25 + k;
        w.h[i] = (x * x + TABLE[i % 5]).sqrt().floor();
        w.px[i] = c.wrapping_mul(i as u32) ^ (w.h[i] as i32 as u32);
        s = s.wrapping_add(w.px[i].rotate_left((i % 31) as u32));
    }
    let a = V3 { x: k, y: 1.0, z: w.h[3] };
    w.v = w.v + a + a;
    s
}
#[inline(never)]
pub fn api_misc(w: &mut World, sel: i32, x: f32) -> f32 {
    match sel { 0 => x.min(2.0), 1 => x.max(w.v.x), 2 => x.abs(), 3 => -x, 4 => (x as f64 * 1.5) as f32, 5 => (x as i32 / 3) as f32, 6 => (x as u8) as f32, 7 => ((x as i32) % 7) as f32, _ => w.v.y + w.v.z }
}
fn main() {
    let n = std::env::args().count();
    let mut w = Box::new(World { px: [0; 4096], h: [0.0; 4096], n: n * 4000, v: V3 { x: 0.0, y: 0.0, z: 0.0 } });
    let s = api_fill(&mut w, n as u32 * 77, n as f32 * 0.5);
    println!("{} {} {} {}", s, w.v.x, w.v.y, w.v.z);
    for i in 0..9 { println!("{}", api_misc(&mut w, i * n as i32, n as f32 * 17.75)); }
}
