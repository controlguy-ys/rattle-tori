//! Gets a picture's things ready for the graphics card: what to draw, blade by blade and leaf by leaf, and
//! how each corner of it falls onto the screen. Light comes later, in `rt`.

use crate::World;
use crate::bvh::*;
use crate::frame::*;
use crate::gpu::*;
use crate::level::Level;
use crate::math::*;
use crate::mesh::{MAX_MESHES, Meshes, mat};
use crate::models::id;
use crate::raster::Lens;
use crate::shade::Scene;
use crate::terrain::{MAX_ISLES, Terrain, dryness, outline};

pub const MAX_TURF: usize = 420_000;
pub const MAX_PLOTS: usize = 4096;
pub const MAX_CARDS: usize = 24_000;
pub const MAX_FLOWERS: usize = 24_000;
pub const MAX_DRAWS: usize = 4000;
pub const MAX_IDS: usize = 8192;
const PLOT: f32 = 7.0;

/// A tuft of grass, or a flower: its root, its color, and how tall it grows.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct Tuft {
    pub p: V3,
    pub c: u32,
}
/// The tufts of one square of ground, in random order, so that the first of them make a thinner lawn.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Plot {
    pub center: V3,
    pub radius: f32,
    pub first: u32,
    pub n: u32,
    pub first_flower: u32,
    pub flowers: u32,
}
/// A spray of leaves on a tree.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct Card {
    pub p: V3,
    pub size: f32,
    pub n: V3,
    pub c: u32,
}
#[repr(C, align(16))]
pub struct Garden {
    pub turf: [Tuft; MAX_TURF],
    pub flowers: [Tuft; MAX_FLOWERS],
    pub cards: [Card; MAX_CARDS],
    pub plots: [Plot; MAX_PLOTS],
    /// Where each mesh's leaves begin, and how many it has.
    pub card0: [u32; MAX_MESHES],
    pub cardn: [u32; MAX_MESHES],
    pub nturf: usize,
    pub nflowers: usize,
    pub ncards: usize,
    pub nplots: usize,
}

/// The four kinds of things that are drawn.
pub mod draw {
    pub const MESH: u32 = 0;
    pub const GROUND: u32 = 1;
    pub const GRASS: u32 = 2;
    pub const LEAF: u32 = 3;
    pub const FLOWER: u32 = 4;
    /// Meshes that are seen from both sides.
    pub const SHEET: u32 = 5;
}

/// A camera.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Eye {
    pub cam: V3,
    pub r: V3,
    pub u: V3,
    pub f: V3,
    pub k: f32,
    /// How far this picture's points lie off their centers.
    pub jx: f32,
    pub jy: f32,
}

impl Garden {
    /// Sprays of leaves over the crowns of trees.
    pub fn leaves(&mut self, m: &Meshes) {
        self.ncards = 0;
        for k in [id::TREE, id::PINK, id::GOLD, id::PINE, id::BUSH, id::SNOWPINE, id::WHALE, id::GIANT_TREE] {
            let q = m.mesh[k];
            self.card0[k] = self.ncards as u32;
            let pine = k == id::PINE || k == id::SNOWPINE;
            let (every, size) = match k { id::GIANT_TREE => (0.20, 0.72), id::BUSH => (0.030, 0.22), id::PINE | id::SNOWPINE => (0.075, 0.33), _ => (0.052, 0.36) };
            let mut rng = Rng::new(77 + k as u32);
            let first = self.ncards;
            // The parts of a crown, so that no leaves grow inside it.
            let mut balls = [(ZERO, 0.0f32, 0u32); 16];
            for t in m.index[q.i0 as usize..(q.i0 + q.ni) as usize].chunks_exact(3) {
                let v = &m.verts[t[0] as usize];
                if v.c >> 24 & 15 == mat::LEAF {
                    let b = &mut balls[(v.c >> 28) as usize];
                    *b = (b.0 + v.p, 0.0, b.2 + 1);
                }
            }
            for b in &mut balls {
                if b.2 > 0 {
                    b.0 = b.0 * (1.0 / b.2 as i32 as f32);
                }
            }
            for v in &m.verts[q.v0 as usize..(q.v0 + q.nv) as usize] {
                if v.c >> 24 & 15 == mat::LEAF {
                    let b = &mut balls[(v.c >> 28) as usize];
                    b.1 = max(b.1, (v.p - b.0).len());
                }
            }
            let mut owed = 0.0;
            for t in m.index[q.i0 as usize..(q.i0 + q.ni) as usize].chunks_exact(3) {
                let (a, b, c) = (m.verts[t[0] as usize], m.verts[t[1] as usize], m.verts[t[2] as usize]);
                if a.c >> 24 & 15 != mat::LEAF {
                    continue;
                }
                owed += (b.p - a.p).cross(c.p - a.p).len() * 0.5 / every;
                while owed > 1.0 && self.ncards < MAX_CARDS {
                    owed -= 1.0;
                    let (mut u, mut v) = (rng.f(), rng.f());
                    if u + v > 1.0 {
                        (u, v) = (1.0 - u, 1.0 - v);
                    }
                    let p = a.p + (b.p - a.p) * u + (c.p - a.p) * v;
                    let n = (a.n * (1.0 - u - v) + b.n * u + c.n * v).norm();
                    let me = a.c >> 28;
                    if !pine && balls.iter().enumerate().any(|(i, b)| i as u32 != me && b.2 > 0 && (p - b.0).len() < b.1 * 0.72) {
                        continue;
                    }
                    let tone = rng.range(0.90, 1.10);
                    self.cards[self.ncards] = Card { p: p - n * 0.06, size: size * rng.range(0.75, 1.2), n, c: pack(unpack(a.c) * tone) | me << 28 | (rng.next() & 15) << 24 };
                    self.ncards += 1;
                }
            }
            // A random order.
            let n = self.ncards - first;
            for i in (1..n).rev() {
                let j = (rng.next() % (i as u32 + 1)) as usize;
                (self.cards[first + i], self.cards[first + j]) = (self.cards[first + j], self.cards[first + i]);
            }
            self.cardn[k] = n as u32;
        }
    }

