//! The layouts of the worlds: 0 the sky isles, 1 snow, 2 desert, 3 haunted wood, 4 deep water, 5 the city.

use crate::game::{NODE_COUNT, NODES};
use crate::level::*;
use crate::math::*;
use crate::models::id;
use crate::terrain::{Terrain, outline};

/// Tags of floors that move or come and go.
pub const FLIP_A: u32 = 2000;
pub const FLIP_B: u32 = 2001;
/// Doors and walls that the script opens.
pub const DOOR: u32 = 2100;
pub const LIFT: u32 = 3000;
pub const MAST: V3 = V3 { x: 0.0, y: 0.0, z: 268.0 };
pub const MAST_STEPS: u32 = 34;
pub const MAST_TOP: f32 = 40.0;

pub fn of_chapter(chapter: u32) -> u32 {
    match chapter {
        9 | 10 | 35 => 1,
        11 | 12 | 36 => 2,
        13 | 14 | 38 => 3,
        15 | 44 => 4,
        16 | 17 | 18 | 37 => 5,
        21 => 6,
        23 | 24 | 40 => 7,
        25 | 26 | 39 => 9,
        27 | 28 | 43 => 8,
        30 | 31 => 10,
        _ => 0,
    }
}

/// Where step `k` of the mast hangs at a time, relative to the ground at its foot.
pub fn mast_step(k: u32, time: f32) -> V3 {
    let f = k as f32;
    let a = 3.3 + f * 0.40;
    let r = mix(9.0, 7.6, f / MAST_STEPS as f32) + 1.4 * smooth(24.0, 31.0, f);
    let y = 1.3 + f * 1.13;
    // Every fifth one goes up and down, and every seventh to and fro.
    let (up, out) = if k % 5 == 3 && k % 9 != 8 { (1.1 * sin(time * 1.1 + f), 0.0) } else if k % 7 == 5 { (0.0, 1.1 * sin(time * 0.8 + f)) } else { (0.0, 0.0) };
    v3(sin(a) * (r + out), y + up, cos(a) * (r + out))
}

/// The seeds of light and the scraps of memory of each world: x, height above the ground, z.
const SEEDS_OF: [&[[f32; 3]]; 11] = [
    &[],
    &[[0.0, 0.9, 52.0], [2.0, 0.9, 58.0], [-1.0, 0.9, 64.0], [-14.0, 0.9, 36.0], [16.0, 0.9, 44.0], [0.0, 0.9, 72.0], [-18.0, 0.9, 122.0], [18.0, 0.9, 120.0], [-34.0, 0.9, 140.0], [34.0, 0.9, 142.0], [0.0, 0.9, 182.0], [-104.0, 0.9, 132.0], [-118.0, 0.9, 150.0], [-96.0, 0.9, 146.0], [104.0, 0.9, 140.0], [114.0, 0.9, 130.0], [120.0, 0.9, 152.0], [-8.0, 0.9, 240.0], [8.0, 0.9, 244.0], [0.0, 0.9, 262.0]],
    &[[0.0, 0.9, 54.0], [6.0, 0.9, 62.0], [-20.0, 0.9, 48.0], [22.0, 0.9, 40.0], [0.0, 0.9, 74.0], [-10.0, 0.9, 122.0], [12.0, 0.9, 126.0], [-26.0, 0.9, 150.0], [26.0, 0.9, 152.0], [0.0, 0.9, 170.0], [-96.0, 0.9, 118.0], [-118.0, 0.9, 112.0], [-134.0, 0.9, 134.0], [-112.0, 0.9, 150.0], [-14.0, 0.9, 240.0], [14.0, 0.9, 240.0], [0.0, 0.9, 252.0], [-24.0, 0.9, 262.0], [24.0, 0.9, 262.0]],
    &[[0.0, 0.9, 50.0], [-8.0, 0.9, 58.0], [10.0, 0.9, 62.0], [-16.0, 0.9, 30.0], [0.0, 0.9, 104.0], [-14.0, 0.9, 120.0], [14.0, 0.9, 120.0], [-24.0, 0.9, 206.0], [24.0, 0.9, 204.0], [0.0, 0.9, 190.0], [-20.0, 0.9, 236.0], [20.0, 0.9, 236.0], [-92.0, 0.9, 204.0], [-112.0, 0.9, 220.0], [84.0, 0.9, 196.0], [110.0, 0.9, 134.0], [94.0, 0.9, 66.0]],
    &[[0.0, 1.5, 52.0], [-8.0, 3.0, 60.0], [8.0, 3.0, 60.0], [0.0, 4.0, 90.0], [-14.0, 1.5, 126.0], [16.0, 1.5, 130.0], [0.0, 5.0, 150.0], [-22.0, 1.5, 150.0], [-60.0, 4.0, 146.0], [-100.0, 1.5, 132.0], [-124.0, 1.5, 150.0], [-110.0, 1.5, 172.0], [-16.0, 2.0, 230.0], [16.0, 2.0, 232.0], [0.0, 1.5, 214.0]],
    &[[0.0, 0.9, 54.0], [-10.0, 0.9, 66.0], [12.0, 0.9, 70.0], [-24.0, 0.9, 40.0], [26.0, 0.9, 36.0], [0.0, 0.9, 84.0], [-8.0, 0.9, 128.0], [10.0, 0.9, 134.0], [-28.0, 0.9, 160.0], [28.0, 0.9, 156.0], [0.0, 0.9, 186.0], [-92.0, 0.9, 106.0], [-112.0, 0.9, 116.0], [-12.0, 0.9, 246.0], [14.0, 0.9, 250.0]],
    &[],
    &crate::realm3::LAKE_SEEDS,
    &crate::realm3::MOUNT_SEEDS,
    &crate::realm3::HOLLOW_SEEDS,
    &crate::realm3::DREAM_SEEDS,
];
/// The scraps 12 to 23: world and place.
pub const SHARDS2_AT: [(u32, f32, f32, f32); 20] = [
    (1, -32.0, 1.2, 52.0), (1, -132.0, 1.2, 150.0), (1, 22.0, 1.2, 266.0),
    (2, 30.0, 1.2, 62.0), (2, -146.0, 1.2, 120.0), (2, 34.0, 1.2, 280.0),
    (3, -28.0, 1.2, 26.0), (3, -124.0, 1.2, 226.0),
    (4, 34.0, 1.6, 156.0), (4, -34.0, 1.6, 270.0),
    (5, 40.0, 1.2, 62.0), (5, -122.0, 1.2, 100.0),
    (7, 88.0, 1.2, 96.0), (7, -96.0, 1.2, 226.0), (9, 128.0, 1.2, 160.0), (9, -30.0, 1.2, 128.0),
    (8, -124.0, 1.2, 128.0), (8, 34.0, 1.2, 40.0), (10, 20.0, 1.2, 28.0), (10, -18.0, 1.2, 252.0),
];

