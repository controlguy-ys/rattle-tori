//! A small robot in another world: the renderer and the game, in Rattle.
//!
//! The functions named `api_` are what the page calls. Everything lives in one block of memory,
//! `World`, that starts as zeros. One worker builds the still part of it, and the page copies that
//! part to the others. Then the page's own copy runs the game, and each worker draws some rows.

mod actors;
mod bvh;
mod cloud;
mod draw;
mod draw2;
mod draw3;
mod draw4;
mod draw5;
mod folk3;
mod frame;
mod game;
mod heroes;
mod gpu;
mod level;
mod math;
mod mesh;
mod models;
mod models2;
mod models3;
mod play2;
mod play3;
mod play4;
mod play5;
mod play6;
mod play7;
mod props7;
mod raster;
mod realm;
mod realm3;
mod ride;
mod rt;
mod scenes;
mod shade;
mod sky;
mod stage;
mod story;
mod story2;
mod story3;
mod story4;
mod terrain;
mod things3;
mod things;
mod vfx;

use frame::*;
use game::*;
use level::*;
use math::*;
use mesh::Meshes;
use models::id;
use raster::*;
use shade::*;
use sky::*;
use stage::in_the_way;
use terrain::*;

#[repr(C)]
pub struct World {
    pub game: Game,
    pub frame: Frame,
    /// What the ray tracer needs anew for every picture.
    pub live: stage::Live,
    // The still part begins here.
    pub meshes: Meshes,
    pub land: Terrain,
    pub level: Level,
    pub paint: Paint,
    pub shadow: Shadow,
    pub woods: bvh::Woods,
    pub garden: stage::Garden,
    // And ends here. Clouds that the graphics card carves into its own copy of the world.
    pub dream: cloud::Dream,
    pub easel: Easel,
    pub bufs: Buffers,
    pub sorter: bvh::Sorter,
}

#[inline(never)]
pub fn api_size() -> usize {
    std::mem::size_of::<World>()
}

/// Builds the still part in steps, so that a page can show how far it is. Gives 0 when done.
#[inline(never)]
pub fn api_build(w: &mut World, step: u32, realm: u32) -> u32 {
    match step {
        0 => {
            if w.meshes.nm == 0 {
                models::build(&mut w.meshes);
                paint_noise(&mut w.paint);
            }
            w.land.reset();
            realm::lay(realm, &mut w.land, &mut w.level);
        }
        1 => {
            for i in 0..w.land.count {
                w.land.build(i);
            }
        }
        2 => {}
        // The garden of light hangs in the sky of the isles.
        3 => paint_sky(&mut w.paint, &mut w.easel, realm),
        4 => paint_sea(&mut w.paint, &mut w.easel, realm),
        5 => shadows(w),
        _ => {
            let World { frame, meshes, land, level, paint, shadow, woods, sorter, garden, live, .. } = w;
            if woods.mesh_nodes == 0 {
                woods.meshes(sorter, meshes);
                garden.leaves(meshes);
            }
            woods.world(sorter, land, level);
            live.themes = themes();
            let scene = Scene { f: frame, land, paint, shadow, statics: &[], axis_r: ZERO, axis_u: ZERO, themes: &live.themes, discs: &[], lamps: &[], dream: None };
            garden.grow(&scene, land);
            return 0;
        }
    }
    step + 1
}

fn shadows(w: &mut World) {
    let World { meshes, land, level, shadow, .. } = w;
    shadow.clear();
    for c in &land.chunks[..land.nc] {
        if c.lod == 0 {
            for t in land.index[c.i0 as usize..(c.i0 + c.ni) as usize].chunks_exact(3) {
                shadow.fill(land.verts[t[0] as usize].p, land.verts[t[1] as usize].p, land.verts[t[2] as usize].p);
            }
        }
    }
    let mut cast = |mesh: usize, at: &M34| {
        let m = meshes.mesh[mesh];
        for t in meshes.index[m.i0 as usize..(m.i0 + m.ni) as usize].chunks_exact(3) {
            let p = |k: usize| at.point(meshes.verts[t[k] as usize].p);
            shadow.fill(p(0), p(1), p(2));
        }
    };
    for it in &level.props[..level.np] {
        if it.mesh == id::POND as u32 || it.mesh == id::ICE_SHEET as u32 {
            continue;
        }
        cast(it.mesh as usize, &it.m);
    }
    if level.realm != 0 {
        return;
    }
    // What is drawn with the actors but stands still.
    for b in BEACON_AT {
        cast(id::BEACON, &M34::at(v3(b[0], land.ground(b[0], b[1], 1e9).map_or(0.0, |g| g.1), b[1])));
    }
    cast(id::GREATLAMP, &M34::at(v3(TOWER.x, TOWER_TOP, TOWER.z)));
}