    /// Grass wherever the ground is green.
    pub fn grow(&mut self, scene: &Scene, land: &Terrain) {
        (self.nturf, self.nflowers, self.nplots) = (0, 0, 0);
        let cell = 0.31;
        for i in 0..land.count {
            let it = &land.isles[i];
            if matches!(it.theme, 5 | 6 | 9 | 10 | 11 | 13) {
                continue;
            }
            let side = ifloor(it.r * 1.12 / PLOT) + 1;
            for pz in -side..side {
                for px in -side..side {
                    let (ox, oz) = (it.x + px as f32 * PLOT, it.z + pz as f32 * PLOT);
                    let (cx, cz) = (ox + PLOT * 0.5 - it.x, oz + PLOT * 0.5 - it.z);
                    if (cx * cx + cz * cz).sqrt() > it.r * 1.15 + PLOT * 0.7 || self.nplots >= MAX_PLOTS {
                        continue;
                    }
                    let (first, first_flower) = (self.nturf, self.nflowers);
                    let (mut lo, mut hi) = (1e9, -1e9);
                    let (x0, x1) = (ifloor(ox / cell), ifloor((ox + PLOT) / cell));
                    let (z0, z1) = (ifloor(oz / cell), ifloor((oz + PLOT) / cell));
                    // In four passes, each spread over the whole square.
                    for pass in 0..4 {
                        for gz in z0..z1 {
                            for gx in x0..x1 {
                                let h = hash2(gx, gz);
                                if h >> 20 & 3 != pass || self.nturf >= MAX_TURF {
                                    continue;
                                }
                                let x = (gx as f32 + unit(h)) * cell;
                                let z = (gz as f32 + unit(h.wrapping_mul(0x9E3779B1))) * cell;
                                let (dx, dz) = (x - it.x, z - it.z);
                                let Some(s) = Terrain::splat_index(it, dx, dz) else { continue };
                                let thick = noise2(x * 0.11, z * 0.11);
                                if (land.splat[s] & 255) > 80 || unit(h.wrapping_mul(0x85EBCA77)) > thick * 1.2 + 0.42 {
                                    continue;
                                }
                                let edge = outline(it, dx, dz);
                                if dx * dx + dz * dz > edge * edge * 0.97 {
                                    continue;
                                }
                                let y = it.y + land.local(it, dx, dz);
                                if y < it.water + 0.15 || land.normal(it, dx, dz).y < 0.8 {
                                    continue;
                                }
                                let p = v3(x, y, z);
                                (lo, hi) = (min(lo, y), max(hi, y));
                                let base = scene.ground_color(it, p, UP, 0.0, dryness(x, z));
                                let bed = noise2(x * 0.16 + 40.0, z * 0.16 - 17.0);
                                let q = h.wrapping_mul(0xC2B2AE35);
                                if it.theme != 7 && it.theme != 8 && self.nflowers < MAX_FLOWERS && unit(q) < 0.012 + 0.16 * smooth(0.62, 0.80, bed) {
                                    let kinds = [0xfffaf0, 0xffd04a, 0xff9ab4, 0xb8a4ff, 0xff7a5a, 0x7fc4ff];
                                    let c = kinds[((bed * 40.0) as i32 as usize + (q >> 9 & 1) as usize) % 6];
                                    self.flowers[self.nflowers] = Tuft { p, c: hex(c) | (q >> 12 & 255) << 24 };
                                    self.nflowers += 1;
                                }
                                self.turf[self.nturf] = Tuft { p, c: pack(base) & 0xffffff | ((sat(thick) * 255.0) as u32) << 24 };
                                self.nturf += 1;
                            }
                        }
                    }
                    if self.nturf == first {
                        continue;
                    }
                    let center = v3(ox + PLOT * 0.5, (lo + hi) * 0.5, oz + PLOT * 0.5);
                    self.plots[self.nplots] = Plot { center, radius: PLOT * 0.75 + (hi - lo) * 0.5 + 0.6, first: first as u32, n: (self.nturf - first) as u32, first_flower: first_flower as u32, flowers: (self.nflowers - first_flower) as u32 };
                    self.nplots += 1;
                }
            }
        }
    }
}