pub fn lay(realm: u32, land: &mut Terrain, l: &mut Level) {
    (l.np, l.ns, l.nn, l.nice, l.nseeds, l.chain) = (0, 0, 0, 0, 0, 100);
    l.realm = realm;
    l.sea_y = [-46.0, -40.0, -19.0, -24.0, -60.0, -46.0, -46.0, -0.25, -22.0, -40.0, -60.0][realm as usize % 11];
    match realm {
        1 => snow(land, l),
        2 => desert(land, l),
        3 => wood(land, l),
        4 => deep(land, l),
        5 => city(land, l),
        6 => garden(land, l),
        7 => crate::realm3::lake(land, l),
        8 => crate::realm3::mount(land, l),
        9 => crate::realm3::hollow(land, l),
        10 => crate::realm3::dream(land, l),
        _ => {
            islands(land);
            furnish(land, l);
            for i in 0..NODE_COUNT {
                l.nodes[i] = NODES[i];
                l.node_isle[i] = 255;
            }
            l.nn = NODE_COUNT;
        }
    }
    crate::realm3::treats(realm, land, l);
    for s in SEEDS_OF[realm as usize % 11] {
        l.seeds[l.nseeds] = *s;
        l.nseeds += 1;
    }
}

impl Level {
    pub fn node(&mut self, p: V3, isle: u8) {
        if self.nn < MAX_NODES {
            self.nodes[self.nn] = [p.x, p.y, p.z, self.chain as f32];
            self.node_isle[self.nn] = isle;
            self.nn += 1;
        }
    }
    pub fn pad(&mut self, mesh: usize, p: V3, r: f32, tag: u32) {
        if tag == 0 {
            self.put(mesh, M34::yaw(p.x * 1.7, p).scaled(v3(r, r * 0.9, r)));
        }
        self.solid(p - UP * 0.8, r * 0.98, 0.8, 0, tag);
    }
    /// Stones from one island to another, from rim to rim, and the way over them. With `flips` they
    /// belong to two sets by turns.
    pub fn bridge(&mut self, land: &Terrain, a: usize, b: usize, mesh: usize, r: f32, flips: bool) {
        self.chain += 1;
        let rim = |from: usize, to: usize, share: f32| {
            let (p, q) = (land.isles[from], land.isles[to]);
            let d = v3(q.x - p.x, 0.0, q.z - p.z).norm();
            let far = outline(&p, d.x, d.z) * share;
            let at = v3(p.x + d.x * far, 0.0, p.z + d.z * far);
            v3(at.x, land.ground(at.x, at.z, 1e9).map_or(p.y, |g| g.1), at.z)
        };
        let (p, q) = (rim(a, b, 0.985), rim(b, a, 0.985));
        self.node(rim(a, b, 0.84), a as u8);
        self.node(rim(a, b, 0.95), a as u8);
        let gap = v3(q.x - p.x, 0.0, q.z - p.z).flat();
        let rise = abs(q.y - p.y);
        let n = max((gap / 4.1).ceil(), (rise / if flips { 1.35 } else { 1.05 }).ceil()) as i32;
        let side = v3(q.z - p.z, 0.0, p.x - q.x).norm();
        let sway = if flips { 1.7 } else if gap / (n as f32) < 3.0 { 2.6 } else { 0.5 };
        for k in 1..n {
            let t = k as f32 / n as f32;
            let at = mix3(p, q, t) + side * (sway * sin(k as f32 * 1.9) * min(1.0, min(k as f32, (n - k) as f32) * 0.6));
            if flips {
                self.pad(mesh, at, r, if k % 2 == 1 { FLIP_A } else { FLIP_B });
            } else {
                self.pad(mesh, at, r, 0);
            }
            self.node(at, 255);
        }
        self.node(rim(b, a, 0.95), b as u8);
        self.node(rim(b, a, 0.84), b as u8);
    }
    /// A way through the air or the water, whose first and last places lie on islands.
    pub fn way(&mut self, land: &Terrain, pts: &[[f32; 3]]) {
        self.chain += 1;
        for (i, q) in pts.iter().enumerate() {
            let ends = i == 0 || i + 1 == pts.len();
            let g = land.ground(q[0], q[2], 1e9);
            let (y, isle) = match g { Some((k, h)) if ends => (h, k as u8), _ => (q[1], 255) };
            self.node(v3(q[0], y, q[2]), isle);
        }
    }
    /// An upright wall along a line, of cylinders.
    pub fn wall(&mut self, p: V3, yaw: f32, half: f32, h: f32) {
        let n = (half / 0.5) as i32;
        for k in -n..n + 1 {
            let s = k as f32 * 0.5;
            self.solid(p + v3(cos(yaw) * s, 0.0, -sin(yaw) * s), 0.42, h, 3, 0);
        }
    }
    /// A block of flats with a flat roof.
    pub fn tower(&mut self, land: &mut Terrain, mesh: usize, x: f32, z: f32, half: f32, tall: f32) {
        let Some((k, y)) = land.ground(x, z, 1e9) else { return };
        let p = v3(x, y - 0.6, z);
        self.put(mesh, M34::at(p).scaled(v3(half, tall + 0.6, half)));
        land.dab(k, 1, x, z, half * 1.5, 0.9);
        self.solid(p, half, tall + 0.6, 5, 0);
    }
    pub fn rails(&mut self, land: &Terrain, from: f32, to: f32, z: f32) {
        let mut x = from + 4.0;
        while x < to {
            let y = land.ground(x, z, 1e9).map_or(0.0, |g| g.1);
            self.put(id::RAIL, M34::at(v3(x, y, z)));
            x += 8.0;
        }
    }
    /// Scatters things over an island, clear of the places in `keep`.
    pub fn grow(&mut self, land: &mut Terrain, isle: usize, count: u32, kinds: &[usize], keep: &[[f32; 3]], seed: u32) {
        let mut r = Rng::new(seed);
        let it = land.isles[isle];
        let mut taken: [[f32; 3]; 200] = [[0.0; 3]; 200];
        let mut n = 0;
        for _ in 0..count {
            let (a, d) = (r.range(0.0, TAU), r.f().sqrt());
            let edge = outline(&it, sin(a), cos(a)) - 2.4;
            let (x, z) = (it.x + sin(a) * d * edge, it.z + cos(a) * d * edge);
            let mesh = kinds[(r.next() >> 9) as usize % kinds.len()];
            let small = matches!(mesh, id::BUSH | id::FLOWERS | id::ROCK | id::GEM_SMALL | id::BLOCK | id::JAR | id::ICE | id::KELP | id::PUMPKIN | id::GRAVE | id::PIPES | id::FERN | id::SPOREPUFF | id::ORE | id::STARFLOWER | id::STARBUD | id::PAPERSTAR | id::BASALT);
            let own = if small { 2.0 } else { 4.2 };
            let ok = |list: &[[f32; 3]]| list.iter().all(|s| (x - s[0]) * (x - s[0]) + (z - s[1]) * (z - s[1]) > s[2] * s[2]);
            // Ways between islands stay clear.
            let clear = self.nodes[..self.nn].iter().all(|q| (x - q[0]) * (x - q[0]) + (z - q[2]) * (z - q[2]) > 16.0);
            if n >= 200 || !clear || !ok(keep) || !ok(&taken[..n]) {
                continue;
            }
            let (yaw, size) = (r.range(0.0, TAU), r.range(0.8, 1.3));
            self.stand(land, mesh, x, z, yaw, size);
            taken[n] = [x, z, own];
            n += 1;
        }
    }
}

