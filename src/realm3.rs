//! The worlds of the third part: a lake that one walks on, a mountain that snores, a valley that glows, and
//! the arms of the Night.

use crate::level::Level;
use crate::math::*;
use crate::models::id;
use crate::realm::{far_ones, shape};
use crate::terrain::Terrain;

/// Steps that are there only while one's light is low, and steps that only the water shows.
pub const DIM_STEP: u32 = 3100;
pub const GLASS_STEP: u32 = 3101;
/// Things with this bit in their key can only be seen in mirrors.
pub const MIRRORED: u32 = 0x4000_0000;
/// And with this one, everywhere but in mirrors.
pub const UNMIRRORED: u32 = 0x2000_0000;

pub const LOOM: V3 = V3 { x: -72.0, y: 0.0, z: 176.0 };
pub const PEN: V3 = V3 { x: 0.0, y: 0.0, z: 168.0 };
pub const FORGE: V3 = V3 { x: 0.0, y: 0.0, z: 258.0 };
pub const CRADLE: V3 = V3 { x: 0.0, y: 0.0, z: 250.0 };
/// Where each of the six stands in the dream.
pub const SIX_AT: [[f32; 2]; 6] = [[-66.0, 78.0], [-88.0, 136.0], [-60.0, 192.0], [60.0, 192.0], [88.0, 136.0], [66.0, 78.0]];

pub const LAKE_SEEDS: [[f32; 3]; 18] = [
    [0.0, 0.9, 52.0], [6.0, 0.9, 64.0], [-8.0, 0.9, 74.0], [18.0, 0.9, 96.0], [-20.0, 0.9, 100.0], [0.0, 0.9, 126.0], [34.0, 0.9, 118.0], [-38.0, 0.9, 112.0], [52.0, 0.9, 140.0],
    [70.0, 0.9, 128.0], [96.0, 0.9, 108.0], [30.0, 0.9, 170.0], [6.0, 0.9, 190.0], [-30.0, 0.9, 206.0], [-104.0, 0.9, 210.0], [40.0, 0.9, 214.0], [0.0, 0.9, 236.0], [-54.0, 0.9, 140.0],
];
pub const MOUNT_SEEDS: [[f32; 3]; 16] = [
    [0.0, 0.9, 54.0], [-10.0, 0.9, 60.0], [12.0, 0.9, 62.0], [-22.0, 0.9, 30.0], [24.0, 0.9, 26.0], [0.0, 0.9, 74.0], [-14.0, 0.9, 122.0], [16.0, 0.9, 126.0], [-26.0, 0.9, 150.0], [28.0, 0.9, 154.0],
    [0.0, 0.9, 178.0], [-100.0, 0.9, 120.0], [-120.0, 0.9, 152.0], [-12.0, 0.9, 238.0], [14.0, 0.9, 240.0], [0.0, 0.9, 276.0],
];
pub const HOLLOW_SEEDS: [[f32; 3]; 18] = [
    [0.0, 0.9, 52.0], [-10.0, 0.9, 62.0], [12.0, 0.9, 58.0], [-24.0, 0.9, 34.0], [26.0, 0.9, 40.0], [0.0, 0.9, 104.0], [-18.0, 0.9, 130.0], [22.0, 0.9, 134.0], [-34.0, 0.9, 158.0], [36.0, 0.9, 166.0],
    [0.0, 0.9, 190.0], [96.0, 0.9, 136.0], [112.0, 0.9, 164.0], [-96.0, 0.9, 146.0], [-124.0, 0.9, 170.0], [-108.0, 0.9, 188.0], [-116.0, 0.9, 258.0], [-100.0, 0.9, 280.0],
];
pub const DREAM_SEEDS: [[f32; 3]; 14] = [
    [0.0, 0.9, 30.0], [8.0, 0.9, 48.0], [-8.0, 0.9, 46.0], [0.0, 0.9, 104.0], [14.0, 0.9, 120.0], [-14.0, 0.9, 124.0], [-66.0, 0.9, 84.0], [66.0, 0.9, 84.0], [-88.0, 0.9, 130.0], [88.0, 0.9, 130.0],
    [-60.0, 0.9, 198.0], [60.0, 0.9, 198.0], [-10.0, 0.9, 240.0], [10.0, 0.9, 242.0],
];