/// Whether something tall and thin stands between the camera and the robot, or around the camera.
pub fn in_the_way(it: &Inst, f: &Frame) -> bool {
    let wide = match it.mesh as usize {
        id::TREE | id::PINK | id::GOLD | id::PINE | id::SNOWPINE => 1.5,
        id::GIANT_TREE => 2.4,
        id::GLOWCAP | id::STILT_HUT | id::MOLE_HOUSE | id::CHIMNEY | id::BOOKSTACK | id::TOYBLOCK | id::LOOM | id::BASALT | id::SHELL_HUT => {
            // Only when the camera is inside.
            let (x, z) = (it.m.t.x - f.cam.x, it.m.t.z - f.cam.z);
            let r = if it.mesh == id::GLOWCAP as u32 { 0.9 } else { 1.9 };
            return x * x + z * z < it.m.x.dot(it.m.x) * r * r;
        }
        id::DEADTREE | id::CACTUS | id::PALM | id::KELP | id::MUSH_BLUE | id::MUSH_RED | id::TENT | id::PILLAR | id::OBELISK => 0.9,
        id::BOULDER | id::CABIN | id::MANOR => {
            // Only when the camera is inside.
            let (x, z) = (it.m.t.x - f.cam.x, it.m.t.z - f.cam.z);
            return x * x + z * z < it.m.x.dot(it.m.x) * 4.4;
        }
        id::CORAL_RED | id::CORAL_GOLD | id::CORAL_VIOLET | id::SNOWMAN | id::ICE | id::CROOKLAMP | id::STATION => 0.7,
        _ => return false,
    };
    let to = v3(f.focus.x - f.cam.x, 0.0, f.focus.z - f.cam.z);
    let long = to.flat();
    let d = v3(it.m.t.x - f.cam.x, 0.0, it.m.t.z - f.cam.z);
    if d.flat() < wide * 1.15 && f.cam.y < it.m.t.y + 7.0 {
        return true;
    }
    if long > 15.0 || long < 0.5 {
        return false;
    }
    let along = d.dot(to) / long;
    let side = (d - to * (along / long)).flat();
    along > 0.0 && along < long - 0.9 && side < wide * 0.62
}

/// What changes from picture to picture, besides the frame.
#[repr(C, align(16))]
pub struct Live {
    pub moving: Moving,
    /// Where each moving thing was a picture ago, and what it was.
    pub old: [M34; MAX_INST],
    pub was: [(M34, u32); MAX_INST],
    pub nwas: usize,
    pub themes: [[V3; 6]; 14],
    pub eye: Eye,
    pub past: Eye,
    pub w: u32,
    pub h: u32,
    /// The size of the finished picture, which has more points than are looked at each time.
    pub ow: u32,
    pub oh: u32,
    /// 1 spends fewer rays, for slow cards.
    pub thrift: u32,
    pub count: u32,
    /// Pictures since the camera last jumped.
    pub since: u32,
    /// Which effects of the rays to show, and from where on the picture.
    pub mode: u32,
    pub wipe: f32,
    /// Always 2. Loops that count to it stay loops, which keeps the kernels short.
    pub two: u32,
    /// Whether the clouds have been carved.
    pub carved: u32,
    pub tile: u32,
    /// How large each lamp is, and which thing holds it.
    pub size: [f32; MAX_LAMPS],
    pub holder: [u32; MAX_LAMPS],
    /// Kind, first corner or index, how many, first instance and how many of them.
    pub draws: [[u32; 5]; MAX_DRAWS],
    pub ndraws: usize,
    pub ids: [u32; MAX_IDS],
    pub nids: usize,
    pub bin: [u32; MAX_MESHES + 1],
}

/// Pixels off the center, in an order that fills a point evenly.
fn halton(mut i: u32, b: u32) -> f32 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= b as i32 as f32;
        r += f * (i % b) as i32 as f32;
        i /= b;
    }
    r - 0.5
}

impl World {
    pub fn stage(&mut self, w: u32, h: u32, ow: u32, oh: u32, reach: f32) {
        let World { live, frame, woods, sorter, meshes, land, level, garden, .. } = self;
        let first = live.count == 0;
        live.past = live.eye;
        let fresh = live.w != w || live.h != h || live.ow != ow || live.oh != oh;
        (live.w, live.h, live.ow, live.oh) = (w, h, ow, oh);
        live.count = live.count.wrapping_add(1);
        live.two = 2;
        let k = live.count % 32 + 1;
        live.eye = Eye { cam: frame.cam, r: frame.right, u: frame.up, f: frame.fwd, k: frame.focal * h as i32 as f32, jx: halton(k, 2), jy: halton(k, 3) };
        let jump = (live.past.cam - frame.cam).len() > 3.0 || live.past.f.dot(frame.fwd) < 0.75;
        live.since = if first || fresh || jump { 0 } else { live.since + 1 };
        if first {
            live.themes = crate::shade::themes();
        }
        let n = frame.ninsts as usize;
        // Things are listed in nearly the same order each time.
        for i in 0..n {
            let it = &frame.insts[i];
            live.old[i] = it.m;
            for off in 0..24 {
                let j = i as i32 + if off & 1 == 0 { off / 2 } else { -(off + 1) / 2 };
                if j >= 0 && (j as usize) < live.nwas && live.was[j as usize].1 == it.key.wrapping_mul(256) + it.mesh {
                    let m = live.was[j as usize].0;
                    if (m.t - it.m.t).len() < 2.5 {
                        live.old[i] = m;
                    }
                    break;
                }
            }
        }
        for i in 0..n {
            live.was[i] = (frame.insts[i].m, frame.insts[i].key.wrapping_mul(256) + frame.insts[i].mesh);
        }
        live.nwas = n;
        live.moving.build(sorter, woods, &frame.insts[..n]);
        // Which robot carries a lamp: its own light passes through it.
        for i in 0..frame.nlamps as usize {
            let l = frame.lamps[i];
            (live.size[i], live.holder[i]) = (clamp(l.r * 0.022, 0.08, 0.9), 0);
            for it in &frame.insts[..n] {
                if it.mesh == id::BULB as u32 && (it.m.t - l.p).len() < 0.4 {
                    live.holder[i] = group(it.key);
                }
            }
        }
        live.gather(frame, meshes, land, level, garden, reach);
    }
}

