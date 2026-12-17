//! Where enemies and interactable quest objects live.

use super::enemies::En;
use crate::world::layout::CRYPT_ORIGIN;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum NodeKind {
    EmberShrine,
    SunBloom,
    WebSac,
    GlowShroom,
    SupplyCrate,
    StarOat,
    EmberForge,
    CargoCrate,
    FrozenSoul,
    /// Sturmküste: flotsam washed up on the beaches
    Flotsam,
    /// Sturmküste: the beacons on the cliffs, to be lit again
    SignalFire,
    /// Schattenmoor: a pale lily that grows only in the black pools
    BogLily,
    /// Schattenmoor: the spirit lanterns on the gallows hill, to be lit to lay the dead
    SpiritLantern,
    // what is gathered for crafting: herbs, ore, wood, in three tiers
    Silverleaf,
    Firethorn,
    Frostlotus,
    CopperVein,
    IronVein,
    MoonsilverVein,
    OakLog,
    PineLog,
    ShadowLog,
    // ---- the Splitterlande: a fourth tier of crafting stuff, and what their quests ask for
    Starbloom,
    AstralVein,
    IronfernLog,
    /// Himmelsbruch: storm feathers caught in the grass of the terraces
    StormFeather,
    /// Urzeitkessel: the eggs of the beasts, warm in the nests
    DinoEgg,
    /// Sporenschlund: swollen spore sacs on the ant hills
    SporeSac,
    /// Kristallhain: splinters of the singing crystal
    ResonantShard,
    /// Astralweite: fallen pieces of stars
    StarFragment,
    // ---- the Dämmermark: what its quests ask for
    /// Gezeitengrund: giant clams in the shallows, a pearl in each
    GiantClam,
    /// Titanengrab: bones of the titan carved with runes
    RuneBone,
    /// Dämmerreich: moon blossoms that open only at dusk
    MoonPetal,
}

impl NodeKind {
    pub fn verb(self) -> &'static str {
        match self {
            NodeKind::EmberShrine => "Berühren",
            NodeKind::SunBloom | NodeKind::GlowShroom | NodeKind::StarOat => "Pflücken",
            NodeKind::WebSac => "Verbrennen",
            NodeKind::SupplyCrate | NodeKind::CargoCrate => "Bergen",
            NodeKind::EmberForge => "Kühlen",
            NodeKind::FrozenSoul => "Befreien",
            NodeKind::Flotsam => "Bergen",
            NodeKind::SignalFire | NodeKind::SpiritLantern => "Entzünden",
            NodeKind::BogLily => "Pflücken",
            NodeKind::Silverleaf | NodeKind::Firethorn | NodeKind::Frostlotus => "Sammeln",
            NodeKind::CopperVein | NodeKind::IronVein | NodeKind::MoonsilverVein => "Abbauen",
            NodeKind::OakLog | NodeKind::PineLog | NodeKind::ShadowLog | NodeKind::IronfernLog => "Holz schlagen",
            NodeKind::Starbloom => "Sammeln",
            NodeKind::AstralVein => "Abbauen",
            NodeKind::StormFeather | NodeKind::DinoEgg | NodeKind::StarFragment => "Aufheben",
            NodeKind::SporeSac => "Abschneiden",
            NodeKind::ResonantShard => "Abschlagen",
            NodeKind::GiantClam => "Öffnen",
            NodeKind::RuneBone => "Aufheben",
            NodeKind::MoonPetal => "Pflücken",
        }
    }
    /// What it gives for crafting, if it is one of the crafting spots.
    pub fn material(self) -> Option<crate::data::crafting::Mat> {
        use crate::data::crafting::Mat;
        Some(match self {
            NodeKind::Silverleaf => Mat::Silverleaf,
            NodeKind::Firethorn => Mat::Firethorn,
            NodeKind::Frostlotus => Mat::Frostlotus,
            NodeKind::CopperVein => Mat::Copper,
            NodeKind::IronVein => Mat::Iron,
            NodeKind::MoonsilverVein => Mat::Moonsilver,
            NodeKind::OakLog => Mat::Oak,
            NodeKind::PineLog => Mat::Pine,
            NodeKind::ShadowLog => Mat::Shadowwood,
            NodeKind::Starbloom => Mat::Starbloom,
            NodeKind::AstralVein => Mat::Astralite,
            NodeKind::IronfernLog => Mat::Ironfern,
            _ => return None,
        })
    }
    pub fn name(self) -> &'static str {
        match self {
            NodeKind::EmberShrine => "Glutschrein",
            NodeKind::SunBloom => "Sonnenblüte",
            NodeKind::WebSac => "Eiernetz",
            NodeKind::GlowShroom => "Leuchtpilz",
            NodeKind::SupplyCrate => "Vorratskiste",
            NodeKind::StarOat => "Sternenhafer",
            NodeKind::EmberForge => "Überhitzte Esse",
            NodeKind::CargoCrate => "Frachtkiste",
            NodeKind::FrozenSoul => "Gefrorene Seele",
            NodeKind::Flotsam => "Treibgut",
            NodeKind::SignalFire => "Signalfeuer",
            NodeKind::BogLily => "Moorlilie",
            NodeKind::SpiritLantern => "Geisterlaterne",
            NodeKind::Silverleaf => "Silberblatt",
            NodeKind::Firethorn => "Feuerdorn",
            NodeKind::Frostlotus => "Frostlotus",
            NodeKind::CopperVein => "Kupferader",
            NodeKind::IronVein => "Eisenader",
            NodeKind::MoonsilverVein => "Mondsilberader",
            NodeKind::OakLog => "Eichenstamm",
            NodeKind::PineLog => "Kiefernstamm",
            NodeKind::ShadowLog => "Schattenholzstamm",
            NodeKind::Starbloom => "Sternenblüte",
            NodeKind::AstralVein => "Astralitader",
            NodeKind::IronfernLog => "Eisenfarnstamm",
            NodeKind::StormFeather => "Sturmfeder",
            NodeKind::DinoEgg => "Urzeitei",
            NodeKind::SporeSac => "Sporensack",
            NodeKind::ResonantShard => "Klingender Splitter",
            NodeKind::StarFragment => "Sternensplitter",
            NodeKind::GiantClam => "Riesenmuschel",
            NodeKind::RuneBone => "Runenknochen",
            NodeKind::MoonPetal => "Mondblüte",
        }
    }
    /// gather duration in seconds
    pub fn time(self) -> f32 {
        match self {
            NodeKind::EmberShrine => 2.0,
            NodeKind::EmberForge | NodeKind::FrozenSoul | NodeKind::SignalFire | NodeKind::SpiritLantern => 2.0,
            NodeKind::CopperVein | NodeKind::IronVein | NodeKind::MoonsilverVein | NodeKind::OakLog | NodeKind::PineLog | NodeKind::ShadowLog => 1.8,
            NodeKind::AstralVein | NodeKind::IronfernLog | NodeKind::ResonantShard => 2.0,
            _ => 1.2,
        }
    }
    /// does the node disappear and respawn
    pub fn respawns(self) -> bool {
        !matches!(self, NodeKind::EmberShrine)
    }
}

