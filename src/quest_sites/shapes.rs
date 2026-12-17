//! The things of the quests' places that no model in the game's kits shows (a cage, a war drum, a wagon on its side, a
//! nest of dragon eggs ...): built here of simple solids, coloured as the world's painted props are (lighter where they
//! face the sky), and drawn with one material that the painter repaints like every other thing in the world.

use crate::util::*;
use crate::world::meshgen::*;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// What a wagon carries.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Load {
    Empty,
    Sheaves,
    Crates,
    /// a canvas cover over hoops
    Canvas,
}

/// The rock of a place's land, for things made of the stone that lies about there.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Rock {
    /// grey field stone
    Grey,
    /// the ash land's dark rock
    Ash,
    /// mossy jungle stone
    Moss,
    /// pale sandstone
    Sand,
    /// the dragon ridge's black rock
    Black,
    /// frost-grey stone
    Frost,
}

impl Rock {
    fn col(self) -> (LinearRgba, LinearRgba) {
        match self {
            Rock::Grey => (lin(0x6e6a64), lin(0xb4aea4)),
            Rock::Ash => (lin(0x2a221e), lin(0x5e4e44)),
            Rock::Moss => (lin(0x3e5236), lin(0x8a9a6a)),
            Rock::Sand => (lin(0x9a7c56), lin(0xe0c89a)),
            Rock::Black => (lin(0x1e1a1a), lin(0x4a3e3a)),
            Rock::Frost => (lin(0x6a7486), lin(0xe8eef6)),
        }
    }
}

/// The procedural things, each one mesh (cached by this key).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Shape {
    Stump,
    Bread,
    /// green slime draped over a well's rim, puddles of it round about
    SlimeGoo,
    /// a boundary stone with its rune cut in (dark)
    RuneStone,
    /// the rune's strokes, glowing
    RuneGlow,
    /// a tall ritual stone: 0 mossy, 1 reddish, 2 black
    SealStone(u8),
    /// the crack a broken seal leaves in its stone, and chips of it below
    StoneCrack,
    WarDrum,
    DrumSmashed,
    /// a ring of rocks round a spring's basin
    SpringRing(Rock),
    Cairn,
    FrostLotus,
    /// logs stacked in a ring of stones, to burn
    Beacon,
    /// the same, burnt down
    Charred,
    LadderPosts,
    CutRopes,
    GraveHole,
    GraveMound,
    HolyWater,
    MarkerPeg,
    BlessedStake,
    SparkCore,
    BurntRing,
    Cage,
    CageOpen,
    /// embers smouldering in the bark of a sick tree
    EmberSeeds,
    WellBoards,
    GlassShards,
    /// a flat stone set out as a stand
    Plinth,
    Mirror,
    SoundGlass,
    OldWell,
    GlassGlow,
    Nest(Rock),
    ColdEgg,
    Eggs,
    EggShards,
    LavaVent,
    Anvil,
    /// a blanket on the ground and a rolled cloak for a pillow: 0 brown, 1 grey, 2 green
    Bedroll(u8),
    Brazier,
    Rowboat,
    /// a jetty of planks on posts, this many metres long
    Jetty(u8),
    Barge,
    FerryRaft,
    Wagon(Load),
    /// a wagon fallen on its side
    WagonTipped,
    /// a wagon down on one corner, its wheel off
    WagonBroken,
    /// a post coach fallen on its side
    CoachTipped,
    Wheel,
    Sheaf,
    Trough,
    PeltFrame,
    Basket,
    FireRing,
    SeedBeds,
    /// a small hut of logs: 0 thatch, 1 snow on the roof, 2 dark reed
    Hut(u8),
    Cauldron,
    Planks,
    /// goblin arrows stuck in the ground
    Arrows,
    RopeCoil,
    /// a boulder of this rock, about two metres
    Boulder(Rock),
    Reeds,
    // the landmarks the explorations look for
    Throne,
    MineMouth,
    IceGate,
    FrostAltar,
    /// a grave mound with a stone door: snowed over in the north (true), grassed over in the steppe
    Barrow(bool),
    AirHole,
    WhiteStone,
    FallenStone,
    CultAltar,
    /// a stone bridge's pillar, cracked and leaning
    Pillar,
    /// the same, shored up with beams
    PillarPropped,
    /// the bridge's deck from pillar to pillar, this many metres
    BridgeDeck(u8),
    GlassSpikes,
    /// a pool of lava in a crust of black rock
    LavaPool,
}

/// Painted shading: darker below, lighter where it faces the sky (as the world's props are coloured).
fn sh(c: LinearRgba) -> impl Fn(Vec3, Vec3, Vec3) -> [f32; 4] {
    move |_, _, n| mix(c * 0.68, c * 1.12, n.y * 0.5 + 0.5)
}

fn put(mb: &mut MeshBuf, m: &Mesh, tf: Transform, c: LinearRgba) {
    mb.add(m, tf, sh(c));
}

/// A rough lump of stone (a sphere pushed in and out), of these half sizes.
fn lump(size: Vec3, seed: u32) -> Mesh {
    let mut m = ico(1.0, 1);
    if let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = m.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
        for v in p.iter_mut() {
            let k = 0.78 + 0.4 * hash2((v[0] * 10.0) as i32, (v[2] * 10.0 + v[1] * 7.0) as i32, seed);
            v[0] *= k * size.x;
            v[1] *= k * size.y;
            v[2] *= k * size.z;
        }
    }
    m.compute_smooth_normals();
    m
}

fn rock(mb: &mut MeshBuf, at: Vec3, size: Vec3, r: Rock, seed: u32) {
    let (a, b) = r.col();
    mb.add(&lump(size, seed), Transform::from_translation(at).with_rotation(Quat::from_rotation_y(seed as f32 * 1.7)), move |_, _, n| mix(a, b, n.y * 0.5 + 0.35));
}

/// A wheel standing up, turning about x.
fn wheel(mb: &mut MeshBuf, at: Vec3, r: f32) {
    let wood = lin(0x6a4a2c);
    let rim = Quat::from_rotation_z(FRAC_PI_2);
    put(mb, &cyl(r, 0.12, 14), Transform::from_translation(at).with_rotation(rim), wood * 0.8);
    put(mb, &cyl(r * 0.22, 0.2, 8), Transform::from_translation(at).with_rotation(rim), wood * 0.6);
}

fn wagon(mb: &mut MeshBuf, load: Load, wheels: [bool; 4]) {
    let wood = lin(0x8a6440);
    let dark = lin(0x5a3e26);
    put(mb, &cuboid(1.6, 0.12, 3.0), Transform::from_xyz(0.0, 0.9, 0.0), wood);
    for s in [-1.0f32, 1.0] {
        put(mb, &cuboid(0.08, 0.45, 3.0), Transform::from_xyz(s * 0.8, 1.18, 0.0), wood * 0.92);
        put(mb, &cuboid(1.6, 0.45, 0.08), Transform::from_xyz(0.0, 1.18, s * 1.5), wood * 0.92);
    }
    put(mb, &cuboid(1.9, 0.1, 0.1), Transform::from_xyz(0.0, 0.5, 1.0), dark);
    put(mb, &cuboid(1.9, 0.1, 0.1), Transform::from_xyz(0.0, 0.5, -1.0), dark);
    for (k, (x, z)) in [(-0.95, 1.0), (0.95, 1.0), (-0.95, -1.0), (0.95, -1.0)].into_iter().enumerate() {
        if wheels[k] {
            wheel(mb, Vec3::new(x, 0.5, z), 0.5);
        }
    }
    // the shafts, forward and down to where the beast is hitched
    for s in [-0.45f32, 0.45] {
        put(mb, &cuboid(0.08, 0.08, 1.9), Transform::from_xyz(s, 0.72, 2.3).with_rotation(Quat::from_rotation_x(0.12)), dark);
    }
    match load {
        Load::Empty => {}
        Load::Sheaves => {
            let gold = lin(0xd8b048);
            for i in 0..9 {
                let (x, z) = ((i % 3) as f32 * 0.5 - 0.5, (i / 3) as f32 * 0.9 - 0.9);
                put(mb, &cyl(0.22, 0.6, 7), Transform::from_xyz(x, 1.3 + (i % 2) as f32 * 0.15, z).with_rotation(Quat::from_rotation_x(FRAC_PI_2)), gold * (0.9 + 0.1 * (i % 3) as f32));
            }
            for i in 0..4 {
                put(mb, &cyl(0.22, 0.6, 7), Transform::from_xyz(i as f32 * 0.45 - 0.68, 1.68, (i as f32 - 1.5) * 0.4).with_rotation(Quat::from_rotation_x(FRAC_PI_2)), gold);
            }
        }
        Load::Crates => {
            let c = lin(0xa07a48);
            for (x, y, z, s) in [(-0.35, 1.25, -0.8, 0.62), (0.35, 1.25, -0.8, 0.62), (0.0, 1.2, 0.2, 0.55), (0.0, 1.78, -0.8, 0.5), (-0.3, 1.2, 1.0, 0.5)] {
                put(mb, &cuboid(s, s, s), Transform::from_xyz(x, y, z), c);
                put(mb, &cuboid(s + 0.02, 0.06, s + 0.02), Transform::from_xyz(x, y + s * 0.2, z), c * 0.6);
            }
            put(mb, &cyl(0.28, 0.6, 9), Transform::from_xyz(0.45, 1.3, 0.9), lin(0x7a5232));
        }
        Load::Canvas => {
            let canvas = lin(0xe6dcc4);
            for i in 0..9 {
                let a = PI * i as f32 / 8.0;
                let (x, y) = (a.cos() * 0.82, 1.2 + a.sin() * 0.95);
                put(mb, &cuboid(0.36, 0.06, 2.8), Transform::from_xyz(x, y, 0.0).with_rotation(Quat::from_rotation_z(a - FRAC_PI_2)), canvas * (0.92 + 0.08 * a.sin()));
            }
            put(mb, &cuboid(1.2, 0.9, 0.05), Transform::from_xyz(0.0, 1.6, -1.38), canvas * 0.85);
        }
    }
}