/// Asks for rounder models, before the first world is built.
#[inline(never)]
pub fn api_fine(w: &mut World, on: u32) {
    w.meshes.fine = on;
}

/// Where the still part starts, and how long it is.
#[inline(never)]
pub fn api_still(w: &mut World, what: u32) -> usize {
    let a = &raw const w.meshes as usize;
    let b = &raw const w.dream as usize;
    if what == 0 { a } else { b - a }
}
#[inline(never)]
pub fn api_frame(w: &mut World, what: u32) -> usize {
    if what == 0 { &raw const w.frame as usize } else { std::mem::size_of::<Frame>() }
}
#[inline(never)]
pub fn api_game(w: &mut World, what: u32) -> usize {
    match what {
        0 => &raw const w.game.texts as usize,
        1 => &raw const w.game.hud as usize,
        2 => &raw const w.game.sounds as usize,
        _ => w.game.nsounds as usize,
    }
}

/// The world in which a chapter starts.
#[inline(never)]
pub fn api_realm(_w: &mut World, chapter: u32) -> u32 {
    realm::of_chapter(chapter)
}

#[inline(never)]
pub fn api_start(w: &mut World, chapter: u32, shards: u32, grass: u32, seed: u32, pets: u32, garden: u32) {
    w.game.rng = Rng::new(seed);
    w.game.reach_of_grass = grass as i32 as f32;
    w.start(chapter, shards, pets, garden);
}
/// Puts a page of the journal where the page can read it: the text of a scrap of memory, a creature's name, or what
/// one knows about it.
#[inline(never)]
pub fn api_page(w: &mut World, kind: u32, i: u32) {
    let s = match kind { 0 => story::shard_text(i), 1 => story3::PETS[i as usize & 15].0, _ => story3::PETS[i as usize & 15].1 };
    w.text(ui::PAGE, s);
}
/// Helps that the player chose, as bits: see `Game::assist`.
#[inline(never)]
pub fn api_assist(w: &mut World, bits: u32) {
    w.game.assist = bits;
}
/// How wide the picture is for its height, in thousandths.
#[inline(never)]
pub fn api_shape(w: &mut World, wide: u32) {
    w.game.narrow = wide as i32 as f32 * 0.001;
}

/// One step of the game. Sticks and turns come in thousandths, time in microseconds.
#[inline(never)]
pub fn api_step(w: &mut World, dt: u32, mx: i32, mz: i32, held: u32, down: u32, look_x: i32, look_y: i32) {
    let k = 0.001;
    let g = &mut w.game;
    g.dt = min(dt as i32 as f32 * 1e-6, 0.05);
    g.played += g.dt;
    if g.slow_t > 0.0 {
        g.slow_t -= g.dt;
        g.dt *= g.slow;
    }
    g.time += g.dt;
    (g.mx, g.mz, g.held, g.down) = (mx as f32 * k, mz as f32 * k, held, down);
    g.nsounds = 0;
    g.had_hint = g.has_hint;
    g.has_hint = 0;
    w.weather();
    let riding = matches!(w.game.sp, story::sp::FALL | story::sp::WHALE | story::sp::CREDITS | story::sp::DASH | story::sp::DRIFT | story::sp::FORGE | story::sp::SONG | story::sp::COUNT | story::sp::DAWN | story::sp::STAGE | story::sp::MAILTRAIN | story::sp::PARASOL | story::sp::CLAW | story::sp::BAKE);
    if !riding {
        w.move_player();
    }
    w.keep_light();
    w.run_story();
    w.interact();
    w.pulse();
    w.update_things();
    w.rules();
    w.friend();
    w.animate();
    w.partner();
    w.pal();
    w.whispers();
    w.trail();
    if !matches!(w.game.sp, story::sp::WHALE | story::sp::DASH) {
        w.follow(look_x as f32 * k, look_y as f32 * k);
    }
    w.effects();
    w.emit();
    w.report();
}