/// The robot that a part belongs to, or 0.
pub fn group(key: u32) -> u32 {
    if key >= 60000 { 1 + (key - 60000) / 512 } else { 0 }
}

impl Live {
    fn push(&mut self, kind: u32, first: u32, n: u32, at: u32, count: u32) {
        if self.ndraws < MAX_DRAWS && n > 0 && count > 0 {
            self.draws[self.ndraws] = [kind, first, n, at, count];
            self.ndraws += 1;
        }
    }
    fn gather(&mut self, f: &Frame, meshes: &Meshes, land: &Terrain, level: &Level, garden: &Garden, reach: f32) {
        (self.ndraws, self.nids) = (0, 0);
        let lens = Lens::new(f, self.w as usize, self.h as usize);
        // The ground.
        for i in 0..land.count {
            let it = &land.isles[i];
            if lens.sees(v3(it.x, it.y - it.deep * 0.4, it.z), it.r * 1.25 + it.deep * 0.4).is_none() {
                continue;
            }
            let gap = max((v3(it.x, it.y, it.z) - lens.cam).len() - it.r, 0.0);
            let lod = if gap < 90.0 { 0 } else if gap < 180.0 { 1 } else { 2 };
            for c in &land.chunks[it.c0 as usize..(it.c0 + it.nc) as usize] {
                if c.lod == lod && lens.sees(c.center, c.radius).is_some() {
                    self.push(draw::GROUND, c.i0, c.ni, i as u32, 1);
                }
            }
        }
        // Meshes, sorted so that all of a kind are drawn at once.
        let still = &level.props[..level.np];
        let pick = |it: &Inst, stands: bool| -> usize {
            let mesh = it.mesh as usize;
            if it.key & crate::realm3::MIRRORED != 0 {
                return MAX_MESHES;
            }
            if stands {
                let far = (it.m.t - f.cam).len();
                if far < 16.0 && in_the_way(it, f) {
                    return MAX_MESHES;
                }
                if matches!(mesh, id::TREE | id::PINK | id::GOLD | id::PINE | id::SNOWPINE | id::DEADTREE) && far > 110.0 {
                    return if seen(&lens, meshes, it) { mesh + 1 } else { MAX_MESHES };
                }
            }
            if seen(&lens, meshes, it) { mesh } else { MAX_MESHES }
        };
        self.bin = [0; MAX_MESHES + 1];
        for it in still {
            self.bin[pick(it, true)] += 1;
        }
        for it in &f.insts[..f.ninsts as usize] {
            self.bin[pick(it, false)] += 1;
        }
        let mut at = 0;
        for k in 0..MAX_MESHES {
            let n = self.bin[k];
            self.bin[k] = at;
            at += n;
            if n > 0 {
                let m = &meshes.mesh[k];
                self.push(if m.two != 0 { draw::SHEET } else { draw::MESH }, m.i0, m.ni, at - n, n);
                // Leaves, fewer of them on trees far away.
                if garden.cardn[k] > 0 {
                    self.push(draw::LEAF, garden.card0[k], garden.cardn[k], at - n, n);
                }
            }
        }
        for (i, it) in still.iter().enumerate() {
            let k = pick(it, true);
            if k < MAX_MESHES && (self.bin[k] as usize) < MAX_IDS {
                self.ids[self.bin[k] as usize] = i as u32 | STILL;
                self.bin[k] += 1;
            }
        }
        for (i, it) in f.insts[..f.ninsts as usize].iter().enumerate() {
            let k = pick(it, false);
            if k < MAX_MESHES && (self.bin[k] as usize) < MAX_IDS {
                self.ids[self.bin[k] as usize] = i as u32;
                self.bin[k] += 1;
            }
        }
        self.nids = at as usize;
        for q in &garden.plots[..garden.nplots] {
            let far = (q.center - f.cam).len();
            if far > reach + q.radius || lens.sees(q.center, q.radius).is_none() {
                continue;
            }
            let share = clamp(1.25 - far / reach, 0.12, 1.0);
            self.push(draw::GRASS, if far < 26.0 { 5 } else if far < 48.0 { 4 } else { 3 }, (q.n as i32 as f32 * share) as u32, q.first, 1);
            if far < 60.0 {
                self.push(draw::FLOWER, q.first_flower, q.flowers, 0, 1);
            }
        }
    }
}
fn seen(lens: &Lens, meshes: &Meshes, it: &Inst) -> bool {
    let m = &it.m;
    let scale = max(m.x.dot(m.x), max(m.y.dot(m.y), m.z.dot(m.z))).sqrt();
    lens.sees(m.t, meshes.mesh[it.mesh as usize].radius * scale + 0.4).is_some_and(|size| size > 1.2)
}