impl Level {
    /// Something that stands on the ground and is in the way.
    fn block(&mut self, land: &mut Terrain, mesh: usize, x: f32, z: f32, yaw: f32, size: f32, r: f32, h: f32) -> V3 {
        let p = self.stand(land, mesh, x, z, yaw, size);
        self.solid(p, r, h, 3, 0);
        p
    }
    /// A step that comes and goes, or that the eye finds only in the water.
    fn step(&mut self, p: V3, r: f32, tag: u32) {
        self.solid(p - UP * 0.5, r, 0.5, 0, tag);
        self.node(p, 255);
    }
}

/// Small things for the worlds that were there before: somewhere to sit, and balloons in the sky.
pub fn treats(realm: u32, land: &mut Terrain, l: &mut Level) {
    if realm == 0 {
        for (x, z, yaw, mesh, r, h) in [
            (-12.6, 149.4, 2.3, id::SWING, 0.0, 0.0), (-6.2, 157.5, 0.4, id::PICNIC, 0.0, 0.0), (13.4, 131.2, -0.9, id::BENCH, 0.7, 0.5), (-6.8, 152.4, 0.3, id::WINDCHIME, 0.2, 2.0),
            (10.2, -1.6, -1.2, id::BENCH, 0.7, 0.5), (-9.0, -6.0, 0.6, id::SWING, 0.0, 0.0), (-17.4, 132.6, 0.2, id::FLOWERPOT, 0.3, 0.7), (18.2, 129.6, 1.2, id::FLOWERPOT, 0.3, 0.7), (6.4, 188.0, PI, id::BENCH, 0.7, 0.5),
        ] {
            l.stand(land, mesh, x, z, yaw, 1.0);
            if r > 0.0 {
                let y = land.ground(x, z, 1e9).map_or(0.0, |g| g.1);
                l.solid(v3(x, y, z), r, h, 0, 0);
            }
        }
    }
    let sky: &[[f32; 4]] = match realm {
        0 => &[[-58.0, 44.0, 60.0, 1.4], [74.0, 58.0, 96.0, 1.7], [-90.0, 74.0, 250.0, 2.0], [60.0, 66.0, 240.0, 1.6]],
        1 => &[[-70.0, 40.0, 90.0, 1.6], [78.0, 52.0, 190.0, 2.0]],
        2 => &[[-66.0, 34.0, 80.0, 1.6], [80.0, 46.0, 170.0, 2.0], [-40.0, 58.0, 260.0, 2.4]],
        _ => &[],
    };
    for q in sky {
        l.put(id::HOT_AIR, M34::yaw(q[0], v3(q[0], q[1], q[2])).scaled(v3(q[3], q[3], q[3])));
    }
}

