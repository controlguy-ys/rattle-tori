//! Every model, in the order of the numbers in `id`.

use crate::math::*;
use crate::mesh::{Meshes, Pen, mat, pen};

macro_rules! ids {
    ($n:expr, $end:ident; $name:ident, $($rest:ident,)*) => { pub const $name: usize = $n; ids!($n + 1usize, $end; $($rest,)*); };
    ($n:expr, $end:ident;) => { pub const $end: usize = $n; };
}
pub mod id {
    ids!(0usize, HALF;
        TREE, TREE_FAR, PINK, PINK_FAR, GOLD, GOLD_FAR, PINE, PINE_FAR, BUSH, ROCK, BOULDER, LOG, MUSH_RED, MUSH_BLUE,
        REED, GEM_CYAN, GEM_PINK, GEM_SMALL, ARCH, COLUMN, STUMP_COLUMN, BLOCK, SLAB, LANTERN, BEACON, HOUSE_RED,
        HOUSE_BLUE, HOUSE_GOLD, FENCE, SIGN, PLANK, MILL, SAILS, RING, MIRROR, SOURCE, TARGET, GATE, CHIME, TOWER,
        LAMPROOM, GREATLAMP, STEP, SEED, SHARD, HEAD, CAP, BULB, BODY, ARM, HAND, LEG, FOOT, LEAF, BAG, SCARF, STRIP,
        CLOUDLET, CLOUD_EYES, FOLK, FOLK_CAP, ELDER, ELDER_CAP, FOX, FOX_MASK, WHALE, FIN, TAIL, SHADE, HEART,
        STATUE_BASE, BOX, WELL, FLOWERS, POD, GIRL_HEAD, GIRL_HAIR, FACE, MURAL, LETTER,
    );
    // Split in two, since the compiler limits how deep a macro may nest.
    ids!(HALF, COUNT;
        POND, SNOWPINE, SNOWPINE_FAR, ICE, ICE_SHEET, CABIN, SNOWMAN, CAMPFIRE, RAIL, ENGINE, CAR, STATION, COAL, MAIL,
        CACTUS, PALM, BONES, PILLAR, HOURGLASS, SHELF, OBELISK, TENT, JAR, SAND_SLAB, TIME_SLAB, DEADTREE, DEADTREE_FAR,
        PUMPKIN, FROWN, GRAVE, MANOR, CROOKLAMP, GHOST, TILE, CORAL_RED, CORAL_GOLD, CORAL_VIOLET, KELP, CLAM, WRECK,
        JELLY, EYEBALL, EYELID, BLOCK_A, BLOCK_B, BLOCK_C, STREETLAMP, VENDING, PIPES, MAST, UMBRELLA, NEON, SCRAP,
        BUSSTOP, PLATE, PENGUIN, FENNEC, SCRAPBOT, CONDUCTOR, CHESTNUT, RAINCOAT, DISH, BED, EMBER, FLAME,
    );
    // What stands in the garden of light.
    ids!(COUNT, FOLK3; ORB_MIRROR, ORB_GOLD, ORB_GLASS, PLAZA, TALL_MIRROR, PRISM, KKAMI,);
    // Folk and creatures of the third part, and its things, in the order in which `models3` makes them.
    ids!(FOLK3, THINGS3;
        OTTER, OTTER_FLOAT, MOLE, SNAIL, SHEEP, IMP, IMP_EYES, CAP_PINE, CAP_WALNUT, CAP_BERRY, CAP_CLOVER, CAP_SHELL, CAP_BELL,
        BUNNY, FROG, DUCK, HEDGEHOG, CAT, SQUIRREL, TURTLE, CRAB, OWL, SALAMANDER, FISH, BIRD, BIRD_WING, BUTTERFLY_WING, STARBABY,
    );
    ids!(THINGS3, DREAM3;
        STILT_HUT, BOAT, LOOM, LILYPAD, LOTUS, PIER, BUNTING, PAPER_LANTERN, SHELL_GATE, GLASS_PAD, CATTAILS,
        LAVA, ANVIL, FORGE, CART, GEAR, BASALT, ORE, MOLE_HOUSE, BELLOWS, MINE_FRAME, CHIMNEY,
        FERN, GLOWCAP, GLOWVINE, GIANT_TREE, HAYSTACK, SPOREPUFF, SHELL_HUT, NEST, TROUGH,
    );
    ids!(DREAM3, ALL;
        TOYBLOCK, PAPERSTAR, MOONBED, BALLOON, KITE, BOOKSTACK, TEACUP, STAIR, DREAM_DOOR, CLOCKFACE, PILLOW, BLANKET, MUSICBOX, NIGHT_HAND, NIGHT_LID,
        HOT_AIR, SWING, PICNIC, BENCH, WINDCHIME, FLOWERPOT, SPROUT, STARBUD, STARFLOWER, CAMERA, SOUP_POT,
        // Made in `models3` itself.
        NIGHT_EYE, SKEIN, CART_TRACK, NIGHT_SKIN, SNOWBALL, WORM, WORM_BOOK,
        CRANE, PULLEY, JAW, MAGNET, ROD, OVEN, PANCAKE, BUTTER, BREAD, STUMP_TABLE, SPLAT,
    );
}

fn leaves(m: &mut Meshes, p: Pen, blobs: &[[f32; 4]], sides: u32, rows: u32, low: u32, high: u32) {
    let first = m.nv;
    for (i, b) in blobs.iter().enumerate() {
        let q = p.at(b[0], b[1], b[2]).size(b[3], b[3] * 0.88, b[3]).part(1 + i as u32);
        m.lump(&q, sides, rows, 0.34, 2.3, i as f32 * 3.7 + b[0]);
    }
    m.tint_by_height(first, low, high);
}

