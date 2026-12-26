//! Where everything stands: the islands, what grows on them, and what one can stand on.

use crate::frame::Inst;
use crate::math::*;
use crate::models::id;
use crate::terrain::Terrain;

pub const MEADOW: usize = 0;
pub const VILLAGE: usize = 1;
pub const RUINS: usize = 2;
pub const LIGHT: usize = 3;

pub const MAX_PROPS: usize = 4096;
pub const MAX_SOLIDS: usize = 1200;

/// Something to stand on or bump into: an upright cylinder.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Solid {
    pub p: V3,
    pub r: f32,
    pub h: f32,
    /// 0 plain, 1 springy, 2 a rounded top, 3 a wall that can't be stood on, 4 open from below.
    pub kind: u32,
    /// Below 0 it is gone, and above 0 it shakes.
    pub state: f32,
    pub tag: u32,
}

#[repr(C)]
pub struct Level {
    pub props: [Inst; MAX_PROPS],
    pub np: usize,
    pub solids: [Solid; MAX_SOLIDS],
    pub ns: usize,
    /// Which world this is, how low its sea lies, and the places to walk through between islands.
    pub realm: u32,
    pub sea_y: f32,
    pub nodes: [[f32; 4]; MAX_NODES],
    /// The island each node lies on, or 255.
    pub node_isle: [u8; MAX_NODES],
    pub nn: usize,
    pub chain: u32,
    /// Ice: place and radius.
    pub ice: [[f32; 3]; 8],
    pub nice: usize,
    pub seeds: [[f32; 3]; 80],
    pub nseeds: usize,
}
pub const MAX_NODES: usize = 200;

/// The steps around the lighthouse, whose numbers follow `CLIMB`.
pub const CLIMB: u32 = 1000;
pub const CLIMB_STEPS: u32 = 64;
pub const TOWER: V3 = V3 { x: 0.0, y: 18.0, z: 300.0 };
pub const TOWER_TOP: f32 = 56.0;

pub fn climb_step(k: u32) -> V3 {
    let a = 3.4 + k as f32 * 0.335;
    // A landing every sixteen steps.
    let r = 8.6 + if k % 16 == 15 { 0.8 } else { 0.35 * sin(k as f32 * 1.7) } + 4.0 * smooth(50.0, 60.0, k as f32);
    v3(TOWER.x + sin(a) * r, TOWER.y + 1.6 + k as f32 * 0.565, TOWER.z + cos(a) * r)
}

/// Stones, planks and pads between islands: place, radius.
pub const PADS: [[f32; 4]; 40] = [
    // From the village to the wind.
    [-60.5, 3.2, 146.0, 1.7], [-64.0, 3.7, 148.0, 1.7],
    // Up to the first mill.
    [-97.2, 5.4, 157.6, 1.6], [-100.4, 6.8, 159.0, 1.6], [-103.2, 8.2, 161.2, 1.6], [-104.8, 9.6, 164.4, 1.6], [-104.4, 11.0, 168.0, 1.6], [-104.8, 12.4, 171.4, 1.6],
    // Between the first and the second.
    [-138.0, 17.5, 166.0, 2.2], [-140.0, 24.0, 158.0, 1.8],
    // Between the second and the third.
    [-170.0, 30.5, 180.0, 2.0], [-173.0, 34.0, 188.0, 2.0],
    // To the wind's beacon.
    [-150.0, 44.0, 224.0, 2.2],
    // From the village to the ruins.
    [56.6, 2.8, 145.4, 1.6], [60.5, 3.0, 146.0, 1.7], [64.8, 3.0, 147.5, 1.7], [68.8, 2.8, 148.5, 1.7],
    [97.6, 2.2, 152.0, 1.6], [101.4, 1.6, 153.0, 1.6],
    // Across the lake.
    [140.0, 1.1, 146.0, 1.4], [147.0, -1.1, 153.6, 1.6], [150.4, -1.1, 156.6, 1.6], [153.6, -0.6, 159.2, 1.4], [168.4, -1.0, 168.8, 1.5], [171.6, -1.1, 171.2, 1.5], [174.6, -0.7, 173.6, 1.5],
    // From the village to the lighthouse.
    [0.2, 5.4, 199.4, 1.6], [1.6, 6.5, 202.8, 1.6], [0.4, 7.5, 206.2, 1.6], [1.4, 8.3, 209.4, 1.5],
    [6.6, 10.0, 232.0, 1.6], [9.8, 11.4, 234.0, 1.6], [12.6, 12.8, 236.8, 1.6], [13.8, 14.1, 240.2, 1.6], [6.0, 16.4, 254.6, 1.6], [3.8, 17.3, 257.0, 1.4],
    // From the meadow to the village.
    [2.4, 3.4, 53.6, 1.6], [0.6, 3.9, 70.8, 1.6],
    // Around the ledge with the leaf.
    [-27.0, 4.2, 12.4, 1.5], [-26.0, 2.6, 8.6, 1.3],
];