/// Raises an island: rolling ground, flat places (x, z, inner and outer radius, height) and hills (x, z, radius, height).
pub fn shape(land: &mut Terrain, i: usize, roll: f32, flats: &[[f32; 5]], hills: &[[f32; 4]]) {
    let it = land.isles[i];
    land.raise(i, |x, z| {
        let mut h = roll * (fbm((x + it.x) * 0.034 + 3.0, (z + it.z) * 0.034 + 7.0, 3) - 0.45);
        for q in hills {
            let d = ((x - q[0]) * (x - q[0]) + (z - q[1]) * (z - q[1])).sqrt() / q[2];
            h += q[3] * (1.0 - smooth(0.0, 1.0, d));
        }
        for q in flats {
            let d = ((x - q[0]) * (x - q[0]) + (z - q[1]) * (z - q[1])).sqrt();
            h = mix(h, q[4], smooth(q[3], q[2], d));
        }
        h
    });
}
/// Islands that are only there to be seen.
pub fn far_ones(land: &mut Terrain, theme: u32, list: &[[f32; 4]]) {
    for q in list {
        let i = land.isle(q[0], q[1], q[2], q[3], theme, 1);
        shape(land, i, 2.0, &[], &[]);
    }
}

/// The middle of the marble floor in the garden of light.
pub const GARDEN: V3 = V3 { x: 0.0, y: 1.02, z: 40.0 };

/// A small island where every way that light can go is on show.
fn garden(land: &mut Terrain, l: &mut Level) {
    let i = land.isle(0.0, 0.0, 40.0, 38.0, 4, 0);
    shape(land, i, 1.6, &[[0.0, 0.0, 14.0, 19.0, 1.0]], &[[-22.0, 4.0, 11.0, -3.2], [20.0, 18.0, 12.0, 3.0], [16.0, -22.0, 11.0, 2.2]]);
    land.isles[i].water = -0.4;
    far_ones(land, 4, &[[-70.0, 14.0, 100.0, 12.0], [66.0, 22.0, 96.0, 11.0], [78.0, 6.0, -8.0, 12.0], [-64.0, 30.0, -14.0, 10.0], [4.0, 34.0, 150.0, 13.0]]);
    let c = GARDEN;
    // Nothing grows under the marble.
    land.dab(i, 0, c.x, c.z, 17.6, 1.0);
    l.put(id::PLAZA, M34::at(c + UP * 0.03).scaled(v3(12.5, 1.0, 12.5)));
    l.put(id::POND, M34::at(v3(-22.0, -0.4, 44.0)).scaled(v3(12.0, 1.0, 12.0)));
    l.node(c + v3(0.0, 0.0, -6.0), i as u8);
    l.node(c + v3(0.0, 0.0, 6.0), i as u8);
    // Balls around the floor.
    for (k, mesh) in [id::ORB_MIRROR, id::ORB_GLASS, id::ORB_GOLD, id::ORB_GLASS, id::ORB_MIRROR, id::ORB_GOLD].iter().enumerate() {
        let a = k as f32 / 6.0 * TAU + 0.52;
        let p = c + v3(sin(a) * 7.2, 0.0, cos(a) * 7.2);
        l.put(*mesh, M34::yaw(a, p));
        l.solid(p, 0.95, 2.7, 3, 0);
    }
    // Two mirrors that face each other, and a prism.
    for s in [-1.0f32, 1.0] {
        let p = c + v3(s * 11.0, 0.0, 0.0);
        l.put(id::TALL_MIRROR, M34::yaw(-s * PI * 0.5, p));
        for q in [-1.2f32, 0.0, 1.2] {
            l.solid(p + v3(0.0, 0.0, q), 0.5, 4.2, 3, 0);
        }
    }
    l.put(id::PRISM, M34::yaw(0.5, c + v3(0.0, 0.0, 0.0)).scaled(v3(0.9, 0.9, 0.9)));
    l.solid(c, 1.0, 1.8, 3, 0);
    // Columns whose shadows fall across it.
    for k in 0..10 {
        let a = k as f32 / 10.0 * TAU;
        if abs(sin(a)) > 0.9 {
            continue;
        }
        let p = c + v3(sin(a) * 13.6, -0.1, cos(a) * 13.6);
        l.put(if k % 4 == 3 { id::STUMP_COLUMN } else { id::COLUMN }, M34::yaw(a, p));
        l.solid(p, 0.7, if k % 4 == 3 { 1.7 } else { 4.9 }, 3, 0);
    }
    for (x, z, yaw, s, mesh) in [(17.0, 56.0, 0.4, 1.3, id::GEM_CYAN), (22.0, 50.0, 1.8, 1.0, id::GEM_PINK), (12.0, 62.0, 2.6, 0.9, id::ICE), (-10.0, 60.0, 0.2, 1.1, id::GEM_PINK), (-34.0, 40.0, 0.9, 1.2, id::GEM_CYAN), (14.0, 20.0, 0.0, 1.0, id::MUSH_BLUE), (-12.0, 18.0, 0.0, 0.9, id::MUSH_RED), (24.0, 30.0, 1.0, 1.0, id::ARCH), (-22.0, 24.0, 2.0, 1.0, id::PINK), (4.0, 70.0, 0.0, 1.1, id::PINK), (28.0, 40.0, 0.0, 1.0, id::GOLD), (-18.0, 62.0, 1.0, 1.0, id::TREE), (6.0, 10.0, 0.0, 1.0, id::PINK)] {
        let p = l.stand(land, mesh, x, z, yaw, s);
        l.solid(p, 0.7 * s, 3.0, 3, 0);
    }
    let keep = [[0.0, 40.0, 16.0], [-22.0, 44.0, 13.0], [17.0, 56.0, 4.0], [22.0, 50.0, 4.0], [24.0, 30.0, 4.0], [0.0, 54.0, 4.0], [0.0, 26.0, 4.0]];
    l.grow(land, i, 40, &[id::BUSH, id::ROCK, id::GEM_SMALL, id::FLOWERS, id::BUSH], &keep, 21);
    for k in 1..land.count {
        l.grow(land, k, 10, &[id::PINK, id::TREE, id::GEM_CYAN, id::ROCK], &[], 80 + k as u32);
    }
}