pub struct Camp {
    pub enemy: En,
    pub center: Vec2,
    pub radius: f32,
    pub count: u32,
    pub level: (u32, u32),
    pub respawn: f32,
}

const fn c(enemy: En, x: f32, z: f32, radius: f32, count: u32, lmin: u32, lmax: u32) -> Camp {
    Camp { enemy, center: Vec2::new(x, z), radius, count, level: (lmin, lmax), respawn: 75.0 }
}

const fn single(enemy: En, x: f32, z: f32, level: u32, respawn: f32) -> Camp {
    Camp { enemy, center: Vec2::new(x, z), radius: 0.0, count: 1, level: (level, level), respawn }
}

const CX: f32 = CRYPT_ORIGIN.x;

pub static CAMPS: &[Camp] = &[
    // ------------------------------------------------ Morgentau-Tal
    c(En::Boar, -165.0, 300.0, 38.0, 10, 1, 2),
    c(En::Boar, -305.0, 318.0, 24.0, 5, 1, 2),
    c(En::Boar, -195.0, 215.0, 26.0, 5, 2, 3),
    c(En::Wolf, -330.0, 170.0, 40.0, 12, 2, 4),
    c(En::Wolf, -282.0, 112.0, 26.0, 5, 4, 5),
    c(En::Slime, -162.0, 182.0, 34.0, 10, 2, 4),
    c(En::Mudling, -128.0, 148.0, 30.0, 10, 3, 5),
    c(En::MudShaman, -122.0, 142.0, 24.0, 5, 4, 5),
    c(En::Mudling, -112.0, 124.0, 8.0, 3, 5, 5),
    single(En::Grubbel, -108.0, 116.0, 5, 240.0),
    single(En::Altgrimm, -340.0, 298.0, 6, 300.0),
    c(En::Boar, -90.0, 260.0, 30.0, 6, 3, 4),
    c(En::Wolf, -60.0, 300.0, 26.0, 5, 4, 5),
    // ------------------------------------------------ Flüsterwald
    c(En::Spider, -140.0, -100.0, 40.0, 12, 6, 8),
    c(En::Spider, -190.0, -40.0, 24.0, 5, 6, 7),
    single(En::WebQueen, -108.0, -52.0, 10, 300.0),
    c(En::Spider, -112.0, -62.0, 14.0, 3, 8, 9),
    c(En::Treant, -320.0, -110.0, 40.0, 10, 7, 8),
    c(En::Bandit, -92.0, -250.0, 30.0, 8, 7, 9),
    c(En::BanditArcher, -96.0, -256.0, 26.0, 5, 7, 9),
    c(En::Acolyte, -130.0, -326.0, 28.0, 10, 8, 10),
    single(En::Morthos, -130.0, -338.0, 10, 240.0),
    c(En::Wolf, -300.0, -235.0, 28.0, 6, 7, 8),
    c(En::Treant, -255.0, -300.0, 24.0, 5, 8, 9),
    c(En::Bandit, -40.0, -150.0, 22.0, 4, 8, 9),
    // ------------------------------------------------ Die Hohle Gruft (instanced area)
    c(En::SkelMinion, CX, 78.0, 8.0, 4, 9, 9),
    c(En::SkelWarrior, CX - 4.0, 52.0, 6.0, 2, 9, 10),
    c(En::SkelArcher, CX + 6.0, 46.0, 5.0, 2, 9, 10),
    single(En::Vardok, CX, 20.0, 10, 600.0),
    c(En::SkelMage, CX + 5.0, -8.0, 5.0, 2, 10, 10),
    c(En::SkelWarrior, CX - 5.0, -12.0, 5.0, 2, 10, 10),
    single(En::Widow, CX, -40.0, 10, 600.0),
    c(En::SkelWarrior, CX, -66.0, 8.0, 2, 10, 11),
    c(En::SkelArcher, CX - 6.0, -70.0, 6.0, 2, 10, 11),
    c(En::SkelMage, CX + 6.0, -70.0, 6.0, 1, 11, 11),
    single(En::Azrhan, CX, -98.0, 11, 600.0),
    // ------------------------------------------------ Aschenöde
    c(En::Glutling, 150.0, 120.0, 42.0, 12, 15, 17),
    c(En::Scorpion, 330.0, 300.0, 42.0, 12, 15, 17),
    c(En::Scorpion, 100.0, 255.0, 24.0, 6, 16, 17),
    c(En::AshCultist, 340.0, 150.0, 32.0, 8, 17, 19),
    c(En::AshBrute, 344.0, 146.0, 28.0, 5, 17, 19),
    single(En::Magmar, 70.0, 340.0, 19, 300.0),
    single(En::Ignarok, 150.0, 348.0, 20, 600.0),
    c(En::AshCultist, 150.0, 325.0, 10.0, 3, 19, 20),
    c(En::Glutling, 270.0, 330.0, 26.0, 6, 17, 18),
    c(En::Glutling, 320.0, 40.0, 26.0, 5, 18, 19),
    // ------------------------------------------------ Frostgipfel
    c(En::FrostWolf, 130.0, -130.0, 42.0, 12, 20, 22),
    c(En::Yeti, 330.0, -150.0, 36.0, 8, 21, 22),
    c(En::IceWraith, 300.0, -320.0, 40.0, 10, 21, 24),
    c(En::FrostTroll, 95.0, -290.0, 36.0, 7, 22, 24),
    single(En::Ysolde, 150.0, -358.0, 24, 600.0),
    c(En::IceWraith, 150.0, -335.0, 10.0, 3, 24, 24),
    c(En::FrostWolf, 300.0, -60.0, 26.0, 5, 21, 22),
    // ------------------------------------------------ Schleierturm
    c(En::VeilKnight, 0.0, 30.0, 8.0, 2, 30, 30),
    c(En::VeilCaster, 0.0, 24.0, 10.0, 2, 30, 30),
    single(En::Malvoren, 0.0, -4.0, 30, 600.0),
    // ------------------------------------------------ Sturmküste (11–15)
    c(En::Crab, -560.0, -210.0, 46.0, 12, 11, 12),
    c(En::Crab, -700.0, -60.0, 22.0, 5, 11, 12),
    c(En::Crab, -690.0, 140.0, 20.0, 4, 12, 13),
    c(En::Smuggler, -615.0, -250.0, 24.0, 8, 12, 14),
    c(En::SmugglerArcher, -607.0, -242.0, 20.0, 5, 12, 14),
    c(En::Smuggler, -520.0, -60.0, 22.0, 4, 12, 13),
    single(En::Ravenheart, -627.0, -266.0, 14, 300.0),
    c(En::SeaWitch, -520.0, 250.0, 34.0, 8, 13, 14),
    c(En::Drowned, -680.0, -105.0, 28.0, 10, 13, 15),
    c(En::Drowned, -470.0, -150.0, 20.0, 4, 14, 15),
    single(En::SurfMother, -712.0, -162.0, 15, 600.0),
    c(En::Wolf, -480.0, 120.0, 30.0, 5, 11, 12),
    // ------------------------------------------------ Schattenmoor (25–29)
    c(En::BogToad, 650.0, 110.0, 46.0, 12, 25, 26),
    c(En::BogToad, 500.0, -100.0, 26.0, 5, 25, 26),
    c(En::BogLurker, 470.0, 80.0, 30.0, 8, 25, 27),
    c(En::MoorWisp, 520.0, 170.0, 40.0, 10, 26, 27),
    c(En::Ghoul, 680.0, -206.0, 28.0, 10, 27, 28),
    c(En::Ghoul, 520.0, -220.0, 24.0, 5, 27, 28),
    c(En::BogWitch, 700.0, -60.0, 26.0, 6, 27, 28),
    single(En::BogMother, 452.0, 92.0, 28, 600.0),
    c(En::VeilKnight, 605.0, 238.0, 24.0, 4, 28, 29),
    c(En::VeilCaster, 597.0, 230.0, 22.0, 4, 28, 29),
    single(En::Vael, 611.0, 258.0, 29, 600.0),
    // ------------------------------------------------ Bernsteinsteppe (30–33)
    c(En::SteppeBoar, -300.0, -720.0, 32.0, 6, 30, 31),
    c(En::Goblin, -420.0, -790.0, 28.0, 6, 30, 31),
    c(En::GoblinShaman, -430.0, -780.0, 24.0, 3, 31, 32),
    c(En::Raptor, -380.0, -870.0, 34.0, 7, 31, 32),
    c(En::SteppeBoar, -400.0, -930.0, 32.0, 6, 31, 32),
    c(En::Raptor, -160.0, -900.0, 32.0, 7, 32, 33),
    c(En::RaptorAlpha, -120.0, -930.0, 18.0, 2, 32, 33),
    c(En::HillTroll, -280.0, -980.0, 30.0, 4, 32, 33),
    single(En::Scharfzahn, -90.0, -960.0, 33, 420.0),
    // ------------------------------------------------ Smaragdwildnis (32–35)
    c(En::JungleSpider, -400.0, 780.0, 30.0, 6, 32, 33),
    c(En::JungleToad, -420.0, 880.0, 34.0, 7, 32, 33),
    c(En::JungleToad, -200.0, 940.0, 28.0, 5, 33, 34),
    c(En::GrottoBat, -110.0, 920.0, 28.0, 6, 33, 34),
    c(En::Strangler, -300.0, 930.0, 28.0, 4, 34, 35),
    c(En::Dryad, -320.0, 950.0, 28.0, 5, 34, 35),
    single(En::DryadMother, -345.0, 962.0, 35, 420.0),
    // ------------------------------------------------ Glaswüste (34–37)
    c(En::Centipede, 420.0, 790.0, 30.0, 6, 34, 35),
    c(En::GlassScorpion, 420.0, 900.0, 36.0, 7, 34, 35),
    c(En::GlassScorpion, 150.0, 930.0, 32.0, 6, 35, 36),
    c(En::DesertGhoul, 220.0, 980.0, 30.0, 6, 36, 37),
    c(En::SandWorm, 340.0, 965.0, 28.0, 4, 36, 37),
    single(En::GlassQueen, 140.0, 1000.0, 37, 420.0),
    // ------------------------------------------------ Drachenkamm (37–40)
    c(En::DragonCultist, 430.0, -790.0, 30.0, 6, 37, 38),
    c(En::AshTroll, 120.0, -900.0, 32.0, 5, 37, 38),
    c(En::FireGolem, 420.0, -900.0, 34.0, 6, 37, 38),
    c(En::DragonCultist, 180.0, -960.0, 28.0, 5, 38, 39),
    c(En::DragonWhelp, 330.0, -980.0, 32.0, 6, 38, 39),
    single(En::Glutschwinge, 320.0, -980.0, 40, 900.0),
    // (the brood rock in the north-west of the ridge, above the troll bridge, where she lays her clutches)
    c(En::DragonWhelp, 70.0, -990.0, 18.0, 5, 38, 39),
    // ================================================================ the Splitterlande
    // ------------------------------------------------ Himmelsbruch (40–42)
    c(En::StormCrow, 640.0, -760.0, 24.0, 6, 40, 41),
    c(En::CloudLion, 680.0, -860.0, 30.0, 6, 40, 41),
    c(En::CloudLion, 700.0, -912.0, 22.0, 4, 41, 42),
    c(En::SkyRay, 900.0, -700.0, 32.0, 7, 40, 41),
    c(En::CloudLion, 880.0, -790.0, 24.0, 5, 40, 41),
    c(En::CliffFlyer, 920.0, -600.0, 28.0, 6, 41, 42),
    c(En::CliffFlyer, 985.0, -640.0, 20.0, 4, 41, 42),
    c(En::WindCaller, 800.0, -560.0, 22.0, 5, 41, 42),
    c(En::StormSpirit, 812.0, -548.0, 18.0, 4, 41, 42),
    c(En::StormSpirit, 1000.0, -760.0, 24.0, 5, 41, 42),
    c(En::NightWing, 960.0, -715.0, 14.0, 2, 42, 42),
    single(En::Aeris, 1012.0, -692.0, 42, 420.0),
    // (beyond the rift, below the cloud temple)
    c(En::StormSpirit, 820.0, -960.0, 24.0, 6, 42, 43),
    c(En::WindCaller, 880.0, -1000.0, 20.0, 5, 42, 43),
    c(En::SkyRay, 760.0, -985.0, 20.0, 4, 42, 43),
    single(En::Tempestor, 842.0, -1012.0, 43, 900.0),
    // ------------------------------------------------ Urzeitkessel (42–44)
    c(En::Snapper, 700.0, 600.0, 30.0, 8, 42, 43),
    c(En::Hornbull, 800.0, 580.0, 30.0, 5, 42, 43),
    c(En::Trumpeter, 900.0, 620.0, 28.0, 6, 42, 43),
    c(En::LizardHunter, 660.0, 820.0, 22.0, 5, 42, 43),
    c(En::Plateback, 700.0, 885.0, 30.0, 5, 42, 43),
    c(En::Clubtail, 760.0, 950.0, 26.0, 5, 43, 44),
    c(En::TarCroc, 895.0, 935.0, 22.0, 5, 43, 44),
    c(En::EmberShaman, 860.0, 880.0, 18.0, 4, 43, 44),
    c(En::LizardHunter, 955.0, 600.0, 20.0, 5, 43, 44),
    c(En::Snapper, 990.0, 700.0, 20.0, 5, 43, 44),
    single(En::OldHorn, 820.0, 1000.0, 44, 420.0),
    single(En::RexMagmaris, 960.0, 860.0, 45, 900.0),
    // ------------------------------------------------ Sporenschlund (44–46)
    c(En::MyceliumAnt, -700.0, 600.0, 30.0, 8, 44, 45),
    c(En::ShellBeetle, -880.0, 620.0, 28.0, 6, 44, 45),
    c(En::GlowSlug, -700.0, 880.0, 30.0, 7, 44, 45),
    c(En::GlowSlug, -640.0, 780.0, 20.0, 5, 44, 45),
    c(En::Mantis, -800.0, 940.0, 26.0, 5, 45, 46),
    c(En::ChasmKraken, -900.0, 805.0, 18.0, 3, 45, 46),
    c(En::SporeDrake, -960.0, 700.0, 24.0, 5, 45, 46),
    c(En::SporeCultist, -950.0, 940.0, 22.0, 6, 45, 46),
    c(En::MyceliumAnt, -1000.0, 650.0, 18.0, 5, 45, 46),
    c(En::BroodGuard, -920.0, 610.0, 14.0, 2, 46, 46),
    single(En::Xith, -1010.0, 760.0, 46, 420.0),
    single(En::Ssylla, -820.0, 1000.0, 47, 900.0),
    // ------------------------------------------------ Kristallhain (46–48)
    c(En::PrismWolf, -700.0, -600.0, 30.0, 7, 46, 47),
    c(En::CrystalGolem, -880.0, -640.0, 24.0, 5, 46, 47),
    c(En::GlassWasp, -680.0, -820.0, 26.0, 6, 46, 47),
    c(En::GlassWeaver, -700.0, -905.0, 24.0, 6, 47, 48),
    c(En::PrismWeaver, -920.0, -800.0, 24.0, 5, 47, 48),
    c(En::CrystalWyrmling, -1000.0, -680.0, 20.0, 4, 47, 48),
    c(En::PrismWolf, -1000.0, -900.0, 16.0, 4, 47, 48),
    c(En::PrismKnight, -850.0, -960.0, 16.0, 3, 48, 48),
    single(En::Diamondmane, -1010.0, -820.0, 48, 420.0),
    single(En::Aurelith, -800.0, -1000.0, 49, 900.0),
    // ------------------------------------------------ Astralweite (48–50)
    c(En::VoidShade, 708.0, -150.0, 18.0, 5, 48, 49),
    c(En::AstralJelly, 705.0, 120.0, 16.0, 5, 48, 49),
    c(En::AstralJelly, 870.0, -170.0, 14.0, 5, 48, 49),
    c(En::VoidShade, 1008.0, -122.0, 12.0, 4, 48, 49),
    c(En::VoidEel, 885.0, -338.0, 14.0, 4, 49, 50),
    c(En::VoidCaller, 880.0, -326.0, 8.0, 2, 49, 50),
    c(En::StarLion, 995.0, 165.0, 14.0, 4, 49, 50),
    c(En::VoidWyrmling, 1020.0, 30.0, 10.0, 3, 49, 50),
    c(En::CometColossus, 1024.0, 26.0, 4.0, 1, 50, 50),
    c(En::StarGuard, 1008.0, -300.0, 12.0, 3, 49, 50),
    single(En::Ylith, 1000.0, 172.0, 50, 420.0),
    single(En::Vorathul, 1012.0, -112.0, 50, 900.0),
    // ================================================================ the Dämmermark
    // ------------------------------------------------ Gezeitengrund (50–53)
    c(En::HermitCrab, -820.0, -128.0, 18.0, 5, 50, 51),
    c(En::ReefShark, -960.0, -10.0, 22.0, 5, 50, 51),
    c(En::SeaTurtle, -930.0, 100.0, 24.0, 5, 50, 51),
    c(En::TideWraith, -975.0, -118.0, 20.0, 5, 51, 52),
    c(En::CoralWitch, -985.0, -95.0, 14.0, 3, 51, 52),
    c(En::DrownedKnight, -848.0, 50.0, 20.0, 6, 51, 52),
    c(En::DeepEel, -1040.0, -20.0, 14.0, 5, 52, 53),
    c(En::DrownedKnight, -1020.0, -30.0, 16.0, 4, 52, 53),
    c(En::TideWraith, -1030.0, -70.0, 14.0, 4, 52, 53),
    c(En::HermitCrab, -900.0, 120.0, 16.0, 4, 52, 53),
    single(En::Altpanzer, -948.0, 118.0, 52, 420.0),
    single(En::Tiefenkiefer, -936.0, 60.0, 53, 420.0),
    single(En::Nerathis, -1030.0, -72.0, 53, 900.0),
    // ------------------------------------------------ Titanengrab (53–56)
    c(En::CliffIbex, -905.0, -190.0, 20.0, 5, 53, 54),
    c(En::GraveWolf, -960.0, -230.0, 22.0, 6, 53, 54),
    c(En::BoneWarrior, -975.0, -245.0, 18.0, 5, 53, 54),
    c(En::CarrionCrow, -850.0, -200.0, 18.0, 5, 53, 54),
    c(En::BoneMammoth, -850.0, -360.0, 26.0, 5, 54, 55),
    c(En::BoneShaman, -1000.0, -330.0, 14.0, 4, 54, 55),
    c(En::BoneWarrior, -1015.0, -350.0, 16.0, 5, 54, 55),
    c(En::StoneGiant, -958.0, -386.0, 12.0, 2, 55, 56),
    c(En::TitanSentinel, -945.0, -372.0, 10.0, 2, 55, 56),
    c(En::GraveWolf, -880.0, -400.0, 18.0, 5, 55, 56),
    single(En::AlterWanderer, -850.0, -330.0, 55, 420.0),
    single(En::Ymrok, -1005.0, -268.0, 56, 900.0),
    // ------------------------------------------------ Dämmerreich (56–60)
    c(En::GloomMoth, -845.0, 350.0, 22.0, 6, 56, 57),
    c(En::DuskStag, -955.0, 200.0, 24.0, 5, 56, 57),
    c(En::ShadowFox, -860.0, 200.0, 20.0, 5, 56, 57),
    c(En::TwilightDryad, -950.0, 215.0, 14.0, 3, 57, 58),
    c(En::WebWeaver, -1000.0, 290.0, 18.0, 6, 57, 58),
    c(En::DuskKnight, -1005.0, 172.0, 14.0, 4, 57, 58),
    c(En::DuskStalker, -1018.0, 200.0, 14.0, 4, 57, 58),
    c(En::DuskWisp, -965.0, 340.0, 20.0, 5, 58, 59),
    c(En::GloomMoth, -900.0, 330.0, 16.0, 4, 58, 59),
    c(En::DuskKnight, -1000.0, 365.0, 12.0, 4, 59, 60),
    c(En::DuskStalker, -915.0, 385.0, 12.0, 4, 59, 60),
    c(En::TwilightDryad, -985.0, 322.0, 12.0, 3, 59, 60),
    single(En::Silbergeweih, -960.0, 190.0, 58, 420.0),
    single(En::NetzMutter, -1010.0, 298.0, 59, 420.0),
    single(En::Umbrael, -965.0, 340.0, 60, 900.0),
];

