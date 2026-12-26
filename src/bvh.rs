//! Boxes within boxes, so that a ray finds what it hits without asking every triangle.

use crate::frame::{Inst, MAX_INST};
use crate::gpu::*;
use crate::level::{Level, MAX_PROPS};
use crate::math::*;
use crate::mesh::{MAX_INDICES, MAX_MESHES, Meshes, mat};
use crate::models::id;
use crate::stage::{carded, group};
use crate::terrain::{MAX_ISLES, Terrain};

pub const MAX_TRIS3: usize = MAX_INDICES / 3 + 60_000;
pub const MAX_NODES3: usize = 900_000;
const LEAF: u32 = 0x8000_0000;
const NONE: u32 = 0xffff_ffff;

/// Two boxes, and what is in each: another node, or triangles (or one thing).
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct Node {
    pub lo0: V3,
    pub in0: u32,
    pub hi0: V3,
    pub pad0: u32,
    pub lo1: V3,
    pub in1: u32,
    pub hi1: V3,
    pub pad1: u32,
}
/// A corner and the two edges from it, with the place of the triangle in its index list.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct Tri3 {
    pub p: V3,
    pub at: u32,
    pub e: V3,
    pub kind: u32,
    pub f: V3,
    pub pad: u32,
}
/// A thing in the world: how to take a ray into its own space, and its tree.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct Thing {
    pub rx: [f32; 4],
    pub ry: [f32; 4],
    pub rz: [f32; 4],
    pub root: u32,
    /// The number of its instance. Still ones have bit 16 set, and islands bit 18.
    pub id: u32,
    /// The robot that it is a part of, or 0.
    pub part_of: u32,
    pub pad: u32,
}
pub const STILL: u32 = 0x10000;
pub const ISLE: u32 = 0x40000;

/// Trees of everything that stands still.
#[repr(C, align(16))]
pub struct Woods {
    pub nodes: [Node; MAX_NODES3],
    pub tris: [Tri3; MAX_TRIS3],
    pub things: [Thing; MAX_PROPS + MAX_ISLES],
    /// The tree of each mesh, and its box.
    pub root: [u32; MAX_MESHES],
    pub lo: [V3; MAX_MESHES],
    pub hi: [V3; MAX_MESHES],
    pub nnodes: usize,
    pub ntris: usize,
    /// Where the meshes end and the world begins.
    pub mesh_nodes: usize,
    pub mesh_tris: usize,
    pub nthings: usize,
    pub top: u32,
}
/// The tree of what moves, made anew for every picture. Its first node also leads to what stands still.
#[repr(C, align(16))]
pub struct Moving {
    pub nodes: [Node; MAX_INST + 8],
    pub things: [Thing; MAX_INST],
    pub nnodes: usize,
    pub nthings: usize,
}

/// Room to sort in.
#[repr(C)]
pub struct Sorter {
    pub lo: [V3; MAX_TRIS3],
    pub hi: [V3; MAX_TRIS3],
    pub order: [u32; MAX_TRIS3],
    pub other: [u32; MAX_TRIS3],
    pub todo: [[u32; 4]; 256],
}

#[inline(always)]
fn low(a: V3, b: V3) -> V3 {
    v3(min(a.x, b.x), min(a.y, b.y), min(a.z, b.z))
}
#[inline(always)]
fn high(a: V3, b: V3) -> V3 {
    v3(max(a.x, b.x), max(a.y, b.y), max(a.z, b.z))
}
const FAR3: V3 = V3 { x: 1e9, y: 1e9, z: 1e9 };
fn area(lo: V3, hi: V3) -> f32 {
    let d = hi - lo;
    if d.x < 0.0 { 0.0 } else { d.x * d.y + d.y * d.z + d.z * d.x }
}
fn axis_of(p: V3, k: usize) -> f32 {
    if k == 0 { p.x } else if k == 1 { p.y } else { p.z }
}
const BINS: usize = 12;