pub fn lake(land: &mut Terrain, l: &mut Level) {
    let i = land.isle(0.0, 0.0, 140.0, 150.0, 10, 0);
    // Islets of sand, a deep pool around the weaver's, and a rock to look out from.
    let far = |x: f32, z: f32, a: f32, b: f32| ((x - a) * (x - a) + (z - b) * (z - b)).sqrt();
    land.raise(i, |x, z| {
        let z = z + 140.0;
        let mesa = |a: f32, b: f32, r: f32, h: f32| h * smooth(r, r * 0.66, far(x, z, a, b));
        let sand = |a: f32, b: f32, r: f32, h: f32| {
            let t = 1.0 - smooth(0.0, r, far(x, z, a, b));
            h * t * t * (3.0 - 2.0 * t)
        };
        let deep = smooth(35.0, 31.0, far(x, z, LOOM.x, LOOM.z)) * smooth(9.0, 13.0, far(x, z, LOOM.x, LOOM.z));
        let dune = sand(0.0, 26.0, 22.0, 1.7) + mesa(LOOM.x, LOOM.z, 13.0, 1.3) + sand(98.0, 104.0, 24.0, 2.4) + sand(-96.0, 88.0, 16.0, 1.2) + sand(56.0, 226.0, 18.0, 1.4) + sand(-20.0, 268.0, 20.0, 1.8);
        dune * smooth(0.0, 0.4, dune + 0.2) - deep * 3.4 - 0.06
    });
    land.isles[i].water = 0.10;
    // One sheet of water, out to the horizon.
    l.put(id::POND, M34::at(v3(0.0, 0.03, 140.0)).scaled(v3(1500.0, 1.0, 1500.0)));
    let isle = i as u8;
    // The ways one takes: everybody can walk everywhere, so a few places are enough.
    for q in [[0.0, 30.0], [0.0, 60.0], [0.0, 92.0], [0.0, 118.0], [30.0, 150.0], [-34.0, 150.0], [0.0, 200.0], [56.0, 200.0], [98.0, 104.0], [0.0, 244.0]] {
        let y = land.ground(q[0], q[1], 1e9).map_or(0.0, |g| g.1);
        l.node(v3(q[0], y, q[1]), isle);
    }
    l.rails(land, -40.0, 40.0, 22.0);
    // The village on stilts, its piers and its lamps.
    for (x, z, yaw, s) in [(-16.0, 92.0, 1.2, 1.0), (17.0, 90.0, -1.1, 1.05), (-24.0, 114.0, 1.7, 0.95), (25.0, 116.0, -1.6, 1.0), (-12.0, 134.0, 2.6, 1.0), (14.0, 136.0, -2.7, 0.9)] {
        l.block(land, id::STILT_HUT, x, z, yaw, s, 2.3 * s, 5.0);
    }
    for k in 0..7 {
        l.put(id::PIER, M34::yaw(PI * 0.5, v3(0.0, 0.34, 78.0 + k as f32 * 3.0)));
        l.solid(v3(0.0, -0.3, 78.0 + k as f32 * 3.0), 1.5, 0.64, 0, 0);
    }
    for (x, z, yaw) in [(0.0, 76.0, 0.0), (0.0, 158.0, 0.0), (-40.0, 158.0, 0.9), (0.0, 238.0, 0.0)] {
        l.stand(land, id::SHELL_GATE, x, z, yaw, 1.0);
        for s in [-1.0f32, 1.0] {
            let y = land.ground(x, z, 1e9).map_or(0.0, |g| g.1);
            l.solid(v3(x + cos(yaw) * s * 1.7, y, z - sin(yaw) * s * 1.7), 0.35, 4.0, 3, 0);
        }
    }
    for (x, z, yaw, up) in [(-6.0, 86.0, 0.2, 3.6), (6.0, 104.0, -0.3, 3.8), (-5.0, 122.0, 0.4, 3.7), (0.0, 34.0, 0.0, 3.4)] {
        l.put(id::BUNTING, M34::yaw(yaw, v3(x, up, z)).scaled(v3(1.3, 1.0, 1.3)));
    }
    let mut r = Rng::new(707);
    // Lilies and lanterns, in fields with a way between them.
    for k in 0..150 {
        let (a, d) = (r.range(0.0, TAU), r.range(26.0, 138.0));
        let (x, z) = (sin(a) * d, 140.0 + cos(a) * d);
        let g = land.ground(x, z, 1e9).map_or(9.0, |g| g.1);
        let way = [[4.0, 144.0], [6.0, 152.0], [24.0, 168.0], [44.0, 176.0], [54.0, 190.0], [38.0, 204.0], [16.0, 210.0], [-6.0, 206.0], [-20.0, 192.0], [-28.0, 176.0], [-34.0, 160.0], [-44.0, 150.0f32]];
        // The boat's way stays open.
        let near_way = (1..12).any(|i| (0..5).any(|t| far(x, z, mix(way[i - 1][0], way[i][0], t as f32 * 0.25), mix(way[i - 1][1], way[i][1], t as f32 * 0.25)) < 5.0));
        if near_way || g > 0.0 || g < -0.4 || abs(x) < 7.0 || far(x, z, LOOM.x, LOOM.z) < 36.0 || far(x, z, 0.0, 112.0) < 30.0 || far(x, z, 30.0, 150.0) < 7.0 || (x > 24.0 && far(x, z, 70.0, 186.0) < 20.0) {
            continue;
        }
        let (yaw, s) = (r.range(0.0, TAU), r.range(0.8, 1.9));
        let mesh = match k % 6 { 0 | 1 | 2 => id::LILYPAD, 3 => id::LOTUS, 4 => id::CATTAILS, _ => id::PAPER_LANTERN };
        l.put(mesh, M34::yaw(yaw, v3(x, if mesh == id::PAPER_LANTERN { 0.02 } else { 0.05 }, z)).scaled(v3(s, if mesh == id::LILYPAD { 1.0 } else { s }, s)));
        if mesh == id::LILYPAD && k % 5 == 0 {
            l.put(id::LOTUS, M34::yaw(yaw, v3(x + 0.5 * s, 0.06, z + 0.4 * s)).scaled(v3(0.7, 0.7, 0.7)));
        }
        if mesh == id::CATTAILS {
            l.solid(v3(x, 0.0, z), 0.5, 1.4, 3, 0);
        }
    }
    // The weaver's islet, its loom, and the steps that only the water shows.
    l.put(id::LOOM, M34::yaw(1.9, v3(LOOM.x, 1.24, LOOM.z)).scaled(v3(1.25, 1.25, 1.25)));
    l.solid(LOOM + UP * 1.0, 1.3, 3.2, 3, 0);
    l.stand(land, id::BENCH, LOOM.x + 4.0, LOOM.z - 3.0, 2.2, 1.0);
    l.stand(land, id::WINDCHIME, LOOM.x - 4.0, LOOM.z + 3.0, 0.4, 1.0);
    l.chain += 1;
    let (from, to) = (v3(-42.0, 0.1, 160.0), v3(-62.0, 0.7, 171.0));
    l.node(v3(-36.0, 0.0, 157.0), isle);
    for k in 0..7 {
        let t = k as f32 / 6.0;
        // From side to side, a leap apart.
        let side = if k % 2 == 0 { 0.7 } else { -0.7 };
        let p = mix3(from, to, t) + v3(0.48 * side, 0.55, 0.88 * side);
        l.step(p, 1.35, GLASS_STEP);
        l.put(id::GLASS_PAD, M34::yaw(k as f32, p).scaled(v3(1.45, 1.2, 1.45)));
        l.props[l.np - 1].key |= MIRRORED;
    }
    l.node(v3(LOOM.x + 5.5, 1.6, LOOM.z - 1.5), isle);
    // The look-out, with a tree and a bench, and small trees on the other islets.
    for (x, z, mesh, s) in [(98.0, 106.0, id::PINK, 1.5), (-96.0, 88.0, id::PINK, 1.1), (56.0, 228.0, id::GOLD, 1.2), (-20.0, 270.0, id::PINK, 1.2), (-8.0, 14.0, id::PALM, 1.0), (9.0, 13.0, id::PALM, 1.1), (92.0, 112.0, id::BUSH, 1.2), (60.0, 222.0, id::BUSH, 1.0)] {
        l.block(land, mesh, x, z, x * 0.7, s, 0.5 * s, 3.4);
    }
    l.stand(land, id::BENCH, 93.0, 100.0, 2.4, 1.0);
    l.stand(land, id::SWING, 104.0, 100.0, 0.8, 1.0);
    l.stand(land, id::PICNIC, -92.0, 85.0, 0.3, 1.0);
    for (x, z, up, s) in [(-60.0, 60.0, 34.0, 1.3), (80.0, 210.0, 44.0, 1.6), (10.0, 330.0, 60.0, 2.4)] {
        l.put(id::HOT_AIR, M34::yaw(x, v3(x, up, z)).scaled(v3(s, s, s)));
    }
}

