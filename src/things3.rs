//! Things of the third part, in the order of `models::id` from `THINGS3` to `ALL`.

use crate::math::*;
use crate::mesh::{Meshes, Pen, mat, pen};

/// A quarter turn.
const Q: f32 = 1.5707963;

// ---------------------------------------------------------------- shapes
// These stand in for the shapes of `Meshes`, which are made finer without regard to their size: things here
// have many small parts, and small parts need few corners.

/// How large the pen draws one meter, at most.
fn scale(p: &Pen) -> f32 {
    max(p.m.x.len(), max(p.m.y.len(), p.m.z.len()))
}
fn ball(m: &mut Meshes, p: &Pen, sides: u32, rows: u32) {
    let (fine, r) = (m.fine, scale(p));
    let (a, b) = if fine == 0 || r < 0.11 { (0, 0) } else if r < 0.4 { (3, 2) } else { (sides / 4 + 5, rows / 2 + 1) };
    m.fine = 0;
    m.ball(p, sides + a, rows + b);
    m.fine = fine;
}
fn lump(m: &mut Meshes, p: &Pen, sides: u32, rows: u32, rough: f32, freq: f32, seed: f32) {
    let (fine, r) = (m.fine, scale(p));
    let (a, b) = if fine == 0 || r < 0.3 || p.mat == mat::LEAF { (0, 0) } else { (sides / 4 + 3, rows / 3 + 1) };
    m.fine = 0;
    m.lump(p, sides + a, rows + b, rough, freq, seed);
    m.fine = fine;
}
fn torus(m: &mut Meshes, p: &Pen, big: f32, thin: f32, sides: u32, rows: u32) {
    let (fine, k) = (m.fine, scale(p));
    let a = if fine == 0 || big * k < 0.12 { 0 } else if big * k < 0.5 { 4 } else { sides / 4 + 6 };
    let b = if fine == 0 || thin * k < 0.05 { 0 } else { 3 };
    m.fine = 0;
    m.torus(p, big, thin, sides + a, rows + b);
    m.fine = fine;
}
/// A turned shape with a curve through the points of `profile`, which go from the bottom up.
fn lathe(m: &mut Meshes, p: &Pen, sides: u32, profile: &[[f32; 2]]) {
    let n = profile.len();
    let mut wide = 0.0;
    for q in profile {
        wide = max(wide, q[0] * max(p.m.x.len(), p.m.z.len()));
    }
    if m.fine == 0 || sides < 5 {
        return m.lathe(p, sides, profile);
    }
    let sides = sides + if wide < 0.12 { 0 } else if wide < 0.5 { 4 } else if sides < 18 { sides / 4 + 5 } else { sides / 4 + 2 };
    let steps = if n < 3 || wide < 0.06 { 1 } else if wide < 0.8 || n > 5 { 2 } else { 3 };
    let at = |k: i32| {
        // Beyond its ends the curve keeps bending as it did.
        if k < 0 {
            [2.0 * profile[0][0] - profile[1][0], 2.0 * profile[0][1] - profile[1][1]]
        } else if k >= n as i32 {
            [2.0 * profile[n - 1][0] - profile[n - 2][0], 2.0 * profile[n - 1][1] - profile[n - 2][1]]
        } else {
            profile[k as usize]
        }
    };
    let slope = |k: i32| {
        let (a, b, c) = (at(k - 1), at(k), at(k + 1));
        let (mut x, mut y) = (c[0] - a[0], c[1] - a[1]);
        if n > 2 && (k == 0 || k == n as i32 - 1) {
            let o = if k == 0 { at(2) } else { at(k - 2) };
            let i = if k == 0 { c } else { a };
            let s = if k == 0 { 1.0 } else { -1.0 };
            let (q, w) = ([(i[0] - b[0]) * s, (i[1] - b[1]) * s], [(o[0] - b[0]) * s, (o[1] - b[1]) * s]);
            let (l, j) = ((q[0] * q[0] + q[1] * q[1]).sqrt() + 1e-9, (w[0] * w[0] + w[1] * w[1]).sqrt() + 1e-9);
            (x, y) = (2.0 * q[0] / l - w[0] / j, 2.0 * q[1] / l - w[1] / j);
        }
        let l = (x * x + y * y).sqrt() + 1e-9;
        [x / l, y / l]
    };
    let first = m.nv as u32;
    let rows = (n as u32 - 1) * steps + 1;
    for r in 0..rows {
        let k = min((r / steps) as f32, n as f32 - 2.0) as i32;
        let t = (r - k as u32 * steps) as f32 / steps as f32;
        let (a, b, q, w) = (at(k), at(k + 1), slope(k), slope(k + 1));
        let long = ((b[0] - a[0]) * (b[0] - a[0]) + (b[1] - a[1]) * (b[1] - a[1])).sqrt();
        let (t2, t3) = (t * t, t * t * t);
        let (mut o, mut d) = ([0.0f32; 2], [0.0f32; 2]);
        for i in 0..2 {
            o[i] = (2.0 * t3 - 3.0 * t2 + 1.0) * a[i] + (t3 - 2.0 * t2 + t) * q[i] * long + (3.0 * t2 - 2.0 * t3) * b[i] + (t3 - t2) * w[i] * long;
            d[i] = (6.0 * t2 - 6.0 * t) * a[i] + (3.0 * t2 - 4.0 * t + 1.0) * q[i] * long + (6.0 * t - 6.0 * t2) * b[i] + (3.0 * t2 - 2.0 * t) * w[i] * long;
        }
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt() + 1e-9;
        let o0 = max(o[0], 0.0);
        for c in 0..sides + 1 {
            let u = c as f32 / sides as f32;
            let (sn, cs) = (sin(u * TAU), cos(u * TAU));
            m.vert(p, v3(sn * o0, o[1], cs * o0), v3(sn * d[1] / l, -d[0] / l, cs * d[1] / l), u, r as f32 / (rows - 1) as f32, p.c);
        }
    }
    m.grid(first, rows, sides + 1);
}

/// A box of the given half sizes whose edges are rounded by `r`.
fn soft(m: &mut Meshes, p: &Pen, a: f32, b: f32, c: f32, r: f32) {
    let r = min(r, min(a, min(b, c)));
    let k = if m.fine != 0 && r * scale(p) > 0.045 { 2u32 } else { 1 };
    let (half, cols) = (k + 1, 4 * (k + 1) + 1);
    let first = m.nv as u32;
    for i in 0..2 * half {
        let top = i >= half;
        let e = (i % half) as f32 / k as f32 * Q - if top { 0.0 } else { Q };
        let (y, ring) = (sin(e), cos(e));
        for j in 0..cols {
            let q = j / half % 4;
            let t = (q as f32 + (j % half) as f32 / k as f32) * Q;
            let n = v3(sin(t) * ring, y, cos(t) * ring);
            let sx = if q < 2 { 1.0 } else { -1.0 };
            let sz = if q == 0 || q == 3 { 1.0 } else { -1.0 };
            let sy = if top { 1.0 } else { -1.0 };
            m.vert(p, v3(sx * (a - r) + n.x * r, sy * (b - r) + n.y * r, sz * (c - r) + n.z * r), n, j as f32 / cols as f32, i as f32, p.c);
        }
    }
    m.grid(first, 2 * half, cols);
    let up = first + (2 * half - 1) * cols;
    m.tri(up, up + half, up + 2 * half);
    m.tri(up, up + 2 * half, up + 3 * half);
    m.tri(first, first + 2 * half, first + half);
    m.tri(first, first + 3 * half, first + 2 * half);
}
fn block(m: &mut Meshes, p: &Pen, x: f32, y: f32, z: f32, a: f32, b: f32, c: f32) {
    let r = min(a, min(b, c)) * 0.45;
    soft(m, &p.at(x, y, z), a, b, c, r);
}
/// A surface over the unit square, seen from where `u` runs to the right and `v` up. Its colors are packed ones.
fn sheet(m: &mut Meshes, p: &Pen, cols: u32, rows: u32, at: impl Fn(f32, f32) -> V3, ink: impl Fn(f32, f32) -> u32) {
    let first = m.nv as u32;
    let e = 0.002;
    for r in 0..rows + 1 {
        for c in 0..cols + 1 {
            let (u, v) = (c as f32 / cols as f32, r as f32 / rows as f32);
            let (a, b) = (clamp(u, 0.006, 0.994), clamp(v, 0.006, 0.994));
            let n = (at(a + e, b) - at(a - e, b)).cross(at(a, b + e) - at(a, b - e));
            m.vert(p, at(u, v), n * (1.0 / (n.len() + 1e-12)), u, v, ink(u, v));
        }
    }
    m.grid(first, rows + 1, cols + 1);
}
/// A cord with round ends through points of x, y, z and radius.
fn cord(m: &mut Meshes, p: &Pen, sides: u32, way: &[[f32; 4]]) {
    let n = way.len();
    let mut wide = 0.0;
    for q in way {
        wide = max(wide, q[3] * scale(p));
    }
    let sides = if m.fine != 0 && wide > 0.04 { sides + sides / 2 } else { sides };
    // Ways of many points are smooth already.
    let steps = if n < 3 { 1 } else if n > 12 { if wide > 0.2 { 2 } else { 1 } } else if m.fine != 0 && wide > 0.03 { 3 } else { 2 };
    let at = |s: f32| {
        let k = clamp(s.floor(), 0.0, (n - 2) as f32) as usize;
        let t = s - k as f32;
        let (b, c) = (way[k], way[k + 1]);
        let a = if k > 0 { way[k - 1] } else { b };
        let d = if k + 2 < n { way[k + 2] } else { c };
        let mut o = [0.0f32; 4];
        for i in 0..4 {
            let (q, w) = if n < 3 { (c[i] - b[i], c[i] - b[i]) } else { ((c[i] - a[i]) * if k > 0 { 0.5 } else { 1.0 }, (d[i] - b[i]) * if k + 2 < n { 0.5 } else { 1.0 }) };
            let (t2, t3) = (t * t, t * t * t);
            o[i] = (2.0 * t3 - 3.0 * t2 + 1.0) * b[i] + (t3 - 2.0 * t2 + t) * q + (3.0 * t2 - 2.0 * t3) * c[i] + (t3 - t2) * w;
        }
        o
    };
    let first = m.nv as u32;
    let count = (n as u32 - 1) * steps;
    let mut side = ZERO;
    let mut rows = 0;
    for r in 0..count + 5 {
        // Two rows at either end round it off.
        let row = clamp(r as f32 - 2.0, 0.0, count as f32);
        let s = row / steps as f32;
        let (a, b) = (at(max(s - 0.05, 0.0)), at(min(s + 0.05, (n - 1) as f32)));
        let ahead = v3(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        let long = ahead.len() + 1e-9;
        let t = ahead * (1.0 / long);
        if r == 0 {
            side = if abs(t.y) > 0.9 { v3(1.0, 0.0, 0.0) } else { UP };
        }
        side = (side - t * side.dot(t)).norm();
        let over = t.cross(side);
        let o = at(s);
        let (mut lift, mut wide) = (0.0, 1.0);
        if r < 2 {
            (lift, wide) = if r == 0 { (-0.75, 0.0) } else { (-0.52, 0.72) };
        } else if r > count + 2 {
            (lift, wide) = if r == count + 4 { (0.75, 0.0) } else { (0.52, 0.72) };
        }
        let rad = max(o[3], 0.0);
        let mid = v3(o[0], o[1], o[2]) + t * (lift * rad);
        let slope = clamp((a[3] - b[3]) / long, -1.5, 1.5);
        for c in 0..sides + 1 {
            let q = c as f32 / sides as f32 * TAU;
            let out = side * cos(q) + over * sin(q);
            let face = if lift == 0.0 { (out + t * slope).norm() } else { (out * wide + t * (lift * 1.2)).norm() };
            m.vert(p, mid + out * (rad * wide), face, c as f32 / sides as f32, row / count as f32, p.c);
        }
        rows += 1;
    }
    m.grid(first, rows, sides + 1);
}
/// A pen at `a` whose upright axis points to `b`.
fn toward(p: &Pen, a: V3, b: V3) -> Pen {
    let y = (b - a).norm();
    let x = if abs(y.z) > 0.95 { UP.cross(y) } else { y.cross(v3(0.0, 0.0, 1.0)) }.norm();
    Pen { m: p.m.then(&M34 { x, y, z: x.cross(y), t: a }), ..*p }
}
/// A petal, leaf or blade: it starts at the origin, `open` from upright towards +z, and bends by `curl` along its way.
/// `size` holds its length, half its width, and where it is widest.
fn petal(m: &mut Meshes, p: &Pen, rows: u32, size: [f32; 3], bend: [f32; 3], low: u32, high: u32) {
    let ([len, wide, peak], [open, curl, cup]) = (size, bend);
    let curl = if abs(curl) < 0.01 { 0.01 } else { curl };
    sheet(m, p, 4, rows, |u, v| {
        let a = open + curl * v;
        let k = len / curl;
        let (out, up) = (k * (cos(open) - cos(a)), k * (sin(a) - sin(open)));
        let s = max(sin(PI * v * (1.0 + (0.5 - peak) / (peak * (1.0 - peak)) * (1.0 - v))), 0.0);
        let w = wide * (0.5 * (s + s.sqrt()) + 0.16 * (1.0 - v));
        let x = u * 2.0 - 1.0;
        let c = cup * w * x * x;
        v3(-x * w, up + c * sin(a), out - c * cos(a))
    }, |_, v| mix_color(hex(low), hex(high), v));
}
/// A flat plump shape: `rim` gives its outline for one turn to the left, seen from +z.
fn plump(m: &mut Meshes, p: &Pen, cols: u32, rows: u32, thick: f32, rim: impl Fn(f32) -> [f32; 2]) {
    sheet(m, p, cols, rows, |u, v| {
        let e = (v - 0.5) * PI;
        let (o, c) = (rim(u), cos(e));
        let c = max(c, 0.0).sqrt();
        v3(o[0] * c, o[1] * c, sin(e) * thick)
    }, |_, _| p.c);
}
/// A pen that lies on a surface as `sheet` takes it, a little above, and looks out along its z.
fn sewn(p: &Pen, u: f32, v: f32, off: f32, at: impl Fn(f32, f32) -> V3) -> Pen {
    let (o, x) = (at(u, v), (at(u + 0.004, v) - at(u - 0.004, v)).norm());
    let z = x.cross(at(u, v + 0.004) - at(u, v - 0.004)).norm();
    Pen { m: p.m.then(&M34 { x, y: z.cross(x), z, t: o + z * off }), ..*p }
}
/// The outline of a star with `n` points.
fn star(u: f32, n: f32, big: f32, small: f32) -> [f32; 2] {
    let s = fract(u) * n * 2.0;
    let k = s.floor();
    let tip = |k: f32| {
        let r = if (k as i32) & 1 == 0 { big } else { small };
        let a = k / (n * 2.0) * TAU;
        [-sin(a) * r, cos(a) * r]
    };
    let (a, b) = (tip(k), tip(k + 1.0));
    [mix(a[0], b[0], s - k), mix(a[1], b[1], s - k)]
}
/// The outline of a heart, about two wide.
fn heart(u: f32) -> [f32; 2] {
    let t = u * TAU;
    let s = sin(t);
    [-s * s * s, (13.0 * cos(t) - 5.0 * cos(2.0 * t) - 2.0 * cos(3.0 * t) - cos(4.0 * t)) / 17.0 + 0.12]
}
/// The colors of a sunset, from lilac at 0 to honey at 1.
fn dusk(t: f32) -> u32 {
    let c = [0x8a78c8, 0xc77ab8, 0xf0808a, 0xff8f5a, 0xffc060, 0xffe29a];
    let s = sat(t) * 4.999;
    let k = s as usize;
    mix_color(hex(c[k]), hex(c[k + 1]), s - k as f32)
}
/// Skin around where `f` is below zero, in cells as wide as `step`: for bodies that grow together smoothly.
fn melt(m: &mut Meshes, p: &Pen, lo: V3, hi: V3, step: f32, f: impl Fn(V3) -> f32) {
    let n = [((hi.x - lo.x) / step) as usize + 2, ((hi.y - lo.y) / step) as usize + 2, ((hi.z - lo.z) / step) as usize + 2];
    let far = [1, n[0], n[0] * n[1]];
    let spot = |i: usize, j: usize, k: usize| lo + v3(i as f32, j as f32, k as f32) * step;
    for k in 0..n[2] {
        for j in 0..n[1] {
            for i in 0..n[0] {
                m.sums[i + far[1] * j + far[2] * k] = v3(f(spot(i, j, k)), 0.0, 0.0);
            }
        }
    }
    let axes = [v3(1.0, 0.0, 0.0), UP, v3(0.0, 0.0, 1.0)];
    for k in 0..n[2] - 1 {
        for j in 0..n[1] - 1 {
            for i in 0..n[0] - 1 {
                let here = i + far[1] * j + far[2] * k;
                let (mut sum, mut count) = (ZERO, 0.0);
                for a in 0..3 {
                    let (b, c) = ((a + 1) % 3, (a + 2) % 3);
                    for q in 0..4 {
                        let (s, t) = (q & 1, q >> 1);
                        let c0 = here + far[b] * s + far[c] * t;
                        let (d0, d1) = (m.sums[c0].x, m.sums[c0 + far[a]].x);
                        if (d0 < 0.0) != (d1 < 0.0) {
                            sum = sum + axes[a] * (d0 / (d0 - d1)) + axes[b] * s as f32 + axes[c] * t as f32;
                            count += 1.0;
                        }
                    }
                }
                if count > 0.0 {
                    let mut at = spot(i, j, k) + sum * (step / count);
                    let e = step * 0.12;
                    let grad = |q: V3| v3(f(q + axes[0] * e) - f(q - axes[0] * e), f(q + UP * e) - f(q - UP * e), f(q + axes[2] * e) - f(q - axes[2] * e)) * (0.5 / e);
                    for _ in 0..2 {
                        let g = grad(at);
                        let way = g * (f(at) / max(g.dot(g), 0.05));
                        let l = way.len();
                        at = at - way * min(1.0, step * 0.6 / (l + 1e-9));
                    }
                    let id = m.vert(p, at, grad(at).norm(), 0.0, 0.0, p.c);
                    m.sums[here].y = id as f32;
                }
            }
        }
    }
    for k in 1..n[2] - 1 {
        for j in 1..n[1] - 1 {
            for i in 1..n[0] - 1 {
                let here = i + far[1] * j + far[2] * k;
                for a in 0..3 {
                    let (d0, d1) = (m.sums[here].x, m.sums[here + far[a]].x);
                    if (d0 < 0.0) != (d1 < 0.0) {
                        let (b, c) = (far[(a + 1) % 3], far[(a + 2) % 3]);
                        let id = |q: usize| m.sums[q].y as u32;
                        let (q0, q1, q2, q3) = (id(here - b - c), id(here - c), id(here), id(here - b));
                        if d0 < 0.0 {
                            m.tri(q0, q1, q2);
                            m.tri(q0, q2, q3);
                        } else {
                            m.tri(q0, q2, q1);
                            m.tri(q0, q3, q2);
                        }
                    }
                }
            }
        }
    }
}
/// How far `p` is from a limb between two balls.
fn limb(p: V3, a: V3, b: V3, ra: f32, rb: f32) -> f32 {
    let (d, q) = (b - a, p - a);
    let t = sat(q.dot(d) / d.dot(d));
    (q - d * t).len() - mix(ra, rb, t)
}
/// The nearer of two, with a fillet of about `k` between them.
fn blend(a: f32, b: f32, k: f32) -> f32 {
    let h = sat(0.5 + 0.5 * (b - a) / k);
    mix(b, a, h) - k * h * (1.0 - h)
}
/// Paints the vertices from `first` on anew, by their places and colors.
fn paint(m: &mut Meshes, first: usize, f: impl Fn(V3, u32) -> u32) {
    for k in first..m.nv {
        let c = m.verts[k].c;
        m.verts[k].c = c & 0xff000000 | f(m.verts[k].p, c & 0xffffff) & 0xffffff;
    }
}

/// Bricks in `rows` rows of `per` each on a surface given by angle, height and how far above it.
fn bricks(m: &mut Meshes, p: &Pen, rows: u32, per: u32, y: [f32; 2], lift: f32, at: impl Fn(f32, f32, f32) -> V3, keep: impl Fn(f32, f32) -> bool, inks: &[u32]) {
    let high = (y[1] - y[0]) / rows as f32;
    for r in 0..rows {
        for k in 0..per {
            let h = hash2(k as i32 + 100, r as i32 * 13 + per as i32);
            let a = (k as f32 + if r & 1 == 0 { 0.25 } else { 0.75 }) / per as f32 * TAU;
            let mid = y[0] + (r as f32 + 0.5) * high;
            if !keep(a, mid) {
                continue;
            }
            let q = p.ink(inks[(h >> 9) as usize % inks.len()]).part(p.part + (r & 1) * 2 + (k & 1));
            let (w, t) = (0.5 / per as f32 * TAU, high * 0.5);
            let out = lift * (0.75 + 0.5 * unit(h));
            let first = m.nv as u32;
            for ring in 0..2 {
                let (sw, sh, l) = if ring == 0 { (0.95, 0.90, 0.0) } else { (0.84, 0.68, out) };
                for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let (b, c) = (a + x * w * sw, mid + z * t * sh);
                    let n = (at(b, c, 1.0) - at(b, c, 0.0)).norm();
                    let side = (at(b, c, 0.0) - at(a, mid, 0.0)).norm();
                    m.vert(&q, at(b, c, l), if ring == 0 { (n * 0.5 + side).norm() } else { (n + side * 0.18).norm() }, 0.0, 0.0, q.c);
                }
            }
            m.tri(first + 4, first + 5, first + 6);
            m.tri(first + 4, first + 6, first + 7);
            for e in 0..4 {
                let g = (e + 1) % 4;
                m.tri(first + e, first + g, first + 4 + g);
                m.tri(first + e, first + 4 + g, first + 4 + e);
            }
        }
    }
}
/// A gem that shines, with light and dark faces.
fn shine(m: &mut Meshes, p: &Pen, high: f32, r: f32) {
    let first = m.nv;
    m.gem(&p.of(mat::GLOW), high, r);
    for k in first..m.nv {
        let n = m.verts[k].n;
        let c = m.verts[k].c;
        let t = 0.5 + 0.5 * (n.x * 0.55 + n.y * 0.65 + n.z * 0.35);
        let f = if t < 0.55 { mix_color(c & 0xffffff, hex(0x4a2a6a), (0.55 - t) * 0.9) } else { mix_color(c & 0xffffff, 0xffffff, (t - 0.55) * 1.1) };
        m.verts[k].c = c & 0xff000000 | f & 0xffffff;
    }
}
/// A six-sided column of stone with flat faces, whose rim is broken off.
fn prism(m: &mut Meshes, p: &Pen, r: f32, high: f32, rim: f32) {
    for s in 0..6 {
        let (a, b) = (s as f32 / 6.0 * TAU, (s + 1) as f32 / 6.0 * TAU);
        let mid = (a + b) * 0.5;
        let dot = |t: f32, q: f32, y: f32| v3(sin(t) * q, y, cos(t) * q);
        let side = v3(sin(mid), 0.0, cos(mid));
        let slant = v3(sin(mid) * 0.7, 0.7, cos(mid) * 0.7);
        for (n, r0, y0, r1, y1) in [(side, r, -0.3, r, high - rim), (slant, r, high - rim, r - rim, high)] {
            let i = m.vert(p, dot(a, r0, y0), n, 0.0, 0.0, p.c);
            m.vert(p, dot(b, r0, y0), n, 1.0, 0.0, p.c);
            m.vert(p, dot(b, r1, y1), n, 1.0, 1.0, p.c);
            m.vert(p, dot(a, r1, y1), n, 0.0, 1.0, p.c);
            m.tri(i, i + 1, i + 2);
            m.tri(i, i + 2, i + 3);
        }
        let i = m.vert(p, dot(a, r - rim, high), UP, 0.0, 0.0, p.c);
        m.vert(p, dot(b, r - rim, high), UP, 1.0, 0.0, p.c);
        m.vert(p, v3(0.0, high, 0.0), UP, 0.5, 1.0, p.c);
        m.tri(i, i + 1, i + 2);
    }
}
/// The outline of a rectangle of the given half sizes with corners rounded by `r`.
fn frame(u: f32, a: f32, b: f32, r: f32) -> [f32; 2] {
    let t = u * TAU;
    let (s, c) = (sin(t), cos(t));
    // Along the sides the outline keeps to them, whatever their lengths are.
    let k = |x: f32| clamp(x * 1.9, -1.0, 1.0);
    let q = 1.0 / (k(s) * k(s) + k(c) * k(c)).sqrt();
    let round = [k(s) * q, k(c) * q];
    [k(s) * (a - r) + round[0] * r, k(c) * (b - r) + round[1] * r]
}
/// A tub with rounded corners: `wall` lists half sizes and heights from the outside of its foot over the rim to its floor.
/// Colors go by the way around and by the place in that list.
fn tub(m: &mut Meshes, p: &Pen, cols: u32, wall: &[[f32; 3]], r: f32, ink: impl Fn(f32, f32) -> u32) {
    let n = wall.len() as f32 - 1.0;
    sheet(m, p, cols, (wall.len() as u32 - 1) * 2, |u, v| {
        let s = clamp(v * n, 0.0, n - 0.001);
        let k = s as usize;
        let (a, b, t) = (wall[k], wall[k + 1], s - k as f32);
        let (x, z) = (mix(a[0], b[0], t), mix(a[1], b[1], t));
        let q = frame(u, max(x, 0.001), max(z, 0.001), min(r, min(x, z)));
        v3(q[0], mix(a[2], b[2], t), q[1])
    }, |u, v| ink(u, v * n));
}

// ---------------------------------------------------------------- parts that come again