pub const HOUSES: [(usize, f32, f32); 9] = [(id::HOUSE_RED, -20.0, 128.0), (id::HOUSE_BLUE, 21.0, 126.0), (id::HOUSE_GOLD, -26.0, 150.0), (id::HOUSE_RED, 27.0, 148.0), (id::HOUSE_BLUE, -14.0, 168.0), (id::HOUSE_GOLD, 13.0, 171.0), (id::HOUSE_RED, 38.0, 128.0), (id::HOUSE_GOLD, -40.0, 134.0), (id::HOUSE_BLUE, 34.0, 168.0)];

/// Mushrooms that throw whoever lands on them: place, size.
pub const SPRINGS: [[f32; 3]; 9] = [[-22.6, 7.0, 0.62], [-13.5, 131.5, 0.75], [20.5, 156.0, 0.7], [-33.0, 128.0, 0.7], [-160.0, 151.5, 0.6], [30.0, 14.0, 0.8], [-8.0, 176.0, 0.75], [-14.0, -20.0, 0.5], [44.0, 150.0, 0.6]];

pub const BEACON_AT: [[f32; 2]; 4] = [[0.0, 36.0], [0.0, 140.0], [-130.0, 229.0], [160.0, 222.0]];
pub const MILL_AT: [[f32; 2]; 3] = [[-121.0, 176.0], [-164.0, 161.0], [-172.0, 211.0]];
pub const OLD_STATUE: [f32; 2] = [29.4, 9.0];
pub const PEDESTALS: [[f32; 2]; 9] = [[155.0, 206.0], [165.0, 206.0], [155.0, 210.5], [165.0, 210.5], [155.0, 215.0], [165.0, 215.0], [160.0, 217.4], [29.4, 9.0], [-32.0, 19.0]];