// ---------------------------------------------------------------- corners, on the graphics card

/// Sends a corner on: where it falls on the screen, and what its triangles need to know.
#[inline(always)]
fn send(w: &World, p: V3, n: V3, u: f32, v: f32, c: V3, kind: u32, id: u32) {
    let e = &w.live.eye;
    let d = p - e.cam;
    let (x, y, z) = (d.dot(e.r), d.dot(e.u), d.dot(e.f));
    let (wide, tall) = (w.live.w as i32 as f32, w.live.h as i32 as f32);
    gpu_out(0, (x * e.k + e.jx * z) * 2.0 / wide);
    gpu_out(1, (y * e.k - e.jy * z) * 2.0 / tall);
    gpu_out(2, NEAR);
    gpu_out(3, z);
    gpu_out(4, n.x);
    gpu_out(5, n.y);
    gpu_out(6, n.z);
    gpu_out(7, u);
    gpu_out(8, v);
    gpu_out(9, c.x);
    gpu_out(10, c.y);
    gpu_out(11, c.z);
    gpu_out(12, kind as i32 as f32);
    gpu_out(13, id as i32 as f32);
}
pub const NEAR: f32 = 0.1;

pub fn thing(w: &World, id: u32) -> &Inst {
    let k = (id & 0xffff) as usize;
    if id & STILL != 0 { &w.level.props[k] } else { &w.frame.insts[k] }
}
/// How far the wind bends a crown at a height.
#[inline(always)]
fn sway(w: &World, m: &M34, p: V3) -> V3 {
    let phase = m.t.x * 0.21 + m.t.z * 0.17 + w.frame.time * 1.7;
    let k = w.frame.wind * p.y * 0.026;
    v3(k * (gpu_sin(phase + p.y * 0.5) + 0.5 * gpu_sin(phase * 2.7 + p.x * 2.0)), 0.0, k * 0.6 * gpu_sin(phase * 1.3 + p.z))
}
/// Crowns that carry sprays of leaves are drawn a little smaller, as the shade between them.
#[inline(always)]
pub fn carded(mesh: u32) -> bool {
    let m = mesh as usize;
    m == id::TREE || m == id::PINK || m == id::GOLD || m == id::PINE || m == id::BUSH || m == id::SNOWPINE || m == id::WHALE || m == id::GIANT_TREE
}

pub fn mesh_corner(w: &World, at: u32, nth: u32) {
    let id = w.live.ids[nth as usize];
    let it = thing(w, id);
    let v = &w.meshes.verts[at as usize];
    let kind = v.c >> 24 & 15;
    let mut q = v.p;
    let leaf = kind == mat::LEAF;
    if leaf && carded(it.mesh) {
        q = q - v.n * if it.mesh == id::BUSH as u32 { 0.10 } else { 0.24 };
    }
    let m = &it.m;
    let mut p = m.point(q);
    if leaf && id & STILL != 0 {
        p = p + sway(w, m, q);
    }
    let inv = v3(1.0 / m.x.dot(m.x), 1.0 / m.y.dot(m.y), 1.0 / m.z.dot(m.z));
    send(w, p, m.dir(v.n * inv).norm(), v.u, v.v, unpack(v.c), kind | (v.c >> 28) << 4, id);
}
pub fn ground_corner(w: &World, at: u32, isle: u32) {
    let v = &w.land.verts[at as usize];
    send(w, v.p, v.n, v.dry, 0.0, unpack(v.c), v.c >> 24 & 15, isle | ISLE);
}