/// A paper lantern that hangs from the origin.
fn lantern(m: &mut Meshes, p: &Pen, r: f32, c: u32) {
    let wood = p.ink(0x5a3f3c).of(mat::WOOD).part(12);
    lathe(m, &wood, 6, &[[0.0, -r * 0.42], [r * 0.5, -r * 0.40], [r * 0.4, -r * 0.24], [r * 0.06, -r * 0.16], [r * 0.05, 0.0]]);
    lathe(m, &p.ink(c).of(mat::GLOW).part(13), 10, &[[r * 0.4, -r * 2.1], [r * 0.86, -r * 1.8], [r, -r * 1.25], [r * 0.86, -r * 0.68], [r * 0.4, -r * 0.4]]);
    for k in 0..3 {
        let y = -0.8 - 0.45 * k as f32;
        torus(m, &wood.at(0.0, r * y, 0.0), r * if k == 1 { 1.0 } else { 0.93 }, r * 0.035, 10, 5);
    }
    lathe(m, &wood, 6, &[[r * 0.1, -r * 2.6], [r * 0.12, -r * 2.24], [r * 0.45, -r * 2.2], [r * 0.4, -r * 2.05], [0.0, -r * 2.0]]);
}
/// A round window of light on a wall whose outside is at z = 0.
fn window(m: &mut Meshes, p: &Pen, r: f32, frame: u32) {
    ball(m, &p.ink(0xffc867).of(mat::GLOW).part(8).size(r, r, r * 0.3), 10, 6);
    torus(m, &p.ink(frame).part(9).pitch(Q), r, r * 0.17, 12, 6);
    block(m, &p.ink(frame).part(9), 0.0, 0.0, r * 0.3, r * 0.07, r * 0.94, r * 0.09);
    block(m, &p.ink(frame).part(9), 0.0, 0.0, r * 0.3, r * 0.94, r * 0.07, r * 0.09);
}
/// A layer of thatch: a cone from the lower to the upper rim, with straws hanging over.
fn thatch(m: &mut Meshes, p: &Pen, cols: u32, low: [f32; 2], high: [f32; 2], seed: i32, dark: u32, light: u32) {
    let straw = |u: f32, k: i32| unit(hash2((u * cols as f32 + 0.5) as i32 % cols as i32, seed + k));
    sheet(m, p, cols, 5, |u, v| {
        let j = straw(u, 0);
        let t = max(v * 1.15 - 0.15, 0.0);
        let r = mix(low[0], high[0], t) + 0.10 * sin(t * PI) * low[0] * 0.5 + 0.11 * (j - 0.5) * (1.0 - v * 0.7);
        let r = r - if v < 0.1 { 0.10 } else { 0.0 };
        let y = mix(low[1], high[1], t * (0.75 + 0.25 * t)) - if v < 0.3 { 0.13 * j } else { 0.0 } - if v < 0.1 { 0.10 } else { 0.0 };
        v3(sin(u * TAU) * r, y, cos(u * TAU) * r)
    }, |u, v| mix_color(hex(dark), hex(light), sat(0.05 + v * 0.55 + 0.8 * (straw(u, 7) - 0.3))));
    // Below, in the shadow.
    lathe(m, &p.ink(0x7a5444), 16, &[[high[0] * 0.5, mix(low[1], high[1], 0.45)], [low[0] * 0.92, low[1] - 0.02]]);
}
/// The shell of a scallop that stands on its hinge and faces +z, `r` tall.
fn scallop(m: &mut Meshes, p: &Pen, r: f32, low: u32, high: u32) {
    for back in [false, true] {
        let s = if back { -0.35 } else { 1.0 };
        sheet(m, p, if r > 0.5 { 28 } else { 18 }, 4, |u, v| {
            let a = (u - 0.5) * 2.5 * if back { -1.0 } else { 1.0 };
            let rib = cos(u * 9.0 * TAU);
            let q = r * (0.06 + 0.94 * v) * (1.0 - 0.13 * a * a * v) * (1.0 + 0.035 * rib * v * v);
            v3(sin(a) * q, cos(a) * q, s * r * (0.36 * sin(PI * v) * (1.25 - 0.5 * v) + 0.06 * rib * v * (1.0 - v)))
        }, |u, v| mix_color(hex(low), hex(high), sat(v * 0.9 + 0.12 * cos(v * 16.0) + 0.12 * cos(u * 9.0 * TAU))));
    }
    for s in [-1.0f32, 1.0] {
        ball(m, &p.ink(low).at(s * r * 0.13, r * 0.05, 0.0).size(r * 0.15, r * 0.09, r * 0.09), 7, 5);
    }
}
/// A twisted rope of two strands along a curve that hangs through from `a` to `b`.
fn rope(m: &mut Meshes, p: &Pen, a: V3, b: V3, sag: f32, thick: f32, turns: f32) {
    for s in 0..2 {
        let mut way = [[0.0f32; 4]; 25];
        for (k, w) in way.iter_mut().enumerate() {
            let t = k as f32 / 24.0;
            let q = mix3(a, b, t) - UP * (sag * 4.0 * t * (1.0 - t));
            let g = t * turns * TAU + s as f32 * PI;
            *w = [q.x, q.y + cos(g) * thick * 0.55, q.z + sin(g) * thick * 0.55, thick * 0.62];
        }
        cord(m, &p.part(p.part + s), 4, &way);
    }
}

pub fn make(m: &mut Meshes) {
    lake(m);
    volcano(m);
    hollow(m);
    dream(m);
    everywhere(m);
}

// ---------------------------------------------------------------- Mirror Lake

fn lake(m: &mut Meshes) {
    let wood = pen(0x8f6650, mat::WOOD);
    let hemp = pen(0xd9bc8c, mat::PLAIN);
    let coral = 0xf07a62;
    // A round hut of reed on stilts. Its deck is at 1.3.
    m.begin();
    for k in 0..11 {
        let x = (k as f32 - 5.0) * 0.4;
        let half = (4.7 - x * x).sqrt();
        soft(m, &wood.ink([0xa57a5c, 0x93694f, 0xb58a68][k % 3]).part(k as u32 & 1).at(x, 1.22, 0.0), 0.19, 0.08, half, 0.04);
    }
    torus(m, &wood.ink(0x6f4c42).part(2).at(0.0, 1.06, 0.0), 1.72, 0.09, 20, 6);
    for k in 0..7 {
        let a = (k as f32 + 0.5) / 7.0 * TAU;
        let (x, z) = (sin(a), cos(a));
        cord(m, &wood.ink(0x7d5747).part(3), 6, &[[x * 2.0, -0.7, z * 2.0, 0.12], [x * 1.84, 0.4, z * 1.84, 0.105], [x * 1.70, 1.14, z * 1.70, 0.10]]);
        torus(m, &hemp.part(4).at(x * 1.76, 0.86, z * 1.76), 0.115, 0.035, 8, 5);
    }
    // The wall is of reeds, bound twice.
    let home = pen(0xe0b56c, mat::PLAIN).at(0.0, 0.0, -0.3);
    sheet(m, &home.part(5), 104, 4, |u, v| {
        let r = 1.37 + 0.07 * sin(v * PI) + 0.075 * abs(sin(u * 26.0 * PI));
        v3(sin(u * TAU) * r, 1.28 + v * 1.6, cos(u * TAU) * r)
    }, |u, v| mix_color(hex(0xa8703e), hex(0xe8bf78), sat(0.25 + v * 0.35 + 0.55 * unit(hash2((u * 25.99) as i32, 3)))));
    for y in [1.52f32, 2.52] {
        torus(m, &home.ink(coral).part(6).at(0.0, y, 0.0), 1.49, 0.04, 26, 5);
    }
    // The way in, with a curtain.
    let door = home.of(mat::GLOW).ink(0xffb25a).part(7);
    sheet(m, &door, 6, 3, |u, v| {
        let x = (u - 0.5) * 0.9;
        v3(x, mix(1.3, 2.44 - 1.3 * x * x, v), (2.25 - x * x).sqrt())
    }, |_, v| mix_color(hex(0xff9a4a), hex(0xffd98a), v));
    cord(m, &wood.ink(0x7d5040).part(8).at(0.0, 0.0, -0.3), 6, &[[-0.47, 1.3, 1.44, 0.07], [-0.48, 1.95, 1.46, 0.065], [-0.30, 2.36, 1.50, 0.065], [0.0, 2.50, 1.53, 0.065], [0.30, 2.36, 1.50, 0.065], [0.48, 1.95, 1.46, 0.065], [0.47, 1.3, 1.44, 0.07]]);
    for s in [-1.0f32, 1.0] {
        for back in [1.0f32, -1.0] {
            sheet(m, &home.of(mat::CLOTH).part(9), 6, 4, |u, v| {
                let (q, d) = ((u - 0.5) * back, 1.0 - v);
                v3(s * 0.23 + q * 0.42 + s * d * 0.05, 2.36 - 0.62 * d - 0.10 * abs(s * 0.23 + q * 0.42), 1.55 + 0.05 * d + 0.03 * sin(q * 14.0) * d)
            }, |_, v| if v > 0.2 { hex(coral) } else { hex(0xffe2b0) });
        }
        window(m, &home.of(mat::WOOD).at(s * 1.27, 2.05, 0.74).yaw(s * 1.04), 0.30, 0x7d5040);
    }
    // The roof, in two layers and a knot.
    let straw = home;
    thatch(m, &straw.part(10), 56, [2.30, 2.72], [1.0, 3.85], 1, 0xa8704c, 0xf0c47a);
    thatch(m, &straw.part(11), 40, [1.36, 3.62], [0.22, 4.62], 2, 0xb47c50, 0xf6d28c);
    for (y, r) in [(3.02f32, 2.03f32), (3.88, 1.21)] {
        torus(m, &straw.ink(0x8a5a40).part(12).at(0.0, y, 0.0), r, 0.035, 26, 5);
    }
    torus(m, &straw.ink(coral).part(12).at(0.0, 4.60, 0.0), 0.22, 0.065, 12, 6);
    lathe(m, &straw.ink(0xe8bd78).part(13), 9, &[[0.18, 4.55], [0.2, 4.72], [0.33, 4.98], [0.2, 4.94], [0.0, 5.05]]);
    // A rail of rope, a cloth that dries on it, and a ladder.
    let post = |a: f32| v3(sin(a) * 2.04, 0.0, cos(a) * 2.04);
    for s in [-1.0f32, 1.0] {
        for k in 0..4 {
            let q = post(s * (0.32 + 0.45 * k as f32));
            cord(m, &wood.ink(0x7d5747).part(3), 5, &[[q.x, 1.2, q.z, 0.065], [q.x * 1.01, 2.0, q.z * 1.01, 0.055]]);
            if k < 3 {
                let e = post(s * (0.77 + 0.45 * k as f32));
                let mid = (q + e) * 0.5;
                cord(m, &hemp.part(4), 4, &[[q.x, 1.92, q.z, 0.028], [mid.x, 1.80, mid.z, 0.028], [e.x, 1.92, e.z, 0.028]]);
            }
        }
        cord(m, &wood.ink(0xa57a5c).part(14), 5, &[[s * 0.33, 1.62, 2.10, 0.05], [s * 0.36, -0.55, 2.75, 0.06]]);
    }
    for k in 0..5 {
        let t = 0.14 + k as f32 * 0.19;
        let (y, z) = (mix(1.62, -0.55, t), mix(2.10, 2.75, t));
        cord(m, &wood.ink(0xb58a68).part(1), 5, &[[-0.42, y, z, 0.042], [0.42, y, z, 0.042]]);
    }
    let (a, b) = (post(-0.80), post(-1.19));
    for back in [1.0f32, 0.0] {
        let k = back * 2.0 - 1.0;
        sheet(m, &pen(0, mat::CLOTH).part(6), 6, 8, |u, v| {
            let t = if back > 0.0 { u } else { 1.0 - u };
            let q = mix3(a, b, 0.08 + 0.84 * t) * (1.02 + 0.035 * k * 0.5 + 0.02 * sin(t * 9.0) * (1.0 - v));
            v3(q.x, 1.86 - 0.80 * (1.0 - v), q.z)
        }, |_, v| dusk(1.0 - v));
    }
    lantern(m, &pen(0, mat::PLAIN).at(0.98, 2.56, 1.70), 0.19, 0xffa050);
    m.end();
    // A flat boat, 4.2 long, with its deck at 0.35 and a lantern at the bow.
    m.begin();
    // Half the width and the height of its rim along the way.
    let half = |z: f32| 0.80 * (1.0 - sat(abs(z) / 2.12) * sat(abs(z) / 2.12) * 0.62) + 0.02;
    let rim = |z: f32| 0.56 + 0.30 * (z / 2.1) * (z / 2.1) * if z > 0.0 { 1.25 } else { 1.0 };
    let hull = pen(0xa06650, mat::WOOD);
    let keel = |z: f32| -0.10 + 0.52 * abs(z / 2.1).sqrt() * abs(z / 2.1) * abs(z / 2.1);
    for inside in [false, true] {
        sheet(m, &hull.part(inside as u32), 10, 16, |u, v| {
            let z = (v - 0.5) * 4.2;
            let k = if inside { 0.90 } else { 1.0 };
            let x = (u - 0.5) * if inside { -2.0 } else { 2.0 };
            let low = keel(z) + if inside { 0.06 } else { 0.0 };
            // A flat floor with sides that lean out.
            let flat = sat((abs(x) - 0.62) / 0.38);
            let w = min(abs(x) / 0.62, 1.0) * 0.74 + 0.26 * flat;
            v3(if x < 0.0 { -1.0 } else { 1.0 } * w * half(z) * k, mix(low, rim(z), flat), z * if inside { 0.975 } else { 1.0 })
        }, |_, _| hex(if inside { 0x94644e } else { 0xa06650 }));
    }
    for s in [-1.0f32, 1.0] {
        let mut way = [[0.0f32; 4]; 9];
        for (k, w) in way.iter_mut().enumerate() {
            let z = (k as f32 - 4.0) * 0.525;
            *w = [s * half(z) * 0.955, rim(z) + 0.01, z, 0.055];
        }
        cord(m, &hull.ink(0x7a4a40).part(2), 6, &way);
        // The boards at both ends.
        let z = s * 2.08;
        cord(m, &hull.ink(0x7a4a40).part(3), 6, &[[-half(z) - 0.06, rim(z) + 0.02, z, 0.075], [0.0, rim(z) + 0.06, z, 0.085], [half(z) + 0.06, rim(z) + 0.02, z, 0.075]]);
        torus(m, &hemp.part(4).at(half(z) * 0.72, rim(z) + 0.03, z).roll(Q), 0.095, 0.03, 8, 5);
        for q in [1.0f32, -1.0] {
            sheet(m, &hull.part(if q > 0.0 { 0 } else { 1 }), 2, 1, |u, v| v3((u - 0.5) * 2.0 * half(z) * (0.74 + 0.26 * v) * s * q, mix(keel(z), rim(z), v), z + s * 0.012 * q), |_, _| hex(0xa06650));
        }
        // A painted line along the side.
        let mut line = [[0.0f32; 4]; 9];
        for (k, w) in line.iter_mut().enumerate() {
            let z = (k as f32 - 4.0) * 0.52;
            *w = [s * half(z) * 0.93, mix(keel(z), rim(z), 0.68), z, 0.035];
        }
        cord(m, &pen(0xffc878, mat::PLAIN).part(4), 5, &line);
    }
    for k in 0..11 {
        let z = (k as f32 - 5.0) * 0.31;
        let w = half(abs(z) + 0.15) * 0.90 * (0.74 + 0.26 * sat((0.29 - keel(abs(z) + 0.15)) / (rim(z) - keel(z)))) - 0.02;
        soft(m, &hull.ink([0xc79268, 0xb98360, 0xd3a074][k % 3]).part(5 + (k as u32 & 1)).at(0.0, 0.31, z), w, 0.04, 0.148, 0.03);
    }
    // The post at the bow bows to its lantern.
    cord(m, &hull.ink(0x7a4a40).part(7), 6, &[[0.0, 0.40, 1.92, 0.07], [0.0, 1.10, 2.06, 0.06], [0.0, 1.66, 1.96, 0.05], [0.0, 1.84, 1.66, 0.042], [0.0, 1.72, 1.42, 0.034]]);
    torus(m, &hemp.part(4).at(0.0, 0.98, 2.04), 0.075, 0.03, 8, 5);
    lantern(m, &pen(0, mat::PLAIN).at(0.0, 1.72, 1.44), 0.20, 0xffa050);
    // A cushion, an oar, and a cloth over the stern.
    plump(m, &pen(coral, mat::CLOTH).part(8).at(0.0, 0.47, -0.75).pitch(-Q), 24, 8, 0.12, |u| {
        let a = u * TAU;
        let (c, s) = (cos(a), sin(a));
        let k = 0.42 / (c * c * c * c + s * s * s * s).sqrt().sqrt();
        [-s * k, c * k]
    });
    ball(m, &pen(0xffd58a, mat::CLOTH).part(9).at(0.0, 0.59, -0.75).size(0.05, 0.03, 0.05), 7, 4);
    for k in 0..4 {
        let a = (k as f32 + 0.5) * Q;
        ball(m, &pen(0xffd58a, mat::CLOTH).part(9).at(sin(a) * 0.53, 0.46, -0.75 + cos(a) * 0.53).size(0.05, 0.05, 0.05), 6, 4);
    }
    cord(m, &hull.ink(0xe0b080).part(10), 5, &[[0.50, 0.42, -1.2, 0.032], [0.46, 0.45, 1.0, 0.032]]);
    ball(m, &hull.ink(0xe0b080).part(10).at(0.455, 0.455, 1.18).size(0.10, 0.028, 0.32), 9, 6);
    sheet(m, &pen(0, mat::CLOTH).part(11), 9, 9, |u, v| {
        let (x, t) = ((u - 0.5) * 1.1, 1.0 - v);
        // Over the board at the stern and down behind it.
        let z = if t < 0.4 { mix(-1.66, -2.10, t / 0.4) } else { -2.16 - 0.03 * sin(x * 11.0) * (t - 0.4) };
        let y = if t < 0.4 { mix(0.72, 0.985, (t / 0.4).sqrt()) } else { 0.985 - (t - 0.4) * 0.95 };
        v3(-x, y - 0.05 * x * x, z)
    }, |_, v| dusk(v * 1.05));
    let k = m.end();
    m.mesh[k].two = 1;
    // A loom, 2.6 tall, on which half a sunset is woven.
    m.begin();
    let beam = pen(0xa06a4e, mat::WOOD);
    for s in [-1.0f32, 1.0] {
        soft(m, &beam.ink(0x7d5040).at(s * 1.12, 0.08, 0.0), 0.13, 0.10, 0.56, 0.06);
        soft(m, &beam.part(1).at(s * 1.12, 1.24, 0.0).roll(s * 0.02), 0.09, 1.14, 0.12, 0.05);
        for z in [-1.0f32, 1.0] {
            cord(m, &beam.ink(0x7d5040).part(2), 6, &[[s * 1.12, 0.16, z * 0.44, 0.055], [s * 1.12, 0.42, z * 0.20, 0.05], [s * 1.12, 0.74, z * 0.09, 0.05]]);
        }
        scallop(m, &pen(0, mat::PLAIN).part(3).at(s * 1.14, 2.34, 0.0), 0.28, 0xf08a78, 0xffe9d0);
        // Pegs that hold the rollers.
        for (y, z) in [(2.14f32, 0.17f32), (0.52, 0.19)] {
            lathe(m, &pen(0xe2ae58, mat::SHELL).part(4).at(s * 1.21, y, z).roll(-s * Q), 9, &[[0.16, -0.02], [0.17, 0.03], [0.09, 0.07], [0.07, 0.14], [0.0, 0.17]]);
        }
        lathe(m, &beam.ink(0x7d5040).part(5).at(s * 1.02, 1.30, 0.26).roll(s * Q), 7, &[[0.05, -0.12], [0.05, 0.0]]);
    }
    // Above the threads are wound up; below, the cloth.
    lathe(m, &beam.ink(0xc08a62).part(5).at(-1.15, 2.14, 0.17).roll(-Q), 10, &[[0.08, 0.0], [0.08, 0.2], [0.13, 0.22], [0.135, 1.15], [0.13, 2.08], [0.08, 2.1], [0.08, 2.3]]);
    lathe(m, &beam.ink(0xc08a62).part(5).at(-1.15, 0.52, 0.19).roll(-Q), 10, &[[0.09, 0.0], [0.09, 0.2], [0.09, 2.1], [0.09, 2.3]]);
    lathe(m, &pen(0xc77ab8, mat::CLOTH).part(6).at(-0.95, 0.52, 0.19).roll(-Q), 12, &[[0.10, 0.0], [0.155, 0.01], [0.16, 0.95], [0.155, 1.89], [0.10, 1.90]]);
    soft(m, &beam.part(1).at(0.0, 2.40, 0.0), 1.10, 0.08, 0.09, 0.04);
    soft(m, &beam.ink(0x7d5040).part(1).at(0.0, 0.26, 0.0), 1.10, 0.06, 0.07, 0.03);
    let weave = 1.46;
    let silk = pen(0, mat::GLOW).part(7);
    for back in [1.0f32, -1.0] {
        sheet(m, &silk, 20, 14, |u, v| {
            let x = (u - 0.5) * back;
            v3(x * 1.86, mix(0.56, weave + 0.05 * sin(x * 13.0) * back, v), 0.335 + 0.012 * back - 0.02 * v)
        }, |u, v| {
            // Bands that roll like waves.
            let t = v * 0.98 + 0.045 * sin(u * 14.0 + v * 9.0) * (1.0 - v);
            // Deeper than cloth, since light makes colors paler.
            let c = unpack(dusk((t * 7.0).floor() / 7.0 * 0.55 + t * 0.45));
            pack(c * c * 0.55 + c * 0.40)
        });
    }
    // Half a sun looks out at the edge of what is done.
    sheet(m, &silk.part(8).at(0.08, weave - 0.03, 0.352), 14, 3, |u, v| {
        let a = (u + 1.0) * PI;
        v3(cos(a) * v * 0.42, sin(a) * v * 0.42, 0.016 * (1.0 - v * v))
    }, |_, v| mix_color(hex(0xffe88c), hex(0xffb838), v));
    for (k, w) in [0.62f32, 0.80, 0.5].iter().enumerate() {
        let y = 1.02 - 0.13 * k as f32;
        cord(m, &silk.ink(0xfff0b8).part(9), 4, &[[0.08 - w * 0.5, y, 0.35, 0.014], [0.08 - w * 0.25, y + 0.03, 0.352, 0.016], [0.08, y, 0.352, 0.016], [0.08 + w * 0.25, y + 0.03, 0.352, 0.016], [0.08 + w * 0.5, y, 0.35, 0.014]]);
    }
    // The threads that wait.
    for k in 0..23 {
        let x = (k as f32 - 11.0) * 0.082;
        let c = [0xfff0d8, 0xffd9b0, 0xf6c8d8][k % 3];
        sheet(m, &pen(c, mat::CLOTH).part(10), 1, 1, |u, v| v3(x + (u - 0.5) * 0.026, mix(weave - 0.05, 2.14, v), mix(0.325, 0.30, v)), |_, _| hex(c));
    }
    // The bar that parts them, and a shuttle on its way.
    cord(m, &beam.ink(0xc08a62).part(11), 6, &[[-1.10, 1.80, 0.36, 0.045], [1.10, 1.80, 0.36, 0.045]]);
    ball(m, &beam.ink(0xd8a070).part(12).at(-0.52, 1.55, 0.40).roll(0.06).size(0.24, 0.055, 0.07), 10, 6);
    ball(m, &pen(coral, mat::CLOTH).part(13).at(-0.52, 1.565, 0.44).roll(0.06).size(0.11, 0.05, 0.06), 8, 5);
    cord(m, &silk.ink(0xff9a6a).part(13), 4, &[[-0.30, 1.56, 0.42, 0.012], [0.1, 1.50, 0.40, 0.012], [0.92, 1.47, 0.36, 0.012]]);
    // Balls of yarn below.
    for (k, a) in [[-0.55f32, 0.17, 0.34, 0.17], [-0.20, 0.13, 0.46, 0.13], [0.62, 0.15, 0.36, 0.15]].iter().enumerate() {
        let q = pen([0xf0808a, 0xffc060, 0x9a86d0][k], mat::CLOTH).part(13 + (k as u32 & 1)).at(a[0], a[1], a[2]).yaw(k as f32).roll(0.5);
        ball(m, &q.size(a[3], a[3], a[3]), 10, 7);
        for j in 0..3 {
            torus(m, &q.part(12).pitch(j as f32 * 0.5 - 0.5), a[3] * 0.985, 0.014, 12, 5);
        }
    }
    let k = m.end();
    m.mesh[k].two = 1;
    // A giant leaf of a lily, whose top is at the origin.
    m.begin();
    let slit = 0.16;
    sheet(m, &pen(0, mat::CLOTH), 48, 6, |u, v| {
        let a = slit + u * (TAU - 2.0 * slit);
        let w = 0.014 * sin(a * 5.0) + 0.007 * sin(a * 9.0 + 1.0);
        let r = v.sqrt() * (0.985 + w);
        // The edge turns up, and the leaf folds a little along the slit.
        let up = smooth(0.80, 1.0, v.sqrt()) * (0.095 + 2.0 * w);
        v3(sin(a) * r, up, cos(a) * r)
    }, |u, v| {
        let ray = abs(sin(u * 11.0 * PI));
        let c = mix_color(hex(0x2f8f74), hex(0x7cc26a), v);
        mix_color(mix_color(c, hex(0xc9e88a), sat(1.0 - ray * 2.2) * 0.75), hex(0xf09a7a), smooth(0.93, 1.0, v) * 0.85)
    });
    for k in 0..11 {
        let a = slit + k as f32 / 11.0 * (TAU - 2.0 * slit);
        cord(m, &pen(0xa8d888, mat::CLOTH).part(1), 4, &[[0.0, -0.022, 0.0, 0.03], [sin(a) * 0.80, -0.012, cos(a) * 0.80, 0.014]]);
    }
    for (x, z, r) in [(0.42f32, 0.30f32, 0.055f32), (0.50, 0.18, 0.032), (-0.36, -0.44, 0.045)] {
        ball(m, &pen(0xe8fbff, mat::CRYSTAL).part(2).at(x, r * 0.4, z).size(r, r * 0.7, r), 9, 6);
    }
    let k = m.end();
    m.mesh[k].two = 1;
    // A lotus, 0.8 wide, with a warm heart.
    m.begin();
    for (n, len, wide, open, curl, low, high) in [(8, 0.465f32, 0.115f32, 1.55f32, -0.95f32, 0xffd8c8, 0xe8607e), (8, 0.39, 0.108, 1.02, -0.80, 0xffe2d0, 0xf07a90), (5, 0.27, 0.085, 0.80, -0.62, 0xfff0d8, 0xf898a0)] {
        for k in 0..n {
            let a = (k as f32 + n as f32 * 0.31) / n as f32 * TAU;
            petal(m, &pen(0, mat::CLOTH).part(1 + (k as u32 & 1) + n as u32 % 3 * 2).yaw(a).at(0.0, 0.015, 0.035), 7, [len, wide, 0.64], [open, curl, 0.55], low, high);
        }
    }
    ball(m, &pen(0xffd870, mat::GLOW).part(8).at(0.0, 0.10, 0.0).size(0.085, 0.10, 0.085), 10, 7);
    for k in 0..9 {
        let a = k as f32 * 0.698;
        ball(m, &pen(0xfff2b0, mat::GLOW).part(9).at(sin(a) * 0.10, 0.17 + 0.02 * (k & 1) as f32, cos(a) * 0.10).size(0.017, 0.024, 0.017), 5, 4);
    }
    let k = m.end();
    m.mesh[k].two = 1;
    // A piece of a pier, 3 long along x, whose top is at the origin.
    m.begin();
    for k in 0..8 {
        let x = (k as f32 - 3.5) * 0.375;
        let h = unit(hash2(k, 77));
        soft(m, &wood.ink([0xb58a6c, 0xa07658, 0xc49a78, 0x94705c][k as usize % 4]).part(k as u32 & 1).at(x, -0.05, 0.05 * (h - 0.5)).yaw(0.03 * (h - 0.5)), 0.176, 0.05, 0.76 + 0.05 * h, 0.03);
    }
    for s in [-1.0f32, 1.0] {
        soft(m, &wood.ink(0x7d5a4c).part(2).at(0.0, -0.18, s * 0.52), 1.5, 0.08, 0.09, 0.03);
        for x in [-1.12f32, 1.12] {
            cord(m, &wood.ink(0x7d5a4c).part(3), 6, &[[x, -1.7, s * 0.70, 0.12], [x + 0.02, -0.7, s * 0.69, 0.11], [x, if x < 0.0 { 0.40 } else { -0.10 }, s * 0.68, 0.105]]);
            for j in 0..if x < 0.0 { 2 } else { 1 } {
                torus(m, &hemp.part(4 + j).at(x, 0.19 - 0.075 * j as f32 - if x < 0.0 { 0.0 } else { 0.46 }, s * 0.68), 0.12, 0.042, 9, 5);
            }
        }
        cord(m, &wood.ink(0x8a6554).part(5), 5, &[[-1.12, -0.95, s * 0.62, 0.05], [1.12, -0.32, s * 0.62, 0.05]]);
    }
    // Shells have settled on a post.
    for (x, y, z, r) in [(-1.12f32, -0.55f32, 0.83f32, 0.075f32), (-1.04, -0.72, 0.82, 0.055), (1.16, -0.62, 0.82, 0.06)] {
        lathe(m, &pen(0xffe2d0, mat::SHELL).part(6).at(x, y, z - 0.03).pitch(Q), 7, &[[r, 0.0], [r * 0.6, r * 0.8], [0.0, r]]);
    }
    m.end();
    // Small flags on a string, 6 long along x between ends that are 3 up.
    m.begin();
    let drop = |x: f32| 3.0 - 0.55 * (1.0 - (x / 3.0) * (x / 3.0));
    let mut way = [[0.0f32; 4]; 13];
    for (k, w) in way.iter_mut().enumerate() {
        let x = (k as f32 - 6.0) * 0.5;
        *w = [x, drop(x), 0.0, 0.018];
    }
    cord(m, &pen(0xfff0d8, mat::CLOTH), 4, &way);
    for k in 0..11 {
        let x = (k as f32 - 5.0) * 0.53;
        let c = [0xf0705c, 0xffc45c, 0x9a86d0, 0xfff0d8, 0x58b0b0, 0xf59ab0][k % 6];
        let (tail, lean) = (k & 1 == 0, 0.10 * sin(k as f32 * 2.3));
        sheet(m, &pen(c, mat::CLOTH).part(1 + k as u32 % 6), 4, 4, |u, v| {
            let (q, d) = (u - 0.5, (1.0 - v) * 0.44);
            // Pointed flags take turns with split ones.
            let w = if tail { 0.40 } else { 0.42 * (1.0 - (1.0 - v) * 0.97) };
            let cut = if tail { (1.0 - v) * (0.14 - 0.28 * abs(q)) } else { 0.0 };
            v3(x + q * w, drop(x + q * w) - d + cut, lean * d * 1.6 + 0.05 * sin(d * 9.0 + k as f32 + q * 3.0) * d * 2.0)
        }, |_, v| if v > 0.95 { hex(0xfff6e4) } else { hex(c) });
    }
    for s in [-1.0f32, 1.0] {
        ball(m, &pen(0xf0705c, mat::CLOTH).part(8).at(s * 2.99, 2.99, 0.0).size(0.045, 0.045, 0.045), 7, 5);
        for q in [-1.0f32, 1.0] {
            petal(m, &pen(0, mat::CLOTH).part(9).at(s * 2.99, 2.99, 0.0).roll(q * 1.9), 4, [0.20, 0.06, 0.68], [0.1, 0.5, 0.2], 0xf0705c, 0xf0705c);
        }
    }
    let k = m.end();
    m.mesh[k].two = 1;
    // A paper lantern that floats, 0.6 tall.
    m.begin();
    lathe(m, &pen(0xa87858, mat::WOOD), 12, &[[0.0, -0.06], [0.24, -0.05], [0.27, 0.0], [0.24, 0.05], [0.0, 0.055]]);
    for (n, len, open, low, high) in [(8, 0.25f32, 1.25f32, 0xffc8b0, 0xf0745c), (8, 0.21, 0.75, 0xffe8cc, 0xffa078)] {
        for k in 0..n {
            let a = (k as f32 + if n == 8 && open < 1.0 { 0.5 } else { 0.0 }) / n as f32 * TAU;
            petal(m, &pen(0, mat::CLOTH).part(1 + (k as u32 & 1) + if open < 1.0 { 2 } else { 0 }).yaw(a).at(0.0, 0.03, 0.15), 5, [len, 0.088, 0.55], [open, -0.7, 0.35], low, high);
        }
    }
    lathe(m, &pen(0xffc070, mat::LAMP).part(5), 14, &[[0.12, 0.05], [0.165, 0.10], [0.195, 0.26], [0.185, 0.42], [0.13, 0.52], [0.0, 0.525]]);
    for (y, r) in [(0.13f32, 0.178f32), (0.27, 0.198), (0.41, 0.190)] {
        torus(m, &pen(0xfff0d8, mat::PLAIN).part(6).at(0.0, y, 0.0), r, 0.007, 16, 5);
    }
    torus(m, &pen(0x9a6a50, mat::WOOD).part(7).at(0.0, 0.525, 0.0), 0.13, 0.02, 14, 5);
    cord(m, &pen(0x9a6a50, mat::WOOD).part(7), 4, &[[-0.13, 0.53, 0.0, 0.010], [-0.08, 0.60, 0.0, 0.010], [0.0, 0.625, 0.0, 0.010], [0.08, 0.60, 0.0, 0.010], [0.13, 0.53, 0.0, 0.010]]);
    // Someone painted a heart on it.
    plump(m, &pen(0xf0645c, mat::PLAIN).part(8).at(0.0, 0.26, 0.192).size(0.055, 0.055, 1.0), 14, 4, 0.012, heart);
    let k = m.end();
    m.mesh[k].two = 1;
    // A friendly gate of driftwood, rope and shells, 2.6 wide inside.
    m.begin();
    let drift = pen(0xb79a86, mat::WOOD);
    for s in [-1.0f32, 1.0] {
        cord(m, &drift, 9, &[[s * 1.74, -0.4, 0.0, 0.30], [s * 1.60, 0.6, 0.06, 0.23], [s * 1.72, 1.7, -0.05, 0.21], [s * 1.56, 2.8, 0.02, 0.18], [s * 1.66, 3.9, 0.0, 0.13]]);
        cord(m, &drift.ink(0xa5887a).part(1), 6, &[[s * 1.70, 1.5, -0.04, 0.12], [s * 2.05, 2.0, 0.10, 0.09], [s * 2.12, 2.5, 0.05, 0.05], [s * 2.32, 2.75, 0.10, 0.02]]);
        cord(m, &drift.ink(0xa5887a).part(2), 6, &[[s * 1.62, 0.5, 0.0, 0.16], [s * 1.95, 0.12, 0.28, 0.13], [s * 2.05, -0.3, 0.42, 0.11]]);
        for (k, y) in [3.12f32, 3.20, 3.28].iter().enumerate() {
            torus(m, &hemp.part(5 + (k as u32 & 1)).at(s * 1.60, *y, 0.01), 0.18, 0.05, 10, 5);
        }
        scallop(m, &pen(0, mat::PLAIN).part(7).at(s * 1.62, 0.02, 0.42).yaw(s * 0.3).pitch(-0.35), 0.42, 0xe8808a, 0xfff0dc);
        scallop(m, &pen(0, mat::PLAIN).part(8).at(s * 2.02, 0.0, 0.40).yaw(s * 0.7).pitch(-0.5), 0.26, 0xe8a060, 0xfff0dc);
        // A star of the sea climbs the post.
        plump(m, &pen(if s > 0.0 { 0xf0805c } else { 0x9a86d0 }, mat::PLAIN).part(9).at(s * 1.66, 1.35 + 0.35 * s, 0.17).yaw(-s * 0.1).pitch(-0.05).roll(0.3), 30, 5, 0.05, |u| star(u, 5.0, 0.21, 0.09));
    }
    cord(m, &drift.ink(0xc4a894).part(3), 9, &[[-2.45, 3.86, 0.0, 0.05], [-2.15, 3.62, 0.0, 0.15], [-1.1, 3.62, 0.03, 0.19], [0.0, 3.80, 0.0, 0.20], [1.1, 3.62, 0.03, 0.18], [2.15, 3.66, 0.0, 0.14], [2.5, 3.94, 0.0, 0.05]]);
    cord(m, &drift.ink(0xa5887a).part(4), 7, &[[-1.85, 3.26, 0.05, 0.08], [-0.6, 3.36, 0.08, 0.10], [0.6, 3.36, 0.08, 0.10], [1.85, 3.24, 0.05, 0.08]]);
    rope(m, &hemp.part(5), v3(-1.55, 3.30, 0.18), v3(1.55, 3.30, 0.18), 0.42, 0.085, 9.0);
    scallop(m, &pen(0, mat::PLAIN).part(7).at(0.0, 3.72, 0.17).pitch(-0.08), 0.68, 0xf0707c, 0xfff2de);
    for s in [-1.0f32, 1.0] {
        scallop(m, &pen(0, mat::PLAIN).part(8).at(s * 0.40, 3.70, 0.17).roll(-s * 0.55), 0.36, 0xf0a060, 0xfff2de);
        scallop(m, &pen(0, mat::PLAIN).part(10).at(s * 0.68, 3.66, 0.14).roll(-s * 0.95), 0.24, 0xa890d8, 0xfff2de);
    }
    for (k, x) in [-1.08f32, -0.62, -0.2, 0.2, 0.62, 1.08].iter().enumerate() {
        let t = x / 1.55;
        let y = 3.30 - 0.42 * (1.0 - t * t);
        let long = [0.30f32, 0.44, 0.34][if k < 3 { k } else { 5 - k }];
        cord(m, &hemp.part(6), 4, &[[*x, y, 0.18, 0.012], [*x, y - long, 0.18, 0.012]]);
        if k == 1 || k == 4 {
            plump(m, &pen(0xffd070, mat::GLOW).part(11).at(*x, y - long - 0.08, 0.18), 20, 4, 0.03, |u| star(u, 5.0, 0.12, 0.055));
        } else {
            lathe(m, &pen([0xffd8cc, 0, 0xcfe8e4, 0xcfe8e4, 0, 0xffd8cc][k], mat::PLAIN).part(11).at(*x, y - long - 0.15, 0.18), 8, &[[0.0, 0.0], [0.05, 0.03], [0.075, 0.09], [0.04, 0.14], [0.0, 0.17]]);
        }
    }
    let k = m.end();
    m.mesh[k].two = 1;
    // A round pad of clear glass, whose top is at the origin.
    m.begin();
    lathe(m, &pen(0xd8f6ff, mat::CRYSTAL), 36, &[[0.0, -0.16], [0.90, -0.16], [0.955, -0.145], [0.965, -0.08], [0.955, -0.015], [0.90, 0.0], [0.0, 0.0]]);
    torus(m, &pen(0xf0c060, mat::SHELL).part(1).at(0.0, -0.035, 0.0), 0.968, 0.026, 36, 6);
    m.end();
    // Cattails, 1.6 tall.
    m.begin();
    for k in 0..11 {
        let (h, a) = (unit(hash2(k, 21)), k as f32 * 2.4);
        let r = 0.05 + 0.13 * unit(hash2(k, 5));
        petal(m, &pen(0, mat::CLOTH).part(k as u32 % 3).at(sin(a) * r, -0.12, cos(a) * r).yaw(a), 7, [1.05 + 0.45 * h, 0.036, 0.35], [0.05 + 0.10 * h, 0.35 + 0.75 * h * h, 0.4], 0x3f7f6c, 0xb4cc7c);
    }
    for (k, a) in [[0.02f32, 0.02, 1.62, 0.03], [0.12, -0.04, 1.36, 0.16], [-0.12, 0.05, 1.44, -0.13], [0.01, 0.14, 1.12, 0.05], [-0.06, -0.12, 1.24, -0.20]].iter().enumerate() {
        let q = pen(0x7fa067, mat::PLAIN).part(3 + (k as u32 & 1)).at(a[0], -0.1, a[1]).roll(-a[3]);
        cord(m, &q, 4, &[[0.0, 0.0, 0.0, 0.016], [0.0, a[2], 0.0, 0.011]]);
        lathe(m, &q.ink(0x8a5440).part(5 + (k as u32 & 1)).at(0.0, a[2] - 0.38, 0.0), 8, &[[0.0, 0.0], [0.042, 0.02], [0.047, 0.13], [0.042, 0.25], [0.0, 0.28]]);
    }
    let k = m.end();
    m.mesh[k].two = 1;
}

