//! The things of the world that do something: lanterns, seeds, kids, shades, windmills and mirrors.

use crate::World;
use crate::frame::{MAX_FLAGS, spr};
use crate::game::*;
use crate::level::*;
use crate::math::*;
use crate::models::id;
use crate::story::*;

/// Lanterns: group, place.
pub const LANTERNS: [(u32, f32, f32); 26] = [
    (grp::FIRST, 7.8, 1.6), (grp::HILL, -14.0, 7.5), (grp::HILL, 26.5, 7.8),
    (grp::RING1, -7.0, 31.0), (grp::RING1, 7.0, 31.0), (grp::RING1, 0.0, 43.0),
    (grp::TOWN, -14.0, 121.0), (grp::TOWN, 15.0, 119.0), (grp::TOWN, -21.0, 141.5), (grp::TOWN, 21.0, 142.0), (grp::TOWN, 0.0, 160.0),
    (grp::SIEGE, -11.0, 131.0), (grp::SIEGE, 11.0, 131.0), (grp::SIEGE, -12.0, 149.0), (grp::SIEGE, 12.0, 149.0), (grp::SIEGE, 0.0, 154.5),
    (grp::ROAD, 3.4, 196.0), (grp::ROAD, 2.0, 219.0), (grp::ROAD, 10.6, 245.0), (grp::ROAD, 4.4, 263.0), (grp::ROAD, -5.0, 277.0), (grp::ROAD, 3.6, 288.0),
    (grp::SNEAK, 146.0, 113.0), (grp::PULSE, 137.0, 141.0), (grp::CHIMES, 153.0, 196.0), (grp::MIRRORS, 172.0, 190.0),
];
const SEEDS: [[f32; 3]; 74] = [
    // Along the first path, up the ledge, and through the air.
    [-1.6, 0.8, -29.0], [-3.0, 0.8, -26.0], [-5.4, 1.4, -21.6], [-8.0, 0.8, -18.6], [-9.0, 0.8, -14.6], [-6.4, 1.6, -12.0], [-3.8, 0.8, -8.6], [0.4, 1.7, -5.4], [3.4, 0.8, -2.0],
    [12.0, 0.8, 3.6], [17.0, 0.8, 4.8], [22.0, 0.8, 6.0], [-6.0, 0.8, 4.4], [-10.0, 0.8, 6.0], [-18.0, 0.8, 6.6],
    [-25.0, 7.6, 17.0], [-19.0, 6.6, 6.0], [-13.0, 5.4, -6.0], [-8.0, 4.2, -17.0], [-4.0, 3.0, -27.0],
    [3.4, 0.8, 9.0], [4.6, 0.8, 16.0], [3.4, 0.8, 23.0], [1.4, 0.8, 47.0],
    [2.4, 5.0, 53.6], [4.4, 0.8, 60.0], [0.6, 5.5, 70.8], [-3.4, 0.8, 88.0], [-2.0, 0.8, 97.0], [1.0, 0.8, 104.0],
    // The village and its roofs.
    [-20.0, 9.6, 128.0], [21.0, 9.6, 126.0], [-26.0, 9.6, 150.0], [27.0, 9.6, 148.0], [-14.0, 9.6, 168.0], [13.0, 9.6, 171.0], [-40.0, 9.6, 134.0], [38.0, 9.6, 128.0], [34.0, 9.8, 168.0],
    [-35.0, 0.8, 143.0], [-46.0, 0.8, 145.0], [36.0, 0.8, 143.0], [46.0, 0.8, 145.0], [0.0, 0.8, 172.0], [0.0, 0.8, 186.0],
    // The wind.
    [-60.5, 4.8, 146.0], [-97.2, 7.0, 157.6], [-103.2, 9.8, 161.2], [-104.4, 12.6, 168.0], [-129.5, 20.0, 171.0], [-129.5, 26.0, 171.0], [-138.0, 31.0, 168.0], [-166.0, 31.0, 176.5], [-166.0, 38.0, 176.5], [-167.0, 44.0, 188.0],
    // The ruins.
    [84.0, 0.8, 150.0], [106.0, 0.8, 153.0], [148.0, 0.8, 115.0], [140.0, 0.8, 132.0], [140.0, 1.2, 146.0], [147.0, 1.0, 153.6], [171.6, 1.0, 171.2], [178.6, 0.8, 177.4], [171.0, 0.8, 197.0], [160.0, 0.8, 208.0], [160.0, 0.8, 212.0],
    // The road to the lighthouse.
    [0.2, 7.0, 199.4], [1.6, 8.1, 202.8], [0.4, 9.1, 206.2], [6.6, 11.6, 232.0], [12.6, 14.4, 236.8], [6.0, 18.0, 254.6], [1.0, 0.8, 270.0], [-1.0, 0.8, 282.0],
];
/// The scraps of memory, most of them off the path.
const SHARD_AT: [[f32; 3]; 12] = [
    [30.0, 6.4, 14.0], [-34.0, 1.2, -22.0], [-32.0, 9.6, 24.0], [40.0, 1.2, 112.0], [-20.0, 9.8, 126.6], [34.0, 9.9, 167.0],
    [-82.0, 1.2, 160.0], [-160.0, 8.0, 151.5], [-134.0, 1.2, 236.0], [196.0, 1.2, 128.0], [172.0, 1.2, 214.0], [22.0, 1.2, 318.0],
];

