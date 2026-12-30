//! Fills a `Frame` from the state of the game.

use crate::World;
use crate::actors;
use crate::frame::*;
use crate::game::*;
use crate::level::*;
use crate::math::*;
use crate::models::id;
use crate::story::*;
use crate::things::*;

fn put(f: &mut Frame, mesh: usize, m: M34, key: u32, glow: f32) -> usize {
    let i = f.add(mesh, m, key);
    f.insts[i].glow = glow;
    i
}
const WARM: V3 = V3 { x: 1.0, y: 0.70, z: 0.34 };

impl World {
    pub fn emit(&mut self) {
        let way = self.trace();
        let land = &self.land;
        let g = &self.game;
        // Apart from the rest of the world, which the drawing only reads.
        let f = unsafe { &mut *(&raw mut self.frame) };
        let time = g.time;
        f.clear();
        // The camera.
        let mut fwd = (g.cam_at - g.cam_p).norm();
        if g.shake > 0.0 {
            let s = g.shake * 0.035;
            fwd = (fwd + v3(sin(time * 47.0), sin(time * 53.0 + 1.0), sin(time * 41.0 + 2.0)) * s).norm();
        }
        f.cam = g.cam_p;
        // A phone held upright sees more of what is above and below, so that enough is left at the sides, and scenes
        // are looked at from a little farther away.
        let upright = if g.narrow > 0.0 && g.narrow < 1.3 { clamp(g.narrow / 1.3, 0.64, 1.0) } else { 1.0 };
        if g.cine != 0 && upright < 1.0 {
            let d = g.cam_p - g.cam_at;
            let long = d.len();
            let more = long * (1.0 + 0.45 * (1.0 - upright));
            let r = crate::bvh::reach(&self.woods, g.cam_at, d * (1.0 / max(long, 0.01)), more + 0.4) - 0.4;
            f.cam = g.cam_at + d * (max(min(more, r), long) / max(long, 0.01));
        }
        f.fwd = fwd;
        f.right = UP.cross(fwd).norm();
        f.up = fwd.cross(f.right);
        let danger = max(1.0 - g.pl.light * 0.018, 0.0);
        f.vignette = 0.24 + 0.45 * danger + 0.18 * g.bars;
        f.focal = if g.pl.gliding != 0 { 0.86 } else { 0.95 } * upright;
        self.sway(f);
        f.time = time;
        f.wind = 1.0 + 0.6 * sin(time * 0.3);
        f.grass = g.reach_of_grass;
        f.mood = g.mood_now;
        f.drain = g.drain;
        f.focus = g.pl.p;
        (f.hush, f.hush_y, f.hush_n, f.hush_d) = (g.hush, g.hush_y, g.hush_n, g.hush_d);
        for w in &g.waves[..g.nwaves] {
            if g.drain >= 1.0 && w.r >= w.p.y {
                continue;
            }
            f.wave(v3(w.p.x, 6.0, w.p.z), w.r, if w.r < w.p.y { 1.0 } else { 0.0 });
        }
        f.fade = if g.fade_white != 0 { v3(1.0, 0.98, 0.94) } else { v3(0.015, 0.012, 0.035) };
        f.fade_by = g.fade;

        let mut more = crate::draw2::Lights { list: [Lamp { p: ZERO, r: 0.0, c: ZERO, clears: 0.0 }; 40], n: 0 };
        let sky_isles = self.level.realm == 0;
        // Beacons, windmills and the great lamp.
        let near = |p: V3, d: f32| (p - f.cam).len() < d;
        let mut lamps: [(f32, Lamp); 24] = [(1e9, Lamp { p: ZERO, r: 0.0, c: ZERO, clears: 0.0 }); 24];
        let mut nl = 0;
        let mut light = |p: V3, r: f32, c: V3, clears: f32, cam: V3| {
            // Keeps the nearest ones.
            let d = max((p - cam).len() - r, 0.0);
            let mut at = nl;
            if nl == 24 {
                at = 0;
                for i in 1..24 {
                    if lamps[i].0 > lamps[at].0 {
                        at = i;
                    }
                }
                if lamps[at].0 < d {
                    return;
                }
            } else {
                nl += 1;
            }
            lamps[at] = (d, Lamp { p, r, c, clears });
        };
        let _ = near;
        let cam = f.cam;
        for (k, b) in BEACON_AT.iter().enumerate() {
            if !sky_isles {
                break;
            }
            let y = land.ground(b[0], b[1], 1e9).map_or(0.0, |g| g.1);
            let group = [grp::BEACON1, grp::BEACON2, grp::BEACON3, grp::BEACON4][k];
            let mut on = (g.beacons >> k & 1) as i32 as f32;
            if k == 1 && g.chapter == 5 && g.sp == sp::SIEGE {
                on = 0.25 + 0.6 * sat(g.sp_t * 0.01);
            }
            if g.chapter == 29 {
                // The night on which every light of the village is put out.
                on *= smooth(0.05, 1.0, g.mood_now.lamp);
            }
            let _ = group;
            let p = v3(b[0], y, b[1]);
            let flick = on * (1.0 + 0.06 * sin(time * 9.0 + k as f32));
            put(f, id::BEACON, M34::at(p), 40000 + k as u32 * 16, flick);
            if on > 0.0 {
                light(p + UP * 4.2, 15.0, WARM * 1.1, 1.0, cam);
                f.sprite(spr::GLOW, p + UP * 4.2, 4.6, 0xffc060, 0.55 * on);
                f.beam(p + UP * 5.0, p + UP * 70.0, 0.9, 2.6, 0xffdf9a, 0.16 * on);
            }
        }
        for (k, m) in MILL_AT.iter().enumerate() {
            if !sky_isles {
                break;
            }
            let y = land.ground(m[0], m[1], 1e9).map_or(0.0, |g| g.1);
            let turn = g.ents.iter().find(|e| e.kind == kind::MILL && e.group == grp::MILL1 + k as u32).map_or(0.3, |e| e.b + 0.3);
            put(f, id::SAILS, M34::yaw(2.5, v3(m[0], y, m[1])).moved(v3(0.0, 7.6, 1.8)).then(&M34::roll(turn)), 40100 + k as u32 * 16, 0.0);
        }
        let flicker = if g.chapter == 1 && g.beacons & 1 != 0 && fract(time * 0.31) < 0.12 { 0.8 } else { 0.0 };
        let tower = max(g.tower, flicker);
        let top = v3(TOWER.x, TOWER_TOP, TOWER.z);
        if sky_isles {
            put(f, id::GREATLAMP, M34::at(top), 40200, tower);
        }
        if tower > 0.01 && sky_isles {
            let far = smooth(12.0, 70.0, (top - cam).len());
            f.sprite(spr::GLOW, top + UP * 3.4, mix(5.0, 16.0, far), 0xffdc8a, mix(0.3, 0.75, far) * tower);
            light(top + UP * 3.4, 40.0, WARM * 1.2, 1.0, cam);
            if g.tower > 0.0 {
                for k in 0..2 {
                    let a = time * 0.35 + k as f32 * PI;
                    f.beam(top + UP * 3.4, top + UP * 3.4 + v3(sin(a), -0.05, cos(a)) * 260.0, 1.6, 17.0, 0xfff0c0, 0.30 * g.tower * mix(0.35, 1.0, far));
                }
            }
        }
        // The steps, unless the tower is far.
        if (top - cam).flat() < 120.0 && sky_isles {
            for s in &self.level.solids[..self.level.ns] {
                if s.tag >= CLIMB && s.state >= 0.0 {
                    let k = s.tag - CLIMB;
                    let shiver = if s.state > 0.0 { v3(sin(time * 60.0), 0.0, cos(time * 51.0)) * (0.05 * s.state) } else { ZERO };
                    put(f, id::STEP, M34::yaw(k as f32, s.p + UP * s.h + shiver).scaled(v3(s.r * 1.03, 1.0, s.r * 1.03)), 41000 + k * 16, 0.0);
                }
            }
        }
        // The old statue in the meadow, and the six in the hall.
        let stone = hex(0x9a9690) | 226 << 24;
        let mut still = actors::Pose { p: ZERO, yaw: 0.0, phase: 0.0, run: 0.0, lean: 0.0, roll: 0.0, squash: 1.0, air: 0.0, glide: 0.0, spin: 0.0, look: 0, open: 1.0, gaze_x: 0.0, gaze_y: 0.0, light: 0.0, reach: 0.0, nod: 0.0, wave: 0.0, beat: 0.0, sit: 0.0, has_leaf: 0, scarf: [ZERO; 6] };
        for k in 0..7 {
            let at = if k == 6 { OLD_STATUE } else { STATUE_AT[k] };
            let y = land.ground(at[0], at[1], 1e9).map_or(0.0, |g| g.1);
            still.p = v3(at[0], y + 0.7, at[1]);
            if (still.p - cam).len() > 46.0 || !sky_isles || k < 6 && (g.chapter == 20 || g.chapter >= 32) {
                continue;
            }
            still.yaw = if k == 6 { -2.3 } else if at[0] < 160.0 { 1.57 } else { -1.57 };
            still.nod = [0.0, 0.18, -0.25, 0.1, 0.3, 0.42, 0.2][k];
            still.reach = [0.0, 0.0, 0.8, 0.0, 0.0, 0.4, 0.0][k];
            // Their lights are in the pocket of the Night.
            still.light = 0.0;
            actors::tori(f, &still, if k == 6 { hex(0x7f9a78) | 220 << 24 } else { stone }, 1 + k as u32);
        }

        for (i, e) in g.ents.iter().enumerate() {
            let slot = i as u32;
            match e.kind {
                kind::NONE => {}
                kind::LANTERN => {
                    // It takes a moment until the shared light arrives.
                    let k = if e.on != 0 { (1.0 + 0.08 * sin(time * 8.0 + i as f32)) * mix(0.35, 1.0, smooth(0.15, 0.55, e.t)) + 0.9 * smooth(0.15, 0.5, e.t) * (1.0 - smooth(0.5, 1.5, e.t)) } else { 0.0 };
                    put(f, id::LANTERN, M34::yaw(i as f32, e.p), 42000 + slot * 16, k);
                    if e.on != 0 {
                        let p = e.p + UP * 1.56;
                        light(p, 7.6 * mix(0.7, 1.0, k), WARM * mix(0.4, 1.0, k), 1.0, cam);
                        f.sprite(spr::GLOW, p, 1.5 * k, 0xffbe58, 0.62);
                    } else if g.has_hint == 1 && (g.hint - e.p).len() < 0.5 {
                        f.sprite(spr::SPARK, e.p + UP * 1.56, 0.5 + 0.15 * sin(time * 4.0), 0xffe9a8, 0.8);
                    }
                }
                kind::SEED if e.on == 0 => {
                    if (e.p - cam).len() < 70.0 {
                        let p = e.p + UP * (0.12 * sin(time * 2.4 + i as f32));
                        put(f, id::SEED, M34::yaw(time * 1.7 + i as f32, p), 42000 + slot * 16, 0.55);
                        f.sprite(spr::GLOW, p, 0.55, 0xffd970, 0.42);
                    }
                }
                kind::SHARD => {
                    let p = e.p + UP * (0.15 * sin(time * 1.6 + i as f32));
                    put(f, id::SHARD, M34::yaw(time * 1.1, p), 42000 + slot * 16, 0.8);
                    f.sprite(spr::GLOW, p, 1.4, 0xff9ae0, 0.5);
                    f.sprite(spr::SPARK, p, 0.8 + 0.2 * sin(time * 5.0), 0xffe0f6, 0.7);
                    f.beam(p, p + UP * 9.0, 0.22, 0.05, 0xff9ae0, 0.30);
                }
                kind::ITEM if e.on == 0 => {
                    let p = e.p + UP * (0.12 * sin(time * 2.0));
                    if e.id == 1 {
                        for k in 0..3 {
                            put(f, id::LEAF, M34::yaw(time * 0.9 + k as f32 * 2.094, p).then(&M34::roll(0.4)).scaled(v3(0.75, 0.75, 0.75)), 42000 + slot * 16 + k * 16, 0.2);
                        }
                    } else if e.id == 2 {
                        put(f, id::BAG, M34::yaw(time * 0.8, p).scaled(v3(1.5, 1.5, 1.5)), 42000 + slot * 16, 0.0);
                    } else if e.id >= 10 {
                        put(f, id::RING, M34::yaw(time * 1.2, p).scaled(v3(0.26, 0.26, 0.5)), 42000 + slot * 16, 0.5);
                    } else {
                        f.sprite(spr::SPARK, p, 1.1, 0xe8ffff, 1.0);
                    }
                    let c = [0, 0xb8ff9a, 0xffd880, 0x9af0ff][(e.id as usize).min(3)];
                    f.sprite(spr::GLOW, p, 1.7, c, 0.6);
                    f.beam(p, p + UP * 14.0, 0.4, 0.1, c, 0.3);
                    light(p, 6.0, unpack(hex(c)) * 0.8, 0.0, cam);
                }
                kind::KID | kind::FOLK => {
                    let elder = e.id == Who::Moram as u32 && e.kind == kind::FOLK;
                    let who = if e.kind == kind::KID { Who::Songi as u32 + e.id } else { e.id };
                    let cap = match who { 4 => 0xff9fb6, 5 => 0xa9714a, 6 => 0x8fa8d8, 40 => 0xa9714a, 14..=17 => [0xe2574c, 0x5a8fd0, 0xf0a63e, 0x6fbf7a][(who - 14) as usize], 20..=30 => [0xe2574c, 0x5a8fd0, 0xf0a63e, 0x6fbf7a][(who & 3) as usize], _ => 0 };
                    let hop = if who == 40 { max(sin(time * 13.0), 0.0) * 1.4 } else if who >= 20 || g.chapter >= 7 && !elder { max(sin(time * 6.0 + e.id as f32 * 1.3), 0.0) * 1.3 } else if e.kind == kind::KID && e.on != 0 { max(sin(time * 7.0), 0.0) } else { 0.15 * sin(time * 2.0 + i as f32) };
                    let me = g.pl.p - e.p;
                    let yaw = if me.len() < 7.0 { atan2(me.x, me.z) } else { e.yaw };
                    actors::folk(f, e.p, yaw, if elder { 1.55 } else if (14..=30).contains(&who) { 1.25 } else { 1.05 }, elder, cap, hop, slot);
                }
                kind::LOOK if e.group == grp::ROOM => {
                    let k = e.id - 50;
                    let m = M34::yaw(1.0 + k as f32 * 1.05 + PI, e.p);
                    match k {
                        0 => {
                            for q in 0..3 {
                                put(f, id::PLANK, m.moved(v3(q as f32 * 0.9 - 0.9, 0.35, 0.0)).then(&M34::yaw(PI * 0.5, ZERO)).scaled(v3(0.6, 1.5, 1.5)), 42000 + slot * 16 + q * 16, 0.0);
                            }
                        }
                        1 => {
                            put(f, id::FENCE, m.scaled(v3(0.8, 2.0, 1.0)), 42000 + slot * 16, 0.0);
                        }
                        2 => {
                            put(f, id::BOX, m, 42000 + slot * 16, 0.0);
                            put(f, id::CAP, m.moved(v3(0.0, 0.9, 0.0)), 42000 + slot * 16 + 16, 0.0);
                        }
                        3 => {
                            put(f, id::SIGN, m.scaled(v3(1.6, 1.3, 1.0)), 42000 + slot * 16, 0.0);
                        }
                        _ => {
                            put(f, id::BOX, m.scaled(v3(0.8, 0.6, 0.8)), 42000 + slot * 16, 0.0);
                            put(f, id::FOX_MASK, m.moved(v3(0.0, 0.72, 0.0)).then(&M34::pitch(-1.1)), 42000 + slot * 16 + 16, 0.0);
                        }
                    }
                    if e.on == 0 {
                        f.sprite(spr::SPARK, e.p + UP * 1.7, 0.55 + 0.12 * sin(time * 4.0), 0xfff0c0, 0.9);
                        f.beam(e.p + UP * 1.7, e.p + UP * 6.0, 0.14, 0.04, 0xffe0a0, 0.35);
                    }
                }
                kind::LOOK if matches!(e.group, grp::LETTERS | grp::DELIVER | grp::FAREWELL) => {
                    let me = g.pl.p - e.p;
                    let yaw = if me.len() < 9.0 { atan2(me.x, me.z) } else { e.yaw };
                    let cap = match e.id { 4 => 0xff9fb6, 5 => 0xa9714a, 6 => 0x8fa8d8, 14 => 0xe2574c, 15 => 0x5a8fd0, 16 => 0xf0a63e, _ => 0x6fbf7a };
                    let sad = e.group == grp::FAREWELL;
                    actors::folk(f, e.p, yaw, if e.id == 3 { 1.55 } else if e.id > 9 { 1.25 } else { 1.05 }, e.id == 3, if e.id == 3 { 0 } else { cap }, if sad { 0.1 * sin(time * 1.6 + i as f32) } else { max(sin(time * 5.0 + i as f32), 0.0) }, slot);
                    if e.on == 0 && !sad {
                        put(f, id::LETTER, M34::yaw(time * 1.4, e.p + UP * (1.9 + 0.1 * sin(time * 3.0))), 42000 + slot * 16, 0.3);
                    }
                }
                kind::SHADE if e.state != 9 => {
                    actors::shade(f, e.p, e.yaw, time, if e.b > 0.0 { 0.85 } else { 1.0 }, if e.state == 1 { 1.0 } else { 0.0 }, slot, g.unseen != 0);
                    if g.pl.dim < 0.5 && g.chapter == 4 && e.b == 0.0 && e.state == 0 && (e.p - g.pl.p).len() < 16.0 {
                        // Shows how far it sees.
                        for k in 0..18 {
                            let a = k as f32 / 18.0 * TAU + time * 0.2;
                            let q = e.p + v3(sin(a), 0.0, cos(a)) * 9.5;
                            let y = land.ground(q.x, q.z, 1e9).map_or(-99.0, |g| g.1);
                            f.sprite(spr::GLOW, v3(q.x, y + 0.15, q.z), 0.28, 0xff6a9a, 0.6);
                        }
                    }
                }
                kind::RING if e.on == 0 && e.group == grp::NOTES => {
                    let next = e.id == g.sp_n;
                    let c = NOTE_COLOR[LULLABY[e.id as usize % 5] as usize];
                    let p = e.p + UP * (0.3 * sin(time * 2.0 + i as f32));
                    f.sprite(spr::NOTE, p, if next { 1.5 } else { 1.0 }, c, if next { 1.0 } else { 0.5 });
                    f.sprite(spr::GLOW, p, if next { 3.2 } else { 2.0 }, c, if next { 0.55 } else { 0.2 });
                }
                kind::RING if e.on == 0 => {
                    let next = e.id == g.sp_n;
                    let s = if next { 1.0 + 0.05 * sin(time * 6.0) } else { 0.9 };
                    put(f, id::RING, M34::yaw(e.yaw, e.p).scaled(v3(s, s, s)), 42000 + slot * 16, if next { 1.1 } else { 0.25 });
                    f.sprite(spr::GLOW, e.p, if next { 3.6 } else { 2.2 }, 0xffd970, if next { 0.42 } else { 0.16 });
                }
                kind::MIRROR => {
                    put(f, id::MIRROR, M34::yaw(e.yaw, e.p), 42000 + slot * 16, 0.4);
                }
                kind::SOURCE => {
                    put(f, id::SOURCE, M34::at(e.p), 42000 + slot * 16, 1.1);
                    f.sprite(spr::GLOW, e.p + UP * 1.7, 1.8, 0xffe28a, 0.7);
                    light(e.p + UP * 1.7, 8.0, WARM, 0.0, cam);
                    let (way, n, done) = way;
                    for k in 1..n {
                        f.beam(way[k - 1], way[k], 0.16, if k == n - 1 && !done { 0.02 } else { 0.16 }, 0xfff0b0, 0.95);
                        f.beam(way[k - 1], way[k], 0.42, 0.42, 0xffc860, 0.30);
                        f.sprite(spr::SPARK, way[k], 0.7, 0xfff6d0, 0.8);
                    }
                }
                kind::TARGET => {
                    put(f, id::TARGET, M34::at(e.p), 42000 + slot * 16, if e.on != 0 { 1.6 } else { 0.1 });
                    if e.on != 0 {
                        f.sprite(spr::GLOW, e.p + UP * 1.8, 2.6, 0x8feaff, 0.7);
                    }
                }
                kind::CHIME => {
                    let i = put(f, id::CHIME, M34::at(e.p), 42000 + slot * 16, 0.25 + e.t * 1.2);
                    let c = NOTE_COLOR[e.id as usize % 5];
                    f.insts[i].tint = hex(c) | 235 << 24;
                    f.sprite(spr::GLOW, e.p + UP * 1.1, 1.0 + e.t, c, 0.35 + 0.5 * e.t);
                    if e.t > 0.05 {
                        light(e.p + UP * 1.2, 7.0 * e.t + 1.0, unpack(hex(c)), 0.6, cam);
                    }
                }
                kind::TEAR if e.on == 0 => {
                    let s = 0.62 + 0.05 * sin(time * 7.0 + i as f32) - 0.16 * e.a + 0.3 * e.t;
                    put(f, id::HEART, M34::yaw(time * 1.3 + i as f32, e.p).scaled(v3(s, s, s)), 42000 + slot * 16, 0.05);
                    f.sprite(spr::GLOW, e.p, 1.7, 0xc45ae8, 0.65);
                    f.sprite(spr::EYES, e.p + (cam - e.p).norm() * 0.6, 0.4, 0xffd8ff, 0.9);
                }
                _ => {}
            }
        }

        // The people of the story.
        let hidden = matches!(g.sp, sp::CREDITS | sp::ROLL | sp::LINK) || g.sp == sp::DREAM || g.sp == sp::SEND;
        if !hidden {
            actors::tori(f, &g.pose, 0, 0);
        }
        let bulb = g.pl.p + UP * 1.75;
        let flash = g.pl.pulse;
        if !hidden {
            light(bulb, if g.sp == sp::LASTLIGHT { 1.0 - g.sp_a } else if g.lights & 64 != 0 || g.lights == 255 { 0.0 } else { 1.0 } * mix(6.8, 3.0, g.pl.dim) * mix(0.55, 1.0, g.pl.light * 0.01) + flash * 5.0, WARM * (0.62 + 0.5 * flash), 0.92, cam);
        }
        if flash > 0.0 {
            let r = (1.0 - flash) * 7.5;
            for k in 0..40 {
                let a = k as f32 / 40.0 * TAU;
                f.sprite(spr::GLOW, g.pl.p + v3(sin(a) * r, 0.35, cos(a) * r), 0.95, 0xbff2ff, 0.55 * flash);
            }
        }
        // Nor does the cloud fill the picture when the camera passes through it.
        if g.mongi != 0 && !hidden && g.sp != sp::FALL && (g.mongi >= 2 || (cam - g.mongi_p).len() > 1.15) {
            let gray = if g.mongi == 3 { 1.0 } else if g.mongi == 2 { sat(g.step_t * 0.4) } else { 0.0 };
            let size = match g.mongi { 2 => 3.2, 3 => 0.62, _ => 1.0 };
            let d = if g.mongi == 1 { g.pl.p - g.mongi_p } else { v3(sin(g.pl.yaw), 0.0, cos(g.pl.yaw)) };
            let yaw = if g.locked != 0 && g.mongi == 1 { atan2(cam.x - g.mongi_p.x, cam.z - g.mongi_p.z) * 0.6 + atan2(d.x, d.z) * 0.4 } else if g.mongi == 1 { atan2(d.x, d.z) } else { g.pl.yaw };
            let yaw = if g.locked != 0 && g.mongi == 1 { atan2(cam.x - g.mongi_p.x, cam.z - g.mongi_p.z) } else { yaw };
            actors::mongi(f, g.mongi_p, yaw, time, gray, size);
        }
        if self.level.realm == 4 {
            // Jellyfish at both sides of the robot, never between it and the camera.
            let right = (g.pl.p - cam).cross(UP).flat_dir();
            for k in 0..(g.crew as usize).min(5) {
                let i = 3 + k * 2;
                let s = if k % 2 == 0 { -1.0 } else { 1.0 };
                let wide = 1.45 + 0.42 * k as f32 + 0.15 * sin(time * 0.9 + k as f32 * 2.0);
                let p = g.steps[i] + right * (s * wide) + UP * (1.35 + 0.34 * sin(time * 1.1 + k as f32 * 1.9) + 0.12 * k as f32);
                if (p - cam).len() < 3.0 {
                    continue;
                }
                let puff = 1.0 + 0.16 * sin(time * 3.0 + k as f32 * 1.3);
                let size = 0.46 - 0.035 * k as f32;
                crate::draw2::add(f, id::JELLY, M34::yaw(time * 0.3 + k as f32, p).scaled(v3(puff * size, (2.0 - puff) * size, puff * size)), 46400 + k as u32 * 32, 0.0, hex([0x9ad8ff, 0xffb4d8, 0xc8b4ff, 0xa8ffd8, 0xffe0a0][k]) | 150 << 24);
                f.sprite(spr::GLOW, p, 1.1, [0x8fd0ff, 0xff9ccc, 0xb8a0ff, 0x90f0c8, 0xffd890][k], 0.28);
            }
            if g.crew > 0 {
                light(g.pl.p + UP * 1.8, 8.0, v3(0.35, 0.85, 1.0), 0.45, cam);
            }
        }
        if self.level.realm == 2 {
            // Chicks in a row, who run on foot and beat their wings all the same.
            for k in 0..g.crew.min(6) {
                let i = (3 + k as usize * 2).min(38);
                let (p, q) = (g.steps[i], g.steps[i - 1]);
                let d = q - p;
                let quick = sat(g.pl.v.flat() / 4.0);
                let hop = quick * abs(sin(time * 13.0 + k as f32 * 1.1));
                let side = v3(d.z, 0.0, -d.x).flat_dir() * (0.28 * if k % 2 == 0 { 1.0 } else { -1.0 });
                self.chick(f, p + side + UP * (0.20 * hop), if d.flat() > 0.05 { atan2(d.x, d.z) } else { g.pl.yaw }, 0.5 * quick, 8 + k, time, 1.75);
            }
        }
        if self.level.realm == 9 {
            // Fireflies that circle the bulb on the robot's cap.
            for k in 0..g.crew.min(6) {
                let a = k as f32 * 1.047 + time * (1.3 + 0.12 * k as f32);
                let p = g.pl.p + v3(sin(a) * (0.95 + 0.12 * sin(time * 1.7 + k as f32)), 1.35 + 0.34 * sin(time * 1.9 + k as f32 * 2.1), cos(a) * 0.95);
                crate::draw2::add(f, id::BULB, M34::yaw(a, p).scaled(v3(0.42, 0.42, 0.42)), 46400 + k * 32, 1.0, 0);
                f.sprite(spr::GLOW, p + UP * 0.05, 0.85 + 0.2 * sin(time * 6.0 + k as f32 * 1.7), 0xe8ff8a, 0.75);
            }
        }
        if self.level.realm == 8 && !hidden && matches!(g.sp, 0 | sp::SNORE) {
            // The three drowsies, on tiptoe behind.
            let back = v3(sin(g.pl.yaw), 0.0, cos(g.pl.yaw));
            let side = v3(back.z, 0.0, -back.x);
            for k in 0..(g.crew as usize).min(3) {
                // To the left of the robot, since the little one is at its right.
                let i = 2 + k * 2;
                let far = (g.steps[i] - g.pl.p).flat();
                let w = side * -(1.0 + 0.62 * k as f32);
                let p = mix3(g.pl.p - back * (0.2 + 0.5 * k as f32), g.steps[i], smooth(0.5, 1.4, far)) + w;
                // On the ground where there is some, else as high as the robot was.
                let y = self.land.ground(p.x, p.z, g.pl.p.y + 1.0).map_or(g.steps[i].y, |q| if abs(q.1 - g.steps[i].y) < 1.4 { q.1 } else { g.steps[i].y });
                let quick = sat(g.pl.v.flat() / 4.0);
                let d = g.pl.p - p;
                let hop = quick * abs(sin(time * 8.0 + k as f32 * 1.3));
                crate::draw3::person3(f, g, Who::Blink as u32 + k as u32, v3(p.x, y, p.z), atan2(d.x, d.z), 46400 + k as u32 * 64, hop, false);
            }
        }
        for k in 0..(if self.level.realm == 1 { g.crew as usize } else { 0 }).min(4) {
            // Penguins: they waddle, and on ice they lie down and slide.
            let i = (k + 1) * 4;
            let (p, q) = (g.steps[i], g.steps[i - 2]);
            let d = q - p;
            let quick = sat((g.pl.v.flat() - 1.0) / 5.0);
            let slides = if g.on_ice != 0 { quick } else { 0.0 };
            let beat = sin(time * 11.0 + k as f32 * 1.7);
            let yaw = if d.flat() > 0.05 { atan2(d.x, d.z) } else { g.pl.yaw };
            let size = 0.62 - 0.05 * k as f32;
            let m = M34::yaw(yaw, p + UP * (0.09 * quick * (1.0 - slides) * abs(beat) + 0.24 * slides)).then(&M34::pitch(1.30 * slides)).then(&M34::roll(0.20 * quick * (1.0 - slides) * beat)).scaled(v3(size, size, size));
            put(f, id::PENGUIN, m, 46400 + k as u32 * 32, 0.0);
            f.ball(p + UP * 0.35, 0.30);
        }
        if g.pal != 0 && !hidden {
            let warm = if g.pal >= 2 { 1.0 } else { 0.0 };
            actors::kkami(f, g.pal_p, g.pal_yaw, time, warm, g.pal_run, 0);
            if g.pal == 1 {
                hold(f, g.pal_p, g.pal_yaw, time, 3);
            } else {
                light(g.pal_p + UP * 0.6, 3.4, WARM * 0.55, 0.3, cam);
            }
        }
        if g.girl != 0 {
            actors::girl(f, g.girl_p, g.girl_yaw, time, g.girl_mask != 0, 0.0);
            f.sprite(spr::GLOW, g.girl_p + UP, 2.2, 0x8fa8ff, 0.18);
        }
        if g.whale != 0 {
            actors::whale(f, g.whale_p, g.whale_yaw, time, g.whale_roll, if g.whale == 2 { 1.8 } else { 1.0 });
        }

        match g.sp {
            sp::DREAM => {
                for k in 0..5 {
                    let c = NOTE_COLOR[LULLABY[k] as usize];
                    let v = g.sp_x[k];
                    let p = cam + fwd * 6.0 + f.right * ((k as f32 - 2.0) * 1.35) + f.up * (LULLABY[k] as f32 * 0.42 - 0.9 + 0.12 * sin(time * 1.6 + k as f32));
                    f.sprite(spr::NOTE, p, 0.42 + 0.22 * v, c, 0.22 + 0.78 * v);
                    f.sprite(spr::GLOW, p, 0.7 + 1.1 * v, c, 0.10 + 0.75 * v);
                }
            }
            sp::WHALE => {
                let m = M34::yaw(g.whale_yaw, g.whale_p);
                for n in 0..HANDS {
                    let z = (hand_time(n) - g.sp_t) * 13.0;
                    if !(-14.0..62.0).contains(&z) {
                        continue;
                    }
                    for lane in 0..3 {
                        let x = lane as f32 - 1.0;
                        let p = m.point(v3(x * 1.55, 2.2, 0.6 + z));
                        if x == WHALE_FREE[n] {
                            if g.sp_x[n] == 0.0 {
                                f.sprite(spr::GLOW, p + UP * 1.6, 0.9, 0xffd970, 0.7);
                                f.sprite(spr::SPARK, p + UP * 1.6, 0.6, 0xfff0b0, 0.9);
                            }
                            continue;
                        }
                        let rise = smooth(58.0, 40.0, z);
                        let s = 1.0 + 0.1 * sin(time * 6.0 + n as f32 + x);
                        put(f, id::SHADE, M34::yaw(x + time, p - UP * (7.0 * (1.0 - rise) + 2.0)).scaled(v3(1.15 * s, 3.4, 1.15 * s)), 45000 + (n as u32 * 3 + lane) * 16, 0.0);
                        f.sprite(spr::GLOW, p + UP * 2.0, 1.8, 0xb04ad8, 0.35 * rise);
                    }
                }
            }
            sp::HEART => {
                for k in 0..3 {
                    let r = g.sp_x[k];
                    if g.sp_k < 3 && r > 0.0 {
                        for q in 0..56 {
                            let a = q as f32 / 56.0 * TAU + k as f32;
                            let p = top + v3(sin(a) * r, 0.25, cos(a) * r);
                            f.sprite(spr::GLOW, p, 0.62, 0xd05af0, 0.75);
                            if q % 2 == 0 {
                                f.sprite(spr::WISP, p + UP * 0.25, 0.8, 0x1a0a30, 0.8);
                            }
                        }
                    }
                }
                if g.sp_k == 1 || g.sp_k == 2 {
                    for k in 0..5 {
                        let o = 4 + k * 3;
                        let t = g.sp_x[o + 2];
                        if t > 0.0 {
                            let p = v3(g.sp_x[o], TOWER_TOP + 0.12, g.sp_x[o + 1]);
                            for q in 0..14 {
                                let a = q as f32 / 14.0 * TAU + time * 2.0;
                                f.sprite(spr::GLOW, p + v3(sin(a), 0.0, cos(a)) * 1.3, 0.26, 0xff5a8a, 0.9);
                            }
                            f.beam(p + UP * (t * 9.0), p + UP * (t * 9.0 + 3.0), 0.7, 0.1, 0xb06aff, 0.8);
                        }
                    }
                }
            }
            sp::SEND => {
                for (k, (_, x, z)) in LANTERNS.iter().enumerate() {
                    let y = land.ground(*x, *z, 1e9).map_or(0.0, |g| g.1) + 1.6;
                    let from = v3(*x, y, *z);
                    let t = sat((g.sp_t - 1.6 - k as f32 * 0.36) * 0.34);
                    if t <= 0.0 {
                        continue;
                    }
                    f.sprite(spr::GLOW, from, 3.0, 0xffc860, 0.8);
                    let at = |t: f32| mix3(from, top + UP * 3.4, t) + UP * (sin(t * PI) * 26.0);
                    let mut last = at(0.0);
                    for q in 1..13 {
                        let s = min(q as f32 / 12.0, t);
                        let p = at(s);
                        f.ribbon(last, p, 0.42, 0.42, 0xffd98a, 0.42);
                        last = p;
                        if s >= t {
                            break;
                        }
                    }
                    f.sprite(spr::SPARK, last, 3.2, 0xfff2c8, 1.0);
                }
            }
            _ => {}
        }
        if g.chapter == 6 && matches!(g.sp, sp::CLIMB | sp::HEART) || g.chapter == 6 && g.step_t < 3.0 && g.sp == 0 && g.girl == 0 && g.pl.p.y > 50.0 {
            let calm = g.sp == sp::HEART && g.sp_k == 3;
            let s = if calm { 2.0 } else { 2.9 } + 0.25 * sin(time * 2.4);
            let p = top + UP * (11.6 + 0.6 * sin(time * 0.9));
            put(f, id::HEART, M34::yaw(time * 0.4, p).scaled(v3(s, s, s)), 47000, 0.02);
            f.sprite(spr::GLOW, p, 7.0, 0x8a3ac0, 0.55);
            f.sprite(spr::EYES, p + (cam - p).norm() * (s + 0.2), 1.7, if calm { 0xbfe0ff } else { 0xffb8d8 }, 1.0);
            for k in 0..14 {
                let a = time * 0.7 + k as f32 * 0.45;
                f.sprite(spr::WISP, p + v3(sin(a) * 3.8, sin(a * 1.7) * 2.2, cos(a) * 3.8), 2.4, 0x140a24, 0.7);
            }
        }

        self.emit2(f, &mut more);
        self.show_effects(f, &mut more);
        for l in &more.list[..more.n] {
            light(l.p, l.r, l.c, l.clears, cam);
        }
        for p in &g.parts {
            if p.life > 0.0 {
                let t = p.life / p.full;
                if p.kind >= spr::STREAK || matches!(p.kind, spr::STAR | spr::SMOKE) {
                    World::spark(f, p, time);
                    continue;
                }
                let i = f.sprite(p.kind, p.p, p.size * if p.kind == spr::PUFF { 2.0 - t } else { 0.5 + 0.5 * t }, p.c, if p.kind == spr::PUFF { 0.6 * t } else { min(t * 2.0, 1.0) });
                f.sprites[i].spin = p.spin;
            }
        }
        // What drifts in the air: petals by day, fireflies at night, soot in the Hush.
        let night = f.mood.stars > 0.5;
        let dark = g.hush > 0.02 || f.mood.haze > 0.005;
        let n = if hidden && g.sp == sp::DREAM || !sky_isles { 0 } else { 56 };
        for k in 0..n {
            let h = hash2(k, 77);
            let (a, b, c) = (unit(h), unit(h.wrapping_mul(0x9E3779B1)), unit(h.wrapping_mul(0x85EBCA77)));
            let size = 26.0;
            let drift = v3(time * (0.7 + a) + sin(time * 0.6 + b * 9.0), if night || dark { 0.3 * sin(time * 0.5 + a * 9.0) + if dark { time * 0.6 } else { 0.0 } } else { -time * (0.45 + 0.4 * b) }, time * 0.35 + cos(time * 0.5 + c * 9.0));
            let q = v3(a * size, b * 13.0, c * size) + drift;
            let wrap = |v: f32, s: f32| (fract(v / s) - 0.5) * s;
            let p = cam + v3(wrap(q.x - cam.x, size), wrap(q.y - cam.y, 13.0), wrap(q.z - cam.z, size));
            if dark {
                f.sprite(spr::WISP, p, 0.16 + 0.14 * a, 0x1a1030, 0.8);
            } else if night {
                let glow = max(sin(time * (1.0 + a) + b * 20.0), 0.0);
                f.sprite(spr::GLOW, p, 0.17, if g.chapter == 4 { 0x8ff6e8 } else { 0xd8ff8a }, glow);
            } else {
                let i = f.sprite(spr::PETAL, p, 0.085, if g.chapter == 3 { 0xf4ffe0 } else if k % 3 == 0 { 0xffffff } else { 0xffc2d4 }, 0.95);
                f.sprites[i].spin = time * (1.0 + b * 2.0) + c * 9.0;
            }
        }

        // The nearest lamps win.
        for _ in 0..MAX_LAMPS {
            let mut at = 24;
            for i in 0..nl {
                if lamps[i].0 < 1e8 && (at == 24 || lamps[i].0 < lamps[at].0) {
                    at = i;
                }
            }
            if at == 24 || lamps[at].0 > 130.0 {
                break;
            }
            let l = lamps[at].1;
            f.lamp(l.p, l.r, l.c, l.clears);
            lamps[at].0 = 1e9;
        }
    }