impl Sorter {
    fn bounds(&self, first: usize, n: usize) -> (V3, V3) {
        let (mut lo, mut hi) = (FAR3, -FAR3);
        for k in &self.order[first..first + n] {
            lo = low(lo, self.lo[*k as usize]);
            hi = high(hi, self.hi[*k as usize]);
        }
        (lo, hi)
    }
    /// Splits a stretch of the order in two where rays will have the least to test.
    fn split(&mut self, first: usize, n: usize) -> usize {
        let (mut lo, mut hi) = (FAR3, -FAR3);
        for k in &self.order[first..first + n] {
            let c = (self.lo[*k as usize] + self.hi[*k as usize]) * 0.5;
            lo = low(lo, c);
            hi = high(hi, c);
        }
        let mut best = (1e30, 0, 0);
        for axis in 0..3 {
            let (a, b) = (axis_of(lo, axis), axis_of(hi, axis));
            if b - a < 1e-5 {
                continue;
            }
            let k = BINS as f32 * 0.9999 / (b - a);
            let mut bins = [(FAR3, -FAR3, 0u32); BINS];
            for q in &self.order[first..first + n] {
                let (l, h) = (self.lo[*q as usize], self.hi[*q as usize]);
                let i = ((axis_of(l + h, axis) * 0.5 - a) * k) as i32 as usize;
                let e = &mut bins[i.min(BINS - 1)];
                *e = (low(e.0, l), high(e.1, h), e.2 + 1);
            }
            let mut right = [0.0f32; BINS];
            let (mut l, mut h, mut c) = (FAR3, -FAR3, 0);
            for i in (1..BINS).rev() {
                l = low(l, bins[i].0);
                h = high(h, bins[i].1);
                c += bins[i].2;
                right[i] = area(l, h) * c as f32;
            }
            let (mut l, mut h, mut c) = (FAR3, -FAR3, 0);
            for i in 0..BINS - 1 {
                l = low(l, bins[i].0);
                h = high(h, bins[i].1);
                c += bins[i].2;
                if c == 0 || c == n as u32 {
                    continue;
                }
                let cost = area(l, h) * c as f32 + right[i + 1];
                if cost < best.0 {
                    best = (cost, axis, i + 1);
                }
            }
        }
        if best.0 >= 1e30 {
            return n / 2;
        }
        let (a, b) = (axis_of(lo, best.1), axis_of(hi, best.1));
        let k = BINS as f32 * 0.9999 / (b - a);
        let (mut i, mut j) = (0, 0);
        for q in first..first + n {
            let v = self.order[q];
            let c = ((axis_of(self.lo[v as usize] + self.hi[v as usize], best.1) * 0.5 - a) * k) as i32 as usize;
            if c.min(BINS - 1) < best.2 {
                self.order[first + i] = v;
                i += 1;
            } else {
                self.other[j] = v;
                j += 1;
            }
        }
        for q in 0..j {
            self.order[first + i + q] = self.other[q];
        }
        i
    }
    /// Makes a tree over `order[..n]`. Leaves hold up to `most`, counted from `base`. Gives its root.
    fn tree(&mut self, nodes: &mut [Node], used: &mut usize, n: usize, most: usize, base: u32) -> u32 {
        let leaf = |first: usize, n: usize| LEAF | (n as u32) << 26 | (base + first as u32);
        let root = *used as u32;
        *used += 1;
        // An empty side is a point so far away that no ray gets there.
        let blank = Node { lo0: FAR3, in0: NONE, hi0: FAR3, pad0: 0, lo1: FAR3, in1: NONE, hi1: FAR3, pad1: 0 };
        nodes[root as usize] = blank;
        if n <= most {
            if n > 0 {
                let (lo, hi) = self.bounds(0, n);
                nodes[root as usize] = Node { lo0: lo, hi0: hi, in0: leaf(0, n), ..blank };
            }
            return root;
        }
        self.todo[0] = [0, n as u32, root, 0];
        let mut top = 1;
        while top > 0 {
            top -= 1;
            let [first, n, node, _] = self.todo[top];
            let (first, n) = (first as usize, n as usize);
            let left = self.split(first, n);
            for (side, at, count) in [(0, first, left), (1, first + left, n - left)] {
                let (lo, hi) = self.bounds(at, count);
                let inside = if count <= most {
                    leaf(at, count)
                } else {
                    let k = *used;
                    *used += 1;
                    nodes[k] = blank;
                    self.todo[top] = [at as u32, count as u32, k as u32, 0];
                    top += 1;
                    k as u32
                };
                let q = &mut nodes[node as usize];
                if side == 0 {
                    (q.lo0, q.hi0, q.in0) = (lo, hi, inside);
                } else {
                    (q.lo1, q.hi1, q.in1) = (lo, hi, inside);
                }
            }
        }
        root
    }
}