impl World {
    /// The cloud friend floats ahead, on the side where the way goes on.
    fn friend(&mut self) {
        let g = &mut self.game;
        let side = |a: f32| v3(sin(a), 0.0, cos(a));
        let to = match g.mongi {
            1 if g.resting != 0 && g.rest_t > 3.0 => g.pl.p + UP * 1.72,
            // Above the robot that works a machine, hiding nobody.
            1 if matches!(g.sp, story::sp::CLAW | story::sp::BAKE) => g.pl.p + UP * 2.25 + v3(-0.7, 0.12 * sin(g.time * 1.7), 0.5),
            1 if g.sp == story::sp::SLIDE && g.cine != 0 => {
                let d = v3(g.pl.p.x - g.cam_p.x, 0.0, g.pl.p.z - g.cam_p.z).flat_dir();
                g.pl.p + d * 0.5 + v3(d.z, 0.0, -d.x) * 1.15 + UP * 1.7
            }
            // Behind the one it belongs to while two talk, so that it hides nobody.
            1 if g.talk != 0 && g.shot > 0.0 => {
                let d = v3(g.pl.p.x - g.cam_p.x, 0.0, g.pl.p.z - g.cam_p.z).norm();
                g.pl.p + d * 0.9 - (g.shot_at - g.pl.p).flat_dir() * 0.7 + UP * 1.75
            }
            1 if g.locked != 0 => {
                // Beside whoever talks, but in nobody's face.
                let busy = |p: V3| g.ttori != 0 && (g.ttori_p - p).flat() < 1.6 || g.girl != 0 && (g.girl_p - p).flat() < 1.5 || {
                    // Nor between the camera and the one it looks at.
                    // where it is going to be.
                    let eye = if g.cine != 0 { g.cine_to[0] } else { g.cam_p };
                    let (way, to) = (g.pl.p - eye, p - eye);
                    let t = to.dot(way) / max(way.dot(way), 0.01);
                    (g.cine != 0 || g.talk != 0) && t > 0.0 && t < 1.05 && (to - way * t).flat() < 0.95
                };
                let (a, b) = (g.pl.p + side(g.pl.yaw + 1.1) * 1.25, g.pl.p + side(g.pl.yaw - 1.1) * 1.25);
                if !busy(a) { a + UP * 1.25 } else if !busy(b) { b + UP * 1.25 } else { g.pl.p - side(g.pl.yaw) * 0.5 + UP * 2.35 }
            }
            1 => {
                let d = v3(g.hint.x - g.pl.p.x, 0.0, g.hint.z - g.pl.p.z);
                let way = if g.has_hint == 1 && d.flat() > 2.5 { d.norm() } else { side(g.pl.yaw + 0.9) };
                g.pl.p + way * (1.7 + 0.12 * g.pl.v.flat()) + side(g.pl.yaw + 1.57) * 0.5 + UP * 1.7
            }
            2 => g.pl.p + side(g.pl.yaw) * 2.6 + UP * 2.4,
            _ => g.pl.p - side(g.pl.yaw) * 0.56 + UP * 1.12,
        };
        let to = to + UP * (0.12 * sin(g.time * 2.2));
        let rate = if g.mongi >= 2 { 14.0 } else if g.sp == story::sp::SLIDE { 16.0 } else if g.cine != 0 { 7.0 } else { 3.4 };
        g.mongi_p = if (to - g.mongi_p).len() > 25.0 { to } else { ease3(g.mongi_p, to, rate, g.dt) };
    }
}

/// Points the camera for a picture that a test takes. The numbers are in hundredths.
#[inline(never)]
pub fn api_look(w: &mut World, x: i32, y: i32, z: i32, yaw: i32, pitch: i32, kind: i32) {
    let k = 0.01;
    let (a, p) = (yaw as f32 * k, pitch as f32 * k);
    w.game.cam_p = v3(x as f32 * k, y as f32 * k, z as f32 * k);
    w.game.cam_at = w.game.cam_p + v3(sin(a) * cos(p), sin(p), cos(a) * cos(p));
    if kind >= 0 {
        w.game.fade = 0.0;
        w.game.bars = 0.0;
        w.game.mood_now = mood(kind as u32);
    }
    w.emit();
    w.frame.blur = 0.0;
}