fn plank(mb: &mut MeshBuf, at: Vec3, len: f32, yaw: f32, c: LinearRgba) {
    put(mb, &cuboid(0.26, 0.06, len), Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw)), c);
}

fn egg(mb: &mut MeshBuf, at: Vec3, r: f32, c: LinearRgba, lean: f32) {
    mb.add(&ico(r, 2), Transform::from_translation(at).with_rotation(Quat::from_rotation_z(lean)).with_scale(Vec3::new(1.0, 1.35, 1.0)), move |lp, _, n| {
        let k = 0.72 + 0.4 * (n.y * 0.5 + 0.5) + 0.1 * (lp.x * 9.0).sin();
        [c.red * k, c.green * k, c.blue * k, 1.0]
    });
}

/// A spot of a quest's place, built.
pub fn build(s: Shape) -> MeshBuf {
    let mut mb = MeshBuf::default();
    let m = &mut mb;
    match s {
        Shape::Stump => {
            let bark = lin(0x5a4030);
            put(m, &cyl(0.5, 0.62, 9), Transform::from_xyz(0.0, 0.31, 0.0), bark);
            put(m, &cyl(0.46, 0.04, 9), Transform::from_xyz(0.0, 0.63, 0.0), lin(0xc8a070));
            for i in 0..5 {
                let a = i as f32 * 1.3;
                let d = Vec3::new(a.cos(), -0.5, a.sin()).normalize();
                put(m, &cyl(0.1, 0.8, 5), Transform::from_translation(Vec3::new(a.cos() * 0.45, 0.12, a.sin() * 0.45)).with_rotation(Quat::from_rotation_arc(Vec3::Y, -d)), bark * 0.9);
            }
        }
        Shape::Bread => {
            let crust = lin(0xb8742e);
            put(m, &ico(0.17, 1), Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::new(1.5, 0.75, 1.0)), crust);
            put(m, &cuboid(0.5, 0.02, 0.4), Transform::from_xyz(0.0, 0.0, 0.0), lin(0xe8e0cc));
        }
        Shape::SlimeGoo => {
            let goo = LinearRgba::rgb(0.26, 1.15, 0.08);
            for i in 0..9 {
                let a = i as f32 / 9.0 * TAU;
                let r = 0.62 + 0.1 * (i as f32 * 2.3).sin();
                put(m, &ico(0.22 + 0.08 * (i % 3) as f32, 1), Transform::from_xyz(a.cos() * r, 0.72 + 0.05 * (i % 2) as f32, a.sin() * r).with_scale(Vec3::new(1.0, 0.7, 1.0)), goo);
                if i % 3 == 0 {
                    // (dripping down the stones)
                    put(m, &cyl(0.07, 0.5, 6), Transform::from_xyz(a.cos() * (r + 0.12), 0.45, a.sin() * (r + 0.12)), goo * 0.9);
                }
            }
            for (x, z, s) in [(1.7, 0.6, 0.65), (-1.4, 1.5, 0.5), (0.4, -1.9, 0.55), (-2.2, -0.8, 0.4), (2.4, -1.6, 0.35)] {
                put(m, &ico(s, 1), Transform::from_xyz(x, 0.02, z).with_scale(Vec3::new(1.0, 0.16, 1.0)), goo * 0.85);
            }
        }
        Shape::RuneStone => {
            let st = lin(0x8a8478);
            put(m, &lump(Vec3::new(0.5, 1.1, 0.32), 11), Transform::from_xyz(0.0, 0.95, 0.0), st);
            for (x, z, s) in [(0.6, 0.3, 0.25), (-0.55, -0.2, 0.2), (0.2, -0.5, 0.18)] {
                rock(m, Vec3::new(x, 0.08, z), Vec3::splat(s), Rock::Grey, (x * 10.0) as u32 + 3);
            }
            rune(m, 0.3, lin(0x2a2622));
        }
        Shape::RuneGlow => rune(m, 0.34, LinearRgba::rgb(4.5, 1.6, 0.35)),
        Shape::SealStone(k) => {
            let st = [lin(0x8e9a82), lin(0xa65a4c), lin(0x4c4658)][k as usize % 3];
            let top = [lin(0x7aae4a), lin(0xb86a58), lin(0x6e6282)][k as usize % 3];
            m.add(&lump(Vec3::new(0.7, 1.6, 0.45), 20 + k as u32), Transform::from_xyz(0.0, 1.45, 0.0), move |_, _, n| mix(st * 0.7, top, n.y.max(0.0)));
            for i in 0..4 {
                let a = i as f32 * 1.7 + k as f32;
                rock(m, Vec3::new(a.cos() * 0.9, 0.1, a.sin() * 0.8), Vec3::splat(0.22), Rock::Grey, i + 40);
            }
        }
        Shape::StoneCrack => {
            let dark = lin(0x141018);
            for (x, y, a, l) in [(0.0, 1.9, 0.3, 0.9), (0.15, 1.45, -0.5, 0.7), (-0.15, 1.1, 0.6, 0.6), (0.08, 0.75, -0.2, 0.5)] {
                put(m, &cuboid(0.07, l, 0.06), Transform::from_xyz(x, y, 0.46).with_rotation(Quat::from_rotation_z(a)), dark);
            }
            for i in 0..5 {
                let a = i as f32 * 1.1 + 0.3;
                rock(m, Vec3::new(a.cos() * 0.4, 0.06, 0.85 + a.sin() * 0.3), Vec3::splat(0.12), Rock::Grey, i + 60);
            }
        }
        Shape::WarDrum => {
            let wood = lin(0x6a3a22);
            for (x, z) in [(-0.6, -0.6), (0.6, -0.6), (-0.6, 0.6), (0.6, 0.6)] {
                put(m, &cuboid(0.12, 1.2, 0.12), Transform::from_xyz(x * 1.05, 0.55, z * 1.05).with_rotation(Quat::from_rotation_z(-x * 0.25) * Quat::from_rotation_x(z * 0.25)), lin(0x4a2e1c));
            }
            put(m, &cyl(0.72, 0.85, 16), Transform::from_xyz(0.0, 1.05, 0.0), wood);
            for y in [0.7, 1.4] {
                put(m, &cyl(0.75, 0.08, 16), Transform::from_xyz(0.0, y, 0.0), lin(0x2e2018));
            }
            put(m, &cyl(0.73, 0.04, 16), Transform::from_xyz(0.0, 1.49, 0.0), lin(0xd8c098));
            // (the cult's mark painted on the hide: a flame of three strokes)
            for (x, a) in [(-0.18, 0.4), (0.0, 0.0), (0.18, -0.4)] {
                put(m, &cuboid(0.07, 0.02, 0.5), Transform::from_xyz(x, 1.52, 0.0).with_rotation(Quat::from_rotation_y(a)), LinearRgba::rgb(1.4, 0.18, 0.06));
            }
            for s in [-1.0f32, 1.0] {
                put(m, &cyl(0.035, 0.8, 5), Transform::from_xyz(s * 0.9, 0.45, 0.6).with_rotation(Quat::from_rotation_z(s * 0.3)), lin(0x9a7a5a));
                put(m, &ico(0.07, 0), Transform::from_xyz(s * 0.78, 0.84, 0.6), lin(0xd8c8a8));
            }
        }
        Shape::DrumSmashed => {
            let wood = lin(0x6a3a22);
            put(m, &cyl(0.72, 0.85, 16), Transform::from_xyz(0.2, 0.55, 0.1).with_rotation(Quat::from_rotation_z(1.25) * Quat::from_rotation_y(0.4)), wood * 0.85);
            put(m, &cyl(0.6, 0.02, 12), Transform::from_xyz(-0.25, 0.5, 0.1).with_rotation(Quat::from_rotation_z(1.25)), lin(0x120c0a));
            for i in 0..7 {
                let a = i as f32 * 0.9;
                put(m, &cuboid(0.1, 0.06, 0.7 + 0.2 * (i % 2) as f32), Transform::from_xyz(a.cos() * 1.2, 0.04, a.sin() * 1.1).with_rotation(Quat::from_rotation_y(a * 1.7)), lin(0x4a2e1c));
            }
            for i in 0..4 {
                let a = i as f32 * 1.6 + 0.5;
                put(m, &cuboid(0.35, 0.02, 0.25), Transform::from_xyz(a.cos() * 0.9 + 0.5, 0.02, a.sin() * 0.7).with_rotation(Quat::from_rotation_y(a)), lin(0xc8b088));
            }
        }
        Shape::SpringRing(r) => {
            for i in 0..11 {
                let a = i as f32 / 11.0 * TAU + 0.2;
                let s = 0.3 + 0.12 * ((i * 7) % 3) as f32;
                rock(m, Vec3::new(a.cos() * 1.65, 0.1, a.sin() * 1.65), Vec3::new(s * 1.2, s * 0.8, s), r, i as u32 + 70);
            }
            put(m, &cyl(1.55, 0.06, 18), Transform::from_xyz(0.0, 0.0, 0.0), lin(0x262420));
        }
        Shape::Cairn => {
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU;
                rock(m, Vec3::new(a.cos() * 0.75, 0.22, a.sin() * 0.75), Vec3::new(0.38, 0.3, 0.34), Rock::Frost, i + 80);
            }
            for i in 0..5 {
                let a = i as f32 / 5.0 * TAU + 0.4;
                rock(m, Vec3::new(a.cos() * 0.42, 0.62, a.sin() * 0.42), Vec3::new(0.32, 0.25, 0.3), Rock::Frost, i + 90);
            }
            put(m, &cuboid(1.0, 0.16, 0.7), Transform::from_xyz(0.0, 0.95, 0.0).with_rotation(Quat::from_rotation_x(-0.08)), lin(0xa8b0bc));
            // (two names cut into it, side by side, and the line between)
            for row in 0..2 {
                for k in 0..5 {
                    put(m, &cuboid(0.07, 0.03, 0.035), Transform::from_xyz(-0.3 + k as f32 * 0.13, 1.04, -0.12 + row as f32 * 0.26), lin(0x3a3e48));
                }
            }
            put(m, &cuboid(0.7, 0.03, 0.02), Transform::from_xyz(0.0, 1.04, 0.01), lin(0x3a3e48));
        }
        Shape::FrostLotus => {
            let petal = LinearRgba::rgb(1.3, 2.1, 3.4);
            put(m, &cyl(0.22, 0.02, 8), Transform::from_xyz(0.0, 0.01, 0.0), lin(0x4a7a8a));
            for k in 0..7 {
                let b = k as f32 / 7.0 * TAU;
                put(m, &cone(0.07, 0.26, 4), Transform::from_xyz(b.cos() * 0.08, 0.1, b.sin() * 0.08).with_rotation(Quat::from_rotation_z(b.cos() * 0.8) * Quat::from_rotation_x(b.sin() * 0.8)), petal);
            }
            put(m, &ico(0.05, 1), Transform::from_xyz(0.0, 0.12, 0.0), LinearRgba::rgb(3.0, 3.0, 2.4));
        }
        Shape::Beacon | Shape::Charred => {
            for i in 0..9 {
                let a = i as f32 * 0.7;
                rock(m, Vec3::new(a.cos() * 1.0, 0.12, a.sin() * 1.0), Vec3::new(0.26, 0.2, 0.24), Rock::Grey, i + 100);
            }
            if s == Shape::Beacon {
                for i in 0..7 {
                    let a = i as f32 * 0.9;
                    let d = Vec3::new(a.cos() * 0.35, 0.9, a.sin() * 0.35).normalize();
                    put(m, &cyl(0.08, 1.7, 5), Transform::from_translation(Vec3::new(a.cos() * 0.38, 0.7, a.sin() * 0.38)).with_rotation(Quat::from_rotation_arc(Vec3::Y, Vec3::new(-d.x, 2.0, -d.z).normalize())), lin(0x5a3a22));
                }
            } else {
                for i in 0..6 {
                    let a = i as f32 * 1.1;
                    put(m, &cyl(0.08, 1.1, 5), Transform::from_xyz(a.cos() * 0.25, 0.1, a.sin() * 0.25).with_rotation(Quat::from_rotation_y(a) * Quat::from_rotation_z(1.45)), lin(0x1c1816));
                }
                put(m, &cyl(0.7, 0.05, 12), Transform::from_xyz(0.0, 0.02, 0.0), lin(0x3a3634));
                for i in 0..5 {
                    let a = i as f32 * 1.3;
                    put(m, &ico(0.06, 0), Transform::from_xyz(a.cos() * 0.35, 0.12, a.sin() * 0.3), LinearRgba::rgb(1.4, 0.35, 0.06));
                }
            }
        }
        Shape::LadderPosts | Shape::CutRopes => {
            let wood = lin(0x6a4e34);
            let rope = lin(0xb8a070);
            for x in [-0.45f32, 0.45] {
                put(m, &cyl(0.11, 1.5, 7), Transform::from_xyz(x, 0.6, 0.0), wood);
                put(m, &cyl(0.14, 0.12, 7), Transform::from_xyz(x, 1.1, 0.0), rope);
                if s == Shape::CutRopes {
                    put(m, &cyl(0.035, 0.45, 4), Transform::from_xyz(x, 1.0, 0.22).with_rotation(Quat::from_rotation_x(0.9)), rope);
                    put(m, &cone(0.06, 0.12, 5), Transform::from_xyz(x, 0.86, 0.4).with_rotation(Quat::from_rotation_x(PI)), rope * 1.2);
                } else {
                    put(m, &cyl(0.035, 0.9, 4), Transform::from_xyz(x, 0.85, 0.4).with_rotation(Quat::from_rotation_x(1.1)), rope);
                }
            }
            put(m, &cuboid(1.1, 0.1, 0.1), Transform::from_xyz(0.0, 0.25, 0.0), wood * 0.9);
        }
        Shape::GraveHole => {
            put(m, &cuboid(1.0, 0.03, 2.0), Transform::from_xyz(0.0, 0.0, 0.0), lin(0x0c0a08));
            put(m, &ico(1.0, 1), Transform::from_xyz(1.25, 0.0, 0.0).with_scale(Vec3::new(0.6, 0.42, 1.2)), lin(0x4a3a2a));
            for i in 0..6 {
                let a = i as f32 * 1.05;
                put(m, &ico(0.16, 0), Transform::from_xyz(a.cos() * 1.1 - 0.3, 0.04, a.sin() * 1.4), lin(0x3e3022));
            }
            // (a hand's worth of bones and a broken lid, thrown up out of it)
            put(m, &cuboid(0.9, 0.08, 1.7), Transform::from_xyz(-1.0, 0.25, 0.3).with_rotation(Quat::from_rotation_z(0.5) * Quat::from_rotation_y(0.2)), lin(0x5a4a3a));
        }
        Shape::GraveMound => {
            put(m, &ico(1.0, 1), Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(0.62, 0.32, 1.15)), lin(0x5a4632));
            for i in 0..5 {
                put(m, &ico(0.07, 0), Transform::from_xyz(-0.3 + i as f32 * 0.15, 0.3, 0.6 - i as f32 * 0.25), LinearRgba::rgb(2.0, 2.0, 1.7));
            }
        }
        Shape::HolyWater => {
            let st = lin(0xb0aaa0);
            put(m, &cyl(0.14, 0.85, 8), Transform::from_xyz(0.0, 0.42, 0.0), st);
            put(m, &cyl(0.28, 0.08, 8), Transform::from_xyz(0.0, 0.04, 0.0), st * 0.9);
            put(m, &cyl(0.42, 0.18, 12), Transform::from_xyz(0.0, 0.92, 0.0), st);
            put(m, &cyl(0.36, 0.02, 12), Transform::from_xyz(0.0, 1.01, 0.0), LinearRgba::rgb(0.55, 0.85, 1.25));
        }
        Shape::MarkerPeg => {
            put(m, &cyl(0.05, 0.8, 5), Transform::from_xyz(0.0, 0.4, 0.0), lin(0x8a6a48));
            put(m, &cuboid(0.03, 0.34, 0.22), Transform::from_xyz(0.0, 0.62, 0.12).with_rotation(Quat::from_rotation_x(0.2)), lin(0xf2eee4));
            for i in 0..6 {
                let a = i as f32 / 6.0 * TAU;
                rock(m, Vec3::new(a.cos() * 0.55, 0.04, a.sin() * 0.55), Vec3::splat(0.1), Rock::Grey, i + 120);
            }
            put(m, &cyl(0.5, 0.02, 12), Transform::from_xyz(0.0, 0.0, 0.0), lin(0x2e2618));
        }
        Shape::BlessedStake => {
            let wood = lin(0xc8b080);
            put(m, &cyl(0.13, 2.4, 8), Transform::from_xyz(0.0, 1.2, 0.0), wood);
            put(m, &cone(0.13, 0.35, 8), Transform::from_xyz(0.0, 2.57, 0.0), wood * 0.9);
            for y in [0.7, 1.4, 2.05] {
                put(m, &cyl(0.145, 0.07, 8), Transform::from_xyz(0.0, y, 0.0), LinearRgba::rgb(2.0, 1.9, 1.5));
            }
            put(m, &cuboid(0.36, 0.06, 0.06), Transform::from_xyz(0.0, 2.2, 0.15), LinearRgba::rgb(2.2, 1.7, 0.7));
            put(m, &cuboid(0.06, 0.4, 0.06), Transform::from_xyz(0.0, 2.2, 0.15), LinearRgba::rgb(2.2, 1.7, 0.7));
            for i in 0..6 {
                let a = i as f32 / 6.0 * TAU;
                rock(m, Vec3::new(a.cos() * 0.4, 0.05, a.sin() * 0.4), Vec3::splat(0.12), Rock::Grey, i + 130);
            }
        }
        Shape::SparkCore => {
            put(m, &cyl(0.95, 0.04, 14), Transform::from_xyz(0.0, 0.0, 0.0), lin(0x3a2a1a));
            put(m, &ico(0.26, 2), Transform::from_xyz(0.0, 0.28, 0.0), LinearRgba::rgb(5.0, 2.6, 0.7));
            for i in 0..28 {
                let a = i as f32 * 0.7;
                let r = 0.55 + (i % 5) as f32 * 0.2;
                let h = 0.3 + (i % 3) as f32 * 0.12;
                put(m, &cone(0.025, h, 3), Transform::from_xyz(a.cos() * r, h * 0.5, a.sin() * r).with_rotation(Quat::from_rotation_z(a.cos() * 0.25)), LinearRgba::rgb(2.4, 1.5, 0.35));
            }
        }
        Shape::BurntRing => {
            put(m, &cyl(1.35, 0.04, 16), Transform::from_xyz(0.0, 0.0, 0.0), lin(0x1e1812));
            for i in 0..18 {
                let a = i as f32 * 0.9;
                let r = 0.4 + (i % 5) as f32 * 0.2;
                put(m, &cone(0.025, 0.18, 3), Transform::from_xyz(a.cos() * r, 0.08, a.sin() * r), lin(0x141010));
            }
        }
        Shape::Cage | Shape::CageOpen => {
            let wood = lin(0xb08458);
            let bar = lin(0x9a7048);
            put(m, &cuboid(1.7, 0.1, 1.7), Transform::from_xyz(0.0, 0.05, 0.0), wood * 0.85);
            put(m, &cuboid(1.8, 0.1, 1.8), Transform::from_xyz(0.0, 1.72, 0.0), wood * 0.9);
            for (x, z) in [(-0.8, -0.8), (0.8, -0.8), (-0.8, 0.8), (0.8, 0.8)] {
                put(m, &cuboid(0.13, 1.75, 0.13), Transform::from_xyz(x, 0.87, z), wood);
            }
            for k in 0..5 {
                let t = -0.6 + k as f32 * 0.3;
                for (x, z) in [(t, -0.8), (-0.8, t), (0.8, t)] {
                    put(m, &cyl(0.035, 1.65, 5), Transform::from_xyz(x, 0.87, z), bar);
                }
            }
            // (the door, on its hinge at the left front post: shut, or swung wide)
            let open = s == Shape::CageOpen;
            let hinge = Vec3::new(-0.8, 0.0, 0.8);
            let turn = Quat::from_rotation_y(if open { -1.9 } else { 0.0 });
            for k in 0..5 {
                let p = hinge + turn * Vec3::new(0.3 + k as f32 * 0.3, 0.87, 0.0);
                put(m, &cyl(0.035, 1.6, 5), Transform::from_translation(p), bar);
            }
            for y in [0.35, 1.4] {
                let p = hinge + turn * Vec3::new(0.8, y, 0.0);
                put(m, &cuboid(1.5, 0.08, 0.08), Transform::from_translation(p).with_rotation(turn), wood);
            }
            put(m, &cuboid(0.12, 0.2, 0.12), Transform::from_xyz(0.8, 0.9, 0.86), lin(0x3a3a40));
        }
        Shape::EmberSeeds => {
            for i in 0..9 {
                let a = i as f32 * 2.3;
                let y = 0.8 + (i % 5) as f32 * 0.5;
                put(m, &ico(0.09 + 0.04 * (i % 3) as f32, 1), Transform::from_xyz(a.cos() * 0.33, y, a.sin() * 0.33), LinearRgba::rgb(4.0, 1.3, 0.25));
            }
        }
        Shape::WellBoards => {
            for k in 0..5 {
                plank(m, Vec3::new(-0.6 + k as f32 * 0.3, 0.78, 0.0), 2.1, 0.03 * k as f32, lin(0x9a7a52) * (0.9 + 0.05 * (k % 2) as f32));
            }
            plank(m, Vec3::new(0.0, 0.83, 0.5), 1.8, FRAC_PI_2, lin(0x7a5a3a));
            plank(m, Vec3::new(0.0, 0.83, -0.5), 1.8, FRAC_PI_2, lin(0x7a5a3a));
            for (x, z) in [(-0.4, 0.3), (0.35, -0.25), (0.1, 0.6)] {
                rock(m, Vec3::new(x, 0.95, z), Vec3::new(0.2, 0.14, 0.18), Rock::Sand, (x * 30.0) as u32 + 5);
            }
        }
        Shape::GlassShards => {
            for i in 0..10 {
                let a = i as f32 * 1.9;
                let r = 1.2 + (i % 3) as f32 * 0.35;
                let h = 0.15 + (i % 4) as f32 * 0.08;
                put(m, &cone(0.05, h, 4), Transform::from_xyz(a.cos() * r, h * 0.4, a.sin() * r).with_rotation(Quat::from_rotation_z(0.5 * a.cos())), LinearRgba::rgb(1.2, 1.7, 1.9));
            }
        }
        Shape::Plinth => {
            rock(m, Vec3::new(0.0, 0.18, 0.0), Vec3::new(0.55, 0.28, 0.5), Rock::Sand, 150);
            put(m, &cuboid(0.9, 0.12, 0.8), Transform::from_xyz(0.0, 0.42, 0.0).with_rotation(Quat::from_rotation_y(0.2)), lin(0xd8c49a));
        }
        Shape::Mirror => {
            let wood = lin(0x7a5a3a);
            for (x, a) in [(-0.35, 0.18), (0.35, -0.18)] {
                put(m, &cuboid(0.07, 1.5, 0.07), Transform::from_xyz(x, 0.75, 0.0).with_rotation(Quat::from_rotation_z(a)), wood);
            }
            put(m, &cuboid(0.07, 1.4, 0.07), Transform::from_xyz(0.0, 0.68, -0.4).with_rotation(Quat::from_rotation_x(-0.35)), wood);
            // (the glass faces +z, a little up, toward where its light is to be thrown)
            let face = Quat::from_rotation_x(FRAC_PI_2 - 0.3);
            put(m, &cyl(0.72, 0.07, 20), Transform::from_xyz(0.0, 1.2, 0.05).with_rotation(face), lin(0xc89a40));
            put(m, &cyl(0.64, 0.02, 20), Transform::from_translation(Vec3::new(0.0, 1.2, 0.05) + face * Vec3::Y * 0.045).with_rotation(face), LinearRgba::rgb(3.2, 3.2, 3.0));
        }
        Shape::SoundGlass => {
            let glass = LinearRgba::rgb(0.9, 1.9, 2.3);
            put(m, &cone(0.2, 1.5, 6), Transform::from_xyz(0.0, 1.2, 0.0), glass);
            put(m, &cone(0.12, 0.9, 6), Transform::from_xyz(0.2, 0.9, 0.08).with_rotation(Quat::from_rotation_z(-0.35)), glass * 0.85);
            put(m, &cone(0.1, 0.7, 6), Transform::from_xyz(-0.18, 0.8, -0.06).with_rotation(Quat::from_rotation_z(0.4)), glass * 0.9);
            put(m, &cyl(0.25, 0.1, 8), Transform::from_xyz(0.0, 0.5, 0.0), lin(0x6a5a48));
        }
        Shape::OldWell => {
            let st = lin(0xb89c70);
            for i in 0..14 {
                if matches!(i, 3 | 9 | 10) {
                    continue;
                }
                let a = i as f32 / 14.0 * TAU;
                let h = if i % 4 == 1 { 0.4 } else { 0.75 };
                put(m, &cuboid(0.55, h, 0.42), Transform::from_xyz(a.cos() * 1.3, h * 0.5, a.sin() * 1.3).with_rotation(Quat::from_rotation_y(-a)), st * (0.88 + 0.06 * (i % 3) as f32));
            }
            put(m, &cyl(1.15, 0.03, 16), Transform::from_xyz(0.0, 0.02, 0.0), lin(0x100c08));
            put(m, &cuboid(0.22, 2.0, 0.22), Transform::from_xyz(-1.5, 1.0, 0.0), lin(0x8a7050));
            put(m, &cuboid(0.22, 2.0, 0.22), Transform::from_xyz(2.1, 0.11, 0.9).with_rotation(Quat::from_rotation_y(0.4) * Quat::from_rotation_z(FRAC_PI_2)), lin(0x8a7050));
            for i in 0..3 {
                put(m, &cuboid(0.5, 0.35, 0.4), Transform::from_xyz(1.9 + i as f32 * 0.3, 0.17, -1.2 - i as f32 * 0.4).with_rotation(Quat::from_rotation_y(i as f32)), st * 0.85);
            }
        }
        Shape::GlassGlow => {
            put(m, &cyl(0.95, 0.03, 16), Transform::from_xyz(0.0, 0.0, 0.0), LinearRgba::rgb(0.5, 2.4, 1.8));
            for i in 0..5 {
                let a = i as f32 * 1.25;
                put(m, &cone(0.08, 0.35, 5), Transform::from_xyz(a.cos() * 0.35, 0.12, a.sin() * 0.35), LinearRgba::rgb(0.9, 2.8, 2.2));
            }
        }
        Shape::Nest(r) => {
            put(m, &cyl(1.15, 0.06, 14), Transform::from_xyz(0.0, 0.02, 0.0), lin(0x2a2420));
            for i in 0..10 {
                let a = i as f32 / 10.0 * TAU;
                rock(m, Vec3::new(a.cos() * 1.3, 0.16, a.sin() * 1.3), Vec3::new(0.34, 0.26, 0.3), r, i + 160);
            }
            for i in 0..8 {
                let a = i as f32 * 0.8;
                put(m, &cyl(0.04, 1.1, 4), Transform::from_xyz(a.cos() * 0.95, 0.12, a.sin() * 0.95).with_rotation(Quat::from_rotation_y(a + 1.2) * Quat::from_rotation_z(FRAC_PI_2)), lin(0x2e2018));
            }
            put(m, &cyl(0.05, 0.6, 5), Transform::from_xyz(0.7, 0.06, -0.6).with_rotation(Quat::from_rotation_z(FRAC_PI_2) * Quat::from_rotation_x(0.6)), lin(0xd8d0c0));
        }
        Shape::ColdEgg => egg(m, Vec3::new(0.0, 0.42, 0.0), 0.32, lin(0xc4d2dc), 0.15),
        Shape::Eggs => {
            for (x, z, l) in [(-0.35, 0.1, 0.2), (0.3, -0.2, -0.15), (0.1, 0.45, 0.1), (-0.05, -0.45, -0.25)] {
                egg(m, Vec3::new(x, 0.36, z), 0.27, LinearRgba::rgb(1.9, 0.5, 0.14), l);
            }
        }
        Shape::EggShards => {
            for i in 0..12 {
                let a = i as f32 * 1.3;
                let r = 0.3 + (i % 4) as f32 * 0.22;
                put(m, &cone(0.12, 0.16, 4), Transform::from_xyz(a.cos() * r, 0.06, a.sin() * r).with_rotation(Quat::from_rotation_x(a) * Quat::from_rotation_z(a * 0.7)), lin(0x5a1a10));
            }
            put(m, &cyl(0.6, 0.02, 12), Transform::from_xyz(0.1, 0.03, 0.0), lin(0xc89a30));
        }
        Shape::LavaVent => {
            m.append(&crate::world::props::prop_mesh(crate::world::props::PropKind::LavaVent, 3));
            for i in 0..7 {
                let a = i as f32 / 7.0 * TAU + 0.3;
                rock(m, Vec3::new(a.cos() * 2.4, 0.3, a.sin() * 2.4), Vec3::new(0.6, 0.5, 0.5), Rock::Black, i + 180);
            }
        }
        Shape::Anvil => {
            rock(m, Vec3::new(0.0, 0.3, 0.0), Vec3::new(0.55, 0.42, 0.45), Rock::Black, 190);
            put(m, &cuboid(0.9, 0.12, 0.5), Transform::from_xyz(0.0, 0.66, 0.0), lin(0x3a3436));
            put(m, &cuboid(0.07, 0.9, 0.16), Transform::from_xyz(0.25, 0.95, 0.0).with_rotation(Quat::from_rotation_z(0.25)), lin(0x8a8a90));
        }
        Shape::Bedroll(k) => {
            let c = [lin(0x7a5232), lin(0x6a6e74), lin(0x4a6a3a)][k as usize % 3];
            put(m, &cuboid(0.95, 0.07, 2.0), Transform::from_xyz(0.0, 0.035, 0.0), c);
            put(m, &cuboid(0.9, 0.05, 0.9), Transform::from_xyz(0.0, 0.09, -0.45), c * 1.15);
            put(m, &cyl(0.14, 0.7, 8), Transform::from_xyz(0.0, 0.12, 0.85).with_rotation(Quat::from_rotation_z(FRAC_PI_2)), lin(0xb8a888));
        }
        Shape::Brazier => {
            for i in 0..3 {
                let a = i as f32 / 3.0 * TAU;
                put(m, &cyl(0.04, 1.15, 5), Transform::from_xyz(a.cos() * 0.22, 0.52, a.sin() * 0.22).with_rotation(Quat::from_rotation_arc(Vec3::Y, Vec3::new(-a.cos() * 0.3, 1.0, -a.sin() * 0.3).normalize())), lin(0x2a2624));
            }
            put(m, &cyl(0.46, 0.24, 12), Transform::from_xyz(0.0, 1.05, 0.0), lin(0x3a3432));
            for i in 0..6 {
                let a = i as f32 * 1.05;
                put(m, &ico(0.11, 0), Transform::from_xyz(a.cos() * 0.22, 1.2, a.sin() * 0.22), if i % 2 == 0 { LinearRgba::rgb(2.6, 0.8, 0.15) } else { lin(0x2a1a14) });
            }
        }
        Shape::Rowboat => {
            let wood = lin(0x8a6040);
            put(m, &cuboid(1.0, 0.1, 3.0), Transform::from_xyz(0.0, 0.1, 0.0), wood * 0.8);
            for sx in [-1.0f32, 1.0] {
                put(m, &cuboid(0.08, 0.5, 3.0), Transform::from_xyz(sx * 0.58, 0.32, 0.0).with_rotation(Quat::from_rotation_z(sx * -0.3)), wood);
                for sz in [-1.0f32, 1.0] {
                    put(m, &cuboid(0.08, 0.5, 0.9), Transform::from_xyz(sx * 0.3, 0.34, sz * 1.8).with_rotation(Quat::from_rotation_y(sx * sz * 0.6) * Quat::from_rotation_z(sx * -0.2)), wood * 0.95);
                }
            }
            for z in [-0.7, 0.6] {
                put(m, &cuboid(1.1, 0.06, 0.28), Transform::from_xyz(0.0, 0.42, z), wood * 1.1);
            }
            for s in [-1.0f32, 1.0] {
                put(m, &cuboid(0.07, 0.05, 2.6), Transform::from_xyz(s * 0.2, 0.5, 0.0).with_rotation(Quat::from_rotation_y(s * 0.12)), lin(0xb89a6a));
            }
        }
        Shape::Jetty(len) => {
            let len = len as f32;
            let wood = lin(0x7a5a3c);
            let n = (len / 0.55).ceil() as i32;
            for i in 0..n {
                let z = (i as f32 + 0.5) * len / n as f32;
                put(m, &cuboid(2.4, 0.12, len / n as f32 * 0.9), Transform::from_xyz(0.0, 0.0, z), wood * if i % 3 == 0 { 0.86 } else { 1.0 });
            }
            let k = (len / 2.6).ceil() as i32;
            for i in 0..=k {
                for x in [-1.1f32, 1.1] {
                    put(m, &cuboid(0.22, 3.6, 0.22), Transform::from_xyz(x, -1.5, i as f32 * len / k as f32), lin(0x4a3424));
                }
            }
        }
        Shape::Barge => {
            let wood = lin(0x6a4a30);
            put(m, &cuboid(2.4, 0.2, 7.0), Transform::from_xyz(0.0, 0.1, 0.0), wood * 0.8);
            for s in [-1.0f32, 1.0] {
                put(m, &cuboid(0.1, 0.5, 7.0), Transform::from_xyz(s * 1.2, 0.35, 0.0), wood);
                put(m, &cuboid(2.4, 0.5, 0.1), Transform::from_xyz(0.0, 0.35, s * 3.5), wood);
            }
            for i in 0..6 {
                let (x, z) = ((i % 2) as f32 * 0.9 - 0.45, (i / 2) as f32 * 1.6 - 1.8);
                put(m, &cuboid(0.8, 0.5, 1.2), Transform::from_xyz(x, 0.45, z), lin(0x3a2a1e) * (0.9 + 0.1 * (i % 3) as f32));
            }
            put(m, &cyl(0.06, 4.5, 5), Transform::from_xyz(0.7, 0.5, 0.5).with_rotation(Quat::from_rotation_x(FRAC_PI_2 - 0.1)), lin(0x9a7a52));
        }
        Shape::FerryRaft => {
            for i in 0..9 {
                put(m, &cyl(0.17, 4.2, 7), Transform::from_xyz(-1.36 + i as f32 * 0.34, 0.15, 0.0).with_rotation(Quat::from_rotation_x(FRAC_PI_2)), lin(0x7a5a3c) * (0.9 + 0.05 * (i % 3) as f32));
            }
            for s in [-1.0f32, 1.0] {
                put(m, &cuboid(0.08, 0.08, 4.0), Transform::from_xyz(s * 1.4, 0.95, 0.0), lin(0x5a4028));
                for z in [-1.8f32, 0.0, 1.8] {
                    put(m, &cuboid(0.08, 0.7, 0.08), Transform::from_xyz(s * 1.4, 0.6, z), lin(0x5a4028));
                }
            }
            put(m, &cyl(0.05, 5.0, 5), Transform::from_xyz(0.6, 0.4, 0.3).with_rotation(Quat::from_rotation_x(1.45) * Quat::from_rotation_z(0.15)), lin(0x9a7a52));
        }
        Shape::Wagon(load) => wagon(m, load, [true; 4]),
        Shape::WagonTipped => {
            let mut w = MeshBuf::default();
            wagon(&mut w, Load::Empty, [true, true, false, true]);
            m.append(&w.transformed(Transform::from_xyz(0.0, 0.95, 0.0).with_rotation(Quat::from_rotation_z(FRAC_PI_2))));
            m.append(&{
                let mut l = MeshBuf::default();
                wheel(&mut l, Vec3::ZERO, 0.5);
                l
            }.transformed(Transform::from_xyz(2.3, 0.07, -1.6).with_rotation(Quat::from_rotation_z(FRAC_PI_2))));
        }
        Shape::WagonBroken => {
            let mut w = MeshBuf::default();
            wagon(&mut w, Load::Empty, [true, false, true, true]);
            m.append(&w.transformed(Transform::from_xyz(0.0, -0.15, 0.0).with_rotation(Quat::from_rotation_x(-0.12) * Quat::from_rotation_z(-0.16))));
            m.append(&{
                let mut l = MeshBuf::default();
                wheel(&mut l, Vec3::ZERO, 0.5);
                l
            }.transformed(Transform::from_xyz(1.9, 0.07, 1.8).with_rotation(Quat::from_rotation_z(FRAC_PI_2))));
        }
        Shape::CoachTipped => {
            let mut w = MeshBuf::default();
            wagon(&mut w, Load::Empty, [true, true, false, true]);
            // (a red post coach with gilt trim, its door and windows on both sides, the post horn painted on it)
            let red = lin(0xc4503c);
            let gilt = lin(0xe0b850);
            put(&mut w, &cuboid(1.5, 1.3, 2.4), Transform::from_xyz(0.0, 1.62, -0.1), red);
            put(&mut w, &cuboid(1.7, 0.12, 2.6), Transform::from_xyz(0.0, 2.32, -0.1), lin(0x5a3a2a));
            for s in [-1.0f32, 1.0] {
                put(&mut w, &cuboid(0.04, 0.9, 0.7), Transform::from_xyz(s * 0.76, 1.55, -0.1), lin(0x6a3020));
                put(&mut w, &cuboid(0.05, 0.4, 0.45), Transform::from_xyz(s * 0.76, 1.85, 0.75), lin(0x9ac0d0));
                put(&mut w, &cuboid(0.05, 0.4, 0.45), Transform::from_xyz(s * 0.76, 1.85, -0.95), lin(0x9ac0d0));
                put(&mut w, &cuboid(0.05, 0.08, 2.4), Transform::from_xyz(s * 0.76, 2.22, -0.1), gilt);
                put(&mut w, &cuboid(0.05, 0.22, 0.3), Transform::from_xyz(s * 0.77, 1.35, 0.75), gilt);
            }
            put(&mut w, &cuboid(0.5, 0.06, 0.5), Transform::from_xyz(0.0, 2.4, 0.6), gilt);
            m.append(&w.transformed(Transform::from_xyz(0.0, 0.95, 0.0).with_rotation(Quat::from_rotation_z(FRAC_PI_2))));
        }
        Shape::Wheel => {
            let mut l = MeshBuf::default();
            wheel(&mut l, Vec3::ZERO, 0.5);
            m.append(&l.transformed(Transform::from_xyz(0.0, 0.07, 0.0).with_rotation(Quat::from_rotation_z(FRAC_PI_2))));
        }
        Shape::Sheaf => {
            // (a bundle of stalks bound at the waist, splaying at the foot, the ears in a heavy tuft on top, leaning)
            let gold = lin(0xd8b048);
            let lean = Quat::from_rotation_z(0.12);
            put(m, &cone(0.3, 0.5, 9), Transform::from_xyz(0.0, 0.25, 0.0), gold * 0.85);
            put(m, &cyl(0.15, 0.7, 9), Transform::from_xyz(0.02, 0.6, 0.0).with_rotation(lean), gold);
            put(m, &cyl(0.165, 0.07, 9), Transform::from_xyz(0.03, 0.55, 0.0).with_rotation(lean), lin(0x7a5a2a));
            for k in 0..7 {
                let a = k as f32 / 7.0 * TAU;
                put(m, &ico(0.13, 1), Transform::from_xyz(0.08 + a.cos() * 0.13, 1.0 + 0.05 * (k % 2) as f32, a.sin() * 0.13).with_scale(Vec3::new(0.8, 1.4, 0.8)), lin(0xe8c060));
            }
        }
        Shape::Trough => {
            let wood = lin(0x7a5a3a);
            put(m, &cuboid(0.85, 0.5, 2.2), Transform::from_xyz(0.0, 0.3, 0.0), wood);
            put(m, &cuboid(0.7, 0.02, 2.05), Transform::from_xyz(0.0, 0.52, 0.0), LinearRgba::rgb(0.3, 0.55, 0.7));
            for z in [-0.9f32, 0.9] {
                put(m, &cuboid(1.0, 0.12, 0.2), Transform::from_xyz(0.0, 0.06, z), wood * 0.7);
            }
        }
        Shape::PeltFrame => {
            let wood = lin(0x6a4e34);
            for x in [-0.75f32, 0.75] {
                put(m, &cuboid(0.09, 1.9, 0.09), Transform::from_xyz(x, 0.95, 0.0), wood);
            }
            for y in [0.35, 1.75] {
                put(m, &cuboid(1.6, 0.08, 0.08), Transform::from_xyz(0.0, y, 0.0), wood);
            }
            m.add(&cuboid(1.2, 1.25, 0.05), Transform::from_xyz(0.0, 1.05, 0.02), |lp, _, _| {
                let k = 0.8 + 0.25 * (lp.x * 7.0).sin() * (lp.y * 5.0).cos();
                [0.42 * k, 0.3 * k, 0.2 * k, 1.0]
            });
        }
        Shape::Basket => {
            put(m, &cyl(0.28, 0.32, 10), Transform::from_xyz(0.0, 0.16, 0.0), lin(0xa8844c));
            put(m, &cyl(0.25, 0.02, 10), Transform::from_xyz(0.0, 0.3, 0.0), lin(0x3a2e22));
            for i in 0..6 {
                let a = i as f32 * 1.05;
                put(m, &ico(0.06, 0), Transform::from_xyz(a.cos() * 0.13, 0.33, a.sin() * 0.13).with_scale(Vec3::new(1.0, 0.5, 1.0)), lin(0xf0e4d8));
            }
        }
        Shape::FireRing => {
            for i in 0..9 {
                let a = i as f32 / 9.0 * TAU;
                put(m, &ico(0.3, 0), Transform::from_xyz(a.cos() * 0.95, 0.1, a.sin() * 0.95).with_scale(Vec3::new(1.0, 0.6, 1.0)), lin(0x6a6660));
            }
            for i in 0..4 {
                let a = i as f32 / 4.0 * PI;
                put(m, &cyl(0.09, 1.2, 6), Transform::from_xyz(0.0, 0.22, 0.0).with_rotation(Quat::from_rotation_y(a) * Quat::from_rotation_z(1.3)), lin(0x4a3020));
            }
            put(m, &ico(0.3, 1), Transform::from_xyz(0.0, 0.25, 0.0), LinearRgba::rgb(5.0, 1.8, 0.35));
        }
        Shape::SeedBeds => {
            let wood = lin(0x7a5a3a);
            let soil = lin(0x3a2a1e);
            for row in 0..3 {
                let z = row as f32 * 1.9 - 1.9;
                for s in [-1.0f32, 1.0] {
                    put(m, &cuboid(3.4, 0.35, 0.1), Transform::from_xyz(0.0, 0.17, z + s * 0.55), wood);
                    put(m, &cuboid(0.1, 0.35, 1.2), Transform::from_xyz(s * 1.7, 0.17, z), wood);
                }
                put(m, &cuboid(3.3, 0.06, 1.0), Transform::from_xyz(0.0, 0.3, z), soil);
                for k in 0..6 {
                    let x = -1.35 + k as f32 * 0.54;
                    let h = 0.35 + 0.12 * ((k + row) % 3) as f32;
                    put(m, &cyl(0.025, h, 4), Transform::from_xyz(x, 0.3 + h * 0.5, z), lin(0x5a4a2a));
                    m.add(&ico(0.15 + 0.03 * ((k * 2 + row) % 3) as f32, 1), Transform::from_xyz(x, 0.32 + h, z), |_, _, n| mix(lin(0x2f7a3c), lin(0x9ad84a), n.y * 0.5 + 0.5));
                }
            }
        }
        Shape::Hut(k) => {
            let log = lin(0x6a4a30);
            let roof = [lin(0xb8984a), lin(0xe8eef4), lin(0x4a4a2e)][k as usize % 3];
            for s in [-1.0f32, 1.0] {
                put(m, &cuboid(3.2, 1.9, 0.22), Transform::from_xyz(0.0, 0.95, s * 1.5), log);
                put(m, &cuboid(0.22, 1.9, 3.2), Transform::from_xyz(s * 1.5, 0.95, 0.0), log * 0.92);
                // (the roof: two sides meeting at the ridge, out over the walls)
                put(m, &cuboid(4.0, 0.16, 2.3), Transform::from_xyz(0.0, 2.45, s * 0.95).with_rotation(Quat::from_rotation_x(s * 0.62)), roof);
                put(m, &cuboid(0.2, 0.9, 2.6), Transform::from_xyz(s * 1.5, 2.3, 0.0), log * 0.85);
            }
            put(m, &cuboid(0.9, 1.5, 0.05), Transform::from_xyz(0.3, 0.75, 1.62), lin(0x2a1c12));
            put(m, &cuboid(0.55, 0.5, 0.05), Transform::from_xyz(-0.85, 1.2, 1.62), LinearRgba::rgb(1.6, 1.1, 0.45));
            put(m, &cuboid(0.4, 1.0, 0.4), Transform::from_xyz(-1.0, 2.9, -0.6), lin(0x6a6460));
        }
        Shape::Cauldron => {
            for i in 0..3 {
                let a = i as f32 / 3.0 * TAU;
                put(m, &cyl(0.04, 1.4, 4), Transform::from_xyz(a.cos() * 0.45, 0.65, a.sin() * 0.45).with_rotation(Quat::from_rotation_arc(Vec3::Y, Vec3::new(-a.cos() * 0.35, 1.0, -a.sin() * 0.35).normalize())), lin(0x3a2e24));
            }
            put(m, &ico(0.42, 1), Transform::from_xyz(0.0, 0.45, 0.0).with_scale(Vec3::new(1.0, 0.8, 1.0)), lin(0x1e1c1e));
            put(m, &cyl(0.34, 0.02, 12), Transform::from_xyz(0.0, 0.73, 0.0), LinearRgba::rgb(0.6, 1.8, 0.3));
            put(m, &ico(0.2, 0), Transform::from_xyz(0.0, 0.05, 0.0), LinearRgba::rgb(2.4, 0.7, 0.12));
        }
        Shape::Planks => {
            for i in 0..6 {
                let a = i as f32 * 1.1;
                plank(m, Vec3::new(a.cos() * 0.6, 0.03 + 0.04 * (i % 2) as f32, a.sin() * 0.5), 0.7 + 0.15 * (i % 3) as f32, a * 1.3, lin(0xa07a48));
            }
        }
        Shape::Arrows => {
            for i in 0..7 {
                let a = i as f32 * 0.9;
                let r = 0.4 + (i % 3) as f32 * 0.5;
                let tilt = Quat::from_rotation_z(0.35 * a.cos()) * Quat::from_rotation_x(0.3 * a.sin());
                let base = Vec3::new(a.cos() * r, 0.3, a.sin() * r);
                put(m, &cyl(0.018, 0.75, 4), Transform::from_translation(base).with_rotation(tilt), lin(0x6a5030));
                put(m, &cuboid(0.02, 0.14, 0.09), Transform::from_translation(base + tilt * Vec3::Y * 0.33), lin(0x2e2a22));
            }
        }
        Shape::RopeCoil => {
            for k in 0..4 {
                put(m, &cyl(0.34 - k as f32 * 0.02, 0.07, 14), Transform::from_xyz(0.0, 0.04 + k as f32 * 0.07, 0.0), lin(0xb8a070) * (0.9 + 0.05 * (k % 2) as f32));
            }
            put(m, &cyl(0.18, 0.3, 10), Transform::from_xyz(0.0, 0.15, 0.0), lin(0x2a2420));
        }
        Shape::Boulder(r) => rock(m, Vec3::new(0.0, 0.7, 0.0), Vec3::new(1.2, 0.95, 1.0), r, 200),
        Shape::Reeds => {
            for k in 0..5 {
                let a = k as f32 * 1.26;
                m.append(&crate::world::props::prop_mesh(crate::world::props::PropKind::Reeds, 7 + k).translated(Vec3::new(a.cos() * 0.6, 0.0, a.sin() * 0.6)));
            }
        }
        // ---------------------------------------------------------------- landmarks
        Shape::Throne => {
            let basalt = lin(0x2a2224);
            put(m, &cuboid(6.0, 0.6, 5.0), Transform::from_xyz(0.0, 0.3, 0.0), basalt * 1.2);
            put(m, &cuboid(4.4, 0.6, 3.6), Transform::from_xyz(0.0, 0.9, -0.3), basalt * 1.1);
            put(m, &cuboid(2.6, 1.0, 2.0), Transform::from_xyz(0.0, 1.7, -0.6), basalt);
            put(m, &cuboid(2.8, 4.2, 0.7), Transform::from_xyz(0.0, 3.2, -1.5), basalt);
            for s in [-1.0f32, 1.0] {
                put(m, &cuboid(0.6, 1.2, 2.0), Transform::from_xyz(s * 1.35, 2.3, -0.6), basalt * 1.1);
                put(m, &cone(0.4, 1.6, 5), Transform::from_xyz(s * 1.2, 5.9, -1.5), basalt);
            }
            put(m, &cone(0.5, 2.0, 5), Transform::from_xyz(0.0, 6.2, -1.5), basalt);
            // (veins of fire in the black stone, and a glow on the seat where he sits)
            for (x, y, a) in [(-0.9, 3.0, 0.3), (0.7, 3.6, -0.2), (0.0, 4.4, 0.1), (-1.6, 0.9, 1.2), (1.8, 0.7, -1.0)] {
                put(m, &cuboid(0.08, 1.1, 0.04), Transform::from_xyz(x, y, -1.13).with_rotation(Quat::from_rotation_z(a)), LinearRgba::rgb(4.5, 1.2, 0.2));
            }
            put(m, &cuboid(2.2, 0.03, 1.6), Transform::from_xyz(0.0, 2.21, -0.5), LinearRgba::rgb(2.0, 0.5, 0.1));
        }
        Shape::MineMouth => {
            let wood = lin(0x5a3e28);
            rock(m, Vec3::new(0.0, 1.6, -2.4), Vec3::new(4.2, 3.0, 2.6), Rock::Ash, 210);
            rock(m, Vec3::new(-3.4, 1.0, -0.8), Vec3::new(1.6, 1.4, 1.5), Rock::Ash, 211);
            rock(m, Vec3::new(3.5, 1.2, -1.0), Vec3::new(1.7, 1.6, 1.4), Rock::Ash, 212);
            put(m, &cuboid(2.6, 3.0, 0.4), Transform::from_xyz(0.0, 1.5, 0.15), lin(0x0a0806));
            for s in [-1.0f32, 1.0] {
                put(m, &cuboid(0.32, 3.2, 0.32), Transform::from_xyz(s * 1.45, 1.6, 0.5), wood);
            }
            put(m, &cuboid(3.5, 0.35, 0.4), Transform::from_xyz(0.0, 3.25, 0.5), wood);
            for s in [-0.45f32, 0.45] {
                put(m, &cuboid(0.08, 0.06, 5.0), Transform::from_xyz(s, 0.04, 2.6), lin(0x4a4448));
            }
            for i in 0..7 {
                put(m, &cuboid(1.2, 0.06, 0.16), Transform::from_xyz(0.0, 0.02, 0.6 + i as f32 * 0.7), wood * 0.8);
            }
            put(m, &cuboid(0.7, 0.04, 0.9), Transform::from_xyz(0.1, 0.0, 0.6), LinearRgba::rgb(1.6, 0.45, 0.08));
        }
        Shape::IceGate => {
            let ice = LinearRgba::rgb(0.75, 1.3, 1.8);
            for s in [-1.0f32, 1.0] {
                put(m, &cuboid(1.3, 6.0, 1.1), Transform::from_xyz(s * 2.6, 3.0, 0.0).with_rotation(Quat::from_rotation_z(s * -0.05)), ice);
                put(m, &cone(0.7, 2.2, 5), Transform::from_xyz(s * 2.6, 7.0, 0.0), ice * 1.1);
                put(m, &cone(0.5, 1.6, 5), Transform::from_xyz(s * 3.4, 0.7, 0.6).with_rotation(Quat::from_rotation_z(s * -0.5)), ice * 0.9);
            }
            put(m, &cuboid(7.0, 1.1, 1.2), Transform::from_xyz(0.0, 6.2, 0.0), ice * 1.05);
            // (frost lines in the rock before it, all running one way)
            for i in 0..5 {
                put(m, &cuboid(0.07, 0.03, 4.0 + i as f32), Transform::from_xyz(-1.6 + i as f32 * 0.8, 0.02, 3.0), LinearRgba::rgb(0.9, 1.8, 2.6));
            }
        }
        Shape::FrostAltar => {
            for (k, s) in [-1.0f32, 1.0].into_iter().enumerate() {
                rock(m, Vec3::new(s * 0.95, 0.4, 0.0), Vec3::new(0.45, 0.5, 0.6), Rock::Frost, 220 + k as u32);
            }
            put(m, &cuboid(2.8, 0.3, 1.4), Transform::from_xyz(0.0, 0.95, 0.0), lin(0x8a92a2));
            for i in 0..5 {
                put(m, &cuboid(0.06, 0.02, 3.5 + i as f32 * 0.6), Transform::from_xyz(-1.0 + i as f32 * 0.5, 0.02, 2.6), LinearRgba::rgb(0.9, 1.8, 2.6));
            }
            for i in 0..6 {
                let a = i as f32 * 1.05 + 0.2;
                put(m, &cone(0.18, 0.9 + (i % 3) as f32 * 0.4, 5), Transform::from_xyz(a.cos() * 2.1, 0.45, a.sin() * 1.7), LinearRgba::rgb(0.8, 1.6, 2.2));
            }
        }
        Shape::Barrow(snowy) => {
            let (side, top) = if snowy { (lin(0x6a7a6a), lin(0xe6ecf4)) } else { (lin(0x6a6a3a), lin(0xb8a852)) };
            m.add(&ico(1.0, 2), Transform::from_xyz(0.0, -0.8, 0.0).with_scale(Vec3::new(5.5, 3.2, 4.5)), move |_, _, n| mix(side, top, smoothstep(0.3, 0.8, n.y)));
            let st = lin(0x7a7e88);
            put(m, &cuboid(0.5, 2.0, 0.5), Transform::from_xyz(-1.0, 1.0, 4.1), st);
            put(m, &cuboid(0.5, 2.0, 0.5), Transform::from_xyz(1.0, 1.0, 4.1), st);
            put(m, &cuboid(2.8, 0.5, 0.6), Transform::from_xyz(0.0, 2.2, 4.1), st * 1.1);
            put(m, &cuboid(1.5, 1.8, 0.3), Transform::from_xyz(0.0, 0.9, 3.95), lin(0x141418));
            for i in 0..2 {
                let x = if i == 0 { -3.2 } else { 3.4 };
                put(m, &cuboid(0.6, 2.2, 0.4), Transform::from_xyz(x, 1.1, 4.4).with_rotation(Quat::from_rotation_z(0.08 * x)), st);
            }
            for i in 0..4 {
                put(m, &cuboid(0.06, 0.02, 3.0), Transform::from_xyz(-0.9 + i as f32 * 0.6, 0.02, 6.4), LinearRgba::rgb(0.9, 1.8, 2.6));
            }
        }
        Shape::AirHole => {
            rock(m, Vec3::new(0.0, 0.9, -1.0), Vec3::new(2.2, 1.6, 1.6), Rock::Grey, 230);
            rock(m, Vec3::new(-1.9, 0.5, 0.0), Vec3::new(1.0, 0.8, 1.0), Rock::Grey, 231);
            m.add(&ico(1.0, 1), Transform::from_xyz(0.2, 0.45, 0.4).with_scale(Vec3::new(0.65, 0.5, 0.3)), |_, _, _| [0.03, 0.025, 0.02, 1.0]);
            for i in 0..5 {
                let a = i as f32 * 0.6 - 1.2;
                put(m, &ico(0.12, 0), Transform::from_xyz(0.2 + a.sin() * 0.9, 0.05, 1.0 + a.cos() * 0.4), lin(0x5a4a36));
            }
        }
        Shape::WhiteStone => rock(m, Vec3::new(0.0, 0.32, 0.0), Vec3::new(0.48, 0.38, 0.42), Rock::Frost, 240),
        Shape::FallenStone => {
            let st = lin(0x8a8a86);
            put(m, &cuboid(1.4, 0.35, 2.3), Transform::from_xyz(0.0, 0.17, 0.0).with_rotation(Quat::from_rotation_y(0.4) * Quat::from_rotation_x(0.06)), st);
            put(m, &cuboid(0.9, 0.04, 1.2), Transform::from_xyz(0.1, 0.36, 0.1).with_rotation(Quat::from_rotation_y(0.4)), lin(0x5a5a56));
            put(m, &cuboid(1.4, 0.5, 0.4), Transform::from_xyz(-0.5, 0.25, -1.6).with_rotation(Quat::from_rotation_y(0.4)), st * 0.9);
            for i in 0..4 {
                let a = i as f32 * 1.4;
                put(m, &cyl(0.04, 0.5, 4), Transform::from_xyz(1.4 + a.cos() * 0.4, 0.03, 0.6 + a.sin() * 0.4).with_rotation(Quat::from_rotation_z(FRAC_PI_2) * Quat::from_rotation_x(a)), lin(0xd8d0c0));
            }
        }
        Shape::CultAltar => {
            let basalt = lin(0x2a2224);
            put(m, &cuboid(3.2, 0.9, 1.8), Transform::from_xyz(0.0, 0.45, 0.0), basalt);
            put(m, &cuboid(3.4, 0.14, 2.0), Transform::from_xyz(0.0, 0.95, 0.0), basalt * 1.25);
            put(m, &cuboid(2.6, 0.02, 0.2), Transform::from_xyz(0.0, 1.03, 0.0), LinearRgba::rgb(1.6, 0.15, 0.08));
            for s in [-1.0f32, 1.0] {
                put(m, &cuboid(0.5, 3.4, 0.5), Transform::from_xyz(s * 2.4, 1.7, -0.9), basalt * 1.1);
                put(m, &cone(0.55, 1.2, 4), Transform::from_xyz(s * 2.4, 3.9, -0.9).with_rotation(Quat::from_rotation_y(0.78)), lin(0x6a1a12));
            }
        }
        Shape::Pillar | Shape::PillarPropped => {
            let st = lin(0x6a625e);
            let lean = if s == Shape::Pillar { 0.07 } else { 0.03 };
            put(m, &cuboid(2.2, 1.0, 2.2), Transform::from_xyz(0.0, 0.5, 0.0), st * 0.9);
            put(m, &cuboid(1.7, 5.8, 1.7), Transform::from_xyz(0.0, 3.6, 0.0).with_rotation(Quat::from_rotation_z(lean)), st);
            put(m, &cuboid(0.07, 2.6, 0.05), Transform::from_xyz(0.3, 2.8, 0.88).with_rotation(Quat::from_rotation_z(0.4)), lin(0x141212));
            put(m, &cuboid(0.07, 1.6, 0.05), Transform::from_xyz(-0.2, 4.3, 0.88).with_rotation(Quat::from_rotation_z(-0.5)), lin(0x141212));
            for i in 0..4 {
                let a = i as f32 * 1.6 + 0.4;
                rock(m, Vec3::new(a.cos() * 1.7, 0.12, a.sin() * 1.7), Vec3::splat(0.25), Rock::Black, i + 250);
            }
            if s == Shape::PillarPropped {
                let wood = lin(0x8a6440);
                for (x, z) in [(0.0, 2.2), (2.2, 0.0), (-2.2, 0.3)] {
                    let foot = Vec3::new(x, 0.0, z);
                    let top = Vec3::new(x * 0.35, 4.6, z * 0.35);
                    let d = top - foot;
                    put(m, &cuboid(0.26, d.length(), 0.26), Transform::from_translation((foot + top) * 0.5).with_rotation(Quat::from_rotation_arc(Vec3::Y, d.normalize())), wood);
                    put(m, &cuboid(0.7, 0.2, 0.7), Transform::from_translation(foot + Vec3::Y * 0.1), wood * 0.8);
                }
                put(m, &cuboid(1.9, 0.18, 1.9), Transform::from_xyz(0.0, 4.6, 0.0), lin(0x5a4a3a));
            }
        }
        Shape::BridgeDeck(len) => {
            let len = len as f32;
            let wood = lin(0x7a5a3c);
            let n = (len / 0.6).ceil() as i32;
            for i in 0..n {
                let z = -len * 0.5 + (i as f32 + 0.5) * len / n as f32;
                put(m, &cuboid(3.4, 0.14, len / n as f32 * 0.9), Transform::from_xyz(0.0, 0.0, z), wood * if i % 3 == 0 { 0.85 } else { 1.0 });
            }
            for s in [-1.0f32, 1.0] {
                put(m, &cuboid(0.3, 0.5, len), Transform::from_xyz(s * 1.75, -0.2, 0.0), lin(0x4a3424));
                put(m, &cuboid(0.12, 0.12, len), Transform::from_xyz(s * 1.65, 1.0, 0.0), lin(0x5a4028));
                let k = (len / 2.5).ceil() as i32;
                for i in 0..=k {
                    put(m, &cuboid(0.12, 1.0, 0.12), Transform::from_xyz(s * 1.65, 0.5, -len * 0.5 + i as f32 * len / k as f32), lin(0x5a4028));
                }
            }
        }
        Shape::LavaPool => {
            m.add(&cyl(4.2, 0.08, 24), Transform::from_xyz(0.0, 0.04, 0.0), |lp, _, _| {
                let k = 0.75 + 0.25 * ((lp.x * 1.3).sin() * (lp.z * 1.7).cos());
                [5.0 * k, 1.5 * k, 0.25 * k, 1.0]
            });
            for i in 0..7 {
                let a = i as f32 * 0.9;
                put(m, &cuboid(0.9, 0.06, 0.5), Transform::from_xyz(a.cos() * (1.2 + (i % 3) as f32), 0.1, a.sin() * (1.5 + (i % 2) as f32)).with_rotation(Quat::from_rotation_y(a)), lin(0x1e1616));
            }
            for i in 0..14 {
                let a = i as f32 / 14.0 * TAU;
                rock(m, Vec3::new(a.cos() * 4.5, 0.2, a.sin() * 4.5), Vec3::new(0.7, 0.45, 0.6), Rock::Black, i + 260);
            }
        }
        Shape::GlassSpikes => {
            for i in 0..14 {
                let a = i as f32 * 2.4;
                let r = 2.0 + (i % 5) as f32 * 1.1;
                let h = 0.8 + (i % 4) as f32 * 0.7;
                let lean = Quat::from_rotation_z(0.35 * a.cos()) * Quat::from_rotation_x(0.35 * a.sin());
                put(m, &cone(0.25 + 0.08 * (i % 3) as f32, h, 5), Transform::from_xyz(a.cos() * r, h * 0.4, a.sin() * r).with_rotation(lean), if i % 3 == 0 { LinearRgba::rgb(0.5, 0.7, 0.8) } else { lin(0x16141c) });
            }
        }
    }
    mb
}