/// The way back from the world into a thing.
fn invert(m: &M34) -> ([f32; 4], [f32; 4], [f32; 4]) {
    let c = m.y.cross(m.z);
    let det = m.x.dot(c);
    let k = 1.0 / if abs(det) < 1e-12 { 1e-12 } else { det };
    let (a, b, c) = (c * k, m.z.cross(m.x) * k, m.x.cross(m.y) * k);
    ([a.x, a.y, a.z, -a.dot(m.t)], [b.x, b.y, b.z, -b.dot(m.t)], [c.x, c.y, c.z, -c.dot(m.t)])
}

impl Woods {
    /// The trees of all meshes.
    pub fn meshes(&mut self, s: &mut Sorter, m: &Meshes) {
        (self.nnodes, self.ntris) = (0, 0);
        for k in 0..m.nm {
            let q = m.mesh[k];
            let n = q.ni as usize / 3;
            // Crowns under sprays of leaves are drawn smaller, and are smaller here as well.
            let at = |i: usize| {
                let v = &m.verts[m.index[i] as usize];
                if v.c >> 24 & 15 == mat::LEAF && carded(k as u32) { v.p - v.n * if k == id::BUSH { 0.10 } else { 0.24 } } else { v.p }
            };
            for t in 0..n {
                let i = q.i0 as usize + t * 3;
                let (a, b, c) = (at(i), at(i + 1), at(i + 2));
                (s.lo[t], s.hi[t], s.order[t]) = (low(a, low(b, c)), high(a, high(b, c)), t as u32);
            }
            let base = self.ntris as u32;
            self.root[k] = s.tree(&mut self.nodes, &mut self.nnodes, n, 4, base);
            (self.lo[k], self.hi[k]) = s.bounds(0, n);
            for t in 0..n {
                let i = q.i0 as usize + s.order[t] as usize * 3;
                let (a, b, c) = (at(i), at(i + 1), at(i + 2));
                self.tris[base as usize + t] = Tri3 { p: a, at: i as u32, e: b - a, kind: m.verts[m.index[i] as usize].c >> 24 & 15, f: c - a, pad: 0 };
            }
            self.ntris += n;
        }
        (self.mesh_nodes, self.mesh_tris) = (self.nnodes, self.ntris);
    }
    /// The trees of the islands, and the one over everything that stands still.
    pub fn world(&mut self, s: &mut Sorter, land: &Terrain, level: &Level) {
        (self.nnodes, self.ntris, self.nthings) = (self.mesh_nodes, self.mesh_tris, 0);
        for k in 0..land.count {
            let it = &land.isles[k];
            let mut n = 0;
            let base = self.ntris;
            for c in &land.chunks[it.c0 as usize..(it.c0 + it.nc) as usize] {
                if c.lod != 0 {
                    continue;
                }
                for t in 0..c.ni as usize / 3 {
                    let i = c.i0 as usize + t * 3;
                    let (a, b, c) = (land.verts[land.index[i] as usize], land.verts[land.index[i + 1] as usize].p, land.verts[land.index[i + 2] as usize].p);
                    (s.lo[n], s.hi[n], s.order[n]) = (low(a.p, low(b, c)), high(a.p, high(b, c)), n as u32);
                    self.tris[base + n] = Tri3 { p: a.p, at: i as u32, e: b - a.p, kind: a.c >> 24 & 15, f: c - a.p, pad: 0 };
                    n += 1;
                }
            }
            let root = s.tree(&mut self.nodes, &mut self.nnodes, n, 4, base as u32);
            // Puts the triangles in the order of the tree.
            for t in 0..n {
                let mut from = s.order[t] as usize;
                while from < t {
                    from = s.order[from] as usize;
                }
                let hold = self.tris[base + t];
                self.tris[base + t] = self.tris[base + from];
                self.tris[base + from] = hold;
            }
            self.ntris += n;
            self.things[k] = Thing { rx: [1.0, 0.0, 0.0, 0.0], ry: [0.0, 1.0, 0.0, 0.0], rz: [0.0, 0.0, 1.0, 0.0], root, id: k as u32 | ISLE, part_of: 0, pad: 0 };
        }
        for k in 0..land.count {
            let n = &self.nodes[self.things[k].root as usize];
            (s.lo[k], s.hi[k], s.order[k]) = (low(n.lo0, n.lo1), high(n.hi0, n.hi1), k as u32);
        }
        self.nthings = land.count;
        for (k, it) in level.props[..level.np].iter().enumerate() {
            // Water is not in the tree: what it shows is worked out where it is drawn.
            if it.mesh == id::POND as u32 {
                continue;
            }
            let n = self.nthings;
            self.things[n] = self.thing(it, k as u32 | STILL);
            (s.lo[n], s.hi[n]) = self.around(it);
            s.order[n] = n as u32;
            self.nthings = n + 1;
        }
        let n = self.nthings;
        self.top = s.tree(&mut self.nodes, &mut self.nnodes, n, 1, 0);
        // A leaf of this tree names a thing rather than a place in the order.
        for k in self.top as usize..self.nnodes {
            let q = &mut self.nodes[k];
            for inside in [&mut q.in0, &mut q.in1] {
                if *inside != NONE && *inside & LEAF != 0 {
                    *inside = LEAF | 1 << 26 | s.order[(*inside & 0x3ffffff) as usize];
                }
            }
        }
    }
    fn thing(&self, it: &Inst, id: u32) -> Thing {
        let (rx, ry, rz) = invert(&it.m);
        Thing { rx, ry, rz, root: self.root[it.mesh as usize], id, part_of: group(it.key), pad: 0 }
    }
    fn around(&self, it: &Inst) -> (V3, V3) {
        let (a, b) = (self.lo[it.mesh as usize], self.hi[it.mesh as usize]);
        let (mid, half) = (it.m.point((a + b) * 0.5), (b - a) * 0.5);
        let r = v3(
            abs(it.m.x.x) * half.x + abs(it.m.y.x) * half.y + abs(it.m.z.x) * half.z,
            abs(it.m.x.y) * half.x + abs(it.m.y.y) * half.y + abs(it.m.z.y) * half.z,
            abs(it.m.x.z) * half.x + abs(it.m.y.z) * half.y + abs(it.m.z.z) * half.z,
        );
        (mid - r, mid + r)
    }
}