pub fn mount(land: &mut Terrain, l: &mut Level) {
    let a = land.isle(0.0, 0.0, 40.0, 43.0, 11, 0);
    shape(land, a, 2.4, &[[0.0, -18.0, 14.0, 22.0, 0.4], [0.0, 6.0, 12.0, 20.0, 0.6]], &[[-28.0, 10.0, 14.0, 4.0], [30.0, 6.0, 13.0, 3.2]]);
    let b = land.isle(0.0, 4.0, 146.0, 50.0, 11, 0);
    shape(land, b, 2.0, &[[0.0, 0.0, 34.0, 46.0, 0.2]], &[[-40.0, -14.0, 12.0, 4.0], [42.0, 10.0, 12.0, 4.0]]);
    let c = land.isle(0.0, 14.0, 256.0, 42.0, 11, 0);
    shape(land, c, 2.0, &[[0.0, 0.0, 17.0, 24.0, 0.6]], &[[0.0, 34.0, 24.0, 13.0], [-32.0, 12.0, 14.0, 7.0], [32.0, 14.0, 14.0, 8.0]]);
    let d = land.isle(-112.0, 8.0, 138.0, 37.0, 11, 0);
    shape(land, d, 3.0, &[[0.0, 0.0, 12.0, 20.0, 0.8]], &[[-20.0, 14.0, 13.0, 6.0], [18.0, -18.0, 11.0, 3.0]]);
    far_ones(land, 11, &[[-70.0, 24.0, 62.0, 11.0], [74.0, 30.0, 74.0, 12.0], [92.0, 14.0, 170.0, 15.0], [-86.0, 36.0, 236.0, 12.0], [88.0, 44.0, 262.0, 13.0], [0.0, 58.0, 356.0, 16.0]]);
    l.bridge(land, a, b, id::SLAB, 1.8, false);
    l.bridge(land, b, c, id::SLAB, 1.9, false);
    l.bridge(land, b, d, id::SLAB, 1.7, false);
    l.rails(land, -40.0, 40.0, 22.0);
    // The town of the moles.
    for (x, z, yaw, s) in [(-10.5, 41.0, 1.3, 1.0), (11.0, 43.0, -1.4, 1.1), (-11.5, 55.0, 1.8, 0.9), (12.0, 56.5, -1.9, 1.0), (-8.0, 69.0, 2.5, 0.9), (9.0, 70.0, -2.5, 0.95)] {
        l.block(land, id::MOLE_HOUSE, x, z, yaw, s, 2.3 * s, 2.6);
    }
    for (x, z, yaw, s, mesh, r, h) in [
        (26.0, 40.0, 0.4, 1.0, id::CHIMNEY, 0.9, 5.0), (-27.0, 44.0, 1.4, 1.1, id::CHIMNEY, 0.9, 5.0), (8.0, 30.0, 0.8, 1.0, id::BELLOWS, 0.8, 1.2), (-8.0, 32.0, 2.0, 1.0, id::CART, 1.0, 1.0),
        (24.0, 70.0, 0.2, 1.0, id::CART, 1.0, 1.0), (0.0, 78.0, 0.0, 1.0, id::MINE_FRAME, 0.1, 0.1), (-112.0, 122.0, 0.4, 1.2, id::MINE_FRAME, 0.1, 0.1), (0.0, 238.0, 0.0, 1.2, id::MINE_FRAME, 0.1, 0.1),
        (0.0, 266.0, PI, 1.35, id::FORGE, 2.0, 4.0), (0.0, 258.0, 0.3, 1.2, id::ANVIL, 0.8, 1.0), (6.0, 263.0, -0.6, 1.0, id::BELLOWS, 0.8, 1.2), (-7.0, 262.0, 0.8, 1.0, id::BENCH, 0.7, 0.6),
        (-6.0, 24.0, 0.0, 1.0, id::BENCH, 0.7, 0.6), (4.0, 46.0, 0.0, 1.1, id::WINDCHIME, 0.2, 2.0),
    ] {
        l.block(land, mesh, x, z, yaw, s, r, h);
    }
    for (x, up, z, s, turn) in [(-13.0, 6.0, 272.0, 2.6, 0.2), (13.5, 7.0, 273.0, 3.2, -0.2), (0.0, 9.5, 276.0, 3.6, 0.0), (-31.0, 6.0, 60.0, 2.0, 1.2), (31.0, 5.0, 58.0, 2.2, -1.2)] {
        let y = land.ground(x, z, 1e9).map_or(14.0, |g| g.1);
        l.put(id::GEAR, M34::yaw(turn, v3(x, y + up * 0.5, z)).scaled(v3(s, s, s)));
    }
    // Pools of fire between the ways over the field.
    let mut r = Rng::new(88);
    for (x, z, s) in LAVA_POOLS {
        let y = land.ground(x, z, 1e9).map_or(4.0, |g| g.1);
        l.put(id::LAVA, M34::yaw(x, v3(x, y + 0.10, z)).scaled(v3(s, 1.0, s)));
        for k in 0..7 {
            let t = k as f32 * 0.9 + r.range(-0.2, 0.2);
            l.stand(land, id::ROCK, x + sin(t) * (s + 0.4), z + cos(t) * (s + 0.4), t, r.range(0.5, 0.9));
        }
    }
    let keep = [[0.0, 22.0, 9.0], [18.0, 22.0, 9.0], [-18.0, 22.0, 9.0], [0.0, 46.0, 12.0], [-14.0, 40.0, 5.0], [14.0, 42.0, 5.0], [-20.0, 58.0, 5.0], [19.0, 60.0, 5.0], [-6.0, 68.0, 5.0], [0.0, 62.0, 15.0], [4.0, 34.0, 12.0], [0.0, 146.0, 38.0], [0.0, 256.0, 20.0], [-112.0, 138.0, 14.0]];
    // Lamps along the ways, so that nobody has to stamp around in the dark.
    for (x, z) in [(-3.0, 36.0), (3.6, 52.0), (-3.4, 60.0), (3.4, 72.0), (-3.4, 106.0), (3.6, 186.0), (-3.6, 220.0), (4.2, 236.0), (-90.0, 132.0), (-104.0, 146.0)] {
        l.stand(land, id::PAPER_LANTERN, x, z, x, 1.0);
    }
    let kinds = [id::BASALT, id::BASALT, id::ROCK, id::ORE, id::DEADTREE];
    for (i, n) in [(a, 90), (b, 70), (c, 90), (d, 100)] {
        l.grow(land, i, n, &kinds, &keep, 300 + i as u32);
    }
    for i in 4..land.count {
        l.grow(land, i, 12, &kinds, &[], 330 + i as u32);
    }
}
/// Pools of fire: x, z and radius.
pub const LAVA_POOLS: [(f32, f32, f32); 9] = [(-14.0, 124.0, 5.0), (13.0, 128.0, 4.4), (-2.0, 140.0, 4.2), (-22.0, 144.0, 5.6), (20.0, 146.0, 5.4), (2.0, 158.0, 4.6), (-15.0, 164.0, 4.8), (17.0, 168.0, 5.0), (0.0, 176.0, 3.4)];