/// One corner of a tuft: a few bent blades, each a strip that narrows to a point.
pub fn grass_corner(w: &World, at: u32, nth: u32) {
    let t = &w.garden.turf[nth as usize];
    let f = &w.frame;
    let e = &w.live.eye;
    let thick = (t.c >> 24) as i32 as f32 * (1.0 / 255.0);
    let (blade, corner) = (at / 9, at % 9);
    // Two pieces: a quad below and a point above.
    let step = [0, 1, 2, 2, 1, 3, 2, 3, 4][corner as usize];
    let (side, up) = if step == 4 { (0.0, 1.0) } else { (if step & 1 == 0 { -1.0 } else { 1.0 }, if step >= 2 { 0.5 } else { 0.0 }) };
    let seed = (t.p.x * 91.0) as i32 as u32 ^ ((t.p.z * 57.0) as i32 as u32).wrapping_mul(0x85EBCA77);
    let h = seed.wrapping_mul(0x9E3779B1u32.wrapping_mul(blade * 2 + 3));
    let (a, tall) = (unit(h) * TAU, 0.17 + 0.20 * unit(h.wrapping_mul(0x85EBCA77)) + 0.20 * thick);
    let far = (t.p - e.cam).len();
    let gust = noise2(t.p.x * 0.07 - f.time * 0.9, t.p.z * 0.07 - f.time * 0.35);
    let push = f.wind * (0.05 + 0.55 * gust * gust);
    let away = v3(t.p.x - f.focus.x, 0.0, t.p.z - f.focus.z);
    let near = if abs(t.p.y - f.focus.y) < 1.0 { 1.0 - sat(away.flat() * 1.1) } else { 0.0 };
    // Right in front of the lens a blade would hide the whole world.
    let tall = tall * (1.0 - 0.6 * near) * smooth(1.4, 3.8, far);
    let dir = v3(gpu_cos(a), 0.0, gpu_sin(a));
    let across = (e.r + v3(dir.z, 0.0, -dir.x) * 0.8).norm();
    let foot = t.p + v3(gpu_cos(a * 3.0), 0.0, gpu_sin(a * 5.0)) * 0.20;
    let lean = dir * (0.30 + 0.35 * unit(h >> 5)) + v3(push, 0.0, push * 0.45) + away * (near * 0.6);
    let flutter = gpu_sin(f.time * 4.2 + t.p.x * 2.0 + blade as i32 as f32) * 0.05 * f.wind;
    // Farther blades are fewer and wider.
    let wide = (0.016 + 0.012 * unit(h >> 3)) * (1.0 + far * 0.055) * (1.0 - 0.35 * up);
    let bend = up * up;
    let p = foot + UP * (tall * up * (1.0 - 0.15 * bend)) + lean * (tall * bend) + across * (side * wide * if step == 4 { 0.0 } else { 1.0 } + flutter * bend * tall);
    let base = unpack(t.c);
    // Dark at the root and pale at the tip, more so where the wind lays it over.
    let c = base * mix(0.70, 1.12 + 0.22 * gust, up) + v3(0.05, 0.06, 0.0) * (up * (0.5 + unit(h >> 7)));
    let n = (UP + dir * 0.18 + across * (side * 0.25)).norm();
    send(w, p, n, up, 0.0, c, mat::BLADE, 0xfffff);
}
/// One corner of a flower: a stalk, five petals and a heart.
pub fn flower_corner(w: &World, at: u32, nth: u32) {
    let t = &w.garden.flowers[nth as usize];
    let f = &w.frame;
    let e = &w.live.eye;
    let s = t.c >> 24;
    let close = smooth(1.4, 3.8, (t.p - e.cam).len());
    let tall = (0.26 + 0.20 * unit(s * 0x3000001)) * close;
    let gust = noise2(t.p.x * 0.07 - f.time * 0.9, t.p.z * 0.07 - f.time * 0.35);
    let tilt = v3(gust * 0.35 * f.wind, 0.0, gust * 0.16 * f.wind);
    let head = t.p + UP * tall + tilt * tall;
    let up = (UP + tilt + e.u * 0.35 - e.f * 0.45).norm();
    let r = up.cross(e.r).norm();
    let q = r.cross(up);
    if at < 6 {
        let k = [0, 1, 2, 2, 1, 3][at as usize];
        let (side, high) = (if k & 1 == 0 { -0.010 } else { 0.010 }, k >= 2);
        let p = if high { head } else { t.p } + e.r * side;
        return send(w, p, UP, if high { 0.9 } else { 0.1 }, 0.0, v3(0.36, 0.62, 0.34), mat::BLADE, 0xffffe);
    }
    let size = (0.066 + 0.028 * unit(s * 0x5000001)) * close;
    if at < 36 {
        let (petal, k) = ((at - 6) / 6, [0, 1, 2, 2, 1, 3][((at - 6) % 6) as usize]);
        let a = petal as i32 as f32 * 1.2566 + s as i32 as f32;
        let (d, long) = match k { 0 => (0.0, 0.15), 1 => (-0.48, 0.80), 2 => (0.48, 0.80), _ => (0.0, 1.35) };
        let v = q * gpu_cos(a + d) + r * gpu_sin(a + d);
        let c = unpack(t.c) * if k == 0 { 0.80 } else { 1.0 };
        return send(w, head + v * (size * long) + up * (size * 0.25 * long), up, 0.9, 0.0, c, mat::BLADE, 0xffffd);
    }
    let k = at - 36;
    let a = ((k / 3 + k % 3) as i32 as f32) * 1.2566;
    let v = if k % 3 == 0 { ZERO } else { q * gpu_cos(a) + r * gpu_sin(a) };
    send(w, head + v * (size * 0.36) + up * (size * 0.30), up, 0.9, 0.0, v3(1.0, 0.80, 0.30), mat::BLADE, 0xffffc)
}