// ---------------------------------------------------------------- Mount Snore

/// The paw of a mole, as a mark: `r` tall, facing +z.
fn paw(m: &mut Meshes, p: &Pen, r: f32) {
    ball(m, &p.at(0.0, -r * 0.15, 0.0).size(r * 0.36, r * 0.30, r * 0.12), 9, 5);
    for k in 0..4 {
        let a = (k as f32 - 1.5) * 0.42;
        ball(m, &p.at(sin(a) * r * 0.52, cos(a) * r * 0.62 - r * 0.15, 0.0).roll(-a).size(r * 0.10, r * 0.18, r * 0.10), 6, 4);
    }
}
fn volcano(m: &mut Meshes) {
    let brass = pen(0xe0a84c, mat::SHELL);
    let iron = pen(0x4c4856, mat::SHELL);
    let wood = pen(0x7d5444, mat::WOOD);
    let brick = [0xa3604c, 0x8a4c42, 0xb8705a, 0x6e4644, 0x96584a];
    let teal = 0x3a9c98;
    // Lava: a flat disc, one wide.
    m.begin();
    lathe(m, &pen(0xff6a1c, mat::GLOW), 40, &[[1.0, 0.0], [0.86, 0.0], [0.7, 0.0], [0.52, 0.0], [0.34, 0.0], [0.17, 0.0], [0.0, 0.0]]);
    let first = m.mesh[m.nm].v0 as usize;
    for k in first..m.nv {
        m.verts[k].n = UP;
    }
    m.end();
    // An anvil on a stump, and a star that is being made. Its face is at 0.93.
    m.begin();
    lathe(m, &wood, 13, &[[0.50, -0.2], [0.42, 0.06], [0.37, 0.22], [0.36, 0.44], [0.35, 0.465]]);
    lathe(m, &wood.ink(0xd8aa7c).part(1), 13, &[[0.35, 0.45], [0.33, 0.475], [0.2, 0.478], [0.0, 0.48]]);
    torus(m, &brass.part(2).at(0.0, 0.34, 0.0), 0.365, 0.025, 14, 5);
    for k in 0..4 {
        let a = k as f32 * 1.57 + 0.5;
        cord(m, &wood, 6, &[[sin(a) * 0.27, 0.26, cos(a) * 0.27, 0.10], [sin(a) * 0.40, 0.10, cos(a) * 0.40, 0.11], [sin(a) * 0.54, 0.0, cos(a) * 0.54, 0.085], [sin(a + 0.15) * 0.70, -0.05, cos(a + 0.15) * 0.70, 0.04]]);
    }
    let steel = pen(0x68647a, mat::SHELL).part(3);
    soft(m, &steel.at(0.0, 0.525, 0.0), 0.25, 0.05, 0.19, 0.03);
    lathe(m, &steel.size(1.25, 1.0, 0.9), 10, &[[0.17, 0.55], [0.11, 0.62], [0.10, 0.68], [0.16, 0.76]]);
    soft(m, &steel.part(4).at(-0.04, 0.84, 0.0), 0.30, 0.09, 0.15, 0.03);
    lathe(m, &steel.part(5).at(0.24, 0.85, 0.0).roll(-1.50).size(0.72, 1.0, 1.0), 10, &[[0.13, 0.0], [0.12, 0.10], [0.08, 0.24], [0.035, 0.34], [0.0, 0.37]]);
    plump(m, &pen(0xffb040, mat::GLOW).part(6).at(-0.10, 0.945, 0.0).pitch(-Q).roll(0.3), 20, 4, 0.03, |u| star(u, 5.0, 0.13, 0.062));
    lathe(m, &wood.ink(0xb07a54).part(7).at(0.02, 0.985, 0.10).yaw(2.0).pitch(1.45), 6, &[[0.0, -0.02], [0.022, 0.0], [0.018, 0.2], [0.024, 0.42], [0.0, 0.44]]);
    block(m, &iron.part(8).at(0.02, 0.985, 0.10).yaw(2.0), 0.0, 0.01, 0.0, 0.10, 0.045, 0.045);
    m.end();
    // The forge, 3 tall: a round furnace that sleeps while its fire glows.
    m.begin();
    let bulge = |y: f32| {
        let t = sat((y - 0.2) / 1.95);
        mix(1.16 + 0.16 * sin(t * PI), 0.42, t * t * t)
    };
    lathe(m, &pen(0x5a5262, mat::ROCK), 18, &[[1.52, -0.3], [1.52, 0.12], [1.44, 0.20], [1.1, 0.22]]);
    lathe(m, &pen(0x5a3a3a, mat::PLAIN).part(1), 18, &[[bulge(0.2), 0.15], [bulge(0.6), 0.6], [bulge(1.0), 1.0], [bulge(1.35), 1.35], [bulge(1.65), 1.65], [bulge(1.9), 1.9], [0.42, 2.15], [0.38, 2.7]]);
    let shell = |a: f32, y: f32, l: f32| v3(sin(a) * (bulge(y) + l), y + l * sat(y - 1.3), cos(a) * (bulge(y) + l));
    let front = |a: f32, y: f32| turn(0.0, a) * turn(0.0, a) + (y - 0.78) * (y - 0.78) * 0.55 > 0.27;
    bricks(m, &pen(0, mat::PLAIN).part(2), 7, 17, [0.22, 1.72], 0.05, shell, front, &brick);
    let stack = |a: f32, y: f32, l: f32| v3(sin(a) * (0.40 + l), y, cos(a) * (0.40 + l));
    bricks(m, &pen(0, mat::PLAIN).part(2), 3, 8, [2.12, 2.68], 0.04, stack, |_, _| true, &brick);
    torus(m, &pen(teal, mat::SHELL).part(6).at(0.0, 1.80, 0.0), bulge(1.80) + 0.01, 0.07, 22, 6);
    torus(m, &pen(teal, mat::SHELL).part(6).at(0.0, 2.10, 0.0), 0.43, 0.06, 16, 6);
    lathe(m, &brass.ink(0xc87848).part(7), 14, &[[0.34, 2.74], [0.52, 2.66], [0.55, 2.72], [0.46, 2.80], [0.36, 2.90], [0.37, 3.0], [0.30, 3.02], [0.28, 2.90]]);
    lathe(m, &pen(0xff8030, mat::GLOW).part(8), 10, &[[0.31, 2.93], [0.0, 2.95]]);
    // Its mouth: fire within an arch of stones.
    sheet(m, &pen(0, mat::GLOW).part(9), 10, 6, |u, v| {
        let x = (u - 0.5) * 1.04;
        let y = mix(0.30, 0.74 + 0.52 * (1.0 - 3.70 * x * x).max(0.0).sqrt(), v);
        v3(x, y, (1.40 * 1.40 - x * x).sqrt() - 0.055 - 0.10 * v)
    }, |u, v| mix_color(hex(0xffd860), hex(0xd83a18), sat(v * 0.75 + abs(u - 0.5) * 0.9 - 0.1)));
    for k in 0..9 {
        let a = (k as f32 - 4.0) / 4.0 * 1.62;
        let y = if k == 0 || k == 8 { 0.62 } else { 0.76 + 0.60 * cos(a) };
        let x = 0.61 * sin(a);
        soft(m, &pen([0xc9a48c, 0xb08c7c, 0xd8b8a0][k % 3], mat::PLAIN).part(10 + (k as u32 & 1)).at(x, y, 1.33 - 0.10 * (y - 0.6)).yaw(x * 0.45).roll(-a), 0.105, 0.115, 0.15, 0.035);
    }
    for s in [-1.0f32, 1.0] {
        soft(m, &pen(0xc9a48c, mat::PLAIN).part(12).at(s * 0.61, 0.38, 1.30).yaw(s * 0.27), 0.115, 0.13, 0.17, 0.035);
    }
    soft(m, &pen(0x6a6072, mat::PLAIN).part(13).at(0.0, 0.25, 1.42), 0.78, 0.07, 0.30, 0.04);
    for (k, a) in [[-0.24f32, 1.34, 0.34, 0.12], [0.22, 1.35, 0.30, 0.11], [0.0, 1.40, 0.44, 0.13]].iter().enumerate() {
        lathe(m, &pen(if k == 2 { 0xffe070 } else { 0xffa038 }, mat::GLOW).part(14 + (k as u32 & 1)).at(a[0], 0.31, a[1]).size(1.0, 1.0, 0.55), 8, &[[0.0, 0.0], [a[3], 0.10], [a[3] * 0.75, a[2] * 0.5], [a[3] * 0.25, a[2] * 0.82], [0.0, a[2]]]);
    }
    for k in 0..7 {
        let x = (k as f32 - 3.0) * 0.13;
        lump(m, &pen(if k % 3 == 1 { 0xff7428 } else { 0x453a44 }, if k % 3 == 1 { mat::GLOW } else { mat::PLAIN }).part(k as u32 & 1).at(x, 0.34, 1.45 + 0.05 * (k & 1) as f32).size(0.085, 0.07, 0.08), 6, 4, 0.4, 1.8, k as f32);
    }
    // Two closed eyes of brass.
    for s in [-1.0f32, 1.0] {
        let on = |x: f32, y: f32, l: f32| {
            let r = bulge(y) + 0.045 + l;
            [x, y, (r * r - x * x).sqrt(), 0.030]
        };
        let c = s * 0.40;
        cord(m, &brass.part(9), 6, &[on(c - 0.17, 1.66, 0.0), on(c - 0.10, 1.585, 0.02), on(c, 1.56, 0.02), on(c + 0.10, 1.585, 0.02), on(c + 0.17, 1.66, 0.0)]);
        for d in [-0.10f32, 0.0, 0.10] {
            let (a, b) = (on(c + d, 1.565 + abs(d) * 0.2, 0.02), on(c + d * 1.45, 1.48 + abs(d) * 0.25, 0.035));
            cord(m, &brass.part(9), 5, &[[a[0], a[1], a[2], 0.017], [b[0], b[1], b[2], 0.010]]);
        }
    }
    // A pipe for the bellows with a gauge, and tongs on a hook.
    cord(m, &brass.part(12), 8, &[[1.10, 0.62, 0.35, 0.10], [1.48, 0.62, 0.42, 0.10], [1.62, 0.72, 0.44, 0.10], [1.64, 1.10, 0.42, 0.10], [1.50, 1.34, 0.34, 0.10], [1.05, 1.40, 0.24, 0.10]]);
    torus(m, &pen(0xc87848, mat::SHELL).part(13).at(1.64, 0.92, 0.43), 0.11, 0.035, 10, 5);
    lathe(m, &brass.part(13).at(1.68, 0.92, 0.50).yaw(0.7).pitch(Q), 14, &[[0.12, 0.0], [0.17, 0.02], [0.18, 0.09], [0.15, 0.11]]);
    lathe(m, &pen(0xfff4dc, mat::PLAIN).part(14).at(1.68, 0.92, 0.50).yaw(0.7).pitch(Q), 14, &[[0.15, 0.095], [0.0, 0.10]]);
    block(m, &pen(0xd8483c, mat::PLAIN).part(15).at(1.68, 0.92, 0.50).yaw(0.7).roll(0.7), 0.0, 0.05, 0.11, 0.012, 0.06, 0.008);
    for s in [-1.0f32, 1.0] {
        cord(m, &iron.part(12), 5, &[[-1.22, 1.10, 0.62 + s * 0.10, 0.022], [-1.30, 0.66, 0.68 + s * 0.02, 0.022], [-1.32, 0.45, 0.69 - s * 0.07, 0.022], [-1.33, 0.30, 0.69 - s * 0.01, 0.018]]);
    }
    cord(m, &brass.part(13), 5, &[[-1.02, 1.12, 0.52, 0.03], [-1.28, 1.12, 0.66, 0.03]]);
    m.end();
    // A mine cart, 2 long. Its floor is at 0.52, its rim at 1.1.
    m.begin();
    let body = pen(teal, mat::PLAIN);
    let wall = [[0.36f32, 0.66f32, 0.40f32], [0.44, 0.78, 0.44], [0.50, 0.86, 0.66], [0.575, 0.95, 1.06], [0.56, 0.93, 1.10], [0.51, 0.88, 1.08], [0.43, 0.79, 0.62], [0.38, 0.72, 0.525], [0.0, 0.0, 0.52]];
    tub(m, &body, 32, &wall, 0.16, |_, k| if k > 4.5 { hex(0x7a5648) } else { hex(teal) });
    for (y, x, z) in [(1.08f32, 0.565f32, 0.94f32), (0.62, 0.50, 0.855)] {
        let mut way = [[0.0f32; 4]; 25];
        for (k, w) in way.iter_mut().enumerate() {
            let q = frame(k as f32 / 24.0 + 0.02, x, z, 0.16);
            *w = [q[0], y, q[1], if y > 1.0 { 0.048 } else { 0.032 }];
        }
        cord(m, &brass.part(1), 5, &way);
    }
    for s in [-1.0f32, 1.0] {
        for z in [-0.48f32, 0.48] {
            soft(m, &brass.part(2).at(s * 0.548, 0.84, z).roll(-s * 0.18), 0.022, 0.23, 0.055, 0.015);
            for y in [0.72f32, 0.96] {
                ball(m, &brass.ink(0xf6d08a).part(3).at(s * (0.49 + y * 0.095), y, z).size(0.02, 0.03, 0.03), 6, 4);
            }
            lathe(m, &iron.part(4).at(s * 0.42, 0.25, z).roll(-s * Q), 14, &[[0.0, -0.05], [0.20, -0.04], [0.25, -0.03], [0.29, -0.06], [0.29, -0.09], [0.25, 0.0], [0.24, 0.05], [0.18, 0.055], [0.16, 0.02], [0.08, 0.03], [0.07, 0.08], [0.0, 0.09]]);
            for k in 0..5 {
                let a = k as f32 / 5.0 * TAU;
                ball(m, &brass.part(5).at(s * 0.45, 0.25 + cos(a) * 0.12, z + sin(a) * 0.12).size(0.02, 0.026, 0.026), 6, 4);
            }
        }
        soft(m, &wood.part(6).at(s * 0.28, 0.37, 0.0), 0.06, 0.05, 0.92, 0.03);
        paw(m, &brass.ink(0xf0c878).part(7).at(s * 0.555, 0.87, 0.0).yaw(s * Q).pitch(0.18), 0.32);
        soft(m, &wood.part(6).at(0.0, 0.37, s * 0.93), 0.34, 0.06, 0.05, 0.03);
        lathe(m, &iron.part(8).at(0.0, 0.37, s * 0.96).pitch(s * Q), 8, &[[0.05, 0.0], [0.04, 0.05], [0.10, 0.06], [0.10, 0.09], [0.0, 0.10]]);
    }
    cord(m, &brass.part(9), 5, &[[0.0, 0.92, 0.90, 0.028], [0.0, 1.10, 1.02, 0.028], [0.0, 1.32, 1.00, 0.028], [0.0, 1.38, 1.12, 0.024]]);
    lantern(m, &pen(0, mat::PLAIN).at(0.0, 1.38, 1.13), 0.115, 0xffb050);
    m.end();
    // A cog of brass, one wide, that turns about z.
    m.begin();
    let tooth = |u: f32, out: f32, dip: f32| {
        let t = abs(fract(u * 12.0) - 0.5) * 2.0;
        mix(out, dip, smooth(0.42, 0.62, t))
    };
    sheet(m, &brass, 96, 8, |u, v| {
        let a = -u * TAU;
        // Around the rim: from the inside at the front over the teeth to the inside at the back.
        let k = min(v * 8.0 + 0.01, 8.0) as i32;
        let (r, z) = match k {
            0 => (0.60, 0.0),
            1 => (0.60, 0.10),
            2 => (0.64, 0.13),
            3 => (tooth(u, 0.95, 0.78), 0.13),
            4 => (tooth(u, 1.0, 0.82), 0.0),
            5 => (tooth(u, 0.95, 0.78), -0.13),
            6 => (0.64, -0.13),
            7 => (0.60, -0.10),
            _ => (0.60, 0.0),
        };
        v3(sin(a) * r, cos(a) * r, z)
    }, |_, _| hex(0xe0a84c));
    // The faces of the rim are flat, and its teeth stand out.
    let first = m.mesh[m.nm].v0;
    m.soften(first, 1.0);
    for z in [0.135f32, -0.135] {
        torus(m, &brass.ink(0xc87848).part(1).at(0.0, 0.0, z).pitch(Q), 0.70, 0.022, 26, 5);
    }
    for k in 0..5 {
        let a = k as f32 / 5.0 * TAU;
        let q = brass.ink(0xcf9440).part(2).roll(a);
        soft(m, &q.at(0.0, 0.40, 0.0), 0.075, 0.24, 0.07, 0.035);
        ball(m, &brass.ink(0xf6d08a).part(3).at(-sin(a + 0.63) * 0.70, cos(a + 0.63) * 0.70, 0.14).size(0.035, 0.035, 0.03), 7, 4);
        ball(m, &brass.ink(0xf6d08a).part(3).at(-sin(a + 0.63) * 0.70, cos(a + 0.63) * 0.70, -0.14).size(0.035, 0.035, 0.03), 7, 4);
    }
    lathe(m, &brass.part(4).at(0.0, 0.0, -0.20).pitch(Q), 14, &[[0.0, 0.0], [0.17, 0.01], [0.22, 0.06], [0.23, 0.20], [0.22, 0.34], [0.17, 0.39], [0.0, 0.40]]);
    for s in [-1.0f32, 1.0] {
        ball(m, &pen(teal, mat::SHELL).part(5).at(0.0, 0.0, s * 0.19).size(0.10, 0.10, 0.07), 10, 6);
    }
    m.end();
    // Columns of basalt, 2.4 tall at most.
    m.begin();
    for i in -2i32..3 {
        for j in -2i32..3 {
            let (x, z) = ((i as f32 + (j & 1) as f32 * 0.5) * 0.50, j as f32 * 0.433);
            let d = (x * x + z * z).sqrt();
            if d > 1.05 {
                continue;
            }
            let h = unit(hash2(i + 9, j + 40));
            let high = max(2.4 - 1.35 * d - 0.75 * h * sat(d * 3.0), 0.28);
            let c = [0x4f4a5a, 0x5c5566, 0x443f4e, 0x665e6c][(hash2(i, j) >> 9) as usize & 3];
            prism(m, &pen(c, mat::ROCK).part((i + 2 * j + 12) as u32 % 7).at(x + 0.02 * h, 0.0, z).yaw(0.5236), 0.272, high, 0.035);
        }
    }
    for (k, a) in [[0.95f32, 0.72, 0.09], [-1.05, 0.40, 0.11], [0.30, 1.12, 0.07], [-0.40, -1.10, 0.10]].iter().enumerate() {
        lump(m, &pen(if k == 2 { 0xff7a30 } else { 0x5c5566 }, if k == 2 { mat::GLOW } else { mat::ROCK }).part(8 + k as u32).at(a[0], a[2] * 0.4, a[1]).size(a[2] * 1.4, a[2], a[2] * 1.2), 7, 5, 0.4, 1.7, k as f32);
    }
    m.end();
    // A rock with crystals that glow, 0.9 tall.
    m.begin();
    lump(m, &pen(0x5c5566, mat::ROCK).at(0.0, 0.22, 0.0).size(0.52, 0.36, 0.46), 12, 8, 0.6, 1.7, 5.0);
    lump(m, &pen(0x4f4a5a, mat::ROCK).part(1).at(0.40, 0.08, 0.20).size(0.24, 0.20, 0.22), 9, 6, 0.6, 1.7, 9.0);
    lump(m, &pen(0x665e6c, mat::ROCK).part(1).at(-0.38, 0.08, 0.16).size(0.22, 0.18, 0.22), 9, 6, 0.6, 1.7, 13.0);
    for (k, a) in [[0.04f32, 0.0, 0.70, 0.13, 0.10, 0.0], [0.22, 0.05, 0.52, 0.10, -0.50, 0.1], [-0.18, 0.02, 0.56, 0.105, 0.52, 0.1], [0.05, 0.20, 0.44, 0.085, 0.05, 0.75], [-0.05, -0.2, 0.42, 0.09, 0.1, -0.7]].iter().enumerate() {
        let q = pen(if k & 1 == 0 { 0xff9a48 } else { 0x58e0d0 }, mat::GLOW).part(2 + k as u32).at(a[0], 0.24, a[1]).roll(a[4]).pitch(a[5]);
        shine(m, &q, a[2], a[3]);
    }
    for (k, a) in [[0.34f32, 0.36, 0.26], [-0.34, 0.30, 0.24], [0.02, 0.40, 0.36]].iter().enumerate() {
        shine(m, &pen(0xffd880, mat::GLOW).part(8 + k as u32).at(a[0], a[2] - 0.08, a[1]).pitch(0.7).roll(-a[0] * 1.4), 0.22, 0.05);
    }
    m.end();
    // The house of a mole, 2.8 tall: a mound with a round door.
    m.begin();
    let hill = |p: V3| {
        let q = v3(p.x / 1.75, (p.y - 0.05) / 1.95, p.z / 1.62);
        let dome = (q.len() - 1.0) * 1.5;
        let porch = limb(p, v3(0.0, 0.72, 0.6), v3(0.0, 0.70, 1.42), 0.95, 0.86);
        let heap = limb(p, v3(-0.75, 1.3, -0.35), v3(-0.72, 1.75, -0.35), 0.55, 0.40);
        let rough = 0.05 * (sin(p.x * 3.1 + p.y) + sin(p.z * 3.7 - p.y * 2.0));
        max(blend(blend(dome, porch, 0.35), heap, 0.3) + rough, p.z - 1.50)
    };
    let first = m.nv;
    melt(m, &pen(0x6a5a5c, mat::PLAIN), v3(-2.1, -0.35, -2.0), v3(2.1, 2.5, 2.0), 0.21, hill);
    paint(m, first, |p, c| {
        let turf = smooth(0.95, 1.55, p.y + 0.12 * sin(p.x * 2.6 + p.z * 1.9));
        mix_color(mix_color(hex(0x574a54), c, sat(p.y)), hex(0x5f9a78), turf)
    });
    // The door in its ring of stones.
    lathe(m, &wood.ink(0x3a2a34).part(1).at(0.0, 0.72, 1.44).pitch(Q), 20, &[[0.66, 0.0], [0.66, 0.05], [0.0, 0.06]]);
    for k in 0..5 {
        let x = (k as f32 - 2.0) * 0.236;
        let h = (0.60 * 0.60 - x * x).sqrt();
        soft(m, &wood.ink([0x3a9c98, 0x46aca4][k & 1]).part(2 + (k as u32 & 1)).at(x, 0.72, 1.53), 0.113, h, 0.045, 0.025);
    }
    for k in 0..13 {
        let a = k as f32 / 13.0 * TAU + 0.1;
        soft(m, &pen([0xb8a496, 0x9c8a84, 0xcdb9a6][k % 3], mat::PLAIN).part(4 + (k as u32 & 1)).at(sin(a) * 0.74, 0.72 + cos(a) * 0.74, 1.50).roll(-a), 0.155, 0.10, 0.13, 0.05);
    }
    for y in [0.48f32, 0.96] {
        soft(m, &brass.part(6).at(-0.24, y, 1.58), 0.26, 0.03, 0.02, 0.012);
        ball(m, &brass.part(6).at(0.04, y, 1.585).size(0.05, 0.05, 0.025), 7, 4);
    }
    ball(m, &pen(0xf6b0a0, mat::SHELL).part(7).at(0.34, 0.70, 1.62).size(0.075, 0.075, 0.075), 9, 6);
    paw(m, &brass.ink(0xf6d08a).part(7).at(0.0, 0.76, 1.58), 0.26);
    // Two windows that look sleepy under their hoods.
    for s in [-1.0f32, 1.0] {
        let q = pen(0, mat::WOOD).at(s * 1.18, 1.02, 1.12).yaw(s * 0.62).pitch(-0.24);
        window(m, &q, 0.27, 0xc98c40);
        m.dome(&pen(0xd8604a, mat::PLAIN).part(10).at(s * 1.18, 1.02, 1.12).yaw(s * 0.62).pitch(-0.24).at(0.0, 0.08, 0.0).size(0.37, 0.31, 0.30), 12, 5, 0.5, 1.0);
    }
    // A chimney with a bend.
    let bent = |a: f32, y: f32, l: f32| {
        let t = (y - 1.6) / 1.2;
        v3(-0.75 + 0.30 * sin(t * 3.0) - 0.16 * t + sin(a) * (0.23 + l), y, -0.35 + cos(a) * (0.23 + l))
    };
    sheet(m, &pen(0x5a3a3a, mat::PLAIN).part(11), 12, 6, |u, v| bent(u * TAU, 1.5 + v * 1.24, 0.0), |_, _| hex(0x5a3a3a));
    bricks(m, &pen(0, mat::PLAIN).part(11), 7, 7, [1.72, 2.68], 0.035, bent, |_, _| true, &brick);
    let top = bent(0.0, 2.7, 0.0) - v3(0.0, 0.0, 0.23);
    lathe(m, &brass.ink(0xc87848).part(8).at(top.x, 2.68, top.z).roll(-0.12), 12, &[[0.24, 0.0], [0.33, 0.0], [0.33, 0.07], [0.20, 0.13], [0.19, 0.20], [0.12, 0.20]]);
    // Steps, mushrooms on the roof, and a shovel at the wall.
    for (k, a) in [[0.0f32, 1.95, 0.42], [0.22, 2.45, 0.30]].iter().enumerate() {
        lathe(m, &pen(0x9c8a84, mat::ROCK).part(9 + k as u32).at(a[0], -0.10, a[1]), 11, &[[a[2], -0.2], [a[2], 0.13], [a[2] * 0.92, 0.17], [0.0, 0.175]]);
    }
    for (k, a) in [[0.62f32, 1.78, 0.30, 1.0], [0.84, 1.66, 0.12, 0.7], [0.22, 1.98, -0.45, 0.8]].iter().enumerate() {
        let q = pen(0xfff0da, mat::PLAIN).part(12).at(a[0], a[1] - 0.12, a[2]).roll(-0.25).size(a[3], a[3], a[3]);
        lathe(m, &q, 7, &[[0.06, 0.0], [0.045, 0.24]]);
        lathe(m, &q.ink([0xf0785a, 0xffb050, 0x58c0b8][k]).part(13), 10, &[[0.0, 0.20], [0.15, 0.17], [0.16, 0.22], [0.11, 0.31], [0.0, 0.35]]);
    }
    let spade = toward(&wood.ink(0xb07a54).part(14), v3(1.62, -0.05, 1.22), v3(1.40, 1.25, 0.78));
    lathe(m, &spade, 6, &[[0.0, 0.2], [0.035, 0.22], [0.03, 1.15], [0.0, 1.17]]);
    cord(m, &spade, 5, &[[-0.11, 1.18, 0.0, 0.03], [0.11, 1.18, 0.0, 0.03]]);
    plump(m, &spade.ink(0x7a7688).of(mat::SHELL).part(15).at(0.0, 0.18, 0.0), 16, 4, 0.03, |u| [-sin(u * TAU) * 0.15, cos(u * TAU) * 0.22 - if cos(u * TAU) < 0.0 { 0.05 } else { 0.0 }]);
    m.end();
    // Bellows on a stand, whose nozzle points to +z.
    m.begin();
    let board = |u: f32| {
        let t = u * TAU;
        // Round at the back and narrow at the front.
        let (x, z) = (-sin(t), cos(t));
        [x * (0.44 - 0.30 * smooth(-0.3, 1.0, z)), z * 0.62]
    };
    for (y, tilt, c) in [(0.62f32, 0.0f32, 0x7d5444), (0.70, 0.36, teal)] {
        // Both boards meet at the nozzle.
        let q = pen(c, mat::PLAIN).at(0.0, y, 0.60).pitch(tilt).at(0.0, 0.0, -0.60);
        plump(m, &q.part(if tilt > 0.0 { 1 } else { 0 }).pitch(-Q), 28, 6, 0.045, board);
        if tilt > 0.0 {
            torus(m, &brass.part(4).at(0.0, y, 0.60).pitch(tilt).at(0.0, 0.05, -0.72), 0.17, 0.022, 16, 5);
            plump(m, &brass.part(4).at(0.0, y, 0.60).pitch(tilt).at(0.0, 0.05, -0.72).pitch(-Q), 20, 4, 0.03, |u| star(u, 5.0, 0.12, 0.055));
        }
        cord(m, &wood.ink(0xb07a54).part(5), 6, &[[0.0, y + sin(tilt) * 1.12, -0.44 - 0.02 * tilt, 0.05], [0.0, y + sin(tilt) * 1.42, -0.86 + 0.1 * tilt, 0.045], [0.0, y + sin(tilt) * 1.62 + 0.02, -1.02 + 0.1 * tilt, 0.06]]);
    }
    // Leather in folds between them.
    sheet(m, &pen(0xb5684a, mat::PLAIN).part(2), 28, 12, |u, v| {
        let o = board(u);
        let z = -o[1];
        let fold = 0.90 + 0.10 * abs(sin(v * 4.0 * PI));
        let top = 0.70 + (0.60 - z) * 0.36;
        v3(o[0] * fold, mix(0.63, top, v), z * fold + 0.02)
    }, |_, v| mix_color(hex(0x8a4a3c), hex(0xd08a62), abs(sin(v * 4.0 * PI))));
    lathe(m, &brass.part(6).at(0.0, 0.68, 0.52).pitch(Q), 12, &[[0.14, 0.0], [0.15, 0.10], [0.09, 0.18], [0.06, 0.42], [0.085, 0.46], [0.075, 0.50], [0.0, 0.48]]);
    for s in [-1.0f32, 1.0] {
        cord(m, &wood.part(7), 7, &[[s * 0.26, 0.58, -0.30, 0.06], [s * 0.36, -0.1, -0.52, 0.065]]);
        cord(m, &wood.part(7), 7, &[[s * 0.15, 0.58, 0.32, 0.055], [s * 0.30, -0.1, 0.46, 0.06]]);
        cord(m, &wood.ink(0x94664f).part(8), 5, &[[s * 0.32, 0.18, -0.44, 0.035], [s * 0.255, 0.22, 0.40, 0.035]]);
    }
    cord(m, &wood.ink(0x94664f).part(8), 5, &[[-0.33, 0.14, -0.45, 0.035], [0.33, 0.14, -0.45, 0.035]]);
    m.end();
    // The timbers of a mine's mouth, 3.2 tall; its way is 2.3 wide and 2.65 high.
    m.begin();
    for s in [-1.0f32, 1.0] {
        lump(m, &pen(0x5c5566, mat::ROCK).part(1).at(s * 1.42, 0.0, 0.0).size(0.36, 0.26, 0.38), 9, 6, 0.5, 1.5, 3.0 + s);
        cord(m, &wood, 9, &[[s * 1.46, -0.3, 0.0, 0.21], [s * 1.38, 1.3, 0.02, 0.19], [s * 1.33, 2.78, 0.0, 0.18]]);
        cord(m, &wood.ink(0x946652).part(2), 7, &[[s * 1.36, 1.95, 0.04, 0.10], [s * 0.72, 2.74, 0.04, 0.10]]);
        for y in [0.72f32, 2.42] {
            torus(m, &brass.part(3).at(s * (1.425 - y * 0.035), y, 0.01).roll(s * 0.04), 0.205, 0.035, 12, 5);
        }
        ball(m, &brass.part(3).at(s * 0.80, 2.63, 0.14).size(0.045, 0.045, 0.03), 7, 4);
        // Pegs with a rope and a pick.
        cord(m, &wood.ink(0xb07a54).part(4), 5, &[[s * 1.36, 1.62, 0.14, 0.03], [s * 1.36, 1.66, 0.34, 0.03]]);
    }
    cord(m, &wood.ink(0x8a5f4c).part(5), 10, &[[-1.86, 2.86, 0.0, 0.17], [-0.6, 2.92, 0.0, 0.20], [0.6, 2.90, 0.0, 0.20], [1.86, 2.82, 0.0, 0.17]]);
    for s in [-1.0f32, 1.0] {
        lathe(m, &wood.ink(0xd8aa7c).part(6).at(s * 1.93, if s < 0.0 { 2.86 } else { 2.82 }, 0.0).roll(-s * Q), 10, &[[0.155, 0.0], [0.14, 0.055], [0.0, 0.06]]);
    }
    for (k, x) in [-1.2f32, -0.42, 0.40, 1.2].iter().enumerate() {
        cord(m, &wood.ink([0xa87458, 0x946652][k & 1]).part(7 + (k as u32 & 1)), 7, &[[*x, 3.14, -0.62, 0.11], [*x + 0.03, 3.13, 0.42, 0.10]]);
    }
    // A board that shows whose mine it is.
    soft(m, &wood.ink(0xd0a070).part(9).at(0.0, 2.88, 0.24).roll(0.04), 0.50, 0.19, 0.045, 0.035);
    paw(m, &pen(teal, mat::PLAIN).part(10).at(0.0, 2.90, 0.29).roll(0.04), 0.30);
    for s in [-1.0f32, 1.0] {
        ball(m, &brass.part(11).at(s * 0.40, 2.88 + s * 0.016, 0.29).size(0.03, 0.03, 0.02), 6, 4);
    }
    cord(m, &brass.part(12), 5, &[[-0.66, 2.84, 0.12, 0.022], [-0.66, 2.72, 0.36, 0.022], [-0.66, 2.62, 0.36, 0.018]]);
    lantern(m, &pen(0, mat::PLAIN).at(-0.66, 2.62, 0.36), 0.16, 0xffb050);
    for j in 0..3 {
        torus(m, &pen(0xd9bc8c, mat::PLAIN).part(13 + (j & 1)).at(1.36, 1.44 - 0.02 * j as f32, 0.24 + 0.04 * j as f32).pitch(Q).size(0.8, 1.0, 1.1), 0.21, 0.03, 14, 5);
    }
    let pick = toward(&wood.ink(0xb07a54).part(13), v3(-1.12, -0.02, 0.62), v3(-1.42, 1.25, 0.26));
    lathe(m, &pick, 6, &[[0.0, 0.0], [0.04, 0.01], [0.03, 1.12], [0.0, 1.14]]);
    cord(m, &pick.ink(0x7a7688).of(mat::SHELL).part(14), 6, &[[-0.36, 0.90, 0.0, 0.012], [-0.18, 1.02, 0.0, 0.035], [0.0, 1.06, 0.0, 0.05], [0.18, 1.02, 0.0, 0.035], [0.36, 0.90, 0.0, 0.012]]);
    shine(m, &pen(0x58e0d0, mat::GLOW).part(10).at(1.72, 0.10, 0.26).roll(-0.4).pitch(0.2), 0.34, 0.07);
    shine(m, &pen(0xffa048, mat::GLOW).part(11).at(1.60, 0.10, 0.36).pitch(0.5), 0.24, 0.055);
    m.end();
    // A tall chimney that lost its way, 5 tall.
    m.begin();
    let way = |y: f32| {
        let t = y / 5.0;
        v3(0.42 * sin(t * 6.4) * (0.35 + t), 0.0, 0.12 * sin(t * 5.0 + 1.0) * t)
    };
    let wide = |y: f32| 0.56 - 0.045 * y + 0.22 * sat(1.0 - y / 0.5) * sat(1.0 - y / 0.5);
    let pipe = |a: f32, y: f32, l: f32| way(y) + v3(sin(a) * (wide(y) + l), y, cos(a) * (wide(y) + l));
    sheet(m, &pen(0x5a3a3a, mat::PLAIN), 16, 16, |u, v| pipe(u * TAU, -0.3 + v * 4.9, 0.0), |_, _| hex(0x5a3a3a));
    bricks(m, &pen(0, mat::PLAIN).part(1), 19, 9, [0.0, 4.36], 0.045, pipe, |_, _| true, &brick);
    let top = way(4.4);
    let q = pen(0xc9a48c, mat::PLAIN).at(top.x, 4.34, top.z).roll(0.10);
    lathe(m, &q.part(5), 14, &[[0.36, 0.0], [0.50, 0.02], [0.52, 0.12], [0.44, 0.17], [0.42, 0.26], [0.0, 0.27]]);
    for (k, a) in [[-0.17f32, 0.05, 0.50, 0.13], [0.16, -0.06, 0.38, 0.12]].iter().enumerate() {
        lathe(m, &q.ink([teal, 0xd87850][k]).part(6 + k as u32).at(a[0], 0.24, a[1]), 11, &[[a[3], 0.0], [a[3] * 0.9, a[2] * 0.7], [a[3] * 1.15, a[2] * 0.86], [a[3] * 1.12, a[2]], [a[3] * 0.8, a[2] * 0.98]]);
        lathe(m, &q.ink(0xff7a30).of(mat::GLOW).part(8).at(a[0], 0.24 + a[2] * 0.92, a[1]), 9, &[[a[3] * 0.88, 0.0], [0.0, 0.01]]);
    }
    for y in [1.35f32, 3.1] {
        let c = way(y);
        torus(m, &brass.part(9).at(c.x, y, c.z), wide(y) + 0.045, 0.035, 18, 5);
    }
    // Rungs up its front, and a small window for whoever keeps the fire.
    for k in 0..9 {
        let y = 1.75 + k as f32 * 0.30;
        let c = pipe(-0.75, y, 0.0);
        let d = v3(sin(-0.75), 0.0, cos(-0.75));
        let e = v3(cos(-0.75), 0.0, -sin(-0.75)) * 0.14;
        cord(m, &brass.part(10), 4, &[[c.x - e.x, y, c.z - e.z, 0.02], [c.x - e.x + d.x * 0.13, y, c.z - e.z + d.z * 0.13, 0.02], [c.x + e.x + d.x * 0.13, y, c.z + e.z + d.z * 0.13, 0.02], [c.x + e.x, y, c.z + e.z, 0.02]]);
    }
    let c = pipe(0.35, 0.95, 0.03);
    window(m, &pen(0, mat::WOOD).at(c.x, c.y, c.z).yaw(0.35), 0.20, 0xc98c40);
    m.end();
}