impl Level {
    pub fn solid(&mut self, p: V3, r: f32, h: f32, kind: u32, tag: u32) {
        let i = self.ns;
        if i < MAX_SOLIDS {
            self.solids[i] = Solid { p, r, h, kind, state: 0.0, tag };
            self.ns = i + 1;
        }
    }
    pub fn put(&mut self, mesh: usize, m: M34) {
        let i = self.np;
        // The lowest bits of a key tell the parts of one model apart.
        if i < MAX_PROPS {
            let glow = if matches!(mesh, id::STREETLAMP | id::CROOKLAMP | id::PAPER_LANTERN) { 1.0 } else { 0.0 };
            self.props[i] = Inst { m, mesh: mesh as u32, tint: 0, glow, key: 4096 + i as u32 * 16 };
            self.np = i + 1;
        }
    }
    /// Stands something on the ground, with its shadow and its body.
    pub fn stand(&mut self, land: &mut Terrain, mesh: usize, x: f32, z: f32, yaw: f32, size: f32) -> V3 {
        let Some((k, y)) = land.ground(x, z, 1e9) else { return v3(x, 0.0, z) };
        let p = v3(x, y, z);
        self.put(mesh, M34::yaw(yaw, p).scaled(v3(size, size, size)));
        let (shade, r, h, kind) = match mesh {
            id::TREE | id::PINK | id::GOLD => (2.0, 0.42, 4.0, 3),
            id::PINE => (1.7, 0.4, 4.5, 3),
            id::ROCK => (1.2, 0.8, 0.6, 0),
            id::BOULDER => (2.8, 1.9, 2.4, 0),
            id::MUSH_RED | id::MUSH_BLUE => (1.6, 0.3, 1.9, 3),
            id::GEM_CYAN | id::GEM_PINK => (1.3, 0.75, 2.6, 3),
            id::COLUMN => (1.2, 0.8, 4.9, 0),
            id::STUMP_COLUMN => (1.2, 0.8, 1.6, 0),
            id::BLOCK => (1.2, 0.85, 0.95, 0),
            id::BEACON => (3.2, 2.5, 0.3, 0),
            id::WELL => (1.6, 1.25, 0.85, 0),
            id::MILL => (3.0, 2.15, 7.0, 3),
            id::BOX => (0.8, 0.52, 0.86, 0),
            id::STATUE_BASE => (1.1, 0.75, 0.7, 0),
            id::BUSH => (1.0, 0.0, 0.0, 0),
            id::MURAL => (2.2, 0.0, 0.0, 0),
            id::SNOWPINE => (1.8, 0.4, 4.5, 3),
            id::ICE => (1.0, 0.5, 1.8, 3),
            id::CABIN => (3.6, 2.35, 3.4, 3),
            id::SNOWMAN => (0.9, 0.55, 1.6, 3),
            id::CACTUS => (0.9, 0.5, 3.0, 3),
            id::PALM => (1.6, 0.3, 4.4, 3),
            id::PILLAR => (1.4, 0.85, 5.0, 3),
            id::HOURGLASS => (1.2, 0.8, 2.5, 3),
            id::OBELISK => (1.7, 1.0, 6.0, 3),
            id::JAR => (0.6, 0.4, 1.0, 0),
            id::DEADTREE => (1.5, 0.42, 4.6, 3),
            id::PUMPKIN => (0.9, 0.52, 0.85, 0),
            id::MANOR => (4.6, 3.3, 4.6, 3),
            id::CORAL_RED | id::CORAL_GOLD | id::CORAL_VIOLET => (1.4, 0.7, 1.8, 3),
            id::CLAM => (1.2, 0.8, 0.6, 0),
            id::SCRAP => (2.2, 0.0, 0.0, 0),
            id::TENT | id::MAIL => (2.4, 0.0, 0.0, 0),
            _ => (0.7, 0.0, 0.0, 0),
        };
        land.dab(k, 1, x, z, shade * size, 0.95);
        if r > 0.0 {
            self.solid(p, r * size, h * size, kind, 0);
        }
        if mesh == id::BEACON {
            self.solid(p, 1.3, 3.0, 3, 0);
        }
        p
    }
}

fn clear_of(x: f32, z: f32, spots: &[[f32; 3]]) -> bool {
    spots.iter().all(|s| {
        let (dx, dz) = (x - s[0], z - s[1]);
        dx * dx + dz * dz > s[2] * s[2]
    })
}