pub struct NodeSpawn {
    pub kind: NodeKind,
    pub center: Vec2,
    pub radius: f32,
    pub count: u32,
}

const fn ns(kind: NodeKind, x: f32, z: f32, radius: f32, count: u32) -> NodeSpawn {
    NodeSpawn { kind, center: Vec2::new(x, z), radius, count }
}

pub static NODES: &[NodeSpawn] = &[
    ns(NodeKind::EmberShrine, -248.0, 300.0, 0.0, 1),
    ns(NodeKind::SunBloom, -205.0, 205.0, 55.0, 18),
    ns(NodeKind::WebSac, -140.0, -100.0, 36.0, 10),
    ns(NodeKind::GlowShroom, -280.0, -60.0, 60.0, 16),
    ns(NodeKind::SupplyCrate, -92.0, -252.0, 24.0, 9),
    ns(NodeKind::StarOat, -235.0, 20.0, 50.0, 10),
    ns(NodeKind::EmberForge, 150.0, 120.0, 38.0, 7),
    ns(NodeKind::CargoCrate, 300.0, 50.0, 40.0, 9),
    ns(NodeKind::FrozenSoul, 300.0, -320.0, 36.0, 9),
    ns(NodeKind::Flotsam, -688.0, -100.0, 30.0, 10),
    ns(NodeKind::Flotsam, -700.0, 118.0, 22.0, 5),
    ns(NodeKind::SignalFire, -660.0, 210.0, 34.0, 4),
    ns(NodeKind::BogLily, 640.0, 100.0, 50.0, 12),
    ns(NodeKind::SpiritLantern, 520.0, -220.0, 28.0, 6),
    // ---------------------------------------------------------------- crafting: tier 1 (Morgentau-Tal, Flüsterwald)
    ns(NodeKind::Silverleaf, -150.0, 240.0, 30.0, 6),
    ns(NodeKind::Silverleaf, -300.0, 120.0, 30.0, 6),
    ns(NodeKind::Silverleaf, -260.0, -60.0, 30.0, 5),
    ns(NodeKind::Silverleaf, -170.0, -200.0, 30.0, 6),
    ns(NodeKind::CopperVein, -320.0, 230.0, 25.0, 5),
    ns(NodeKind::CopperVein, -60.0, 210.0, 25.0, 5),
    ns(NodeKind::CopperVein, -300.0, -170.0, 25.0, 5),
    ns(NodeKind::OakLog, -200.0, 160.0, 30.0, 6),
    ns(NodeKind::OakLog, -280.0, -100.0, 30.0, 6),
    ns(NodeKind::OakLog, -150.0, -260.0, 25.0, 5),
    // ---------------------------------------------------------------- tier 2 (Sturmküste, Aschenöde)
    ns(NodeKind::Firethorn, 180.0, 260.0, 30.0, 6),
    ns(NodeKind::Firethorn, 280.0, 140.0, 30.0, 6),
    ns(NodeKind::Firethorn, -560.0, 60.0, 30.0, 5),
    ns(NodeKind::Firethorn, -640.0, -120.0, 25.0, 5),
    ns(NodeKind::IronVein, 120.0, 200.0, 25.0, 5),
    ns(NodeKind::IronVein, 300.0, 300.0, 25.0, 5),
    ns(NodeKind::IronVein, -520.0, 180.0, 25.0, 5),
    ns(NodeKind::PineLog, -600.0, 200.0, 30.0, 5),
    ns(NodeKind::PineLog, -500.0, -20.0, 30.0, 6),
    ns(NodeKind::PineLog, 220.0, 90.0, 25.0, 5),
    // ---------------------------------------------------------------- tier 3 (Frostgipfel, Schattenmoor)
    ns(NodeKind::Frostlotus, 180.0, -180.0, 30.0, 5),
    ns(NodeKind::Frostlotus, 300.0, -260.0, 30.0, 6),
    ns(NodeKind::Frostlotus, 560.0, -60.0, 30.0, 5),
    ns(NodeKind::MoonsilverVein, 100.0, -220.0, 25.0, 5),
    ns(NodeKind::MoonsilverVein, 350.0, -200.0, 25.0, 5),
    ns(NodeKind::MoonsilverVein, 640.0, 60.0, 25.0, 5),
    ns(NodeKind::ShadowLog, 520.0, 120.0, 30.0, 6),
    ns(NodeKind::ShadowLog, 650.0, -150.0, 30.0, 5),
    ns(NodeKind::ShadowLog, 260.0, -120.0, 25.0, 5),
    // ---------------------------------------------------------------- the new lands (tier 3, richer)
    ns(NodeKind::Frostlotus, -340.0, -800.0, 30.0, 5),
    ns(NodeKind::MoonsilverVein, -220.0, -940.0, 28.0, 5),
    ns(NodeKind::ShadowLog, -460.0, -840.0, 28.0, 5),
    ns(NodeKind::Frostlotus, -300.0, 860.0, 30.0, 6),
    ns(NodeKind::ShadowLog, -180.0, 880.0, 30.0, 6),
    ns(NodeKind::MoonsilverVein, 320.0, 880.0, 28.0, 6),
    ns(NodeKind::MoonsilverVein, 200.0, 900.0, 26.0, 5),
    ns(NodeKind::MoonsilverVein, 260.0, -920.0, 28.0, 6),
    ns(NodeKind::Frostlotus, 380.0, -840.0, 26.0, 5),
    // ---------------------------------------------------------------- the new lands: what their quests ask for
    // Bernsteinsteppe: star oats on the pastures, the plundered caravan, the grave lights of the barrows
    ns(NodeKind::StarOat, -240.0, -730.0, 24.0, 8),
    ns(NodeKind::CargoCrate, -360.0, -760.0, 18.0, 6),
    ns(NodeKind::SpiritLantern, -260.0, -1000.0, 18.0, 5),
    // Smaragdwildnis: the spiders' egg nets on the west path, the glow shrooms of the bat grottos
    ns(NodeKind::WebSac, -400.0, 780.0, 24.0, 7),
    ns(NodeKind::GlowShroom, -110.0, 945.0, 22.0, 7),
    // Glaswüste: the stranded caravan's crates, fire thorn on the rocks
    ns(NodeKind::CargoCrate, 455.0, 875.0, 20.0, 6),
    ns(NodeKind::Firethorn, 350.0, 745.0, 24.0, 6),
    // Drachenkamm: the watch fires on the ridge
    ns(NodeKind::SignalFire, 170.0, -740.0, 30.0, 4),
    // ---------------------------------------------------------------- the Splitterlande: herbs, ore and wood of the far lands
    ns(NodeKind::Starbloom, 700.0, -880.0, 30.0, 6),
    ns(NodeKind::Starbloom, 940.0, -760.0, 26.0, 5),
    ns(NodeKind::Starbloom, -720.0, -640.0, 28.0, 6),
    ns(NodeKind::Starbloom, -700.0, 650.0, 28.0, 6),
    ns(NodeKind::AstralVein, 980.0, -560.0, 24.0, 5),
    ns(NodeKind::AstralVein, 820.0, -1000.0, 20.0, 4),
    ns(NodeKind::AstralVein, -900.0, -700.0, 24.0, 6),
    ns(NodeKind::AstralVein, -960.0, -880.0, 18.0, 4),
    ns(NodeKind::AstralVein, 1000.0, 160.0, 12.0, 3),
    ns(NodeKind::AstralVein, 875.0, -165.0, 12.0, 3),
    ns(NodeKind::IronfernLog, 700.0, 850.0, 30.0, 7),
    ns(NodeKind::IronfernLog, 860.0, 600.0, 24.0, 5),
    ns(NodeKind::IronfernLog, -760.0, 900.0, 28.0, 6),
    ns(NodeKind::IronfernLog, -880.0, 680.0, 22.0, 5),
    ns(NodeKind::Starbloom, 920.0, 900.0, 18.0, 4),
    ns(NodeKind::Starbloom, -900.0, 920.0, 20.0, 5),
    // (what the quests of the Splitterlande ask for)
    ns(NodeKind::StormFeather, 900.0, -660.0, 30.0, 8),
    ns(NodeKind::DinoEgg, 960.0, 640.0, 26.0, 7),
    ns(NodeKind::SporeSac, -700.0, 600.0, 26.0, 8),
    ns(NodeKind::ResonantShard, -900.0, -780.0, 26.0, 8),
    ns(NodeKind::StarFragment, 905.0, -320.0, 10.0, 4),
    ns(NodeKind::StarFragment, 995.0, 150.0, 10.0, 4),
    // ---------------------------------------------------------------- the Dämmermark: the far lands' stuff, and what its quests ask for
    ns(NodeKind::Starbloom, -955.0, 210.0, 24.0, 6),
    ns(NodeKind::Starbloom, -930.0, 110.0, 20.0, 5),
    ns(NodeKind::AstralVein, -1000.0, -330.0, 18.0, 5),
    ns(NodeKind::AstralVein, -880.0, -380.0, 20.0, 5),
    ns(NodeKind::IronfernLog, -860.0, 330.0, 22.0, 5),
    ns(NodeKind::IronfernLog, -1000.0, 240.0, 18.0, 4),
    ns(NodeKind::GiantClam, -975.0, -115.0, 22.0, 8),
    ns(NodeKind::GiantClam, -930.0, 105.0, 18.0, 6),
    ns(NodeKind::RuneBone, -965.0, -235.0, 24.0, 8),
    ns(NodeKind::MoonPetal, -918.0, 352.0, 16.0, 8),
    ns(NodeKind::MoonPetal, -955.0, 205.0, 18.0, 6),
];