// ---------------------------------------------------------------- Firefly Hollow

/// One leaf of a fern: pairs of leaflets along a bent stem.
fn frond(m: &mut Meshes, p: &Pen, len: f32, open: f32, curl: f32, pairs: u32, low: u32, high: u32) {
    let k = len / curl;
    let at = |v: f32| {
        let a = open + curl * v;
        (v3(0.0, k * (sin(a) - sin(open)), k * (cos(open) - cos(a))), v3(0.0, cos(a), sin(a)))
    };
    sheet(m, p, 1, 6, |u, v| at(v).0 + v3((0.5 - u) * 0.05 * (1.15 - v), 0.0, 0.0), |_, v| mix_color(hex(low), hex(high), v));
    for i in 0..pairs {
        let v = 0.12 + 0.88 * i as f32 / (pairs - 1) as f32;
        let (o, d) = at(v);
        let up = v3(0.0, d.z, -d.y);
        let long = len * 0.24 * max(sin(PI * (0.20 + 0.80 * v)), 0.02).sqrt() * (1.0 - 0.35 * v) + 0.02;
        let wide = len * 0.40 / pairs as f32;
        let c = mix_color(hex(low), hex(high), v);
        let tip = mix_color(c, hex(high), 0.6);
        for s in [-1.0f32, 1.0] {
            // Leaflets lean to the tip and let their ends hang.
            let out = (v3(s, 0.0, 0.0) + d * 0.45).norm();
            let first = m.vert(p, o - d * (wide * 0.9), up, 0.0, 0.0, c);
            let n = (up + out * 0.25).norm();
            m.vert(p, o + d * (wide * 0.9), up, 0.0, 0.0, c);
            m.vert(p, o + out * (long * 0.5) - d * (wide * 0.75) + up * (0.06 * long), n, 0.0, 0.0, c);
            m.vert(p, o + out * (long * 0.6) + d * (wide * 0.65) + up * (0.06 * long), n, 0.0, 0.0, tip);
            m.vert(p, o + out * long - up * (long * 0.16), n, 0.0, 0.0, tip);
            for [x, y, z] in [[0, 1, 3], [0, 3, 2], [2, 3, 4]] {
                if s > 0.0 { m.tri(first + x, first + y, first + z) } else { m.tri(first + x, first + z, first + y) }
            }
        }
    }
}
fn hollow(m: &mut Meshes) {
    let bark = pen(0x6e5452, mat::WOOD);
    // A fern, 1.4 tall.
    m.begin();
    for k in 0..9 {
        let h = unit(hash2(k, 61));
        let inner = k >= 6;
        let q = pen(0, mat::CLOTH).part(k as u32 % 4).yaw(k as f32 * 1.047 + if inner { 0.5 } else { 0.0 } + 0.3 * h).at(0.0, -0.03, 0.05);
        frond(m, &q, if inner { 1.92 } else { 1.72 + 0.3 * h }, if inner { 0.06 } else { 0.32 + 0.15 * h }, if inner { 1.15 + 0.3 * h } else { 1.65 + 0.3 * h }, 11, 0x1f6a5c, 0x7cc88a);
    }
    // Two that are still rolled up, and motes of light.
    for (a, h) in [(0.6f32, 0.62f32), (3.4, 0.46)] {
        let mut way = [[0.0f32; 4]; 16];
        for (k, w) in way.iter_mut().enumerate() {
            let t = k as f32 / 15.0;
            let q = max(t - 0.35, 0.0) / 0.65;
            let r = 0.085 * (1.0 - 0.80 * q);
            let b = q * 8.5;
            *w = if t < 0.35 { [0.0, h * t / 0.35, 0.03 + 0.05 * t, 0.020] } else { [0.0, h + sin(b) * r, 0.0475 + 0.085 - cos(b) * r, 0.020 - 0.008 * q] };
        }
        cord(m, &pen(0x7cc88a, mat::CLOTH).part(5).yaw(a), 5, &way);
    }
    for k in 0..5 {
        let a = k as f32 * 2.4 + 0.4;
        ball(m, &pen(0xc8ffb0, mat::GLOW).part(6).at(sin(a) * (0.35 + 0.08 * k as f32), 0.42 + 0.17 * k as f32, cos(a) * (0.35 + 0.08 * k as f32)).size(0.022, 0.022, 0.022), 6, 4);
    }
    let k = m.end();
    m.mesh[k].two = 1;
    // Slender mushrooms that glow, 2.6 tall.
    m.begin();
    for (k, a) in [[0.0f32, 0.0, 2.02, 0.56, 0.10, 0.12], [0.62, 0.22, 1.42, 0.42, 0.22, 0.10], [-0.56, 0.32, 1.62, 0.44, -0.20, 0.10], [0.20, 0.66, 0.78, 0.32, 0.10, 0.08], [-0.24, -0.52, 1.10, 0.36, -0.12, 0.09], [-0.66, 0.78, 0.42, 0.22, -0.06, 0.06]].iter().enumerate() {
        let [x, z, h, r, lean, thick] = *a;
        let violet = k & 1 == 1;
        let (cap, rim, glow) = if violet { (0x6a4fa8, 0xc08ae8, 0xd488ff) } else { (0x1f7c88, 0x54d0c0, 0x5cf4d4) };
        let q = pen(0xd8e4e0, mat::PLAIN).at(x, 0.0, z);
        let first = m.nv;
        cord(m, &q.part(k as u32 & 1), 8, &[[0.0, -0.15, 0.0, thick * 1.7], [-lean * 0.35, h * 0.33, 0.03, thick], [lean * 0.4, h * 0.72, -0.03, thick * 0.75], [lean, h + 0.05, 0.0, thick * 0.8]]);
        m.tint_by_height(first, if violet { 0x8a78b8 } else { 0x5c9aa0 }, 0xf0f8ee);
        let c = q.at(lean, h, 0.0).roll(-lean * 0.9).size(r, r, r);
        lathe(m, &c.ink(0xe4f2ec).part(2 + (k as u32 & 1)), 10, &[[0.16, -0.42], [0.40, -0.52], [0.20, -0.36]]);
        // Gills of light under the bell.
        lathe(m, &c.ink(glow).of(mat::GLOW).part(4), 16, &[[0.12, 0.30], [0.60, 0.12], [0.93, -0.07]]);
        let first = m.nv;
        lathe(m, &c.ink(cap).part(5 + (k as u32 & 1)), 16, &[[0.93, -0.08], [1.0, -0.04], [0.98, 0.10], [0.80, 0.46], [0.50, 0.76], [0.20, 0.92], [0.0, 0.96]]);
        m.tint_by_height(first, rim, cap);
        for j in 0..7 {
            let b = j as f32 * 2.4 + k as f32;
            let t = 0.28 + 0.55 * j as f32 / 7.0;
            let (sr, sy) = (0.99 - 0.80 * t * t, 0.92 * t - 0.02);
            ball(m, &c.ink(glow).of(mat::GLOW).part(7).at(sin(b) * sr, sy, cos(b) * sr).yaw(b).pitch(-0.45 - 0.75 * t).size(0.13 - 0.05 * t, 0.13 - 0.05 * t, 0.05), 7, 4);
        }
        torus(m, &c.ink(glow).of(mat::GLOW).part(8).at(0.0, -0.06, 0.0), 0.965, 0.028, 18, 5);
    }
    for k in 0..6 {
        let a = k as f32 * 1.05;
        petal(m, &pen(0, mat::PLAIN).part(9 + (k as u32 & 1)).at(sin(a) * 0.35, -0.05, cos(a) * 0.35).yaw(a), 4, [0.34, 0.07, 0.4], [0.7, 0.8, 0.5], 0x1f6a5c, 0x6cbc88);
    }
    let k = m.end();
    m.mesh[k].two = 1;
    // A vine that hangs 3 down from the origin, with small bells of light.
    m.begin();
    let sway = |y: f32| v3(0.16 * sin(y * 1.9), y, 0.10 * sin(y * 2.7 + 1.0));
    for s in [0.0f32, PI] {
        let mut way = [[0.0f32; 4]; 17];
        for (k, w) in way.iter_mut().enumerate() {
            let y = -(k as f32) / 16.0 * 2.85;
            let (c, g) = (sway(y), y * 5.0 + s);
            let r = 0.030 * (1.0 + y * 0.25);
            *w = [c.x + sin(g) * r, y, c.z + cos(g) * r, 0.026 * (1.0 + y * 0.24)];
        }
        cord(m, &pen(if s == 0.0 { 0x2f7a5c } else { 0x3f6a52 }, mat::PLAIN).part((s > 0.0) as u32), 4, &way);
    }
    for k in 0..15 {
        let y = -0.12 - k as f32 * 0.185;
        let c = sway(y);
        let h = unit(hash2(k, 91));
        petal(m, &pen(0, mat::CLOTH).part(2 + k as u32 % 4).at(c.x, y, c.z).yaw(k as f32 * 2.4), 4, [0.22 + 0.10 * h - 0.05 * (k as f32 / 15.0), 0.075, 0.42], [1.3 + 0.3 * h, 1.1, 0.35], 0x2a7a62, 0x86cc84);
    }
    for k in 0..8 {
        let y = -0.42 - k as f32 * 0.34;
        let (c, a) = (sway(y), k as f32 * 2.2 + 0.8);
        let (dx, dz, d) = (sin(a), cos(a), 0.17);
        let e = v3(c.x + dx * d, y - 0.08, c.z + dz * d);
        cord(m, &pen(0x3f8a5c, mat::PLAIN).part(6), 3, &[[c.x, y, c.z, 0.012], [c.x + dx * d * 0.7, y + 0.05, c.z + dz * d * 0.7, 0.010], [e.x, e.y, e.z, 0.010]]);
        let (r, tone) = (0.080 - 0.003 * k as f32, [0x6cf0c4, 0xffd070, 0xc48cff][k % 3]);
        let q = pen(tone, mat::GLOW).part(7 + (k as u32 & 1)).at(e.x, e.y, e.z).roll(-dx * 0.25).pitch(dz * 0.25);
        let first = m.nv;
        lathe(m, &q, 9, &[[r * 1.25, -r * 2.2], [r * 0.92, -r * 1.9], [r * 0.86, -r * 1.1], [r * 0.6, -r * 0.35], [0.0, 0.0]]);
        paint(m, first, |p, c| mix_color(0xffffff, c, sat((e.y - p.y) / (r * 1.6))));
        ball(m, &q.ink(0xffffff).part(9).at(0.0, -r * 2.0, 0.0).size(r * 0.28, r * 0.36, r * 0.28), 6, 4);
        lathe(m, &q.ink(0x3f8a5c).of(mat::PLAIN).part(10), 6, &[[r * 0.72, -r * 0.55], [r * 0.45, -r * 0.05], [0.0, r * 0.12]]);
    }
    // Where it holds on.
    for k in 0..6 {
        petal(m, &pen(0, mat::CLOTH).part(11 + (k as u32 & 1)).at(0.0, 0.02, 0.0).yaw(k as f32 * 1.047), 4, [0.30, 0.09, 0.42], [1.45, 0.6, 0.3], 0x2a7a62, 0x6cbc7c);
    }
    let k = m.end();
    m.mesh[k].two = 1;
    // The oldest tree of the valley, 14 tall.
    m.begin();
    let axis = |y: f32| v3(0.75 * sin(y * 0.52), y, 0.45 * sin(y * 0.45 + 0.6) - 0.25);
    let limbs: [[[f32; 4]; 4]; 5] = [
        [[0.3, 6.3, -0.1, 0.62], [1.9, 7.6, 0.6, 0.46], [3.2, 9.3, 0.7, 0.32], [3.8, 10.6, 0.5, 0.20]],
        [[0.2, 6.0, 0.0, 0.60], [-1.6, 7.4, 0.7, 0.44], [-2.9, 9.0, 0.6, 0.30], [-3.7, 10.2, 0.7, 0.18]],
        [[0.0, 6.4, -0.2, 0.55], [-0.6, 8.0, -1.6, 0.42], [-0.7, 9.6, -2.6, 0.28], [-0.4, 10.6, -3.1, 0.18]],
        [[0.0, 6.8, 0.0, 0.60], [0.3, 8.6, 0.3, 0.46], [-0.3, 10.4, 0.2, 0.32], [0.0, 12.0, 0.0, 0.2]],
        [[0.9, 4.6, 0.3, 0.40], [2.1, 5.3, 1.1, 0.26], [3.0, 5.4, 1.3, 0.18], [3.7, 6.1, 1.4, 0.12]],
    ];
    let trunk = |p: V3| {
        let c = axis(clamp(p.y, -1.0, 7.0));
        let (x, z) = (p.x - c.x, p.z - c.z);
        let r = (x * x + z * z).sqrt();
        let y = clamp(p.y, -0.5, 7.0);
        // Strands that wind about each other, and a wide foot.
        let foot = sat(1.0 - y / 2.6);
        let wide = 1.02 - 0.055 * y + 0.62 * foot * foot * foot;
        let turn = atan2(x, z) * 5.0 + y * 1.35;
        let mut d = (r - wide - (0.13 + 0.10 * foot) * sin(turn) * sat(r * 1.5)) * 0.8 + max(p.y - 7.0, 0.0);
        for a in limbs.iter() {
            if p.y < 3.6 {
                break;
            }
            for j in 0..3 {
                let (b, c) = (a[j], a[j + 1]);
                d = blend(d, limb(p, v3(b[0], b[1], b[2]), v3(c[0], c[1], c[2]), b[3], c[3]), 0.35);
            }
        }
        if p.y < 1.9 {
            for k in 0..7 {
                let a = k as f32 * 0.8976 + 0.35 + 0.2 * sin(k as f32 * 2.0);
                let b = a + 0.38 * if k & 1 == 0 { 1.0 } else { -0.7 };
                let far = 3.55 + 0.45 * sin(k as f32 * 1.7);
                d = blend(d, limb(p, v3(sin(a) * 0.9, 1.25, cos(a) * 0.9), v3(sin(a) * 2.2, 0.26, cos(a) * 2.2), 0.52, 0.42), 0.30);
                d = blend(d, limb(p, v3(sin(a) * 2.2, 0.26, cos(a) * 2.2), v3(sin(b) * far, -0.16, cos(b) * far), 0.42, 0.20), 0.20);
            }
        }
        d
    };
    let first = m.nv;
    melt(m, &bark, v3(-4.4, -0.5, -4.4), v3(4.4, 12.4, 4.4), 0.44, trunk);
    paint(m, first, |p, c| {
        let moss = smooth(1.6, 0.0, p.y + 0.4 * sin(p.x * 2.0 + p.z * 3.0)) * 0.55;
        mix_color(mix_color(c, hex(0x8d6f66), sat(p.y / 9.0)), hex(0x3f7f66), moss)
    });
    // Hollows with a light inside, wherever the bark is.
    for (k, h) in [[2.05f32, 0.05, 0.62, 0.78], [4.3, 0.62, 0.30, 0.38], [5.0, -0.42, 0.26, 0.34], [3.5, -0.95, 0.22, 0.28], [3.9, 2.9, 0.34, 0.42], [2.6, 4.2, 0.26, 0.34]].iter().enumerate() {
        let [y, a, w, t] = *h;
        let c = axis(y);
        let d = v3(sin(a), 0.0, cos(a));
        let mut r = 3.4;
        for _ in 0..14 {
            r -= trunk(c + d * r) * 0.9;
        }
        let o = c + d * (r - 0.06);
        let q = pen(0xffc060, mat::GLOW).part(1).at(o.x, o.y, o.z).yaw(a);
        let first = m.nv;
        ball(m, &q.size(w, t, 0.16), 14, 8);
        paint(m, first, |p, c| mix_color(c, hex(0xffefb0), sat(1.0 - (p - o).len() / t)));
        torus(m, &bark.ink(0x8d6f66).part(2).at(o.x, o.y, o.z).yaw(a).pitch(Q).size(w, 1.0, t), 1.05, if k == 0 { 0.17 } else { 0.22 }, 16, 6);
        if k == 0 {
            // A doorstep of mushrooms.
            for j in 0..3 {
                let b = a + (j as f32 - 1.0) * 0.42;
                let e = c + v3(sin(b), 0.0, cos(b)) * (r + 0.02) - UP * (0.98 + 0.10 * abs(j as f32 - 1.0));
                lathe(m, &pen([0x54d0c0, 0xc08ae8, 0x54d0c0][j], mat::PLAIN).part(3 + (j as u32 & 1)).at(e.x, e.y, e.z), 11, &[[0.0, -0.10], [0.34, -0.03], [0.40, 0.03], [0.30, 0.10], [0.0, 0.13]]);
            }
        }
    }
    // Lights that hang from the boughs.
    for (k, a) in [[2.9f32, 8.0, 1.6, 2.2], [-2.6, 7.9, 1.7, 2.6], [3.7, 6.0, 1.42, 1.3], [-1.9, 8.2, -2.2, 2.4], [1.4, 8.2, 2.6, 3.0], [2.6, 8.4, -2.0, 2.1]].iter().enumerate() {
        let y = a[1] - a[3];
        cord(m, &pen(0x3f6a52, mat::PLAIN).part(4), 3, &[[a[0], a[1], a[2], 0.022], [a[0] + 0.05, a[1] - a[3] * 0.5, a[2], 0.020], [a[0], y, a[2], 0.018]]);
        let tone = [0xffe49a, 0x9affd8, 0xffc878, 0xd8a8ff][k % 4];
        lathe(m, &pen(tone, mat::GLOW).part(5).at(a[0], y, a[2]), 9, &[[0.0, -0.36], [0.13, -0.30], [0.17, -0.18], [0.08, -0.04], [0.0, 0.0]]);
        lathe(m, &pen(0x3f8a5c, mat::PLAIN).part(6).at(a[0], y, a[2]), 6, &[[0.13, -0.10], [0.06, 0.0], [0.0, 0.05]]);
    }
    let first = m.nv;
    // Each part of the crown has a number of its own, as sprays of leaves need it.
    for (k, b) in [[0.0f32, 12.0, 0.0, 2.15], [2.1, 11.3, 0.8, 1.85], [-2.1, 11.2, 0.8, 1.85], [0.4, 11.0, -2.1, 1.9], [0.1, 10.6, 2.3, 1.7], [4.2, 10.1, 0.7, 1.75], [-4.2, 9.9, 0.8, 1.75], [3.0, 9.9, -2.3, 1.7], [-2.9, 10.0, -2.3, 1.75], [0.0, 9.7, -3.8, 1.55], [2.9, 9.3, 2.6, 1.45], [-2.7, 9.2, 2.7, 1.45], [5.3, 9.2, -0.7, 1.05], [-5.3, 9.0, -0.6, 1.1], [3.8, 6.8, 1.4, 1.0]].iter().enumerate() {
        lump(m, &pen(0, mat::LEAF).part(1 + k as u32).at(b[0], b[1], b[2]).size(b[3] * 1.10, b[3] * 0.84, b[3] * 1.10), 14, 9, 0.42, 2.6, k as f32 * 3.1);
    }
    m.tint_by_height(first, 0x1f5f5e, 0x6fc48c);
    m.end();
    // A stack of hay, 1.9 tall.
    m.begin();
    let straw = pen(0xe0b45c, mat::PLAIN);
    let hay = |v: f32| (1.0 - v * v * v).max(0.0).sqrt() * (1.12 + 0.20 * v) * (1.0 - 0.30 * v);
    let first = m.nv;
    sheet(m, &straw, 64, 10, |u, v| {
        let j = unit(hash2((u * 64.0 + 0.5) as i32 % 64, (v * 10.0 + 0.5) as i32 * 7 + 3));
        let r = hay(v) * (0.97 + 0.07 * j);
        v3(sin(u * TAU) * r, -0.1 + 1.78 * v + if v < 0.95 { 0.05 * j } else { 0.0 }, cos(u * TAU) * r)
    }, |u, v| {
        let j = unit(hash2((u * 64.0 + 0.5) as i32 % 64, (v * 10.0 + 0.5) as i32 * 3 + 9));
        mix_color(hex(0xa8743c), hex(0xf6d480), sat(0.15 + 0.45 * v + 0.55 * j))
    });
    m.soften(first as u32, 0.6);
    for y in [0.72f32, 1.14] {
        let r = hay((y + 0.1) / 1.78) + 0.034;
        let mut way = [[0.0f32; 4]; 25];
        for (k, w) in way.iter_mut().enumerate() {
            let a = k as f32 / 24.0 * TAU;
            *w = [sin(a) * r, y + 0.03 * sin(a * 3.0), cos(a) * r, 0.035];
        }
        cord(m, &pen(0x8a5a48, mat::PLAIN).part(1), 5, &way);
    }
    for k in 0..26 {
        let (h, a) = (unit(hash2(k, 17)), k as f32 * 2.4);
        let y = 0.05 + 1.35 * k as f32 / 26.0;
        let r = 1.08 - 0.32 * (y / 1.4) * (y / 1.4);
        let r = min(r, hay((y + 0.1) / 1.78) - 0.02);
        petal(m, &straw.part(2 + k as u32 % 4).at(sin(a) * r, y, cos(a) * r).yaw(a + (h - 0.5) * 1.5), 2, [0.24 + 0.12 * h, 0.022, 0.4], [1.0 + 0.9 * h, 0.8, 0.0], 0xc08a48, 0xffe49c);
    }
    lathe(m, &bark.ink(0x94705c).part(6).at(0.0, 1.45, 0.0).roll(0.06), 7, &[[0.05, 0.0], [0.045, 0.62], [0.0, 0.64]]);
    for s in [0.0f32, 1.0] {
        sheet(m, &pen(0x6a4fa8, mat::CLOTH).part(7), 5, 3, |u, v| {
            let q = if s == 0.0 { u } else { 1.0 - u };
            v3(-0.03 + q * 0.42, 1.80 + (v - 0.5) * 0.24 * (1.0 - q * 0.9) - 0.05 * q, 0.05 * sin(q * 7.0) + 0.004 * (s - 0.5))
        }, |_, _| hex(0x9a78d8));
    }
    // Somebody has slept in here.
    ball(m, &straw.ink(0x9a6c40).part(8).at(0.32, 0.36, 0.98).yaw(0.32).size(0.40, 0.33, 0.16), 14, 8);
    torus(m, &straw.ink(0xf6d480).part(9).at(0.33, 0.36, 1.03).yaw(0.32).pitch(Q).size(0.42, 1.0, 0.35), 1.0, 0.075, 18, 6);
    let k = m.end();
    m.mesh[k].two = 1;
    // A round puff that gives off spores, 0.8 tall.
    m.begin();
    lathe(m, &pen(0xd8e4d8, mat::PLAIN), 9, &[[0.15, -0.1], [0.10, 0.06], [0.09, 0.2]]);
    let first = m.nv;
    lump(m, &pen(0xc8a8f0, mat::PUFF).part(1).at(0.0, 0.46, 0.0).size(0.35, 0.33, 0.35), 18, 12, 0.10, 2.0, 7.0);
    m.tint_by_height(first, 0x7a5cc8, 0xdcb0f8);
    for k in 0..22 {
        let t = (k as f32 + 0.5) / 22.0;
        let (y, a) = (1.0 - 1.72 * t, k as f32 * 2.4);
        let r = (1.0 - y * y).sqrt();
        let q = pen(0xfff0c8, mat::GLOW).part(2 + (k as u32 & 1)).at(sin(a) * r * 0.352, 0.46 + y * 0.332, cos(a) * r * 0.352);
        ball(m, &q.size(0.028, 0.028, 0.028), 6, 4);
    }
    lathe(m, &pen(0x9a78d8, mat::PLAIN).part(4).at(0.0, 0.765, 0.0), 9, &[[0.10, 0.0], [0.085, 0.04], [0.055, 0.045], [0.04, 0.01]]);
    for k in 0..7 {
        petal(m, &pen(0, mat::CLOTH).part(5 + (k as u32 & 1)).at(0.0, -0.01, 0.0).yaw(k as f32 * 0.8976), 5, [0.40, 0.085, 0.5], [0.95, 0.9, 0.45], 0x1f6a5c, 0x6cc494);
    }
    for (x, z, r) in [(0.36f32, 0.16f32, 0.10f32), (-0.30, 0.26, 0.075)] {
        lathe(m, &pen(0xd8e4d8, mat::PLAIN).part(7).at(x, 0.0, z), 6, &[[0.03, -0.05], [0.022, 0.10]]);
        ball(m, &pen(0xd8b8f8, mat::PUFF).part(8).at(x, 0.10 + r, z).size(r, r * 0.95, r), 10, 7);
    }
    let k = m.end();
    m.mesh[k].two = 1;
    // A hut in the shell of a snail, 3 tall.
    m.begin();
    let mut way = [[0.0f32; 4]; 34];
    for (k, w) in way.iter_mut().enumerate() {
        let t = k as f32 / 31.0;
        // About the middle of the spiral, and at the end down into the ground.
        let turns = (min(t, 1.0) - 1.0) * 2.35;
        let g = 1.0 / (1.0 + 1.05 * -turns + 0.62 * turns * turns);
        let a = 1.72 + turns * TAU;
        let down = max(t - 1.0, 0.0) * 31.0;
        *w = [-0.42 + sin(a) * 1.02 * g + 0.05 * down, 1.50 + cos(a) * 0.98 * g - 0.62 * down, -0.12 + 0.62 * (1.0 - g), 0.80 * g + 0.03 * down];
    }
    let first = m.nv;
    cord(m, &pen(0xf3d9b8, mat::PLAIN), 16, &way);
    for k in first..m.nv {
        let (u, v) = (m.verts[k].u, m.verts[k].v);
        // Fine lines across the shell, and a band that winds with it.
        let ring = 0.5 + 0.5 * sin(v * v * 96.0);
        let band = smooth(0.09, 0.03, abs(u - 0.5)) + smooth(0.06, 0.02, abs(u - 0.32)) * 0.7;
        let c = mix_color(mix_color(hex(0xd88a70), hex(0xf6dcb8), smooth(0.0, 0.8, v)), hex(0xc87a60), ring * ring * 0.62);
        let c = mix_color(c, hex(0x7a4a98), sat(band) * 0.78);
        m.verts[k].c = m.verts[k].c & 0xff000000 | c & 0xffffff;
    }
    // Its garden: a bank of moss and stones.
    for (k, b) in [[-0.75f32, 0.16, 0.05, 0.95, 0.42, 0.85], [0.15, 0.10, -0.55, 0.95, 0.36, 0.55], [-1.35, 0.05, 0.10, 0.5, 0.26, 0.55]].iter().enumerate() {
        lump(m, &pen([0x3f7f66, 0x37735e, 0x4a8c6c][k], mat::PLAIN).part(1 + k as u32).at(b[0], b[1], b[2]).size(b[3], b[4], b[5]), 13, 7, 0.30, 1.8, k as f32 * 5.0);
    }
    for k in 0..7 {
        let t = k as f32 / 6.0;
        lump(m, &pen([0xa8a0a8, 0x8f8896, 0xbcb2b0][k % 3], mat::PLAIN).part(4 + (k as u32 & 1)).at(mix(-1.62, 0.02, t), 0.09, 0.72 + 0.22 * sin(t * PI)).yaw(k as f32).size(0.17, 0.13, 0.14), 8, 5, 0.35, 1.7, k as f32);
    }
    // A round door, two steps, and a lamp above.
    let q = pen(0x9a6a50, mat::WOOD).at(0.62, 0.72, 0.665).yaw(0.05).pitch(-0.04);
    lathe(m, &q.ink(0x4a3440).part(6).pitch(Q), 18, &[[0.50, -0.06], [0.50, 0.04], [0.0, 0.05]]);
    for k in 0..4 {
        let x = (k as f32 - 1.5) * 0.225;
        soft(m, &q.ink([0x3a8f94, 0x46a3a4][k & 1]).part(7 + (k as u32 & 1)).at(x, 0.0, 0.075), 0.108, (0.215 - x * x).sqrt(), 0.035, 0.02);
    }
    torus(m, &q.ink(0x8a5a48).part(9).pitch(Q).at(0.0, 0.04, 0.0), 0.51, 0.085, 20, 6);
    ball(m, &pen(0xf6d08a, mat::SHELL).part(10).at(0.90, 0.70, 0.79).size(0.05, 0.05, 0.05), 8, 5);
    window(m, &q.at(0.0, 0.12, 0.11).size(0.5, 0.5, 0.5), 0.27, 0x8a5a48);
    for (k, a) in [[0.64f32, 1.02, 0.40, 0.14], [0.70, 1.42, 0.34, 0.06]].iter().enumerate() {
        lathe(m, &pen(0xa8a0a8, mat::ROCK).part(11 + k as u32).at(a[0], a[3] - 0.14, a[1]), 11, &[[a[2], -0.25], [a[2], 0.09], [a[2] * 0.92, 0.135], [0.0, 0.14]]);
    }
    cord(m, &pen(0x8a5a48, mat::WOOD).part(13), 5, &[[0.62, 1.30, 0.62, 0.035], [0.62, 1.44, 0.86, 0.03], [0.62, 1.40, 1.00, 0.025]]);
    lantern(m, &pen(0, mat::PLAIN).at(0.62, 1.40, 1.00), 0.10, 0xffc060);
    // A window high in the turn, and a chimney.
    window(m, &pen(0, mat::WOOD).at(-0.44, 2.40, 0.615).yaw(-0.02).pitch(-0.30), 0.21, 0x8a5a48);
    cord(m, &pen(0x8f8896, mat::PLAIN).part(14), 8, &[[0.38, 2.35, -0.35, 0.13], [0.46, 2.72, -0.38, 0.12], [0.40, 2.98, -0.36, 0.12]]);
    lathe(m, &pen(0xc87848, mat::SHELL).part(15).at(0.40, 2.92, -0.36).roll(0.12), 10, &[[0.12, 0.0], [0.20, 0.02], [0.17, 0.10], [0.06, 0.20], [0.0, 0.21]]);
    m.end();
    // A great nest of straw, 1.6 wide.
    m.begin();
    let first = m.nv;
    sheet(m, &straw, 56, 14, |u, v| {
        let a = v * TAU + 0.6;
        let j = unit(hash2((u * 56.0 + 0.5) as i32 % 56, (v * 14.0 + 0.5) as i32 % 14 * 5));
        let r = 0.19 + 0.045 * j;
        let twist = 0.02 * sin(u * 9.0 * TAU + v * TAU * 2.0);
        let (o, y) = (0.60 - cos(a) * r * 1.05, 0.17 + sin(a) * (r + twist) * 0.95);
        v3(sin(u * TAU) * o, y, cos(u * TAU) * o)
    }, |u, v| {
        let j = unit(hash2((u * 56.0 + 0.5) as i32 % 56, (v * 14.0 + 0.5) as i32 % 14 * 3 + 2));
        mix_color(hex(0xb8864a), hex(0xf8dc90), sat(j * 1.1))
    });
    m.soften(first as u32, 0.6);
    lathe(m, &pen(0xfff0dc, mat::CLOTH).part(1), 16, &[[0.55, 0.14], [0.38, 0.07], [0.0, 0.09]]);
    for k in 0..72 {
        let (h, g, a) = (unit(hash2(k, 33)), unit(hash2(k, 34)), k as f32 * 2.4);
        let b = 2.6 * g - 0.7;
        let (o, y) = (0.62 + sin(b) * 0.20, 0.18 + cos(b) * 0.19);
        petal(m, &straw.part(2 + k as u32 % 5).at(sin(a) * o, y, cos(a) * o).yaw(a + if h < 0.5 { 1.25 } else { -1.25 }), 2, [0.34 + 0.16 * h, 0.020, 0.4], [1.05 + 0.4 * h, 0.9, 0.0], 0xb8843f, [0xffe49c, 0xf0c468, 0xd8a050][k as usize % 3]);
    }
    // Three feathers, and a small moon to dream of.
    for (a, x, c) in [(0.5f32, 0.42f32, 0xe8f0ff), (2.4, 0.5, 0xd8c0f8), (4.1, 0.46, 0xbfeee0)] {
        petal(m, &pen(0, mat::CLOTH).part(8).at(sin(a) * x, 0.22, cos(a) * x).yaw(a + 0.4), 6, [0.42, 0.055, 0.6], [0.5, 0.7, 0.4], 0xffffff, c);
    }
    let k = m.end();
    m.mesh[k].two = 1;
    // A trough for sheep that are clouds, 1.8 long along x.
    m.begin();
    let log = pen(0x8f6a58, mat::WOOD);
    for inside in [false, true] {
        sheet(m, &log.part(inside as u32), 12, 6, |u, v| {
            let a = (u - 0.5) * 2.9;
            let r = if inside { 0.27 } else { 0.34 } * (1.0 + if inside { 0.0 } else { 0.03 * sin(a * 7.0 + v * 5.0) });
            let x = (v - 0.5) * 1.8;
            v3(x, 0.62 - cos(a) * r, sin(a) * r * if inside { 1.0 } else { -1.0 })
        }, |_, _| hex(if inside { 0xd8aa7c } else { 0x7d5a4c }));
    }
    for s in [-1.0f32, 1.0] {
        cord(m, &log.ink(0xc4946c).part(2), 5, &[[-0.92, 0.60, s * 0.305, 0.042], [0.0, 0.585, s * 0.31, 0.042], [0.92, 0.60, s * 0.305, 0.042]]);
        plump(m, &log.ink(0xc4946c).part(3).at(s * 0.88, 0.56, 0.0).yaw(Q), 20, 4, 0.05, |u| {
            let t = u * TAU;
            [-sin(t) * 0.36, if cos(t) > 0.0 { cos(t) * 0.12 } else { cos(t) * 0.33 }]
        });
        for z in [-1.0f32, 1.0] {
            cord(m, &log.ink(0x7d5a4c).part(4), 6, &[[s * 0.62, 0.47, z * 0.31, 0.05], [s * 0.66, -0.1, -z * 0.34, 0.055]]);
        }
        torus(m, &pen(0xd9bc8c, mat::PLAIN).part(5).at(s * 0.64, 0.19, 0.0).pitch(Q), 0.085, 0.03, 9, 5);
    }
    let first = m.nv;
    lump(m, &pen(0, mat::PLAIN).part(6).at(0.0, 0.56, 0.0).size(0.80, 0.15, 0.25), 16, 8, 0.45, 2.6, 3.0);
    m.tint_by_height(first, 0x3a7f66, 0x86cc84);
    for k in 0..13 {
        let h = unit(hash2(k, 71));
        let x = (k as f32 - 6.0) * 0.115;
        let q = pen(0, mat::CLOTH).part(7 + k as u32 % 3).at(x, 0.62, (h - 0.5) * 0.30).yaw(h * 20.0);
        if k % 3 == 1 {
            for j in 0..3 {
                petal(m, &q.yaw(j as f32 * 2.094).at(0.0, 0.06, 0.0), 3, [0.11, 0.05, 0.62], [1.1, 0.5, 0.3], 0x4aa07c, 0xb4e89c);
            }
        } else {
            petal(m, &q, 3, [0.20 + 0.08 * h, 0.025, 0.4], [0.4 + 0.4 * h, 0.9, 0.2], 0x3f8f6c, 0xc4e89c);
        }
        if k % 4 == 0 {
            ball(m, &pen(0xd0a8ff, mat::GLOW).part(10).at(x, 0.76 + 0.03 * h, (h - 0.5) * 0.24).size(0.045, 0.040, 0.045), 7, 5);
        }
    }
    let k = m.end();
    m.mesh[k].two = 1;
}