pub fn hollow(land: &mut Terrain, l: &mut Level) {
    let a = land.isle(0.0, 0.0, 40.0, 44.0, 12, 0);
    shape(land, a, 4.0, &[[0.0, -12.0, 12.0, 20.0, 0.6]], &[[-26.0, 8.0, 15.0, 4.0], [28.0, 4.0, 14.0, 3.6]]);
    let b = land.isle(0.0, 3.0, 154.0, 55.0, 12, 0);
    shape(land, b, 2.2, &[[0.0, 0.0, 34.0, 46.0, 0.6]], &[[-44.0, -20.0, 13.0, 3.4], [44.0, 24.0, 13.0, 4.0]]);
    let c = land.isle(-112.0, 8.0, 166.0, 42.0, 12, 0);
    shape(land, c, 3.0, &[[0.0, 0.0, 10.0, 16.0, 1.6]], &[[0.0, 0.0, 26.0, 3.0]]);
    let d = land.isle(108.0, 12.0, 152.0, 36.0, 12, 0);
    shape(land, d, 3.0, &[[0.0, 0.0, 9.0, 16.0, 1.0]], &[[16.0, 14.0, 12.0, 4.0]]);
    let e = land.isle(-112.0, 2.0, 270.0, 33.0, 12, 0);
    shape(land, e, 2.4, &[[0.0, 0.0, 13.0, 20.0, 0.4]], &[[0.0, 26.0, 14.0, 6.0]]);
    far_ones(land, 12, &[[-68.0, 26.0, 70.0, 12.0], [72.0, 34.0, 60.0, 11.0], [44.0, 40.0, 250.0, 13.0], [-40.0, 46.0, 246.0, 11.0], [-180.0, 34.0, 214.0, 12.0], [176.0, 38.0, 190.0, 12.0]]);
    l.bridge(land, a, b, id::SLAB, 1.7, false);
    l.bridge(land, b, c, id::SLAB, 1.7, false);
    l.bridge(land, b, d, id::SLAB, 1.7, false);
    // The way to the thieves' den, which shows itself only to a low light.
    l.chain += 1;
    let g = |land: &Terrain, z: f32| land.ground(-112.0, z, 1e9).map_or(8.0, |g| g.1);
    let (y0, y1) = (g(land, 199.0), g(land, 244.0));
    l.node(v3(-112.0, y0, 199.0), c as u8);
    let n = 10;
    for k in 0..n {
        let t = (k + 1) as f32 / (n + 1) as f32;
        let p = mix3(v3(-112.0, y0 + 0.2, 203.0), v3(-112.0, y1 + 0.5, 239.0), t) + v3(0.8 * sin(k as f32 * 1.7), 0.0, 0.0);
        l.step(p, 1.5, DIM_STEP);
    }
    l.node(v3(-112.0, y1, 244.0), e as u8);
    // The shepherd's hut, the pen and its gate.
    l.block(land, id::SHELL_HUT, 15.0, 178.0, -2.5, 1.2, 2.2, 3.4);
    for (x, z, yaw, s, mesh, r) in [(-9.0, 180.0, 0.8, 1.1, id::HAYSTACK, 1.1), (-13.0, 176.0, 0.2, 1.0, id::HAYSTACK, 1.0), (10.0, 170.0, 1.2, 1.0, id::TROUGH, 0.8), (18.0, 172.0, 0.6, 1.0, id::BENCH, 0.7), (-16.0, 26.0, 0.4, 1.0, id::PICNIC, 0.2), (12.0, 182.0, 0.4, 1.0, id::WINDCHIME, 0.2)] {
        l.block(land, mesh, x, z, yaw, s, r, 1.2);
    }
    for k in 0..16 {
        let t = k as f32 / 16.0 * TAU;
        // Open towards the meadow.
        if cos(t) < -0.62 {
            continue;
        }
        let y = land.ground(PEN.x + sin(t) * 8.6, PEN.z + cos(t) * 8.6, 1e9).map_or(3.6, |g| g.1);
        l.put(id::FENCE, M34::yaw(t, v3(PEN.x + sin(t) * 8.6, y, PEN.z + cos(t) * 8.6)).scaled(v3(1.35, 1.0, 1.0)));
        l.wall(v3(PEN.x + sin(t) * 8.6, y, PEN.z + cos(t) * 8.6), t, 1.4, 1.1);
    }
    // The great tree.
    l.block(land, id::GIANT_TREE, -112.0, 168.0, 0.4, 1.25, 3.4, 12.0);
    for (x, z, s) in [(-92.0, 150.0, 1.0), (-130.0, 152.0, 1.1), (-134.0, 182.0, 1.0), (-90.0, 186.0, 0.9)] {
        l.block(land, id::GLOWCAP, x, z, x, s, 0.7, 2.4);
    }
    for (x, up, z) in [(-104.0, 9.0, 160.0), (-119.0, 9.6, 162.0), (-108.0, 9.0, 176.0), (-120.0, 9.2, 174.0), (-100.0, 8.6, 170.0)] {
        let y = land.ground(x, z, 1e9).map_or(9.0, |g| g.1);
        l.put(id::GLOWVINE, M34::yaw(x, v3(x, y + up, z)).scaled(v3(1.3, 1.5, 1.3)));
    }
    // The den: a heap of cushions, clocks and lanterns that never go out.
    for (x, z, yaw, s, mesh, r) in [(-112.0, 282.0, PI, 1.0, id::NEST, 1.2), (-119.0, 276.0, 1.0, 0.7, id::PILLOW, 0.9), (-105.0, 277.0, -0.8, 0.8, id::PILLOW, 0.9), (-122.0, 266.0, 1.4, 1.0, id::BOOKSTACK, 0.9), (-102.0, 266.0, -1.2, 0.9, id::TOYBLOCK, 1.0), (-126.0, 278.0, 0.5, 0.8, id::TEACUP, 1.0), (-98.0, 278.0, 0.5, 1.0, id::SPOREPUFF, 0.5)] {
        l.block(land, mesh, x, z, yaw, s, r * s, 1.6);
    }
    let keep = [[0.0, 28.0, 12.0], [0.0, 154.0, 34.0], [PEN.x, PEN.z, 12.0], [15.0, 178.0, 6.0], [-112.0, 168.0, 9.0], [108.0, 152.0, 9.0], [-112.0, 270.0, 17.0], [-16.0, 26.0, 4.0]];
    let kinds = [id::GLOWCAP, id::GLOWCAP, id::GLOWCAP, id::FERN, id::FERN, id::FERN, id::SPOREPUFF, id::SPOREPUFF, id::MUSH_BLUE, id::TREE, id::PINE, id::BUSH, id::GEM_SMALL, id::FLOWERS, id::BOULDER];
    for (i, n) in [(a, 190), (b, 190), (c, 170), (d, 150), (e, 120)] {
        l.grow(land, i, n, &kinds, &keep, 400 + i as u32);
    }
    for i in 5..land.count {
        l.grow(land, i, 14, &kinds, &[], 440 + i as u32);
    }
}