/// One corner of a spray of leaves, which faces the camera.
pub fn leaf_corner(w: &World, at: u32, nth: u32) {
    let id = w.live.ids[nth as usize];
    let it = thing(w, id);
    let q = &w.garden.cards[(at / 6) as usize];
    let m = &it.m;
    let e = &w.live.eye;
    let k = [0, 1, 2, 2, 1, 3][(at % 6) as usize];
    let (u, v) = (if k & 1 == 0 { -1.0 } else { 1.0 }, if k >= 2 { 1.0 } else { -1.0 });
    let p = m.point(q.p);
    let n = m.dir(q.n).norm();
    let scale = m.x.len();
    let turn = (q.c >> 24 & 15) as i32 as f32 * 0.42 + 0.10 * gpu_sin(w.frame.time * 2.3 + p.x * 1.3 + p.y);
    let (s, c) = (gpu_sin(turn), gpu_cos(turn));
    // Half towards the camera, half along the crown.
    let view = (p - e.cam).norm();
    let flat = (n * 0.9 - view * 0.9).norm();
    let r = UP.cross(flat);
    let r = if r.dot(r) < 0.02 { e.r } else { r.norm() };
    let b = flat.cross(r);
    // Sprays far away are larger, since there are fewer.
    let size = q.size * scale;
    let at = p + (r * (u * c - v * s) + b * (u * s + v * c)) * size + sway(w, m, q.p);
    let tint = (it.tint >> 24) as i32 as f32 * (1.0 / 255.0);
    let base = if tint > 0.0 { mix3(unpack(q.c), unpack(it.tint), tint) } else { unpack(q.c) };
    send(w, at, (n + (r * u + b * v) * 0.14).norm(), u, v, base, mat::LEAF | (q.c >> 28) << 4 | 256 | (q.c >> 24 & 15) << 9, id);
}
/// Whether a point of a spray lies on one of its leaves.
pub fn on_leaf(u: f32, v: f32, seed: u32) -> bool {
    let turn = seed as i32 as f32 * 0.7;
    let mut k = 0;
    while k < 6 {
        let a = k as f32 * 1.0472 + turn + 0.3 * gpu_sin(k as f32 * 2.4 + turn);
        let (c, s) = (gpu_cos(a), gpu_sin(a));
        let (x, y) = (u * c + v * s, v * c - u * s);
        // A leaf is wide in the middle, and comes to a point.
        let t = (x - 0.10) * 1.18;
        if t > 0.0 && t < 1.0 && abs(y) < 0.40 * gpu_sin(gpu_pow(t, 0.75) * PI) * (1.0 - 0.25 * t) {
            return true;
        }
        k += 1;
    }
    u * u + v * v < 0.10
}

// ---------------------------------------------------------------- lights, dust and petals

