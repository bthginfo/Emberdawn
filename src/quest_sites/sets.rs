//! What each quest's place is made of: the parts of every `SpotLook`, `Waiting` and `Guarded`, and of the landmarks the
//! explorations look for, laid out in the place's own frame (+z toward whoever arrives, or as `facing` turns it).

use super::shapes::{Load, Rock, Shape};
use super::{Kit, Pose, When};
use crate::data::quests::{Guarded, SpotLook, Waiting, Q};
use crate::data::{CharModel, School};
use crate::world::layout::ZoneId;
use crate::world::props::TreeKind;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

use When::*;

/// A glTF model of the kits, and the scale it is used at in the world.
pub type M = (&'static str, f32);

const BARREL: M = ("models/town/barrel.gltf", 4.0);
const CRATE: M = ("models/town/crate_A_big.gltf", 4.0);
const CRATE_B: M = ("models/town/crate_B_big.gltf", 4.0);
const CRATE_LONG: M = ("models/town/crate_long_A.gltf", 4.0);
const SACK: M = ("models/town/sack.gltf", 6.0);
const TENT: M = ("models/town/tent.gltf", 4.5);
const PALLET: M = ("models/town/pallet.gltf", 4.0);
const BUCKET: M = ("models/town/bucket_water.gltf", 4.0);
const LUMBER: M = ("models/town/resource_lumber.gltf", 3.5);
const RACK: M = ("models/town/weaponrack.gltf", 4.0);
const WHEELBARROW: M = ("models/town/wheelbarrow.gltf", 4.0);
const PALE: M = ("models/town/fence_wood_straight.gltf", 5.5);
const FLAG_RED: M = ("models/town/flag_red.gltf", 8.0);
const FLAG_BLUE: M = ("models/town/flag_blue.gltf", 8.0);
const WELL_GREEN: M = ("models/town/building_well_green.gltf", 3.0);
const WELL_YELLOW: M = ("models/town/building_well_yellow.gltf", 3.0);
const ROCK_A: M = ("models/town/rock_single_A.gltf", 6.0);
const ROCK_C: M = ("models/town/rock_single_C.gltf", 6.0);
const ROCK_E: M = ("models/town/rock_single_E.gltf", 6.0);
const LANTERN: M = ("models/grave/lantern_standing.gltf", 1.0);
const POST_LANTERN: M = ("models/grave/post_lantern.gltf", 1.1);
const CANDLES: M = ("models/grave/candle_triple.gltf", 1.0);
const GRAVE_B: M = ("models/grave/grave_B.gltf", 1.3);
const SKULL: M = ("models/grave/skull.gltf", 0.35);
const BONE: M = ("models/grave/bone_A.gltf", 0.8);
const RIBCAGE: M = ("models/grave/ribcage.gltf", 1.2);
const DEAD_TREE: M = ("models/grave/tree_dead_medium.gltf", 1.4);
const DEAD_TREE_LARGE: M = ("models/grave/tree_dead_large.gltf", 1.3);
const DEAD_TREE_SMALL: M = ("models/grave/tree_dead_small.gltf", 1.4);
const BENCH: M = ("models/grave/bench.gltf", 1.0);
const KEG: M = ("models/dungeon/keg.glb", 0.45);
const WALL_BROKEN: M = ("models/dungeon/wall_broken.glb", 0.8);
const PILLAR: M = ("models/dungeon/pillar.glb", 0.8);
const COLUMN: M = ("models/dungeon/column.glb", 1.2);
const RUBBLE: M = ("models/dungeon/rubble_half.glb", 0.45);
const ARCH: M = ("models/grave/arch.gltf", 1.2);
const TOTEM: M = ("models/props/totem_pole.glb", 4.2);

/// Which way a place turns (its +z).
#[derive(Clone, Copy, Debug)]
pub enum Facing {
    /// toward whoever gave the quest (the hero comes from there)
    Giver,
    /// down toward the lowest ground near it (the water, the cliff's foot)
    Downhill,
    /// away from the nearest road (what is set up beside a road stands back from it, on +z)
    FromRoad,
    /// toward a point of the world
    Toward(Vec2),
}

/// The landmarks the explorations (and some hunts) send the hero to, where the world had nothing to show.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Mark {
    /// Ignarok's throne over the lava lake
    IgnarokThrone,
    /// the old mine on the north road, the glutlings' smoke coming out of it
    OldMine,
    /// the sacrificial stone where the ice sings
    FrostAltar,
    /// the barrow of the old jarls
    JarlBarrow,
    /// the gate of ice that should not be
    IceGate,
    /// the mouth of the raptors' gorge
    GorgeMouth,
    /// Knirz's air hole into the warrens, behind its white stone
    AirHole,
    /// the fallen gravestone where the red cloak meets the goblins
    OssricStone,
    /// the dragon cult's sacrificial stone, where Kaldrak calls her name
    CultAltar,
    /// the troll bridge: its deck between its two pillars
    TrollBridge,
    /// the barrows of the steppe, round Haldor's hut
    Barrows,
    /// the goblins' camp: tents, a totem, a fire
    GoblinCamp,
    /// the dryads' grove: old trees in a ring round the eldest, embers glowing in its bark
    DryadGrove,
    /// the scorpion pit's floor: shards of black glass standing out of the sand
    GlassCrater,
}

/// A landmark: what, where, the quest (and objective) it belongs to, and which way it faces.
pub type MarkAt = (Mark, Vec2, Option<(Q, usize)>, Facing);

