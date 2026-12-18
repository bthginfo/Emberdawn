//! Static game content and the core enums shared by all systems.

pub mod ascents;
pub mod crafting;
pub mod dungeons;
pub mod abilities;
pub mod enemies;
pub mod items;
pub mod powers;
pub mod runes;
pub mod bounties;
pub mod mounts;
pub mod npcs;
pub mod quests;
pub mod spawns;
pub mod specs;
pub mod talents;
pub mod skilltree;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Class {
    Warrior,
    Mage,
    Ranger,
    Shaman,
    Druid,
    Necromancer,
}

impl Class {
    pub const ALL: [Class; 6] = [Class::Warrior, Class::Mage, Class::Ranger, Class::Shaman, Class::Druid, Class::Necromancer];
    /// Emberdawn's own classes (3.2): the enum keeps Emberwake's names for the saves.
    pub fn name(self) -> &'static str {
        crate::data::skilltree::class_name(self)
    }
    pub fn tagline(self) -> &'static str {
        match self {
            Class::Warrior => "Nahkampf · Glut · Schwünge und Sprünge",
            Class::Mage => "Fernkampf · Essenz · Glut, Frost und Sterne",
            Class::Ranger => "Fernkampf · Fokus · Salven, Fallen und Aschenwolf",
            Class::Shaman => "Fernkampf · Essenz · Blitz, Lava und Totems",
            Class::Druid => "Gestaltwandel · Essenz · Bär, Wolf und Mondlicht",
            Class::Necromancer => "Beschwörung · Essenz · Knochen, Seuche und Schatten",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Class::Warrior => "Ein Kämpfer aus den Aschenfeldern, der mit jedem Hieb die Glut in sich anfacht und sie in gewaltigen Schwüngen, Sprüngen und Erdstößen entlädt. Hält viel aus und steht mitten im Rudel.",
            Class::Mage => "Ein Wirker der Funken, die aus der Asche steigen. Kleine Funken sammeln Essenz, große Zauber verbrennen, erstarren und zerschmettern ganze Rudel. Zerbrechlich, aber aus der Ferne verheerend.",
            Class::Ranger => "Ein Jäger der Aschensteppe mit Bogen, Fallen und einem Wolf aus Asche. Schnelle Schüsse schärfen seinen Fokus, Salven und Windklingen räumen ihn wieder ab.",
            Class::Shaman => "Ein Rufer des Gewitters über der Asche. Funkenblitze laden ihn auf, Kettenblitze und Lava entladen es; Totems und Ahnen stehen ihm bei.",
            Class::Druid => "Ein Hüter des letzten Grüns, der seine Gestalt wechselt: als Bär hält er alles aus, als Wolf zerreißt er seine Beute, in eigener Gestalt ruft er Dornen, Mondlicht und Sturm.",
            Class::Necromancer => "Ein Binder der Gebeine, die unter der Asche liegen. Schattenfunken nähren seine Essenz, Knochenspeere und Seuchen verzehren sie, und die Toten stehen für ihn auf.",
        }
    }
    pub fn resource(self) -> ResourceKind {
        match self {
            Class::Warrior => ResourceKind::Rage,
            Class::Ranger => ResourceKind::Focus,
            _ => ResourceKind::Mana,
        }
    }
    pub fn model(self) -> CharModel {
        match self {
            Class::Warrior => CharModel::Knight,
            Class::Mage | Class::Necromancer => CharModel::Mage,
            Class::Ranger => CharModel::RogueHooded,
            Class::Shaman => CharModel::Barbarian,
            Class::Druid => CharModel::Rogue,
        }
    }
    pub fn color(self) -> Color {
        // (Emberdawn's own: ember red, spark gold, ash green, storm teal, moss amber, bone lilac)
        match self {
            Class::Warrior => Color::srgb(0.88, 0.42, 0.24),
            Class::Mage => Color::srgb(0.98, 0.8, 0.42),
            Class::Ranger => Color::srgb(0.6, 0.72, 0.5),
            Class::Shaman => Color::srgb(0.36, 0.76, 0.78),
            Class::Druid => Color::srgb(0.76, 0.6, 0.3),
            Class::Necromancer => Color::srgb(0.78, 0.72, 0.92),
        }
    }
    pub fn is_ranged(self) -> bool {
        !matches!(self, Class::Warrior)
    }
    /// Their power is in spells (their spells are reckoned from their spell power, not their weapon).
    pub fn is_caster(self) -> bool {
        matches!(self, Class::Mage | Class::Shaman | Class::Druid | Class::Necromancer)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum ResourceKind {
    Rage,
    Mana,
    Focus,
    None,
}

impl ResourceKind {
    pub fn name(self) -> &'static str {
        match self {
            ResourceKind::Rage => "Glut",
            ResourceKind::Mana => "Essenz",
            ResourceKind::Focus => "Fokus",
            ResourceKind::None => "",
        }
    }
    pub fn color(self) -> Color {
        match self {
            ResourceKind::Rage => Color::srgb(0.85, 0.2, 0.15),
            ResourceKind::Mana => Color::srgb(0.2, 0.45, 0.95),
            ResourceKind::Focus => Color::srgb(0.95, 0.75, 0.2),
            ResourceKind::None => Color::srgb(0.5, 0.5, 0.5),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum School {
    Physical,
    Fire,
    Frost,
    Arcane,
    Nature,
    Shadow,
    Holy,
}

impl School {
    pub fn name(self) -> &'static str {
        match self {
            School::Physical => "Körperlich",
            School::Fire => "Feuer",
            School::Frost => "Frost",
            School::Arcane => "Arkan",
            School::Nature => "Natur",
            School::Shadow => "Schatten",
            School::Holy => "Heilig",
        }
    }
    /// Main element colour (sRGB), used for VFX, text and icons.
    pub fn color(self) -> Color {
        match self {
            School::Physical => Color::srgb(0.95, 0.92, 0.85),
            School::Fire => Color::srgb(1.0, 0.48, 0.11),
            School::Frost => Color::srgb(0.62, 0.9, 1.0),
            School::Arcane => Color::srgb(0.63, 0.42, 1.0),
            School::Nature => Color::srgb(0.49, 1.0, 0.35),
            School::Shadow => Color::srgb(0.55, 0.25, 0.85),
            School::Holy => Color::srgb(1.0, 0.85, 0.54),
        }
    }
    /// HDR glow colour (linear, >1 for bloom).
    pub fn glow(self) -> LinearRgba {
        let c = self.color().to_linear();
        LinearRgba::rgb(c.red * 4.0, c.green * 4.0, c.blue * 4.0)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Rarity {
    Poor,
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    pub fn color(self) -> Color {
        match self {
            Rarity::Poor => Color::srgb_u8(0x9d, 0x9d, 0x9d),
            Rarity::Common => Color::srgb_u8(0xf6, 0xf0, 0xe4),
            Rarity::Uncommon => Color::srgb_u8(0x5c, 0x9a, 0xff),
            Rarity::Rare => Color::srgb_u8(0xff, 0xdd, 0x40),
            Rarity::Epic => Color::srgb_u8(0xb4, 0x5c, 0xff),
            Rarity::Legendary => Color::srgb_u8(0xff, 0x8c, 0x1a),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Rarity::Poor => "Schlecht",
            Rarity::Common => "Gewöhnlich",
            Rarity::Uncommon => "Magisch",
            Rarity::Rare => "Selten",
            Rarity::Epic => "Episch",
            Rarity::Legendary => "Legendär",
        }
    }
}

/// Enemy rank (affects HP/damage, frame decoration, loot).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum Rank {
    Normal,
    Elite,
    Rare,
    Boss,
}

impl Rank {
    pub fn hp_mult(self) -> f32 {
        match self {
            Rank::Normal => 1.0,
            Rank::Elite => 3.2,
            Rank::Rare => 4.0,
            Rank::Boss => 10.0,
        }
    }
    pub fn dmg_mult(self) -> f32 {
        match self {
            Rank::Normal => 1.0,
            Rank::Elite => 1.35,
            Rank::Rare => 1.45,
            Rank::Boss => 1.25,
        }
    }
    pub fn xp_mult(self) -> f32 {
        match self {
            Rank::Normal => 1.0,
            Rank::Elite => 2.5,
            Rank::Rare => 3.0,
            Rank::Boss => 6.0,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Rank::Normal => "",
            Rank::Elite => "Elite",
            Rank::Rare => "Selten",
            Rank::Boss => "Boss",
        }
    }
}

/// Which 3D model represents a unit.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum CharModel {
    // KayKit humanoids (glTF, skinned)
    Knight,
    Mage,
    Rogue,
    RogueHooded,
    Barbarian,
    SkeletonWarrior,
    SkeletonMage,
    SkeletonRogue,
    SkeletonMinion,
    // procedural creatures
    Boar,
    Wolf,
    Bear,
    Spider,
    Slime,
    Mudling,
    Treant,
    Elemental,
    Scorpion,
    Yeti,
    Wisp,
    Worm,
    Sheep,
    Crab,
    Toad,
    /// the ember steed (the hero's mount)
    Horse,
    // animated creature models (Polyfork, CC-BY 4.0)
    Bat,
    Dragon,
    Ghoul,
    Goblin,
    Raptor,
    Centipede,
    Dryad,
    Troll,
    Colossus,
    // the Splitterlande's creatures (Polyfork, CC-BY 4.0)
    Pteranodon,
    Crow,
    Owl,
    Wasp,
    Stingray,
    Jellyfish,
    Eel,
    Octopus,
    Triceratops,
    Stegosaurus,
    Ankylosaurus,
    Trex,
    Parasaur,
    Compy,
    Crocodile,
    Mantis,
    AntQueen,
    Ant,
    Beetle,
    Slug,
    GasDragonling,
    HiveBug,
    CrystalDragon,
    CrystalDragonling,
    Lion,
    VoidDragonling,
    // the Dämmermark's creatures (Polyfork, CC-BY 4.0)
    Shark,
    SeaTurtle,
    Plesiosaur,
    HermitCrab,
    Mammoth,
    Ibex,
    Brachiosaur,
    Firefly,
    OrbWeaver,
    Fox,
    Deer,
}

impl CharModel {
    pub fn gltf_path(self) -> Option<&'static str> {
        Some(match self {
            CharModel::Knight => "models/chars/Knight.glb",
            CharModel::Mage => "models/chars/Mage.glb",
            CharModel::Rogue => "models/chars/Rogue.glb",
            CharModel::RogueHooded => "models/chars/Rogue_Hooded.glb",
            CharModel::Barbarian => "models/chars/Barbarian.glb",
            CharModel::SkeletonWarrior => "models/chars/Skeleton_Warrior.glb",
            CharModel::SkeletonMage => "models/chars/Skeleton_Mage.glb",
            CharModel::SkeletonRogue => "models/chars/Skeleton_Rogue.glb",
            CharModel::SkeletonMinion => "models/chars/Skeleton_Minion.glb",
            // (the creatures: rigged and animated models, no longer shapes put together)
            CharModel::Horse => "models/creatures/horse.glb",
            CharModel::Boar => "models/creatures/boar.glb",
            CharModel::Wolf => "models/creatures/wolf.glb",
            CharModel::Bear => "models/creatures/bear.glb",
            CharModel::Spider => "models/creatures/spider.glb",
            CharModel::Treant => "models/creatures/treant.glb",
            CharModel::Elemental => "models/creatures/fire_golem.glb",
            CharModel::Troll => "models/creatures/troll.glb",
            CharModel::Worm => "models/creatures/worm.glb",
            CharModel::Sheep => "models/creatures/sheep.glb",
            CharModel::Crab => "models/creatures/crab.glb",
            CharModel::Toad => "models/creatures/toad.glb",
            CharModel::Mudling | CharModel::Colossus => "models/creatures/colossus.glb",
            CharModel::Bat => "models/creatures/bat.glb",
            CharModel::Dragon => "models/creatures/dragon.glb",
            CharModel::Ghoul => "models/creatures/ghoul.glb",
            CharModel::Goblin => "models/creatures/goblin.glb",
            CharModel::Raptor => "models/creatures/raptor.glb",
            CharModel::Centipede => "models/creatures/centipede.glb",
            CharModel::Dryad => "models/creatures/dryad.glb",
            CharModel::Pteranodon => "models/creatures/pteranodon.glb",
            CharModel::Crow => "models/creatures/crow.glb",
            CharModel::Owl => "models/creatures/owl.glb",
            CharModel::Wasp => "models/creatures/wasp.glb",
            CharModel::Stingray => "models/creatures/stingray.glb",
            CharModel::Jellyfish => "models/creatures/jellyfish.glb",
            CharModel::Eel => "models/creatures/eel.glb",
            CharModel::Octopus => "models/creatures/octopus.glb",
            CharModel::Triceratops => "models/creatures/triceratops.glb",
            CharModel::Stegosaurus => "models/creatures/stegosaurus.glb",
            CharModel::Ankylosaurus => "models/creatures/ankylosaurus.glb",
            CharModel::Trex => "models/creatures/trex.glb",
            CharModel::Parasaur => "models/creatures/parasaurolophus.glb",
            CharModel::Compy => "models/creatures/compy.glb",
            CharModel::Crocodile => "models/creatures/crocodile.glb",
            CharModel::Mantis => "models/creatures/mantis.glb",
            CharModel::AntQueen => "models/creatures/ant_queen.glb",
            CharModel::Ant => "models/creatures/ant.glb",
            CharModel::Beetle => "models/creatures/beetle.glb",
            CharModel::Slug => "models/creatures/slug.glb",
            CharModel::GasDragonling => "models/creatures/gas_dragonling.glb",
            CharModel::HiveBug => "models/creatures/hive_bug.glb",
            CharModel::CrystalDragon => "models/creatures/crystal_dragon.glb",
            CharModel::CrystalDragonling => "models/creatures/crystal_dragonling.glb",
            CharModel::Lion => "models/creatures/lion.glb",
            CharModel::VoidDragonling => "models/creatures/void_dragonling.glb",
            CharModel::Shark => "models/creatures/shark.glb",
            CharModel::SeaTurtle => "models/creatures/sea_turtle.glb",
            CharModel::Plesiosaur => "models/creatures/plesiosaurus.glb",
            CharModel::HermitCrab => "models/creatures/hermit_crab.glb",
            CharModel::Mammoth => "models/creatures/elephant.glb",
            CharModel::Ibex => "models/creatures/ibex.glb",
            CharModel::Brachiosaur => "models/creatures/brachiosaurus.glb",
            CharModel::Firefly => "models/creatures/firefly.glb",
            CharModel::OrbWeaver => "models/creatures/orb_weaver.glb",
            CharModel::Fox => "models/creatures/fox.glb",
            CharModel::Deer => "models/creatures/deer.glb",
            _ => return None,
        })
    }
    /// A creature model (not one of the KayKit people): its own clips (Idle, Walk, Run), no attack or death clips.
    pub fn is_creature(self) -> bool {
        self.gltf_path().is_some_and(|p| p.starts_with("models/creatures/"))
    }
    /// How a creature model is fitted to the game: its size against the others, and how high it floats (bats).
    pub fn fit(self) -> (f32, f32) {
        match self {
            CharModel::Horse => (0.85, 0.0),
            CharModel::Boar => (0.8, 0.0),
            CharModel::Wolf => (1.0, 0.0),
            CharModel::Bear => (1.15, 0.0),
            CharModel::Spider => (4.2, 0.0),
            CharModel::Treant => (1.0, 0.0),
            CharModel::Elemental => (0.9, 0.0),
            CharModel::Troll => (0.95, 0.0),
            CharModel::Worm => (0.55, 0.0),
            CharModel::Sheep => (0.9, 0.0),
            CharModel::Crab => (6.0, 0.0),
            CharModel::Toad => (4.5, 0.0),
            CharModel::Mudling => (0.5, 0.0),
            CharModel::Colossus => (0.9, 0.0),
            CharModel::Bat => (2.4, 1.3),
            CharModel::Dragon => (1.2, 0.0),
            CharModel::Ghoul => (1.0, 0.0),
            CharModel::Goblin => (1.05, 0.0),
            CharModel::Raptor => (1.25, 0.0),
            CharModel::Centipede => (1.3, 0.0),
            CharModel::Dryad => (0.95, 0.0),
            CharModel::Pteranodon => (1.0, 1.6),
            CharModel::Crow => (2.4, 1.7),
            CharModel::Owl => (2.8, 1.6),
            CharModel::Wasp => (0.62, 1.3),
            CharModel::Stingray => (1.9, 1.5),
            CharModel::Jellyfish => (0.85, 1.1),
            CharModel::Eel => (1.5, 1.0),
            CharModel::Octopus => (0.7, 0.0),
            CharModel::Triceratops => (0.6, 0.0),
            CharModel::Stegosaurus => (0.58, 0.0),
            CharModel::Ankylosaurus => (0.62, 0.0),
            CharModel::Trex => (0.72, 0.0),
            CharModel::Parasaur => (0.52, 0.0),
            CharModel::Compy => (1.0, 0.0),
            CharModel::Crocodile => (0.75, 0.0),
            CharModel::Mantis => (0.32, 0.0),
            CharModel::AntQueen => (1.3, 0.0),
            CharModel::Ant => (1.4, 0.0),
            CharModel::Beetle => (0.42, 0.0),
            CharModel::Slug => (0.36, 0.0),
            CharModel::GasDragonling => (1.6, 1.2),
            CharModel::HiveBug => (0.45, 0.0),
            CharModel::CrystalDragon => (1.1, 0.0),
            CharModel::CrystalDragonling => (1.7, 1.2),
            CharModel::Lion => (0.78, 0.0),
            CharModel::VoidDragonling => (1.5, 1.2),
            CharModel::Shark => (2.0, 1.3),
            CharModel::SeaTurtle => (1.25, 0.9),
            CharModel::Plesiosaur => (1.0, 1.1),
            CharModel::HermitCrab => (1.5, 0.0),
            CharModel::Mammoth => (0.78, 0.0),
            CharModel::Ibex => (1.1, 0.0),
            CharModel::Brachiosaur => (0.36, 0.0),
            CharModel::Firefly => (0.75, 1.4),
            CharModel::OrbWeaver => (0.34, 0.0),
            CharModel::Fox => (1.25, 0.0),
            CharModel::Deer => (0.85, 0.0),
            _ => (0.78, 0.0),
        }
    }
    pub fn is_skeleton(self) -> bool {
        matches!(
            self,
            CharModel::SkeletonWarrior | CharModel::SkeletonMage | CharModel::SkeletonRogue | CharModel::SkeletonMinion
        )
    }
}