/// One corner of a sprite: a square that faces the camera, or the length of a beam.
pub fn sprite_corner(w: &World, at: u32, nth: u32) {
    let s = &w.frame.sprites[nth as usize];
    let e = &w.live.eye;
    let k = [0, 1, 2, 2, 1, 3][at as usize];
    let (u, v) = (if k & 1 == 0 { -1.0 } else { 1.0 }, if k >= 2 { 1.0 } else { -1.0 });
    let long = s.kind == spr::BEAM || s.kind == spr::RIBBON;
    let p = if long {
        let (at, size) = if v < 0.0 { (s.p, s.size) } else { (s.q, s.size2) };
        let along = s.q - s.p;
        at + along.cross(s.p - e.cam).norm() * (u * size)
    } else if s.kind >= spr::SHOCK {
        s.p + v3(u * s.size, 0.0, v * s.size)
    } else {
        s.p + e.r * (u * s.size) + e.u * (v * s.size)
    };
    let c = unpack(s.c);
    // What is long or lies flat is not everywhere as far as its middle.
    let z = if long || s.kind >= spr::SHOCK { (p - e.cam).dot(e.f) } else { (s.p - e.cam).dot(e.f) };
    send(w, p, v3(s.spin, s.size, z), u, v, c, s.kind, s.c >> 24);
}
/// How strong a sprite is at a point of it.
pub fn sprite_shape(w: &World, kind: u32, u: f32, v: f32, spin: f32) -> f32 {
    shape_at(w.frame.time, kind, u, v, spin)
}
#[inline(always)]
pub fn shape_at(time: f32, kind: u32, u: f32, v: f32, spin: f32) -> f32 {
    let (sn, cs) = (gpu_sin(spin), gpu_cos(spin));
    let (a, e) = (u * cs + v * sn, v * cs - u * sn);
    let q = (u * u + v * v).sqrt();
    if kind == spr::BEAM {
        let d = abs(u);
        return (1.0 - d) * (1.0 - d * 0.4) * smooth(1.0, 0.7, abs(v));
    }
    if kind == spr::RIBBON {
        let d = abs(u);
        return (1.0 - d) * (1.0 - d * 0.4);
    }
    if kind == spr::FLAME {
        // A tongue of fire that licks upward.
        let y = v * 0.5 + 0.5;
        let x = u + y * (0.24 * gpu_sin(y * 6.0 - time * 8.0 + spin) + 0.11 * gpu_sin(y * 14.0 - time * 15.0 + spin * 2.3));
        let wide = 0.70 * gpu_sin(gpu_pow(y, 0.62) * PI) * (1.0 - 0.42 * y) + 0.02;
        let d = abs(x) / wide;
        return (1.0 - smooth(0.25, 1.0, d)) * smooth(0.0, 0.12, y) * (1.0 - smooth(0.70, 1.0, y));
    }
    if q >= 1.0 && kind != spr::PETAL {
        return 0.0;
    }
    match kind {
        spr::GLOW => {
            let t = 1.0 - q;
            t * t * (0.55 + 0.45 * t)
        }
        spr::SPARK => {
            let (a, e) = (abs(a), abs(e));
            let t = sat(1.0 - (a * e * 60.0 + (a + e) * 1.0));
            t * t + sat(1.0 - q * 5.0)
        }
        spr::PETAL => {
            let w = 0.42 * (1.0 - a * a) * (1.0 - 0.3 * a);
            1.0 - smooth(w * 0.8, w + 0.02, abs(e))
        }
        spr::PUFF => (1.0 - smooth(0.55, 0.98, q + 0.10 * gpu_sin(a * 7.0 + spin) * gpu_sin(e * 6.0))) * 0.9,
        spr::RING => smooth(0.80, 0.88, q) * (1.0 - smooth(0.92, 1.0, q)) + 0.10 * (1.0 - q),
        spr::WISP => (1.0 - q) * (1.0 - q * 0.4) * (0.8 + 0.2 * gpu_sin(a * 3.0 + time * 2.0 + spin)),
        spr::EYES => {
            let (ex, ey) = ((abs(u) - 0.42) * 3.4, (v - 0.08 * (1.0 - abs(u))) * 5.4);
            1.0 - smooth(0.7, 1.0, (ex * ex + ey * ey).sqrt())
        }
        spr::NOTE => {
            let (hx, hy) = ((u + 0.18) * 3.6, (v + 0.5) * 4.6);
            let head = 1.0 - smooth(0.8, 1.0, (hx * hx + hy * hy).sqrt());
            let stem = if abs(u - 0.06) < 0.05 && v > -0.5 && v < 0.62 { 1.0 } else { 0.0 };
            let flag = if u > 0.04 && u < 0.42 && abs(v - 0.62 + (u - 0.04) * 0.9) < 0.11 { 1.0 } else { 0.0 };
            max(head, max(stem, flag))
        }
        spr::HEART => {
            let (hx, hy) = (abs(u) * 1.15, v * 1.15 + 0.15 - abs(u) * 0.75);
            1.0 - smooth(0.68, 0.76, (hx * hx + hy * hy).sqrt())
        }
        spr::STAR => {
            // Five round tips.
            let t = abs(fract(gpu_atan2(a, e) * (5.0 / TAU) + 0.5) - 0.5) * 2.0;
            let rim = mix(0.88, 0.42, t * (1.5 - 0.5 * t));
            (1.0 - smooth(rim - 0.10, rim, q)) * 0.9 + (1.0 - q) * (1.0 - q) * 0.35
        }
        spr::HOOP => smooth(0.90, 0.965, q) * (1.0 - smooth(0.97, 1.0, q)) + 0.10 * smooth(0.45, 0.95, q),
        spr::SMOKE => {
            let n = gpu_sin(a * 4.2 + time * 0.7 + spin) * gpu_sin(e * 3.6 - time * 0.5) + 0.5 * gpu_sin(a * 9.0 - e * 7.0 + spin * 3.0);
            (1.0 - smooth(0.15, 1.0, q + 0.16 * n)) * 0.8
        }
        spr::SHOCK => {
            let ring = smooth(0.62, 0.93, q) * (1.0 - smooth(0.94, 1.0, q));
            let rays = 0.72 + 0.28 * gpu_sin(gpu_atan2(a, e) * 23.0 + spin * 5.0) * gpu_sin(gpu_atan2(a, e) * 9.0);
            ring * rays
        }
        spr::RUNE => {
            // A star in a circle: how the lights of this world greet each other.
            let line = |d: f32, w: f32| 1.0 - smooth(w * 0.4, w, abs(d));
            let turn = gpu_atan2(a, e);
            let mut k = max(line(q - 0.94, 0.035), max(line(q - 0.80, 0.022) * 0.8, line(q - 0.30, 0.022) * 0.7));
            if q > 0.83 && q < 0.91 {
                k = max(k, smooth(0.72, 0.9, gpu_cos(turn * 30.0)) * 0.7);
            }
            let t = abs(fract(turn * (5.0 / TAU) + 0.5) - 0.5) * 2.0;
            k = max(k, line(q - mix(0.74, 0.40, t * (1.4 - 0.4 * t)), 0.040) * 0.9);
            k + 0.10 * (1.0 - q)
        }
        spr::DUST => smooth(0.30, 0.82, q) * (1.0 - smooth(0.82, 1.0, q)) * (0.7 + 0.3 * gpu_sin(a * 7.0 + spin) * gpu_sin(e * 6.0 - spin)),
        _ => 1.0 - smooth(0.90, 1.0, q),
    }
}
/// How much of a sprite shows in front of what is there, fading where it meets a surface.
pub fn sprite_front(w: &World, x: u32, y: u32, kind: u32, size: f32, z: f32) -> f32 {
    // Sprites are drawn as large as the finished picture.
    let far = gpu_far(min(x as i32 as f32 * w.live.w as i32 as f32 / w.live.ow as i32 as f32, w.live.w as i32 as f32 - 1.0) as i32 as u32, min(y as i32 as f32 * w.live.h as i32 as f32 / w.live.oh as i32 as f32, w.live.h as i32 as f32 - 1.0) as i32 as u32);
    if far == 0.0 {
        return 1.0;
    }
    let gap = NEAR / far - z;
    if kind == spr::BEAM || kind == spr::RIBBON {
        return smooth(-0.02, 0.6, gap);
    }
    if kind >= spr::SHOCK {
        // The ground is not as flat as they are.
        return smooth(-1.5, -0.3, gap);
    }
    let front = sat(gap / (size * 0.7 + 0.05) + 0.35);
    if matches!(kind, spr::GLOW | spr::PUFF | spr::WISP | spr::FLAME | spr::SMOKE | spr::HOOP) { front } else if front > 0.3 { 1.0 } else { 0.0 }
}
const _: usize = MAX_ISLES;