pub const MIRROR_AT: [[f32; 2]; 4] = [[191.5, 176.5], [191.5, 189.0], [177.5, 189.0], [177.5, 182.5]];
/// How each has to stand, in eighths of a turn.
pub const MIRROR_WAY: [u32; 4] = [7, 5, 3, 1];
pub const SOURCE_AT: [f32; 2] = [177.0, 176.5];
pub const TARGET_AT: [f32; 2] = [185.0, 182.5];

pub const RING_AT: [[f32; 3]; 7] = [[-146.0, 57.0, 214.0], [-137.0, 54.6, 207.0], [-126.0, 51.0, 201.0], [-114.0, 47.6, 198.0], [-103.0, 58.0, 200.0], [-104.5, 63.0, 210.0], [-113.0, 60.0, 219.0]];
pub const CATCH_AT: [[f32; 3]; 4] = [[-106.0, 51.0, 222.0], [-94.0, 47.4, 215.0], [-82.0, 44.0, 209.0], [-70.0, 40.6, 204.0]];
pub const STATUE_AT: [[f32; 2]; 7] = [[155.0, 206.0], [165.0, 206.0], [155.0, 210.5], [165.0, 210.5], [155.0, 215.0], [165.0, 215.0], [160.0, 218.0]];
pub const TEAR_FAR: f32 = 7.4;
pub const NOTES_AT: [[f32; 3]; 5] = [[-128.0, 67.0, 251.0], [-145.0, 64.0, 246.0], [-153.0, 60.5, 229.0], [-147.0, 57.0, 211.0], [-131.0, 54.6, 206.0]];
/// Where Mongi flies to, and then where Pyogo runs to.
pub const TAG_AT: [[f32; 2]; 14] = [[-24.0, 22.0], [-12.0, 10.0], [4.0, 22.0], [16.0, 10.0], [4.0, -10.0], [31.0, 146.0], [16.0, 134.0], [9.0, 116.0], [-10.0, 112.0], [-30.0, 122.0], [-32.0, 140.0], [-20.0, 156.0], [2.0, 164.0], [16.0, 152.0]];
const KEY_AT: [[f32; 2]; 3] = [[121.0, 183.0], [199.0, 146.0], [196.0, 203.0]];
const TRAP_AT: [[f32; 2]; 4] = [[-38.0, 140.0], [33.0, 132.0], [30.0, 161.0], [-11.0, 174.0]];

impl World {
    /// The height of the ground at a place, for things that stand.
    pub fn on_ground(&self, x: f32, z: f32) -> V3 {
        v3(x, self.land.ground(x, z, 1e9).map_or(0.0, |g| g.1), z)
    }
    pub fn thing(&mut self, kind: u32, group: u32, p: V3) -> usize {
        for i in 0..MAX_ENTS {
            if self.game.ents[i].kind == kind::NONE {
                self.game.ents[i] = Ent { kind, group, p, home: p, to: p, ..blank() };
                return i;
            }
        }
        MAX_ENTS - 1
    }
    pub fn hide(&mut self, group: u32) {
        for e in &mut self.game.ents {
            if e.group == group {
                *e = blank();
            }
        }
    }
    pub fn shade_at(&mut self, group: u32, x: f32, z: f32, tx: f32, tz: f32) {
        let (p, q) = (self.on_ground(x, z), self.on_ground(tx, tz));
        let i = self.thing(kind::SHADE, group, p);
        self.game.ents[i].to = q;
        self.game.ents[i].id = i as u32;
        self.game.ents[i].a = 1.0;
    }
    fn folk(&mut self, group: u32, who: u32, x: f32, z: f32, yaw: f32, kind: u32) {
        let p = self.on_ground(x, z);
        let i = self.thing(kind, group, p);
        self.game.ents[i].id = who;
        self.game.ents[i].yaw = yaw;
    }