// ---------------------------------------------------------------- the dream of the Night

/// A crescent that opens to the right, `r` from its middle to its back, facing +z.
fn crescent(m: &mut Meshes, p: &Pen, r: f32, flat: f32) {
    let mut way = [[0.0f32; 4]; 11];
    for (k, w) in way.iter_mut().enumerate() {
        let t = k as f32 / 10.0 * 2.0 - 1.0;
        let a = t * 2.25;
        *w = [-cos(a) * r * 0.70 + r * 0.14 * abs(t), sin(a) * r * 0.76, 0.0, r * 0.30 * (1.0 - t * t).max(0.0).sqrt() + 0.004];
    }
    cord(m, &p.size(1.0, 1.0, flat), 9, &way);
}
/// A raised border along a rounded rectangle, facing +z.
fn border(m: &mut Meshes, p: &Pen, a: f32, b: f32, r: f32, wide: f32, high: f32) {
    sheet(m, p, 32, 4, |u, v| {
        let q = v * PI;
        let o = frame(-u, a + cos(q) * wide, b + cos(q) * wide, r);
        v3(o[0], o[1], sin(q) * high)
    }, |_, _| p.c);
}
/// A tassel that hangs from the origin.
fn tassel(m: &mut Meshes, p: &Pen, r: f32) {
    ball(m, &p.size(r * 0.42, r * 0.42, r * 0.42), 8, 5);
    lathe(m, p, 9, &[[r * 0.62, -r * 2.0], [r * 0.58, -r * 1.2], [r * 0.30, -r * 0.45], [r * 0.18, -r * 0.2]]);
    torus(m, &p.at(0.0, -r * 0.48, 0.0), r * 0.30, r * 0.09, 8, 5);
}
fn dream(m: &mut Meshes) {
    let (night, cream, gold, rose) = (0x3a4580, 0xf8ead0, 0xecc06a, 0xd88a98);
    let gilt = pen(gold, mat::SHELL);
    // A wooden block of a toy, 1.6 wide.
    m.begin();
    let cube = pen(0xf0d8b4, mat::PLAIN).at(0.0, 0.8, 0.0);
    soft(m, &cube, 0.78, 0.78, 0.78, 0.14);
    for (k, c) in [night, rose, 0x5f8f9c, gold].iter().enumerate() {
        let q = cube.ink(*c).part(1 + (k as u32 & 1)).yaw(k as f32 * Q).at(0.0, 0.0, 0.775);
        border(m, &q, 0.615, 0.615, 0.12, 0.065, 0.032);
        let q = q.part(3 + (k as u32 & 1)).at(0.0, 0.0, 0.01);
        match k {
            0 => plump(m, &q.ink(0xe8a840), 40, 7, 0.10, |u| star(u, 5.0, 0.47, 0.225)),
            1 => crescent(m, &q.ink(night).at(0.06, 0.0, 0.0).roll(-0.35), 0.48, 0.65),
            2 => plump(m, &q.ink(0xe0707c).at(0.0, -0.02, 0.0).size(0.40, 0.40, 1.0), 30, 7, 0.11, heart),
            _ => {
                // A small cloud.
                for (x, y, r) in [(0.0f32, 0.06f32, 0.24f32), (-0.23, -0.06, 0.17), (0.24, -0.05, 0.18), (0.0, -0.10, 0.17)] {
                    ball(m, &q.ink(0xfff8ec).at(x, y, 0.0).size(r, r, 0.10), 12, 7);
                }
            }
        }
    }
    border(m, &cube.ink(rose).part(5).at(0.0, 0.785, 0.0).pitch(-Q), 0.60, 0.60, 0.12, 0.05, 0.015);
    m.end();
    // A star of folded paper, one across.
    m.begin();
    for back in [1.0f32, -1.0] {
        for k in 0..10 {
            let (a, b) = (star(k as f32 / 10.0, 5.0, 0.525, 0.235), star((k as f32 + 0.999) / 10.0, 5.0, 0.525, 0.235));
            let (p0, p1, p2) = (v3(0.0, 0.0, 0.125 * back), v3(a[0], a[1], 0.0), v3(b[0], b[1], 0.0));
            let (p1, p2) = if back > 0.0 { (p1, p2) } else { (p2, p1) };
            let n = (p1 - p0).cross(p2 - p0).norm();
            let c = if k & 1 == 0 { 0xfff2d0 } else { 0xf0c878 };
            let q = pen(c, mat::PLAIN).part(1 + (k as u32 & 1));
            let i = m.vert(&q, p0, n, 0.0, 0.0, q.c);
            m.vert(&q, p1, n, 1.0, 0.0, q.c);
            m.vert(&q, p2, n, 0.0, 1.0, q.c);
            m.tri(i, i + 1, i + 2);
        }
    }
    m.end();
    // The moon as a bed, 6 wide. One lies about 1.75 up.
    m.begin();
    // Along the moon: 0 at the bottom, negative to the left.
    let arc = |a: f32, off: f32| {
        let (s, c) = (sin(a), cos(a));
        let n = v3(-s * 1.95, c * 2.6, 0.0).norm();
        v3(s * 2.62, 2.72 - c * 1.90, 0.0) + n * off
    };
    let moon = pen(0xf8e2a0, mat::SHELL);
    let mut way = [[0.0f32; 4]; 19];
    for (k, w) in way.iter_mut().enumerate() {
        let t = k as f32 / 9.0 - 1.0;
        let q = arc(t * 2.05, 0.0);
        *w = [q.x, q.y, 0.0, 0.82 * (1.0 - t * t * (0.72 + 0.26 * t * t)) + 0.02];
    }
    let first = m.nv;
    cord(m, &moon.size(1.0, 1.0, 1.75), 16, &way);
    m.tint_by_height(first, 0xe0a858, 0xffeaae);
    // How thick the moon is at a place of its arc, and how far out its front is.
    let thick = |a: f32| {
        let t = a / 2.05;
        0.82 * (1.0 - t * t * (0.72 + 0.26 * t * t)) + 0.02
    };
    let front = |x: f32, y: f32| {
        let (mut best, mut z) = (9.0, 0.0);
        for k in 0..61 {
            let a = (k as f32 / 30.0 - 1.0) * 1.7;
            let q = arc(a, 0.0);
            let d = ((q.x - x) * (q.x - x) + (q.y - y) * (q.y - y)).sqrt();
            if d < best {
                (best, z) = (d, 1.75 * max(thick(a) * thick(a) - d * d, 0.0).sqrt());
            }
        }
        z
    };
    for (x, y, r) in [(1.80f32, 1.15f32, 0.18f32), (2.42, 2.10, 0.10), (1.36, 0.62, 0.11)] {
        // Craters, flat on the skin.
        let e = 0.03;
        let n = v3((front(x - e, y) - front(x + e, y)) / (2.0 * e), (front(x, y - e) - front(x, y + e)) / (2.0 * e), 1.0);
        let o = v3(x, y, front(x, y));
        for back in [1.0f32, -1.0] {
            let turned = |q: V3| v3(q.x * back, q.y, q.z * back);
            torus(m, &toward(&moon.ink(0xdca858).part(1), turned(o), turned(o + n)), r, r * 0.22, 14, 5);
        }
    }
    // It sleeps as well.
    let o = arc(-0.40, -0.10);
    let face = pen(0x8a5a44, mat::PLAIN).at(o.x, o.y, 0.0).roll(-0.28);
    let skin = |x: f32, y: f32| {
        let q = o + v3(x * cos(0.28) + y * sin(0.28), y * cos(0.28) - x * sin(0.28), 0.0);
        front(q.x, q.y) + 0.012
    };
    for s in [-1.0f32, 1.0] {
        let c = s * 0.36;
        let on = |x: f32, y: f32, r: f32| [x, y, skin(x, y), r];
        cord(m, &face.part(2), 6, &[on(c - 0.20, 0.17, 0.026), on(c - 0.11, 0.075, 0.036), on(c, 0.045, 0.038), on(c + 0.11, 0.075, 0.036), on(c + 0.20, 0.17, 0.026)]);
        for d in [-0.13f32, 0.0, 0.13] {
            cord(m, &face.part(2), 5, &[on(c + d, 0.06 + abs(d) * 0.3, 0.022), on(c + d * 1.5, -0.035 + abs(d) * 0.35, 0.012)]);
        }
        ball(m, &face.ink(0xee9484).part(3).at(s * 0.66, -0.10, skin(s * 0.66, -0.10) - 0.01).size(0.15, 0.095, 0.03), 10, 5);
    }
    cord(m, &face.part(2), 5, &[[-0.13, -0.16, skin(-0.13, -0.16), 0.020], [0.0, -0.225, skin(0.0, -0.225), 0.028], [0.13, -0.16, skin(0.13, -0.16), 0.020]]);
    let bed = pen(cream, mat::CLOTH).part(4);
    sheet(m, &bed, 18, 12, |u, v| {
        let a = mix(-1.02, 1.02, 1.0 - u);
        let q = v * TAU;
        let end = (1.0 - (2.0 * u - 1.0) * (2.0 * u - 1.0) * 0.96).sqrt().sqrt();
        arc(a, 0.80 - 0.16 * a * a + sin(q) * 0.17 * end) + v3(0.0, 0.0, cos(q) * 1.18 * end)
    }, |_, _| bed.c);
    // The blanket hangs down on both sides; its hem is turned back.
    let wool = |u: f32, v: f32, off: f32| {
        let a = mix(1.06, -0.12, u);
        let q = v * 2.0 - 1.0;
        let fold = 0.030 * sin(u * 26.0) * abs(q) + 0.025 * sin(q * 9.0 + u * 7.0);
        let over = smooth(0.62, 1.0, abs(q));
        arc(a, 0.99 - 0.13 * a * a + 0.16 * cos(q * 1.5) - over * 0.62 + fold + off) + v3(0.0, 0.0, -q * (1.62 - 0.20 * over) * (1.0 - 0.20 * smooth(0.6, 1.2, a)) + fold * 0.5)
    };
    sheet(m, &bed.part(5), 26, 16, |u, v| wool(u, v, 0.0), |u, v| {
        let line = smooth(0.05, 0.02, abs(fract(u * 5.0) - 0.5));
        mix_color(mix_color(hex(0x4a5594), hex(0x3a3f78), abs(v * 2.0 - 1.0)), hex(rose), line)
    });
    sheet(m, &bed.part(6), 3, 16, |u, v| wool(0.86 + 0.15 * u, v, 0.035), |_, _| hex(rose));
    for (u, v) in [(0.18f32, 0.36f32), (0.42, 0.62), (0.40, 0.24), (0.66, 0.44), (0.20, 0.70), (0.68, 0.76)] {
        let q = sewn(&pen(gold, mat::CLOTH).part(7), u, v, 0.012, |u, v| wool(u, v, 0.0));
        plump(m, &q, 20, 3, 0.02, |u| star(u, 5.0, 0.12, 0.055));
    }
    // A pillow at the head.
    let o = arc(-0.80, 0.98);
    let q = pen(0xfffaf0, mat::CLOTH).part(8).at(o.x, o.y, 0.0).roll(-0.62).pitch(-Q);
    plump(m, &q, 32, 10, 0.24, |u| {
        let e = frame(-u, 0.50, 0.86, 0.22);
        let k = 1.0 + 0.10 * abs(e[0] * e[1]) / 0.43;
        [e[0] * k, e[1] * k]
    });
    // Two stars hang from its horns.
    for (s, l) in [(-1.0f32, 0.70f32), (1.0, 1.05)] {
        let e = arc(s * 1.98, 0.0);
        cord(m, &gilt.part(9), 4, &[[e.x, e.y, 0.0, 0.016], [e.x, e.y - l, 0.0, 0.016]]);
        plump(m, &pen(0xffe08a, mat::GLOW).part(10).at(e.x, e.y - l - 0.18, 0.0).yaw(s * 0.4), 30, 5, 0.07, |u| star(u, 5.0, 0.23, 0.11));
    }
    let k = m.end();
    m.mesh[k].two = 1;
    // A balloon, 0.7 tall, around the origin; its string hangs down.
    m.begin();
    let skin = pen(rose, mat::SHELL);
    let first = m.nv;
    lathe(m, &skin, 20, &[[0.035, -0.375], [0.075, -0.345], [0.19, -0.20], [0.295, 0.0], [0.315, 0.13], [0.26, 0.27], [0.13, 0.355], [0.0, 0.375]]);
    m.tint_by_height(first, 0xc06a80, 0xeaa0a8);
    lathe(m, &skin.ink(0xb86078).part(1), 8, &[[0.062, -0.425], [0.045, -0.40], [0.022, -0.375], [0.03, -0.36]]);
    ball(m, &pen(0xffe8e4, mat::PLAIN).part(2).at(-0.135, 0.20, 0.245).yaw(-0.5).pitch(-0.45).roll(0.5).size(0.035, 0.075, 0.012), 8, 5);
    cord(m, &pen(cream, mat::PLAIN).part(3), 4, &[[0.0, -0.40, 0.0, 0.007], [0.035, -0.62, 0.02, 0.007], [-0.03, -0.88, -0.01, 0.007], [0.03, -1.15, 0.02, 0.007], [-0.01, -1.42, 0.0, 0.007]]);
    m.end();
    // A kite around the origin, 1.2 tall, with a tail.
    m.begin();
    let tips = [v3(0.0, 0.56, -0.02), v3(-0.45, 0.10, -0.09), v3(0.0, -0.66, -0.02), v3(0.45, 0.10, -0.09)];
    let mid = v3(0.0, 0.10, 0.06);
    for k in 0..4 {
        let (a, b) = (tips[k], tips[(k + 1) % 4]);
        let c = [night, rose, gold, 0x6fa0a8][k];
        sheet(m, &pen(c, mat::CLOTH).part(1 + k as u32), 5, 5, |u, v| {
            let e = mix3(a, b, u);
            // The cloth is hollow between its sticks.
            mix3(mid, e, v) - v3(0.0, 0.0, 0.05 * sin(u * PI) * v)
        }, |_, v| mix_color(hex(c), hex(cream), smooth(0.80, 1.0, v) * 0.55));
    }
    for (a, b) in [(0usize, 2usize), (1, 3)] {
        let (p, q) = (tips[a], tips[b]);
        cord(m, &pen(0xa87858, mat::WOOD).part(5), 5, &[[p.x * 1.04, p.y * 1.04, p.z - 0.01, 0.014], [mid.x, mid.y, mid.z - 0.018, 0.015], [q.x * 1.04, q.y * 1.02, q.z - 0.01, 0.014]]);
    }
    plump(m, &pen(cream, mat::CLOTH).part(6).at(0.0, 0.10, 0.065), 24, 3, 0.02, |u| star(u, 5.0, 0.15, 0.07));
    let wave = |t: f32| v3(0.17 * sin(t * 7.0) * t.sqrt(), -0.66 - 1.35 * t, 0.10 * sin(t * 5.0 + 1.0) * t - 0.02);
    let mut way = [[0.0f32; 4]; 13];
    for (k, w) in way.iter_mut().enumerate() {
        let q = wave(k as f32 / 12.0);
        *w = [q.x, q.y, q.z, 0.009];
    }
    cord(m, &pen(cream, mat::CLOTH).part(7), 4, &way);
    for k in 0..5 {
        let q = wave(0.16 + 0.205 * k as f32);
        let c = [rose, gold, 0x6fa0a8, night, rose][k];
        for s in [-1.0f32, 1.0] {
            petal(m, &pen(0, mat::CLOTH).part(8 + (k as u32 & 1)).at(q.x, q.y, q.z).roll(0.3 * sin(k as f32 * 2.0) + s * 1.45), 4, [0.17, 0.075, 0.70], [0.1, 0.4, 0.2], c, c);
        }
        ball(m, &pen(cream, mat::CLOTH).part(10).at(q.x, q.y, q.z).size(0.022, 0.022, 0.022), 6, 4);
    }
    let k = m.end();
    m.mesh[k].two = 1;
    // Giant books, 2.2 high.
    m.begin();
    let mut y = 0.0;
    for (k, b) in [[1.28f32, 0.29, 0.92, 0.06], [1.12, 0.26, 0.84, -0.22], [1.20, 0.32, 0.86, 0.16], [0.98, 0.23, 0.74, -0.10]].iter().enumerate() {
        let [a, h, c, yaw] = *b;
        let (cover, leaf) = ([night, rose, 0x5f8f9c, 0x8a5f8c][k], [0xf6e8cc, 0xfff0d6, 0xf2e2c4, 0xf8ecd2][k]);
        // Every other book shows its pages.
        let q = pen(cover, mat::PLAIN).at(0.0, y + h, 0.0).yaw(yaw + if k & 1 == 0 { 0.0 } else { PI });
        for s in [-1.0f32, 1.0] {
            soft(m, &q.part(k as u32 & 1).at(0.0, s * (h - 0.035), 0.0), a, 0.035, c, 0.03);
        }
        soft(m, &q.ink(leaf).part(2).at(0.0, 0.0, -0.03), a - 0.07, h - 0.05, c - 0.07, 0.02);
        for j in 0..3 {
            soft(m, &q.ink(0xd8c4a0).part(3).at(0.0, (j as f32 - 1.0) * h * 0.42, -0.035), a - 0.064, 0.008, c - 0.066, 0.004);
        }
        // The back of the book, with ribs of gold and a sign.
        sheet(m, &q.part(4 + (k as u32 & 1)), 2, 8, |u, v| {
            let e = (v - 0.5) * PI;
            v3((u - 0.5) * 2.0 * a, sin(e) * h, c - 0.03 + cos(e) * 0.13)
        }, |_, _| hex(cover));
        for x in [-0.72f32, 0.72] {
            sheet(m, &q.ink(gold).of(mat::SHELL).part(6), 1, 8, |u, v| {
                let e = (v - 0.5) * PI;
                v3(x * a + (u - 0.5) * 0.09, sin(e) * (h + 0.012), c - 0.03 + cos(e) * 0.15)
            }, |_, _| hex(gold));
        }
        if k == 0 {
            plump(m, &q.ink(gold).of(mat::SHELL).part(7).at(0.0, 0.0, c + 0.10), 24, 4, 0.03, |u| star(u, 5.0, 0.17, 0.08));
        } else if k == 2 {
            crescent(m, &q.ink(gold).of(mat::SHELL).part(7).at(0.02, 0.0, c + 0.10), 0.19, 0.5);
        }
        y += 2.0 * h;
    }
    // A mark between the pages, and a moon on the top cover.
    sheet(m, &pen(0xe0707c, mat::CLOTH).part(8), 2, 6, |u, v| {
        let t = 1.0 - v;
        v3(0.52 + (u - 0.5) * 0.14, 1.36 - 0.52 * t * t, 0.84 + 0.16 * sin(t * 1.8))
    }, |_, _| hex(0xe0707c));
    crescent(m, &gilt.part(9).at(0.05, 2.20, 0.0).yaw(-0.10).pitch(-Q), 0.40, 0.10);
    let k = m.end();
    m.mesh[k].two = 1;
    // A giant cup on a saucer, 2 tall.
    m.begin();
    let glaze = pen(cream, mat::SHELL);
    lathe(m, &glaze, 26, &[[0.0, 0.0], [0.62, 0.0], [0.70, 0.05], [1.20, 0.15], [1.52, 0.29], [1.50, 0.33], [1.15, 0.22], [0.75, 0.14], [0.0, 0.13]]);
    torus(m, &gilt.part(1).at(0.0, 0.312, 0.0), 1.515, 0.032, 30, 5);
    torus(m, &glaze.ink(rose).part(2).at(0.0, 0.205, 0.0).size(1.0, 0.5, 1.0), 1.12, 0.05, 28, 5);
    lathe(m, &glaze.part(3), 26, &[[0.50, 0.14], [0.52, 0.24], [0.64, 0.32], [0.98, 0.72], [1.13, 1.20], [1.18, 1.72], [1.24, 1.97], [1.21, 2.0]]);
    lathe(m, &glaze.ink(0xfff6e6).part(4), 26, &[[1.21, 1.985], [1.13, 1.80], [1.08, 1.60], [0.9, 1.56], [0.0, 1.56]]);
    lathe(m, &pen(0xb8683c, mat::SHELL).part(5), 26, &[[1.13, 1.72], [0.7, 1.72], [0.0, 1.72]]);
    torus(m, &gilt.part(6).at(0.0, 1.985, 0.0), 1.225, 0.034, 30, 6);
    torus(m, &glaze.ink(night).part(6).at(0.0, 0.44, 0.0).size(1.0, 1.3, 1.0), 0.755, 0.035, 26, 5);
    cord(m, &glaze.part(7), 8, &[[1.10, 1.62, 0.0, 0.11], [1.48, 1.72, 0.0, 0.105], [1.74, 1.46, 0.0, 0.10], [1.66, 1.05, 0.0, 0.10], [1.34, 0.80, 0.0, 0.10], [0.94, 0.76, 0.0, 0.11]]);
    // Stars and a moon are painted on it, and a sweet star swims in the tea.
    for k in 0..7 {
        let a = -1.05 + k as f32 * 0.70;
        let (r, y) = if k == 1 { (1.115, 1.18) } else if k & 1 == 0 { (1.155, 1.42) } else { (1.055, 0.98) };
        let q = pen([gold, night, rose][k % 3], mat::SHELL).part(8 + (k as u32 & 1)).at(sin(a) * r, y, cos(a) * r).yaw(a).pitch(0.20);
        if k == 1 { crescent(m, &q.ink(gold), 0.34, 0.12) } else { plump(m, &q, 20, 3, 0.03, |u| star(u, 5.0, 0.155, 0.07)); }
    }
    plump(m, &pen(0xfff4dc, mat::PLAIN).part(10).at(0.32, 1.74, 0.28).yaw(0.4).pitch(-Q), 24, 5, 0.07, |u| star(u, 5.0, 0.26, 0.14));
    ball(m, &gilt.part(11).at(-1.10, 0.30, 0.62).yaw(-0.5).pitch(0.08).size(0.17, 0.05, 0.25), 11, 6);
    cord(m, &gilt.part(11), 6, &[[-1.00, 0.30, 0.80, 0.03], [-0.72, 0.36, 1.18, 0.028], [-0.40, 0.44, 1.52, 0.035]]);
    m.end();
    // A step that floats, 2.4 wide, with a star let into its top at the origin.
    m.begin();
    soft(m, &pen(0x46528f, mat::PLAIN).at(0.0, -0.10, 0.0), 1.20, 0.10, 0.52, 0.07);
    soft(m, &pen(0x323a70, mat::PLAIN).part(1).at(0.0, -0.265, 0.0), 1.08, 0.085, 0.42, 0.07);
    {
        let mut way = [[0.0f32; 4]; 33];
        for (k, w) in way.iter_mut().enumerate() {
            let q = frame(k as f32 / 32.0 + 0.01, 1.13, 0.47, 0.10);
            *w = [q[0], -0.198, q[1], 0.026];
        }
        cord(m, &gilt.part(2), 5, &way);
    }
    plump(m, &pen(0xffdf90, mat::GLOW).part(3).at(0.0, 0.0, 0.0).pitch(-Q), 30, 3, 0.012, |u| star(u, 5.0, 0.36, 0.17));
    for s in [-1.0f32, 1.0] {
        for (x, z, r) in [(0.62f32, 0.20f32, 0.09f32), (0.92, -0.18, 0.07), (0.58, -0.27, 0.05)] {
            plump(m, &gilt.part(4).at(s * x, 0.0, s * z).yaw(x * 3.0).pitch(-Q), 20, 2, 0.010, |u| star(u, 5.0, r, r * 0.46));
        }
    }
    m.end();
    // A door that stands for itself, 3.2 tall, ajar. Its way is 1.3 wide and 2.6 high.
    m.begin();
    let blue = pen(night, mat::PLAIN);
    // The arch at the height of its opening.
    let arch = |x: f32, wide: f32| 2.02 + 0.60 * (1.0 - (x / wide) * (x / wide)).max(0.0).sqrt();
    soft(m, &blue.ink(0x5a66a0).at(0.0, 0.05, 0.05), 1.02, 0.05, 0.42, 0.04);
    for (r, z, c, k) in [(0.135f32, 0.0f32, night, 1u32), (0.05, 0.135, gold, 2), (0.05, -0.135, gold, 2)] {
        let e = if k == 1 { 0.79 } else { 0.71 };
        cord(m, &pen(c, if k == 1 { mat::PLAIN } else { mat::SHELL }).part(k), 8, &[[-e, 0.08, z, r], [-e, 1.1, z, r], [-e, 2.0, z, r], [-e * 0.74, 2.46, z, r], [0.0, 2.67 + (e - 0.71), z, r], [e * 0.74, 2.46, z, r], [e, 2.0, z, r], [e, 1.1, z, r], [e, 0.08, z, r]]);
    }
    for s in [-1.0f32, 1.0] {
        soft(m, &blue.part(3).at(s * 0.79, 0.20, 0.0), 0.19, 0.12, 0.20, 0.05);
        ball(m, &gilt.part(4).at(s * 0.79, 2.10, 0.14).size(0.055, 0.055, 0.04), 9, 5);
        sheet(m, &pen(0, mat::GLOW).part(5), 8, 6, |u, v| {
            let x = (u - 0.5) * 1.36 * s;
            v3(x, mix(0.09, arch(x, 0.70), v), -0.035 + 0.01 * s)
        }, |u, v| mix_color(hex(0xfff6d8), hex(0xf6b890), sat(abs(u - 0.5) * 0.7 + v * 0.55 - 0.1)));
    }
    // The wing of the door, of planks.
    let wing = pen(rose, mat::PLAIN).at(-0.65, 0.0, 0.10).yaw(-0.75);
    for k in 0..5 {
        let x = (k as f32 + 0.5) * 0.256;
        let high = arch(x - 0.64, 0.80) - 0.07;
        soft(m, &wing.ink([0xc87a88, 0xd88a98][k & 1]).part(6 + (k as u32 & 1)).at(x, 0.12 + (high - 0.12) * 0.5, 0.0), 0.126, (high - 0.12) * 0.5, 0.045, 0.03);
    }
    for y in [0.55f32, 1.85] {
        for z in [-0.055f32, 0.055] {
            soft(m, &wing.ink(gold).of(mat::SHELL).part(8).at(0.50, y, z), 0.50, 0.045, 0.014, 0.012);
            ball(m, &wing.ink(gold).of(mat::SHELL).part(8).at(1.02, y, z).size(0.075, 0.075, 0.018), 8, 4);
        }
    }
    for z in [-1.0f32, 1.0] {
        lathe(m, &wing.ink(gold).of(mat::SHELL).part(9).at(1.13, 1.18, z * 0.04).pitch(z * Q), 9, &[[0.07, 0.0], [0.025, 0.02], [0.025, 0.06], [0.07, 0.09], [0.06, 0.14], [0.0, 0.16]]);
        crescent(m, &wing.ink(cream).part(10).at(0.62, 1.32, z * 0.05).yaw(if z < 0.0 { PI } else { 0.0 }), 0.24, 0.25);
        plump(m, &wing.ink(cream).part(10).at(0.70, 1.34, z * 0.05).yaw(if z < 0.0 { PI } else { 0.0 }), 20, 3, 0.02, |u| star(u, 5.0, 0.085, 0.04));
    }
    crescent(m, &gilt.part(11).at(0.04, 3.00, 0.0).roll(-0.4), 0.22, 0.6);
    let k = m.end();
    m.mesh[k].two = 1;
    // A clock without hands, one wide, whose axis is z.
    m.begin();
    let dial = pen(cream, mat::PLAIN);
    lathe(m, &blue.at(0.0, 0.0, -0.12).pitch(Q), 30, &[[0.0, 0.0], [0.80, 0.0], [0.90, 0.03], [0.93, 0.10], [0.90, 0.17]]);
    lathe(m, &dial.part(1).at(0.0, 0.0, 0.06).pitch(Q), 30, &[[0.90, 0.0], [0.6, 0.014], [0.0, 0.02]]);
    torus(m, &gilt.part(2).at(0.0, 0.0, 0.05).pitch(Q).size(1.0, 1.25, 1.0), 0.925, 0.075, 34, 7);
    torus(m, &gilt.ink(rose).part(3).at(0.0, 0.0, 0.075).pitch(Q), 0.50, 0.010, 28, 5);
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let q = pen(night, mat::PLAIN).at(-sin(a) * 0.695, cos(a) * 0.695, 0.078).roll(a);
        if k % 3 == 0 {
            plump(m, &q.ink(gold).of(mat::SHELL).part(4).roll(-a), 24, 4, 0.035, |u| star(u, 5.0, 0.115, 0.054));
        } else {
            ball(m, &q.part(5).size(0.026, 0.070, 0.022), 8, 5);
        }
    }
    // Time sleeps here.
    for s in [-1.0f32, 1.0] {
        cord(m, &pen(0x6a5078, mat::PLAIN).part(6), 5, &[[s * 0.19 - 0.09, 0.07, 0.085, 0.010], [s * 0.19 - 0.05, 0.03, 0.087, 0.015], [s * 0.19, 0.015, 0.088, 0.015], [s * 0.19 + 0.05, 0.03, 0.087, 0.015], [s * 0.19 + 0.09, 0.07, 0.085, 0.010]]);
        ball(m, &pen(0xf0a8a0, mat::PLAIN).part(7).at(s * 0.31, -0.06, 0.078).size(0.065, 0.042, 0.012), 8, 4);
    }
    cord(m, &pen(0x6a5078, mat::PLAIN).part(6), 5, &[[-0.06, -0.115, 0.086, 0.009], [0.0, -0.145, 0.086, 0.013], [0.06, -0.115, 0.086, 0.009]]);
    ball(m, &gilt.part(8).at(0.0, -0.035, 0.085).size(0.034, 0.034, 0.03), 9, 6);
    plump(m, &gilt.part(4).at(0.0, 0.0, -0.12).yaw(PI), 30, 4, 0.03, |u| star(u, 5.0, 0.5, 0.23));
    m.end();
    // A giant pillow, 2.4 wide, whose top is at 0.75.
    m.begin();
    let down = pen(0xfff4e4, mat::CLOTH).at(0.0, 0.37, 0.0).pitch(-Q);
    // Its corners reach out, and its sides are drawn in.
    let hem = |u: f32, k: f32| {
        let q = frame(-u, 1.0, 0.70, 0.16);
        let (x, y) = (q[0], q[1] / 0.70);
        let d = 1.0 + 0.17 * x * x * y * y;
        [q[0] * d * k, q[1] * (1.0 + 0.14 * x * x * y * y) * k]
    };
    let puff = |u: f32, v: f32| {
        let e = (v - 0.5) * PI;
        let (c, q) = (max(cos(e), 0.0), hem(u, 1.0));
        // Folds run in from its corners.
        let crease = 1.0 - 0.10 * smooth(0.5, 0.9, c) * abs(sin(u * TAU * 6.0)) * smooth(1.0, 0.8, c);
        let c = c * 0.55 + c.sqrt() * 0.45;
        v3(q[0] * c, q[1] * c, sin(e) * 0.38 * crease)
    };
    sheet(m, &down, 48, 16, puff, |_, _| down.c);
    let mut way = [[0.0f32; 4]; 41];
    for (k, w) in way.iter_mut().enumerate() {
        let q = hem(k as f32 / 40.0 + 0.011, 1.015);
        *w = [q[0], q[1], 0.0, 0.034];
    }
    cord(m, &down.ink(rose).part(1), 6, &way);
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        tassel(m, &pen(gold, mat::CLOTH).part(2).at(x * 1.15, 0.37, z * 0.79).yaw(atan2(x, z)).pitch(0.55), 0.15);
    }
    crescent(m, &down.ink(gold).part(3).at(0.0, 0.0, 0.372).roll(-0.4), 0.27, 0.16);
    for (k, a) in [[0.06f32, 0.80, 0.10], [0.20, 0.84, 0.075], [0.34, 0.80, 0.09], [0.52, 0.80, 0.10], [0.66, 0.84, 0.075], [0.86, 0.79, 0.09]].iter().enumerate() {
        plump(m, &sewn(&down.ink([rose, 0x8a9ad0][k & 1]).part(4), a[0], a[1], 0.0, puff), 20, 3, 0.03, |u| star(u, 5.0, a[2], a[2] * 0.48));
    }
    m.end();
    // A blanket of sunset, rolled up along x, 1.6 wide, with a fringe.
    m.begin();
    let roll = |v: f32| {
        // Out of the middle, around, and away over the ground.
        let s = v * 1.32;
        if s < 1.0 {
            let a = s * TAU * 2.75;
            let r = 0.07 + 0.275 * s;
            // At the end of the turns the cloth runs towards +z on the ground.
            let b = a - TAU * 2.75;
            [sin(b) * r, 0.36 - cos(b) * r]
        } else {
            let t = (s - 1.0) / 0.32;
            [t * 0.95, 0.015 + 0.03 * sin(t * 7.0) * t]
        }
    };
    sheet(m, &pen(0, mat::CLOTH), 10, 84, |u, v| {
        let q = roll(v);
        let x = (u - 0.5) * 1.6;
        v3(x, q[1] + 0.010 * sin(x * 6.0 + v * 20.0) * v, -q[0])
    }, |_, v| {
        let t = fract(v * 6.0);
        mix_color(dusk((v * 6.0).floor() / 6.0 * 0.5 + 0.5 * v), hex(0xfff0d8), smooth(0.86, 0.92, t) * smooth(1.0, 0.97, t))
    });
    let first = m.mesh[m.nm].v0 as usize;
    for k in first..m.nv {
        // It opens towards the front.
        let q = &mut m.verts[k];
        (q.p.z, q.n.z, q.p.x, q.n.x) = (-q.p.z, -q.n.z, -q.p.x, -q.n.x);
    }
    for k in 0..27 {
        let x = (k as f32 - 13.0) * 0.060;
        petal(m, &pen(0, mat::CLOTH).part(1 + (k as u32 & 1)).at(x, 0.035, 0.94).yaw(0.15 * sin(k as f32 * 2.0)), 3, [0.15 + 0.03 * sin(k as f32 * 1.3), 0.013, 0.6], [1.45, 0.22, 0.0], 0xffc060, 0xfff2cc);
    }
    for x in [-0.46f32, 0.46] {
        let mut way = [[0.0f32; 4]; 27];
        for (k, w) in way.iter_mut().enumerate() {
            let q = roll((0.665 + 0.285 * k as f32 / 26.0) / 1.32);
            let (y, z) = (q[1] - 0.36, q[0]);
            let g = 1.0 + 0.014 / (y * y + z * z).sqrt();
            *w = [x, 0.36 + y * g, z * g, 0.022];
        }
        cord(m, &pen(night, mat::CLOTH).part(3), 6, &way);
        for s in [-1.0f32, 1.0] {
            petal(m, &pen(0, mat::CLOTH).part(4).at(x, 0.36, 0.0).pitch(0.42).at(0.0, 0.318, 0.0).yaw(s * Q), 4, [0.20, 0.065, 0.68], [1.05, 0.62, 0.3], night, night);
        }
        ball(m, &pen(night, mat::CLOTH).part(5).at(x, 0.36, 0.0).pitch(0.42).at(0.0, 0.328, 0.0).size(0.045, 0.04, 0.045), 7, 5);
    }
    let k = m.end();
    m.mesh[k].two = 1;
    // A music box of brass, 0.7 wide, with its lid open.
    m.begin();
    let brass = pen(0xe0a84c, mat::SHELL);
    let wall = [[0.31f32, 0.20f32, 0.035f32], [0.335, 0.225, 0.045], [0.34, 0.23, 0.08], [0.325, 0.215, 0.10], [0.325, 0.215, 0.27], [0.345, 0.235, 0.29], [0.345, 0.235, 0.315], [0.31, 0.20, 0.32], [0.30, 0.19, 0.30], [0.30, 0.19, 0.10], [0.0, 0.0, 0.095]];
    tub(m, &brass, 32, &wall, 0.05, |_, k| if k > 7.6 { hex(0x8a3f58) } else { hex(0xe0a84c) });
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        ball(m, &brass.part(1).at(x * 0.27, 0.032, z * 0.16).size(0.042, 0.034, 0.042), 9, 6);
    }
    // An enamel picture of the night on its front.
    soft(m, &pen(night, mat::SHELL).part(2).at(0.0, 0.185, 0.214), 0.25, 0.068, 0.008, 0.006);
    border(m, &brass.ink(0xf6d08a).part(3).at(0.0, 0.185, 0.218), 0.25, 0.068, 0.02, 0.008, 0.010);
    crescent(m, &pen(0xffe6a0, mat::GLOW).part(4).at(0.0, 0.185, 0.222).roll(-0.4), 0.052, 0.35);
    for (x, y, r) in [(-0.17f32, 0.205f32, 0.020f32), (-0.10, 0.16, 0.014), (0.12, 0.21, 0.015), (0.18, 0.17, 0.020)] {
        plump(m, &pen(0xffe6a0, mat::GLOW).part(4).at(x, y, 0.222), 10, 2, 0.006, |u| star(u, 5.0, r, r * 0.45));
    }
    // The drum with its pins, a cog, and the comb that sings.
    let drum = brass.ink(0xf0c878).at(-0.235, 0.225, -0.045).roll(-Q);
    lathe(m, &drum.part(5), 16, &[[0.0, 0.0], [0.080, 0.0], [0.084, 0.012], [0.084, 0.42], [0.080, 0.432], [0.0, 0.432]]);
    for k in 0..34 {
        let (a, y) = (k as f32 * 2.4, 0.03 + 0.0113 * k as f32);
        lathe(m, &brass.ink(0x9a5f38).part(6).at(-0.235 + y, 0.225 + cos(a) * 0.082, -0.045 + sin(a) * 0.082).pitch(a), 4, &[[0.0070, 0.0], [0.0035, 0.016]]);
    }
    for k in 0..10 {
        m.cube(&brass.ink(0xc88a40).part(7).at(0.222, 0.225, -0.045).pitch(k as f32 / 10.0 * TAU).at(0.0, 0.088, 0.0).size(0.010, 0.014, 0.012));
    }
    lathe(m, &brass.ink(0xc88a40).part(7).at(0.210, 0.225, -0.045).roll(-Q), 14, &[[0.088, 0.0], [0.088, 0.024], [0.0, 0.026]]);
    let steel = pen(0xd4d8e8, mat::SHELL);
    soft(m, &steel.ink(0xa8adc4).part(8).at(0.0, 0.195, 0.125), 0.235, 0.012, 0.038, 0.008);
    for k in 0..15 {
        let x = (k as f32 - 7.0) * 0.030;
        m.cube(&steel.part(9 + (k as u32 & 1)).at(x, 0.212, 0.095 - 0.0010 * k as f32).size(0.0115, 0.0045, 0.052 - 0.0012 * k as f32));
    }
    for x in [-0.18f32, 0.0, 0.18] {
        ball(m, &brass.part(11).at(x, 0.21, 0.145).size(0.015, 0.010, 0.015), 7, 4);
    }
    // The crank.
    cord(m, &brass.part(12), 6, &[[0.32, 0.225, -0.045, 0.013], [0.415, 0.225, -0.045, 0.013]]);
    cord(m, &brass.part(12), 6, &[[0.405, 0.225, -0.045, 0.014], [0.410, 0.27, 0.0, 0.012], [0.410, 0.305, 0.045, 0.014]]);
    lathe(m, &pen(rose, mat::SHELL).part(13).at(0.405, 0.305, 0.045).roll(-Q), 9, &[[0.012, 0.0], [0.020, 0.012], [0.027, 0.045], [0.018, 0.068], [0.0, 0.072]]);
    // The lid leans back; a star is set in its lining.
    let lid = brass.at(0.0, 0.325, -0.225).pitch(-1.92);
    soft(m, &lid.part(1).at(0.0, 0.026, 0.232), 0.345, 0.026, 0.235, 0.022);
    soft(m, &lid.ink(rose).of(mat::CLOTH).part(2).at(0.0, -0.004, 0.232), 0.295, 0.008, 0.185, 0.006);
    border(m, &lid.ink(0xf6d08a).part(3).at(0.0, -0.002, 0.232).pitch(Q), 0.305, 0.195, 0.03, 0.013, 0.012);
    plump(m, &lid.ink(0xffe6a0).of(mat::GLOW).part(4).at(0.0, -0.012, 0.232).pitch(Q).roll(PI), 24, 4, 0.02, |u| star(u, 5.0, 0.115, 0.054));
    for s in [-1.0f32, 1.0] {
        lathe(m, &brass.part(5).at(s * 0.20 - 0.04, 0.318, -0.236).roll(-Q), 7, &[[0.0, 0.0], [0.018, 0.002], [0.018, 0.078], [0.0, 0.08]]);
    }
    m.end();
    // The left hand of the Night, palm up, 6 wide and 8 long. Its palm lies near y = 0.
    m.begin();
    let palm = |p: V3| {
        // Worlds are seen with x to the right and z ahead, so a left thumb is at -x.
        let p = v3(-p.x, p.y, p.z);
        // The palm is a cushion, and a little hollow.
        let q = v3(p.x / 2.12, (p.y + 0.66) / 0.80, (p.z + 1.60) / 2.02);
        let k = (q.x * q.x * q.x * q.x + q.z * q.z * q.z * q.z).sqrt();
        let mut d = ((k + q.y * q.y).sqrt() - 1.0) * 0.75;
        d = blend(d, limb(p, v3(0.0, -0.72, -2.7), v3(0.05, -0.85, -4.0), 1.15, 0.70), 0.8);
        // Heels of the thumb and of the small finger.
        d = blend(d, limb(p, v3(1.35, -0.45, -2.5), v3(1.95, -0.40, -1.5), 0.62, 0.62), 0.45);
        d = blend(d, limb(p, v3(-1.45, -0.48, -2.6), v3(-1.60, -0.50, -1.0), 0.58, 0.52), 0.45);
        let thumb = [[1.85f32, -0.42, -1.75, 0.62], [2.55, -0.18, -0.95, 0.50], [2.98, 0.20, -0.15, 0.44], [3.12, 0.62, 0.50, 0.35]];
        for j in 0..3 {
            let (a, b) = (thumb[j], thumb[j + 1]);
            d = blend(d, limb(p, v3(a[0], a[1], a[2]), v3(b[0], b[1], b[2]), a[3], b[3]), 0.30);
        }
        // Fingers that curl a little: where they start and lean, how long and how thick they are.
        for f in [[1.44f32, 0.13, 3.55, 0.47], [0.48, 0.04, 4.05, 0.49], [-0.50, -0.05, 3.70, 0.46], [-1.42, -0.17, 2.90, 0.40]] {
            let [x, lean, long, r] = f;
            let at = |t: f32| v3(x + lean * long * t, -0.46 + 1.25 * t * t * t + 0.05 * t, -0.05 + long * t * (1.0 - 0.10 * t * t));
            let mut e = limb(p, at(-0.12), at(0.42), r * 1.06, r);
            e = blend(e, limb(p, at(0.42), at(0.74), r, r * 0.93), 0.10);
            e = blend(e, limb(p, at(0.74), at(1.0), r * 0.93, r * 0.78), 0.10);
            d = blend(d, e, 0.16);
        }
        // The hollow that holds a star.
        let hole = 2.1 - (p - v3(0.0, 1.92, -1.35)).len();
        -blend(-d, -hole, 0.5)
    };
    melt(m, &pen(0x7c86d8, mat::SHADE), v3(-3.8, -2.3, -5.0), v3(2.9, 1.6, 4.4), 0.25, palm);
    m.end();
    // A closed lid of the Night with a few lashes, 6 wide, facing +z.
    m.begin();
    let shine = pen(0xffdc98, mat::GLOW);
    let lid = |t: f32| v3(t * 2.92, 0.62 - 1.20 * (1.0 - t * t) + 0.12 * t * t * t * t, 0.25 * (1.0 - t * t));
    let mut way = [[0.0f32; 4]; 17];
    for (k, w) in way.iter_mut().enumerate() {
        let t = k as f32 / 8.0 - 1.0;
        let q = lid(t);
        *w = [q.x, q.y, q.z, 0.045 + 0.29 * (1.0 - t * t)];
    }
    cord(m, &shine.size(1.0, 1.0, 0.7), 10, &way);
    for k in 0..5 {
        let t = (k as f32 - 2.0) * 0.36;
        let (o, long) = (lid(t), 0.80 - 0.30 * t * t);
        let (x, y) = (t * 1.0, -(1.0 - 0.32 * t * t));
        cord(m, &shine.part(1), 8, &[[o.x, o.y - 0.08, o.z, 0.15], [o.x + x * long * 0.42, o.y + y * long * 0.60, o.z + 0.10, 0.125], [o.x + x * long * 0.98, o.y + y * long * 0.98, o.z + 0.22, 0.095], [o.x + x * long * 1.55, o.y + y * long * 1.12, o.z + 0.32, 0.055]]);
    }
    m.end();
}