pub fn islands(land: &mut Terrain) {
    let hill = |x: f32, z: f32, cx: f32, cz: f32, r: f32, h: f32| h * (1.0 - smooth(0.0, 1.0, ((x - cx) * (x - cx) + (z - cz) * (z - cz)).sqrt() / r));
    // The meadow: a hill with the beacon in the north, a ledge in the west.
    let i = land.isle(0.0, 0.0, 0.0, 52.0, 0, 0);
    land.raise(i, |x, z| {
        let mut h = 2.6 * fbm(x * 0.032 + 5.0, z * 0.032, 3) - 1.0 + hill(x, z, 0.0, 36.0, 26.0, 8.0) + hill(x, z, 30.0, -14.0, 20.0, 3.0);
        let ledge = ((x + 32.0) * (x + 32.0) + (z - 18.0) * (z - 18.0)).sqrt();
        h = mix(h, 6.6, smooth(8.6, 6.6, ledge));
        mix(h, 0.4, smooth(9.0, 3.0, ((x) * (x) + (z + 36.0) * (z + 36.0)).sqrt()))
    });
    // The village, on terraces.
    let i = land.isle(0.0, 2.0, 140.0, 58.0, 1, 0);
    land.raise(i, |x, z| {
        let h = 2.0 * fbm(x * 0.03 + 9.0, z * 0.03 + 2.0, 3) - 0.6 + hill(x, z, 0.0, 52.0, 30.0, 3.6) + hill(x, z, 28.0, 30.0, 20.0, 1.6);
        mix(h, 0.6, smooth(16.0, 8.0, (x * x + z * z).sqrt()))
    });
    // The ruins, around a lake.
    let i = land.isle(160.0, -2.0, 165.0, 60.0, 3, 0);
    land.raise(i, |x, z| {
        let d = (x * x + z * z * 1.25).sqrt();
        let h = 1.8 + 2.2 * fbm(x * 0.035 + 1.0, z * 0.035 + 8.0, 3) + hill(x, z, 0.0, 52.0, 24.0, 2.6);
        let bowl = smooth(26.0, 17.0, d) * 4.6;
        let islet = smooth(7.6, 5.0, (x * x + z * z).sqrt()) * 4.4;
        let court = smooth(15.0, 11.0, ((x - 24.0) * (x - 24.0) + (z - 18.0) * (z - 18.0)).sqrt());
        mix(h - bowl + islet, 1.9, court * (1.0 - smooth(22.0, 26.0, d) * 0.0))
    });
    land.isles[i].water = -1.35;
    // The lighthouse.
    let i = land.isle(0.0, 18.0, 300.0, 44.0, 4, 0);
    land.raise(i, |x, z| {
        let d = (x * x + z * z).sqrt();
        mix(2.4 * fbm(x * 0.04 + 3.0, z * 0.04, 3) - 1.0, 0.0, smooth(20.0, 11.0, d))
    });
    // The small ones.
    for (x, y, z, r, theme) in [
        (6.0, 3.6, 62.0, 7.0, 0), (-6.0, 3.4, 78.0, 5.5, 0),
        (-82.0, 4.0, 150.0, 15.0, 2), (-118.0, 14.0, 172.0, 13.0, 2), (-160.0, 26.0, 160.0, 16.0, 2), (-168.0, 40.0, 208.0, 14.0, 2), (-128.0, 52.0, 226.0, 18.0, 2),
        (84.0, 2.0, 150.0, 12.0, 1),
        (0.0, 8.6, 221.0, 10.0, 4), (8.0, 15.0, 245.0, 8.0, 4),
        // Far ones, to look at.
        (-70.0, 24.0, 60.0, 9.0, 0), (70.0, 30.0, 70.0, 11.0, 0), (62.0, 46.0, 236.0, 12.0, 4), (-60.0, 44.0, 268.0, 10.0, 4), (214.0, 34.0, 110.0, 10.0, 3), (-196.0, 62.0, 170.0, 9.0, 2), (-52.0, 14.0, 208.0, 7.0, 1), (100.0, 22.0, 216.0, 8.0, 3), (40.0, 66.0, 330.0, 8.0, 4), (-44.0, 72.0, 318.0, 7.0, 4),
    ] {
        let i = land.isle(x, y, z, r, theme, 1);
        land.raise(i, |dx, dz| 1.0 * fbm(dx * 0.08 + x, dz * 0.08 + z, 2) - 0.5);
    }

    // Paths.
    land.path(MEADOW, [0.0, -40.0], [-9.0, -16.0], -3.0, 1.5);
    land.path(MEADOW, [-9.0, -16.0], [7.0, 2.0], 3.0, 1.5);
    land.path(MEADOW, [7.0, 2.0], [0.0, 32.0], -5.0, 1.5);
    land.path(MEADOW, [0.0, 32.0], [2.0, 49.0], 2.0, 1.4);
    land.path(MEADOW, [7.0, 2.0], [-22.0, 6.0], 3.0, 1.1);
    land.path(MEADOW, [7.0, 2.0], [26.0, 6.0], 2.0, 1.1);
    land.path(VILLAGE, [-2.0, 86.0], [0.0, 128.0], 4.0, 1.9);
    land.path(VILLAGE, [0.0, 152.0], [0.0, 197.0], -4.0, 1.7);
    land.path(VILLAGE, [-11.0, 141.0], [-57.0, 145.0], 3.0, 1.6);
    land.path(VILLAGE, [11.0, 141.0], [58.0, 146.0], -3.0, 1.6);
    for (_, x, z) in HOUSES {
        let d = v3(x, 0.0, z - 140.0);
        let k = 9.0 / d.len();
        land.path(VILLAGE, [d.x * k, 140.0 + d.z * k], [x * 0.92, 140.0 + (z - 140.0) * 0.92], 1.2, 1.0);
    }
    land.dab(VILLAGE, 0, 0.0, 140.0, 15.0, 1.0);
    land.path(RUINS, [106.0, 154.0], [137.0, 143.0], 3.0, 1.5);
    land.path(RUINS, [179.0, 178.0], [184.0, 184.0], 0.0, 1.8);
    land.path(RUINS, [180.0, 190.0], [160.0, 203.0], 2.0, 1.6);
    land.path(RUINS, [160.0, 203.0], [160.0, 219.0], 0.0, 2.2);
    land.path(RUINS, [150.0, 108.0], [137.0, 143.0], 3.0, 1.4);
    land.dab(RUINS, 0, 184.0, 183.0, 14.0, 0.9);
    land.path(LIGHT, [2.0, 258.0], [0.0, 289.0], 3.0, 1.9);
    land.dab(LIGHT, 0, 0.0, 300.0, 15.0, 1.0);
}

