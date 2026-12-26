mod math;
use math::*;
#[repr(C)]
pub struct T { pub out: [f32; 4096], pub n: usize }
impl T { fn put(&mut self, v: f32) { let n = self.n; self.out[n] = v; self.n = n + 1; } }
#[inline(never)]
pub fn api_run(t: &mut T, seed: u32) {
    let mut r = Rng::new(seed);
    t.n = 0;
    for _ in 0..40 {
        let a = v3(r.range(-9.0, 9.0), r.range(-9.0, 9.0), r.range(-9.0, 9.0));
        let b = v3(r.range(-9.0, 9.0), r.range(-9.0, 9.0), r.range(-9.0, 9.0));
        let s = SUNX; let q = UP.cross(s).norm(); let u = s.cross(q);
        t.put(q.x); t.put(q.y); t.put(q.z); t.put(u.x); t.put(u.y); t.put(u.z);
        t.put((a - b).dot(q)); t.put((a - b).dot(u)); t.put(a.cross(b).norm().y);
        let c = clamp(a.x * 4000.0 + 32768.0, 1.0, 65535.0) as i32 as u16; t.put(c as f32);
        t.put(smooth(1.22, 1.26, a.x)); t.put(sin(a.x)); t.put(atan2(a.x, a.y)); t.put(noise2(a.x, a.y)); t.put(exp_neg(abs(a.x)));
        t.put(mix3(a, b, 0.3).z); t.put(unpack(pack(v3(a.x * 0.1, a.y * 0.1, 0.4))).x); t.put(fract(a.x)); t.put(ifloor(a.x) as f32); t.put(turn(a.x, b.x));
        t.put(M34::yaw(a.x, b).point(a).x); t.put(M34::yaw(a.x, b).then(&M34::pitch(a.y)).point(a).z);
        let ring = a.flat(); let band = smooth(3.0, 3.5, ring) * (1.0 - smooth(6.0, 7.0, ring)) * if ring > 4.0 && ring < 5.0 { 0.25 } else { 1.0 };
        t.put(band); t.put(if a.x < 0.0 { band } else { a.y.max(a.z) }); t.put(a.y.min(2.0).powi(3));
    }
}
const SUNX: V3 = V3 { x: -0.4313, y: 0.6470, z: -0.6287 };
fn main() {
    let mut t = Box::new(T { out: [0.0; 4096], n: 0 });
    api_run(&mut t, std::env::args().count() as u32);
    for v in &t.out[..t.n] { println!("{}", v.to_bits()); }
}