fn snow(land: &mut Terrain, l: &mut Level) {
    let s = land.isle(0.0, 0.0, 40.0, 42.0, 5, 0);
    shape(land, s, 3.0, &[[0.0, -18.0, 16.0, 24.0, 0.4], [24.0, -18.0, 12.0, 20.0, 0.4], [-24.0, -18.0, 12.0, 20.0, 0.4]], &[]);
    let k = land.isle(0.0, 2.0, 145.0, 54.0, 5, 0);
    shape(land, k, 3.2, &[[0.0, 0.0, 27.0, 34.0, 0.4]], &[[-30.0, -34.0, 16.0, 3.0], [34.0, 30.0, 16.0, 3.0]]);
    let r = land.isle(-112.0, 12.0, 140.0, 37.0, 5, 0);
    shape(land, r, 4.0, &[], &[[-8.0, 12.0, 18.0, 5.0], [10.0, -14.0, 14.0, 3.0]]);
    let p = land.isle(112.0, 18.0, 145.0, 36.0, 5, 0);
    shape(land, p, 3.0, &[[0.0, 0.0, 5.0, 9.0, 8.0]], &[[0.0, 0.0, 26.0, 8.0]]);
    let a = land.isle(0.0, 10.0, 254.0, 33.0, 5, 0);
    shape(land, a, 2.4, &[[0.0, 0.0, 8.0, 13.0, 1.4]], &[]);
    far_ones(land, 5, &[[-76.0, 26.0, 60.0, 11.0], [74.0, 34.0, 66.0, 12.0], [64.0, 40.0, 236.0, 13.0], [-78.0, 44.0, 238.0, 12.0], [-170.0, 30.0, 70.0, 12.0], [176.0, 46.0, 200.0, 11.0], [-30.0, 58.0, 320.0, 10.0]]);
    l.bridge(land, s, k, id::SLAB, 1.7, false);
    l.bridge(land, k, r, id::SLAB, 1.7, false);
    l.bridge(land, k, a, id::SLAB, 1.7, false);
    l.way(land, &[[46.0, 0.0, 145.0], [62.0, 3.0, 145.0], [62.0, 28.0, 145.0], [86.0, 0.0, 145.0]]);
    l.put(id::ICE_SHEET, M34::at(v3(0.0, 2.46, 145.0)).scaled(v3(26.5, 1.0, 26.5)));
    l.ice[0] = [0.0, 145.0, 26.5];
    l.nice = 1;
    l.rails(land, -40.0, 40.0, 22.0);
    let st = l.stand(land, id::STATION, 16.0, 29.0, 0.0, 1.0);
    for x in [-3.6f32, 0.0, 3.6] {
        l.solid(st + v3(x, 0.0, 0.0), 0.3, 3.6, 3, 0);
    }
    for (x, z, q) in [(24.0, 34.0, 1.2), (27.0, 30.0, 1.0), (21.0, 32.0, 0.8), (26.0, 26.5, 0.9)] {
        l.stand(land, id::MAIL, x, z, x, q);
    }
    for (x, z, yaw) in [(-22.0, 46.0, 1.1), (24.0, 58.0, -2.4), (-13.0, 66.0, 2.6), (-40.0, 120.0, 0.7), (-44.0, 150.0, 1.4), (38.0, 118.0, -0.7), (42.0, 168.0, -2.2), (-30.0, 180.0, 2.6), (20.0, 188.0, 3.4)] {
        l.stand(land, id::CABIN, x, z, yaw, 1.0);
    }
    for (x, z, yaw) in [(-8.0, 40.0, 0.4), (10.0, 62.0, -0.6), (-30.0, 122.0, 0.8), (32.0, 126.0, -0.9), (14.0, 178.0, 3.0), (-16.0, 240.0, 0.6), (-104.0, 124.0, 1.2)] {
        l.stand(land, id::SNOWMAN, x, z, yaw, 1.0);
    }
    let keep = [[0.0, 22.0, 9.0], [18.0, 22.0, 9.0], [-18.0, 22.0, 9.0], [36.0, 22.0, 7.0], [-36.0, 22.0, 7.0], [22.0, 31.0, 9.0], [0.0, 40.0, 7.0], [0.0, 56.0, 8.0], [-22.0, 46.0, 6.0], [24.0, 58.0, 6.0], [-13.0, 66.0, 6.0], [0.0, 145.0, 30.0], [0.0, 112.0, 6.0], [0.0, 184.0, 6.0], [-40.0, 120.0, 6.0], [-44.0, 150.0, 6.0], [38.0, 118.0, 6.0], [42.0, 168.0, 6.0], [-30.0, 180.0, 6.0], [20.0, 188.0, 6.0], [46.0, 145.0, 7.0], [-112.0, 140.0, 5.0], [112.0, 145.0, 9.0], [86.0, 145.0, 8.0], [98.0, 145.0, 6.0], [0.0, 254.0, 11.0], [0.0, 236.0, 6.0]];
    let kinds = [id::SNOWPINE, id::SNOWPINE, id::SNOWPINE, id::SNOWPINE, id::ICE, id::ROCK, id::BOULDER];
    for (i, n) in [(s, 90), (k, 120), (r, 110), (p, 80), (a, 50)] {
        l.grow(land, i, n, &kinds, &keep, 40 + i as u32);
    }
    for i in 5..land.count {
        l.grow(land, i, 12, &kinds, &[], 60 + i as u32);
    }
}