/// Where the landmarks stand.
pub const MARKS: &[MarkAt] = &[
    (Mark::IgnarokThrone, Vec2::new(150.0, 334.0), Some((Q::HeartOfFire, 0)), Facing::Toward(Vec2::new(150.0, 300.0))),
    (Mark::OldMine, Vec2::new(310.0, 50.0), Some((Q::OldMine, 0)), Facing::Downhill),
    (Mark::FrostAltar, Vec2::new(260.0, -95.0), Some((Q::RuneVisions, 0)), Facing::Toward(Vec2::new(150.0, -345.0))),
    (Mark::JarlBarrow, Vec2::new(106.0, -219.0), Some((Q::RuneVisions, 1)), Facing::Toward(Vec2::new(150.0, -345.0))),
    (Mark::IceGate, Vec2::new(360.0, -260.0), Some((Q::RuneVisions, 2)), Facing::Toward(Vec2::new(150.0, -345.0))),
    (Mark::GorgeMouth, Vec2::new(-128.0, -900.0), Some((Q::RaptorTracks, 0)), Facing::Toward(Vec2::new(-150.0, -860.0))),
    (Mark::AirHole, Vec2::new(-166.0, -787.0), Some((Q::KnirzKnowsTheWay, 0)), Facing::FromRoad),
    (Mark::OssricStone, Vec2::new(-232.0, -994.0), Some((Q::RedCloak, 0)), Facing::Toward(Vec2::new(-260.0, -980.0))),
    (Mark::CultAltar, Vec2::new(170.0, -990.0), Some((Q::VoiceOfTheWing, 0)), Facing::Toward(Vec2::new(160.0, -960.0))),
    (Mark::TrollBridge, Vec2::new(120.0, -900.0), Some((Q::AshTrolls, 0)), Facing::Toward(Vec2::new(130.0, -910.0))),
    (Mark::Barrows, Vec2::new(-296.0, -978.0), Some((Q::BarrowTrolls, 0)), Facing::Toward(Vec2::new(-345.0, -945.0))),
    (Mark::GoblinCamp, Vec2::new(-462.0, -786.0), Some((Q::Outcasts, 0)), Facing::Toward(Vec2::new(-432.0, -800.0))),
    (Mark::DryadGrove, Vec2::new(-330.0, 935.0), Some((Q::EmberSeeds, 1)), Facing::Toward(Vec2::new(-250.0, 810.0))),
    (Mark::GlassCrater, Vec2::new(150.0, 960.0), Some((Q::ScorpionPit, 1)), Facing::Toward(Vec2::new(250.0, 820.0))),
    // the foot of the Leerenfürst's throne: a crater of burnt-out stars
    (Mark::GlassCrater, Vec2::new(972.0, -296.0), Some((Q::BeforeTheThrone, 0)), Facing::Toward(Vec2::new(995.0, -290.0))),
];

/// Which way a quest's place faces.
pub fn facing_use(l: SpotLook) -> Facing {
    match l {
        SpotLook::RopeLadder | SpotLook::Contraband | SpotLook::SignalFire => Facing::Downhill,
        SpotLook::OverturnedCoach | SpotLook::SlimedWell => Facing::FromRoad,
        _ => Facing::Giver,
    }
}

pub fn facing_courier(w: Waiting) -> Facing {
    match w {
        Waiting::Jonte | Waiting::ShellGatherers | Waiting::FeveredFerryman => Facing::Downhill,
        Waiting::BittenRanger => Facing::FromRoad,
        _ => Facing::Giver,
    }
}

pub fn facing_defend(g: Guarded) -> Facing {
    match g {
        Guarded::BargeLanding => Facing::Downhill,
        Guarded::CaravanCamp | Guarded::RamTrain => Facing::FromRoad,
        // (the outpost looks north, up the slope to the hort, whence they come)
        Guarded::Outpost => Facing::Toward(Vec2::new(320.0, -975.0)),
        _ => Facing::Giver,
    }
}

fn rock_of(z: ZoneId) -> Rock {
    match z {
        ZoneId::Ashen => Rock::Ash,
        ZoneId::Jungle | ZoneId::Moor => Rock::Moss,
        ZoneId::Desert => Rock::Sand,
        ZoneId::Dragon => Rock::Black,
        ZoneId::Frost | ZoneId::Crystal => Rock::Frost,
        ZoneId::Primal => Rock::Black,
        ZoneId::Spore => Rock::Moss,
        _ => Rock::Grey,
    }
}