/// The rune of a boundary stone: a staff and a flame either side of it, on the stone's face (toward +z), cut in
/// (dark) or glowing.
fn rune(m: &mut MeshBuf, z: f32, c: LinearRgba) {
    put(m, &cuboid(0.07, 0.75, 0.04), Transform::from_xyz(0.0, 1.25, z), c);
    for s in [-1.0f32, 1.0] {
        put(m, &cuboid(0.06, 0.38, 0.04), Transform::from_xyz(s * 0.14, 1.36, z).with_rotation(Quat::from_rotation_z(s * 0.55)), c);
        put(m, &cuboid(0.06, 0.26, 0.04), Transform::from_xyz(s * 0.13, 1.0, z).with_rotation(Quat::from_rotation_z(-s * 0.6)), c);
    }
}

/// A rope ladder down a slope, through these points (the site's own frame), its rungs every half metre.
pub fn rope_ladder(points: &[Vec3]) -> MeshBuf {
    let mut m = MeshBuf::default();
    let rope = lin(0xb8a070);
    let wood = lin(0x8a6a48);
    let mut since = 0.0;
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        let d = b - a;
        let len = d.length();
        if len < 1e-3 {
            continue;
        }
        let rot = Quat::from_rotation_arc(Vec3::Y, d / len);
        for x in [-0.35f32, 0.35] {
            put(&mut m, &cuboid(0.05, len, 0.05), Transform::from_translation((a + b) * 0.5 + Vec3::X * x).with_rotation(rot), rope);
        }
        let mut t = 0.5 - since;
        while t < len {
            put(&mut m, &cuboid(0.78, 0.05, 0.08), Transform::from_translation(a + d * (t / len)), wood);
            t += 0.5;
        }
        since = (since + len) % 0.5;
    }
    m
}