fn desert(land: &mut Terrain, l: &mut Level) {
    let o = land.isle(0.0, 0.0, 40.0, 45.0, 6, 0);
    shape(land, o, 3.0, &[[0.0, -26.0, 14.0, 20.0, 0.4], [22.0, -24.0, 10.0, 18.0, 0.4], [-22.0, -24.0, 10.0, 18.0, 0.4], [-20.0, 8.0, 4.0, 11.0, -2.4]], &[[26.0, 20.0, 16.0, 3.0]]);
    land.isles[o].water = -0.4;
    let t = land.isle(0.0, 4.0, 150.0, 49.0, 6, 0);
    shape(land, t, 2.4, &[[0.0, 0.0, 22.0, 30.0, 0.6]], &[[-34.0, -20.0, 16.0, 3.4]]);
    let w = land.isle(-120.0, 2.0, 130.0, 52.0, 6, 0);
    shape(land, w, 5.0, &[], &[[0.0, 26.0, 20.0, 5.0], [16.0, -26.0, 18.0, 4.0], [-26.0, -6.0, 18.0, 4.0]]);
    let d = land.isle(0.0, 16.0, 264.0, 48.0, 6, 0);
    shape(land, d, 2.0, &[[0.0, 4.0, 26.0, 36.0, 0.8]], &[]);
    for q in [[72.0, 30.0, 236.0, 12.0], [108.0, 38.0, 190.0, 13.0], [98.0, 28.0, 132.0, 13.0], [66.0, 18.0, 86.0, 12.0]] {
        let i = land.isle(q[0], q[1], q[2], q[3], 6, 1);
        shape(land, i, 1.6, &[], &[]);
    }
    far_ones(land, 6, &[[-70.0, 30.0, 226.0, 11.0], [-90.0, 26.0, 40.0, 11.0], [150.0, 44.0, 90.0, 12.0], [-176.0, 40.0, 200.0, 13.0], [60.0, 52.0, 320.0, 12.0]]);
    l.bridge(land, o, t, id::SAND_SLAB, 1.8, false);
    l.bridge(land, t, w, id::SAND_SLAB, 1.8, false);
    l.bridge(land, t, d, id::SAND_SLAB, 1.9, true);
    l.put(id::POND, M34::at(v3(-20.0, -0.4, 48.0)).scaled(v3(10.5, 1.0, 10.5)));
    l.rails(land, -44.0, 44.0, 13.0);
    for (x, z, yaw) in [(16.0, 44.0, 0.4), (26.0, 34.0, -0.6), (10.0, 66.0, 2.8)] {
        let p = l.stand(land, id::TENT, x, z, yaw, 1.0);
        l.solid(p, 1.9, 2.4, 3, 0);
    }
    for (x, z) in [(-30.0, 50.0), (-26.0, 60.0), (-12.0, 58.0), (-10.0, 42.0), (-31.0, 40.0)] {
        l.stand(land, id::PALM, x, z, x * 1.3, 1.0);
    }
    // The court of the hourglass.
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU + 0.26;
        if k % 6 == 5 || k == 8 || k == 9 {
            continue;
        }
        l.stand(land, id::PILLAR, sin(a) * 24.0, 150.0 + cos(a) * 24.0, 0.0, 1.0);
    }
    for (x, z) in [(-12.0, 134.0), (12.0, 134.0), (-9.0, 176.0), (9.0, 176.0)] {
        l.stand(land, id::OBELISK, x, z, 0.0, 1.0);
    }
    // Rocks to hide behind in the storm.
    for q in STORM_ROCKS {
        l.stand(land, id::BOULDER, q[0], q[1], q[0], 1.45);
    }
    l.stand(land, id::BONES, -138.0, 146.0, 0.6, 1.6);
    // The library: rows of shelves around a court, open to the sky.
    for k in 0..10 {
        let x = k as f32 * 6.4 - 28.8;
        if abs(x) < 6.0 {
            continue;
        }
        for (z, yaw) in [(241.0, PI), (294.0, 0.0)] {
            let p = l.stand(land, id::SHELF, x, z, yaw, 1.0);
            l.wall(p, yaw, 1.5, 3.7);
        }
        l.stand(land, id::PILLAR, x + 3.2, 241.0, 0.0, 1.1);
    }
    for s in [-1.0f32, 1.0] {
        for k in 0..5 {
            let p = l.stand(land, id::SHELF, s * 33.0, 249.0 + k as f32 * 9.0, -s * PI * 0.5, 1.0);
            l.wall(p, -s * PI * 0.5, 1.5, 3.7);
        }
    }
    l.stand(land, id::HOURGLASS, 0.0, 296.0, 0.0, 2.6);
    let keep = [[0.0, 13.0, 9.0], [18.0, 13.0, 9.0], [-18.0, 13.0, 9.0], [38.0, 13.0, 8.0], [-38.0, 13.0, 8.0], [-2.0, 28.0, 14.0], [0.0, 48.0, 8.0], [-20.0, 48.0, 15.0], [16.0, 44.0, 6.0], [26.0, 34.0, 6.0], [10.0, 66.0, 6.0], [0.0, 150.0, 31.0], [-140.0, 146.0, 9.0], [-120.0, 164.0, 8.0], [-86.0, 122.0, 8.0], [0.0, 266.0, 42.0]];
    for q in STORM_ROCKS {
        land.dab(w, 1, q[0], q[1], 3.6, 0.9);
    }
    let kinds = [id::CACTUS, id::CACTUS, id::ROCK, id::JAR, id::BOULDER, id::PILLAR];
    for (i, n) in [(o, 60), (t, 70), (d, 40)] {
        l.grow(land, i, n, &kinds, &keep, 80 + i as u32);
    }
    l.grow(land, w, 26, &[id::CACTUS, id::ROCK], &keep, 91);
    for i in 4..land.count {
        l.grow(land, i, 8, &[id::CACTUS, id::ROCK, id::PILLAR], &[[land.isles[i].x, land.isles[i].z, 4.0]], 95 + i as u32);
    }
}
/// The shelters in the storm, in the order in which one needs them.
pub const STORM_ROCKS: [[f32; 2]; 6] = [[-92.0, 134.0], [-106.0, 122.0], [-118.0, 134.0], [-132.0, 120.0], [-142.0, 134.0], [-130.0, 152.0]];