/// The deed's place, before and after.
pub fn use_parts(k: &mut Kit, l: SpotLook) {
    match l {
        SpotLook::SlimedWell => {
            k.model(Always, WELL_GREEN, 0.0, 0.0).col(1.3);
            k.shape(Before, Shape::SlimeGoo, 0.0, 0.0);
            k.motes(Before, School::Nature, 2.5, 0.0, 1.0, 0.0);
            k.model(After, BUCKET, 1.5, 0.9).yaw(0.4);
            k.model(Always, WHEELBARROW, -2.2, 1.0).yaw(2.2);
            k.shape(Always, Shape::Sheaf, 2.4, -1.6);
            k.shape(Always, Shape::Sheaf, 3.0, -1.0).yaw(1.0);
        }
        SpotLook::RuneStone => {
            k.shape(Always, Shape::RuneStone, 0.0, 0.0).col(0.6);
            k.shape(After, Shape::RuneGlow, 0.0, 0.0);
            k.motes(After, School::Fire, 1.5, 0.0, 1.3, 0.45);
        }
        SpotLook::OfferingStump => {
            k.shape(Always, Shape::Stump, 0.0, 0.0).col(0.5);
            for (x, z) in [(-1.8, -0.6), (1.6, -1.2), (0.4, -2.2), (-1.2, 1.8)] {
                k.shape(Always, Shape::Reeds, x, z);
            }
            // (the loaf lies there once it is left, until Helga hears he took it)
            k.shape(Done, Shape::Bread, 0.0, 0.0).lift(0.65);
        }
        SpotLook::SeedBag => {
            k.model(Open, SACK, 0.05, 0.0).lift(0.64).yaw(0.6).scale(5.0);
        }
        SpotLook::OverturnedCoach => {
            k.shape(Always, Shape::CoachTipped, 0.0, 3.6).yaw(FRAC_PI_2).col(1.4);
            k.shape(Always, Shape::Wheel, 1.6, 0.6);
            k.model(Always, CRATE, -1.2, 1.8).yaw(0.5).tilt(0.0, 0.4);
            k.model(Always, CRATE_LONG, 2.4, 1.2).yaw(1.2);
            k.shape(Always, Shape::Planks, -0.4, 0.2);
            k.model(Before, SACK, 0.4, 2.2).yaw(0.3);
            k.model(Always, DEAD_TREE, -4.5, 6.5).yaw(1.0).col(0.5);
            // (the coachman up the tree, still; down by his coach once the sack is safe)
            k.folk(Before, CharModel::Rogue, 31, 0x6a4a3a, &[], Pose::Sit, -4.4, 6.4).lift(2.35).yaw(PI + 0.3);
            k.folk(After, CharModel::Rogue, 31, 0x6a4a3a, &[], Pose::Work, 1.2, 1.6).yaw(-2.4);
        }
        SpotLook::MossStone | SpotLook::BloodStone | SpotLook::ShadowStone => {
            let kind = match l {
                SpotLook::MossStone => 0,
                SpotLook::BloodStone => 1,
                _ => 2,
            };
            k.shape(Always, Shape::SealStone(kind), 0.0, 0.0).col(0.8);
            k.seal(Before, School::Shadow, 0.5, 0.0, 1.7, 0.5);
            k.motes(Before, School::Shadow, 2.0, 0.0, 1.7, 0.6);
            k.shape(After, Shape::StoneCrack, 0.0, 0.0);
            k.model(Always, CANDLES, 0.9, 0.9).yaw(0.4).scale(0.7);
        }
        SpotLook::CultDrum => {
            k.shape(Before, Shape::WarDrum, 0.0, 0.0).col(0.9);
            k.shape(After, Shape::DrumSmashed, 0.0, 0.0);
            k.model(Always, FLAG_RED, -1.8, -0.8).scale(7.0);
            k.model(Always, SKULL, 1.1, 0.9).yaw(2.5);
            k.model(Always, BONE, 1.4, 0.3).yaw(0.8);
        }
        SpotLook::FoulSpring => {
            let r = rock_of(k.zone);
            k.shape(Always, Shape::SpringRing(r), 0.0, 0.0).col(0.0);
            k.water(Before, true, 1.55, 0.0, 0.0);
            k.water(After, false, 1.55, 0.0, 0.0);
            k.motes(Before, School::Nature, 3.0, 0.0, 0.35, 0.0);
            if matches!(k.zone, ZoneId::Jungle) {
                k.shape(Always, Shape::Reeds, -2.4, 0.6);
                k.shape(Always, Shape::Reeds, 2.2, -1.2);
            } else {
                k.model(Always, SKULL, 2.3, 0.8).yaw(-0.6);
                k.model(Always, BONE, -2.2, -1.0).yaw(1.9);
            }
        }
        SpotLook::NameCairn => {
            k.shape(Always, Shape::Cairn, 0.0, 0.0).col(0.9);
            k.shape(After, Shape::FrostLotus, 0.1, 0.05).lift(1.04).scale(2.0);
            k.motes(After, School::Frost, 2.0, 0.0, 1.3, 0.0);
        }
        SpotLook::SignalFire => {
            k.shape(Before, Shape::Beacon, 0.0, 0.0).col(0.9);
            k.fire(Before, 0.0, 0.0, 0.7);
            k.shape(After, Shape::Charred, 0.0, 0.0).col(0.9);
            k.model(Always, CRATE_LONG, -2.2, -1.6).yaw(0.7);
            k.model(Always, LUMBER, 2.4, -1.4).yaw(-0.4);
        }
        SpotLook::RopeLadder => {
            k.shape(Before, Shape::LadderPosts, 0.0, 0.0);
            k.shape(After, Shape::CutRopes, 0.0, 0.0);
            let pts = k.down_the_slope(0.4, 28.0, 0.12);
            k.mesh(Before, super::shapes::rope_ladder(&pts));
            k.model(Always, SACK, -1.4, -1.0).yaw(0.4);
        }
        SpotLook::Contraband => {
            let gone = BeforeUnless(Q::JonteWarned);
            k.model(Always, PALLET, -0.9, -0.6);
            k.model(Always, PALLET, 0.6, -0.9).yaw(0.3);
            k.model(gone, CRATE, -1.1, -0.7).yaw(0.2).col(0.6);
            k.model(gone, CRATE_B, -0.4, -0.5).yaw(-0.3);
            k.model(gone, CRATE, -0.8, -0.6).lift(0.84).yaw(0.7);
            k.model(gone, BARREL, 0.8, -1.0);
            k.model(gone, BARREL, 1.4, -0.4);
            k.model(gone, SACK, 0.6, 0.4).yaw(1.2);
            k.model(gone, SACK, 1.2, 0.5).yaw(0.2);
            k.model(gone, CRATE_LONG, -1.6, 0.6).yaw(1.3);
            k.model(Always, LANTERN, 2.0, -1.4).scale(0.8);
            // (the harbour's flag planted on the empty pallets, once it is all taken in the harbour's name)
            k.model(After, FLAG_BLUE, 0.0, -0.6).scale(6.0);
        }
        SpotLook::OpenGrave => {
            k.model(Always, GRAVE_B, 0.0, -1.6).col(0.9);
            k.shape(Before, Shape::GraveHole, 0.0, 0.4);
            k.motes(Before, School::Shadow, 2.0, 0.0, 0.3, 0.4);
            k.shape(After, Shape::GraveMound, 0.0, 0.4);
            k.model(After, CANDLES, -1.2, -0.6);
            k.model(After, CANDLES, 1.2, -0.6).yaw(1.0);
            k.motes(After, School::Holy, 1.5, 0.0, 0.6, 0.4);
            k.shape(Always, Shape::HolyWater, 1.8, 1.2).col(0.4);
        }
        SpotLook::StakePlace => {
            k.shape(Before, Shape::MarkerPeg, 0.0, 0.0);
            k.shape(After, Shape::BlessedStake, 0.0, 0.0).col(0.3);
            k.motes(After, School::Holy, 1.6, 0.0, 2.2, 0.0);
            k.seal(After, School::Holy, 1.3, 0.0, 0.08, 0.0).ground();
        }
        SpotLook::FallenSpark => {
            k.shape(Before, Shape::SparkCore, 0.0, 0.0);
            k.motes(Before, School::Fire, 3.0, 0.0, 0.4, 0.0);
            k.shape(After, Shape::BurntRing, 0.0, 0.0);
        }
        SpotLook::GoblinCage => {
            k.shape(Before, Shape::Cage, 0.0, 0.0).col(0.95);
            k.shape(After, Shape::CageOpen, 0.0, 0.0).col(0.95);
            k.beast(Before, CharModel::Goblin, Some(0x8ab060), Pose::Stand, 0.0, -0.1).scale(0.62);
            k.model(Always, BONE, 1.4, 0.4).yaw(0.4);
            k.model(Always, SKULL, -1.3, 0.8).yaw(-1.0);
        }
        SpotLook::SickDryadTree => {
            // (sick: the tree dead and smouldering, the ground round it scorched, the brush about it withered; healed:
            // the tree in leaf, green brush round its foot and a ring of the grove's green light in the grass. Both are
            // plain at the hero's own height, not only up in the crown)
            k.model(Before, DEAD_TREE_LARGE, 0.0, 0.0).yaw(0.6).col(0.6);
            k.shape(Before, Shape::EmberSeeds, 0.0, 0.0);
            k.shape(Before, Shape::BurntRing, 0.0, 0.0).scale(2.1);
            k.shape(Before, Shape::Charred, 0.9, -0.7).scale(0.55).yaw(0.8);
            k.fire(Before, 0.6, -0.5, 0.2).scale(0.75);
            k.motes(Before, School::Fire, 2.2, 0.0, 1.4, 0.0);
            for (x, z, y, s) in [(-2.4f32, -0.8f32, 0.4f32, 1.0f32), (2.1, -1.6, 2.2, 0.85), (1.5, 2.2, 4.0, 0.9), (-1.7, 2.0, 5.3, 0.75)] {
                k.model(Before, DEAD_TREE_SMALL, x, z).yaw(y).scale(DEAD_TREE_SMALL.1 * s);
            }
            k.tree(After, TreeKind::Forest, 1, 0.0, 0.0).scale(0.9).col(0.6);
            k.ground_seal(After, School::Nature, 2.2, 0.0, 0.0);
            for (x, z, s, v) in [(-2.3f32, -0.9f32, 0.75f32, 0u32), (2.0, -1.5, 0.65, 1), (1.4, 2.1, 0.7, 0), (-1.6, 1.9, 0.6, 1)] {
                k.tree(After, TreeKind::BushGreen, v, x, z).scale(s);
            }
            k.motes(After, School::Nature, 2.2, 0.0, 1.0, 0.0);
        }
        SpotLook::OpenWell => {
            k.model(Always, WELL_YELLOW, 0.0, 0.0).col(1.3);
            k.shape(Before, Shape::GlassShards, 0.0, 0.0);
            k.motes(Before, School::Frost, 2.0, 0.0, 0.9, 0.0);
            k.shape(After, Shape::WellBoards, 0.0, 0.0);
            k.model(Always, BUCKET, -1.6, 0.8).yaw(0.8);
        }
        SpotLook::MirrorPlinth => {
            k.shape(Always, Shape::Plinth, 0.0, 0.0).col(0.55);
            // (each mirror, set up, throws its light toward the pit in the south-west)
            let toward = k.face_world(0.0, 0.0, Vec2::new(150.0, 940.0));
            k.shape(After, Shape::Mirror, 0.0, 0.0).lift(0.48).yaw(toward);
            k.motes(After, School::Holy, 2.0, 0.0, 1.6, 0.0);
        }
        SpotLook::GlassPlinth => {
            k.shape(Always, Shape::Plinth, 0.0, 0.0).col(0.55);
            k.shape(After, Shape::SoundGlass, 0.0, 0.0).lift(0.0);
            k.motes(After, School::Frost, 1.6, 0.0, 1.6, 0.0);
        }
        SpotLook::AncientWell => {
            k.shape(Always, Shape::OldWell, 0.0, 0.0).col(1.4);
            k.water(Always, false, 1.15, 0.0, 0.0).lift(-0.05);
            k.shape(After, Shape::GlassGlow, 0.0, 0.0).lift(0.2);
            k.motes(After, School::Arcane, 2.0, 0.0, 0.6, 0.0);
        }
        SpotLook::BridgePillar => {
            k.shape(Before, Shape::Pillar, 0.0, 0.0).col(1.2);
            k.shape(After, Shape::PillarPropped, 0.0, 0.0).col(1.2);
        }
        SpotLook::ColdEgg => {
            k.shape(Always, Shape::Nest(Rock::Black), 0.0, 0.0);
            k.shape(Before, Shape::ColdEgg, 0.0, 0.0);
        }
        SpotLook::DragonClutch => {
            k.shape(Always, Shape::Nest(Rock::Black), 0.0, 0.0);
            k.shape(Before, Shape::Eggs, 0.0, 0.0);
            k.motes(Before, School::Fire, 1.5, 0.0, 0.6, 0.0);
            k.shape(After, Shape::EggShards, 0.0, 0.0);
        }
        SpotLook::AshVent => {
            k.shape(Always, Shape::LavaVent, 0.0, 0.0).col(1.4);
            k.fire(Always, 0.0, 0.0, 0.2);
            k.shape(Always, Shape::Anvil, 2.8, 1.6).yaw(-0.5).col(0.6);
            k.model(Always, SKULL, -2.6, 1.8).yaw(0.9);
        }
    }
}