/// Whether light passes through a thing as if it were not there.
fn unseen(it: &Inst) -> bool {
    it.key & crate::realm3::UNMIRRORED != 0 || it.mesh == id::POND as u32 || it.mesh == id::SHADE as u32 && it.key & crate::realm3::MIRRORED == 0
}

impl Moving {
    pub fn build(&mut self, s: &mut Sorter, woods: &Woods, insts: &[Inst]) {
        let mut n = 0;
        for (k, it) in insts.iter().enumerate() {
            let size = it.m.x.dot(it.m.x);
            if unseen(it) || !(size > 1e-8) {
                continue;
            }
            self.things[n] = woods.thing(it, k as u32);
            (s.lo[n], s.hi[n]) = woods.around(it);
            s.order[n] = n as u32;
            n += 1;
        }
        self.nthings = n;
        self.nnodes = 1;
        let mut used = 1;
        let root = s.tree(&mut self.nodes, &mut used, n, 1, 0);
        for k in 1..used {
            let q = &mut self.nodes[k];
            for inside in [&mut q.in0, &mut q.in1] {
                if *inside != NONE && *inside & LEAF != 0 {
                    *inside = LEAF | 1 << 26 | s.order[(*inside & 0x3ffffff) as usize];
                }
            }
        }
        self.nnodes = used;
        let _ = root;
    }
}

/// What a ray met: how far away, where on the triangle, which triangle and which thing.
#[derive(Clone, Copy)]
pub struct Hit {
    pub t: f32,
    pub u: f32,
    pub v: f32,
    pub at: u32,
    pub kind: u32,
    pub id: u32,
}
pub const MISS: u32 = NONE;