pub fn furnish(land: &mut Terrain, l: &mut Level) {
    let keep_out = [
        [0.0, -36.0, 9.0], [-9.0, -16.0, 5.0], [0.0, -26.0, 5.0], [-4.0, -7.0, 6.0], [7.0, 2.0, 6.0], [2.0, 16.0, 6.0], [0.0, 34.0, 11.0], [-32.0, 18.0, 9.5], [-24.0, 8.0, 6.0], [26.0, 6.0, 7.5], [2.0, 47.0, 6.0], [-10.0, 5.0, 5.0], [17.0, 4.0, 5.0], [-16.0, -4.0, 4.0],
        [0.0, 140.0, 17.0], [0.0, 95.0, 6.0], [0.0, 110.0, 7.0], [0.0, 122.0, 7.0], [0.0, 165.0, 5.0], [0.0, 180.0, 6.0], [0.0, 194.0, 7.0], [-30.0, 143.0, 5.0], [-45.0, 145.0, 6.0], [-55.0, 145.0, 5.0], [30.0, 143.0, 5.0], [45.0, 145.0, 6.0], [55.0, 146.0, 5.0],
        [160.0, 165.0, 27.0], [184.0, 183.0, 15.0], [160.0, 210.0, 15.0], [170.0, 197.0, 7.0], [110.0, 153.0, 6.0], [120.0, 149.0, 6.0], [131.0, 145.0, 7.0], [150.0, 110.0, 8.0], [146.0, 120.0, 6.0], [140.0, 131.0, 6.0],
        [0.0, 300.0, 17.0], [0.0, 262.0, 6.0], [1.0, 275.0, 6.0],
    ];
    let mut r = Rng::new(9);
    // Woods, a different mix on each island.
    let sorts: [(usize, u32, &[usize]); 4] = [
        (MEADOW, 170, &[id::TREE, id::TREE, id::TREE, id::PINE, id::BUSH, id::BUSH, id::ROCK, id::PINK, id::FLOWERS, id::FLOWERS, id::BOULDER]),
        (VILLAGE, 200, &[id::GOLD, id::GOLD, id::PINK, id::TREE, id::BUSH, id::BUSH, id::MUSH_RED, id::FLOWERS, id::FLOWERS, id::ROCK, id::MUSH_RED]),
        (RUINS, 230, &[id::GEM_CYAN, id::GEM_PINK, id::PINE, id::MUSH_BLUE, id::MUSH_BLUE, id::STUMP_COLUMN, id::ROCK, id::GEM_SMALL, id::GEM_SMALL, id::BLOCK, id::COLUMN]),
        (LIGHT, 120, &[id::PINK, id::PINK, id::BUSH, id::ROCK, id::FLOWERS, id::STUMP_COLUMN, id::PINE, id::BOULDER]),
    ];
    for (isle, count, kinds) in sorts {
        let it = land.isles[isle];
        let mut taken: [[f32; 3]; 240] = [[0.0; 3]; 240];
        let mut n = 0;
        for _ in 0..count {
            let (a, d) = (r.range(0.0, TAU), r.f().sqrt());
            let edge = crate::terrain::outline(&it, sin(a), cos(a)) - 2.4;
            let (x, z) = (it.x + sin(a) * d * edge, it.z + cos(a) * d * edge);
            let mesh = kinds[(r.next() >> 9) as usize % kinds.len()];
            let small = matches!(mesh, id::BUSH | id::FLOWERS | id::ROCK | id::GEM_SMALL | id::BLOCK);
            let own = if small { 1.4 } else { 3.8 };
            let house = HOUSES.iter().all(|h| (h.1 - x) * (h.1 - x) + (h.2 - z) * (h.2 - z) > 46.0);
            let spring = SPRINGS.iter().all(|h| (h[0] - x) * (h[0] - x) + (h[1] - z) * (h[1] - z) > 20.0);
            if !house || !spring || !clear_of(x, z, &keep_out) || !clear_of(x, z, &taken[..n]) {
                continue;
            }
            let (yaw, size) = (r.range(0.0, TAU), r.range(0.8, 1.3));
            l.stand(land, mesh, x, z, yaw, size);
            taken[n] = [x, z, own];
            n += 1;
        }
    }
    // The small islands get a tree or two.
    for i in 4..land.count {
        let it = land.isles[i];
        let n = if it.r > 10.0 { 5 } else { 2 };
        for k in 0..n {
            let a = it.seed * 3.0 + k as f32 * TAU / n as f32;
            let d = it.r * if k % 2 == 0 { 0.74 } else { 0.66 };
            let mesh = [id::PINE, id::BUSH, id::TREE, id::ROCK, id::FLOWERS][(i + k) % 5];
            let mesh = if it.theme == 4 && mesh == id::TREE { id::PINK } else { mesh };
            l.stand(land, mesh, it.x + sin(a) * d, it.z + cos(a) * d, a, 0.75 + 0.1 * (k % 3) as f32);
        }
    }
    // The village.
    for (mesh, x, z) in HOUSES {
        let yaw = atan2(-x, 140.0 - z);
        let p = l.stand(land, mesh, x, z, yaw, 1.0);
        if let Some((k, _)) = land.ground(x, z, 1e9) {
            land.dab(k, 1, x, z, 5.0, 0.95);
        }
        l.solid(p, 2.6, 3.3, 3, 0);
        l.solid(p + UP * 3.3, 4.2, 2.9, 2, 0);
    }
    for s in SPRINGS {
        let p = l.stand(land, id::MUSH_RED, s[0], s[1], s[0], s[2]);
        l.solid(p + UP * (2.0 * s[2]), 1.62 * s[2], 1.25 * s[2], 1, 0);
    }
    l.stand(land, id::WELL, 10.0, 176.0, 0.4, 1.0);
    for (x, z, a) in [(12.0, 118.0, 0.5), (-12.0, 117.0, -0.4), (-34.0, 138.0, 1.3), (33.0, 138.0, 1.8), (22.0, 164.0, 0.9), (-24.0, 162.0, 2.2), (-3.5, 92.0, 1.4), (5.5, 100.0, 1.7)] {
        l.stand(land, id::FENCE, x, z, a, 1.0);
        l.stand(land, id::FENCE, x + 2.1 * cos(a), z - 2.1 * sin(a), a, 1.0);
    }
    for (x, z) in [(17.0, 133.0), (18.1, 133.5), (-24.5, 144.0), (24.0, 153.0), (9.0, 165.0), (-9.6, 164.0), (32.0, 122.0)] {
        l.stand(land, id::BOX, x, z, x, 1.0);
    }
    l.stand(land, id::SIGN, -3.4, 88.5, 0.2, 1.0);
    l.stand(land, id::SIGN, -52.0, 142.0, 1.2, 1.0);
    l.stand(land, id::SIGN, 53.0, 143.0, -1.0, 1.0);
    l.stand(land, id::MURAL, -31.0, 157.0, 2.2, 1.0);
    let m = land.ground(-31.0, 157.0, 1e9).map_or(2.0, |g| g.1);
    for k in -2..3 {
        let s = k as f32 * 1.1;
        l.solid(v3(-31.0 + cos(2.2) * s, m, 157.0 - sin(2.2) * s), 0.6, 3.7, 3, 0);
    }

    // Logs to hop over in the meadow.
    for (x, z, a) in [(-4.6, -23.5, 0.35), (-7.0, -13.0, 0.9), (0.6, -5.2, 0.7)] {
        let p = l.stand(land, id::LOG, x, z, a, 1.0);
        for k in 0..5 {
            let s = (k as f32 - 2.0) * 1.0;
            l.solid(p + v3(cos(a) * s, 0.0, -sin(a) * s), 0.62, 0.86, 0, 0);
        }
    }
    let pod = land.ground(0.0, -38.0, 1e9).map_or(0.0, |g| g.1);
    l.put(id::POD, M34::yaw(0.6, v3(1.6, pod + 0.7, -38.6)));
    l.solid(v3(1.6, pod, -38.6), 1.2, 1.5, 3, 0);
    for p in PEDESTALS {
        l.stand(land, id::STATUE_BASE, p[0], p[1], 0.0, 1.0);
    }
    // Beacons and windmills: the parts that light up or turn are drawn with the actors.
    for b in BEACON_AT {
        let Some((k, y)) = land.ground(b[0], b[1], 1e9) else { continue };
        land.dab(k, 1, b[0], b[1], 3.4, 0.9);
        let p = v3(b[0], y, b[1]);
        l.solid(p, 2.5, 0.3, 0, 0);
        l.solid(p, 1.3, 3.0, 3, 0);
    }
    for m in MILL_AT {
        l.stand(land, id::MILL, m[0], m[1], 2.5, 1.0);
    }

    // Pads.
    for p in PADS {
        l.put(id::SLAB, M34::yaw(p[0], v3(p[0], p[1], p[2])).scaled(v3(p[3], p[3] * 0.9, p[3])));
        l.solid(v3(p[0], p[1] - 0.8, p[2]), p[3] * 0.98, 0.8, 0, 0);
    }

    // The ruins: columns around the court and an avenue to the hall.
    for k in 0..10 {
        let a = k as f32 / 10.0 * TAU + 0.2;
        if k == 7 || k == 4 {
            continue;
        }
        l.stand(land, if k % 3 == 1 { id::STUMP_COLUMN } else { id::COLUMN }, 184.0 + sin(a) * 13.0, 183.0 + cos(a) * 13.0, a, 1.0);
    }
    for (x, z, a) in [(134.0, 143.5, 1.2), (174.0, 194.0, 2.2), (160.0, 200.5, 0.0)] {
        let p = l.stand(land, id::ARCH, x, z, a, 1.0);
        for s in [-1.0f32, 1.0] {
            l.solid(p + v3(cos(a) * 2.0 * s, 0.0, -sin(a) * 2.0 * s), 0.7, 3.7, 3, 0);
        }
    }
    for k in 0..4 {
        for s in [-1.0f32, 1.0] {
            l.stand(land, id::COLUMN, 160.0 + s * 8.6, 204.0 + k as f32 * 4.6, 0.0, 1.0);
        }
    }
    for (x, z) in [(128.0, 134.0), (124.0, 142.0), (139.0, 126.0), (133.0, 121.0), (144.0, 134.0), (150.0, 128.0)] {
        l.stand(land, id::STUMP_COLUMN, x, z, x, 1.1);
    }

    l.put(id::POND, M34::at(v3(160.0, -1.35, 165.0)).scaled(v3(28.0, 1.0, 26.0)));
    // The lighthouse, and the steps around it.
    l.put(id::TOWER, M34::at(TOWER));
    l.put(id::LAMPROOM, M34::at(v3(TOWER.x, TOWER_TOP, TOWER.z)));
    l.solid(TOWER, 7.2, 1.0, 0, 0);
    for k in 0..10 {
        l.solid(TOWER + UP * (k as f32 * 3.8), 6.2 - k as f32 * 0.19, 3.8, 3, 0);
    }
    l.solid(v3(TOWER.x, TOWER_TOP - 1.0, TOWER.z), 11.1, 1.0, 4, 0);
    l.solid(v3(TOWER.x, TOWER_TOP, TOWER.z), 2.1, 4.0, 3, 0);
    if let Some((k, _)) = land.ground(TOWER.x, TOWER.z, 1e9) {
        land.dab(k, 1, TOWER.x, TOWER.z, 11.0, 0.9);
    }
    for k in 0..CLIMB_STEPS {
        let p = climb_step(k);
        let r = if k % 16 == 15 { 2.0 } else { 1.25 };
        l.solid(p - UP * 0.7, r, 0.7, 0, CLIMB + k);
    }
}