    pub fn show(&mut self, group: u32) {
        self.hide(group);
        for (g, x, z) in LANTERNS {
            if g == group {
                let p = self.on_ground(x, z);
                let i = self.thing(kind::LANTERN, group, p);
                self.game.ents[i].id = i as u32;
                if matches!(group, grp::SIEGE | grp::SNEAK | grp::PULSE | grp::CHIMES | grp::MIRRORS) {
                    self.game.ents[i].on = 1;
                }
            }
        }
        match group {
            grp::LEDGE => {
                let p = self.on_ground(-32.0, 19.0) + UP * 1.35;
                let i = self.thing(kind::ITEM, group, p);
                self.game.ents[i].id = 1;
            }
            grp::POD => {
                let p = self.on_ground(-1.2, -36.4) + UP * 0.5;
                let i = self.thing(kind::ITEM, group, p);
                self.game.ents[i].id = 2;
            }
            grp::PULSE => {
                let p = self.on_ground(160.0, 165.0) + UP * 1.2;
                let i = self.thing(kind::ITEM, group, p);
                self.game.ents[i].id = 3;
            }
            grp::BEACON1 | grp::BEACON2 | grp::BEACON3 | grp::BEACON4 => {
                let [x, z] = BEACON_AT[match group { grp::BEACON1 => 0, grp::BEACON2 => 1, grp::BEACON3 => 2, _ => 3 }];
                let p = self.on_ground(x, z);
                self.thing(kind::BEACON, group, p);
            }
            grp::FOLK => {
                self.folk(group, Who::Moram as u32, 0.0, 124.0, 3.14, kind::FOLK);
                if self.game.chapter >= 3 {
                    self.folk(group, Who::Songi as u32, -3.0, 125.6, 2.8, kind::FOLK);
                    self.folk(group, Who::Pyogo as u32, 2.8, 126.4, 3.5, kind::FOLK);
                    self.folk(group, Who::Neutari as u32, 1.6, 122.8, 3.3, kind::FOLK);
                }
            }
            grp::KIDS => {
                // On a roof, behind a crate, and beyond the well.
                let i = self.thing(kind::KID, group, v3(-20.0, self.on_ground(-20.0, 128.0).y + 6.2, 128.0));
                self.game.ents[i].id = 0;
                let p = self.on_ground(31.4, 154.6);
                let i = self.thing(kind::KID, group, p);
                self.game.ents[i].id = 1;
                let p = self.on_ground(11.0, 178.6);
                let i = self.thing(kind::KID, group, p);
                self.game.ents[i].id = 2;
            }
            grp::MURAL => {
                let p = self.on_ground(-28.4, 155.0);
                let i = self.thing(kind::LOOK, group, p);
                self.game.ents[i].id = 1;
            }
            grp::MILL1 | grp::MILL2 | grp::MILL3 => {
                let k = (group - grp::MILL1) as usize;
                let p = self.on_ground(MILL_AT[k][0], MILL_AT[k][1]);
                self.thing(kind::MILL, group, p);
            }
            grp::DRAFT1 | grp::DRAFT2 | grp::DRAFT3 => {
                let (p, top) = match group { grp::DRAFT1 => (v3(-129.5, 12.0, 171.0), 34.0), grp::DRAFT2 => (v3(-166.0, 24.0, 176.5), 48.0), _ => (v3(-152.5, 38.0, 213.0), 62.0) };
                let i = self.thing(kind::DRAFT, group, p);
                (self.game.ents[i].on, self.game.ents[i].a, self.game.ents[i].b) = (1, 3.4, top);
                if group == grp::DRAFT3 {
                    let i = self.thing(kind::DRAFT, group, v3(-103.0, 34.0, 200.0));
                    (self.game.ents[i].on, self.game.ents[i].a, self.game.ents[i].b) = (1, 4.0, 68.0);
                }
            }
            grp::RINGS => {
                for (k, r) in RING_AT.iter().enumerate() {
                    let i = self.thing(kind::RING, group, v3(r[0], r[1], r[2]));
                    let n = RING_AT[if k + 1 < RING_AT.len() { k + 1 } else { k }];
                    let b = RING_AT[if k > 0 { k - 1 } else { 0 }];
                    self.game.ents[i].id = k as u32;
                    self.game.ents[i].yaw = atan2(n[0] - b[0], n[2] - b[2]);
                }
            }
            grp::ESCAPE => {
                for (k, r) in CATCH_AT.iter().enumerate() {
                    let i = self.thing(kind::RING, group, v3(r[0], r[1], r[2]));
                    self.game.ents[i].id = k as u32;
                    self.game.ents[i].yaw = atan2(12.0, -6.0);
                }
            }
            grp::SNEAK => {
                self.shade_at(group, 141.0, 124.0, 150.0, 121.0);
                self.shade_at(group, 134.0, 128.0, 145.0, 131.0);
                self.shade_at(group, 129.0, 137.0, 139.0, 137.5);
            }
            grp::GEARS => {
                for (k, q) in [v3(-138.0, 18.6, 166.0), v3(-140.0, 25.1, 158.0), self.on_ground(-171.0, 155.0) + UP * 1.1].iter().enumerate() {
                    let i = self.thing(kind::ITEM, group, *q);
                    self.game.ents[i].id = 10 + k as u32;
                }
            }
            grp::KEYS => {
                for (k, q) in KEY_AT.iter().enumerate() {
                    let p = self.on_ground(q[0], q[1]) + UP * 1.3;
                    let i = self.thing(kind::ITEM, group, p);
                    self.game.ents[i].id = 4 + k as u32;
                }
            }
            grp::KEY_SHADES => {
                for q in KEY_AT {
                    self.shade_at(group, q[0] - 4.0, q[1] - 3.0, q[0] + 4.0, q[1] - 3.0);
                    self.shade_at(group, q[0] + 4.0, q[1] + 3.0, q[0] - 4.0, q[1] + 3.0);
                    self.shade_at(group, mix(q[0], 160.0, 0.3), mix(q[1], 165.0, 0.3), q[0], q[1]);
                }
            }
            grp::DELIVER => {
                for (k, q) in [[-20.0, 134.4], [20.4, 132.4], [-20.6, 147.6], [12.0, 164.6]].iter().enumerate() {
                    self.folk(group, 14 + k as u32, q[0], q[1], 0.0, kind::LOOK);
                }
            }
            grp::FAREWELL => {
                for (who, x, z) in [(3, 0.0, 152.0), (4, -5.0, 147.0), (5, 5.6, 148.0), (6, 3.4, 157.6), (16, -4.4, 158.6)] {
                    self.folk(group, who, x, z, 3.0, kind::LOOK);
                }
            }
            grp::ROOM => {
                for k in 0..5 {
                    let a = 1.0 + k as f32 * 1.05;
                    let p = self.on_ground(TOWER.x + sin(a) * 12.5, TOWER.z + cos(a) * 12.5);
                    let i = self.thing(kind::LOOK, group, p);
                    self.game.ents[i].id = 50 + k;
                }
            }
            grp::TRAPPED => {
                for (k, q) in TRAP_AT.iter().enumerate() {
                    self.folk(group, 10 + k as u32, q[0], q[1], 0.0, kind::KID);
                }
            }
            grp::TRAP_SHADES => {
                for q in TRAP_AT {
                    self.shade_at(group, q[0] - 3.5, q[1] - 2.0, q[0] + 3.5, q[1] - 2.0);
                    self.shade_at(group, q[0] + 3.0, q[1] + 3.0, q[0] - 3.0, q[1] + 3.0);
                }
            }
            grp::NOTES => {
                for (k, r) in NOTES_AT.iter().enumerate() {
                    let i = self.thing(kind::RING, group, v3(r[0], r[1], r[2]));
                    self.game.ents[i].id = k as u32;
                }
                let i = self.thing(kind::DRAFT, group, v3(-128.0, 48.0, 246.5));
                (self.game.ents[i].on, self.game.ents[i].a, self.game.ents[i].b) = (1, 3.6, 74.0);
            }
            grp::FLEE => {
                self.shade_at(group, 168.0, 196.0, 160.0, 192.0);
                self.shade_at(group, 140.0, 166.0, 146.0, 172.0);
                self.shade_at(group, 134.0, 134.0, 140.0, 130.0);
            }
            grp::REST => self.folk(group, Who::Neutari as u32, 0.0, 194.0, 0.0, kind::FOLK),
            grp::LAKE => {
                self.shade_at(group, 167.0, 160.0, 154.0, 160.0);
                self.shade_at(group, 164.0, 170.0, 157.0, 171.0);
                self.shade_at(group, 180.0, 178.0, 187.0, 176.0);
                self.shade_at(group, 186.0, 189.0, 179.0, 187.0);
            }
            grp::MIRRORS => {
                for (k, m) in MIRROR_AT.iter().enumerate() {
                    let p = self.on_ground(m[0], m[1]);
                    let i = self.thing(kind::MIRROR, group, p);
                    self.game.ents[i].id = k as u32;
                    self.game.ents[i].state = [2, 0, 4, 6][k];
                    self.game.ents[i].b = MIRROR_WAY[k] as i32 as f32;
                    self.game.ents[i].yaw = [2.0, 0.0, 4.0, 6.0][k] * PI * 0.25;
                }
                let p = self.on_ground(SOURCE_AT[0], SOURCE_AT[1]);
                let i = self.thing(kind::SOURCE, group, p);
                (self.game.ents[i].on, self.game.ents[i].yaw) = (1, PI * 0.5);
                let p = self.on_ground(TARGET_AT[0], TARGET_AT[1]);
                self.thing(kind::TARGET, group, p);
            }
            grp::CHIMES => {
                for k in 0..5 {
                    let s = k as f32 - 2.0;
                    let p = self.on_ground(160.0 + s * 2.3, 198.4 - s * s * 0.35);
                    let i = self.thing(kind::CHIME, group, p);
                    self.game.ents[i].id = k;
                }
            }
            grp::STATUES => {
                for k in 0..6 {
                    let s = STATUE_AT[k];
                    let p = self.on_ground(s[0], s[1]);
                    let i = self.thing(kind::STATUE, group, p);
                    self.game.ents[i].id = k as u32;
                    self.game.ents[i].yaw = if s[0] < 160.0 { 1.5 } else { -1.5 };
                }
            }
            grp::CLIMB => {
                for k in [24u32, 41, 53] {
                    let p = climb_step(k);
                    let i = self.thing(kind::SHADE, group, p);
                    (self.game.ents[i].id, self.game.ents[i].a, self.game.ents[i].b) = (i as u32, 0.8, 1.0);
                }
            }
            grp::LETTERS => {
                for (who, x, z) in [(Who::Songi, -21.0, 134.6), (Who::Pyogo, 26.6, 141.4), (Who::Neutari, 7.0, 176.0)] {
                    self.folk(group, who as u32, x, z, 3.0, kind::LOOK);
                }
            }
            grp::PARTY => {
                for k in 0..7 {
                    let a = k as f32 * 0.9 + 0.4;
                    self.folk(group, 20 + k, sin(a) * 9.0, 140.0 + cos(a) * 9.0, a + PI, kind::FOLK);
                }
            }
            _ => {}
        }
    }

