//! The masters' ways from a kit: most masters fight with a few of the same tricks (a blow before them, circles about
//! their foe, a burst, a ring that spares only who stands close, a line torn through the ground, pools that linger),
//! a great spell to be interrupted, helpers called when wounded, and a rage at the end. The masters of the first halls
//! and the old lands have their own scripts (in `ai.rs`); the rest are made from these.

use crate::combat::ai::BigCast;
use crate::data::enemies::En;
use crate::data::School;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mech {
    /// a great blow in a cone before it: step aside
    Cleave,
    /// circles falling about its foe: move out
    Barrage(School),
    /// pools about its foe that keep hurting: leave them
    Pools(School),
    /// a burst all about it: run out
    Nova(School),
    /// a wide ring: safe only right next to it
    Ring(School),
    /// a line torn through the ground before it: to the side
    Line(School),
    /// four lines from it, crosswise: stand between them
    Cross(School),
    /// circles one after another in a spiral out from it: keep moving
    Spiral(School),
    /// one great circle on its foe, slow to fall: run far out of it
    Meteor(School),
    /// circles raining all over the ground about it: find the gaps
    Rain(School),
    /// a ring of circles about it, then a wider one: step in, then out
    Orbit(School),
}

#[derive(Clone, Copy, Debug)]
pub struct BossKit {
    pub a: Mech,
    pub b: Option<Mech>,
    /// a third trick on its own clock (the masters of the Splitterlande)
    pub c: Option<Mech>,
    /// at half its life it calls these wardens, and cannot be harmed while they live
    pub ward: Option<(En, u32)>,
    pub big: Option<BigCast>,
    /// helpers called at 60 % and 30 %
    pub adds: Option<(En, u32)>,
    /// rages below a quarter of its life
    pub enrage: bool,
    /// what it yells when it calls them
    pub call: &'static str,
}