pub fn dream(land: &mut Terrain, l: &mut Level) {
    let a = land.isle(0.0, 0.0, 38.0, 30.0, 13, 0);
    shape(land, a, 1.6, &[[0.0, 0.0, 14.0, 22.0, 0.6]], &[[-18.0, 8.0, 9.0, 2.4], [18.0, 6.0, 9.0, 2.0]]);
    let h = land.isle(0.0, 5.0, 132.0, 36.0, 13, 0);
    shape(land, h, 1.8, &[[0.0, 0.0, 16.0, 26.0, 0.6]], &[[-22.0, -10.0, 10.0, 2.6], [22.0, 12.0, 10.0, 2.6]]);
    let n = land.isle(0.0, 14.0, 250.0, 38.0, 13, 0);
    shape(land, n, 1.4, &[[0.0, 0.0, 22.0, 32.0, 0.6]], &[[0.0, 30.0, 16.0, 4.0]]);
    let mut six = [0usize; 6];
    for (k, q) in SIX_AT.iter().enumerate() {
        six[k] = land.isle(q[0], 7.0 + 2.0 * sin(k as f32 * 2.0), q[1], 17.0, 13, 0);
        shape(land, six[k], 1.2, &[[0.0, 0.0, 8.0, 13.0, 0.5]], &[]);
    }
    far_ones(land, 13, &[[-150.0, 40.0, 60.0, 14.0], [150.0, 46.0, 70.0, 13.0], [-140.0, 54.0, 240.0, 15.0], [140.0, 50.0, 236.0, 14.0]]);
    l.bridge(land, a, h, id::STAIR, 1.5, false);
    for k in six {
        l.bridge(land, h, k, id::STAIR, 1.5, false);
    }
    l.bridge(land, h, n, id::STAIR, 1.5, false);
    for (x, z, yaw, s, mesh, r) in [
        (-14.0, 24.0, 0.5, 1.2, id::TOYBLOCK, 1.1), (15.0, 26.0, 1.1, 1.0, id::TOYBLOCK, 1.0), (13.0, 50.0, 0.4, 1.1, id::BOOKSTACK, 1.2), (-15.0, 48.0, 2.0, 1.0, id::TEACUP, 1.4), (0.0, 58.0, 0.0, 1.0, id::DREAM_DOOR, 0.2),
        (-18.0, 118.0, 0.7, 1.4, id::TOYBLOCK, 1.3), (-20.4, 115.0, 0.2, 1.0, id::TOYBLOCK, 1.0), (20.0, 116.0, 1.0, 1.2, id::BOOKSTACK, 1.3), (22.0, 146.0, 0.2, 1.3, id::TEACUP, 1.8), (-22.0, 148.0, 1.2, 1.2, id::PILLOW, 1.4), (0.0, 160.0, 0.0, 1.0, id::DREAM_DOOR, 0.2),
        (-20.0, 262.0, 0.6, 1.4, id::PILLOW, 1.6), (20.0, 260.0, -0.6, 1.2, id::PILLOW, 1.4), (-24.0, 246.0, 1.2, 1.2, id::TOYBLOCK, 1.1), (25.0, 244.0, 0.4, 1.0, id::BOOKSTACK, 1.2),
    ] {
        l.block(land, mesh, x, z, yaw, s, r, if mesh == id::DREAM_DOOR { 0.1 } else { 1.7 * s });
    }
    // Everything a sleepy giant hangs over a cradle.
    let mut r = Rng::new(1010);
    for k in 0..90 {
        let (a, d) = (r.range(0.0, TAU), r.range(20.0, 150.0));
        let p = v3(sin(a) * d, r.range(14.0, 62.0), 140.0 + cos(a) * d * 1.1);
        let s = r.range(0.8, 2.6);
        let mesh = match k % 7 { 0 | 1 | 2 => id::PAPERSTAR, 3 => id::BALLOON, 4 => id::KITE, 5 => id::CLOCKFACE, _ => id::PAPERSTAR };
        if land.ground(p.x, p.z, 1e9).is_some_and(|g| p.y < g.1 + 7.0) {
            continue;
        }
        l.put(mesh, M34::yaw(r.range(0.0, TAU), p).then(&M34::pitch(r.range(-0.4, 0.4))).scaled(v3(s, s, s)));
    }
    l.put(id::MOONBED, M34::yaw(PI, v3(0.0, 14.9, 276.0)).scaled(v3(2.4, 2.4, 2.4)));
    l.solid(v3(0.0, 14.0, 276.0), 6.0, 5.0, 3, 0);
    let keep = [[0.0, 38.0, 12.0], [0.0, 132.0, 16.0], [0.0, 250.0, 26.0]];
    for (i, n) in [(a, 24), (h, 30), (n, 20)] {
        l.grow(land, i, n, &[id::PAPERSTAR, id::TOYBLOCK, id::PILLOW, id::STARFLOWER, id::STARFLOWER, id::STARBUD], &keep, 500 + i as u32);
    }
    for k in six {
        l.grow(land, k, 9, &[id::STARFLOWER, id::STARBUD, id::PILLOW, id::PAPERSTAR], &[[land.isles[k].x, land.isles[k].z, 7.0]], 520 + k as u32);
    }
}