/// The picture behind the title: the robot greets whoever comes, and the camera sways around it. Time in
/// milliseconds, and the mood to begin with, counted from 1.
#[inline(never)]
pub fn api_poster(w: &mut World, time: u32, hour: u32) {
    let t = time as i32 as f32 * 0.001;
    let g = &mut w.game;
    let upright = g.narrow > 0.0 && g.narrow < 1.0;
    let p = g.pl.p;
    let a = POSTER + 0.26 * sin(t * 0.21);
    let far = if upright { 5.0 } else { 4.3 };
    let d = v3(sin(a), 0.0, cos(a));
    let right = v3(-d.z, 0.0, d.x);
    g.cam_p = p + d * far + UP * (1.05 + 0.14 * sin(t * 0.17));
    // The robot stands to the right of what is written, or below it.
    g.cam_at = p + if upright { UP * 0.98 + right * 0.28 } else { UP * 0.98 - right * 0.95 };
    (g.fade, g.bars) = (0.0, 0.0);
    // The little one and the cloud look at whoever comes, too.
    if g.ttori != 0 {
        let bob = 0.10 * max(sin(t * 5.2), 0.0) * smooth(0.2, 0.6, sin(t * 0.5));
        g.pose2.p = p + right * 1.02 + d * 0.32 + UP * bob;
        (g.pose2.yaw, g.pose2.run, g.pose2.sit) = (a - 0.28, 0.0, 0.0);
    }
    g.mongi_p = p - right * 1.12 + d * 0.1 + UP * (1.45 + 0.10 * sin(t * 1.3));
    if hour != 0 {
        let m = mood(hour - 1);
        (g.mood_a, g.mood_b, g.mood_now, g.mood_t, g.mood_len) = (m, m, m, 0.0, 7.0);
    }
    let was = g.locked;
    g.locked = 1;
    w.emit();
    w.game.locked = was;
    w.frame.blur = 0.0;
    let n = w.frame.nlamps as usize;
    if n < w.frame.lamps.len() {
        w.frame.lamps[n] = Lamp { p: p + d * 2.6 - right * 1.4 + UP * 2.3, r: 9.0, c: v3(1.0, 0.88, 0.74), clears: 0.0 };
        w.frame.nlamps += 1;
    }
}
/// From where the camera sees the robot behind the title.
const POSTER: f32 = 2.6;

/// Draws the rows from `top` up to `bottom`.
#[inline(never)]
pub fn api_render(w: &mut World, width: usize, height: usize, top: usize, bottom: usize) {
    let World { frame, meshes, land, level, paint, shadow, bufs, .. } = w;
    bufs.w = width.min(MAX_W);
    bufs.h = height.min(MAX_H);
    let h = bufs.h;
    for y in 0..h {
        // Two more rows on each side feed the lines and the softening.
        bufs.rows[y] = if y >= top && y < bottom { 1 } else if y + 2 >= top && y < bottom + 2 { 2 } else { 0 };
    }
    bufs.reset();
    let mut lens = Lens::new(frame, bufs.w, bufs.h);
    (lens.top, lens.bottom) = (top as f32 - 2.0, bottom as f32 + 2.0);
    bufs.ground(&lens, land);
    let props = &level.props[..level.np];
    for (i, it) in props.iter().enumerate() {
        // Trees far away take a simpler shape.
        let mesh = it.mesh as usize;
        let far = (it.m.t - frame.cam).len();
        if far < 16.0 && in_the_way(it, frame) {
            continue;
        }
        if matches!(mesh, id::TREE | id::PINK | id::GOLD | id::PINE | id::SNOWPINE | id::DEADTREE) && far > 34.0 {
            let simple = Inst { mesh: it.mesh + 1, ..*it };
            bufs.mesh(&lens, meshes, &simple, i as u32 | 0x10000, frame.wind, frame.time);
        } else if far < 95.0 || !matches!(mesh, id::BUSH | id::FLOWERS | id::ROCK | id::GEM_SMALL | id::FENCE | id::BOX | id::SIGN) {
            bufs.mesh(&lens, meshes, it, i as u32 | 0x10000, frame.wind, frame.time);
        }
    }
    for i in 0..frame.ninsts as usize {
        let it = frame.insts[i];
        bufs.mesh(&lens, meshes, &it, i as u32, 0.0, frame.time);
    }
    let (axis_r, axis_u) = sun_axes();
    let (discs, ndiscs) = discs(frame);
    let (lamps, nlamps) = near_lamps(frame, &lens);
    let themes = themes();
    let scene = Scene { f: frame, land, paint, shadow, statics: props, axis_r, axis_u, themes: &themes, discs: &discs[..ndiscs], lamps: &lamps[..nlamps], dream: None };
    bufs.grass(&lens, &scene);
    shade(bufs, &scene, &lens);
    sprites(bufs, frame, &lens);
    finish(bufs, frame, frame.vignette);
}