/// Where a ray enters a box, or far away if it passes by.
#[inline(always)]
fn enter(lo: V3, hi: V3, o: V3, inv: V3, t: f32) -> f32 {
    let (ax, bx) = ((lo.x - o.x) * inv.x, (hi.x - o.x) * inv.x);
    let (ay, by) = ((lo.y - o.y) * inv.y, (hi.y - o.y) * inv.y);
    let (az, bz) = ((lo.z - o.z) * inv.z, (hi.z - o.z) * inv.z);
    let near = max(max(min(ax, bx), min(ay, by)), max(min(az, bz), 0.0));
    let far = min(min(max(ax, bx), max(ay, by)), min(max(az, bz), t));
    if near <= far { near } else { 1e30 }
}
#[inline(always)]
fn over(d: V3) -> V3 {
    let q = |x: f32| 1.0 / if abs(x) < 1e-9 { if x < 0.0 { -1e-9 } else { 1e-9 } } else { x };
    v3(q(d.x), q(d.y), q(d.z))
}

/// Follows a ray through the world to the nearest thing, or with `any` to whatever is in the way.
///
/// Three trees are walked with one stack: what moves, what stands still, and the inside of each thing.
/// `space` tells which: 0 and 1 for the first two, and 2 within a thing. `stops` is asked about leaves, glass
/// and lamps, and gets the triangle, the place, how squarely the ray meets it, and the thing.
#[inline(always)]
pub fn walk(woods: &Woods, moving: &Moving, o: V3, d: V3, far: f32, any: bool, but: u32, stops: impl FnMut(&Tri3, V3, f32, u32) -> bool) -> Hit {
    walk_some(woods, moving, o, d, far, any, but, true, stops)
}
/// The same, and without `still` only through what moves.
#[inline(always)]
pub fn walk_some(woods: &Woods, moving: &Moving, o: V3, d: V3, far: f32, any: bool, but: u32, still: bool, mut stops: impl FnMut(&Tri3, V3, f32, u32) -> bool) -> Hit {
    let mut hit = Hit { t: far, u: 0.0, v: 0.0, at: 0, kind: 0, id: MISS };
    let (mut ro, mut rd, mut inv) = (o, d, over(d));
    let world = inv;
    // The still tree waits below the moving one.
    let mut top = still as u32;
    gpu_push(0, 0x4000_0000 | woods.top);
    let mut at = 1u32;
    let mut space = 0u32;
    let mut floor = 0u32;
    let mut thing = 0u32;
    let mut steps = 0;
    loop {
        steps += 1;
        if steps > 900 {
            break;
        }
        // Down to a leaf.
        let mut leaf = 0u32;
        if at & LEAF != 0 {
            leaf = at;
        } else {
            let n = if space == 0 { &moving.nodes[at as usize] } else { &woods.nodes[at as usize] };
            let (a, b) = (enter(n.lo0, n.hi0, ro, inv, hit.t), enter(n.lo1, n.hi1, ro, inv, hit.t));
            if a < 1e30 || b < 1e30 {
                if a < 1e30 && b < 1e30 {
                    let first = a <= b;
                    gpu_push(top, if first { n.in1 } else { n.in0 });
                    top += 1;
                    at = if first { n.in0 } else { n.in1 };
                } else {
                    at = if a < 1e30 { n.in0 } else { n.in1 };
                }
                continue;
            }
        }
        if leaf != 0 {
            let (first, n) = (leaf & 0x3ffffff, leaf >> 26 & 31);
            if space < 2 {
                // Into the space of a thing.
                let q = if space == 0 { &moving.things[first as usize] } else { &woods.things[first as usize] };
                if but != 0 && q.part_of == but {
                    // Passes through; goes up again below.
                    if top == 0 {
                        break;
                    }
                    top -= 1;
                    at = gpu_pop(top);
                    if at & 0xe000_0000 == 0x4000_0000 {
                        space = 1;
                        at &= 0x3ffffff;
                    }
                    continue;
                }
                let (rx, ry, rz) = (v3(q.rx[0], q.rx[1], q.rx[2]), v3(q.ry[0], q.ry[1], q.ry[2]), v3(q.rz[0], q.rz[1], q.rz[2]));
                ro = v3(rx.dot(o) + q.rx[3], ry.dot(o) + q.ry[3], rz.dot(o) + q.rz[3]);
                rd = v3(rx.dot(d), ry.dot(d), rz.dot(d));
                inv = over(rd);
                thing = q.id;
                // How to come back: the mark says which tree was being walked.
                gpu_push(top, 0x2000_0000 | space);
                top += 1;
                floor = top;
                at = q.root;
                space = 2;
                continue;
            }
            for k in first..first + n {
                let t = &woods.tris[k as usize];
                let q = rd.cross(t.f);
                let det = t.e.dot(q);
                if abs(det) < 1e-12 {
                    continue;
                }
                let k1 = 1.0 / det;
                let s = ro - t.p;
                let u = s.dot(q) * k1;
                let r = s.cross(t.e);
                let v = rd.dot(r) * k1;
                let z = t.f.dot(r) * k1;
                if u < 0.0 || v < 0.0 || u + v > 1.0 || z <= 0.0 || z >= hit.t {
                    continue;
                }
                // Leaves have holes, and glass lets light through.
                if (t.kind == mat::LEAF || t.kind == mat::CRYSTAL || t.kind == mat::LAMP || t.kind == mat::SHADE) && !stops(t, o + d * z, det, thing) {
                    continue;
                }
                hit = Hit { t: z, u, v, at: t.at, kind: t.kind, id: thing };
            }
            if any && hit.id != MISS {
                break;
            }
        }
        // Up again.
        if top == 0 {
            break;
        }
        top -= 1;
        at = gpu_pop(top);
        if space == 2 && top + 1 == floor {
            space = at & 1;
            (ro, rd, inv) = (o, d, world);
            if top == 0 {
                break;
            }
            top -= 1;
            at = gpu_pop(top);
        }
        if at & 0xe000_0000 == 0x4000_0000 {
            space = 1;
            at &= 0x3ffffff;
        }
    }
    hit
}