fn wood(land: &mut Terrain, l: &mut Level) {
    let e = land.isle(0.0, 0.0, 40.0, 40.0, 7, 0);
    shape(land, e, 3.4, &[[0.0, -26.0, 14.0, 20.0, 0.3], [22.0, -24.0, 9.0, 16.0, 0.3], [-22.0, -24.0, 9.0, 16.0, 0.3]], &[]);
    let c = land.isle(0.0, 2.0, 128.0, 37.0, 7, 0);
    shape(land, c, 3.0, &[[0.0, 0.0, 14.0, 22.0, 0.4]], &[]);
    let v = land.isle(0.0, 5.0, 222.0, 51.0, 7, 0);
    shape(land, v, 3.0, &[[0.0, -6.0, 14.0, 22.0, 0.4], [0.0, 30.0, 9.0, 16.0, 2.0]], &[[-32.0, 20.0, 16.0, 3.0]]);
    let g = land.isle(-106.0, 10.0, 214.0, 37.0, 7, 0);
    shape(land, g, 3.6, &[], &[[-6.0, 6.0, 22.0, 6.0]]);
    let h1 = land.isle(90.0, 5.0, 196.0, 29.0, 7, 0);
    shape(land, h1, 3.0, &[], &[]);
    let h2 = land.isle(114.0, 4.0, 128.0, 28.0, 7, 0);
    shape(land, h2, 3.0, &[], &[]);
    let h3 = land.isle(88.0, 2.0, 62.0, 28.0, 7, 0);
    shape(land, h3, 3.0, &[], &[]);
    far_ones(land, 7, &[[-60.0, 22.0, 86.0, 11.0], [-96.0, 30.0, 130.0, 12.0], [50.0, 34.0, 292.0, 12.0], [-60.0, 40.0, 296.0, 11.0], [160.0, 30.0, 180.0, 12.0]]);
    l.bridge(land, e, c, id::SLAB, 1.7, false);
    l.bridge(land, c, v, id::SLAB, 1.7, false);
    l.bridge(land, v, g, id::SLAB, 1.7, false);
    l.bridge(land, v, h1, id::SLAB, 1.8, false);
    l.bridge(land, h1, h2, id::SLAB, 1.8, false);
    l.bridge(land, h2, h3, id::SLAB, 1.8, false);
    l.bridge(land, h3, e, id::SLAB, 1.8, false);
    l.rails(land, -38.0, 38.0, 13.0);
    // Three arches around the clearing.
    for q in WOOD_GATES {
        let yaw = atan2(q[0], q[1] - 128.0);
        let p = l.stand(land, id::ARCH, q[0], q[1], yaw, 1.3);
        for s in [-1.0f32, 1.0] {
            l.solid(p + v3(cos(yaw) * 2.6 * s, 0.0, -sin(yaw) * 2.6 * s), 0.8, 4.4, 3, 0);
        }
    }
    for (x, z, yaw) in [(0.0, 254.0, PI), (-32.0, 236.0, 2.0), (34.0, 232.0, -2.1), (-36.0, 206.0, 1.2), (36.0, 204.0, -1.2)] {
        l.stand(land, id::MANOR, x, z, yaw, if x == 0.0 { 1.35 } else { 0.8 });
    }
    for (x, z, yaw) in [(-10.0, 30.0, 0.4), (10.0, 34.0, -0.5), (-6.0, 60.0, 2.0), (7.0, 72.0, -2.0), (-11.0, 204.0, 0.8), (11.0, 204.0, -0.8), (-11.0, 228.0, 2.2), (11.0, 228.0, -2.2), (-92.0, 206.0, 1.0), (-104.0, 196.0, 0.0), (92.0, 188.0, 0.0), (106.0, 128.0, 1.4), (90.0, 74.0, 2.0)] {
        l.stand(land, id::CROOKLAMP, x, z, yaw, 1.0);
    }
    land.dab(v, 0, 0.0, 216.0, 11.0, 1.0);
    // Rows of stones on the hill.
    for k in 0..26 {
        let (row, col) = (k / 6, k % 6);
        let (x, z) = (-124.0 + col as f32 * 6.2 + row as f32 * 1.6, 200.0 + row as f32 * 7.4);
        if land.ground(x, z, 1e9).is_some() {
            let p = l.stand(land, id::GRAVE, x, z, PI + 0.2 * sin(k as f32 * 3.0), 1.0);
            l.solid(p, 0.45, 1.3, 3, 0);
        }
    }
    let keep = [[0.0, 13.0, 8.0], [18.0, 13.0, 8.0], [-18.0, 13.0, 8.0], [34.0, 13.0, 7.0], [-34.0, 13.0, 7.0], [0.0, 30.0, 7.0], [0.0, 46.0, 8.0], [0.0, 128.0, 19.0], [0.0, 216.0, 20.0], [0.0, 238.0, 10.0], [0.0, 254.0, 9.0], [-32.0, 236.0, 6.0], [34.0, 232.0, 6.0], [-36.0, 206.0, 6.0], [36.0, 204.0, 6.0], [-106.0, 212.0, 24.0], [90.0, 196.0, 6.0], [114.0, 128.0, 6.0], [88.0, 62.0, 6.0], [-20.0, 222.0, 5.0], [20.0, 222.0, 5.0]];
    let kinds = [id::DEADTREE, id::DEADTREE, id::DEADTREE, id::PUMPKIN, id::PUMPKIN, id::GOLD, id::MUSH_BLUE, id::ROCK, id::GRAVE, id::BUSH];
    for (i, n) in [(e, 90), (c, 90), (v, 120), (g, 40), (h1, 26), (h2, 26), (h3, 26)] {
        l.grow(land, i, n, &kinds, &keep, 120 + i as u32);
    }
    for i in 7..land.count {
        l.grow(land, i, 10, &kinds, &[], 140 + i as u32);
    }
}
pub const WOOD_GATES: [[f32; 2]; 3] = [[-13.0, 140.0], [0.0, 146.0], [13.0, 140.0]];