/// Where the finished picture is.
#[inline(never)]
pub fn api_picture(w: &mut World) -> usize {
    &raw const w.bufs.out as usize
}
#[inline(never)]
pub fn api_stats(w: &mut World, what: u32) -> usize {
    match what {
        0 => w.bufs.ntris,
        1 => w.bufs.nseen,
        2 => w.meshes.nv,
        3 => w.meshes.ni,
        4 => w.land.nv,
        5 => w.land.ni,
        6 => w.land.nh,
        7 => w.land.ns,
        8 => w.level.np,
        9 => w.meshes.nm,
        10 => w.land.nc,
        11 => w.level.ns,
        12 => w.frame.ninsts as usize,
        _ => w.frame.nsprites as usize,
    }
}
/// The ground at a place in hundredths, for tests.
#[inline(never)]
pub fn api_ground(w: &mut World, x: i32, z: i32) -> i32 {
    w.land.ground(x as f32 * 0.01, z as f32 * 0.01, 1e9).map_or(-99999, |g| (g.1 * 100.0) as i32)
}

/// How far it is from a place to the nearest thing that one can bump into, in hundredths. For laying out scenes.
#[inline(never)]
pub fn api_room(w: &mut World, x: i32, z: i32) -> i32 {
    let (x, z) = (x as f32 * 0.01, z as f32 * 0.01);
    let mut best = 99.0;
    for s in &w.level.solids[..w.level.ns] {
        if s.h > 0.35 && s.kind != 1 {
            best = min(best, v3(x - s.p.x, 0.0, z - s.p.z).flat() - s.r);
        }
    }
    (best * 100.0) as i32
}

/// How much of the way from the robot to the camera is clear, in hundredths of it, and a thousand for every
/// tenth of a unit between them. For tests.
#[inline(never)]
pub fn api_sight(w: &mut World) -> i32 {
    let from = w.game.pl.p + UP * 1.1;
    let d = w.game.cam_p - from;
    let far = d.len();
    if far < 0.1 {
        return 100;
    }
    (bvh::reach(&w.woods, from, d * (1.0 / far), far) / far * 100.0) as i32 + (far * 10.0) as i32 * 1000
}