/// How far a ray gets before it meets something solid that stands still. For the camera, which has to keep the
/// robot in sight, and never for the graphics card.
#[inline(never)]
pub fn reach(woods: &Woods, o: V3, d: V3, far: f32) -> f32 {
    let mut t = far;
    let mut stack = [0u32; 64];
    let mut top = 0usize;
    let (mut ro, mut rd, mut inv) = (o, d, over(d));
    let world = inv;
    let mut at = woods.top;
    // Where the stack stood when the ray went into a thing.
    let mut floor = usize::MAX;
    for _ in 0..2000 {
        if at & LEAF == 0 {
            let n = &woods.nodes[at as usize];
            let (a, b) = (enter(n.lo0, n.hi0, ro, inv, t), enter(n.lo1, n.hi1, ro, inv, t));
            if a < 1e30 && b < 1e30 && top < 63 {
                stack[top] = if a <= b { n.in1 } else { n.in0 };
                top += 1;
                at = if a <= b { n.in0 } else { n.in1 };
                continue;
            } else if a < 1e30 || b < 1e30 {
                at = if a < 1e30 { n.in0 } else { n.in1 };
                continue;
            }
        } else {
            let (first, n) = (at & 0x3ffffff, at >> 26 & 31);
            if floor == usize::MAX {
                let q = &woods.things[first as usize];
                let (rx, ry, rz) = (v3(q.rx[0], q.rx[1], q.rx[2]), v3(q.ry[0], q.ry[1], q.ry[2]), v3(q.rz[0], q.rz[1], q.rz[2]));
                ro = v3(rx.dot(o) + q.rx[3], ry.dot(o) + q.ry[3], rz.dot(o) + q.rz[3]);
                rd = v3(rx.dot(d), ry.dot(d), rz.dot(d));
                inv = over(rd);
                floor = top;
                at = q.root;
                continue;
            }
            for k in first..first + n {
                let q = &woods.tris[k as usize];
                let c = rd.cross(q.f);
                let det = q.e.dot(c);
                if abs(det) < 1e-12 || q.kind == mat::CRYSTAL || q.kind == mat::LAMP || q.kind == mat::SHADE {
                    continue;
                }
                let k1 = 1.0 / det;
                let s = ro - q.p;
                let r = s.cross(q.e);
                let (u, v, z) = (s.dot(c) * k1, rd.dot(r) * k1, q.f.dot(r) * k1);
                if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && z > 0.0 && z < t {
                    t = z;
                }
            }
        }
        // Up again, and out of the thing when nothing in it is left.
        if floor == top {
            floor = usize::MAX;
            (ro, rd, inv) = (o, d, world);
        }
        if top == 0 {
            break;
        }
        top -= 1;
        at = stack[top];
    }
    t
}