const CROWN: [[f32; 4]; 8] = [[0.0, 4.6, 0.0, 1.75], [1.35, 3.9, 0.3, 1.25], [-1.3, 4.0, 0.4, 1.3], [0.2, 3.8, -1.3, 1.25], [0.1, 3.7, 1.3, 1.15], [0.7, 5.6, -0.3, 1.1], [-0.7, 5.5, 0.4, 1.05], [0.1, 6.3, 0.1, 0.8]];

fn tree(m: &mut Meshes, low: u32, high: u32) {
    for far in [false, true] {
        m.begin();
        let bark = pen(0x7a5642, mat::WOOD);
        if far {
            m.lathe(&bark, 5, &[[0.42, -0.3], [0.24, 1.6], [0.2, 4.0]]);
            leaves(m, pen(0, mat::LEAF), &CROWN[..5], 7, 5, low, high);
        } else {
            m.lathe(&bark, 9, &[[0.75, -0.35], [0.46, 0.12], [0.31, 0.8], [0.26, 1.9], [0.30, 2.9], [0.2, 4.2]]);
            m.lathe(&bark.at(0.1, 2.3, 0.0).roll(-0.9), 6, &[[0.15, 0.0], [0.1, 0.9], [0.06, 1.7]]);
            m.lathe(&bark.at(-0.1, 2.5, 0.0).roll(0.85), 6, &[[0.15, 0.0], [0.1, 0.9], [0.06, 1.7]]);
            for k in 0..4 {
                let a = k as f32 * 1.7 + 0.4;
                m.lathe(&bark.at(sin(a) * 0.3, 0.12, cos(a) * 0.3).yaw(a).pitch(1.95), 5, &[[0.18, 0.0], [0.12, 0.4], [0.02, 0.9]]);
            }
            leaves(m, pen(0, mat::LEAF), &CROWN, 14, 9, low, high);
        }
        m.end();
    }
}

fn mushroom(m: &mut Meshes, cap: u32, spot: u32, gill: u32, glow: bool) {
    m.begin();
    m.lathe(&pen(0xf0e2cc, mat::PLAIN), 12, &[[0.42, -0.2], [0.34, 0.3], [0.24, 1.0], [0.22, 1.7], [0.30, 2.1]]);
    m.lathe(&pen(0xe6d3bd, mat::PLAIN).part(1), 12, &[[0.24, 1.42], [0.5, 1.34], [0.26, 1.55]]);
    let kind = if glow { mat::CRYSTAL } else { mat::PLAIN };
    m.lathe(&pen(gill, mat::PLAIN).part(2), 18, &[[1.55, 2.0], [0.9, 2.16], [0.25, 2.2]]);
    m.lathe(&pen(cap, kind).part(3), 18, &[[1.55, 2.0], [1.66, 2.12], [1.58, 2.42], [1.25, 2.84], [0.75, 3.14], [0.3, 3.28], [0.0, 3.3]]);
    for k in 0..7 {
        let a = k as f32 * 0.9 + 0.3 * sin(k as f32 * 2.0);
        let t = 0.35 + 0.17 * (k % 3) as f32;
        let (r, y) = (1.72 * sin(t * PI * 0.5), 2.02 + 1.26 * cos(t * PI * 0.5));
        m.ball(&pen(spot, mat::PLAIN).part(4).at(sin(a) * r * 0.95, y, cos(a) * r * 0.95).yaw(a).pitch(t * 1.35).size(0.24, 0.08, 0.24), 9, 5);
    }
    m.end();
}

fn house(m: &mut Meshes, cap: u32, dark: u32) {
    m.begin();
    let wall = pen(0xf6ead3, mat::PLAIN);
    m.lathe(&wall, 20, &[[2.5, -0.6], [2.42, 0.3], [2.1, 1.6], [1.95, 2.9], [2.1, 3.5]]);
    m.lathe(&pen(0xcbb08e, mat::ROCK).part(1), 20, &[[2.62, -0.6], [2.66, 0.2], [2.5, 0.42], [2.3, 0.44]]);
    m.lathe(&pen(0xe7cfa8, mat::PLAIN).part(2), 24, &[[4.1, 3.25], [2.6, 3.55], [1.6, 3.6]]);
    m.lathe(&pen(cap, mat::PLAIN).part(3), 24, &[[4.1, 3.25], [4.28, 3.5], [4.1, 4.1], [3.4, 5.0], [2.3, 5.75], [1.1, 6.2], [0.0, 6.32]]);
    for k in 0..9 {
        let a = k as f32 * 0.74 + 0.2;
        let t = 0.32 + 0.2 * (k % 3) as f32;
        let (r, y) = (4.2 * sin(t * PI * 0.5), 3.4 + 2.86 * cos(t * PI * 0.5));
        m.ball(&pen(0xfff6e2, mat::PLAIN).part(4).at(sin(a) * r * 0.97, y, cos(a) * r * 0.97).yaw(a).pitch(t * 1.35).size(0.58, 0.14, 0.58), 11, 5);
    }
    // Door, step, windows, chimney.
    let wood = pen(0x9a6240, mat::WOOD);
    m.dome(&wood.part(5).at(0.0, 1.0, 2.02).size(0.78, 1.05, 0.34), 14, 8, 0.0, 1.0);
    m.cube(&wood.part(5).at(0.0, 0.45, 2.1).size(0.76, 0.62, 0.24));
    m.ball(&pen(0xf2c14e, mat::SHELL).part(6).at(0.45, 0.9, 2.42).size(0.08, 0.08, 0.08), 7, 5);
    m.torus(&pen(dark, mat::WOOD).part(6).at(0.0, 1.0, 2.12).pitch(1.5708).size(0.84, 1.0, 1.1), 1.0, 0.1, 16, 5);
    m.lathe(&pen(0xb7a48d, mat::ROCK).part(7).at(0.0, -0.05, 2.9), 12, &[[0.95, -0.4], [0.95, 0.12], [0.0, 0.14]]);
    for (a, y) in [(1.15f32, 1.9f32), (-1.15, 1.9), (3.14, 1.9)] {
        let r = 2.02;
        let q = pen(0xffd27a, mat::GLOW).part(8).at(sin(a) * r, y, cos(a) * r).yaw(a);
        m.ball(&q.size(0.46, 0.46, 0.16), 12, 6);
        m.torus(&q.ink(dark).of(mat::WOOD).part(9).pitch(1.5708).size(0.5, 0.8, 0.5), 1.0, 0.16, 14, 5);
        m.cube(&q.ink(dark).of(mat::WOOD).part(9).at(0.0, 0.0, 0.12).size(0.035, 0.45, 0.06));
        m.cube(&q.ink(dark).of(mat::WOOD).part(9).at(0.0, 0.0, 0.12).size(0.45, 0.035, 0.06));
    }
    m.lathe(&pen(0xb9917a, mat::ROCK).part(10).at(1.9, 4.8, -0.9), 9, &[[0.42, 0.0], [0.38, 1.5], [0.5, 1.5], [0.5, 1.75], [0.0, 1.76]]);
    m.end();
}