/// Gets the lists ready that the graphics card works from: how many points to look at, how many the finished
/// picture has, and how far grass grows.
#[inline(never)]
pub fn api_stage(w: &mut World, width: u32, height: u32, wide: u32, tall: u32, reach: u32) {
    w.stage(width, height, wide, tall, reach as i32 as f32);
}
/// From this number on, `api_show` shows whole characters: a hundred for each, plus the look on their face.
const CAST: u32 = 10000;
/// For looking at models: puts one of them alone on the marble floor of the garden of light, turned by hundredths
/// of a radian, with the camera as far away as its size asks for. Gives its height in hundredths.
#[inline(never)]
pub fn api_show(w: &mut World, mesh: u32, yaw: i32, up: i32) -> i32 {
    if mesh >= CAST {
        let at = realm::GARDEN + v3(0.0, 0.0, -5.0);
        // Thousands bring the camera to the face.
        let near = up >= 1000;
        let mid = at + UP * if near { 1.02 } else { 0.95 };
        w.game.cam_p = mid + v3(0.0, (up % 1000) as f32 * 0.01, if near { -1.9 } else { -3.7 });
        w.game.cam_at = mid;
        (w.game.fade, w.game.bars) = (0.0, 0.0);
        w.emit();
        (w.frame.ninsts, w.frame.nsprites, w.frame.nlamps) = (0, 0, 1);
        w.frame.lamps[0] = Lamp { p: mid + v3(2.4, 2.2, -2.2), r: 14.0, c: v3(1.0, 0.86, 0.66), clears: 0.0 };
        actors::cast(&mut w.frame, (mesh - CAST) / 100, (mesh - CAST) % 100, at, yaw as f32 * 0.01 + PI);
        return 0;
    }
    let q = w.meshes.mesh[mesh as usize];
    let (mut lo, mut hi) = (v3(1e9, 1e9, 1e9), v3(-1e9, -1e9, -1e9));
    for v in &w.meshes.verts[q.v0 as usize..(q.v0 + q.nv) as usize] {
        lo = v3(min(lo.x, v.p.x), min(lo.y, v.p.y), min(lo.z, v.p.z));
        hi = v3(max(hi.x, v.p.x), max(hi.y, v.p.y), max(hi.z, v.p.z));
    }
    let size = max(hi.y - lo.y, max(hi.x - lo.x, hi.z - lo.z));
    // Everything is shown as if it were two meters large.
    let k = 2.0 / max(size, 0.01);
    let at = realm::GARDEN + v3(0.0, 0.05 - lo.y * k, -5.0);
    let mid = at + UP * ((lo.y + hi.y) * 0.5 * k);
    w.game.cam_p = mid + v3(0.0, up as f32 * 0.01, -3.7);
    w.game.cam_at = mid;
    w.game.fade = 0.0;
    w.game.bars = 0.0;
    w.emit();
    w.frame.ninsts = 0;
    w.frame.nsprites = 0;
    w.frame.nlamps = 1;
    w.frame.lamps[0] = Lamp { p: mid + v3(2.4, 2.2, -2.2), r: 14.0, c: v3(1.0, 0.86, 0.66), clears: 0.0 };
    let i = w.frame.add(mesh as usize, M34::yaw(yaw as f32 * 0.01 + PI, at).scaled(v3(k, k, k)), 43000);
    w.frame.insts[i].glow = 0.6;
    ((hi.y - lo.y) * 100.0) as i32
}
/// Whether to spend fewer rays.
#[inline(never)]
pub fn api_thrift(w: &mut World, on: u32) {
    w.live.thrift = on;
}
/// Chooses what of the rays to show, and from where on, in thousandths of the picture.
#[inline(never)]
pub fn api_lens(w: &mut World, mode: u32, wipe: u32) {
    (w.live.mode, w.live.wipe) = (mode, wipe as i32 as f32 * 0.001);
}
/// Which tile of the clouds to carve next, and whether they are done.
#[inline(never)]
pub fn api_carving(w: &mut World, tile: u32, done: u32) {
    (w.live.tile, w.live.carved) = (tile, done);
}
/// Where the world begins and ends for a graphics card, and where in it lies what changes with every picture.
#[inline(never)]
pub fn api_span(w: &mut World, what: u32) -> usize {
    let base = &raw const *w as usize;
    match what {
        0 => &raw const w.frame as usize - base,
        1 => &raw const w.meshes as usize - base,
        2 => &raw const w.easel as usize - base,
        3 => std::mem::size_of::<rt::Pix>(),
        4 => &raw const w.meshes.index as usize - base,
        5 => &raw const w.land.index as usize - base,
        6 => &raw const w.live.draws as usize - base,
        7 => w.live.ndraws,
        8 => w.frame.nsprites as usize,
        9 => w.garden.nturf,
        10 => w.garden.ncards,
        11 => w.woods.nnodes,
        12 => w.woods.nthings,
        15 => &raw const w.dream as usize - base,
        16 => &raw const w.live.tile as usize - base,
        17 => std::mem::offset_of!(rt::Pix, show),
        18 => &raw const w.woods.nodes as usize - base,
        19 => w.woods.top as usize,
        20 => &raw const w.woods.things as usize - base,
        21 => std::mem::offset_of!(rt::Pix, air),
        22 => std::mem::offset_of!(rt::Pix, air_past) - std::mem::offset_of!(rt::Pix, air),
        14 => &raw const w.level.props as usize - base,
        _ => rt::MOST,
    }
}