// ---------------------------------------------------------------- for every world

fn everywhere(m: &mut Meshes) {
    let wood = pen(0xa87858, mat::WOOD);
    let brass = pen(0xe0a84c, mat::SHELL);
    let iron = pen(0x4c4856, mat::SHELL);
    let hemp = pen(0xd9bc8c, mat::PLAIN);
    let patch = [0xf0785c, 0xffc45c, 0xfff0d8, 0x58a8a8, 0x9a86d0, 0xf0a0a8];
    // A balloon that carries people, 7 tall. Its basket is 1.5 wide inside, with the floor at 0.15.
    m.begin();
    let wide = |t: f32| {
        // From the mouth at 0 to the crown at 1.
        if t > 0.50 {
            let s = (t - 0.50) / 0.50;
            2.25 * max(1.0 - s * s, 0.0).sqrt()
        } else {
            0.52 + 1.73 * cos((0.50 - t) / 0.50 * Q)
        }
    };
    let skin = |g: f32, t: f32| {
        // Its gores swell between their seams.
        let r = wide(t) * (1.0 + 0.045 * abs(sin(g * PI)) * smooth(1.0, 0.85, t));
        let a = g / 12.0 * TAU;
        v3(sin(a) * r, 2.62 + 4.38 * t, cos(a) * r)
    };
    let row = [0.0f32, 0.17, 0.36, 0.55, 0.74, 0.90, 1.0];
    for g in 0..12 {
        for b in 0..6 {
            let c = patch[if b == 2 { [0usize, 2][g & 1] } else { (hash2(g as i32 * 3 + 1, b as i32 + 60) >> 7) as usize % 6 }];
            let h = hash2(g as i32, b as i32 + 20);
            sheet(m, &pen(c, mat::CLOTH).part((g as u32 & 1) + b as u32 % 3 * 2), 4, 3, |u, v| skin(g as f32 + u, mix(row[b], row[b + 1], v)), |_, _| hex(c));
            // Some patches carry a sign.
            if b == 2 && g & 1 == 1 {
                let q = sewn(&pen(patch[(g / 2) % 2 * 4], mat::CLOTH).part(8), g as f32 + 0.5, 0.455, 0.0, skin);
                if g % 4 == 1 { plump(m, &q, 20, 3, 0.05, |u| star(u, 5.0, 0.34, 0.16)); } else { plump(m, &q.size(0.28, 0.28, 1.0), 20, 3, 0.05, heart); }
            } else if b == 3 && h & 3 == 0 {
                let c = patch[(h >> 5) as usize % 6];
                sheet(m, &pen(c, mat::CLOTH).part(8), 3, 2, |u, v| {
                    let q = skin(g as f32 + 0.24 + 0.50 * u + 0.05 * v, mix(0.595, 0.685, v) + 0.012 * u);
                    v3(q.x * 1.012, q.y, q.z * 1.012)
                }, |_, _| hex(c));
            }
        }
    }
    torus(m, &hemp.part(9).at(0.0, 2.62, 0.0), 0.53, 0.05, 20, 6);
    lathe(m, &pen(0xf0785c, mat::CLOTH).part(9), 12, &[[0.42, 6.90], [0.30, 7.02], [0.0, 7.06]]);
    // A swag of cord around its middle.
    for g in 0..12 {
        let (a, b, c) = (skin(g as f32, 0.55), skin(g as f32 + 0.5, 0.505), skin(g as f32 + 1.0, 0.55));
        cord(m, &pen(0xfff0d8, mat::CLOTH).part(10), 4, &[[a.x, a.y, a.z, 0.026], [b.x * 1.012, b.y, b.z * 1.012, 0.026], [c.x, c.y, c.z, 0.026]]);
        ball(m, &pen(0xffc45c, mat::CLOTH).part(11).at(a.x * 1.01, a.y, a.z * 1.01).size(0.065, 0.065, 0.065), 7, 5);
    }
    // The basket, woven, with a padded rim.
    let wall = [[0.70f32, 0.70f32, 0.02f32], [0.76, 0.76, 0.06], [0.80, 0.80, 0.40], [0.80, 0.80, 0.80], [0.83, 0.83, 1.00], [0.77, 0.77, 1.00], [0.75, 0.75, 0.60], [0.71, 0.71, 0.16], [0.0, 0.0, 0.15]];
    tub(m, &hemp, 44, &wall, 0.26, |u, k| {
        let (i, j) = ((u * 44.0 + 0.5) as i32, (k * 2.0 + 0.5) as i32);
        if k > 6.8 { hex(0xb08a60) } else if (i + j) & 1 == 0 { hex(0xe0b478) } else { hex(0xa87448) }
    });
    for (y, r, c, e) in [(1.02f32, 0.80f32, 0xb0604c, 0.065f32), (0.08, 0.76, 0x8a5a48, 0.05)] {
        let mut way = [[0.0f32; 4]; 33];
        for (k, w) in way.iter_mut().enumerate() {
            let q = frame(k as f32 / 32.0 + 0.01, r, r, 0.26);
            *w = [q[0], y, q[1], e];
        }
        cord(m, &pen(c, mat::PLAIN).part(1), 7, &way);
    }
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        cord(m, &hemp.part(3), 5, &[[x * 0.74, 0.98, z * 0.74, 0.028], [x * 0.62, 1.7, z * 0.62, 0.026], [x * 0.38, 2.62, z * 0.38, 0.026]]);
        cord(m, &brass.part(4), 6, &[[x * 0.72, 1.0, z * 0.72, 0.035], [x * 0.30, 2.0, z * 0.30, 0.035]]);
        // Bags of sand.
        let q = pen(0xc89a6a, mat::CLOTH).part(5).at(x * 0.42, 0.92, z * 0.875);
        lathe(m, &q, 9, &[[0.0, -0.44], [0.10, -0.42], [0.13, -0.30], [0.10, -0.14], [0.035, -0.09], [0.06, -0.03], [0.0, -0.02]]);
        torus(m, &q.ink(0xf0785c).part(6).at(0.0, -0.09, 0.0), 0.04, 0.016, 7, 5);
    }
    lathe(m, &brass.part(6).at(0.0, 1.92, 0.0), 12, &[[0.0, 0.0], [0.20, 0.02], [0.34, 0.10], [0.36, 0.16], [0.20, 0.18], [0.16, 0.30], [0.0, 0.30]]);
    lathe(m, &pen(0xff9a38, mat::GLOW).part(7).at(0.0, 2.20, 0.0), 9, &[[0.0, 0.0], [0.15, 0.10], [0.12, 0.34], [0.04, 0.60], [0.0, 0.72]]);
    lathe(m, &pen(0xffe88a, mat::GLOW).part(8).at(0.0, 2.20, 0.09), 8, &[[0.0, 0.0], [0.085, 0.07], [0.05, 0.24], [0.0, 0.40]]);
    let k = m.end();
    m.mesh[k].two = 1;
    // A swing between two posts, 2.7 tall; one sits at 0.55.
    m.begin();
    for s in [-1.0f32, 1.0] {
        cord(m, &wood, 7, &[[s * 1.36, -0.2, 0.46, 0.085], [s * 1.18, 2.50, 0.03, 0.075]]);
        cord(m, &wood, 7, &[[s * 1.36, -0.2, -0.46, 0.085], [s * 1.18, 2.50, -0.03, 0.075]]);
        cord(m, &wood.ink(0x8a5f4c).part(1), 6, &[[s * 1.31, 0.75, 0.33, 0.05], [s * 1.31, 0.75, -0.33, 0.05]]);
        torus(m, &hemp.part(2).at(s * 1.185, 2.42, 0.0).size(1.0, 1.0, 1.25), 0.115, 0.035, 10, 5);
        let x = s * 0.44;
        cord(m, &hemp.part(3), 5, &[[x, 2.50, 0.0, 0.024], [x * 0.99, 1.5, 0.03, 0.024], [x, 0.56, 0.06, 0.024]]);
        torus(m, &hemp.part(4).at(x, 2.50, 0.0).roll(Q), 0.115, 0.03, 10, 5);
        ball(m, &hemp.part(4).at(x, 0.485, 0.06).size(0.045, 0.045, 0.045), 7, 5);
        // Flowers climb the ropes.
        for k in 0..5 {
            let y = 0.95 + k as f32 * 0.30;
            let a = k as f32 * 2.3 + s;
            for j in 0..2 {
                petal(m, &pen(0, mat::CLOTH).part(5).at(x, y - 0.06, 0.04).yaw(a + 1.0 + j as f32 * 2.6), 3, [0.13, 0.038, 0.45], [1.0, 0.7, 0.3], 0x4a9a5c, 0xa4d878);
            }
            if k & 1 == 0 {
                let q = pen([0xf0808a, 0xffd070, 0xfff4e4][k / 2], mat::CLOTH).part(6).at(x + sin(a) * 0.04, y, 0.04 + cos(a) * 0.04).yaw(a).pitch(Q - 0.3);
                for j in 0..5 {
                    ball(m, &q.yaw(j as f32 * 1.2566).at(0.0, 0.0, 0.042).size(0.030, 0.014, 0.034), 6, 4);
                }
                ball(m, &q.ink(0xf0a040).part(7).size(0.022, 0.022, 0.022), 6, 4);
            }
        }
        plump(m, &pen(0xffd070, mat::PLAIN).part(8).at(s * 1.18, 2.56, 0.11), 20, 4, 0.04, |u| star(u, 5.0, 0.13, 0.06));
    }
    cord(m, &wood.ink(0x94664f).part(9), 8, &[[-1.42, 2.52, 0.0, 0.085], [0.0, 2.55, 0.0, 0.085], [1.42, 2.52, 0.0, 0.085]]);
    soft(m, &wood.ink(0xc4906a).part(10).at(0.0, 0.52, 0.06), 0.54, 0.032, 0.16, 0.025);
    let k = m.end();
    m.mesh[k].two = 1;
    // A picnic: a cloth 2.2 wide with a basket, sandwiches and cups.
    m.begin();
    let lie = |x: f32, z: f32| v3(x, 0.022 + 0.018 * sin(x * 4.0 + z * 2.0) * sin(z * 3.5) + 0.02 * smooth(0.9, 1.1, max(abs(x), abs(z))) * sin(x * 9.0 + z * 8.0), z);
    for i in 0..10 {
        for j in 0..10 {
            let (x, z) = ((i as f32 - 5.0) * 0.22, (j as f32 - 5.0) * 0.22);
            let c = match (i & 1) + (j & 1) { 0 => 0xe8605a, 1 => 0xf6a89a, _ => 0xfff6e8 };
            sheet(m, &pen(c, mat::CLOTH), 1, 1, |u, v| lie(x + u * 0.22, z + (1.0 - v) * 0.22), |_, _| hex(c));
        }
    }
    let basket = hemp.at(-0.48, 0.03, -0.42).yaw(0.35);
    let wall = [[0.27f32, 0.19f32, 0.0f32], [0.31, 0.22, 0.03], [0.35, 0.26, 0.17], [0.37, 0.28, 0.31], [0.34, 0.25, 0.31], [0.32, 0.23, 0.20], [0.0, 0.0, 0.19]];
    tub(m, &basket.part(1), 36, &wall, 0.14, |u, k| if ((u * 36.0 + 0.5) as i32 + (k * 2.0 + 0.5) as i32) & 1 == 0 { hex(0xe0b478) } else { hex(0xa87448) });
    let mut way = [[0.0f32; 4]; 25];
    for (k, w) in way.iter_mut().enumerate() {
        let q = frame(k as f32 / 24.0 + 0.01, 0.36, 0.27, 0.14);
        *w = [q[0], 0.315, q[1], 0.026];
    }
    cord(m, &basket.ink(0xb0784c).part(2), 5, &way);
    cord(m, &basket.ink(0xb0784c).part(3), 6, &[[0.0, 0.28, -0.28, 0.024], [0.0, 0.52, -0.22, 0.022], [0.0, 0.62, 0.0, 0.022], [0.0, 0.52, 0.22, 0.022], [0.0, 0.28, 0.28, 0.024]]);
    // A checked napkin, bread and two apples look out.
    lump(m, &basket.ink(0x9ad0c8).of(mat::CLOTH).part(4).at(0.10, 0.28, 0.0).size(0.24, 0.10, 0.22), 11, 6, 0.4, 2.6, 4.0);
    cord(m, &basket.ink(0xd8954c).part(5), 8, &[[-0.20, 0.24, 0.05, 0.055], [-0.27, 0.42, 0.0, 0.060], [-0.38, 0.60, -0.05, 0.045]]);
    for (x, z) in [(0.05f32, 0.10f32), (0.16, -0.06)] {
        ball(m, &basket.ink(0xe0524c).of(mat::SHELL).part(6).at(x, 0.385, z).size(0.072, 0.066, 0.072), 9, 6);
        cord(m, &basket.ink(0x7a5040).part(7), 4, &[[x, 0.43, z, 0.008], [x + 0.012, 0.475, z, 0.007]]);
    }
    // Sandwiches on a plate.
    let plate = pen(0xfff8ea, mat::SHELL).at(0.42, 0.045, 0.30);
    lathe(m, &plate.part(8), 18, &[[0.0, 0.0], [0.17, 0.0], [0.30, 0.035], [0.29, 0.045], [0.17, 0.018], [0.0, 0.016]]);
    torus(m, &plate.ink(0x7ab4c0).part(9).at(0.0, 0.041, 0.0), 0.285, 0.008, 20, 5);
    for k in 0..3 {
        let q = plate.of(mat::PLAIN).at([-0.09f32, 0.10, 0.0][k], 0.022, [0.05f32, 0.04, -0.11][k]).yaw([0.5f32, 2.6, 4.3][k]);
        for (y, h, g, c) in [(0.030f32, 0.024f32, 1.0f32, 0xf4d8a4), (0.062, 0.010, 1.10, 0x7cc060), (0.080, 0.012, 1.02, 0xf07a5c), (0.098, 0.008, 1.06, 0xffd860), (0.126, 0.024, 1.0, 0xf4d8a4)] {
            // A slice cut to a triangle.
            plump(m, &q.ink(c).part(10 + (y * 100.0) as u32 % 3).at(0.0, y, 0.0).pitch(-Q), 15, 4, h, |u| {
                let e = star(u, 1.5, 0.150 * g, 0.080 * g);
                [e[0] * if g > 1.05 { 1.0 + 0.05 * sin(u * 50.0) } else { 1.0 }, e[1]]
            });
        }
    }
    // Two cups of tea and a small pot.
    for (x, z, c) in [(0.62f32, -0.22f32, 0x7ab4c0), (0.10, 0.66, 0xf0a0a8)] {
        let q = pen(c, mat::SHELL).at(x, 0.04, z).yaw(x * 3.0);
        lathe(m, &q.part(11), 12, &[[0.055, 0.0], [0.070, 0.01], [0.088, 0.06], [0.094, 0.13], [0.084, 0.13], [0.078, 0.10]]);
        lathe(m, &q.ink(0xb8683c).part(12), 12, &[[0.084, 0.105], [0.0, 0.106]]);
        cord(m, &q.part(11), 5, &[[0.085, 0.105, 0.0, 0.012], [0.135, 0.10, 0.0, 0.012], [0.13, 0.05, 0.0, 0.012], [0.078, 0.035, 0.0, 0.012]]);
    }
    let pot = pen(0xfff0d8, mat::SHELL).at(0.16, 0.04, -0.20).yaw(-0.6);
    lathe(m, &pot.part(13), 14, &[[0.0, 0.0], [0.085, 0.0], [0.145, 0.07], [0.135, 0.15], [0.075, 0.20], [0.0, 0.21]]);
    lathe(m, &pot.ink(0xf0a0a8).part(14), 12, &[[0.082, 0.195], [0.05, 0.225], [0.016, 0.232], [0.026, 0.262], [0.0, 0.272]]);
    cord(m, &pot.part(13), 6, &[[0.12, 0.07, 0.0, 0.030], [0.19, 0.11, 0.0, 0.022], [0.23, 0.19, 0.0, 0.016]]);
    cord(m, &pot.part(13), 5, &[[-0.12, 0.155, 0.0, 0.015], [-0.215, 0.15, 0.0, 0.015], [-0.205, 0.07, 0.0, 0.015], [-0.13, 0.05, 0.0, 0.015]]);
    let k = m.end();
    m.mesh[k].two = 1;
    // A bench, 1.8 wide, whose seat is at 0.5.
    m.begin();
    for s in [-1.0f32, 1.0] {
        cord(m, &iron.ink(0x3f6a70), 6, &[[s * 0.72, -0.1, 0.27, 0.036], [s * 0.72, 0.30, 0.24, 0.034], [s * 0.72, 0.68, 0.28, 0.034], [s * 0.72, 0.80, 0.10, 0.034], [s * 0.72, 0.76, -0.20, 0.032]]);
        cord(m, &iron.ink(0x3f6a70), 6, &[[s * 0.72, -0.1, -0.32, 0.036], [s * 0.72, 0.40, -0.22, 0.036], [s * 0.72, 1.02, -0.36, 0.032]]);
        cord(m, &iron.ink(0x3f6a70).part(1), 6, &[[s * 0.72, 0.43, 0.25, 0.032], [s * 0.72, 0.41, -0.22, 0.032]]);
        // A curl under each arm.
        let mut way = [[0.0f32; 4]; 14];
        for (k, w) in way.iter_mut().enumerate() {
            let t = k as f32 / 13.0;
            let (a, r) = (t * 8.0, 0.105 * (1.0 - 0.8 * t));
            *w = [s * 0.72, 0.595 + sin(a) * r, 0.02 + cos(a) * r, 0.015];
        }
        cord(m, &brass.part(2), 5, &way);
        ball(m, &brass.part(3).at(s * 0.72, 1.06, -0.37).size(0.05, 0.055, 0.05), 9, 6);
    }
    for k in 0..4 {
        soft(m, &wood.ink([0xc4906a, 0xb8825e][k & 1]).part(4 + (k as u32 & 1)).at(0.0, 0.475 + 0.006 * (k as f32 - 1.5) * (k as f32 - 1.5), -0.17 + 0.135 * k as f32), 0.90, 0.026, 0.060, 0.022);
    }
    for k in 0..3 {
        let y = 0.635 + k as f32 * 0.135;
        soft(m, &wood.ink([0xc4906a, 0xb8825e][k & 1]).part(6 + (k as u32 & 1)).at(0.0, y, -0.245 - 0.032 * k as f32).pitch(-0.22), 0.90 - if k == 2 { 0.06 } else { 0.0 }, 0.058, 0.024, 0.020);
    }
    plump(m, &pen(0xf0785c, mat::PLAIN).part(8).at(0.0, 0.905, -0.275).pitch(-0.22).size(0.085, 0.085, 1.0), 20, 4, 0.022, heart);
    // Somebody left a cushion.
    plump(m, &pen(0xffd58a, mat::CLOTH).part(9).at(-0.50, 0.70, -0.10).yaw(0.25).pitch(-0.42).roll(0.12), 32, 8, 0.075, |u| {
        let q = frame(-u, 0.20, 0.19, 0.05);
        let d = 1.0 + 3.0 * abs(q[0] * q[1]);
        [q[0] * d, q[1] * d]
    });
    m.end();
    // A wind chime on a post, 2 tall.
    m.begin();
    cord(m, &wood.ink(0x94664f), 7, &[[-0.34, -0.2, 0.0, 0.065], [-0.36, 0.7, 0.02, 0.055], [-0.32, 1.45, 0.0, 0.050], [-0.18, 1.88, 0.0, 0.045], [0.08, 1.97, 0.0, 0.040], [0.26, 1.86, 0.0, 0.032], [0.24, 1.76, 0.0, 0.020]]);
    for k in 0..5 {
        let a = k as f32 * 1.26 + 0.3;
        lump(m, &pen([0xb8aea8, 0x9c9498][k & 1], mat::PLAIN).part(1 + (k as u32 & 1)).at(-0.34 + sin(a) * 0.13, 0.02, cos(a) * 0.13).size(0.09, 0.07, 0.08), 7, 5, 0.35, 1.7, k as f32);
    }
    for k in 0..3 {
        petal(m, &pen(0, mat::CLOTH).part(3).at(-0.36, 0.55 + 0.22 * k as f32, 0.04).yaw(k as f32 * 2.2), 3, [0.16, 0.045, 0.45], [0.9, 0.8, 0.3], 0x4a9a5c, 0xa4d878);
    }
    let c = v3(0.10, 1.68, 0.0);
    for s in [-1.0f32, 0.0, 1.0] {
        cord(m, &hemp.part(4), 3, &[[c.x, 1.93, 0.0, 0.007], [c.x + s * 0.13, c.y, if s == 0.0 { 0.13 } else { -0.06 }, 0.007]]);
    }
    torus(m, &brass.part(5).at(c.x, c.y, 0.0), 0.150, 0.020, 20, 6);
    plump(m, &brass.part(5).at(c.x, c.y, 0.0).pitch(-Q), 20, 3, 0.012, |u| star(u, 5.0, 0.15, 0.06));
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        let (x, z) = (c.x + sin(a) * 0.150, cos(a) * 0.150);
        let long = 0.34 + 0.055 * k as f32;
        cord(m, &hemp.part(4), 3, &[[x, c.y, z, 0.006], [x, c.y - 0.12, z, 0.006]]);
        lathe(m, &if k & 1 == 0 { pen([0x9fe4f0, 0, 0xffc8d8, 0, 0xc8f0b8, 0][k], mat::CRYSTAL) } else { brass }.part(6 + k as u32).at(x, c.y - 0.12 - long, z), 9, &[[0.0, 0.0], [0.027, 0.004], [0.028, long - 0.006], [0.0, long]]);
    }
    cord(m, &hemp.part(4), 3, &[[c.x, c.y, 0.0, 0.007], [c.x, 0.78, 0.0, 0.007]]);
    ball(m, &pen(0xffe08a, mat::GLOW).part(12).at(c.x, 1.26, 0.0).size(0.060, 0.060, 0.060), 11, 7);
    // The strip of paper that the wind takes, with a wish on it.
    sheet(m, &pen(0xfff4dc, mat::CLOTH).part(13), 2, 5, |u, v| v3(c.x + (u - 0.5) * 0.13, 0.50 + v * 0.30, 0.03 * sin(v * 6.0) + (u - 0.5) * 0.03), |_, v| if v < 0.15 { hex(0xf0785c) } else { hex(0xfff4dc) });
    let k = m.end();
    m.mesh[k].two = 1;
    // A pot of flowers, 0.75 tall.
    m.begin();
    lathe(m, &pen(0xc87050, mat::PLAIN), 16, &[[0.0, 0.0], [0.155, 0.0], [0.175, 0.03], [0.225, 0.27], [0.225, 0.275]]);
    lathe(m, &pen(0xd88460, mat::PLAIN).part(1), 16, &[[0.215, 0.255], [0.25, 0.26], [0.258, 0.30], [0.252, 0.345], [0.225, 0.35], [0.21, 0.31]]);
    lathe(m, &pen(0x6a4a40, mat::PLAIN).part(2), 14, &[[0.215, 0.315], [0.12, 0.335], [0.0, 0.34]]);
    torus(m, &pen(0xfff0d8, mat::PLAIN).part(3).at(0.0, 0.13, 0.0), 0.197, 0.010, 18, 5);
    for k in 0..9 {
        let h = unit(hash2(k, 47));
        petal(m, &pen(0, mat::CLOTH).part(4 + k as u32 % 3).at(0.0, 0.32, 0.0).yaw(k as f32 * 2.4).at(0.0, 0.0, 0.05), 4, [0.24 + 0.08 * h, 0.060, 0.5], [0.55 + 0.5 * h, 0.9, 0.35], 0x3f8a54, 0x9ad070);
    }
    for (k, a) in [[0.02f32, 0.01, 0.72, 0.095], [0.15, 0.08, 0.60, 0.080], [-0.15, 0.06, 0.62, 0.085], [-0.03, -0.15, 0.58, 0.075], [0.04, 0.17, 0.50, 0.070]].iter().enumerate() {
        let [x, z, y, r] = *a;
        let c = [0xffc850, 0xf0707c, 0xb090e0, 0xfff4e4, 0xf59a5c][k];
        cord(m, &pen(0x5aa060, mat::PLAIN).part(7), 4, &[[x * 0.3, 0.33, z * 0.3, 0.011], [x * 0.8, mix(0.33, y, 0.6), z * 0.8, 0.010], [x, y, z, 0.010]]);
        let q = pen(c, mat::CLOTH).at(x, y, z).yaw(atan2(x, z)).pitch(0.55 + 0.25 * (k & 1) as f32);
        for j in 0..7 {
            petal(m, &q.part(8 + (j & 1)).yaw(j as f32 * 0.8976), 3, [r, r * 0.36, 0.68], [1.25, 0.25, 0.3], c, c);
        }
        ball(m, &q.ink(if k == 0 { 0xa8643c } else { 0xffd860 }).part(10).at(0.0, 0.010, 0.0).size(r * 0.34, r * 0.22, r * 0.34), 8, 5);
    }
    let k = m.end();
    m.mesh[k].two = 1;
    // A sprout with its first two leaves, 0.2 tall.
    m.begin();
    lump(m, &pen(0x7a5648, mat::PLAIN).at(0.0, 0.0, 0.0).size(0.085, 0.032, 0.080), 16, 8, 0.22, 1.6, 3.0);
    for (x, z, r) in [(0.055f32, 0.035f32, 0.014f32), (-0.045, 0.050, 0.011), (-0.02, -0.06, 0.012)] {
        ball(m, &pen(0xc8b8a8, mat::PLAIN).part(5).at(x, 0.017, z).size(r, r * 0.75, r), 7, 5);
    }
    cord(m, &pen(0xa4d870, mat::PLAIN).part(1), 6, &[[0.0, 0.0, 0.0, 0.012], [0.008, 0.06, 0.0, 0.010], [0.0, 0.115, 0.004, 0.009]]);
    petal(m, &pen(0, mat::CLOTH).part(2).at(0.0, 0.112, 0.004).yaw(1.2), 6, [0.125, 0.038, 0.55], [0.55, 0.95, 0.35], 0x6cb858, 0xc8f088);
    petal(m, &pen(0, mat::CLOTH).part(3).at(0.0, 0.112, 0.004).yaw(-1.7), 6, [0.105, 0.033, 0.55], [0.70, 0.95, 0.35], 0x6cb858, 0xc8f088);
    ball(m, &pen(0xe8fbff, mat::GLOW).part(4).at(0.092, 0.171, 0.036).size(0.009, 0.010, 0.009), 7, 5);
    let k = m.end();
    m.mesh[k].two = 1;
    // A closed bud with a light in it, 0.4 tall.
    m.begin();
    cord(m, &pen(0x6cb070, mat::PLAIN), 6, &[[0.0, -0.05, 0.0, 0.016], [0.016, 0.08, 0.0, 0.013], [0.0, 0.20, 0.0, 0.014]]);
    for (y, a) in [(0.03f32, 0.6f32), (0.05, 3.6)] {
        petal(m, &pen(0, mat::CLOTH).part(1).at(0.006, y, 0.0).yaw(a), 5, [0.18, 0.036, 0.5], [0.65, 0.95, 0.35], 0x3f8a5c, 0xa4d880);
    }
    let first = m.nv;
    lathe(m, &pen(0xffd878, mat::GLOW).part(2).at(0.0, 0.19, 0.0), 14, &[[0.0, 0.0], [0.040, 0.022], [0.056, 0.075], [0.042, 0.135], [0.016, 0.180], [0.0, 0.198]]);
    m.tint_by_height(first, 0xffb85c, 0xfff6cc);
    // Five folds that will be the rays of a star.
    for k in 0..5 {
        petal(m, &pen(0, mat::GLOW).part(3 + (k as u32 & 1)).at(0.0, 0.192, 0.0).yaw(k as f32 * 1.2566).at(0.0, 0.0, 0.012), 7, [0.236, 0.047, 0.45], [1.05, -2.10, 0.38], 0xe88038, 0xffdc88);
    }
    for k in 0..5 {
        petal(m, &pen(0, mat::CLOTH).part(5 + (k as u32 & 1)).at(0.0, 0.185, 0.0).yaw(k as f32 * 1.2566 + 0.63).at(0.0, 0.0, 0.012), 5, [0.115, 0.036, 0.42], [1.22, -1.45, 0.38], 0x3f8a5c, 0x8ccc78);
    }
    let k = m.end();
    m.mesh[k].two = 1;
    // The same in bloom, 0.7 tall: a star that is open to the sky.
    m.begin();
    cord(m, &pen(0x6cb070, mat::PLAIN), 7, &[[0.0, -0.05, 0.0, 0.022], [0.030, 0.20, 0.01, 0.018], [0.0, 0.50, 0.0, 0.017]]);
    for (y, a, l) in [(0.05f32, 0.5f32, 0.30f32), (0.09, 2.7, 0.27), (0.16, 4.6, 0.23)] {
        petal(m, &pen(0, mat::CLOTH).part(1 + (y * 20.0) as u32 % 2).at(0.012, y, 0.0).yaw(a), 6, [l, 0.055, 0.5], [0.60, 1.05, 0.35], 0x3f8a5c, 0xa4d880);
    }
    // It looks up and a little to the front.
    let bloom = pen(0, mat::GLOW).at(0.0, 0.52, 0.0).pitch(0.42);
    for (n, len, open, low, high) in [(5, 0.265f32, 1.42f32, 0xff9c38, 0xffe08a), (5, 0.165, 1.02, 0xf07a38, 0xffc868)] {
        for k in 0..n {
            let a = (k as f32 + if len < 0.2 { 0.5 } else { 0.0 }) * 1.2566;
            petal(m, &bloom.part(3 + (k as u32 & 1) + if len < 0.2 { 2 } else { 0 }).yaw(a).at(0.0, 0.0, 0.012), 7, [len, len * 0.27, 0.40], [open, -0.35, 0.42], low, high);
        }
    }
    ball(m, &bloom.ink(0xfffbe4).part(7).at(0.0, 0.032, 0.0).size(0.042, 0.038, 0.042), 10, 6);
    for k in 0..5 {
        let a = k as f32 * 1.2566 + 0.3;
        cord(m, &bloom.ink(0xffe08a).part(8), 4, &[[sin(a) * 0.02, 0.04, cos(a) * 0.02, 0.005], [sin(a) * 0.055, 0.105, cos(a) * 0.055, 0.004]]);
        ball(m, &bloom.ink(0xfffbe4).part(9).at(sin(a) * 0.057, 0.112, cos(a) * 0.057).size(0.011, 0.011, 0.011), 6, 4);
    }
    for k in 0..5 {
        petal(m, &pen(0, mat::CLOTH).part(10).at(0.0, 0.505, 0.0).pitch(0.42).yaw(k as f32 * 1.2566 + 0.63), 3, [0.12, 0.030, 0.45], [1.75, -0.2, 0.2], 0x3f8a5c, 0x8ccc78);
    }
    let k = m.end();
    m.mesh[k].two = 1;
    // An old camera on three legs, 1.3 tall. Its lens is at 1.05 and looks to +z.
    m.begin();
    for k in 0..3 {
        let a = k as f32 * 2.0944 + PI;
        cord(m, &wood.ink(0xb8825e).part(k as u32 & 1), 6, &[[sin(a) * 0.06, 0.84, cos(a) * 0.06, 0.026], [sin(a) * 0.36, -0.03, cos(a) * 0.36, 0.020]]);
        ball(m, &brass.part(2).at(sin(a) * 0.215, 0.40, cos(a) * 0.215).size(0.034, 0.034, 0.034), 8, 5);
        ball(m, &iron.part(3).at(sin(a) * 0.36, 0.0, cos(a) * 0.36).size(0.026, 0.030, 0.026), 7, 5);
    }
    lathe(m, &brass.part(2), 12, &[[0.0, 0.80], [0.09, 0.81], [0.10, 0.85], [0.075, 0.885], [0.0, 0.89]]);
    soft(m, &wood.ink(0x7d4a40).part(4).at(0.0, 0.91, 0.02), 0.115, 0.018, 0.21, 0.012);
    let body = wood.ink(0x9a5a48).at(0.0, 1.075, 0.0);
    soft(m, &body.part(5).at(0.0, 0.0, -0.13), 0.180, 0.155, 0.070, 0.020);
    border(m, &brass.part(6).at(0.0, 1.075, -0.062), 0.150, 0.126, 0.02, 0.014, 0.012);
    // Leather in folds from the box to the board of the lens.
    sheet(m, &pen(0x4c3a48, mat::PLAIN).part(7), 28, 12, |u, v| {
        let q = v * 6.0;
        let fold = 1.0 - 0.13 * abs(sin(q * PI));
        let r = mix(0.138, 0.088, v) * fold;
        let o = frame(-u, r, r * 0.92, 0.02);
        v3(o[0], 1.075 + o[1], -0.065 + 0.20 * v)
    }, |_, v| mix_color(hex(0x3a2c3c), hex(0x8a5a5c), abs(sin(v * 6.0 * PI))));
    soft(m, &body.ink(0xb0684c).part(8).at(0.0, 0.0, 0.150), 0.115, 0.115, 0.018, 0.014);
    lathe(m, &brass.part(9).at(0.0, 1.075, 0.165).pitch(Q), 14, &[[0.080, 0.0], [0.082, 0.02], [0.066, 0.03], [0.066, 0.09], [0.080, 0.10], [0.082, 0.13], [0.064, 0.13], [0.058, 0.115]]);
    ball(m, &pen(0x3a5a88, mat::SHELL).part(10).at(0.0, 1.075, 0.268).size(0.064, 0.064, 0.026), 13, 7);
    ball(m, &pen(0xf0f8ff, mat::GLOW).part(11).at(-0.022, 1.098, 0.290).size(0.014, 0.017, 0.006), 6, 4);
    lathe(m, &brass.part(12).at(0.105, 1.225, -0.10).pitch(Q), 9, &[[0.0, -0.05], [0.030, -0.045], [0.030, 0.06], [0.036, 0.07], [0.0, 0.065]]);
    // A dish for the flash, and the cloth to hide under.
    cord(m, &brass.part(12), 5, &[[-0.17, 1.10, -0.11, 0.012], [-0.23, 1.14, -0.09, 0.012], [-0.24, 1.24, -0.07, 0.012]]);
    m.dome(&pen(0xb8bccc, mat::PLAIN).part(13).at(-0.24, 1.275, -0.03).pitch(Q).size(0.075, 0.045, 0.075), 10, 3, 0.0, 0.5);
    ball(m, &pen(0xfff2b8, mat::GLOW).part(14).at(-0.24, 1.275, -0.03).size(0.028, 0.034, 0.028), 8, 5);
    sheet(m, &pen(0, mat::CLOTH).part(15), 20, 7, |u, v| {
        // From the front edge of the box over its top and down behind.
        let (a, d) = ((u - 0.5) * 2.0, 1.0 - v);
        let side = smooth(0.42, 0.62, abs(a));
        let x = clamp(a / 0.52, -1.0, 1.0) * 0.196 + (a - clamp(a, -0.52, 0.52)) * 0.05;
        let drop = max(abs(a) - 0.52, 0.0) * 0.62;
        let back = smooth(0.40, 0.62, d);
        let z = mix(-0.085 - 0.32 * d, -0.225 - 0.10 * (d - 0.5) + 0.018 * sin(a * 11.0) * d, back) - 0.02 * side;
        v3(-x * (1.0 + 0.10 * back), 1.242 - drop * (1.0 - 0.72 * back) - back * (d - 0.40) * 0.78 + 0.004 * sin(a * 9.0), z)
    }, |u, v| if v < 0.10 || abs(u - 0.5) > 0.47 { hex(0xffd070) } else { hex(0x8a3a50) });
    let k = m.end();
    m.mesh[k].two = 1;
    // A pot of soup that steams, 0.62 tall without its steam.
    m.begin();
    let copper = pen(0xc87048, mat::SHELL);
    for k in 0..3 {
        let a = k as f32 * 2.0944 + 0.5;
        cord(m, &iron, 6, &[[sin(a) * 0.24, 0.16, cos(a) * 0.24, 0.036], [sin(a) * 0.30, 0.0, cos(a) * 0.30, 0.030]]);
    }
    lathe(m, &copper.part(1), 20, &[[0.0, 0.07], [0.18, 0.08], [0.32, 0.19], [0.36, 0.34], [0.33, 0.48], [0.315, 0.53], [0.355, 0.57]]);
    torus(m, &copper.ink(0xe89868).part(2).at(0.0, 0.575, 0.0), 0.345, 0.024, 24, 6);
    torus(m, &copper.ink(0xe89868).part(2).at(0.0, 0.20, 0.0), 0.330, 0.012, 24, 5);
    lathe(m, &copper.ink(0x9a5038).part(3), 20, &[[0.335, 0.575], [0.305, 0.52], [0.30, 0.48]]);
    lathe(m, &pen(0xf0a848, mat::SHELL).part(4), 20, &[[0.312, 0.515], [0.2, 0.518], [0.0, 0.518]]);
    // Carrots, peas, and a star of dough swim in it.
    for (k, a) in [[0.13f32, 0.12, 0.052], [-0.15, 0.07, 0.046], [0.02, -0.18, 0.050], [0.19, -0.08, 0.040]].iter().enumerate() {
        lathe(m, &pen(0xf07838, mat::PLAIN).part(5 + (k as u32 & 1)).at(a[0], 0.512, a[1]).pitch(0.12), 9, &[[a[2], 0.0], [a[2], 0.016], [a[2] * 0.85, 0.024], [0.0, 0.025]]);
    }
    for k in 0..7 {
        let a = k as f32 * 2.4;
        ball(m, &pen(0x7cc060, mat::PLAIN).part(7).at(sin(a) * (0.08 + 0.026 * k as f32), 0.520, cos(a) * (0.08 + 0.026 * k as f32)).size(0.021, 0.019, 0.021), 6, 4);
    }
    plump(m, &pen(0xfff0c8, mat::PLAIN).part(8).at(-0.05, 0.522, 0.19).pitch(-Q), 20, 3, 0.02, |u| star(u, 5.0, 0.070, 0.036));
    for s in [-1.0f32, 1.0] {
        cord(m, &iron.part(9), 6, &[[s * 0.345, 0.43, 0.09, 0.020], [s * 0.445, 0.465, 0.06, 0.020], [s * 0.445, 0.465, -0.06, 0.020], [s * 0.345, 0.43, -0.09, 0.020]]);
    }
    // The ladle leans on the rim.
    cord(m, &wood.ink(0xc4906a).part(10), 6, &[[0.08, 0.555, 0.10, 0.017], [0.27, 0.680, 0.03, 0.017], [0.47, 0.860, -0.05, 0.020]]);
    m.dome(&wood.ink(0xc4906a).part(11).at(0.04, 0.550, 0.115).size(0.080, 0.055, 0.080), 9, 3, 0.0, 0.5);
    lathe(m, &pen(0xf6bc60, mat::SHELL).part(12).at(0.04, 0.545, 0.115), 9, &[[0.074, 0.0], [0.0, 0.001]]);
    // Steam goes up in small clouds.
    for (k, a) in [[-0.13f32, 0.66, -0.02, 0.085], [-0.05, 0.71, 0.03, 0.060], [-0.17, 0.75, 0.02, 0.055], [-0.07, 0.83, -0.03, 0.062], [-0.11, 0.93, 0.0, 0.042], [-0.05, 0.99, -0.02, 0.026]].iter().enumerate() {
        ball(m, &pen(0xfffaf2, mat::PUFF).part(13).at(a[0], a[1], a[2]).yaw(k as f32).size(a[3], a[3] * 0.85, a[3]), 11, 7);
    }
    let k = m.end();
    m.mesh[k].two = 1;
}