pub fn kit(en: En) -> Option<BossKit> {
    Some(match en {
        En::Knurrzahn => BossKit { c: None, ward: None, a: Mech::Cleave, b: None, big: None, adds: Some((En::Wolf, 2)), enrage: true, call: "Das Rudel! Zu mir!" },
        En::Bubbel => BossKit { c: None, ward: None, a: Mech::Pools(School::Nature), b: Some(Mech::Barrage(School::Nature)), big: None, adds: Some((En::Mudling, 2)), enrage: false, call: "Blubb! Kinder des Schlicks, kommt!" },
        En::Graumaehne => BossKit { c: None, ward: None, a: Mech::Cleave, b: Some(Mech::Ring(School::Physical)), big: None, adds: Some((En::Wolf, 2)), enrage: true, call: "Rußmähne heult – das Rudel antwortet!" },
        En::MillerHagen => BossKit { c: None, ward: None, a: Mech::Cleave, b: None, big: None, adds: Some((En::SkelMinion, 2)), enrage: false, call: "Steht auf, Knechte! Die Mühle braucht Hände!" },
        En::Grummelbauch => BossKit { c: None, ward: None, a: Mech::Pools(School::Nature), b: Some(Mech::Nova(School::Nature)), big: None, adds: None, enrage: false, call: "" },
        En::Sackmann => BossKit { c: None, ward: None, a: Mech::Barrage(School::Shadow), b: None, big: Some(BigCast::CurseWave), adds: Some((En::SkelMinion, 3)), enrage: true, call: "Kommt in den Sack, kommt alle!" },
        En::Krix => BossKit { c: None, ward: None, a: Mech::Pools(School::Nature), b: None, big: None, adds: Some((En::Spider, 2)), enrage: false, call: "Skrit zirpt – die Brut kriecht aus den Wänden!" },
        En::Moosbart => BossKit { c: None, ward: None, a: Mech::Cleave, b: Some(Mech::Line(School::Nature)), big: None, adds: None, enrage: true, call: "" },
        En::Zyrra => BossKit { c: None, ward: None, a: Mech::Barrage(School::Nature), b: Some(Mech::Ring(School::Nature)), big: Some(BigCast::Venom), adds: Some((En::Spider, 3)), enrage: true, call: "Meine Kinder! Fresst sie!" },
        En::Gunther => BossKit { c: None, ward: None, a: Mech::Cleave, b: None, big: None, adds: Some((En::Bandit, 2)), enrage: false, call: "Zoll! Wer nicht zahlt, wird gezahlt!" },
        En::Ysme => BossKit { c: None, ward: None, a: Mech::Pools(School::Nature), b: Some(Mech::Barrage(School::Physical)), big: None, adds: None, enrage: false, call: "" },
        En::Ottokar => BossKit { c: None, ward: None, a: Mech::Cleave, b: Some(Mech::Line(School::Physical)), big: Some(BigCast::Roar), adds: Some((En::BanditArcher, 2)), enrage: true, call: "Schützen! Auf die Mauer!" },
        En::Edgar => BossKit { c: None, ward: None, a: Mech::Cleave, b: Some(Mech::Pools(School::Frost)), big: None, adds: None, enrage: false, call: "" },
        En::Muschelhexe => BossKit { c: None, ward: None, a: Mech::Barrage(School::Frost), b: None, big: Some(BigCast::Mend), adds: Some((En::Drowned, 2)), enrage: false, call: "Die Flut kommt – und mit ihr die Ertrunkenen!" },
        En::Salzbart => BossKit { c: None, ward: None, a: Mech::Line(School::Frost), b: Some(Mech::Ring(School::Frost)), big: None, adds: Some((En::Drowned, 2)), enrage: true, call: "Alle Mann an Deck! Auch die toten!" },
        En::Brosk => BossKit { c: None, ward: None, a: Mech::Cleave, b: Some(Mech::Pools(School::Fire)), big: None, adds: None, enrage: true, call: "" },
        En::Ssarak => BossKit { c: None, ward: None, a: Mech::Line(School::Fire), b: Some(Mech::Pools(School::Fire)), big: None, adds: Some((En::Glutling, 2)), enrage: false, call: "Der Fels bricht – Zunderlinge quellen hervor!" },
        En::Vulkanherz => BossKit { c: None, ward: None, a: Mech::Nova(School::Fire), b: Some(Mech::Barrage(School::Fire)), big: Some(BigCast::FirstFire), adds: None, enrage: true, call: "" },
        En::Hrothgar => BossKit { c: None, ward: None, a: Mech::Cleave, b: None, big: None, adds: Some((En::FrostWolf, 2)), enrage: true, call: "Wölfe des Jarls! Jagt!" },
        En::Sigrun => BossKit { c: None, ward: None, a: Mech::Barrage(School::Frost), b: None, big: Some(BigCast::SoulChains), adds: Some((En::IceWraith, 2)), enrage: false, call: "Geister des Gletschers, hört mich!" },
        En::Fjalar => BossKit { c: None, ward: None, a: Mech::Cleave, b: Some(Mech::Ring(School::Frost)), big: Some(BigCast::Quake), adds: None, enrage: true, call: "" },
        En::Kadaver => BossKit { c: None, ward: None, a: Mech::Cleave, b: Some(Mech::Pools(School::Shadow)), big: None, adds: None, enrage: true, call: "" },
        En::Glockenwaechterin => BossKit { c: None, ward: None, a: Mech::Barrage(School::Shadow), b: Some(Mech::Ring(School::Shadow)), big: None, adds: None, enrage: false, call: "" },
        En::Morgane => BossKit { c: None, ward: None, a: Mech::Line(School::Shadow), b: None, big: Some(BigCast::CurseWave), adds: Some((En::Ghoul, 2)), enrage: true, call: "Kinder der Gruft, eure Mutter ruft!" },
        En::Grok => BossKit { c: None, ward: None, a: Mech::Cleave, b: None, big: None, adds: Some((En::Goblin, 2)), enrage: true, call: "Jungs! Haut drauf!" },
        En::Ixxi => BossKit { c: None, ward: None, a: Mech::Barrage(School::Fire), b: None, big: Some(BigCast::Mend), adds: Some((En::GoblinShaman, 2)), enrage: false, call: "Funken, Funken, mehr Funken!" },
        En::Krummzahn => BossKit { c: None, ward: None, a: Mech::Line(School::Physical), b: Some(Mech::Nova(School::Fire)), big: Some(BigCast::Roar), adds: Some((En::Goblin, 3)), enrage: true, call: "Alle Krummzähne zu mir! ALLE!" },
        En::Ulf => BossKit { c: None, ward: None, a: Mech::Cleave, b: Some(Mech::Line(School::Physical)), big: None, adds: None, enrage: false, call: "" },
        En::Knochenseherin => BossKit { c: None, ward: None, a: Mech::Barrage(School::Shadow), b: None, big: None, adds: Some((En::SkelWarrior, 2)), enrage: false, call: "Wächter des Hügels, erhebt euch!" },
        En::Hrungnir => BossKit { c: None, ward: None, a: Mech::Cleave, b: Some(Mech::Ring(School::Physical)), big: Some(BigCast::Quake), adds: None, enrage: true, call: "" },
        En::Xoc => BossKit { c: None, ward: None, a: Mech::Cleave, b: Some(Mech::Pools(School::Nature)), big: None, adds: None, enrage: true, call: "" },
        En::Bluetenpriesterin => BossKit { c: None, ward: None, a: Mech::Barrage(School::Nature), b: None, big: Some(BigCast::Venom), adds: Some((En::Dryad, 2)), enrage: false, call: "Schwestern, erblüht!" },
        En::ErsterBaum => BossKit { c: None, ward: None, a: Mech::Line(School::Nature), b: Some(Mech::Ring(School::Nature)), big: None, adds: Some((En::Strangler, 2)), enrage: true, call: "Die Wurzeln erwachen!" },
        En::Schreihals => BossKit { c: None, ward: None, a: Mech::Ring(School::Physical), b: None, big: None, adds: Some((En::GrottoBat, 3)), enrage: false, call: "Ein schriller Schrei – Flatterer schwärmen aus!" },
        En::Shaal => BossKit { c: None, ward: None, a: Mech::Pools(School::Nature), b: Some(Mech::Barrage(School::Nature)), big: None, adds: Some((En::JungleSpider, 2)), enrage: false, call: "Thessra zischt – ihre Brut fällt von der Decke!" },
        En::Hoehlenschlund => BossKit { c: None, ward: None, a: Mech::Line(School::Nature), b: Some(Mech::Nova(School::Nature)), big: Some(BigCast::Venom), adds: None, enrage: true, call: "" },
        En::Quartz => BossKit { c: None, ward: None, a: Mech::Cleave, b: Some(Mech::Ring(School::Arcane)), big: None, adds: None, enrage: true, call: "" },
        En::Sandprophetin => BossKit { c: None, ward: None, a: Mech::Barrage(School::Arcane), b: None, big: Some(BigCast::Mend), adds: Some((En::DesertGhoul, 2)), enrage: false, call: "Der Sand gibt seine Toten her!" },
        En::Scherbensultan => BossKit { c: None, ward: None, a: Mech::Line(School::Arcane), b: Some(Mech::Barrage(School::Arcane)), big: Some(BigCast::Quake), adds: None, enrage: true, call: "" },
        En::Bohrer => BossKit { c: None, ward: None, a: Mech::Pools(School::Nature), b: None, big: None, adds: Some((En::Centipede, 2)), enrage: true, call: "Es raschelt in allen Gängen!" },
        En::Gelegewaechterin => BossKit { c: None, ward: None, a: Mech::Barrage(School::Nature), b: Some(Mech::Line(School::Physical)), big: None, adds: None, enrage: false, call: "" },
        En::Wurmmutter => BossKit { c: None, ward: None, a: Mech::Nova(School::Physical), b: Some(Mech::Ring(School::Physical)), big: Some(BigCast::Quake), adds: Some((En::SandWorm, 2)), enrage: true, call: "Der Sand bebt – ihre Brut bricht hervor!" },
        En::Kragh => BossKit { c: None, ward: None, a: Mech::Cleave, b: Some(Mech::Pools(School::Fire)), big: None, adds: None, enrage: true, call: "" },
        En::Glutglieder => BossKit { c: None, ward: None, a: Mech::Nova(School::Fire), b: Some(Mech::Barrage(School::Fire)), big: None, adds: Some((En::FireGolem, 1)), enrage: false, call: "Das Feuer teilt sich!" },
        En::Schwelgard => BossKit { c: None, ward: None, a: Mech::Line(School::Fire), b: Some(Mech::Barrage(School::Fire)), big: Some(BigCast::FirstFire), adds: Some((En::DragonWhelp, 2)), enrage: true, call: "Meine Brut! Verbrennt sie!" },
        En::Branndt => BossKit { c: None, ward: None, a: Mech::Cleave, b: Some(Mech::Line(School::Fire)), big: None, adds: Some((En::DragonCultist, 2)), enrage: false, call: "Für Brandschwinge! Zu den Waffen!" },
        En::Aschenseherin => BossKit { c: None, ward: None, a: Mech::Barrage(School::Fire), b: Some(Mech::Ring(School::Fire)), big: Some(BigCast::Mend), adds: None, enrage: false, call: "" },
        En::Ashkar => BossKit { c: None, ward: None, a: Mech::Nova(School::Fire), b: Some(Mech::Barrage(School::Fire)), big: Some(BigCast::FirstFire), adds: Some((En::DragonCultist, 2)), enrage: true, call: "Brandschwinge hört mich! Auf, ihr Verrußten!" },
        En::Scharfzahn => BossKit { c: None, ward: None, a: Mech::Cleave, b: None, big: None, adds: Some((En::Raptor, 2)), enrage: true, call: "Hakensporn kreischt – das Rudel kommt!" },
        En::DryadMother => BossKit { c: None, ward: None, a: Mech::Pools(School::Nature), b: Some(Mech::Line(School::Nature)), big: None, adds: Some((En::Dryad, 2)), enrage: false, call: "Töchter, schützt den Hain!" },
        En::GlassQueen => BossKit { c: None, ward: None, a: Mech::Barrage(School::Arcane), b: Some(Mech::Ring(School::Arcane)), big: None, adds: Some((En::GlassScorpion, 2)), enrage: true, call: "Die Scherbenkönigin klirrt – ihre Kinder kommen!" },
        En::Glutschwinge => BossKit { c: None, ward: None, a: Mech::Line(School::Fire), b: Some(Mech::Barrage(School::Fire)), big: Some(BigCast::FirstFire), adds: Some((En::DragonWhelp, 2)), enrage: true, call: "Brut des Kamms, zu mir!" },
        // ---------------------------------------------------------------- the Splitterlande
        En::Aeris => BossKit { a: Mech::Line(School::Nature), b: Some(Mech::Barrage(School::Nature)), c: None, big: None, adds: Some((En::StormCrow, 3)), ward: None, enrage: true, call: "Kjarra kreischt – der Schwarm folgt ihr!" },
        En::Tempestor => BossKit { a: Mech::Rain(School::Nature), b: Some(Mech::Line(School::Nature)), c: Some(Mech::Orbit(School::Arcane)), big: Some(BigCast::Quake), adds: Some((En::StormSpirit, 2)), ward: Some((En::StormSpirit, 2)), enrage: true, call: "Stürme, sammelt euch um euren Fürsten!" },
        En::OldHorn => BossKit { a: Mech::Cleave, b: None, c: None, big: None, adds: Some((En::Hornbull, 2)), ward: None, enrage: true, call: "Der Narbige Dreihorn brüllt – die Herde stürmt heran!" },
        En::RexMagmaris => BossKit { a: Mech::Cleave, b: Some(Mech::Line(School::Fire)), c: Some(Mech::Meteor(School::Fire)), big: Some(BigCast::Roar), adds: Some((En::Snapper, 4)), ward: None, enrage: true, call: "Ein Brüllen, das die Erde spaltet – die Zwickechsen jagen mit!" },
        En::Xith => BossKit { a: Mech::Pools(School::Nature), b: Some(Mech::Barrage(School::Nature)), c: None, big: None, adds: Some((En::MyceliumAnt, 3)), ward: None, enrage: false, call: "Die Königin zirpt – das Volk quillt aus dem Boden!" },
        En::Ssylla => BossKit { a: Mech::Pools(School::Nature), b: Some(Mech::Spiral(School::Nature)), c: Some(Mech::Rain(School::Shadow)), big: Some(BigCast::Venom), adds: Some((En::GlowSlug, 2)), ward: Some((En::SporeCultist, 3)), enrage: true, call: "Kinder des Myzels, beschützt eure Mutter!" },
        En::Diamondmane => BossKit { a: Mech::Cleave, b: Some(Mech::Ring(School::Arcane)), c: None, big: None, adds: None, ward: None, enrage: true, call: "" },
        En::Aurelith => BossKit { a: Mech::Line(School::Arcane), b: Some(Mech::Cross(School::Frost)), c: Some(Mech::Meteor(School::Arcane)), big: Some(BigCast::FirstFire), adds: Some((En::CrystalWyrmling, 3)), ward: Some((En::CrystalGolem, 2)), enrage: true, call: "Meine Splitter! Erhebt euch!" },
        En::Ylith => BossKit { a: Mech::Orbit(School::Arcane), b: Some(Mech::Barrage(School::Arcane)), c: None, big: None, adds: Some((En::AstralJelly, 2)), ward: None, enrage: false, call: "Syluun pulsiert – kleine Quallen lösen sich von ihr!" },
        En::Vorathul => BossKit { a: Mech::Cross(School::Shadow), b: Some(Mech::Spiral(School::Shadow)), c: Some(Mech::Rain(School::Shadow)), big: Some(BigCast::SoulChains), adds: Some((En::VoidEel, 3)), ward: Some((En::VoidCaller, 3)), enrage: true, call: "Aus der Tiefe der Tiefe – kommt!" },
        En::Zephyra => BossKit { a: Mech::Barrage(School::Nature), b: Some(Mech::Orbit(School::Nature)), c: None, big: Some(BigCast::Mend), adds: Some((En::WindCaller, 2)), ward: None, enrage: false, call: "Brüder des Windes, zu mir!" },
        En::Donnerschwinge => BossKit { a: Mech::Line(School::Nature), b: Some(Mech::Rain(School::Nature)), c: None, big: None, adds: Some((En::StormCrow, 3)), ward: None, enrage: true, call: "Wetterschwinge kreischt – Krähen verdunkeln den Himmel!" },
        En::Sturmwaechter => BossKit { a: Mech::Cross(School::Arcane), b: Some(Mech::Ring(School::Nature)), c: Some(Mech::Meteor(School::Nature)), big: Some(BigCast::Quake), adds: None, ward: Some((En::StormSpirit, 2)), enrage: true, call: "" },
        En::Kaarr => BossKit { a: Mech::Cleave, b: Some(Mech::Barrage(School::Physical)), c: None, big: None, adds: Some((En::StormCrow, 3)), ward: None, enrage: false, call: "Kraah! Kraah! Die Brut erwacht!" },
        En::Aquilon => BossKit { a: Mech::Spiral(School::Arcane), b: Some(Mech::Line(School::Arcane)), c: None, big: Some(BigCast::Roar), adds: Some((En::NightWing, 1)), ward: None, enrage: true, call: "Finsterschwinge, steh mir bei!" },
        En::Gorr => BossKit { a: Mech::Cleave, b: Some(Mech::Ring(School::Physical)), c: Some(Mech::Meteor(School::Physical)), big: Some(BigCast::Quake), adds: None, ward: None, enrage: true, call: "" },
        En::Lavaschlund => BossKit { a: Mech::Pools(School::Fire), b: Some(Mech::Line(School::Fire)), c: None, big: None, adds: Some((En::TarCroc, 2)), ward: None, enrage: true, call: "Aus dem Teer steigen weitere!" },
        En::Tokra => BossKit { a: Mech::Barrage(School::Fire), b: Some(Mech::Nova(School::Fire)), c: None, big: Some(BigCast::Mend), adds: Some((En::EmberShaman, 2)), ward: Some((En::LizardHunter, 2)), enrage: false, call: "Jäger! Schamanen! Schützt euren Häuptling!" },
        En::Feuerschuppe => BossKit { a: Mech::Cleave, b: Some(Mech::Rain(School::Fire)), c: Some(Mech::Orbit(School::Fire)), big: Some(BigCast::FirstFire), adds: None, ward: None, enrage: true, call: "" },
        En::Skrak => BossKit { a: Mech::Cleave, b: Some(Mech::Barrage(School::Physical)), c: None, big: None, adds: Some((En::Snapper, 4)), ward: None, enrage: true, call: "Tschirr pfeift – das Gelege schlüpft!" },
        En::Dreihornmatriarchin => BossKit { a: Mech::Line(School::Physical), b: Some(Mech::Ring(School::Physical)), c: None, big: Some(BigCast::Roar), adds: Some((En::Hornbull, 2)), ward: None, enrage: true, call: "Die Herde! Zu ihr!" },
        En::Rexxor => BossKit { a: Mech::Cleave, b: Some(Mech::Cross(School::Physical)), c: Some(Mech::Meteor(School::Fire)), big: Some(BigCast::Roar), adds: Some((En::Snapper, 3)), ward: Some((En::Trumpeter, 2)), enrage: true, call: "Zerrfang brüllt – das ganze Nest antwortet!" },
        En::Panzerbrut => BossKit { a: Mech::Cleave, b: Some(Mech::Pools(School::Nature)), c: None, big: None, adds: Some((En::MyceliumAnt, 3)), ward: None, enrage: true, call: "Die Brut regt sich in den Wänden!" },
        En::Xithra => BossKit { a: Mech::Barrage(School::Nature), b: Some(Mech::Spiral(School::Nature)), c: None, big: Some(BigCast::Venom), adds: Some((En::MyceliumAnt, 3)), ward: Some((En::BroodGuard, 2)), enrage: false, call: "Wächter! Schützt die Königin!" },
        En::Fresser => BossKit { a: Mech::Cleave, b: Some(Mech::Nova(School::Shadow)), c: Some(Mech::Rain(School::Nature)), big: Some(BigCast::Roar), adds: Some((En::MyceliumAnt, 4)), ward: None, enrage: true, call: "Es frisst – und gebiert!" },
        En::Schleimmaul => BossKit { a: Mech::Pools(School::Nature), b: Some(Mech::Ring(School::Nature)), c: None, big: None, adds: Some((En::GlowSlug, 2)), ward: None, enrage: true, call: "Schleim quillt aus allen Ritzen!" },
        En::Okkra => BossKit { a: Mech::Cross(School::Shadow), b: Some(Mech::Pools(School::Shadow)), c: None, big: Some(BigCast::SoulChains), adds: Some((En::ChasmKraken, 2)), ward: None, enrage: false, call: "Tentakel aus der Tiefe!" },
        En::Mycon => BossKit { a: Mech::Barrage(School::Nature), b: Some(Mech::Spiral(School::Shadow)), c: Some(Mech::Rain(School::Nature)), big: Some(BigCast::CurseWave), adds: Some((En::SporeCultist, 2)), ward: Some((En::SporeDrake, 3)), enrage: true, call: "Das Myzel ist ewig! Es schützt seinen Propheten!" },
        En::Quarzbart => BossKit { a: Mech::Cleave, b: Some(Mech::Line(School::Physical)), c: None, big: None, adds: Some((En::CrystalGolem, 1)), ward: None, enrage: true, call: "Schichtwechsel! Alle Mann zu mir!" },
        En::Spiegelgolem => BossKit { a: Mech::Cross(School::Arcane), b: Some(Mech::Ring(School::Arcane)), c: None, big: Some(BigCast::Quake), adds: None, ward: None, enrage: true, call: "" },
        En::Facettenkoenigin => BossKit { a: Mech::Barrage(School::Arcane), b: Some(Mech::Spiral(School::Arcane)), c: Some(Mech::Orbit(School::Frost)), big: Some(BigCast::Venom), adds: Some((En::GlassWeaver, 2)), ward: None, enrage: true, call: "Kinder aus Glas, webt!" },
        En::Resonanzwaechter => BossKit { a: Mech::Cleave, b: Some(Mech::Orbit(School::Arcane)), c: None, big: Some(BigCast::Roar), adds: None, ward: Some((En::PrismKnight, 2)), enrage: true, call: "Ritter des Doms, haltet den Klang!" },
        En::Lyra => BossKit { a: Mech::Barrage(School::Arcane), b: Some(Mech::Ring(School::Arcane)), c: Some(Mech::Spiral(School::Frost)), big: Some(BigCast::Mend), adds: Some((En::PrismWeaver, 2)), ward: None, enrage: false, call: "Der Chor! Singt mit mir!" },
        En::Glissar => BossKit { a: Mech::Line(School::Frost), b: Some(Mech::Cross(School::Frost)), c: Some(Mech::Meteor(School::Frost)), big: Some(BigCast::FirstFire), adds: Some((En::CrystalWyrmling, 3)), ward: Some((En::CrystalGolem, 2)), enrage: true, call: "Meine Brut! Brecht hervor!" },
        En::Veyl => BossKit { a: Mech::Barrage(School::Arcane), b: Some(Mech::Spiral(School::Arcane)), c: None, big: Some(BigCast::Mend), adds: Some((En::StarGuard, 1)), ward: None, enrage: false, call: "Die Zeit gehorcht mir – und meine Wache auch!" },
        En::Zeitschleife => BossKit { a: Mech::Orbit(School::Arcane), b: Some(Mech::Rain(School::Arcane)), c: Some(Mech::Cross(School::Arcane)), big: None, adds: Some((En::AstralJelly, 2)), ward: None, enrage: true, call: "Die Schleife wiederholt sich …" },
        En::Uhrwerkkoloss => BossKit { a: Mech::Cleave, b: Some(Mech::Line(School::Physical)), c: Some(Mech::Meteor(School::Physical)), big: Some(BigCast::Quake), adds: None, ward: Some((En::StarGuard, 2)), enrage: true, call: "" },
        En::Morna => BossKit { a: Mech::Barrage(School::Shadow), b: Some(Mech::Line(School::Shadow)), c: None, big: Some(BigCast::CurseWave), adds: Some((En::VoidShade, 2)), ward: None, enrage: false, call: "Seelen, kehrt zu eurer Hirtin zurück!" },
        En::Schemenschwarm => BossKit { a: Mech::Rain(School::Shadow), b: Some(Mech::Orbit(School::Shadow)), c: None, big: None, adds: Some((En::VoidShade, 3)), ward: None, enrage: true, call: "Der Schwarm teilt sich!" },
        En::Leerenmaul => BossKit { a: Mech::Cleave, b: Some(Mech::Spiral(School::Shadow)), c: Some(Mech::Meteor(School::Shadow)), big: Some(BigCast::Roar), adds: Some((En::VoidEel, 3)), ward: Some((En::VoidCaller, 2)), enrage: true, call: "Die Tiefe öffnet ihr Maul!" },
        En::Kaelzor => BossKit { a: Mech::Cleave, b: Some(Mech::Cross(School::Arcane)), c: Some(Mech::Line(School::Arcane)), big: Some(BigCast::Roar), adds: Some((En::StarGuard, 2)), ward: Some((En::StarGuard, 3)), enrage: true, call: "Gardisten! Niemand betritt den Thron!" },
        En::Nox => BossKit { a: Mech::Line(School::Shadow), b: Some(Mech::Rain(School::Shadow)), c: Some(Mech::Meteor(School::Shadow)), big: Some(BigCast::SoulChains), adds: Some((En::VoidWyrmling, 3)), ward: None, enrage: true, call: "Morrun ruft seine Brut aus der Tiefe!" },
        En::Kometenherz => BossKit { a: Mech::Meteor(School::Fire), b: Some(Mech::Rain(School::Fire)), c: Some(Mech::Orbit(School::Arcane)), big: Some(BigCast::FirstFire), adds: Some((En::CometColossus, 1)), ward: Some((En::CometColossus, 2)), enrage: true, call: "Das Herz zerbricht – und seine Splitter leben!" },
        En::Astrael => BossKit { a: Mech::Spiral(School::Arcane), b: Some(Mech::Cross(School::Arcane)), c: Some(Mech::Rain(School::Arcane)), big: Some(BigCast::Mend), adds: Some((En::AstralJelly, 3)), ward: Some((En::StarGuard, 3)), enrage: true, call: "Meine Garde! Mein Licht! Zu mir!" },
        En::Azhuul => BossKit { a: Mech::Cleave, b: Some(Mech::Ring(School::Shadow)), c: Some(Mech::Meteor(School::Shadow)), big: Some(BigCast::Quake), adds: Some((En::VoidShade, 4)), ward: None, enrage: true, call: "Die Hand der Asche greift nach euch!" },
        En::Azoth => BossKit { a: Mech::Cross(School::Shadow), b: Some(Mech::Spiral(School::Shadow)), c: Some(Mech::Rain(School::Shadow)), big: Some(BigCast::SoulChains), adds: Some((En::VoidCaller, 2)), ward: Some((En::VoidShade, 4)), enrage: true, call: "Ihr wagt es, vor den Aschenfürsten zu treten? Dann vergeht!" },
        // ---------------------------------------------------------------- the Dämmermark
        En::Altpanzer => BossKit { a: Mech::Cleave, b: Some(Mech::Ring(School::Physical)), c: None, big: Some(BigCast::Quake), adds: None, ward: None, enrage: true, call: "" },
        En::Tiefenkiefer => BossKit { a: Mech::Cleave, b: Some(Mech::Line(School::Physical)), c: None, big: None, adds: Some((En::ReefShark, 2)), ward: None, enrage: true, call: "Blut im Wasser – die Haie kommen!" },
        En::Nerathis => BossKit { a: Mech::Line(School::Frost), b: Some(Mech::Spiral(School::Frost)), c: Some(Mech::Rain(School::Frost)), big: Some(BigCast::Roar), adds: Some((En::DeepEel, 3)), ward: Some((En::TideWraith, 3)), enrage: true, call: "Die Flut steigt – und mit ihr meine Brut!" },
        En::AlterWanderer => BossKit { a: Mech::Cleave, b: Some(Mech::Ring(School::Physical)), c: None, big: Some(BigCast::Quake), adds: None, ward: None, enrage: false, call: "" },
        En::Ymrok => BossKit { a: Mech::Cleave, b: Some(Mech::Cross(School::Physical)), c: Some(Mech::Meteor(School::Fire)), big: Some(BigCast::Quake), adds: Some((En::BoneWarrior, 3)), ward: Some((En::BoneShaman, 3)), enrage: true, call: "Steht auf, ihr Gefallenen! Euer Titan ruft!" },
        En::Silbergeweih => BossKit { a: Mech::Cleave, b: Some(Mech::Line(School::Arcane)), c: None, big: None, adds: Some((En::DuskStag, 2)), ward: None, enrage: true, call: "" },
        En::NetzMutter => BossKit { a: Mech::Pools(School::Nature), b: Some(Mech::Barrage(School::Nature)), c: None, big: Some(BigCast::Venom), adds: Some((En::WebWeaver, 3)), ward: None, enrage: true, call: "Meine Kinder! Das Netz zittert!" },
        En::Umbrael => BossKit { a: Mech::Line(School::Shadow), b: Some(Mech::Rain(School::Shadow)), c: Some(Mech::Meteor(School::Shadow)), big: Some(BigCast::CurseWave), adds: Some((En::DuskWisp, 3)), ward: Some((En::TwilightDryad, 3)), enrage: true, call: "Die Sonne sinkt – für immer!" },
        En::Brackwasser => BossKit { a: Mech::Cleave, b: Some(Mech::Ring(School::Frost)), c: None, big: None, adds: Some((En::DrownedKnight, 2)), ward: None, enrage: true, call: "Alle Mann an Deck! Entern!" },
        En::Seufzerin => BossKit { a: Mech::Barrage(School::Frost), b: Some(Mech::Orbit(School::Frost)), c: None, big: Some(BigCast::CurseWave), adds: Some((En::TideWraith, 2)), ward: None, enrage: false, call: "Hört mein Lied … und ertrinkt." },
        En::Tiefenmaul => BossKit { a: Mech::Cleave, b: Some(Mech::Line(School::Physical)), c: Some(Mech::Pools(School::Frost)), big: Some(BigCast::Roar), adds: Some((En::DeepEel, 3)), ward: None, enrage: true, call: "Das Wasser bebt – etwas Riesiges kommt herauf!" },
        En::Korallenwaechter => BossKit { a: Mech::Cleave, b: Some(Mech::Cross(School::Nature)), c: None, big: Some(BigCast::Quake), adds: None, ward: Some((En::CoralWitch, 2)), enrage: true, call: "" },
        En::Thalassa => BossKit { a: Mech::Barrage(School::Frost), b: Some(Mech::Spiral(School::Frost)), c: None, big: Some(BigCast::Mend), adds: Some((En::CoralWitch, 2)), ward: None, enrage: false, call: "Schwestern der Tiefe, betet mit mir!" },
        En::Nerath => BossKit { a: Mech::Cleave, b: Some(Mech::Cross(School::Frost)), c: Some(Mech::Rain(School::Frost)), big: Some(BigCast::SoulChains), adds: Some((En::DrownedKnight, 2)), ward: Some((En::TideWraith, 2)), enrage: true, call: "Meine Stadt versank. Ihr werdet ihr folgen!" },
        En::Garrak => BossKit { a: Mech::Cleave, b: Some(Mech::Ring(School::Physical)), c: None, big: None, adds: Some((En::BoneWarrior, 2)), ward: None, enrage: true, call: "Niemand stört die Toten!" },
        En::Grabmutter => BossKit { a: Mech::Barrage(School::Frost), b: Some(Mech::Pools(School::Frost)), c: None, big: Some(BigCast::CurseWave), adds: Some((En::GraveWolf, 2)), ward: Some((En::BoneShaman, 2)), enrage: false, call: "Schlaft, Kinder … und erhebt euch." },
        En::Rippenbrecher => BossKit { a: Mech::Cleave, b: Some(Mech::Line(School::Physical)), c: Some(Mech::Ring(School::Physical)), big: Some(BigCast::Quake), adds: None, ward: None, enrage: true, call: "" },
        En::Herzwaechter => BossKit { a: Mech::Cleave, b: Some(Mech::Cross(School::Physical)), c: None, big: Some(BigCast::Quake), adds: None, ward: Some((En::TitanSentinel, 2)), enrage: true, call: "" },
        En::Glutader => BossKit { a: Mech::Pools(School::Fire), b: Some(Mech::Orbit(School::Fire)), c: Some(Mech::Meteor(School::Fire)), big: Some(BigCast::FirstFire), adds: None, ward: None, enrage: true, call: "Das Herz glüht – und brennt!" },
        En::Orgrom => BossKit { a: Mech::Cleave, b: Some(Mech::Spiral(School::Fire)), c: Some(Mech::Meteor(School::Physical)), big: Some(BigCast::Quake), adds: Some((En::TitanSentinel, 1)), ward: Some((En::BoneShaman, 3)), enrage: true, call: "WER … WECKT … MICH?" },
        En::Morvel => BossKit { a: Mech::Cleave, b: Some(Mech::Line(School::Shadow)), c: None, big: None, adds: Some((En::DuskKnight, 2)), ward: None, enrage: true, call: "Wachen! Eindringlinge im Turm!" },
        En::Nyss => BossKit { a: Mech::Pools(School::Nature), b: Some(Mech::Barrage(School::Nature)), c: Some(Mech::Ring(School::Nature)), big: Some(BigCast::Venom), adds: Some((En::WebWeaver, 3)), ward: None, enrage: true, call: "Zappelt nur. Das Netz hält." },
        En::Vesper => BossKit { a: Mech::Barrage(School::Shadow), b: Some(Mech::Spiral(School::Shadow)), c: Some(Mech::Rain(School::Shadow)), big: Some(BigCast::SoulChains), adds: Some((En::DuskWisp, 3)), ward: Some((En::DuskStalker, 2)), enrage: true, call: "Die Abendglocke schlägt – für euch!" },
        En::Mondwitwe => BossKit { a: Mech::Barrage(School::Arcane), b: Some(Mech::Orbit(School::Arcane)), c: None, big: Some(BigCast::CurseWave), adds: Some((En::GraveWolf, 2)), ward: None, enrage: false, call: "Mein Liebster schläft hier. Weckt ihn nicht." },
        En::Lunaris => BossKit { a: Mech::Cross(School::Arcane), b: Some(Mech::Rain(School::Arcane)), c: Some(Mech::Orbit(School::Arcane)), big: Some(BigCast::Mend), adds: Some((En::DuskWisp, 3)), ward: None, enrage: true, call: "Der Mond sieht alles!" },
        En::Sorn => BossKit { a: Mech::Cleave, b: Some(Mech::Cross(School::Shadow)), c: Some(Mech::Spiral(School::Shadow)), big: Some(BigCast::SoulChains), adds: Some((En::BoneWarrior, 2)), ward: Some((En::DuskWisp, 3)), enrage: true, call: "Kein Mond. Kein Licht. Nur ich." },
        En::Gramm => BossKit { a: Mech::Cleave, b: Some(Mech::Ring(School::Physical)), c: Some(Mech::Line(School::Physical)), big: Some(BigCast::Quake), adds: Some((En::DuskKnight, 2)), ward: Some((En::DuskKnight, 3)), enrage: true, call: "Das Tor der Krone hält! Zu den Waffen!" },
        En::Zwillingsschatten => BossKit { a: Mech::Cross(School::Shadow), b: Some(Mech::Line(School::Shadow)), c: Some(Mech::Spiral(School::Shadow)), big: Some(BigCast::CurseWave), adds: Some((En::DuskStalker, 3)), ward: None, enrage: true, call: "Zwei Schatten, ein Wille!" },
        En::Morgenfresser => BossKit { a: Mech::Cleave, b: Some(Mech::Meteor(School::Fire)), c: Some(Mech::Rain(School::Fire)), big: Some(BigCast::FirstFire), adds: Some((En::GloomMoth, 4)), ward: None, enrage: true, call: "Ich fraß den Morgen. Ihr seid nur ein Bissen!" },
        En::Selenne => BossKit { a: Mech::Spiral(School::Arcane), b: Some(Mech::Orbit(School::Arcane)), c: Some(Mech::Cross(School::Arcane)), big: Some(BigCast::Mend), adds: Some((En::DuskWisp, 3)), ward: Some((En::TwilightDryad, 3)), enrage: true, call: "Der Hof der Königin duldet keine Gäste!" },
        En::Kaelith => BossKit { a: Mech::Cleave, b: Some(Mech::Cross(School::Shadow)), c: Some(Mech::Line(School::Shadow)), big: Some(BigCast::Roar), adds: Some((En::DuskKnight, 3)), ward: Some((En::DuskKnight, 3)), enrage: true, call: "Für die Krone! Für die ewige Dämmerung!" },
        En::Nyxara => BossKit { a: Mech::Cross(School::Shadow), b: Some(Mech::Spiral(School::Shadow)), c: Some(Mech::Rain(School::Shadow)), big: Some(BigCast::SoulChains), adds: Some((En::DuskWisp, 3)), ward: Some((En::DuskStalker, 4)), enrage: true, call: "Kniet nieder. Die Dämmerung endet nie." },
        _ => return None,
    })
}