fn deep(land: &mut Terrain, l: &mut Level) {
    let r = land.isle(0.0, 0.0, 40.0, 42.0, 8, 0);
    shape(land, r, 4.0, &[[0.0, -10.0, 10.0, 18.0, 0.4]], &[[-24.0, 14.0, 14.0, 5.0], [26.0, 8.0, 14.0, 6.0]]);
    let w = land.isle(0.0, -5.0, 142.0, 50.0, 8, 0);
    shape(land, w, 5.0, &[[8.0, 0.0, 12.0, 20.0, 0.6]], &[[-30.0, 16.0, 18.0, 6.0]]);
    let a = land.isle(-116.0, -16.0, 154.0, 50.0, 8, 0);
    shape(land, a, 2.4, &[], &[[0.0, 34.0, 20.0, 8.0], [0.0, -36.0, 18.0, 7.0]]);
    let h = land.isle(0.0, -10.0, 254.0, 54.0, 8, 0);
    shape(land, h, 2.0, &[[0.0, 0.0, 26.0, 40.0, 0.5]], &[]);
    far_ones(land, 8, &[[66.0, 14.0, 92.0, 14.0], [-64.0, 18.0, 84.0, 12.0], [84.0, 4.0, 200.0, 16.0], [-70.0, 22.0, 226.0, 13.0], [70.0, 30.0, 290.0, 12.0]]);
    l.way(land, &[[0.0, 0.0, 74.0], [0.0, 3.0, 88.0], [0.0, 0.0, 102.0]]);
    l.way(land, &[[-42.0, 0.0, 146.0], [-60.0, 1.0, 148.0], [-74.0, 0.0, 150.0]]);
    l.way(land, &[[0.0, 0.0, 184.0], [0.0, 0.0, 198.0], [0.0, 0.0, 210.0]]);
    l.way(land, &[[-82.0, 0.0, 180.0], [-62.0, -2.0, 206.0], [-42.0, 0.0, 232.0]]);
    let p = l.stand(land, id::WRECK, 10.0, 142.0, 0.5, 1.5);
    for k in -2..3 {
        let s = k as f32 * 3.0;
        l.solid(p + v3(sin(0.5) * s, 0.0, cos(0.5) * s), 1.6, 2.6, 3, 0);
    }
    l.stand(land, id::BONES, 0.0, 292.0, 0.0, 4.0);
    for (x, z) in [(-14.0, 40.0), (15.0, 44.0), (-20.0, 128.0), (24.0, 126.0), (-10.0, 172.0), (18.0, 250.0), (-22.0, 246.0)] {
        l.stand(land, id::CLAM, x, z, x, 1.2);
    }
    // Pillars to hide behind from the eye.
    for q in EYE_ROCKS {
        l.stand(land, id::BOULDER, q[0], q[1], q[1], 1.6);
    }
    let keep = [[0.0, 30.0, 9.0], [0.0, 50.0, 7.0], [0.0, 70.0, 7.0], [0.0, 104.0, 7.0], [10.0, 142.0, 12.0], [-8.0, 150.0, 7.0], [0.0, 180.0, 8.0], [-40.0, 146.0, 7.0], [-76.0, 150.0, 7.0], [-116.0, 154.0, 30.0], [-84.0, 180.0, 8.0], [0.0, 254.0, 32.0], [0.0, 212.0, 8.0], [-42.0, 232.0, 7.0]];
    let kinds = [id::CORAL_RED, id::CORAL_GOLD, id::CORAL_VIOLET, id::KELP, id::KELP, id::KELP, id::ROCK, id::GEM_SMALL, id::BOULDER];
    for (i, n) in [(r, 120), (w, 130), (a, 70), (h, 130)] {
        l.grow(land, i, n, &kinds, &keep, 160 + i as u32);
    }
    for i in 4..land.count {
        l.grow(land, i, 16, &kinds, &[], 170 + i as u32);
    }
}
/// Where the eye can't see, along the way through the trench.
pub const EYE_ROCKS: [[f32; 2]; 6] = [[-88.0, 150.0], [-100.0, 158.0], [-111.0, 149.0], [-122.0, 159.0], [-134.0, 150.0], [-146.0, 158.0]];