    /// The same place, or the top of whatever would hide it.
    pub fn uncovered(&self, p: V3) -> V3 {
        let top = self.floor(p + UP * 2.2, 0.0).0;
        if top > p.y - 0.3 { v3(p.x, top + 0.9, p.z) } else { p }
    }
    /// The seeds and the scraps of memory, which are there from the start.
    pub fn scatter(&mut self, shards: u32) {
        self.game.shards = shards;
        if self.level.realm != 0 {
            return self.scatter2(shards);
        }
        for s in SEEDS {
            let y = if s[1] < 4.0 { max(self.on_ground(s[0], s[2]).y, if s[0] > 105.0 { -1.35 } else { -99.0 }) + s[1] } else { s[1] };
            let y = if s[1] == 9.6 || s[1] == 9.8 { self.on_ground(s[0], s[2]).y + 7.2 } else { y };
            let p = self.uncovered(v3(s[0], y, s[2]));
            self.thing(kind::SEED, 200, p);
        }
        for (k, s) in SHARD_AT.iter().enumerate() {
            if shards >> k & 1 == 0 {
                let i = self.thing(kind::SHARD, 201, self.on_ground(s[0], s[2]) + UP * s[1]);
                self.game.ents[i].id = k as u32;
            }
        }
        self.game.shards = shards;
    }