/// Whoever waits at the end of a ride against the clock, and what is round them.
pub fn courier_parts(k: &mut Kit, w: Waiting) {
    match w {
        Waiting::BittenRanger => {
            k.folk(Active, CharModel::Rogue, 41, 0x4a6a3a, &[], Pose::Sit, 0.0, 1.2);
            k.model(Active, SACK, -0.6, 0.4).yaw(0.3);
            k.model(Active, SACK, 0.5, 0.3).yaw(-0.4);
            k.model(Active, SACK, 0.0, 0.2).lift(0.3).yaw(1.4);
            k.shape(Active, Shape::Bedroll(2), 1.6, 1.8).yaw(0.4);
        }
        Waiting::BurntScout => {
            k.shape(Active, Shape::Bedroll(0), 0.0, 0.0);
            k.folk(Active, CharModel::Barbarian, 52, 0x8a5a3a, &[], Pose::Lie, 0.0, 0.9).yaw(PI).scale(0.88);
            k.folk(Active, CharModel::Barbarian, 53, 0x6a4a3a, &[], Pose::Sit, 1.1, 0.1).yaw(-FRAC_PI_2).scale(0.88);
            k.folk(Active, CharModel::Knight, 54, 0x7a3a2a, &["2H_Axe"], Pose::Stand, -2.4, 1.8).yaw(0.4).scale(0.88);
            k.model(Active, SACK, 1.2, -1.2).yaw(0.8);
            k.model(Active, BUCKET, -0.9, -0.6);
        }
        Waiting::PassWatch => {
            k.model(Always, TENT, -3.2, -3.0).yaw(0.6).col(1.9);
            k.shape(Always, Shape::Brazier, 1.4, 0.0).col(0.5);
            k.fire(Always, 1.4, 0.0, 1.15);
            k.model(Always, FLAG_BLUE, -5.0, 0.6);
            k.model(Always, RACK, 2.6, -2.6).yaw(-0.5);
            k.folk(Always, CharModel::Knight, 61, 0x4a5a7a, &["1H_Sword", "Round_Shield"], Pose::Stand, 2.6, 1.0).yaw(-1.4);
            k.folk(Always, CharModel::Barbarian, 62, 0x5a6a7a, &["2H_Axe"], Pose::Stand, 0.2, 1.6).yaw(1.9);
            // (the kettle they wait for: once it is brought, it stands by the fire)
            k.shape(Done, Shape::Cauldron, 0.4, -0.6).scale(0.6);
        }
        Waiting::Jonte => {
            k.shape(Pending, Shape::Rowboat, 0.8, 6.5).yaw(1.3);
            k.folk(Active, CharModel::Rogue, 71, 0x3a4a6a, &[], Pose::Work, 1.9, 1.4).yaw(-2.6);
        }
        Waiting::ShellGatherers => {
            k.folk(Active, CharModel::Rogue, 81, 0x8a7a5a, &[], Pose::Work, -1.5, 1.0).yaw(0.4);
            k.folk(Active, CharModel::RogueHooded, 82, 0x5a6a7a, &[], Pose::Work, 2.2, 2.4).yaw(-0.8);
            k.folk(Active, CharModel::Rogue, 83, 0xa07a5a, &[], Pose::Stand, 0.4, 0.2).yaw(2.8).scale(0.62);
            k.folk(Active, CharModel::Mage, 84, 0x6a5a4a, &[], Pose::Work, -3.6, 3.0).yaw(1.2).old();
            k.shape(Active, Shape::Basket, -0.8, 1.6);
            k.shape(Active, Shape::Basket, 1.6, 3.0);
            k.shape(Active, Shape::Basket, -3.0, 3.6);
            k.model(Active, BUCKET, 0.9, 0.9);
        }
        Waiting::FeveredFerryman => {
            k.shape(Always, Shape::Jetty(14), 0.0, 3.0).anchor_root(0.25).col(0.0);
            k.shape(Always, Shape::FerryRaft, 2.6, 13.0).sea(0.05).yaw(0.1);
            k.model(Always, POST_LANTERN, -1.5, 3.2);
            k.shape(Always, Shape::RopeCoil, 1.0, 3.6).anchor_root(0.3);
            k.shape(Active, Shape::Bedroll(1), -2.6, -0.4).yaw(0.3);
            k.folk(Active, CharModel::Barbarian, 91, 0x5a5a4a, &[], Pose::Lie, -2.6, 0.5).yaw(PI + 0.3);
            k.folk(Active, CharModel::Rogue, 92, 0x7a6a4a, &[], Pose::Sit, -1.4, -0.3).yaw(-1.4).scale(0.64);
            k.model(Always, BARREL, 2.4, 0.6);
        }
        Waiting::Haldor => {
            k.shape(Always, Shape::Hut(2), -4.5, -4.0).yaw(0.5).col(2.2);
            k.model(Always, LUMBER, -0.6, -5.2).yaw(0.4);
            k.model(Always, BENCH, 2.2, -2.0).yaw(-0.6);
            k.model(Always, LANTERN, -2.0, -1.2).scale(0.8);
        }
        Waiting::Town => {}
        Waiting::StrandedCaravan => {
            k.shape(Always, Shape::WagonBroken, 3.6, -2.2).yaw(0.5).col(1.6);
            k.model(Always, BARREL, 1.2, -3.8).tilt(FRAC_PI_2, 0.0).yaw(0.3);
            k.model(Always, BARREL, 2.2, -4.4).tilt(FRAC_PI_2, 0.0).yaw(1.4);
            k.model(Always, BARREL, -0.4, -3.2);
            k.model(Always, TENT, -4.0, -2.0).yaw(-0.4).col(1.9);
            k.beast(Always, CharModel::Horse, Some(0x9a7a5a), Pose::Stand, -3.0, 2.8).yaw(1.9);
            k.folk(Always, CharModel::Rogue, 101, 0x9a6a4a, &[], Pose::Sit, -1.6, -1.2).yaw(0.5);
            k.folk(Always, CharModel::Rogue, 102, 0xb08a4a, &[], Pose::Sit, -2.4, -0.2).yaw(1.2).scale(0.6);
            k.folk(Always, CharModel::Mage, 103, 0x8a5a3a, &[], Pose::Sit, -0.9, -2.4).yaw(0.1).scale(0.64);
            // (the water skins the hero brought, beside them once given)
            k.model(Done, SACK, -1.0, -0.4).yaw(0.4);
            k.model(Done, BUCKET, -0.2, -0.8);
        }
        Waiting::BridgeWatch => {
            k.model(Always, TENT, -5.4, -4.0).yaw(0.3).col(1.9);
            k.shape(Always, Shape::FireRing, -1.0, -2.6).col(0.9);
            k.fire(Always, -1.0, -2.6, 0.5);
            k.model(Always, RACK, 3.6, -3.2).yaw(-0.4);
            k.folk(Always, CharModel::Knight, 111, 0x8a6a5a, &["1H_Sword", "Round_Shield"], Pose::Stand, 2.4, 1.2).yaw(0.6);
            k.folk(Always, CharModel::Barbarian, 112, 0x7a5a4a, &["2H_Axe"], Pose::Stand, -2.6, 0.6).yaw(-0.4);
            k.folk(Always, CharModel::Knight, 113, 0x6a5a5a, &["1H_Crossbow"], Pose::Stand, 0.6, -4.8).yaw(2.6);
            k.folk(Always, CharModel::Rogue, 114, 0x8a6a4a, &[], Pose::Sit, -0.2, -1.4).yaw(PI);
            k.beast(Always, CharModel::Wolf, Some(0x7a5a3a), Pose::Stand, 1.2, 2.2).yaw(0.4).scale(0.55);
            // (the pitch and the ropes, once they are brought)
            k.model(Done, KEG, 3.4, -0.8);
            k.model(Done, KEG, 4.2, -0.2).yaw(0.6);
            k.shape(Done, Shape::RopeCoil, 3.0, 0.6);
        }
    }
}

