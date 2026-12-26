//! Puts the characters into a picture, part by part.

use crate::frame::*;
use crate::heroes::{ARM_LONG, BODY_UP, BULB_UP, CAP_UP, GIRL_UP, HEAD_UP, HIP, LEG_LONG, NECK};
use crate::math::*;
use crate::models::id;

/// Expressions of the robot's screen.
pub mod look {
    pub const CALM: u32 = 0;
    pub const HAPPY: u32 = 1;
    pub const HURT: u32 = 2;
    pub const FIRM: u32 = 3;
    pub const SAD: u32 = 4;
    pub const STAR: u32 = 5;
    pub const SLEEP: u32 = 6;
    pub const GASP: u32 = 7;
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Pose {
    pub p: V3,
    pub yaw: f32,
    /// How far through a step, and how much of a run it is.
    pub phase: f32,
    pub run: f32,
    pub lean: f32,
    pub roll: f32,
    pub squash: f32,
    /// 0 on the ground, 1 in the air.
    pub air: f32,
    pub glide: f32,
    pub spin: f32,
    pub look: u32,
    pub open: f32,
    pub gaze_x: f32,
    pub gaze_y: f32,
    /// How bright its light is.
    pub light: f32,
    /// Raises its right arm.
    pub reach: f32,
    pub nod: f32,
    /// Waves with its right hand.
    pub wave: f32,
    /// The time that the wave keeps.
    pub beat: f32,
    /// Sits with its legs out.
    pub sit: f32,
    pub has_leaf: u32,
    pub scarf: [V3; 6],
}

const TORI: u32 = 60000;

fn paint(f: &mut Frame, mesh: usize, m: &M34, key: u32, tint: u32) -> usize {
    let i = f.add(mesh, *m, key);
    f.insts[i].tint = tint;
    i
}

/// Draws the robot. A `stone` one is a statue, whose light is out unless `light` says otherwise.
pub fn tori(f: &mut Frame, q: &Pose, stone: u32, key: u32) {
    let key = TORI + key * 512;
    let s = q.squash;
    let wide = 1.0 + (1.0 - s) * 0.55;
    let bob = abs(sin(q.phase)) * 0.095 * q.run * (1.0 - q.air);
    let root = M34::yaw(q.yaw, q.p + UP * (bob - 0.20 * q.sit)).scaled(v3(wide, s, wide));
    let step = sin(q.phase);
    let body = root.moved(v3(0.0, BODY_UP, 0.0)).then(&M34::pitch(q.lean - 0.12 * q.sit)).then(&M34::roll(q.roll + step * 0.125 * q.run));
    paint(f, id::BODY, &body, key, stone);
    if stone == 0 {
        paint(f, id::BAG, &body.moved(v3(0.0, 0.02, -0.36)), key + 16, 0);
        paint(f, id::SCARF, &body.moved(v3(0.0, NECK, 0.0)), key + 32, 0);
    }
    let head = body
        .moved(v3(0.0, HEAD_UP, 0.02))
        .then(&M34::pitch(-q.lean * 0.7 + q.nod))
        .then(&M34::roll(-q.roll * 0.5 - step * 0.075 * q.run))
        .then(&M34::yaw(q.gaze_x * 0.35, ZERO));
    paint(f, id::HEAD, &head, key + 48, stone);
    if stone == 0 {
        let gx = (q.gaze_x * 60.0 + 128.0) as i32 as u32 & 255;
        let gy = (q.gaze_y * 60.0 + 128.0) as i32 as u32 & 255;
        let i = f.add(id::FACE, head, key + 64);
        f.insts[i].glow = q.look as f32;
        f.insts[i].tint = (min(q.open, 1.0) * 255.0) as i32 as u32 | gx << 8 | gy << 16;
    } else {
        let i = f.add(id::FACE, head, key + 64);
        f.insts[i].glow = if q.light > 0.5 { 1.0 } else { 6.0 };
        f.insts[i].tint = 40 | 128 << 8 | 128 << 16;
    }
    let cap = head.moved(v3(0.0, CAP_UP, -0.05)).then(&M34::pitch(-0.17));
    paint(f, id::CAP, &cap, key + 80, stone);
    let bulb = cap.moved(v3(0.0, BULB_UP, -0.035));
    let i = paint(f, id::BULB, &bulb, key + 96, if q.light < 0.05 { stone } else { 0 });
    f.insts[i].glow = q.light;
    if q.light > 0.05 {
        f.sprite(spr::GLOW, bulb.t, 0.55 + 0.35 * q.light, 0xffc65a, 0.55 * q.light);
    }
    if q.has_leaf != 0 {
        // Two leaves on the stem, which open into a rotor.
        let n = if q.glide > 0.05 { 4 } else { 2 };
        for k in 0..n {
            // At rest they are a seedling's, one to each side.
            let a = k as f32 * TAU / n as f32 + q.spin * smooth(0.0, 0.3, q.glide);
            let size = mix(0.34, 1.0, q.glide);
            let m = cap.moved(v3(0.0, 0.585, -0.03)).then(&M34::yaw(a, ZERO)).then(&M34::roll(mix(0.42, 0.12, q.glide))).scaled(v3(size, size, size * mix(1.35, 1.0, q.glide)));
            paint(f, id::LEAF, &m, key + 112 + k * 16, 0);
        }
    }
    for side in 0..2 {
        let d = if side == 0 { -1.0 } else { 1.0 };
        let swing = step * d * 0.95 * q.run * (1.0 - q.air);
        let up = if side == 1 { q.reach } else { 0.0 };
        // Arms fly out in the air.
        let spread = 0.42 + 0.34 * q.run + 0.9 * q.air * (1.0 - q.glide) + 1.9 * q.glide * 0.6;
        let hi = if side == 1 { q.wave } else { 0.0 };
        let arm = body.moved(v3(d * (0.245 + 0.05 * hi), 0.115, 0.02 + 0.06 * hi)).then(&M34::pitch((swing - up * 2.3) * (1.0 - hi) - 0.35 * hi)).then(&M34::roll(mix(d * spread * (1.0 - up * 0.7), 1.95 + 0.42 * sin(q.beat * 11.0), hi))).scaled(v3(1.0, 1.0 + 0.45 * hi, 1.0));
        paint(f, id::ARM, &arm, key + 192 + side * 16, stone);
        paint(f, id::HAND, &arm.moved(v3(0.0, -ARM_LONG - 0.02, 0.012)), key + 224 + side * 16, stone);
        let kick = -step * d * 0.85 * q.run * (1.0 - q.air) + q.air * (0.35 * d + 0.25) - 1.45 * q.sit;
        let lift = max(0.0, cos(q.phase) * d) * 0.10 * q.run * (1.0 - q.air);
        let leg = root.moved(v3(d * 0.145, HIP + lift, 0.0)).then(&M34::pitch(kick));
        paint(f, id::LEG, &leg, key + 256 + side * 16, stone);
        paint(f, id::FOOT, &leg.moved(v3(0.0, -LEG_LONG, 0.0)).then(&M34::pitch(-kick * 0.45 + q.air * 0.5)), key + 288 + side * 16, stone);
    }
    if stone == 0 {
        for k in 0..5 {
            let (a, b) = (q.scarf[k], q.scarf[k + 1]);
            let d = b - a;
            let len = d.len();
            if len < 0.01 {
                continue;
            }
            let z = d * (1.0 / len);
            let x = UP.cross(z).norm();
            let y = z.cross(x);
            let w = 1.0 + 0.10 * k as f32;
            paint(f, id::STRIP, &M34 { x: x * w, y, z: z * (len * 1.02), t: a }, key + 320 + k as u32 * 16, 0);
        }
        for h in [0.35, 0.75, 1.15] {
            f.ball(q.p + UP * h, if h > 1.0 { 0.50 } else if h > 0.6 { 0.34 } else { 0.27 });
        }
    }
}

/// The cloud friend. `gray` drains it.
pub fn mongi(f: &mut Frame, p: V3, yaw: f32, time: f32, gray: f32, size: f32) {
    let key = 58000;
    let puff = 1.0 + 0.05 * sin(time * 3.1);
    let m = M34::yaw(yaw, p).then(&M34::roll(0.08 * sin(time * 1.9))).scaled(v3(size * (2.0 - puff), size * puff, size * (2.0 - puff)));
    let i = f.add(id::CLOUDLET, m, key);
    f.insts[i].glow = 0.10 * (1.0 - gray);
    f.insts[i].tint = hex(0x6d6d78) | ((gray * 200.0) as i32 as u32) << 24;
    let blink = if gray > 0.5 || fract(time * 0.23) < 0.03 { 0.15 } else { 1.0 };
    f.add(id::CLOUD_EYES, m.scaled(v3(1.0, blink, 1.0)), key + 32);
    f.ball(p, 0.36 * size);
}

/// One of the mushroom folk. `cap` tints its cap.
pub fn folk(f: &mut Frame, p: V3, yaw: f32, size: f32, elder: bool, cap: u32, hop: f32, slot: u32) {
    let key = 52000 + slot * 64;
    let s = 1.0 + 0.10 * hop;
    let m = M34::yaw(yaw, p + UP * max(hop, 0.0) * 0.25).scaled(v3(size * (2.0 - s), size * s, size * (2.0 - s)));
    f.add(if elder { id::ELDER } else { id::FOLK }, m, key);
    let i = f.add(if elder { id::ELDER_CAP } else { id::FOLK_CAP }, m, key + 32);
    if cap != 0 {
        f.insts[i].tint = hex(cap) | 150 << 24;
    }
    f.ball(p + UP * 0.5 * size, 0.42 * size);
}

/// The girl. With `mask` she hides her face.
pub fn girl(f: &mut Frame, p: V3, yaw: f32, time: f32, mask: bool, nod: f32) {
    let key = 50000;
    let sway = sin(time * 1.4);
    let m = M34::yaw(yaw, p).then(&M34::roll(0.02 * sway)).scaled(v3(1.0, 1.0 + 0.008 * sway, 1.0));
    f.add(id::FOX, m, key);
    let head = m.moved(v3(0.0, GIRL_UP, 0.0)).then(&M34::pitch(nod));
    f.add(id::GIRL_HAIR, head, key + 32);
    f.add(id::GIRL_HEAD, head, key + 64);
    if mask {
        f.add(id::FOX_MASK, head.moved(v3(0.0, -0.01, 0.03)).scaled(v3(1.12, 1.10, 1.10)), key + 96);
    }
    f.ball(p + UP * 0.6, 0.4);
    f.ball(p + UP * 1.4, 0.3);
}

pub fn whale(f: &mut Frame, p: V3, yaw: f32, time: f32, roll: f32, size: f32) {
    let key = 48000;
    let beat = sin(time * 1.1);
    let m = M34::yaw(yaw, p).then(&M34::pitch(0.05 * beat)).then(&M34::roll(roll)).scaled(v3(size, size, size));
    f.add(id::WHALE, m, key);
    for s in [-1.0f32, 1.0] {
        let fin = m.moved(v3(s * 2.7, -0.9, 2.6)).then(&M34::roll(-s * (0.35 + 0.35 * sin(time * 1.1 - 0.8)))).scaled(v3(s, 1.0, 1.0));
        let i = f.add(id::FIN, fin, key + 32);
        f.insts[i].glow = 0.0;
    }
    f.add(id::TAIL, m.moved(v3(0.0, 0.9, -10.6)).then(&M34::pitch(0.35 * sin(time * 1.1 - 1.4))), key + 64);
}

/// A shade of the Hush, whose eyes look at `at`.
pub fn shade(f: &mut Frame, p: V3, yaw: f32, time: f32, size: f32, angry: f32, slot: u32, unseen: bool) {
    let w = 0.06 * sin(time * 5.0 + slot as f32);
    let m = M34::yaw(yaw, p).then(&M34::roll(0.10 * sin(time * 2.1 + slot as f32 * 2.0))).scaled(v3(size * (1.0 + w), size * (1.0 - w), size * (1.0 + w)));
    if unseen {
        // Seen in mirrors only, with eyes that glow.
        let key = 46000 + slot * 16 | crate::realm3::MIRRORED;
        f.add(id::SHADE, m, key);
        for s in [-1.0f32, 1.0] {
            let i = f.add(id::BULB, m.moved(v3(s * 0.17, 1.18, 0.44)).scaled(v3(1.1, 1.5, 0.8)), key + 8);
            f.insts[i].glow = 1.0;
            f.insts[i].tint = hex(if angry > 0.5 { 0xff4a6a } else { 0xd8c8ff }) | 235 << 24;
        }
        return;
    }
    f.add(id::SHADE, m, 46000 + slot * 16);
    let eye = m.point(v3(0.0, 1.16, 0.66));
    f.sprite(spr::EYES, eye, 0.44 * size * (1.0 + 0.2 * angry), if angry > 0.5 { 0xff7a8a } else { 0xe8dcff }, 0.95);
    for k in 0..3 {
        let a = time * 1.3 + k as f32 * 2.1 + slot as f32;
        f.sprite(spr::WISP, p + v3(sin(a) * 0.5, 0.25 + 0.3 * k as f32, cos(a) * 0.5) * size, 0.7 * size, 0x140a24, 0.55);
    }
}

/// The small shade. `warm` is the fire that somebody shared with it, `runs` how fast it patters.
pub fn kkami(f: &mut Frame, p: V3, yaw: f32, time: f32, warm: f32, runs: f32, slot: u32) {
    let key = 45000 + slot * 64;
    // A cold one shivers, a warm one bounces.
    let shiver = if warm < 0.5 { 0.012 * sin(time * 47.0 + slot as f32) } else { 0.0 };
    let step = time * 13.0;
    let hop = 0.10 * runs * abs(sin(step));
    let puff = 1.0 + 0.045 * sin(time * 3.4 + slot as f32) + 0.10 * runs * sin(step * 2.0);
    let m = M34::yaw(yaw, p + v3(shiver, hop, 0.0)).then(&M34::roll(0.13 * runs * sin(step))).then(&M34::pitch(0.16 * runs)).scaled(v3(1.12 * (2.0 - puff), 1.12 * puff, 1.12 * (2.0 - puff)));
    f.add(id::KKAMI, m, key);
    if warm > 0.0 {
        // The fire in its chest, and a scarf like the robot's.
        let i = f.add(id::BULB, m.moved(v3(0.0, 0.17, 0.285)).scaled(v3(0.50, 0.50, 0.40)), key + 16);
        f.insts[i].glow = warm;
        f.add(id::SCARF, m.moved(v3(0.0, 0.215, 0.0)).scaled(v3(0.98, 0.62, 0.92)), key + 32);
        f.sprite(spr::GLOW, m.point(v3(0.0, 0.18, 0.36)), 0.62 + 0.06 * sin(time * 6.0), 0xffb050, 0.55 * warm);
    }
    f.ball(p + UP * 0.35, 0.30);
}

/// The little one: a smaller robot in a yellow coat, with a chestnut for a cap.
pub fn ttori(f: &mut Frame, q: &Pose, key: u32, _look: u32) {
    const SIZE: f32 = 0.78;
    let s = q.squash;
    let bob = abs(sin(q.phase)) * 0.095 * q.run * (1.0 - q.air);
    let root = M34::yaw(q.yaw, q.p + UP * (bob - 0.16 * q.sit)).scaled(v3(SIZE, SIZE * s, SIZE));
    let step = sin(q.phase);
    let body = root.moved(v3(0.0, BODY_UP, 0.0)).then(&M34::pitch(q.lean)).then(&M34::roll(step * 0.125 * q.run));
    f.add(id::BODY, body, key);
    f.add(id::RAINCOAT, body, key + 16);
    let head = body.moved(v3(0.0, HEAD_UP, 0.02)).then(&M34::pitch(-q.lean * 0.7 + q.nod)).then(&M34::yaw(q.gaze_x * 0.35, ZERO));
    f.add(id::HEAD, head, key + 48);
    let gx = (q.gaze_x * 60.0 + 128.0) as i32 as u32 & 255;
    let gy = (q.gaze_y * 60.0 + 128.0) as i32 as u32 & 255;
    let i = f.add(id::FACE, head, key + 64);
    f.insts[i].glow = q.look as f32;
    f.insts[i].tint = (min(q.open, 1.0) * 255.0) as i32 as u32 | gx << 8 | gy << 16;
    let cap = head.moved(v3(0.0, CAP_UP, -0.05)).then(&M34::pitch(-0.17));
    f.add(id::CHESTNUT, cap, key + 80);
    let bulb = cap.moved(v3(0.0, BULB_UP, -0.02));
    let i = f.add(id::BULB, bulb, key + 96);
    f.insts[i].glow = q.light;
    if q.light > 0.05 {
        f.sprite(spr::GLOW, bulb.t, 0.5, 0xffe27a, 0.5 * q.light);
    }
    for side in 0..2 {
        let d = if side == 0 { -1.0 } else { 1.0 };
        let swing = step * d * 0.95 * q.run * (1.0 - q.air);
        let arm = body.moved(v3(d * 0.27, 0.085, 0.02)).then(&M34::pitch(swing)).then(&M34::roll(d * (0.42 + 0.9 * q.air)));
        f.add(id::ARM, arm, key + 192 + side * 16);
        f.add(id::HAND, arm.moved(v3(0.0, -ARM_LONG - 0.02, 0.012)), key + 224 + side * 16);
        let kick = -step * d * 0.85 * q.run * (1.0 - q.air) + q.air * (0.35 * d + 0.25) - 1.45 * q.sit;
        let leg = root.moved(v3(d * 0.145, HIP, 0.0)).then(&M34::pitch(kick));
        f.add(id::LEG, leg, key + 256 + side * 16);
        f.add(id::FOOT, leg.moved(v3(0.0, -LEG_LONG, 0.0)), key + 288 + side * 16);
    }
    for h in [0.3, 0.8] {
        f.ball(q.p + UP * h, 0.30);
    }
}

/// One character on its own, for looking at it.
pub fn cast(f: &mut Frame, who: u32, look: u32, p: V3, yaw: f32) {
    let mut q = Pose { p, yaw, phase: 0.0, run: 0.0, lean: 0.0, roll: 0.0, squash: 1.0, air: 0.0, glide: 0.0, spin: 0.4, look, open: 1.0, gaze_x: 0.0, gaze_y: 0.0, light: 1.0, reach: 0.0, nod: 0.0, wave: 0.0, beat: 0.0, sit: 0.0, has_leaf: 1, scarf: [ZERO; 6] };
    let back = v3(sin(yaw), 0.0, cos(yaw)) * -1.0;
    let side = v3(cos(yaw), 0.0, -sin(yaw));
    for k in 0..6 {
        let t = k as f32;
        q.scarf[k] = p + UP * (0.80 - 0.085 * t) + back * (0.17 + 0.10 * t) + side * (0.02 * t);
    }
    match who {
        0 => tori(f, &q, 0, 0),
        1 => ttori(f, &q, 57000, look),
        2 => folk(f, p, yaw, 1.25, false, 0xe0584a, 0.0, 1),
        3 => folk(f, p, yaw, 1.55, true, 0, 0.0, 1),
        4 => girl(f, p, yaw, 0.0, false, 0.0),
        5 => girl(f, p, yaw, 0.0, true, 0.0),
        13 => kkami(f, p, yaw, 0.3, look as f32, 0.0, 1),
        12 => shade(f, p, yaw, 0.0, 0.95, look as f32, 1, false),
        6 => mongi(f, p + UP * 0.8, yaw, 0.2, 0.0, 1.4),
        20..=25 => crate::draw3::kin(f, p, yaw, 1.0, who as usize - 20, 1.0, look, 0.0, 57000),
        7 => {
            (q.run, q.phase, q.lean) = (1.0, 1.1, 0.22);
            tori(f, &q, 0, 0);
        }
        8 => {
            (q.air, q.glide) = (1.0, 1.0);
            q.p = p + UP * 0.35;
            tori(f, &q, 0, 0);
        }
        9 => {
            (q.sit, q.nod) = (1.0, 0.08);
            tori(f, &q, 0, 0);
        }
        10 => {
            q.light = 0.0;
            tori(f, &q, hex(0x9a9690) | 226 << 24, 1);
        }
        11 => {
            q.wave = 1.0;
            tori(f, &q, 0, 0);
        }
        _ => {
            (q.air, q.roll) = (1.0, 0.1);
            q.p = p + UP * 0.3;
            tori(f, &q, 0, 0);
        }
    }
}