    /// Numbers for the page.
    pub fn report(&mut self) {
        let f = &self.frame;
        let g = &mut self.game;
        let h = &mut g.hud;
        h[0] = g.pl.light;
        h[1] = g.seeds as i32 as f32;
        h[2] = g.shards.count_ones() as i32 as f32;
        h[4] = if g.down_t > 0.0 { 1.0 } else { max(1.0 - g.pl.light * 0.02, 0.0) };
        h[5] = g.bars;
        h[6] = g.powers as i32 as f32;
        h[9] = g.music as i32 as f32;
        let to = g.hint + UP * 1.9 - f.cam;
        let z = to.dot(f.fwd);
        let k = f.focal * 2.0 / max(abs(z), 0.1);
        h[10] = to.dot(f.right) * k;
        h[11] = to.dot(f.up) * k;
        h[12] = g.has_hint as i32 as f32;
        h[13] = (g.hint - g.pl.p).len();
        h[14] = g.chapter as i32 as f32;
        h[15] = if z > 0.0 { 1.0 } else { -1.0 };
        h[16] = if g.line_auto > 0.0 { 1.0 } else { 0.0 };
        h[17] = g.line_who as i32 as f32;
        h[19] = if g.pl.gliding != 0 { 1.0 } else { sat(g.pl.v.len() * 0.05) };
        h[20] = g.pl.pulse_wait;
        h[21] = g.shards as i32 as f32;
        h[22] = g.save_rev as i32 as f32;
        h[23] = g.locked as i32 as f32;
        h[24] = g.pc as i32 as f32;
        h[26] = g.pl.dim;
        h[27] = g.played;
        h[28] = g.sp as i32 as f32;
        h[29] = g.sp_k as i32 as f32;
        h[30] = g.fade;
        h[31] = g.fails as i32 as f32;
        (h[32], h[33], h[34]) = (g.pl.p.x, g.pl.p.y, g.pl.p.z);
        (h[35], h[36], h[37]) = (g.hint.x, g.hint.y, g.hint.z);
        h[38] = g.pl.grounded as i32 as f32;
        h[39] = g.cam_yaw;
        h[40] = g.sp_a;
        h[41] = g.sp_t;
        h[42] = g.sp_b;
        h[43] = g.pl.v.y;
        h[44] = g.pl.wet as i32 as f32;
        h[45] = g.down_t;
        h[46] = g.pl.on_tag as i32 as f32;
        h[47] = g.hush_y;
        h[48] = g.want as i32 as f32;
        h[49] = g.tip as i32 as f32;
        h[50] = self.level.realm as i32 as f32;
        h[51] = g.nameless as i32 as f32;
        h[52] = (g.swim == 1) as i32 as f32;
        h[53] = g.pets as i32 as f32;
        h[54] = g.garden as i32 as f32;
        // Numbers of the page hold only 24 bits.
        h[21] = (g.shards & 0xffffff) as i32 as f32;
        h[55] = (g.shards >> 24) as i32 as f32;
        h[56] = g.ambience as i32 as f32;
        h[57] = g.rumble;
        h[58] = g.resting as i32 as f32;
        h[59] = 32.0;
        h[60] = if g.line_auto <= 0.0 && g.texts[ui::LINE].len > 0 { 1.0 } else { 0.0 };
        // Where one plays in front of a camera that stands still, what to do and how much is left stay on the screen.
        let shown = g.locked == 0 && matches!(g.sp, sp::SLIDE | sp::MAILTRAIN | sp::PARASOL | sp::CLAW | sp::BAKE | sp::FORGE | sp::COUNT);
        h[61] = if g.cine != 0 && !shown || matches!(g.sp, sp::SONG | sp::LASTLIGHT | sp::DRIFT | sp::DAWN) { 1.0 } else { 0.0 };
    }
}
use crate::scenes::{HANDS, WHALE_SAFE as WHALE_FREE, hand_time};

/// The glowing pieces that a small shade hugs.
pub fn hold(f: &mut Frame, p: V3, yaw: f32, time: f32, n: u32) {
    let m = M34::yaw(yaw, p);
    for k in 0..n {
        let a = k as f32 * 2.1 + time * 1.4;
        let q = m.point(v3(0.16 * (k as f32 - (n as f32 - 1.0) * 0.5), 0.50 + 0.03 * sin(a), 0.40));
        let i = f.add(id::GEM_SMALL, M34::yaw(a, q - UP * 0.10).scaled(v3(0.30, 0.30, 0.30)), 45600 + k * 16);
        f.insts[i].glow = 1.2;
        f.sprite(spr::GLOW, q, 0.60, 0x9af0ff, 0.55);
    }
}