fn city(land: &mut Terrain, l: &mut Level) {
    let s = land.isle(0.0, 0.0, 40.0, 57.0, 9, 0);
    shape(land, s, 0.6, &[[0.0, 0.0, 44.0, 54.0, 0.0]], &[]);
    let w = land.isle(0.0, 1.0, 158.0, 55.0, 9, 0);
    shape(land, w, 0.6, &[[0.0, 0.0, 42.0, 52.0, 0.0]], &[]);
    let t = land.isle(0.0, 6.0, 268.0, 43.0, 9, 0);
    shape(land, t, 0.6, &[[0.0, 0.0, 34.0, 42.0, 0.0]], &[]);
    let b = land.isle(-106.0, 0.0, 108.0, 34.0, 9, 0);
    shape(land, b, 0.8, &[[0.0, 0.0, 22.0, 32.0, 0.0]], &[]);
    l.bridge(land, s, w, id::PLATE, 1.7, false);
    l.bridge(land, w, t, id::PLATE, 1.7, false);
    l.bridge(land, w, b, id::PLATE, 1.7, false);
    l.rails(land, -52.0, 52.0, 6.0);
    // Blocks along the streets.
    for (k, q) in [
        [-26.0f32, 28.0, 6.5, 22.0], [27.0, 27.0, 7.0, 28.0], [-42.0, 46.0, 6.0, 30.0], [43.0, 44.0, 6.0, 20.0], [-26.0, 60.0, 7.0, 26.0], [26.0, 62.0, 6.5, 16.0], [-14.0, 82.0, 5.0, 14.0], [16.0, 82.0, 5.0, 22.0], [-34.0, 14.0, 4.5, 14.0], [36.0, 12.0, 4.0, 12.0],
        [-28.0, 130.0, 6.5, 24.0], [28.0, 132.0, 6.5, 18.0], [-40.0, 156.0, 6.0, 28.0], [41.0, 158.0, 6.0, 26.0], [-24.0, 184.0, 6.5, 18.0], [25.0, 186.0, 6.5, 30.0], [-12.0, 118.0, 4.0, 12.0], [13.0, 118.0, 4.0, 16.0], [-42.0, 178.0, 5.0, 14.0],
        [-28.0, 262.0, 5.0, 14.0], [28.0, 264.0, 5.0, 18.0], [-20.0, 290.0, 5.0, 20.0], [20.0, 290.0, 5.0, 12.0],
        [-118.0, 124.0, 5.0, 16.0], [-96.0, 126.0, 5.0, 12.0], [-124.0, 104.0, 4.5, 20.0],
    ].iter().enumerate() {
        l.tower(land, [id::BLOCK_A, id::BLOCK_B, id::BLOCK_C][k % 3], q[0], q[1], q[2], q[3]);
    }
    for (x, z) in [(-9.0, 22.0), (9.0, 22.0), (-14.0, 44.0), (14.0, 44.0), (-9.0, 68.0), (9.0, 68.0), (-14.0, 130.0), (14.0, 134.0), (-15.0, 156.0), (15.0, 156.0), (-12.0, 178.0), (12.0, 178.0), (-13.0, 246.0), (13.0, 246.0), (-90.0, 104.0), (-108.0, 92.0)] {
        let p = l.stand(land, id::STREETLAMP, x, z, 0.0, 1.0);
        l.solid(p, 0.2, 4.0, 3, 0);
    }
    for (x, z, yaw) in [(-18.6, 34.0, 1.57), (19.0, 60.0, -1.57), (-20.6, 136.0, 1.57), (20.6, 128.0, -1.57)] {
        let p = l.stand(land, id::VENDING, x, z, yaw, 1.15);
        l.solid(p, 0.6, 2.2, 3, 0);
    }
    for (k, (x, y, z, yaw)) in [(-19.4f32, 7.0f32, 28.0f32, 1.57f32), (19.9, 8.6, 27.0, -1.57), (-18.9, 9.4, 60.0, 1.57), (19.4, 6.8, 62.0, -1.57), (-21.4, 8.0, 130.0, 1.57), (21.4, 7.4, 132.0, -1.57), (-17.4, 6.6, 184.0, 1.57), (18.4, 9.0, 186.0, -1.57), (-113.0, 6.6, 124.0, 1.57)].iter().enumerate() {
        let i = l.np;
        l.put(id::NEON, M34::yaw(*yaw, v3(*x, *y, *z)).scaled(v3(1.5, 1.5, 1.5)));
        l.props[i].tint = hex([0xff6fae, 0x6fe0ff, 0xffd45a, 0x8fff9a][k % 4]) | 200 << 24;
        l.props[i].glow = 0.5;
    }
    for (x, z) in [(30.0, 148.0), (35.0, 144.0), (28.0, 170.0), (-30.0, 146.0), (12.0, 280.0), (-98.0, 88.0)] {
        let p = l.stand(land, id::SCRAP, x, z, x, 1.0);
        l.solid(p, 1.6, 1.2, 3, 0);
    }
    for (x, z) in [(-20.0, 46.0), (33.0, 53.0), (-34.0, 138.0), (34.0, 168.0), (-20.0, 172.0), (-24.0, 270.0)] {
        l.stand(land, id::PIPES, x, z, x, 1.0);
    }
    let p = l.stand(land, id::BUSSTOP, -106.0, 98.0, PI, 1.0);
    for s in [-1.0f32, 1.0] {
        l.solid(p + v3(1.7 * s, 0.0, 0.5), 0.2, 2.6, 3, 0);
    }
    l.stand(land, id::DISH, -33.0, 60.0, 0.4, 1.0);
    // The mast and its steps.
    let y = land.ground(0.0, 268.0, 1e9).map_or(6.0, |g| g.1);
    l.put(id::MAST, M34::at(v3(0.0, y, 268.0)));
    for k in 0..4 {
        let a = k as f32 * 1.5708 + 0.785;
        l.solid(v3(sin(a) * 5.4, y, 268.0 + cos(a) * 5.4), 0.5, 3.0, 3, 0);
    }
    for k in 0..MAST_STEPS {
        let q = mast_step(k, 0.0);
        l.solid(v3(q.x, y + q.y - 0.7, 268.0 + q.z), if k % 9 == 8 { 2.0 } else { 1.65 }, 0.7, 0, LIFT + k);
    }
    l.put(id::PLATE, M34::at(v3(0.0, y + MAST_TOP, 268.0)).scaled(v3(5.2, 1.6, 5.2)));
    l.solid(v3(0.0, y + MAST_TOP - 0.5, 268.0), 5.2, 0.5, 5, 0);
}