impl Mech {
    /// seconds between two
    pub fn every(self) -> f32 {
        match self {
            Mech::Cleave => 9.0,
            Mech::Barrage(_) => 10.0,
            Mech::Pools(_) => 12.0,
            Mech::Nova(_) => 15.0,
            Mech::Ring(_) => 17.0,
            Mech::Line(_) => 12.0,
            Mech::Cross(_) => 14.0,
            Mech::Spiral(_) => 16.0,
            Mech::Meteor(_) => 18.0,
            Mech::Rain(_) => 15.0,
            Mech::Orbit(_) => 17.0,
        }
    }
    /// how to meet it (for the journal)
    pub fn advice(self) -> &'static str {
        match self {
            Mech::Cleave => "Tretet aus dem Hieb vor ihm zur Seite.",
            Mech::Barrage(_) => "Lauft aus den Kreisen, bevor sie einschlagen.",
            Mech::Pools(_) => "Bleibt nicht in den Lachen am Boden stehen.",
            Mech::Nova(_) => "Vor der Entladung um ihn herum weglaufen.",
            Mech::Ring(_) => "Wenn sich der große Ring zeigt: DICHT heran, nur dort ist es sicher.",
            Mech::Line(_) => "Weicht der Linie vor ihm zur Seite aus.",
            Mech::Cross(_) => "Vier Linien kreuzweise: stellt Euch zwischen sie.",
            Mech::Spiral(_) => "Eine Spirale aus Einschlägen: bleibt in Bewegung.",
            Mech::Meteor(_) => "Ein großer Kreis auf Euch: weit hinauslaufen, er fällt langsam.",
            Mech::Rain(_) => "Überall fallen Kreise: sucht die Lücken.",
            Mech::Orbit(_) => "Ein Ring von Kreisen um ihn, dann ein weiterer: hinein, dann hinaus.",
        }
    }
}

/// How a master of the kit is fought.
pub fn tactics(en: En) -> Option<String> {
    let k = kit(en)?;
    let mut s: Vec<String> = vec![k.a.advice().into()];
    if let Some(b) = k.b {
        s.push(b.advice().into());
    }
    if let Some(b) = k.big {
        s.push(format!("Unterbrecht „{}“ mit einer Betäubung.", b.name()));
    }
    if let Some((add, _)) = k.adds {
        s.push(format!("Bei 60 % und 30 % ruft er Hilfe ({}): schnell erledigen.", crate::data::enemies::def(add).name));
    }
    if let Some((w, _)) = k.ward {
        s.push(format!("Bei 50 % schützen ihn Wächter ({}): solange sie leben, ist er unverwundbar.", crate::data::enemies::def(w).name));
    }
    if k.enrage {
        s.push("Unter 25 % rast er.".into());
    }
    Some(s.join(" "))
}