pub fn build(m: &mut Meshes) {
    make(m);
    crate::models2::make(m);
    crate::models3::make(m);
    // Mirrored for the left side.
    m.mesh[id::FIN].two = 1;
}

fn make(m: &mut Meshes) {
    tree(m, 0x3f8f4c, 0x9ad65c);
    tree(m, 0xd9709a, 0xffd0dc);
    tree(m, 0xd98a3c, 0xffdf7a);
    // Pines.
    for far in [false, true] {
        m.begin();
        let sides = if far { 7 } else { 13 };
        m.lathe(&pen(0x6e4d3d, mat::WOOD), if far { 5 } else { 8 }, &[[0.4, -0.3], [0.25, 0.8], [0.12, 5.0]]);
        let first = m.nv;
        for k in 0..4 {
            let (y, r) = (1.3 + k as f32 * 1.35, 1.75 - k as f32 * 0.38);
            let q = pen(0, mat::LEAF).part(1 + k as u32).at(0.0, y, 0.0).yaw(k as f32);
            m.lathe(&q, sides, &[[r * 0.35, 0.25], [r, -0.1], [r * 0.92, 0.22], [r * 0.55, 1.0], [r * 0.2, 1.75], [0.0, 2.0]]);
        }
        m.tint_by_height(first, 0x2f7a58, 0x7cc46a);
        m.end();
    }
    m.begin();
    leaves(m, pen(0, mat::LEAF), &[[0.0, 0.35, 0.0, 0.7], [0.6, 0.25, 0.2, 0.5], [-0.55, 0.25, 0.25, 0.52], [0.1, 0.25, -0.5, 0.48]], 10, 7, 0x3c8a4a, 0x93cf5e);
    m.end();
    m.begin();
    m.lump(&pen(0x9c97a6, mat::ROCK).at(0.0, 0.25, 0.0).size(0.9, 0.62, 0.75), 12, 8, 0.55, 1.6, 4.0);
    m.lump(&pen(0x8d889a, mat::ROCK).part(1).at(0.8, 0.1, 0.35).size(0.42, 0.34, 0.4), 9, 6, 0.5, 1.7, 9.0);
    m.end();
    m.begin();
    m.lump(&pen(0xa39a9c, mat::ROCK).at(0.0, 1.1, 0.0).size(2.1, 1.9, 1.8), 18, 12, 0.62, 1.5, 17.0);
    m.lump(&pen(0x928b98, mat::ROCK).part(1).at(1.7, 0.4, 0.8).size(1.0, 0.9, 1.0), 12, 8, 0.55, 1.7, 23.0);
    m.end();
    // A log on its side, a meter high at most.
    m.begin();
    let bark = pen(0x7d5a45, mat::WOOD);
    m.lathe(&bark.at(-2.2, 0.42, 0.0).roll(-1.5708), 12, &[[0.46, 0.0], [0.48, 0.3], [0.44, 2.2], [0.46, 4.4]]);
    m.lathe(&pen(0xe3bd8c, mat::WOOD).part(1).at(2.2, 0.42, 0.0).roll(-1.5708), 12, &[[0.44, 0.0], [0.0, 0.02]]);
    m.lathe(&pen(0xe3bd8c, mat::WOOD).part(1).at(-2.2, 0.42, 0.0).roll(1.5708), 12, &[[0.44, 0.0], [0.0, 0.02]]);
    m.ball(&pen(0x6fb055, mat::PLAIN).part(2).at(0.4, 0.8, 0.0).size(0.8, 0.12, 0.4), 10, 5);
    m.end();
    mushroom(m, 0xe2574c, 0xfff4e0, 0xf3d9bf, false);
    mushroom(m, 0x4fb3d9, 0xc8f7ff, 0xa8dfe8, true);
    // Reeds by the water.
    m.begin();
    for k in 0..7 {
        let a = k as f32 * 2.4;
        let r = 0.08 + 0.05 * k as f32;
        m.lathe(&pen(0x5d9b73, mat::LEAF).at(sin(a) * r, 0.0, cos(a) * r).yaw(a).pitch(0.12 + 0.03 * k as f32), 4, &[[0.035, -0.1], [0.03, 0.8], [0.0, 1.5 + 0.1 * k as f32]]);
    }
    m.lathe(&pen(0x8a5a3c, mat::WOOD).part(1).at(0.05, 1.2, 0.0), 6, &[[0.0, 0.0], [0.07, 0.05], [0.07, 0.4], [0.0, 0.45]]);
    m.end();
    // Crystals.
    for c in [0x5fe3e6, 0xf08ad0] {
        m.begin();
        m.gem(&pen(c, mat::CRYSTAL).at(0.0, -0.3, 0.0), 3.6, 0.55);
        m.gem(&pen(c, mat::CRYSTAL).part(1).at(0.5, -0.2, 0.2).roll(-0.42), 2.3, 0.36);
        m.gem(&pen(c, mat::CRYSTAL).part(2).at(-0.45, -0.2, 0.1).roll(0.5), 2.0, 0.34);
        m.gem(&pen(c, mat::CRYSTAL).part(3).at(0.0, -0.2, -0.5).pitch(-0.5), 1.7, 0.30);
        m.gem(&pen(c, mat::CRYSTAL).part(4).at(0.1, -0.2, 0.55).pitch(0.55), 1.2, 0.24);
        m.end();
    }
    m.begin();
    m.gem(&pen(0x9af3ff, mat::CRYSTAL).at(0.0, -0.1, 0.0), 0.9, 0.16);
    m.gem(&pen(0x9af3ff, mat::CRYSTAL).part(1).at(0.16, -0.1, 0.05).roll(-0.5), 0.6, 0.11);
    m.end();
    // Ruins.
    let stone = pen(0xcfc6b8, mat::ROCK);
    m.begin();
    for s in [-1.0f32, 1.0] {
        m.lathe(&stone.at(s * 2.0, 0.0, 0.0), 10, &[[0.75, -0.4], [0.75, 0.35], [0.55, 0.5], [0.5, 3.2], [0.62, 3.4], [0.7, 3.7]]);
    }
    for k in 0..7 {
        let a = (k as f32 - 3.0) * 0.46;
        m.cube(&stone.part(1 + k as u32).at(sin(a) * 2.0, 3.6 + cos(a) * 1.75, 0.0).roll(-a).size(0.47, 0.38, 0.55));
    }
    m.end();
    m.begin();
    m.lathe(&stone, 12, &[[0.8, -0.4], [0.8, 0.3], [0.62, 0.42], [0.55, 0.6], [0.5, 4.2], [0.6, 4.4], [0.78, 4.55], [0.78, 4.9], [0.0, 4.92]]);
    m.end();
    m.begin();
    m.lathe(&stone, 11, &[[0.8, -0.4], [0.8, 0.3], [0.62, 0.42], [0.55, 0.6], [0.52, 1.5], [0.3, 1.85], [0.0, 1.7]]);
    m.end();
    m.begin();
    m.cube(&stone.at(0.0, 0.45, 0.0).size(0.8, 0.5, 0.55));
    m.end();
    // A round stone slab whose top is at the origin.
    m.begin();
    m.lathe(&stone, 22, &[[0.0, -0.9], [0.62, -0.75], [0.86, -0.42], [0.98, -0.16], [1.0, -0.04], [0.95, 0.0], [0.0, 0.0]]);
    m.torus(&pen(0x8fa9b8, mat::ROCK).part(1).at(0.0, 0.0, 0.0).size(1.0, 0.25, 1.0), 0.66, 0.05, 22, 5);
    m.end();
    // A lantern, whose glass is at 1.55.
    m.begin();
    m.lathe(&stone.ink(0xa79c92), 9, &[[0.34, -0.3], [0.34, 0.14], [0.2, 0.26], [0.1, 0.3]]);
    m.lathe(&pen(0x6b4a3a, mat::WOOD).part(1), 7, &[[0.075, 0.2], [0.06, 1.22], [0.16, 1.3]]);
    m.ball(&pen(0xffc95c, mat::LAMP).part(2).at(0.0, 1.56, 0.0).size(0.25, 0.27, 0.25), 14, 9);
    m.lathe(&pen(0x5b4036, mat::WOOD).part(3), 9, &[[0.34, 1.76], [0.3, 1.83], [0.1, 1.98], [0.05, 2.1], [0.0, 2.12]]);
    m.end();
    // A great beacon.
    m.begin();
    m.lathe(&stone, 16, &[[2.6, -0.6], [2.6, 0.25], [2.2, 0.3], [2.1, 0.62], [1.5, 0.66], [1.2, 1.1], [0.85, 1.4], [0.8, 2.3], [1.3, 2.7], [1.35, 2.95], [0.0, 2.96]]);
    for k in 0..4 {
        let a = k as f32 * 1.5708 + 0.785;
        m.lathe(&pen(0x8a6b57, mat::WOOD).part(1).at(sin(a) * 1.1, 2.9, cos(a) * 1.1).yaw(a).pitch(-0.18), 6, &[[0.12, 0.0], [0.09, 2.6], [0.12, 2.8]]);
    }
    m.ball(&pen(0xffcf6a, mat::LAMP).part(2).at(0.0, 4.2, 0.0).size(0.95, 1.1, 0.95), 18, 12);
    m.lathe(&pen(0x557a8c, mat::SHELL).part(3), 14, &[[1.4, 5.5], [1.3, 5.7], [0.7, 6.2], [0.2, 6.6], [0.08, 7.3], [0.0, 7.35]]);
    m.end();
    house(m, 0xe0604f, 0x8c4a3a);
    house(m, 0x5a8fd0, 0x4a5f8c);
    house(m, 0xf0a63e, 0x96602c);
    m.begin();
    for k in 0..3 {
        let x = k as f32 - 1.0;
        m.lathe(&pen(0xb98a5e, mat::WOOD).at(x, 0.0, 0.0), 6, &[[0.09, -0.3], [0.09, 0.85], [0.0, 0.98]]);
    }
    for y in [0.35, 0.68] {
        m.cube(&pen(0xc99a6a, mat::WOOD).part(1).at(0.0, y, 0.0).size(1.2, 0.055, 0.04));
    }
    m.end();
    m.begin();
    m.lathe(&pen(0x9a6e4b, mat::WOOD), 6, &[[0.1, -0.3], [0.09, 1.7], [0.0, 1.8]]);
    m.cube(&pen(0xd9ab74, mat::WOOD).part(1).at(0.18, 1.35, 0.08).yaw(0.1).size(0.62, 0.2, 0.045));
    m.end();
    m.begin();
    m.cube(&pen(0xc4935f, mat::WOOD).at(0.0, -0.08, 0.0).size(1.3, 0.08, 0.24));
    m.end();
    // A windmill; its sails turn about 7.6 up, 1.5 in front.
    m.begin();
    m.lathe(&pen(0xf1e7d2, mat::PLAIN), 14, &[[2.1, -0.6], [2.0, 0.4], [1.55, 4.2], [1.3, 6.8]]);
    m.lathe(&pen(0xb9a892, mat::ROCK).part(1), 14, &[[2.25, -0.6], [2.25, 0.5], [2.02, 0.7]]);
    m.lathe(&pen(0x3f9fa8, mat::PLAIN).part(2), 14, &[[1.2, 6.5], [1.66, 6.6], [1.5, 7.3], [0.9, 8.4], [0.2, 9.2], [0.0, 9.3]]);
    m.lathe(&pen(0x7a5642, mat::WOOD).part(3).at(0.0, 7.6, 0.8).pitch(1.5708), 8, &[[0.16, 0.0], [0.16, 0.9], [0.0, 0.92]]);
    m.dome(&pen(0x9a6240, mat::WOOD).part(4).at(0.0, 0.9, 1.72).size(0.62, 0.95, 0.3), 12, 7, 0.0, 1.0);
    m.end();
    m.begin();
    for k in 0..4 {
        let q = pen(0x8a6249, mat::WOOD).roll(k as f32 * 1.5708);
        m.cube(&q.at(0.0, 2.2, 0.0).size(0.07, 2.2, 0.06));
        m.cube(&q.ink(0xfff3dc).of(mat::CLOTH).part(1).at(0.46, 2.55, 0.02).size(0.42, 1.65, 0.025));
        m.cube(&q.ink(0xe2574c).of(mat::CLOTH).part(2).at(0.46, 4.0, 0.03).size(0.42, 0.18, 0.03));
    }
    m.ball(&pen(0xf2c14e, mat::SHELL).part(3).size(0.28, 0.28, 0.2), 10, 6);
    m.end();
    m.begin();
    m.torus(&pen(0xffd76a, mat::GLOW).pitch(1.5708), 1.9, 0.13, 30, 7);
    m.end();
    m.begin();
    m.lathe(&stone, 10, &[[0.7, -0.3], [0.7, 0.2], [0.4, 0.35], [0.22, 0.5], [0.2, 0.95]]);
    m.torus(&pen(0xd9b25a, mat::SHELL).part(1).at(0.0, 1.7, 0.0).pitch(1.5708), 0.78, 0.09, 22, 6);
    m.lathe(&pen(0xbfe9f5, mat::CRYSTAL).part(2).at(0.0, 1.7, -0.05).pitch(1.5708), 22, &[[0.76, 0.0], [0.74, 0.1], [0.0, 0.11]]);
    m.lathe(&pen(0x8a7a9c, mat::SHELL).part(3).at(0.0, 1.7, 0.05).pitch(-1.5708), 22, &[[0.76, 0.0], [0.7, 0.06], [0.0, 0.08]]);
    m.end();
    m.begin();
    m.lathe(&stone, 10, &[[0.8, -0.3], [0.8, 0.3], [0.45, 0.5], [0.4, 1.15]]);
    m.ball(&pen(0xffe28a, mat::LAMP).part(1).at(0.0, 1.7, 0.0).size(0.5, 0.5, 0.5), 14, 9);
    m.end();
    m.begin();
    m.lathe(&stone, 10, &[[0.8, -0.3], [0.8, 0.3], [0.45, 0.5], [0.4, 1.0]]);
    m.gem(&pen(0x8feaff, mat::CRYSTAL).part(1).at(0.0, 0.95, 0.0), 1.7, 0.42);
    m.end();
    m.begin();
    m.cube(&stone.at(0.0, 2.1, 0.0).size(1.7, 2.4, 0.3));
    m.torus(&pen(0x7fd6e6, mat::GLOW).part(1).at(0.0, 2.3, 0.32).pitch(1.5708), 0.9, 0.07, 24, 5);
    m.gem(&pen(0x7fd6e6, mat::GLOW).part(1).at(0.0, 1.8, 0.3), 1.0, 0.16);
    m.end();
    m.begin();
    m.lathe(&stone, 9, &[[0.5, -0.3], [0.5, 0.1], [0.3, 0.2]]);
    m.gem(&pen(0xffffff, mat::CRYSTAL).part(1), 1.9, 0.34);
    m.end();
    // The lighthouse, 40 tall. Ledges are separate.
    m.begin();
    m.lathe(&pen(0xf3ece0, mat::ROCK), 28, &[[7.4, -2.0], [7.2, 0.6], [6.2, 1.2], [5.6, 8.0], [5.0, 18.0], [4.5, 28.0], [4.2, 37.0], [4.6, 38.0]]);
    for y in [6.0f32, 14.5, 23.0, 31.5] {
        let r = 6.0 - y * 0.05;
        m.lathe(&pen(0x7fa6bd, mat::ROCK).part(1), 28, &[[r - 0.35, y], [r + 0.12, y + 0.1], [r + 0.08, y + 1.2], [r - 0.45, y + 1.3]]);
    }
    for k in 0..9 {
        let a = k as f32 * 2.1;
        let y = 4.0 + k as f32 * 3.7;
        let r = 6.0 - y * 0.05;
        m.ball(&pen(0xffd98c, mat::GLOW).part(2).at(sin(a) * r * 0.97, y, cos(a) * r * 0.97).yaw(a).size(0.45, 0.8, 0.14), 10, 6);
    }
    m.end();
    m.begin();
    m.lathe(&pen(0xe9dfcf, mat::ROCK), 28, &[[4.0, -1.6], [10.4, -0.7], [11.2, -0.35], [11.2, 0.0], [0.0, 0.0]]);
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        m.lathe(&pen(0xc9b18a, mat::SHELL).part(1).at(sin(a) * 10.8, 0.0, cos(a) * 10.8), 6, &[[0.16, 0.0], [0.1, 0.9], [0.0, 1.05]]);
    }
    m.torus(&pen(0xc9b18a, mat::SHELL).part(1).at(0.0, 0.8, 0.0), 10.8, 0.06, 40, 5);
    m.end();
    m.begin();
    m.lathe(&pen(0xb9ab98, mat::ROCK), 16, &[[2.0, 0.0], [2.0, 0.5], [1.2, 0.8], [1.0, 1.5]]);
    m.ball(&pen(0xffe39a, mat::LAMP).part(1).at(0.0, 3.4, 0.0).size(1.9, 2.1, 1.9), 22, 14);
    m.lathe(&pen(0x4a7f96, mat::SHELL).part(2), 18, &[[2.7, 5.9], [2.5, 6.2], [1.4, 7.2], [0.4, 7.9], [0.12, 9.4], [0.0, 9.5]]);
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        m.lathe(&pen(0xc9b18a, mat::SHELL).part(3).at(sin(a) * 2.3, 0.4, cos(a) * 2.3), 5, &[[0.1, 0.0], [0.08, 5.6]]);
    }
    m.end();
    // A step for the climb, whose top is at the origin.
    m.begin();
    m.lathe(&pen(0xe6dccb, mat::ROCK), 14, &[[0.0, -0.8], [0.7, -0.55], [0.97, -0.2], [1.0, -0.05], [0.94, 0.0], [0.0, 0.0]]);
    m.end();
    // Things to pick up.
    m.begin();
    m.ball(&pen(0xffe27a, mat::GLOW).size(0.15, 0.19, 0.15), 9, 6);
    m.dome(&pen(0xc98a4a, mat::WOOD).part(1).at(0.0, 0.03, 0.0).size(0.18, 0.18, 0.18), 9, 4, 0.52, 1.0);
    m.end();
    m.begin();
    m.gem(&pen(0xffb0e0, mat::CRYSTAL).at(0.0, 0.0, 0.0), 0.62, 0.2);
    m.gem(&pen(0xffb0e0, mat::CRYSTAL).pitch(PI), 0.42, 0.2);
    m.end();

    // The robot. Its front is +z.
    {
        use crate::heroes::*;
        head(m);
        cap(m);
        bulb(m);
        body(m);
        arm(m);
        hand(m);
        leg(m);
        foot(m);
    }
    // A leaf that serves as a wing, reaching out along +x.
    m.begin();
    {
        let p = pen(0x7fd05e, mat::CLOTH);
        let first = m.nv as u32;
        for r in 0..9 {
            let t = r as f32 / 8.0;
            let w = 0.36 * sin(sat(t * 0.96 + 0.04) * PI).sqrt() * (1.0 - 0.25 * t);
            for s in 0..5 {
                let k = s as f32 / 2.0 - 1.0;
                let q = v3(t * 1.35, 0.16 * sin(t * 2.4) - abs(k) * 0.05, k * w);
                m.vert(&p, q, v3(-0.1, 1.0, k * 0.25), t, k, if s == 2 { hex(0xc4ee8a) } else { p.c });
            }
        }
        m.grid(first, 9, 5);
        for k in m.mesh[m.nm].v0 as usize..m.nv {
            m.verts[k].n = -m.verts[k].n;
        }
    }
    let k = m.end();
    m.mesh[k].two = 1;
    crate::heroes::bag(m);
    crate::heroes::scarf(m);
    crate::heroes::strip(m);

    // The cloud friend.
    m.begin();
    for (i, b) in [[0.0f32, 0.0, 0.0, 0.36], [0.28, -0.05, 0.0, 0.25], [-0.28, -0.05, 0.0, 0.25], [0.12, 0.2, -0.02, 0.24], [-0.14, 0.17, -0.03, 0.22], [0.0, -0.1, -0.2, 0.26]].iter().enumerate() {
        m.lump(&pen(0xffffff, mat::PUFF).part(i as u32 % 2).at(b[0], b[1], b[2]).size(b[3], b[3] * 0.95, b[3]), 14, 10, 0.12, 2.0, i as f32);
    }
    m.end();
    m.begin();
    for s in [-1.0f32, 1.0] {
        m.ball(&pen(0x2b2b44, mat::PLAIN).part(1).at(s * 0.12, 0.02, 0.345).size(0.038, 0.058, 0.02), 9, 6);
        m.ball(&pen(0xffffff, mat::GLOW).part(1).at(s * 0.12 - 0.012, 0.042, 0.362).size(0.013, 0.016, 0.008), 6, 4);
        m.ball(&pen(0xffa3ae, mat::PLAIN).part(2).at(s * 0.2, -0.05, 0.31).size(0.05, 0.03, 0.02), 8, 5);
    }
    m.ball(&pen(0x2b2b44, mat::PLAIN).part(3).at(0.0, -0.045, 0.355).size(0.022, 0.014, 0.012), 7, 4);
    m.end();
    crate::heroes::folk(m, false);
    crate::heroes::folk(m, true);
    // The girl in the fox mask.
    crate::heroes::dress(m);
    m.begin();
    m.ball(&pen(0xfffaf0, mat::SHELL).at(0.0, 0.0, 0.06).size(0.29, 0.28, 0.22), 18, 11);
    m.lathe(&pen(0xfffaf0, mat::SHELL).at(0.0, -0.06, 0.2).pitch(1.45), 12, &[[0.13, 0.0], [0.09, 0.12], [0.03, 0.2], [0.0, 0.21]]);
    m.ball(&pen(0x2b2434, mat::PLAIN).part(1).at(0.0, -0.045, 0.41).size(0.028, 0.022, 0.02), 7, 5);
    for s in [-1.0f32, 1.0] {
        m.lathe(&pen(0xfffaf0, mat::SHELL).part(2).at(s * 0.17, 0.18, 0.04).roll(-s * 0.3), 6, &[[0.1, 0.0], [0.06, 0.14], [0.0, 0.27]]);
        m.lathe(&pen(0xe5484d, mat::PLAIN).part(3).at(s * 0.17, 0.2, 0.075).roll(-s * 0.3), 5, &[[0.06, 0.0], [0.035, 0.1], [0.0, 0.18]]);
        m.ball(&pen(0x2b2434, mat::PLAIN).part(4).at(s * 0.115, 0.03, 0.262).roll(s * 0.5).size(0.066, 0.016, 0.02), 9, 5);
        for k in 0..2 {
            m.ball(&pen(0xe5484d, mat::PLAIN).part(5).at(s * 0.2, -0.06 - 0.055 * k as f32, 0.225 - 0.012 * k as f32).roll(-s * 0.3).size(0.07, 0.011, 0.015), 8, 4);
        }
        m.ball(&pen(0xe5484d, mat::PLAIN).part(6).at(s * 0.06, 0.15, 0.255).roll(-s * 0.4).size(0.03, 0.05, 0.015), 7, 5);
    }
    m.end();
    // The whale that swims in the sky, nose towards +z.
    m.begin();
    {
        let first = m.nv as u32;
        let p = pen(0x4f86c4, mat::SHELL);
        let (rows, cols) = (22u32, 24u32);
        for r in 0..rows + 1 {
            let t = r as f32 / rows as f32;
            let z = mix(-11.0, 9.0, t);
            let wide = 3.7 * (sin(clamp(t * 1.02 - 0.0, 0.0, 1.0) * PI * 0.5 + 0.02) * {
                // A round head.
                let q = max(t - 0.70, 0.0) / 0.30;
                (1.0 - q * q).max(0.0004).sqrt()
            }).max(0.02);
            let wide = max(wide, 0.35 * (1.0 - t));
            for c in 0..cols + 1 {
                let a = c as f32 / cols as f32 * TAU;
                let (s, k) = (sin(a), cos(a));
                let belly = k < -0.25;
                let q = v3(-s * wide, k * wide * 0.82 + 0.9 * (1.0 - t) * (1.0 - t), z);
                let paint = if belly { hex(0xf1f2ea) } else { mix_color(hex(0x6fa6de), hex(0x2f5aa6), smooth(-0.3, 0.7, k)) };
                m.vert(&p, q, v3(-s, k * 1.2, (t - 0.55) * 0.8), t, a, paint);
            }
        }
        m.grid(first, rows + 1, cols + 1);
        m.soften(first, 0.8);
        for s in [-1.0f32, 1.0] {
            m.ball(&pen(0x20243c, mat::SHELL).part(1).at(s * 3.12, 0.15, 5.5).size(0.24, 0.36, 0.30), 10, 7);
            m.ball(&pen(0xffffff, mat::GLOW).part(1).at(s * 3.32, 0.30, 5.62).size(0.07, 0.09, 0.07), 6, 5);
        }
        // Moss and small trees on its back.
        m.lump(&pen(0x7fc45e, mat::LEAF).part(2).at(0.0, 2.75, -0.4).size(2.0, 0.55, 3.6), 14, 8, 0.25, 1.5, 3.0);
        m.lump(&pen(0x9ad65c, mat::LEAF).part(3).at(0.8, 3.6, -2.4).size(0.7, 0.7, 0.7), 10, 7, 0.3, 2.0, 8.0);
        m.lump(&pen(0xffb7cf, mat::LEAF).part(4).at(-0.9, 3.7, -1.6).size(0.8, 0.75, 0.8), 10, 7, 0.3, 2.0, 5.0);
    }
    m.end();
    m.begin();
    m.lump(&pen(0x4b80c0, mat::SHELL).at(1.9, 0.0, -0.5).yaw(0.35).size(2.2, 0.22, 0.95), 14, 8, 0.1, 1.0, 2.0);
    m.end();
    m.begin();
    for s in [-1.0f32, 1.0] {
        m.lump(&pen(0x4b80c0, mat::SHELL).at(s * 1.5, 0.0, -1.0).yaw(s * 0.55).size(1.9, 0.2, 0.85), 13, 8, 0.1, 1.0, 2.0);
    }
    m.end();
    // A shade of the Hush.
    crate::heroes::shade(m);
    m.begin();
    m.lump(&pen(0x120a22, mat::SHADE), 22, 14, 0.5, 2.2, 6.0);
    m.end();
    m.begin();
    m.lathe(&stone, 12, &[[0.75, -0.3], [0.75, 0.16], [0.6, 0.2], [0.55, 0.5], [0.7, 0.55], [0.7, 0.7], [0.0, 0.7]]);
    m.end();
    m.begin();
    m.cube(&pen(0xc4935f, mat::WOOD).at(0.0, 0.42, 0.0).size(0.42, 0.42, 0.42));
    for s in [-1.0f32, 1.0] {
        m.cube(&pen(0x8a6249, mat::WOOD).part(1).at(s * 0.38, 0.42, 0.0).size(0.07, 0.45, 0.45));
    }
    m.end();
    m.begin();
    m.lathe(&stone, 14, &[[1.2, -0.3], [1.2, 0.8], [0.95, 0.85], [0.92, 0.3], [0.0, 0.3]]);
    m.lathe(&pen(0x5fb7d9, mat::WATER).part(1), 14, &[[0.92, 0.5], [0.0, 0.5]]);
    for s in [-1.0f32, 1.0] {
        m.cube(&pen(0x8a6249, mat::WOOD).part(2).at(s * 1.05, 1.4, 0.0).size(0.08, 0.8, 0.08));
    }
    m.lathe(&pen(0xe2574c, mat::PLAIN).part(3), 10, &[[1.55, 2.1], [1.4, 2.25], [0.0, 3.0]]);
    m.end();
    m.begin();
    for k in 0..9 {
        let a = k as f32 * 2.4;
        let r = 0.16 * (k as f32).sqrt();
        let h = 0.35 + 0.05 * (k % 4) as f32;
        let c = [0xfff3e0, 0xffd257, 0xff9fb6, 0xb9a0f0][k % 4];
        m.lathe(&pen(0x4f9a52, mat::BLADE - 1 + 2).at(sin(a) * r, 0.0, cos(a) * r), 3, &[[0.015, -0.05], [0.012, h]]);
        m.lathe(&pen(c, mat::PLAIN).at(sin(a) * r, h, cos(a) * r).pitch(0.35).yaw(a), 7, &[[0.02, 0.0], [0.11, 0.05], [0.085, 0.045], [0.0, 0.02]]);
        m.ball(&pen(0xffc83c, mat::PLAIN).at(sin(a) * r, h + 0.045, cos(a) * r).size(0.032, 0.025, 0.032), 6, 4);
    }
    let k = m.end();
    m.mesh[k].two = 1;
    // The pod that the robot fell in.
    m.begin();
    m.dome(&pen(0xdfe6ee, mat::SHELL).roll(0.5).size(1.25, 1.35, 1.25), 20, 9, 0.0, 0.62);
    m.dome(&pen(0x3a4666, mat::PLAIN).part(1).roll(0.5).size(1.18, 1.28, 1.18), 20, 5, 0.5, 0.62);
    m.torus(&pen(0xe07a5a, mat::SHELL).part(2).roll(0.5).at(0.0, 0.47, 0.0), 1.17, 0.09, 24, 6);
    m.lathe(&pen(0x7f8aa3, mat::SHELL).part(3).roll(0.5).at(0.95, -0.6, 0.0).roll(-2.0), 8, &[[0.2, 0.0], [0.16, 0.5], [0.28, 0.7], [0.0, 0.72]]);
    let k = m.end();
    m.mesh[k].two = 1;
    // Without the mask.
    crate::heroes::girl_head(m);
    crate::heroes::girl_hair(m);
    crate::heroes::face(m);
    // An old painting on a wall: a round star on a tower, and six pairs of small feet.
    m.begin();
    m.cube(&stone.at(0.0, 1.7, 0.0).size(2.9, 2.0, 0.28));
    let ink = pen(0x3f6f9a, mat::PLAIN).part(1);
    m.lathe(&ink.at(0.0, 0.9, 0.24).size(1.0, 1.0, 0.25), 8, &[[0.42, 0.0], [0.24, 1.5], [0.36, 1.55], [0.3, 1.75], [0.0, 1.8]]);
    m.ball(&ink.ink(0xffc94a).part(2).at(0.0, 2.95, 0.28).size(0.3, 0.3, 0.06), 12, 7);
    for k in 0..8 {
        m.cube(&ink.ink(0xffc94a).part(2).at(0.0, 2.95, 0.29).roll(k as f32 * 0.7854).at(0.0, 0.5, 0.0).size(0.03, 0.13, 0.02));
    }
    for k in 0..6 {
        let x = -2.3 + k as f32 * 0.92;
        for s in [-1.0f32, 1.0] {
            m.ball(&ink.ink(0xc4604e).part(3).at(x + s * 0.12, 0.42 + 0.06 * s, 0.28).size(0.075, 0.12, 0.03), 7, 5);
        }
    }
    m.end();
    m.begin();
    m.cube(&pen(0xfff8e6, mat::PLAIN).size(0.26, 0.17, 0.02));
    m.ball(&pen(0xe5484d, mat::PLAIN).part(1).at(0.0, 0.0, 0.025).size(0.05, 0.05, 0.02), 8, 5);
    m.end();
    m.begin();
    m.lathe(&pen(0x3aa6b8, mat::WATER), 40, &[[1.0, 0.0], [0.7, 0.0], [0.4, 0.0], [0.0, 0.0]]);
    let first = m.mesh[m.nm].v0 as usize;
    for k in first..m.nv {
        m.verts[k].n = UP;
    }
    m.end();
}