    pub fn count(&self, group: u32) -> (u32, u32) {
        let (mut on, mut all) = (0, 0);
        for e in &self.game.ents {
            if e.group == group && !matches!(e.kind, kind::NONE | kind::DRAFT) && !(matches!(group, grp::PULSE | grp::SNEAK | grp::CHIMES | grp::MIRRORS) && e.kind == kind::LANTERN) {
                all += 1;
                on += (e.on != 0) as u32;
            }
        }
        (on, all)
    }

    /// Whether one can do something with it now, and what the page calls that.
    fn verb(&self, e: &Ent) -> &'static str {
        let locked = matches!(self.game.sp, sp::CREDITS | sp::ROLL | sp::DASH);
        match e.kind {
            _ if locked => "",
            kind::NPC | kind::SPOT | kind::FIRE | kind::SWITCH | kind::BIGLAMP | kind::CRITTER | kind::SHEEP | kind::PLOT => self.verb2(e),
            kind::LANTERN | kind::BEACON if e.on == 0 => "불 나눠 주기",
            kind::MILL if e.on == 0 => "풍차에 불 나눠 주기",
            kind::KID if e.on == 0 => if e.id < 10 { "찾았다!" } else { "구해 주기" },
            kind::FOLK if e.id < 20 => "이야기하기",
            kind::ITEM if e.on == 0 => match e.id { 1 => "바람잎 달기", 2 => "가방 메기", 3 => "빛에 손대기", 4..=6 => "기록 읽기", _ => "톱니 줍기" },
            kind::MIRROR => "거울 돌리기",
            kind::CHIME if (self.game.sp == sp::SIMON && self.game.sp_k == 1) || (self.game.sp == sp::HEART && self.game.sp_k == 3 && self.game.sp_n < 5) => "연주하기",
            // Those of the hall speak by themselves.
            kind::STATUE if !matches!(self.game.chapter, 4 | 7) => "살펴보기",
            kind::LOOK if e.on == 0 => match e.group { grp::LETTERS => "편지 전하기", grp::DELIVER => "심지 전하기", grp::FAREWELL => "인사하기", _ => "살펴보기" },
            _ => "",
        }
    }

    pub fn interact(&mut self) {
        let p = self.game.pl.p;
        let free = self.game.locked == 0 && self.game.down_t <= 0.0 && self.game.talk == 0;
        let mut best = (3.0f32, MAX_ENTS);
        if free {
            for i in 0..MAX_ENTS {
                let e = &self.game.ents[i];
                if e.kind == kind::NONE || self.verb(e).is_empty() {
                    continue;
                }
                let reach = match e.kind { kind::BEACON => 1.9, kind::MILL => 1.6, kind::CRITTER | kind::PLOT => -1.0, _ => 0.0 };
                let d = e.p - p;
                let far = v3(d.x, max(abs(d.y) - 1.6, 0.0), d.z).len() - reach;
                if far < best.0 {
                    best = (far, i);
                }
            }
        }
        self.game.cooldown = max(self.game.cooldown - self.game.dt, 0.0);
        let word = if best.1 < MAX_ENTS { let e = self.game.ents[best.1]; self.verb(&e) } else { "" };
        if self.game.texts[ui::PROMPT].at != word.as_ptr() as usize || self.game.texts[ui::PROMPT].len != word.len() {
            self.text(ui::PROMPT, word);
        }
        if best.1 < MAX_ENTS && self.game.down & btn::USE != 0 && self.game.cooldown <= 0.0 {
            self.game.cooldown = 0.35;
            self.use_thing(best.1);
        }
    }

    fn use_thing(&mut self, i: usize) {
        let e = self.game.ents[i];
        let d = e.p - self.game.pl.p;
        self.game.pl.yaw = atan2(d.x, d.z);
        if matches!(e.kind, kind::NPC | kind::FOLK | kind::KID | kind::SPOT | kind::LOOK | kind::STATUE) {
            self.game.shot_at = e.p;
        } else {
            self.game.shot_at = v3(0.0, -1e6, 1e6);
        }
        match e.kind {
            kind::LANTERN | kind::BEACON | kind::MILL => {
                self.game.ents[i].on = 1;
                self.game.ents[i].t = 0.0;
                let up = match e.kind { kind::LANTERN => 1.6, kind::BEACON => 4.2, _ => 7.6 };
                self.burst(e.p + UP * up, if e.kind == kind::LANTERN { 16 } else { 44 }, if e.kind == kind::LANTERN { 2.6 } else { 5.0 }, 0xffd880, 0.22);
                self.sound(snd::LIGHT);
                if e.kind == kind::BEACON {
                    self.game.beacons |= match e.group { grp::BEACON1 => 1, grp::BEACON2 => 2, grp::BEACON3 => 4, _ => 8 };
                }
                if e.group == grp::ROAD {
                    let (n, _) = self.count(grp::ROAD);
                    self.road_voice(n as usize);
                }
                if e.kind == kind::LANTERN {
                    self.game.check = self.game.pl.p;
                    self.game.check_yaw = self.game.cam_yaw;
                }
            }
            kind::KID => {
                self.game.ents[i].on = 1;
                self.sound(snd::FOUND);
                self.burst(e.p + UP, 14, 2.6, 0xffb0c8, 0.2);
                self.game.talk = if e.id < 10 { 2 } else { 4 };
                (self.game.talk_a, self.game.talk_i) = (e.id, 0);
            }
            kind::FOLK => {
                self.game.talk = 1;
                (self.game.talk_a, self.game.talk_b, self.game.talk_i) = (e.id, self.game.chapter, 0);
                self.game.ents[i].yaw = atan2(-d.x, -d.z);
            }
            kind::ITEM => {
                self.game.ents[i].on = 1;
                self.sound(snd::ITEM);
                self.burst(e.p, 30, 3.4, [0, 0xb8ff9a, 0xffd880, 0x9af0ff][(e.id as usize).min(3)], 0.24);
                self.stream(e.p, e.p, 12, true, [0, 0xb8ff9a, 0xffd880, 0x9af0ff][(e.id as usize).min(3)], 0.8);
                if (4..=6).contains(&e.id) {
                    self.game.talk = 5;
                    (self.game.talk_a, self.game.talk_i) = (e.id - 4, 0);
                }
            }
            kind::MIRROR => {
                self.game.ents[i].state = (e.state + 1) & 7;
                self.sound(snd::CLICK);
            }
            kind::CHIME => self.strike(e.id, true),
            kind::NPC | kind::SPOT | kind::FIRE | kind::SWITCH | kind::BIGLAMP | kind::CRITTER | kind::SHEEP | kind::PLOT => self.use2(i),
            kind::STATUE => {
                self.game.ents[i].on = 1;
                self.sound(snd::TWINKLE);
                self.game.talk = if self.game.chapter >= 7 { 6 } else { 3 };
                (self.game.talk_a, self.game.talk_i) = (e.id, 0);
            }
            kind::LOOK => {
                self.game.ents[i].on = 1;
                self.sound(snd::TWINKLE);
                match e.group {
                    grp::DELIVER => (self.game.talk, self.game.talk_a, self.game.talk_i) = (7, e.id - 14, 0),
                    grp::FAREWELL => (self.game.talk, self.game.talk_a, self.game.talk_i) = (8, e.id, 0),
                    grp::ROOM => (self.game.talk, self.game.talk_a, self.game.talk_i) = (9, e.id - 50, 0),
                    _ => {}
                }
                if e.group == grp::LETTERS {
                    self.burst(e.p + UP, 14, 2.6, 0xffe0a0, 0.2);
                    self.game.talk = 1;
                    (self.game.talk_a, self.game.talk_b, self.game.talk_i) = (e.id, 7, 0);
                }
            }
            _ => {}
        }
    }

    /// Rings a chime. The music lock listens to what the player rings.
    pub fn strike(&mut self, note: u32, by_player: bool) {
        self.sound(snd::NOTE + note);
        for i in 0..MAX_ENTS {
            if self.game.ents[i].kind == kind::CHIME && self.game.ents[i].id == note {
                self.game.ents[i].t = 1.0;
                let p = self.game.ents[i].p + UP * 1.5;
                self.part(spr::NOTE, p, v3(0.3, 1.2, 0.0), 1.2, 0.34, NOTE_COLOR[note as usize % 5]);
            }
        }
        if by_player && matches!(self.game.sp, sp::SIMON | sp::HEART) {
            let n = self.game.sp_n as usize;
            if n < 8 {
                self.game.sp_x[8 + n] = note as f32;
                self.game.sp_n += 1;
            }
        }
    }

    pub fn update_things(&mut self) {
        let dt = self.game.dt;
        let time = self.game.time;
        let me = self.game.pl.p;
        let free = self.game.locked == 0 && self.game.down_t <= 0.0;
        for i in 0..MAX_ENTS {
            let e = self.game.ents[i];
            match e.kind {
                kind::NONE => {}
                kind::SEED | kind::SHARD => {
                    if e.on == 0 && (e.p - me - UP * 0.8).len() < if e.kind == kind::SEED { 1.6 } else { 1.7 } {
                        if e.kind == kind::SEED {
                            self.game.seeds += 1;
                            self.game.pl.light = min(self.game.pl.light + 12.0, 100.0);
                            self.sound(snd::SEED);
                            self.burst(e.p, 7, 2.2, 0xffe08a, 0.16);
                            self.stream(e.p, me, 5, true, 0xffe08a, 0.5);
                            // They grow back, since they are the way to heal.
                            self.game.ents[i].on = 1;
                            self.game.ents[i].t = 40.0;
                        } else {
                            self.game.shards |= 1 << e.id;
                            self.sound(snd::SHARD);
                            self.burst(e.p, 26, 3.0, 0xffb0e8, 0.22);
                            self.stream(e.p, me, 14, true, 0xffb0e8, 0.8);
                            self.text(ui::TOAST, shard_text(e.id));
                            self.game.save_rev += 1;
                            self.game.ents[i] = blank();
                        }
                    } else if e.on != 0 && e.kind == kind::SEED {
                        self.game.ents[i].t -= dt;
                        if e.t < 0.0 {
                            self.game.ents[i].on = 0;
                        }
                    }
                }
                kind::LANTERN | kind::BEACON | kind::STATUE | kind::ITEM => self.game.ents[i].t += dt,
                kind::MILL => {
                    self.game.ents[i].a = ease(e.a, e.on as i32 as f32 * 1.6, 0.6, dt);
                    self.game.ents[i].b = e.b + e.a * dt;
                }
                kind::DRAFT => {
                    if self.game.rng.f() < dt * 16.0 && (e.p - me).flat() < 90.0 {
                        let (a, r, y) = { let g = &mut self.game.rng; (g.range(0.0, TAU), g.range(0.3, 1.0), g.f()) };
                        let p = v3(e.p.x + sin(a) * r * e.a, mix(e.p.y, e.b, y * 0.8), e.p.z + cos(a) * r * e.a);
                        self.part(spr::GLOW, p, v3(cos(a) * 1.5, 13.0, -sin(a) * 1.5), 1.5, 0.22, 0xdffff2);
                    }
                }
                kind::MIRROR => {
                    let to = e.state as f32 * PI * 0.25;
                    self.game.ents[i].yaw = e.yaw + turn(e.yaw, to) * (1.0 - exp_neg(12.0 * dt));
                }
                kind::CHIME | kind::TEAR => self.game.ents[i].t = max(e.t - dt * 1.4, 0.0),
                kind::KID => {
                    // A giggle now and then helps to find them.
                    self.game.ents[i].t += dt;
                    if e.on == 0 && e.t > 4.0 {
                        self.game.ents[i].t = 0.0;
                        let d = (e.p - me).len();
                        self.part(spr::NOTE, e.p + UP * 1.6, UP * 1.1, 1.6, if d < 30.0 { 0.4 } else { 0.9 }, 0xffe27a);
                        if d < 26.0 {
                            self.sound(29);
                        }
                    }
                }
                kind::SHADE => self.update_shade(i, free),
                kind::ORB => self.update_orb(i, me),
                _ => {}
            }
            if e.kind == kind::ITEM && e.on == 0 && self.game.rng.f() < dt * 5.0 {
                let a = time * 3.0;
                self.part(spr::SPARK, e.p + v3(sin(a), 0.2, cos(a)) * 0.6, UP * 0.6, 0.8, 0.18, 0xfff0b0);
            }
        }
    }

    fn update_shade(&mut self, i: usize, free: bool) {
        let dt = self.game.dt;
        let mut e = self.game.ents[i];
        let me = self.game.pl.p;
        if e.state == 9 {
            // Gone, and it comes back only in the siege.
            e.t -= dt;
            if e.t <= 0.0 && self.game.sp == sp::SIEGE {
                let a = self.game.rng.range(0.0, TAU);
                e.p = self.on_ground(sin(a) * 27.0, 142.0 + cos(a) * 27.0);
                e.state = 0;
                e.on = 0;
                e.t = 0.0;
            }
            self.game.ents[i] = e;
            return;
        }
        let d = v3(me.x - e.p.x, 0.0, me.z - e.p.z);
        let far = d.flat();
        let sight = mix(9.5, 3.0, self.game.pl.dim) * if e.b > 0.0 { 0.45 } else { 1.0 };
        let sees = free && far < sight && abs(me.y - e.p.y) < 3.0;
        let mut goal = e.to;
        let mut speed = 1.5;
        e.t += dt;
        if self.game.sp == sp::MOON {
            // They want the great lantern out.
            goal = v3(self.game.sp_x[0], e.p.y, self.game.sp_x[1]);
            speed = 2.7;
        } else if matches!(self.game.sp, sp::SIEGE | sp::HOLD | sp::GUARD) {
            // Drawn to the nearest lit lantern, unless the robot stands in the way.
            let mut best = 1e9;
            let mut lamp = MAX_ENTS;
            for (k, l) in self.game.ents.iter().enumerate() {
                if (l.kind == kind::LANTERN || l.kind == kind::FIRE) && l.on != 0 && (matches!(l.group, grp::SIEGE | grp::RING1) || self.level.realm != 0 || self.game.chapter >= 8) {
                    let q = (l.p - e.p).flat();
                    if q < best {
                        best = q;
                        lamp = k;
                    }
                }
            }
            if lamp < MAX_ENTS {
                goal = self.game.ents[lamp].p;
                speed = 2.3 + 0.25 * min(self.game.sp_t * 0.03, 3.0);
                if best < 1.3 {
                    e.a += dt;
                    speed = 0.0;
                    if e.a > 2.4 {
                        e.a = 0.0;
                        self.game.ents[lamp].on = 0;
                        self.sound(snd::OUT);
                        self.burst(goal + UP * 1.6, 12, 1.6, 0x8a6ad0, 0.2);
                    }
                } else {
                    e.a = 0.0;
                }
            }
            if sees && far < 4.0 && best > 1.3 {
                goal = me;
                speed = 3.4;
            }
        } else if e.b > 0.0 {
            // Holds its step of the climb.
            speed = 0.0;
        } else if sees {
            e.state = 1;
        } else if e.state == 1 && far > sight * 1.7 {
            e.state = 0;
        }
        if e.state == 1 {
            goal = me;
            speed = 4.7;
        } else if !matches!(self.game.sp, sp::SIEGE | sp::HOLD | sp::GUARD) && (goal - e.p).flat() < 0.8 {
            (e.home, e.to) = (e.to, e.home);
        }
        let go = v3(goal.x - e.p.x, 0.0, goal.z - e.p.z);
        if go.flat() > 0.3 && speed > 0.0 {
            let n = go * (1.0 / go.flat());
            // They keep apart from one another.
            let mut push = ZERO;
            for (k, o) in self.game.ents.iter().enumerate() {
                if k != i && o.kind == kind::SHADE && o.state != 9 {
                    let s = v3(e.p.x - o.p.x, 0.0, e.p.z - o.p.z);
                    if s.flat() < 1.6 {
                        push = push + s * 0.8;
                    }
                }
            }
            let step = (n * speed + push) * dt;
            let q = v3(e.p.x + step.x, e.p.y, e.p.z + step.z);
            if let Some((_, h)) = self.land.ground(q.x, q.z, 1e9) {
                let h = if self.game.sp == sp::HEART { TOWER_TOP } else { h };
                e.p = v3(q.x, ease(e.p.y, h, 8.0, dt), q.z);
            }
            e.yaw += turn(e.yaw, atan2(n.x, n.z)) * (1.0 - exp_neg(5.0 * dt));
        } else if sees || e.b > 0.0 {
            e.yaw += turn(e.yaw, atan2(d.x, d.z)) * (1.0 - exp_neg(4.0 * dt));
        }
        self.game.ents[i] = e;
        if free && far < 0.95 && abs(me.y - e.p.y) < 1.7 {
            self.hurt(26.0, e.p);
            self.game.ents[i].state = 0;
        }
    }

    /// The wave of light that melts shades.
    pub fn pulse(&mut self) {
        let dt = self.game.dt;
        self.game.pl.pulse_wait = max(self.game.pl.pulse_wait - dt, 0.0);
        let t = self.game.pl.pulse;
        if t > 0.0 {
            self.game.pl.pulse = max(t - dt * 2.0, 0.0);
            let r = (1.0 - self.game.pl.pulse) * 7.5;
            let me = self.game.pl.p;
            for k in 0..2 {
                let a = self.game.rng.range(0.0, TAU) + k as f32;
                self.part(spr::SPARK, me + v3(sin(a) * r, 0.5, cos(a) * r), UP * 0.8, 0.6, 0.22, 0xbff6ff);
            }
            for i in 0..MAX_ENTS {
                let e = self.game.ents[i];
                if !matches!(e.kind, kind::SHADE | kind::TEAR) || e.on != 0 {
                    continue;
                }
                let d = e.p - me;
                if d.flat() < r + 0.6 && abs(d.y) < 4.0 {
                    if e.kind == kind::TEAR {
                        // It cracks first, and gives in to the second wave.
                        if e.t > 0.0 || r > 5.0 {
                            continue;
                        }
                        if e.a == 0.0 {
                            (self.game.ents[i].a, self.game.ents[i].t) = (1.0, 1.0);
                            self.sound(snd::CLICK);
                            self.burst(e.p, 12, 3.0, 0xffb8f0, 0.2);
                            continue;
                        }
                    }
                    self.game.ents[i].on = 1;
                    self.game.ents[i].state = 9;
                    self.game.ents[i].t = 9.0;
                    self.sound(snd::POOF);
                    (self.game.slow, self.game.slow_t) = (0.35, 0.06);
                    self.burst(e.p + UP, 26, 4.0, 0xd8b8ff, 0.24);
                }
            }
        }
        let free = self.game.locked == 0 && self.game.down_t <= 0.0;
        if free && self.game.powers & 2 != 0 && self.game.down & btn::PULSE != 0 && self.game.pl.pulse_wait <= 0.0 {
            self.game.pl.pulse = 1.0;
            self.game.pl.pulse_wait = 1.5;
            self.game.pl.light = max(self.game.pl.light - 5.0, 6.0);
            self.game.pl.squash_v = 6.0;
            self.sound(snd::PULSE);
        }
    }

    /// Follows the beam from mirror to mirror. Gives the corners, their number, and whether it arrives.
    pub fn trace(&self) -> ([V3; 10], usize, bool) {
        let from = self.game.ents.iter().find(|e| e.kind == kind::SOURCE);
        let Some(from) = from else { return ([ZERO; 10], 0, false) };
        let y = from.p.y + 1.7;
        let mut p = v3(from.p.x, y, from.p.z);
        let mut d = v3(sin(from.yaw), 0.0, cos(from.yaw));
        let mut out = [p; 10];
        let mut n = 1;
        let mut last = MAX_ENTS;
        for _ in 0..8 {
            let mut hit = (40.0f32, MAX_ENTS);
            for (i, e) in self.game.ents.iter().enumerate() {
                if i == last || !matches!(e.kind, kind::MIRROR | kind::TARGET) {
                    continue;
                }
                let to = v3(e.p.x - p.x, 0.0, e.p.z - p.z);
                let along = to.dot(d);
                if along > 0.4 && (to - d * along).flat() < 0.6 && along < hit.0 {
                    hit = (along, i);
                }
            }
            if hit.1 == MAX_ENTS {
                out[n] = p + d * 14.0;
                return (out, n + 1, false);
            }
            let e = self.game.ents[hit.1];
            p = v3(e.p.x, y, e.p.z);
            out[n] = p;
            n += 1;
            if e.kind == kind::TARGET {
                return (out, n, true);
            }
            let a = e.state as f32 * PI * 0.25;
            let face = v3(sin(a), 0.0, cos(a));
            let k = d.dot(face);
            if k > -0.2 {
                return (out, n, false);
            }
            d = (d - face * (2.0 * k)).norm();
            last = hit.1;
        }
        (out, n, false)
    }
}

pub const NOTE_COLOR: [u32; 5] = [0xff6b6b, 0xffb14a, 0xffe85a, 0x6ee08a, 0x6ab8ff];
/// The lullaby: sol mi re mi do.
pub const LULLABY: [u32; 5] = [3, 2, 1, 2, 0];
const _: usize = MAX_FLAGS + id::COUNT;