// The kernels. Each colors one point, or places one corner.
macro_rules! kernels {
    ($($name:ident = $f:path, ($($a:ident),*);)*) => { $(#[inline(never)] pub fn $name(w: &World, p: &mut rt::Pix, x: u32, y: u32, $($a: u32),*) { $f(w, p, x, y, $($a),*); })* };
}
kernels! {
    api_k_skin = rt::surfaces, ();
    api_k_light = rt::light, ();
    api_k_shine = rt::shine, ();
    api_k_plainly = rt::plainly, ();
    api_k_few = rt::few, ();
    api_k_half = rt::half, ();
    api_k_blend = rt::blend, ();
    api_k_calm = rt::calm, (n);
    api_k_air = rt::air, ();
    api_k_mist = rt::mist, ();
    api_k_compose = rt::compose, ();
    api_k_steady = rt::steady, ();
    api_k_shrink = rt::shrink, (n);
    api_k_spread = rt::spread, (n);
    api_k_develop = rt::develop, ();
}
/// Carves one point of the clouds, in one of 32 tiles that are 2048 wide and 64 high.
#[inline(never)]
pub fn api_k_carve(w: &World, p: &mut rt::Pix, x: u32, y: u32) {
    let t = w.live.tile;
    p.show[(y * 2048 + x) as usize] = cloud::carve(w, x + (t >> 4) * 2048, y + (t & 15) * 64);
}
/// For tests: colors a point by a ray from the camera and what it brings back, which passes through nearly
/// everything that the other kernels use.
#[inline(never)]
pub fn api_k_probe(w: &World, p: &mut rt::Pix, x: u32, y: u32) {
    rt::probe(w, p, x, y);
}
macro_rules! corners {
    ($($name:ident = $f:path;)*) => { $(#[inline(never)] pub fn $name(w: &World, at: u32, nth: u32) { $f(w, at, nth); })* };
}
corners! {
    api_v_mesh = stage::mesh_corner;
    api_v_ground = stage::ground_corner;
    api_v_grass = stage::grass_corner;
    api_v_leaf = stage::leaf_corner;
    api_v_flower = stage::flower_corner;
    api_v_sprite = stage::sprite_corner;
}
/// The color of a point of the screen, which may be larger than the picture. Places come in points of the picture.
#[inline(never)]
pub fn api_s_show(w: &World, p: &mut rt::Pix, x: f32, y: f32) -> u32 {
    rt::show(w, p, x, y)
}
#[inline(never)]
pub fn api_f_leaf(_w: &World, u: f32, v: f32, seed: u32) -> u32 {
    stage::on_leaf(u, v, seed) as u32
}
#[inline(never)]
pub fn api_f_shape(w: &World, kind: u32, u: f32, v: f32, spin: f32) -> f32 {
    stage::sprite_shape(w, kind, u, v, spin)
}
#[inline(never)]
pub fn api_f_front(w: &World, x: u32, y: u32, kind: u32, size: f32, z: f32) -> f32 {
    stage::sprite_front(w, x, y, kind, size, z)
}

fn main() {
    // The native build plays and draws the same things, and prints checksums.
    let n = std::env::args().count();
    let dump = std::env::args().nth(1).is_some_and(|a| a == "dump");
    let time = std::env::args().nth(1).is_some_and(|a| a == "time");
    let worlds = std::env::args().nth(1).is_some_and(|a| a == "worlds");
    let n = if dump || time || worlds { 1 } else { n };
    let layout = std::alloc::Layout::new::<World>();
    let w: &mut World = unsafe { &mut *(std::alloc::alloc_zeroed(layout) as *mut World) };
    if n == 77 {
        // Kernels are translated from here; the processor runs them only in tests.
        let p: &mut rt::Pix = unsafe { &mut *(std::alloc::alloc_zeroed(std::alloc::Layout::new::<rt::Pix>()) as *mut rt::Pix) };
        api_stage(w, 640, 360, 960, 540, 60);
        api_thrift(w, n as u32);
        api_show(w, 0, 0, 0);
        api_lens(w, n as u32, 0);
        api_page(w, n as u32, 0);
        api_assist(w, n as u32);
        api_shape(w, n as u32);
        api_poster(w, n as u32, n as u32);
        api_carving(w, n as u32, 0);
        for f in [api_k_skin, api_k_light, api_k_shine, api_k_plainly, api_k_few, api_k_half, api_k_blend, api_k_air, api_k_mist, api_k_compose, api_k_steady, api_k_develop, api_k_carve, api_k_probe] {
            f(w, p, n as u32, n as u32);
        }
        for f in [api_k_calm, api_k_shrink, api_k_spread] {
            f(w, p, n as u32, n as u32, 0);
        }
        for f in [api_v_mesh, api_v_ground, api_v_grass, api_v_leaf, api_v_flower, api_v_sprite] {
            f(w, n as u32, 0);
        }
        let k = n as f32;
        println!("{}", api_s_show(w, p, k, k));
        println!("{} {} {} {} {}", api_span(w, n as u32), p.show[0], api_f_leaf(w, k, k, 0), api_f_shape(w, 0, k, k, k), api_f_front(w, 0, 0, 0, k, k));
        return;
    }
    if worlds {
        // One picture of each new world, whose sums the other build has to match.
        for chapter in [9u32, 11, 13, 15, 16, 18, 23, 25, 27, 30, 35, 36, 38, 41, 43] {
            let mut step = 0;
            let realm = api_realm(w, chapter);
            loop {
                step = api_build(w, step, realm);
                if step == 0 {
                    break;
                }
            }
            api_start(w, chapter, 0, 24, 7, 0, 0);
            for i in 0..420 {
                api_step(w, 16667, 200, 900, 0, if i % 20 == 19 { 16 } else { 0 }, 1, 0);
            }
            api_render(w, 640, 360, 0, 360);
            let mut sum = 0u32;
            for c in &w.bufs.out[..640 * 360] {
                sum = sum.wrapping_mul(16777619) ^ *c;
            }
            println!("{} {:08x}", chapter, sum);
        }
        return;
    }
    api_fine(w, n as u32 - 1);
    let mut step = n as u32 - 1;
    loop {
        step = api_build(w, step, n as u32 - 1);
        if step == 0 {
            break;
        }
    }
    api_start(w, n as u32, 0, 26, n as u32, 0, 0);
    for i in 0..300 * n {
        api_step(w, 16667, 0, (n * 1000) as i32, 0, if i % 20 == 0 { 17 } else { 0 }, n as i32 - 1, 0);
    }
    if time {
        // views: sky, ground, clouds
        api_start(w, 1, 0, 0, 7, 0, 0);
        api_step(w, 16667, 0, 0, 0, 0, 0, 0);
        for v in [[0, 1500, -4000, 0, 95], [0, 900, 0, 0, -140], [0, 3000, -9000, 314, -60]] {
            api_look(w, v[0], v[1], v[2], v[3], v[4], 0);
            let start = std::time::Instant::now();
            for _ in 0..10 {
                api_render(w, 1024, 576, 0, 576);
            }
            let took = start.elapsed().as_micros() / 10;
            let mut sum = 0u32;
            for c in &w.bufs.out[..1024 * 576] {
                sum = sum.wrapping_mul(16777619) ^ *c;
            }
            println!("view {} native {} us {:08x}", v[4], took, sum);
            let bytes = unsafe { std::slice::from_raw_parts(&raw const w.bufs.out as *const u8, 1024 * 576 * 4) };
            std::fs::write("/tmp/rb/world.bin", bytes).expect("can't write");
        }
        for chapter in 1..6 {
            api_start(w, chapter, 0, 24, 7, 0, 0);
            for i in 0..100 {
                api_step(w, 16667, 0, 800, 0, if i % 9 == 8 { 16 } else { 0 }, 0, 0);
            }
            let start = std::time::Instant::now();
            for _ in 0..10 {
                api_render(w, 1024, 576, 0, 576);
            }
            println!("chapter {} native {} ms", chapter, start.elapsed().as_millis() / 10);
        }
        return;
    }
    api_look(w, 0, 900, -5200 * n as i32, 10, -12, n as i32 - 1);
    api_render(w, 640 * n, 360 * n, n - 1, 360 * n);
    let mut sum = 0u32;
    for c in &w.bufs.out[..640 * 360] {
        sum = sum.wrapping_mul(16777619) ^ *c;
    }
    let extra = api_realm(w, n as u32) as usize + api_still(w, n as u32) + api_frame(w, n as u32) + api_game(w, n as u32 + 2) + api_sight(w) as usize + api_ground(w, n as i32, n as i32) as usize + api_room(w, n as i32, 0) as usize + (api_picture(w) != 0) as usize;
    println!("{} {} {} {:08x}", api_size(), extra != 0, api_stats(w, n as u32 + 1), sum);
    if dump {
        let bytes = unsafe { std::slice::from_raw_parts(w as *const World as *const u8, api_size()) };
        std::fs::write("/tmp/rb/world.bin", bytes).expect("can't write");
    }
}