/// What is held, and who holds it with the hero.
pub fn defend_parts(k: &mut Kit, g: Guarded) {
    match g {
        Guarded::HarvestWagon => {
            k.shape(Pending, Shape::Wagon(Load::Sheaves), 0.0, 0.0).yaw(0.3).col(1.7);
            k.beast(Pending, CharModel::Horse, Some(0x8a6a4a), Pose::Stand, 0.75, 3.7).yaw(0.3);
            for (x, z, y) in [(3.0, 1.0, 0.0), (3.6, -1.2, 0.8), (-2.8, 2.0, 0.4), (-3.4, -0.6, 1.4), (1.2, -3.6, 2.2), (-1.0, -4.0, 0.2)] {
                k.shape(Always, Shape::Sheaf, x, z).yaw(y);
            }
            k.folk(Open, CharModel::Barbarian, 121, 0x8a6a3a, &[], Pose::Work, 2.2, 0.0).yaw(-1.6);
            k.folk(Open, CharModel::Rogue, 122, 0x6a7a3a, &[], Pose::Work, -2.0, -1.4).yaw(1.2);
        }
        Guarded::CaravanCamp => {
            k.shape(Pending, Shape::Wagon(Load::Canvas), -3.4, 2.6).yaw(0.4).col(1.7);
            k.shape(Pending, Shape::Wagon(Load::Crates), 3.6, 3.4).yaw(-0.5).col(1.7);
            k.beast(Pending, CharModel::Horse, Some(0x4a3a2a), Pose::Stand, -6.6, 5.6).yaw(1.4);
            k.beast(Pending, CharModel::Horse, Some(0x6a5040), Pose::Stand, -7.0, 3.2).yaw(1.7);
            k.shape(Pending, Shape::FireRing, 0.0, 6.0).col(0.9);
            k.fire(Pending, 0.0, 6.0, 0.5);
            k.model(Pending, SACK, 1.4, 8.0).yaw(0.4);
            k.model(Pending, SACK, 2.0, 8.4).yaw(-0.6);
            k.model(Pending, BARREL, -1.8, 8.2);
            k.model(Pending, CRATE, 0.4, 9.0).yaw(0.4);
            k.folk(Pending, CharModel::Rogue, 131, 0x8a4a3a, &["1H_Crossbow"], Pose::Stand, 1.6, 4.8).yaw(PI + 0.4);
            k.folk(Pending, CharModel::Barbarian, 132, 0x6a5a3a, &[], Pose::Sit, -1.2, 7.2).yaw(2.4);
            k.folk(Pending, CharModel::Knight, 133, 0x5a6a4a, &[], Pose::Work, 4.6, 1.6).yaw(-0.8);
        }
        Guarded::RamTrain => {
            k.shape(Always, Shape::Trough, 0.0, 6.0).yaw(FRAC_PI_2).col(0.9);
            k.model(Always, ROCK_A, -6.0, 9.0).yaw(0.6).scale(9.0).col(1.4);
            k.model(Always, ROCK_C, 5.4, 10.4).yaw(2.1).scale(9.0).col(1.4);
            k.model(Always, ROCK_E, -1.0, 12.0).yaw(1.2).scale(8.0).col(1.2);
            for (i, (x, z, y)) in [(-1.6, 4.8, 0.0), (1.4, 4.6, 0.3), (-1.2, 7.4, PI), (1.8, 7.2, PI - 0.4)].into_iter().enumerate() {
                k.beast(Pending, CharModel::Sheep, Some([0x8a7a6a, 0xa89a88, 0x6a5a4a, 0x9a8a78][i]), Pose::Stand, x, z).yaw(y).scale(1.15);
            }
            k.model(Pending, SACK, 3.6, 4.0).yaw(0.3);
            k.model(Pending, SACK, 4.2, 4.4).yaw(1.2);
            k.model(Pending, CRATE, 3.8, 3.0).yaw(0.2);
            k.folk(Pending, CharModel::Barbarian, 141, 0x7a5a3a, &["2H_Axe"], Pose::Stand, 3.0, 1.6).yaw(PI);
            k.folk(Pending, CharModel::Rogue, 142, 0x6a6a5a, &[], Pose::Work, -3.2, 6.0).yaw(FRAC_PI_2);
        }
        Guarded::HuntingLodge => {
            k.shape(Always, Shape::Hut(1), 0.0, -2.0).col(2.2);
            k.shape(Always, Shape::PeltFrame, 3.4, 1.0).yaw(-0.6);
            k.shape(Always, Shape::PeltFrame, -3.2, 1.4).yaw(0.7);
            k.model(Always, LUMBER, 2.6, -3.4).yaw(FRAC_PI_2);
            k.model(Always, BARREL, -2.4, -0.4);
            k.shape(Always, Shape::FireRing, 0.2, 2.6).col(0.9);
            k.fire(Always, 0.2, 2.6, 0.5);
            // (Skadi, who asked the hero to hold it with her, at her door with her crossbow)
            k.folk(Open, CharModel::RogueHooded, 201, 0xe0e8f0, &["2H_Crossbow"], Pose::Stand, 1.2, 0.4);
        }
        Guarded::LighthouseFire => {
            k.shape(Always, Shape::Beacon, 0.0, 0.0).col(1.0);
            k.fire(Always, 0.0, 0.0, 0.8);
            k.model(Always, LUMBER, -2.6, -1.4).yaw(0.4);
            k.model(Always, BARREL, 2.2, -1.2);
            k.model(Always, BARREL, 2.6, -0.4);
            k.folk(Open, CharModel::Barbarian, 151, 0x4a5a6a, &["2H_Axe"], Pose::Stand, 2.0, 1.6).yaw(0.4);
        }
        Guarded::BargeLanding => {
            k.shape(Always, Shape::Jetty(12), 0.0, 4.0).anchor_root(0.2);
            k.shape(Always, Shape::Barge, 2.6, 11.0).sea(0.05);
            k.model(Always, LUMBER, -2.4, 1.2).yaw(0.3);
            k.model(Always, CRATE, 2.4, 1.6).yaw(0.4);
            k.model(Always, CRATE, 2.8, 2.4).yaw(-0.2);
            k.model(Always, POST_LANTERN, -1.5, 4.2);
            k.folk(Open, CharModel::Barbarian, 161, 0x5a4a3a, &[], Pose::Work, 1.0, 3.0).yaw(PI);
            k.folk(Open, CharModel::Rogue, 162, 0x4a5a4a, &[], Pose::Work, -1.2, 2.2).yaw(2.6);
        }
        Guarded::IlseHut => {
            k.shape(Always, Shape::Hut(2), 0.0, -3.0).col(2.2);
            k.shape(Always, Shape::Cauldron, 2.6, 0.4).col(0.5);
            k.motes(Always, School::Nature, 1.5, 2.6, 0.9, 0.4);
            k.model(Always, LANTERN, -2.0, -0.4).scale(0.8);
            k.folk(Open, CharModel::RogueHooded, 171, 0x5a4a6a, &[], Pose::Stand, 0.4, 0.6);
        }
        Guarded::PlunderedCaravan => {
            k.shape(Always, Shape::WagonTipped, 0.0, -1.0).yaw(0.4).col(1.6);
            k.shape(Always, Shape::Planks, 2.6, 1.4);
            k.shape(Always, Shape::Arrows, -2.4, 1.6);
            k.shape(Always, Shape::Arrows, 1.4, -3.6);
            k.model(Always, SACK, -2.8, -1.6).yaw(1.0);
            k.model(Always, BARREL, 3.0, -2.4).tilt(FRAC_PI_2, 0.0).yaw(0.6);
        }
        Guarded::SeedlingBeds => {
            k.shape(Always, Shape::SeedBeds, 0.0, 0.0).col(0.0);
            k.model(Always, BUCKET, 2.4, 2.8);
            k.model(Always, WHEELBARROW, -2.8, 3.0).yaw(0.7);
            k.folk(Open, CharModel::Mage, 181, 0x4a7a4a, &["2H_Staff"], Pose::Stand, 0.0, 3.6).yaw(PI);
            k.folk(Open, CharModel::Rogue, 182, 0x5a8a4a, &[], Pose::Work, -3.0, -1.0).yaw(FRAC_PI_2);
        }
        Guarded::SandmarkRuins => {
            for (x, z, y) in [(-7.5, -3.0, 0.4), (6.5, -5.5, -0.6), (-3.0, 8.0, 1.6)] {
                k.model(Always, WALL_BROKEN, x, z).yaw(y).col(1.0);
            }
            k.model(Always, PILLAR, 7.8, 3.0).col(0.7);
            k.model(Always, COLUMN, -6.0, 5.0);
            k.model(Always, COLUMN, 4.0, 7.6);
            k.model(Always, ARCH, 0.0, -8.5).yaw(0.1).col(0.0);
            k.model(Always, RUBBLE, -9.0, 2.6).yaw(1.0);
            k.model(Always, RUBBLE, 3.6, -9.6).yaw(2.4);
        }
        Guarded::BroodRock => {
            for (x, z) in [(-7.0, 3.0), (6.0, 5.0), (-4.0, -7.0), (8.0, -3.0), (1.0, 9.0)] {
                k.shape(Always, Shape::Boulder(Rock::Black), x, z).yaw(x).scale(1.4).col(1.5);
            }
            k.model(Always, RIBCAGE, 3.6, 2.0).yaw(0.7);
            k.model(Always, SKULL, -3.0, 3.6).yaw(-0.5);
            k.model(Always, BONE, 2.0, -3.8).yaw(1.4);
        }
        Guarded::Outpost => {
            // (the palisade toward the hort, its tents and fires behind it)
            for i in 0..5 {
                let x = -11.0 + i as f32 * 5.5;
                k.model(Always, PALE, x, 9.0).yaw(-FRAC_PI_2);
            }
            k.model(Always, TENT, -6.0, -5.0).yaw(0.3).col(1.9);
            k.model(Always, TENT, 5.0, -6.0).yaw(-0.4).col(1.9);
            for (x, z) in [(-3.0, 4.0), (4.0, 3.0)] {
                k.shape(Always, Shape::FireRing, x, z).col(0.9);
                k.fire(Always, x, z, 0.5);
            }
            k.model(Always, FLAG_RED, -9.0, 6.0);
            k.model(Always, FLAG_RED, 9.0, 6.0);
            k.model(Always, RACK, 0.0, -3.0);
            k.folk(Always, CharModel::Knight, 191, 0xa83a2a, &["1H_Sword", "Round_Shield"], Pose::Stand, -2.0, 7.0);
            k.folk(Always, CharModel::Knight, 192, 0xa83a2a, &["1H_Crossbow"], Pose::Stand, 5.0, 7.2).yaw(-0.2);
            k.folk(Always, CharModel::Barbarian, 193, 0x8a3a2a, &["2H_Sword"], Pose::Stand, 1.0, 5.6).yaw(0.2);
        }
    }
}

/// A landmark the explorations look for.
pub fn mark_parts(k: &mut Kit, m: Mark) {
    match m {
        Mark::IgnarokThrone => {
            k.shape(Always, Shape::Throne, 0.0, 0.0).col(2.8);
            k.shape(Always, Shape::LavaPool, 0.0, 10.0).lift(0.05).col(4.0);
            k.fire(Always, 0.0, 10.0, 0.1).scale(1.4);
            for x in [-4.0f32, 4.0] {
                k.shape(Always, Shape::Brazier, x, 2.6).scale(1.4).col(0.6);
                k.fire(Always, x, 2.6, 1.6);
            }
        }
        Mark::OldMine => {
            k.shape(Always, Shape::MineMouth, 0.0, 0.0).col(3.0);
            k.motes(Always, School::Fire, 3.0, 0.0, 1.4, 0.8);
            k.model(Always, WHEELBARROW, 2.6, 3.4).yaw(0.6);
            k.model(Always, LUMBER, -3.0, 2.8).yaw(-0.3);
        }
        Mark::FrostAltar => {
            k.shape(Always, Shape::FrostAltar, 0.0, 0.0).col(1.4);
            k.motes(Always, School::Frost, 2.0, 0.0, 1.3, 0.0);
        }
        Mark::JarlBarrow => {
            k.shape(Always, Shape::Barrow(true), 0.0, -4.0).col(4.2);
            k.model(Always, CANDLES, 1.6, 0.8).scale(0.8);
        }
        Mark::IceGate => {
            k.shape(Always, Shape::IceGate, 0.0, 0.0);
            k.motes(Always, School::Frost, 3.0, 0.0, 3.0, 0.0);
        }
        Mark::GorgeMouth => {
            for (x, z, y, s) in [(-8.0, -2.0, 0.4, 2.4), (-9.5, -7.0, 1.6, 2.8), (8.5, -1.0, 2.5, 2.4), (10.0, -7.5, 0.8, 3.0)] {
                k.shape(Always, Shape::Boulder(Rock::Sand), x, z).yaw(y).scale(s).col(2.6);
            }
            k.model(Always, RIBCAGE, 1.4, 1.2).yaw(0.6);
            k.model(Always, BONE, -1.8, 3.0).yaw(1.0);
            k.model(Always, SKULL, 2.4, -1.6).yaw(-0.8);
        }
        Mark::AirHole => {
            k.shape(Always, Shape::AirHole, 0.0, 0.0).col(1.6);
            k.shape(Always, Shape::WhiteStone, 0.3, 1.6);
            k.motes(Always, School::Physical, 1.0, 0.2, 0.6, 0.6);
        }
        Mark::OssricStone => {
            k.shape(Always, Shape::FallenStone, 0.0, 0.0).col(1.0);
            k.model(Always, LANTERN, 1.8, 1.2).scale(0.8);
            k.model(Always, CRATE, -1.8, 1.4).yaw(0.5);
        }
        Mark::CultAltar => {
            k.shape(Always, Shape::CultAltar, 0.0, 0.0).col(1.6);
            k.model(Always, CANDLES, -1.0, 1.4);
            k.model(Always, CANDLES, 1.2, 1.3).yaw(1.0);
            k.model(Always, SKULL, 0.4, 1.8).yaw(0.3);
            k.motes(Always, School::Fire, 1.5, 0.0, 1.2, 0.0);
        }
        Mark::TrollBridge => {
            // (the deck from rim to rim over the gully, beside its two pillars, a little higher at the higher end)
            // (where it is walked on: `TROLL_DECK`, which the ground follows; its planks' tops at that height)
            let (wa, wb, _) = crate::world::layout::TROLL_DECK;
            let (a, b) = (k.local(wa), k.local(wb));
            let lift = crate::world::layout::TROLL_DECK_LIFT - 0.07;
            let (ha, hb) = (k.land_at(a) + lift, k.land_at(b) + lift);
            let mid = (a + b) * 0.5;
            let len = a.distance(b) + 2.0;
            let yaw = (b - a).x.atan2((b - a).y);
            let base = k.root_ground();
            k.shape(Always, Shape::BridgeDeck(len.round() as u8), mid.x, mid.y).yaw(yaw).tilt(-((hb - ha) / a.distance(b)).asin(), 0.0).anchor_root((ha + hb) * 0.5 - base);
        }
        Mark::Barrows => {
            k.shape(Always, Shape::Barrow(false), 0.0, 0.0).col(4.2);
            k.shape(Always, Shape::Barrow(false), -14.0, 11.0).yaw(0.8).scale(0.8).col(3.4);
            k.shape(Always, Shape::Barrow(false), 13.0, 14.0).yaw(-0.7).scale(0.7).col(3.0);
        }
        Mark::GoblinCamp => {
            for (x, z, y) in [(-6.0, -4.0, 0.4), (5.0, -6.0, -0.7), (-8.0, 5.0, 2.0)] {
                k.model(Always, TENT, x, z).yaw(y).col(1.9);
            }
            k.model(Always, TOTEM, 0.0, -2.0).col(0.5);
            k.shape(Always, Shape::FireRing, 1.0, 2.0).col(0.9);
            k.fire(Always, 1.0, 2.0, 0.5);
            k.model(Always, BONE, 3.0, 3.0).yaw(0.4);
            k.model(Always, SKULL, -2.6, 1.0).yaw(1.4);
            k.model(Always, CRATE_B, 6.0, 1.0).yaw(0.4);
        }
        Mark::DryadGrove => {
            for i in 0..6 {
                let a = i as f32 / 6.0 * std::f32::consts::TAU + 0.4;
                k.tree(Always, TreeKind::Forest, i % 3, a.cos() * 10.0, a.sin() * 10.0).scale(1.3).col(0.8);
            }
            k.tree(Always, TreeKind::Forest, 2, 0.0, -2.0).scale(1.8).col(1.0);
            k.shape(Always, Shape::EmberSeeds, 0.0, -2.0).scale(1.4);
            k.motes(Always, School::Nature, 2.0, 0.0, 2.5, -2.0);
        }
        Mark::GlassCrater => {
            k.shape(Always, Shape::GlassSpikes, 0.0, 0.0);
            k.motes(Always, School::Arcane, 1.5, 0.0, 0.5, 0.0);
        }
    }
}
