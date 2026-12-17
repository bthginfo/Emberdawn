//! Ability definitions. The behaviour of each ability lives in `combat::abilities`; this
//! file only holds the numbers players see and the knobs designers tune.

use super::{Class, School};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Ab {
    // Warrior
    HeroicStrike,
    Charge,
    Cleave,
    ThunderClap,
    Enrage,
    Whirlwind,
    ShieldWall,
    Execute,
    HeroicLeap,
    EmberWrath,
    // Mage
    Fireball,
    Frostbolt,
    ArcaneMissiles,
    FrostNova,
    Blink,
    Flamestrike,
    IceBarrier,
    FireBlast,
    Polymorph,
    Evocation,
    Meteor,
    // Ranger
    AimedShot,
    QuickShot,
    SerpentSting,
    Disengage,
    MultiShot,
    EntanglingRoots,
    SpiritWolf,
    Rejuvenation,
    ThornVolley,
    KillShot,
    WildStorm,
    // Shaman
    LightningBolt,
    EarthShock,
    FlameShock,
    SearingTotem,
    ChainLightning,
    EarthbindTotem,
    HealingWave,
    HealingStreamTotem,
    Thunderstorm,
    GhostWolf,
    FireElemental,
    // Druid
    Wrath,
    Moonfire,
    Maul,
    Shred,
    Regrowth,
    Entangle,
    Swipe,
    Starfire,
    Barkskin,
    Hurricane,
    ForceOfNature,
    // the druid's animal shapes (on the bear's and the wolf's bars)
    Growl,
    FrenziedRegeneration,
    FeralCharge,
    Dash,
    LeaveForm,
    // Necromancer
    ShadowBolt,
    Corruption,
    RaiseSkeleton,
    DrainLife,
    BoneSpear,
    Fear,
    CorpseExplosion,
    BoneArmor,
    PlagueCloud,
    DeathPact,
    BoneGolem,
    // learned from talents (the last tier of each tree)
    MortalStrike,
    Bloodthirst,
    ShieldSlam,
    Pyroblast,
    ConeOfCold,
    ArcaneExplosion,
    PiercingShot,
    BestialWrath,
    ExplosiveTrap,
    LavaBurst,
    Stormstrike,
    Riptide,
    Starsurge,
    FerociousBite,
    WildGrowth,
    SoulHarvest,
    ArmyOfTheDead,
    BloodNova,
    // the specialisations' (see `data::specs`): three for each way, in the order its tree teaches them
    Riposte,
    BladeRush,
    HundredCuts,
    IronCall,
    ShieldThrow,
    IronBastion,
    StarShards,
    StarBeam,
    BlackStar,
    TimeLeap,
    Stasis,
    TimeRift,
    CommandRend,
    SpiritBear,
    SpiritHerd,
    DeathMark,
    ShadowArrow,
    Nightfall,
    StormTotem,
    BallLightning,
    ThunderCrown,
    AncestorSpirit,
    AncestralWard,
    AncestralTide,
    BloomGrove,
    Lifebloom,
    GroveAwakening,
    PrimalRoar,
    Pounce,
    PackCall,
    BoneWall,
    BoneStorm,
    SoulCage,
    PlagueSeed,
    PlagueBurst,
    GreatPlague,
    // the classes' last two, learned on the way to the highest level (42 and 47)
    Shockwave,
    WarBanner,
    FrostOrb,
    FlameWall,
    Barrage,
    FalconStrike,
    Earthquake,
    StoneTotem,
    Typhoon,
    Tranquility,
    DeathGrip,
    LichForm,
    // the third way of each class (see `data::specs`), in the order its tree teaches them
    RageBlow,
    BerserkerRage,
    UnleashedStorm,
    VoidBolt,
    AstralWeb,
    AstralAscension,
    SpikeTrap,
    FrostTrap,
    Minefield,
    FeralSpirits,
    SpiritWalk,
    SpiritAlpha,
    MoonSickle,
    MoonWell,
    Starfall,
    SoulRend,
    SoulBarrage,
    SoulForge,
    // ---- the ascents' (see `data::ascents`)
    RadiantLance,
    Judgment,
    Supernova,
    EarthenSpires,
    Upheaval,
    Fissure,
    FrostLance,
    GlacialCrown,
    AbsoluteZero,
    Phoenix,
    FirePortal,
    FireTornado,
    WindSlash,
    Cyclone,
    DustDevils,
    StormLance,
    VoltaicSnare,
    Thunderstrike,
    TidalLance,
    KrakenCrown,
    Tsunami,
    LavaGeyser,
    PyreCrown,
    CinderFall,
    AuroraVeil,
    VerdantGate,
    Aegis,
    ElectricSphere,
    Blizzard,
    StormFront,
    Rift,
    Singularity,
    BlackFlame,
    ToxicBloom,
    CorrosionCloud,
    PlagueSwarm,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TargetMode {
    /// needs a hostile target in range
    Enemy,
    /// affects caster
    Caster,
    /// around the caster, no target needed
    AroundSelf,
    /// at the target's position (or in front if no target)
    Ground,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Glyph {
    Flame,
    Snowflake,
    Star,
    Burst,
    Bolt,
    Arrow,
    Arrows,
    Sword,
    Swords,
    Shield,
    Swirl,
    Leaf,
    Skull,
    Heart,
    Ring,
    Meteor,
    Sheep,
    Paw,
    Boot,
    Eye,
    Drop,
    Fist,
    Crown,
    Trap,
    Potion,
    Coin,
    Rune,
    Helm,
    Chest,
    Gem,
    Staff,
    Crossbow,
    Book,
    Hands,
    Legs,
    Shoulder,
    Ring2,
    Amulet,
    Scroll,
    Bag,
    Feather,
    Horse,
    Hearth,
    Food,
    Bone,
    Web,
    Mushroom,
    Herb,
    // the specialisations' abilities (each its own sign)
    Parry,
    Rush,
    Cuts,
    Horn,
    ShieldThrow,
    Tower,
    Stars,
    Beam,
    Vortex,
    Hourglass,
    Shackle,
    Clock,
    Fang,
    Bear,
    Antlers,
    Target,
    TwinArrow,
    Moon,
    Totem,
    Orb,
    Cloud,
    Spirit,
    Ward,
    Wave,
    Tree,
    Flower,
    Sprout,
    Roar,
    Claw,
    Howl,
    Spikes,
    Orbit,
    Cage,
    Spore,
    Boil,
    Plague,
    // the classes' last abilities
    Quake,
    Banner,
    Falcon,
    Lich,
    // the third ways' abilities
    Axe,
    Rage,
    Tornado,
    Void,
    Weave,
    Ascend,
    Caltrop,
    IceTrap,
    Mine,
    WolfSpirit,
    Veil,
    Alpha,
    Crescent,
    Well,
    Comet,
    Shard,
    Souls,
    Anvil,
}

pub struct AbilityDef {
    pub id: Ab,
    pub name: &'static str,
    pub class: Class,
    pub level: u32,
    pub school: School,
    /// Rage/focus: absolute. Mana: percent of max mana.
    pub cost: f32,
    /// Resource generated on use (rage/focus).
    pub gain: f32,
    pub cast: f32,
    pub channel: f32,
    pub cooldown: f32,
    pub gcd: bool,
    pub range: f32,
    pub target: TargetMode,
    pub coef: f32,
    pub coef2: f32,
    pub duration: f32,
    pub radius: f32,
    pub glyph: Glyph,
    pub desc: &'static str,
}

const fn ab(
    id: Ab,
    name: &'static str,
    class: Class,
    level: u32,
    school: School,
    glyph: Glyph,
    desc: &'static str,
) -> AbilityDef {
    AbilityDef {
        id,
        name,
        class,
        level,
        school,
        cost: 0.0,
        gain: 0.0,
        cast: 0.0,
        channel: 0.0,
        cooldown: 0.0,
        gcd: true,
        range: 0.0,
        target: TargetMode::Enemy,
        coef: 0.0,
        coef2: 0.0,
        duration: 0.0,
        radius: 0.0,
        glyph,
        desc,
    }
}

pub const MELEE_RANGE: f32 = 3.4;
pub const SPELL_RANGE: f32 = 30.0;

pub static ABILITIES: &[AbilityDef] = &[
    // ---------------------------------------------------------------- Warrior
    AbilityDef { gain: 15.0, range: MELEE_RANGE, coef: 1.35, ..ab(Ab::HeroicStrike, "Heldenhafter Stoß", Class::Warrior, 1, School::Physical, Glyph::Sword,
        "Ein wuchtiger Hieb, der {dmg} Schaden verursacht und 15 Wut erzeugt.") },
    AbilityDef { gain: 25.0, range: 25.0, cooldown: 14.0, gcd: false, duration: 1.5, coef: 0.6, ..ab(Ab::Charge, "Sturmangriff", Class::Warrior, 2, School::Physical, Glyph::Boot,
        "Stürmt zum Ziel (8–25 m), verursacht {dmg} Schaden, betäubt es für 1,5 Sek. und erzeugt 25 Wut. Unterbricht Zauber.") },
    AbilityDef { cost: 25.0, range: MELEE_RANGE, coef: 1.6, radius: 4.5, target: TargetMode::AroundSelf, ..ab(Ab::Cleave, "Spalten", Class::Warrior, 3, School::Physical, Glyph::Swords,
        "Ein weiter Schwung, der bis zu 4 Gegner vor Euch trifft und je {dmg} Schaden verursacht.") },
    AbilityDef { cost: 20.0, cooldown: 6.0, coef: 0.9, radius: 7.0, duration: 6.0, target: TargetMode::AroundSelf, ..ab(Ab::ThunderClap, "Donnerschlag", Class::Warrior, 6, School::Physical, Glyph::Burst,
        "Erschüttert den Boden: {dmg} Schaden an allen Gegnern im Umkreis von 7 m und 40 % Verlangsamung für 6 Sek.") },
    AbilityDef { gain: 20.0, cooldown: 45.0, gcd: false, duration: 12.0, target: TargetMode::Caster, ..ab(Ab::Enrage, "Kampfrausch", Class::Warrior, 8, School::Fire, Glyph::Fist,
        "Entfacht Eure Wut: +20 % Schaden und +20 % Tempo für 12 Sek. Erzeugt sofort 20 Wut.") },
    AbilityDef { cost: 35.0, cooldown: 8.0, coef: 0.8, radius: 6.0, channel: 1.5, target: TargetMode::AroundSelf, ..ab(Ab::Whirlwind, "Wirbelwind", Class::Warrior, 10, School::Physical, Glyph::Swirl,
        "Wirbelt 1,5 Sek. lang umher und trifft alle Gegner im Umkreis dreimal für je {dmg} Schaden. Bewegung möglich.") },
    AbilityDef { cooldown: 60.0, gcd: false, duration: 8.0, target: TargetMode::Caster, ..ab(Ab::ShieldWall, "Schildwall", Class::Warrior, 12, School::Physical, Glyph::Shield,
        "Verringert erlittenen Schaden 8 Sek. lang um 60 %.") },
    AbilityDef { cost: 20.0, range: MELEE_RANGE, coef: 2.6, ..ab(Ab::Execute, "Hinrichten", Class::Warrior, 14, School::Physical, Glyph::Skull,
        "Nur gegen Ziele unter 25 % Gesundheit. Verbraucht bis zu 40 zusätzliche Wut und verursacht {dmg}+ Schaden.") },
    AbilityDef { range: 22.0, cooldown: 20.0, coef: 1.3, radius: 6.0, duration: 1.0, target: TargetMode::Ground, ..ab(Ab::HeroicLeap, "Heldensprung", Class::Warrior, 16, School::Physical, Glyph::Meteor,
        "Springt zum Ziel und schmettert beim Aufprall alle Gegner im Umkreis von 6 m für {dmg} Schaden nieder; sie sind 1 Sek. betäubt.") },
    AbilityDef { cooldown: 120.0, gcd: false, duration: 15.0, coef: 0.25, target: TargetMode::Caster, ..ab(Ab::EmberWrath, "Glutzorn", Class::Warrior, 20, School::Fire, Glyph::Crown,
        "Die Weltenglut erfüllt Euch: 15 Sek. lang +30 % Schaden, Immunität gegen Verlangsamung, und jeder Treffer setzt Gegner in Brand.") },
    // ---------------------------------------------------------------- Mage
    AbilityDef { cost: 8.0, cast: 2.0, range: SPELL_RANGE, coef: 1.6, coef2: 0.3, duration: 6.0, ..ab(Ab::Fireball, "Feuerball", Class::Mage, 1, School::Fire, Glyph::Flame,
        "Schleudert einen Feuerball, der {dmg} Feuerschaden verursacht und das Ziel 6 Sek. lang für {dot} brennen lässt.") },
    AbilityDef { cost: 7.0, cast: 1.8, range: SPELL_RANGE, coef: 1.35, duration: 5.0, ..ab(Ab::Frostbolt, "Frostblitz", Class::Mage, 1, School::Frost, Glyph::Snowflake,
        "Ein Eisgeschoss: {dmg} Frostschaden und 40 % Verlangsamung für 5 Sek.") },
    AbilityDef { cost: 10.0, channel: 2.4, cooldown: 6.0, range: SPELL_RANGE, coef: 0.45, ..ab(Ab::ArcaneMissiles, "Arkane Geschosse", Class::Mage, 3, School::Arcane, Glyph::Star,
        "Kanalisiert 5 arkane Geschosse, die je {dmg} Arkanschaden verursachen.") },
    AbilityDef { cost: 8.0, cooldown: 20.0, coef: 0.4, radius: 9.0, duration: 5.0, target: TargetMode::AroundSelf, ..ab(Ab::FrostNova, "Frostnova", Class::Mage, 5, School::Frost, Glyph::Snowflake,
        "Eisige Druckwelle: {dmg} Frostschaden an Gegnern im Umkreis von 9 m, die 5 Sek. lang festfrieren.") },
    AbilityDef { cost: 5.0, cooldown: 15.0, gcd: false, radius: 14.0, target: TargetMode::Caster, ..ab(Ab::Blink, "Blinzeln", Class::Mage, 6, School::Arcane, Glyph::Eye,
        "Teleportiert Euch 14 m nach vorn und befreit Euch von Wurzeln und Betäubungen.") },
    AbilityDef { cost: 14.0, cast: 1.6, cooldown: 6.0, range: SPELL_RANGE, coef: 1.2, coef2: 0.6, radius: 7.0, duration: 6.0, target: TargetMode::Ground, ..ab(Ab::Flamestrike, "Flammenstoß", Class::Mage, 8, School::Fire, Glyph::Burst,
        "Eine Flammensäule am Zielort: {dmg} Feuerschaden an allen Gegnern im Umkreis von 7 m, die zusätzlich {dot} über 6 Sek. erleiden.") },
    AbilityDef { cost: 10.0, cooldown: 25.0, duration: 30.0, coef: 0.3, target: TargetMode::Caster, ..ab(Ab::IceBarrier, "Eisbarriere", Class::Mage, 10, School::Frost, Glyph::Shield,
        "Ein Eisschild absorbiert 30 Sek. lang bis zu 30 % Eurer maximalen Gesundheit an Schaden.") },
    AbilityDef { cost: 7.0, cooldown: 8.0, range: SPELL_RANGE, coef: 1.4, ..ab(Ab::FireBlast, "Feuerschlag", Class::Mage, 12, School::Fire, Glyph::Bolt,
        "Sofort: {dmg} Feuerschaden mit +25 % kritischer Trefferchance.") },
    AbilityDef { cost: 8.0, cast: 1.5, range: SPELL_RANGE, duration: 12.0, ..ab(Ab::Polymorph, "Verwandlung", Class::Mage, 14, School::Arcane, Glyph::Sheep,
        "Verwandelt einen normalen oder Elite-Gegner 12 Sek. lang in ein Schaf. Schaden bricht den Zauber.") },
    AbilityDef { channel: 4.0, cooldown: 90.0, target: TargetMode::Caster, ..ab(Ab::Evocation, "Hervorrufung", Class::Mage, 16, School::Arcane, Glyph::Rune,
        "Kanalisiert 4 Sek. lang arkane Energie und stellt 60 % Eures Manas wieder her.") },
    AbilityDef { cost: 20.0, cast: 2.5, cooldown: 45.0, range: SPELL_RANGE, coef: 4.0, radius: 9.0, target: TargetMode::Ground, ..ab(Ab::Meteor, "Meteor", Class::Mage, 20, School::Fire, Glyph::Meteor,
        "Ruft einen Meteor herab, der nach 1 Sek. einschlägt und {dmg} Feuerschaden an allen Gegnern im Umkreis von 9 m verursacht.") },
    // ---------------------------------------------------------------- Ranger
    AbilityDef { gain: 20.0, cast: 2.0, range: SPELL_RANGE, coef: 1.7, ..ab(Ab::AimedShot, "Gezielter Schuss", Class::Ranger, 1, School::Physical, Glyph::Arrow,
        "Ein sorgfältig gezielter Bolzen: {dmg} Schaden. Erzeugt 20 Fokus.") },
    AbilityDef { cost: 20.0, range: SPELL_RANGE, coef: 1.0, ..ab(Ab::QuickShot, "Schneller Schuss", Class::Ranger, 1, School::Physical, Glyph::Bolt,
        "Ein schneller Schuss aus der Bewegung: {dmg} Schaden.") },
    AbilityDef { cost: 15.0, range: SPELL_RANGE, coef: 1.6, duration: 12.0, ..ab(Ab::SerpentSting, "Giftpfeil", Class::Ranger, 2, School::Nature, Glyph::Drop,
        "Vergiftet das Ziel: {dmg} Naturschaden über 12 Sek.") },
    AbilityDef { cooldown: 12.0, gcd: false, radius: 12.0, target: TargetMode::Caster, ..ab(Ab::Disengage, "Rückzug", Class::Ranger, 4, School::Physical, Glyph::Feather,
        "Springt 12 m zurück und schafft Abstand.") },
    AbilityDef { cost: 30.0, range: SPELL_RANGE, coef: 0.85, radius: 12.0, ..ab(Ab::MultiShot, "Mehrfachschuss", Class::Ranger, 6, School::Physical, Glyph::Arrows,
        "Feuert eine Salve auf das Ziel und bis zu 4 Gegner in dessen Nähe: je {dmg} Schaden.") },
    AbilityDef { cost: 15.0, cooldown: 18.0, range: SPELL_RANGE, duration: 6.0, coef: 0.3, ..ab(Ab::EntanglingRoots, "Wurzelfalle", Class::Ranger, 8, School::Nature, Glyph::Trap,
        "Ranken umschlingen das Ziel: 6 Sek. festgehalten, {dmg} Naturschaden pro Sekunde. Unterbricht Zauber.") },
    AbilityDef { cast: 2.0, cooldown: 10.0, coef: 0.35, target: TargetMode::Caster, ..ab(Ab::SpiritWolf, "Geisterwolf", Class::Ranger, 10, School::Nature, Glyph::Paw,
        "Ruft einen Geisterwolf herbei, der an Eurer Seite kämpft, bis er fällt. Ein neuer Ruf ersetzt ihn mit voller Gesundheit.") },
    AbilityDef { cost: 20.0, cooldown: 20.0, duration: 12.0, coef: 0.4, target: TargetMode::Caster, ..ab(Ab::Rejuvenation, "Verjüngung", Class::Ranger, 12, School::Nature, Glyph::Leaf,
        "Heilt Euch und Euren Begleiter über 12 Sek. um insgesamt {heal}.") },
    AbilityDef { cost: 40.0, cooldown: 15.0, range: SPELL_RANGE, coef: 0.45, radius: 8.0, duration: 3.0, target: TargetMode::Ground, ..ab(Ab::ThornVolley, "Dornensalve", Class::Ranger, 14, School::Nature, Glyph::Arrows,
        "Ein Hagel aus Dornenpfeilen: 6-mal {dmg} Schaden an allen Gegnern im Umkreis von 8 m.") },
    AbilityDef { cost: 20.0, cooldown: 6.0, range: SPELL_RANGE, coef: 3.0, ..ab(Ab::KillShot, "Tödlicher Schuss", Class::Ranger, 16, School::Physical, Glyph::Skull,
        "Nur gegen Ziele unter 20 % Gesundheit: ein vernichtender Schuss für {dmg} Schaden.") },
    AbilityDef { cooldown: 120.0, gcd: false, duration: 12.0, target: TargetMode::Caster, ..ab(Ab::WildStorm, "Sturm der Wildnis", Class::Ranger, 20, School::Nature, Glyph::Crown,
        "12 Sek. lang +40 % Tempo, und jeder Schuss feuert zwei zusätzliche Dornenpfeile.") },
    // ---------------------------------------------------------------- Shaman
    AbilityDef { cost: 7.0, cast: 2.0, range: SPELL_RANGE, coef: 1.55, ..ab(Ab::LightningBolt, "Blitzschlag", Class::Shaman, 1, School::Nature, Glyph::Bolt,
        "Schleudert einen Blitz auf das Ziel: {dmg} Naturschaden.") },
    AbilityDef { cost: 8.0, cooldown: 6.0, range: SPELL_RANGE, coef: 1.1, duration: 0.6, ..ab(Ab::EarthShock, "Erdschock", Class::Shaman, 1, School::Nature, Glyph::Burst,
        "Sofort: Die Erde bebt unter dem Ziel, {dmg} Naturschaden. Unterbricht Zauber.") },
    AbilityDef { cost: 8.0, range: SPELL_RANGE, coef: 0.5, coef2: 1.4, duration: 12.0, ..ab(Ab::FlameShock, "Flammenschock", Class::Shaman, 3, School::Fire, Glyph::Flame,
        "Sofort: {dmg} Feuerschaden, und das Ziel brennt 12 Sek. lang für {dot}.") },
    AbilityDef { cost: 6.0, cooldown: 10.0, coef: 0.45, duration: 30.0, radius: 20.0, target: TargetMode::Caster, ..ab(Ab::SearingTotem, "Totem der Glut", Class::Shaman, 4, School::Fire, Glyph::Rune,
        "Stellt ein Totem der Glut auf, das 30 Sek. lang alle 2 Sek. einen Feuerblitz für {dmg} auf Gegner im Umkreis von 20 m schleudert.") },
    AbilityDef { cost: 12.0, cast: 2.0, cooldown: 6.0, range: SPELL_RANGE, coef: 1.2, radius: 10.0, ..ab(Ab::ChainLightning, "Kettenblitz", Class::Shaman, 6, School::Nature, Glyph::Bolt,
        "Ein Blitz, der auf bis zu 3 weitere Gegner überspringt: {dmg} Naturschaden, jeder Sprung 20 % weniger.") },
    AbilityDef { cost: 5.0, cooldown: 20.0, duration: 20.0, radius: 10.0, target: TargetMode::Caster, ..ab(Ab::EarthbindTotem, "Totem der Erdbindung", Class::Shaman, 8, School::Nature, Glyph::Rune,
        "Ein Totem, das 20 Sek. lang alle Gegner im Umkreis von 10 m um 50 % verlangsamt.") },
    AbilityDef { cost: 12.0, cast: 2.5, coef: 1.3, target: TargetMode::Caster, ..ab(Ab::HealingWave, "Welle der Heilung", Class::Shaman, 10, School::Nature, Glyph::Drop,
        "Eine Welle heilenden Wassers: heilt Euch um {heal}.") },
    AbilityDef { cost: 8.0, cooldown: 25.0, coef: 0.12, duration: 20.0, radius: 15.0, target: TargetMode::Caster, ..ab(Ab::HealingStreamTotem, "Totem des heilenden Stroms", Class::Shaman, 12, School::Nature, Glyph::Rune,
        "Ein Totem, das 20 Sek. lang alle 2 Sek. Euch und Eure Gefährten im Umkreis von 15 m um {heal} heilt.") },
    AbilityDef { cost: 10.0, cooldown: 12.0, coef: 1.0, radius: 8.0, target: TargetMode::AroundSelf, ..ab(Ab::Thunderstorm, "Gewittersturm", Class::Shaman, 14, School::Nature, Glyph::Swirl,
        "Donner bricht um Euch los: {dmg} Naturschaden an allen Gegnern im Umkreis von 8 m, die zurückgeschleudert werden.") },
    AbilityDef { cooldown: 20.0, gcd: false, duration: 15.0, target: TargetMode::Caster, ..ab(Ab::GhostWolf, "Geisterwolf-Gestalt", Class::Shaman, 16, School::Nature, Glyph::Paw,
        "Ihr nehmt die Gestalt eines Geisterwolfs an: +40 % Bewegungstempo für 15 Sek. Jede andere Fähigkeit oder ein erneuter Druck beendet die Gestalt.") },
    AbilityDef { cooldown: 120.0, gcd: false, duration: 30.0, coef: 0.6, target: TargetMode::Caster, ..ab(Ab::FireElemental, "Feuerelementar", Class::Shaman, 20, School::Fire, Glyph::Crown,
        "Beschwört 30 Sek. lang einen Feuerelementar, der an Eurer Seite kämpft.") },
    // ---------------------------------------------------------------- Druid
    AbilityDef { cost: 6.0, cast: 1.8, range: SPELL_RANGE, coef: 1.4, ..ab(Ab::Wrath, "Zorn", Class::Druid, 1, School::Nature, Glyph::Leaf,
        "Ein Geschoss aus Naturkraft: {dmg} Naturschaden. Verlässt Eure Tiergestalt.") },
    AbilityDef { cost: 7.0, range: SPELL_RANGE, coef: 0.6, coef2: 1.2, duration: 12.0, ..ab(Ab::Moonfire, "Mondglut", Class::Druid, 1, School::Arcane, Glyph::Star,
        "Sofort: Mondlicht brennt auf das Ziel, {dmg} Arkanschaden und {dot} über 12 Sek.") },
    AbilityDef { range: MELEE_RANGE, coef: 1.5, ..ab(Ab::Maul, "Prankenhieb", Class::Druid, 2, School::Physical, Glyph::Paw,
        "Bärengestalt: Ein schwerer Prankenschlag für {dmg} Schaden. Aus jeder anderen Gestalt nimmt er die Bärengestalt an: 25 % weniger erlittener Schaden, 20 % mehr Gesundheit, und Eure Schläge binden die Feinde an Euch.") },
    AbilityDef { range: MELEE_RANGE, coef: 1.7, coef2: 0.6, duration: 8.0, ..ab(Ab::Shred, "Zerfetzen", Class::Druid, 4, School::Physical, Glyph::Fist,
        "Wolfsgestalt: Zerfetzt das Ziel für {dmg} Schaden, und es blutet 8 Sek. lang für {dot}. Aus jeder anderen Gestalt nimmt er die Wolfsgestalt an: +15 % Schaden, +20 % Tempo.") },
    AbilityDef { cost: 10.0, cast: 1.5, coef: 0.8, coef2: 1.2, duration: 12.0, target: TargetMode::Caster, ..ab(Ab::Regrowth, "Nachwachsen", Class::Druid, 6, School::Nature, Glyph::Leaf,
        "Heilt Euch sofort um {heal} und weitere {dot} über 12 Sek. Verlässt Eure Tiergestalt.") },
    AbilityDef { cost: 8.0, cooldown: 18.0, range: SPELL_RANGE, duration: 8.0, coef: 0.25, ..ab(Ab::Entangle, "Wucherwurzeln", Class::Druid, 8, School::Nature, Glyph::Trap,
        "Wurzeln umschlingen das Ziel: 8 Sek. festgehalten, {dmg} Naturschaden pro Sekunde. Unterbricht Zauber.") },
    AbilityDef { range: MELEE_RANGE, coef: 1.0, radius: 5.5, target: TargetMode::AroundSelf, ..ab(Ab::Swipe, "Prankenwirbel", Class::Druid, 10, School::Physical, Glyph::Swirl,
        "Bärengestalt: Ein weiter Prankenschlag, {dmg} Schaden an allen Gegnern im Umkreis von 5,5 m.") },
    AbilityDef { cost: 10.0, cast: 3.0, range: SPELL_RANGE, coef: 2.6, ..ab(Ab::Starfire, "Sternenglut", Class::Druid, 12, School::Arcane, Glyph::Meteor,
        "Ein Funke vom Himmel: {dmg} Arkanschaden. Verlässt Eure Tiergestalt.") },
    AbilityDef { cooldown: 45.0, gcd: false, duration: 10.0, target: TargetMode::Caster, ..ab(Ab::Barkskin, "Baumrinde", Class::Druid, 14, School::Nature, Glyph::Shield,
        "Eure Haut wird zu Rinde: 40 % weniger erlittener Schaden für 10 Sek. In jeder Gestalt.") },
    AbilityDef { cost: 15.0, cast: 1.5, cooldown: 12.0, range: SPELL_RANGE, coef: 0.45, radius: 8.0, duration: 4.0, target: TargetMode::Ground, ..ab(Ab::Hurricane, "Hurrikan", Class::Druid, 16, School::Nature, Glyph::Swirl,
        "Ruft einen Sturm herab, der 4 Sek. lang am Zielort tobt: viermal {dmg} Naturschaden an allen Gegnern im Umkreis von 8 m.") },
    AbilityDef { cooldown: 120.0, gcd: false, duration: 20.0, coef: 0.4, target: TargetMode::Caster, ..ab(Ab::ForceOfNature, "Macht der Natur", Class::Druid, 20, School::Nature, Glyph::Crown,
        "Drei Baumhirten erwachen und kämpfen 20 Sek. lang an Eurer Seite.") },
    // (the animal shapes' own: shown on the bear's and the wolf's bars)
    AbilityDef { range: 20.0, cooldown: 8.0, gcd: false, duration: 3.0, ..ab(Ab::Growl, "Knurren", Class::Druid, 3, School::Physical, Glyph::Skull,
        "Bärengestalt: Ein drohendes Knurren zwingt das Ziel, 3 Sek. lang nur Euch anzugreifen, und stellt Euch an die Spitze seiner Bedrohung.") },
    AbilityDef { cooldown: 36.0, gcd: false, duration: 6.0, coef: 0.25, target: TargetMode::Caster, ..ab(Ab::FrenziedRegeneration, "Wilde Regeneration", Class::Druid, 9, School::Nature, Glyph::Heart,
        "Bär- oder Wolfsgestalt (sonst als Bär): Ihr regeneriert 6 Sek. lang insgesamt 25 % Eurer maximalen Gesundheit.") },
    AbilityDef { range: 25.0, cooldown: 15.0, gcd: false, duration: 1.5, coef: 0.6, ..ab(Ab::FeralCharge, "Wilder Ansturm", Class::Druid, 12, School::Physical, Glyph::Boot,
        "Bär- oder Wolfsgestalt (sonst als Bär): Stürmt zum Ziel (8–25 m), verursacht {dmg} Schaden und betäubt es 1,5 Sek. Unterbricht Zauber.") },
    AbilityDef { cooldown: 30.0, gcd: false, duration: 6.0, target: TargetMode::Caster, ..ab(Ab::Dash, "Spurt", Class::Druid, 7, School::Nature, Glyph::Feather,
        "Wolfsgestalt: Ein Spurt mit +60 % Bewegungstempo für 6 Sek.") },
    AbilityDef { gcd: false, target: TargetMode::Caster, ..ab(Ab::LeaveForm, "Eigene Gestalt", Class::Druid, 2, School::Nature, Glyph::Staff,
        "Ihr verlasst die Bär- oder Wolfsgestalt und kehrt in Eure eigene Gestalt zurück, um wieder zu zaubern.") },
    // ---------------------------------------------------------------- Necromancer
    AbilityDef { cost: 7.0, cast: 2.0, range: SPELL_RANGE, coef: 1.55, ..ab(Ab::ShadowBolt, "Schattenblitz", Class::Necromancer, 1, School::Shadow, Glyph::Bolt,
        "Ein Geschoss aus Schatten: {dmg} Schattenschaden.") },
    AbilityDef { cost: 7.0, range: SPELL_RANGE, coef: 1.8, duration: 15.0, ..ab(Ab::Corruption, "Verderbnis", Class::Necromancer, 1, School::Shadow, Glyph::Drop,
        "Sofort: Verderbnis frisst sich durch das Ziel, {dmg} Schattenschaden über 15 Sek.") },
    AbilityDef { cost: 10.0, cast: 1.5, cooldown: 4.0, coef: 0.3, target: TargetMode::Caster, ..ab(Ab::RaiseSkeleton, "Skelett erwecken", Class::Necromancer, 2, School::Shadow, Glyph::Bone,
        "Erweckt einen Skelettkrieger, der für Euch kämpft. Bis zu drei folgen Euch zugleich.") },
    AbilityDef { cost: 10.0, channel: 3.0, range: SPELL_RANGE, coef: 0.5, ..ab(Ab::DrainLife, "Lebensentzug", Class::Necromancer, 4, School::Shadow, Glyph::Heart,
        "Kanalisiert 3 Sek. lang: fünfmal {dmg} Schattenschaden, und die Hälfte davon heilt Euch.") },
    AbilityDef { cost: 9.0, cooldown: 8.0, range: 32.0, coef: 1.8, ..ab(Ab::BoneSpear, "Knochenspeer", Class::Necromancer, 6, School::Physical, Glyph::Bone,
        "Ein Speer aus Knochen durchbohrt alles auf seiner Bahn: {dmg} Schaden an jedem Gegner in einer Linie von 32 m.") },
    AbilityDef { cost: 8.0, cooldown: 20.0, range: SPELL_RANGE, duration: 4.0, ..ab(Ab::Fear, "Todesangst", Class::Necromancer, 8, School::Shadow, Glyph::Skull,
        "Das Ziel erstarrt 4 Sek. lang vor Angst. Unterbricht Zauber.") },
    AbilityDef { cost: 12.0, cooldown: 6.0, range: SPELL_RANGE, coef: 1.3, radius: 6.0, target: TargetMode::Ground, ..ab(Ab::CorpseExplosion, "Leichenexplosion", Class::Necromancer, 10, School::Shadow, Glyph::Burst,
        "Leichengift birst am Zielort hervor: {dmg} Schattenschaden an allen Gegnern im Umkreis von 6 m.") },
    AbilityDef { cost: 10.0, cooldown: 30.0, duration: 30.0, coef: 0.25, target: TargetMode::Caster, ..ab(Ab::BoneArmor, "Knochenpanzer", Class::Necromancer, 12, School::Shadow, Glyph::Shield,
        "Knochen legen sich um Euch: ein Schild, der 30 Sek. lang bis zu 25 % Eurer maximalen Gesundheit an Schaden auffängt.") },
    AbilityDef { cost: 14.0, cooldown: 10.0, range: SPELL_RANGE, coef: 0.35, radius: 7.0, duration: 8.0, target: TargetMode::Ground, ..ab(Ab::PlagueCloud, "Seuchenwolke", Class::Necromancer, 14, School::Nature, Glyph::Drop,
        "Eine giftige Wolke am Zielort: 8 Sek. lang jede Sekunde {dmg} Naturschaden an allen Gegnern im Umkreis von 7 m.") },
    AbilityDef { cooldown: 60.0, gcd: false, duration: 10.0, target: TargetMode::Caster, ..ab(Ab::DeathPact, "Totenpakt", Class::Necromancer, 16, School::Shadow, Glyph::Heart,
        "Opfert Eure Knechte: jeder heilt Euch um 15 % Eurer Gesundheit, und Ihr verursacht 10 Sek. lang 25 % mehr Schaden.") },
    AbilityDef { cooldown: 120.0, gcd: false, duration: 45.0, coef: 0.7, target: TargetMode::Caster, ..ab(Ab::BoneGolem, "Knochengolem", Class::Necromancer, 20, School::Shadow, Glyph::Crown,
        "Erschafft 45 Sek. lang einen Golem aus den Knochen der Gefallenen, der die Feinde auf sich zieht.") },
    // ---------------------------------------------------------------- learned from talents
    AbilityDef { cost: 30.0, cooldown: 6.0, range: MELEE_RANGE, coef: 2.3, coef2: 1.0, duration: 8.0, ..ab(Ab::MortalStrike, "Wundhieb", Class::Warrior, 25, School::Physical, Glyph::Swords,
        "Talent (Klinge). Ein gewaltiger Doppelhieb: {dmg} Schaden, und das Ziel blutet 8 Sek. lang für {dot}.") },
    AbilityDef { cost: 25.0, cooldown: 5.0, range: MELEE_RANGE, coef: 1.8, ..ab(Ab::Bloodthirst, "Blutzoll", Class::Warrior, 25, School::Fire, Glyph::Heart,
        "Talent (Raserei). Ein wilder Hieb für {dmg} Schaden; Ihr werdet um 5 % Eurer maximalen Gesundheit geheilt.") },
    AbilityDef { cost: 20.0, cooldown: 8.0, range: MELEE_RANGE, coef: 1.9, duration: 1.5, ..ab(Ab::ShieldSlam, "Schildramme", Class::Warrior, 25, School::Holy, Glyph::Shield,
        "Talent (Bollwerk). Rammt das Ziel mit dem Schild: {dmg} Schaden, 1,5 Sek. Betäubung. Unterbricht Zauber.") },
    AbilityDef { cost: 18.0, cast: 3.5, range: SPELL_RANGE, coef: 3.6, coef2: 0.9, duration: 12.0, ..ab(Ab::Pyroblast, "Pyroschlag", Class::Mage, 25, School::Fire, Glyph::Meteor,
        "Talent (Feuer). Eine gewaltige Feuerkugel: {dmg} Feuerschaden, und das Ziel brennt 12 Sek. lang für {dot}.") },
    AbilityDef { cost: 12.0, cooldown: 10.0, coef: 1.2, radius: 10.0, duration: 6.0, target: TargetMode::AroundSelf, ..ab(Ab::ConeOfCold, "Frostfächer", Class::Mage, 25, School::Frost, Glyph::Snowflake,
        "Talent (Frost). Ein Fächer aus Frost: {dmg} Frostschaden an allen Gegnern vor Euch (10 m), 60 % Verlangsamung für 6 Sek.") },
    AbilityDef { cost: 10.0, coef: 0.9, radius: 8.0, target: TargetMode::AroundSelf, ..ab(Ab::ArcaneExplosion, "Arkane Explosion", Class::Mage, 25, School::Arcane, Glyph::Burst,
        "Talent (Arkan). Sofort: eine Welle reiner Magie, {dmg} Arkanschaden an allen Gegnern im Umkreis von 8 m.") },
    AbilityDef { cost: 30.0, cooldown: 8.0, range: 36.0, coef: 2.4, ..ab(Ab::PiercingShot, "Durchbohrender Schuss", Class::Ranger, 25, School::Physical, Glyph::Arrow,
        "Talent (Kimme). Ein Pfeil, der alles auf seiner Bahn durchschlägt: {dmg} Schaden an jedem Gegner in einer Linie von 36 m.") },
    AbilityDef { cooldown: 60.0, gcd: false, duration: 10.0, target: TargetMode::Caster, ..ab(Ab::BestialWrath, "Wilder Zorn", Class::Ranger, 25, School::Nature, Glyph::Paw,
        "Talent (Rudel). Ihr und Euer Geisterwolf gehen in Raserei: +30 % Schaden und +20 % Tempo für 10 Sek.") },
    AbilityDef { cost: 25.0, cooldown: 15.0, range: SPELL_RANGE, coef: 1.7, coef2: 0.6, radius: 6.0, duration: 6.0, target: TargetMode::Ground, ..ab(Ab::ExplosiveTrap, "Sprengfalle", Class::Ranger, 25, School::Fire, Glyph::Burst,
        "Talent (Wildnis). Wirft eine Falle, die aufflammt: {dmg} Feuerschaden im Umkreis von 6 m, dann {dot} über 6 Sek.") },
    AbilityDef { cost: 10.0, cast: 2.0, cooldown: 8.0, range: SPELL_RANGE, coef: 2.6, ..ab(Ab::LavaBurst, "Lavaeruption", Class::Shaman, 25, School::Fire, Glyph::Meteor,
        "Talent (Elementar). Glühende Lava: {dmg} Feuerschaden; gegen ein Ziel mit Flammenschock immer ein kritischer Treffer.") },
    AbilityDef { cost: 8.0, cooldown: 7.0, range: MELEE_RANGE, coef: 2.0, ..ab(Ab::Stormstrike, "Sturmschlag", Class::Shaman, 25, School::Nature, Glyph::Swords,
        "Talent (Verstärkung). Zwei Schläge voller Blitze: zusammen {dmg} Naturschaden.") },
    AbilityDef { cost: 8.0, cooldown: 6.0, coef: 0.7, coef2: 1.0, duration: 12.0, target: TargetMode::Caster, ..ab(Ab::Riptide, "Springflut", Class::Shaman, 25, School::Nature, Glyph::Drop,
        "Talent (Wiederherstellung). Sofort: heilt Euch um {heal} und weitere {dot} über 12 Sek.") },
    AbilityDef { cost: 9.0, cooldown: 8.0, range: SPELL_RANGE, coef: 2.4, ..ab(Ab::Starsurge, "Sternensog", Class::Druid, 25, School::Arcane, Glyph::Star,
        "Talent (Gleichgewicht). Sofort: ein Sog aus Sternenlicht, {dmg} Arkanschaden.") },
    AbilityDef { cooldown: 8.0, range: MELEE_RANGE, coef: 3.0, ..ab(Ab::FerociousBite, "Wilder Biss", Class::Druid, 25, School::Physical, Glyph::Paw,
        "Talent (Wildheit). Wolfsgestalt: ein reißender Biss für {dmg} Schaden; gegen Ziele unter 25 % Gesundheit doppelt.") },
    AbilityDef { cost: 12.0, cooldown: 10.0, coef: 0.4, duration: 7.0, radius: 30.0, target: TargetMode::Caster, ..ab(Ab::WildGrowth, "Wildwuchs", Class::Druid, 25, School::Nature, Glyph::Leaf,
        "Talent (Wiederherstellung). Heilt Euch und alle Gefährten im Umkreis von 30 m über 7 Sek. um je {heal}.") },
    AbilityDef { cost: 10.0, cooldown: 10.0, coef: 1.1, radius: 8.0, target: TargetMode::AroundSelf, ..ab(Ab::SoulHarvest, "Seelenernte", Class::Necromancer, 25, School::Shadow, Glyph::Skull,
        "Talent (Seuche). Reißt den Gegnern um Euch die Seele aus dem Leib: {dmg} Schattenschaden, und jeder Getroffene heilt Euch um 5 %.") },
    AbilityDef { cooldown: 90.0, gcd: false, duration: 15.0, coef: 0.25, target: TargetMode::Caster, ..ab(Ab::ArmyOfTheDead, "Armee der Toten", Class::Necromancer, 25, School::Shadow, Glyph::Bone,
        "Talent (Beschwörung). Fünf Skelette brechen aus dem Boden und kämpfen 15 Sek. lang für Euch.") },
    AbilityDef { cooldown: 8.0, coef: 1.6, radius: 7.0, target: TargetMode::AroundSelf, ..ab(Ab::BloodNova, "Blutnova", Class::Necromancer, 25, School::Physical, Glyph::Heart,
        "Talent (Blut). Kostet 8 % Eurer Gesundheit: Euer Blut bricht hervor, {dmg} Schaden an allen Gegnern im Umkreis von 7 m.") },
    // ---------------------------------------------------------------- the specialisations' (from level 30)
    // Krieger · Fechtmeister
    AbilityDef { cooldown: 15.0, gcd: false, duration: 4.0, coef: 1.2, target: TargetMode::Caster, ..ab(Ab::Riposte, "Gegenhaltung", Class::Warrior, 30, School::Physical, Glyph::Parry,
        "Fechtmeister. 4 Sek. lang erleidet Ihr 70 % weniger Schaden, und jeden Nahkampfhieb gegen Euch beantwortet Ihr mit einem Gegenstoß für {dmg} Schaden.") },
    AbilityDef { gain: 10.0, cooldown: 12.0, range: 16.0, coef: 2.2, radius: 2.5, ..ab(Ab::BladeRush, "Klingenlauf", Class::Warrior, 30, School::Physical, Glyph::Rush,
        "Fechtmeister. Ihr stürmt durch Euer Ziel hindurch (bis 16 m) und schneidet jeden Gegner auf Eurem Weg für {dmg} Schaden. Erzeugt 10 Wut.") },
    AbilityDef { cost: 30.0, channel: 2.0, cooldown: 30.0, range: MELEE_RANGE, coef: 0.7, ..ab(Ab::HundredCuts, "Hundert Schnitte", Class::Warrior, 30, School::Physical, Glyph::Cuts,
        "Fechtmeister. Kanalisiert 2 Sek. lang sechs blitzschnelle Schnitte gegen das Ziel, je {dmg} Schaden; der letzte trifft immer kritisch.") },
    // Krieger · Eisenwall
    AbilityDef { gain: 20.0, cooldown: 20.0, duration: 6.0, radius: 10.0, target: TargetMode::AroundSelf, ..ab(Ab::IronCall, "Eiserner Ruf", Class::Warrior, 30, School::Holy, Glyph::Horn,
        "Eisenwall. Ein Ruf, der durch Mark und Bein geht: alle Gegner im Umkreis von 10 m greifen 6 Sek. lang nur Euch an, und je Gegner erleidet Ihr so lange 5 % weniger Schaden (höchstens 25 %). Erzeugt 20 Wut.") },
    AbilityDef { cost: 10.0, cooldown: 8.0, range: 25.0, coef: 1.3, radius: 10.0, ..ab(Ab::ShieldThrow, "Schildwurf", Class::Warrior, 30, School::Physical, Glyph::ShieldThrow,
        "Eisenwall. Schleudert Euren Schild: er trifft das Ziel und springt auf bis zu 2 weitere Gegner im Umkreis von 10 m, je {dmg} Schaden. Unterbricht Zauber.") },
    AbilityDef { cooldown: 120.0, gcd: false, duration: 10.0, target: TargetMode::Caster, ..ab(Ab::IronBastion, "Eiserne Bastion", Class::Warrior, 30, School::Holy, Glyph::Tower,
        "Eisenwall. Ihr werdet zur Festung: 10 Sek. lang 40 % weniger erlittener Schaden, weder Betäubung noch Festhalten, und 25 % des erlittenen Schadens fallen auf den Angreifer zurück.") },
    // Magier · Sternenschmied
    AbilityDef { cost: 12.0, cast: 1.5, cooldown: 8.0, range: SPELL_RANGE, coef: 1.0, radius: 4.5, target: TargetMode::Ground, ..ab(Ab::StarShards, "Sternsplitter", Class::Mage, 30, School::Arcane, Glyph::Stars,
        "Sternenschmied. Drei Sterne stürzen nacheinander auf den Zielort: je {dmg} Arkanschaden an allen Gegnern im Umkreis von 4,5 m.") },
    AbilityDef { cost: 10.0, channel: 3.0, cooldown: 12.0, range: SPELL_RANGE, coef: 0.55, radius: 2.5, ..ab(Ab::StarBeam, "Sternenstrahl", Class::Mage, 30, School::Arcane, Glyph::Beam,
        "Sternenschmied. Kanalisiert 3 Sek. lang einen Strahl aus Sternenlicht, der dem Ziel folgt: sechsmal {dmg} Arkanschaden, und die Hälfte davon an Gegnern im Umkreis von 2,5 m um es.") },
    AbilityDef { cost: 20.0, cooldown: 60.0, range: SPELL_RANGE, coef: 3.2, radius: 10.0, duration: 2.0, target: TargetMode::Ground, ..ab(Ab::BlackStar, "Schwarzer Stern", Class::Mage, 30, School::Arcane, Glyph::Vortex,
        "Sternenschmied. Ein schwarzer Stern entsteht am Zielort und zieht 2 Sek. lang alle Gegner im Umkreis von 10 m zu sich heran; dann fällt er in sich zusammen: {dmg} Arkanschaden an allen, die er hält.") },
    // Magier · Zeitwirker
    AbilityDef { cost: 5.0, cooldown: 30.0, gcd: false, duration: 4.0, target: TargetMode::Caster, ..ab(Ab::TimeLeap, "Zeitsprung", Class::Mage, 30, School::Arcane, Glyph::Hourglass,
        "Zeitwirker. Ihr springt 4 Sek. in Eurer Zeit zurück: an den Ort, an dem Ihr wart, mit dem Leben und Mana von damals, wo es mehr war. Danach 4 Sek. lang 20 % Tempo.") },
    AbilityDef { cost: 8.0, cooldown: 20.0, range: SPELL_RANGE, coef: 0.8, duration: 4.0, ..ab(Ab::Stasis, "Zeitfessel", Class::Mage, 30, School::Arcane, Glyph::Shackle,
        "Zeitwirker. Hält das Ziel 4 Sek. lang in der Zeit fest (betäubt). Löst sich die Fessel, trifft es auf einmal {dmg} Arkanschaden und die Hälfte allen Schadens, den es währenddessen erlitten hat.") },
    AbilityDef { cost: 15.0, cooldown: 90.0, coef: 1.6, radius: 12.0, duration: 6.0, target: TargetMode::AroundSelf, ..ab(Ab::TimeRift, "Zeitriss", Class::Mage, 30, School::Arcane, Glyph::Clock,
        "Zeitwirker. Die Zeit um Euch reißt auf: {dmg} Arkanschaden an allen Gegnern im Umkreis von 12 m, die 6 Sek. lang um 70 % verlangsamt sind. Ihr erhaltet so lange 30 % Tempo, und Zeitsprung ist sofort wieder bereit.") },
    // Waldläufer · Tierbändiger
    AbilityDef { cost: 15.0, cooldown: 10.0, gcd: false, range: SPELL_RANGE, coef: 1.4, duration: 2.0, ..ab(Ab::CommandRend, "Befehl: Reißen", Class::Ranger, 30, School::Nature, Glyph::Fang,
        "Tierbändiger. Euer Geisterwolf springt das Ziel an: {dmg} Naturschaden und 2 Sek. Betäubung. Ist kein Wolf an Eurer Seite, ruft der Befehl ihn herbei.") },
    AbilityDef { cost: 20.0, cast: 1.5, cooldown: 45.0, coef: 0.5, duration: 25.0, target: TargetMode::Caster, ..ab(Ab::SpiritBear, "Geisterbär", Class::Ranger, 30, School::Nature, Glyph::Bear,
        "Tierbändiger. Ruft für 25 Sek. einen Geisterbären herbei, der die Gegner auf sich zieht und mit seinen Pranken je {dmg} Schaden austeilt.") },
    AbilityDef { cost: 30.0, cooldown: 60.0, range: SPELL_RANGE, coef: 0.9, radius: 3.0, ..ab(Ab::SpiritHerd, "Geisterherde", Class::Ranger, 30, School::Nature, Glyph::Antlers,
        "Tierbändiger. Eine Herde geisterhafter Hirsche bricht hinter Euch hervor und stürmt 30 m weit auf das Ziel zu: dreimal {dmg} Naturschaden an jedem Gegner auf ihrem Weg, der dabei zurückgeworfen wird.") },
    // Waldläufer · Schattenschütze
    AbilityDef { cost: 10.0, cooldown: 6.0, range: 35.0, duration: 15.0, ..ab(Ab::DeathMark, "Todesmal", Class::Ranger, 30, School::Shadow, Glyph::Target,
        "Schattenschütze. Zeichnet das Ziel 15 Sek. lang: es erleidet 15 % mehr Schaden, und stirbt es, erhaltet Ihr 30 Fokus zurück.") },
    AbilityDef { cost: 25.0, cooldown: 10.0, range: 35.0, coef: 2.0, ..ab(Ab::ShadowArrow, "Schattenpfeil", Class::Ranger, 30, School::Shadow, Glyph::TwinArrow,
        "Schattenschütze. Ein Pfeil aus Schatten: {dmg} Schattenschaden, und 1 Sek. später trifft sein Echo das Ziel noch einmal mit halber Wucht – ein gezeichnetes mit voller.") },
    AbilityDef { cooldown: 90.0, gcd: false, duration: 8.0, target: TargetMode::Caster, ..ab(Ab::Nightfall, "Nachtfall", Class::Ranger, 30, School::Shadow, Glyph::Moon,
        "Schattenschütze. Die Nacht hüllt Euch ein: 8 Sek. lang +40 % kritische Trefferchance und +25 % Bewegungstempo, und alle Gegner verlieren Euch aus den Augen.") },
    // Schamane · Sturmherold
    AbilityDef { cost: 10.0, cooldown: 20.0, coef: 0.55, duration: 20.0, radius: 18.0, target: TargetMode::Caster, ..ab(Ab::StormTotem, "Sturmtotem", Class::Shaman, 30, School::Nature, Glyph::Totem,
        "Sturmherold. Stellt ein Sturmtotem auf, das 20 Sek. lang alle 2 Sek. einen Blitz entfesselt, der zwischen bis zu 4 Gegnern im Umkreis von 18 m springt: {dmg} Naturschaden, jeder Sprung 15 % weniger.") },
    AbilityDef { cost: 10.0, cast: 1.5, cooldown: 8.0, range: SPELL_RANGE, coef: 1.9, radius: 5.0, ..ab(Ab::BallLightning, "Kugelblitz", Class::Shaman, 30, School::Nature, Glyph::Orb,
        "Sturmherold. Eine Kugel aus Blitzen treibt zum Ziel und versengt unterwegs jeden nahen Gegner mit Funken; am Ziel entlädt sie sich: {dmg} Naturschaden an allen Gegnern im Umkreis von 5 m.") },
    AbilityDef { cooldown: 90.0, gcd: false, coef: 0.8, duration: 12.0, radius: 15.0, target: TargetMode::Caster, ..ab(Ab::ThunderCrown, "Gewitterkrone", Class::Shaman, 30, School::Nature, Glyph::Cloud,
        "Sturmherold. Ein Gewitter krönt Euch 12 Sek. lang: jede Sekunde schlägt ein Blitz in einen Gegner im Umkreis von 15 m ({dmg} Naturschaden), und Ihr erhaltet 25 % Tempo.") },
    // Schamane · Ahnensprecher
    AbilityDef { cost: 15.0, cast: 1.5, cooldown: 40.0, coef: 0.16, duration: 20.0, target: TargetMode::Caster, ..ab(Ab::AncestorSpirit, "Ahnengeist", Class::Shaman, 30, School::Holy, Glyph::Spirit,
        "Ahnensprecher. Ruft für 20 Sek. den Geist eines Ahnen an Eure Seite: er kämpft mit Euch und heilt alle 2 Sek. Euch und Eure Gefährten um {heal}.") },
    AbilityDef { cost: 10.0, cooldown: 25.0, coef: 0.2, duration: 10.0, radius: 8.0, target: TargetMode::Caster, ..ab(Ab::AncestralWard, "Ahnenschild", Class::Shaman, 30, School::Holy, Glyph::Ward,
        "Ahnensprecher. Ein Schild der Ahnen fängt 10 Sek. lang bis zu 20 % Eurer maximalen Gesundheit an Schaden auf. Bricht oder vergeht er, entlädt er sich: Heiligschaden in Höhe des Aufgefangenen an allen Gegnern im Umkreis von 8 m, und was übrig war, heilt Euch.") },
    AbilityDef { cost: 20.0, cooldown: 90.0, coef: 1.0, duration: 6.0, radius: 30.0, target: TargetMode::Caster, ..ab(Ab::AncestralTide, "Flut der Ahnen", Class::Shaman, 30, School::Holy, Glyph::Wave,
        "Ahnensprecher. Eine Flut aus Ahnengeistern heilt Euch und alle Gefährten im Umkreis von 30 m sofort um {heal}, nimmt Euch alle schädlichen Wirkungen, und Ihr erleidet 6 Sek. lang 30 % weniger Schaden.") },
    // Druide · Blütenhüter
    AbilityDef { cost: 12.0, cooldown: 20.0, coef: 0.14, duration: 12.0, radius: 8.0, target: TargetMode::Caster, ..ab(Ab::BloomGrove, "Blütenhain", Class::Druid, 30, School::Nature, Glyph::Tree,
        "Blütenhüter. Um Euch erblüht für 12 Sek. ein Hain im Umkreis von 8 m: Ihr und Eure Gefährten darin werden alle 2 Sek. um {heal} geheilt, Gegner darin sind um 30 % verlangsamt. Verlässt Eure Tiergestalt.") },
    AbilityDef { cost: 8.0, cooldown: 15.0, coef: 1.1, duration: 6.0, target: TargetMode::Caster, ..ab(Ab::Lifebloom, "Lebensblüte", Class::Druid, 30, School::Nature, Glyph::Flower,
        "Blütenhüter. Eine Blüte öffnet sich auf Euch: nach 6 Sek. – oder sobald Eure Gesundheit unter 35 % fällt – erblüht sie und heilt Euch um {heal}. Verlässt Eure Tiergestalt.") },
    AbilityDef { cost: 18.0, cooldown: 60.0, range: SPELL_RANGE, coef: 1.5, radius: 10.0, duration: 4.0, target: TargetMode::Ground, ..ab(Ab::GroveAwakening, "Erwachen des Hains", Class::Druid, 30, School::Nature, Glyph::Sprout,
        "Blütenhüter. Der Wald erwacht am Zielort: Wurzeln brechen im Umkreis von 10 m hervor, {dmg} Naturschaden an allen Gegnern, die 4 Sek. lang festgehalten werden; zugleich heilt der Wald Euch und Eure Gefährten um {heal}.") },
    // Druide · Wilde Bestie
    AbilityDef { cooldown: 20.0, duration: 8.0, radius: 10.0, target: TargetMode::AroundSelf, ..ab(Ab::PrimalRoar, "Urgebrüll", Class::Druid, 30, School::Physical, Glyph::Roar,
        "Wilde Bestie · Bärengestalt: Ein urgewaltiges Brüllen – alle Gegner im Umkreis von 10 m greifen 8 Sek. lang nur Euch an und verursachen so lange 20 % weniger Schaden.") },
    AbilityDef { range: 25.0, cooldown: 12.0, coef: 1.4, coef2: 0.8, duration: 8.0, ..ab(Ab::Pounce, "Raubsprung", Class::Druid, 30, School::Physical, Glyph::Claw,
        "Wilde Bestie · Wolfsgestalt: Ihr springt das Ziel an (bis 25 m): {dmg} Schaden, und es blutet 8 Sek. lang für {dot}; blutet es schon, ist es 2 Sek. betäubt.") },
    AbilityDef { cooldown: 90.0, gcd: false, coef: 0.4, duration: 20.0, target: TargetMode::Caster, ..ab(Ab::PackCall, "Rudelruf", Class::Druid, 30, School::Physical, Glyph::Howl,
        "Wilde Bestie · Wolfsgestalt: Euer Heulen ruft zwei Geisterwölfe, die 20 Sek. lang mit Euch jagen und je Biss {dmg} Schaden austeilen; Ihr erhaltet so lange 20 % Tempo.") },
    // Totenbeschwörer · Knochenfürst
    AbilityDef { cost: 12.0, cooldown: 20.0, range: 25.0, coef: 0.6, radius: 5.0, duration: 8.0, target: TargetMode::Ground, ..ab(Ab::BoneWall, "Knochenwall", Class::Necromancer, 30, School::Physical, Glyph::Spikes,
        "Knochenfürst. Eine 10 m breite Mauer aus Knochen bricht am Zielort hervor und steht 8 Sek.: Gegner an ihr werden festgehalten und erleiden jede Sekunde {dmg} Schaden.") },
    AbilityDef { cost: 10.0, cooldown: 25.0, coef: 0.45, radius: 5.0, duration: 8.0, target: TargetMode::AroundSelf, ..ab(Ab::BoneStorm, "Knochensturm", Class::Necromancer, 30, School::Shadow, Glyph::Orbit,
        "Knochenfürst. Knochensplitter wirbeln 8 Sek. lang um Euch: jede Sekunde {dmg} Schattenschaden an allen Gegnern im Umkreis von 5 m, und jeder Treffer stärkt einen Schild um Euch um 1 % Eurer max. Gesundheit (höchstens 20 %).") },
    AbilityDef { cost: 15.0, cooldown: 60.0, coef: 1.4, radius: 8.0, duration: 3.0, target: TargetMode::AroundSelf, ..ab(Ab::SoulCage, "Seelenkäfig", Class::Necromancer, 30, School::Shadow, Glyph::Cage,
        "Knochenfürst. Käfige aus Knochen schließen jeden Gegner im Umkreis von 8 m ein: {dmg} Schattenschaden und 3 Sek. Betäubung; für jeden Gefangenen erhaltet Ihr einen Schild von 6 % Eurer max. Gesundheit.") },
    // Totenbeschwörer · Pestsäer
    AbilityDef { cost: 8.0, range: SPELL_RANGE, coef: 1.6, duration: 12.0, radius: 10.0, ..ab(Ab::PlagueSeed, "Seuchenkeim", Class::Necromancer, 30, School::Nature, Glyph::Spore,
        "Pestsäer. Sofort: ein Seuchenkeim nistet sich im Ziel ein, {dmg} Naturschaden über 12 Sek. Stirbt es, springt der Keim auf bis zu 2 Gegner im Umkreis von 10 m über.") },
    AbilityDef { cost: 12.0, cooldown: 12.0, coef: 0.8, radius: 30.0, target: TargetMode::AroundSelf, ..ab(Ab::PlagueBurst, "Pestausbruch", Class::Necromancer, 30, School::Nature, Glyph::Boil,
        "Pestsäer. Alle Eure Seuchen und Flüche auf Gegnern im Umkreis von 30 m brechen auf: jeder erleidet sofort {dmg} Naturschaden und dazu 60 % dessen, was sie ihm noch angetan hätten.") },
    AbilityDef { cost: 20.0, cooldown: 90.0, radius: 40.0, duration: 10.0, target: TargetMode::AroundSelf, ..ab(Ab::GreatPlague, "Große Seuche", Class::Necromancer, 30, School::Nature, Glyph::Plague,
        "Pestsäer. Die Große Seuche: jede Eurer Wirkungen, die über Zeit Schaden verursacht, springt auf alle Gegner im Umkreis von 40 m über (wer noch keine trägt, erhält einen Seuchenkeim), und 10 Sek. lang wirken sie doppelt so schnell.") },
    // ---------------------------------------------------------------- the classes' last two (levels 42 and 47)
    // Krieger
    AbilityDef { cost: 15.0, cooldown: 20.0, coef: 1.4, radius: 10.0, duration: 2.0, target: TargetMode::AroundSelf, ..ab(Ab::Shockwave, "Schockwelle", Class::Warrior, 42, School::Physical, Glyph::Quake,
        "Ihr stoßt die Klinge in den Boden, und eine Welle aus Fels bricht nach vorn: {dmg} Schaden an allen Gegnern bis 10 m vor Euch, die 2 Sek. lang betäubt sind.") },
    AbilityDef { gain: 30.0, cooldown: 90.0, gcd: false, duration: 15.0, radius: 10.0, target: TargetMode::Caster, ..ab(Ab::WarBanner, "Kriegsbanner", Class::Warrior, 47, School::Fire, Glyph::Banner,
        "Ihr rammt ein Kriegsbanner in den Boden, das 15 Sek. lang steht: Ihr und Eure Gefährten im Umkreis von 10 m verursacht 15 % mehr Schaden und erleidet 10 % weniger. Erzeugt 30 Wut.") },
    // Magier
    AbilityDef { cost: 12.0, cooldown: 15.0, range: SPELL_RANGE, coef: 0.6, radius: 6.0, duration: 6.0, target: TargetMode::Ground, ..ab(Ab::FrostOrb, "Frostsphäre", Class::Mage, 42, School::Frost, Glyph::Snowflake,
        "Eine Kugel aus Eis rollt 6 Sek. lang langsam über den Zielort hinweg: jede Sekunde {dmg} Frostschaden an allen Gegnern im Umkreis von 6 m um sie, die um 40 % verlangsamt werden.") },
    AbilityDef { cost: 16.0, cast: 1.5, cooldown: 30.0, range: SPELL_RANGE, coef: 0.7, radius: 7.0, duration: 8.0, target: TargetMode::Ground, ..ab(Ab::FlameWall, "Flammenwand", Class::Mage, 47, School::Fire, Glyph::Flame,
        "Eine 14 m breite Wand aus Flammen schießt am Zielort empor und brennt 8 Sek. lang: jeder Gegner an ihr erleidet jede Sekunde {dmg} Feuerschaden und wird von ihr zurückgeworfen.") },
    // Waldläufer
    AbilityDef { cost: 30.0, channel: 2.0, cooldown: 12.0, range: SPELL_RANGE, coef: 0.4, radius: 8.0, ..ab(Ab::Barrage, "Sperrfeuer", Class::Ranger, 42, School::Physical, Glyph::Arrows,
        "Kanalisiert 2 Sek. lang ein Sperrfeuer: acht Pfeile auf das Ziel und die Gegner im Umkreis von 8 m um es, je {dmg} Schaden.") },
    AbilityDef { cost: 20.0, cooldown: 45.0, range: 35.0, coef: 0.9, duration: 8.0, ..ab(Ab::FalconStrike, "Sturzfalke", Class::Ranger, 47, School::Nature, Glyph::Falcon,
        "Ein Falke aus Geisterlicht stößt 8 Sek. lang immer wieder auf das Ziel herab: fünf Stöße, je {dmg} Naturschaden, und jeder verlangsamt es 2 Sek. lang um 30 %.") },
    // Schamane
    AbilityDef { cost: 18.0, cast: 1.5, cooldown: 30.0, range: SPELL_RANGE, coef: 0.5, radius: 8.0, duration: 6.0, target: TargetMode::Ground, ..ab(Ab::Earthquake, "Erdbeben", Class::Shaman, 42, School::Nature, Glyph::Quake,
        "Die Erde bebt 6 Sek. lang am Zielort: jede Sekunde {dmg} Naturschaden an allen Gegnern im Umkreis von 8 m, die um 50 % verlangsamt sind und dann und wann 1 Sek. lang taumeln (betäubt).") },
    AbilityDef { cost: 12.0, cooldown: 60.0, coef: 0.8, radius: 10.0, duration: 15.0, target: TargetMode::Caster, ..ab(Ab::StoneTotem, "Steinwacht-Totem", Class::Shaman, 47, School::Nature, Glyph::Rune,
        "Ein Totem aus Fels bricht aus dem Boden: {dmg} Naturschaden an allen Gegnern im Umkreis von 10 m, die zurückgeworfen werden. 15 Sek. lang erleiden Ihr und Eure Gefährten nahe dem Totem 25 % weniger Schaden.") },
    // Druide
    AbilityDef { cost: 10.0, cooldown: 20.0, coef: 1.2, radius: 10.0, duration: 4.0, target: TargetMode::AroundSelf, ..ab(Ab::Typhoon, "Taifun", Class::Druid, 42, School::Nature, Glyph::Swirl,
        "Ein Wirbel aus Wind bricht vor Euch los: {dmg} Naturschaden an allen Gegnern bis 10 m vor Euch, die weit zurückgeworfen und 4 Sek. lang um 50 % verlangsamt werden.") },
    AbilityDef { cost: 20.0, channel: 4.0, cooldown: 90.0, coef: 0.5, radius: 30.0, target: TargetMode::Caster, ..ab(Ab::Tranquility, "Gelassenheit", Class::Druid, 47, School::Nature, Glyph::Leaf,
        "Kanalisiert 4 Sek. lang den Frieden des Waldes: jede Sekunde werden Ihr und alle Gefährten im Umkreis von 30 m um {heal} geheilt.") },
    // Totenbeschwörer
    AbilityDef { cost: 8.0, cooldown: 20.0, range: SPELL_RANGE, coef: 1.0, duration: 4.0, ..ab(Ab::DeathGrip, "Todesgriff", Class::Necromancer, 42, School::Shadow, Glyph::Hands,
        "Eine Hand aus Schatten packt das Ziel und reißt es zu Euch: {dmg} Schattenschaden, und es ist 4 Sek. lang um 50 % verlangsamt. Unterbricht Zauber.") },
    AbilityDef { cooldown: 120.0, gcd: false, duration: 20.0, target: TargetMode::Caster, ..ab(Ab::LichForm, "Lichgestalt", Class::Necromancer, 47, School::Frost, Glyph::Lich,
        "Ihr werft Euer sterbliches Fleisch ab: 20 Sek. lang verursacht Ihr 20 % mehr Schaden und erleidet 10 % weniger, und ein Zehntel allen Schadens, den Ihr austeilt, heilt Euch.") },
    // ---------------------------------------------------------------- the third ways (from level 30)
    // Krieger · Sturmbrecher
    AbilityDef { cost: 20.0, cooldown: 6.0, range: MELEE_RANGE, coef: 1.6, ..ab(Ab::RageBlow, "Zornesschlag", Class::Warrior, 30, School::Physical, Glyph::Axe,
        "Sturmbrecher. Ein wuchtiger Hieb, der all Eure Wut verbraucht (mindestens 20): {dmg} Schaden, und 1,5 % mehr für jeden weiteren Punkt Wut.") },
    AbilityDef { gain: 25.0, cooldown: 45.0, gcd: false, duration: 10.0, target: TargetMode::Caster, ..ab(Ab::BerserkerRage, "Berserkerwut", Class::Warrior, 30, School::Fire, Glyph::Rage,
        "Sturmbrecher. Ihr verfallt in Raserei: 10 Sek. lang +25 % Tempo und +15 % kritische Trefferchance, doch Ihr erleidet 10 % mehr Schaden. Löst Betäubung und Festhalten und erzeugt 25 Wut.") },
    AbilityDef { cost: 30.0, cooldown: 60.0, coef: 0.5, radius: 6.0, duration: 4.0, target: TargetMode::AroundSelf, ..ab(Ab::UnleashedStorm, "Entfesselter Sturm", Class::Warrior, 30, School::Physical, Glyph::Tornado,
        "Sturmbrecher. Ihr werdet zum Wirbelsturm: 4 Sek. lang trefft Ihr jede halbe Sekunde alle Gegner im Umkreis von 6 m für {dmg} Schaden und zieht sie zu Euch heran; so lange bewegt Ihr Euch 30 % schneller.") },
    // Magier · Astralweber
    AbilityDef { cost: 8.0, cast: 1.5, range: SPELL_RANGE, coef: 1.4, radius: 8.0, ..ab(Ab::VoidBolt, "Leerenblitz", Class::Mage, 30, School::Shadow, Glyph::Void,
        "Astralweber. Ein Blitz aus der Leere: {dmg} Schattenschaden; dann springt er auf einen weiteren Gegner im Umkreis von 8 m über und trifft ihn mit halber Wucht.") },
    AbilityDef { cost: 12.0, cooldown: 20.0, range: SPELL_RANGE, coef: 0.8, radius: 8.0, duration: 8.0, target: TargetMode::Ground, ..ab(Ab::AstralWeb, "Astralnetz", Class::Mage, 30, School::Arcane, Glyph::Weave,
        "Astralweber. Fäden aus Sternenlicht verweben alle Gegner im Umkreis von 8 m um den Zielort 8 Sek. lang: {dmg} Arkanschaden, sie sind um 30 % verlangsamt, und 30 % allen Schadens, den einer von ihnen durch Euch erleidet, erleiden auch die anderen.") },
    AbilityDef { cooldown: 90.0, gcd: false, duration: 12.0, target: TargetMode::Caster, ..ab(Ab::AstralAscension, "Astrale Entrückung", Class::Mage, 30, School::Shadow, Glyph::Ascend,
        "Astralweber. Ihr tretet halb aus dieser Welt: 12 Sek. lang +20 % Tempo, und jeder Eurer Zauber, der ein Ziel trifft, schickt ein Echo aus der Leere hinterher, das es 1 Sek. später noch einmal mit 30 % der Wucht trifft.") },
    // Waldläufer · Fallensteller
    AbilityDef { cost: 15.0, cooldown: 8.0, range: SPELL_RANGE, coef: 1.2, coef2: 0.8, radius: 3.0, duration: 6.0, target: TargetMode::Ground, ..ab(Ab::SpikeTrap, "Stachelfalle", Class::Ranger, 30, School::Physical, Glyph::Caltrop,
        "Fallensteller. Werft eine Stachelfalle an den Zielort; tritt ein Gegner hinein, schnappt sie zu: {dmg} Schaden an allen Gegnern im Umkreis von 3 m, die 6 Sek. lang für {dot} bluten. Bis zu drei Fallen liegen eine halbe Minute lang bereit.") },
    AbilityDef { cost: 20.0, cooldown: 20.0, range: SPELL_RANGE, coef: 0.8, radius: 6.0, duration: 3.0, target: TargetMode::Ground, ..ab(Ab::FrostTrap, "Frostfalle", Class::Ranger, 30, School::Frost, Glyph::IceTrap,
        "Fallensteller. Werft eine Frostfalle an den Zielort; tritt ein Gegner hinein, bricht sie auf: {dmg} Frostschaden an allen Gegnern im Umkreis von 6 m, die 3 Sek. lang eingefroren (betäubt) und danach noch eine Weile verlangsamt sind.") },
    AbilityDef { cost: 30.0, cooldown: 60.0, range: SPELL_RANGE, coef: 1.4, radius: 8.0, target: TargetMode::Ground, ..ab(Ab::Minefield, "Minenfeld", Class::Ranger, 30, School::Fire, Glyph::Mine,
        "Fallensteller. Sechs Minen fliegen in den Umkreis von 8 m um den Zielort und liegen dort bereit; tritt ein Gegner auf eine, explodiert sie: {dmg} Feuerschaden an allen Gegnern nahe der Mine, die zurückgeworfen werden.") },
    // Schamane · Geistwandler
    AbilityDef { cost: 15.0, cooldown: 30.0, coef: 0.45, duration: 15.0, target: TargetMode::Caster, ..ab(Ab::FeralSpirits, "Geisterwölfe", Class::Shaman, 30, School::Frost, Glyph::WolfSpirit,
        "Geistwandler. Zwei Geisterwölfe treten aus der Geisterwelt an Eure Seite und jagen 15 Sek. lang mit Euch; jeder ihrer Bisse {dmg} Schaden.") },
    AbilityDef { cost: 10.0, cooldown: 30.0, gcd: false, coef: 1.2, radius: 6.0, duration: 3.0, target: TargetMode::Caster, ..ab(Ab::SpiritWalk, "Geisterwandel", Class::Shaman, 30, School::Frost, Glyph::Veil,
        "Geistwandler. Ihr tretet 3 Sek. lang in die Geisterwelt: kein Schaden erreicht Euch, Ihr bewegt Euch 40 % schneller, und die Gegner verlieren Euch aus den Augen. Kehrt Ihr zurück, bricht ein Sturm aus Geistern los: {dmg} Frostschaden an allen Gegnern im Umkreis von 6 m.") },
    AbilityDef { cost: 20.0, cooldown: 90.0, coef: 0.9, radius: 10.0, duration: 20.0, target: TargetMode::Caster, ..ab(Ab::SpiritAlpha, "Leitwolf der Geister", Class::Shaman, 30, School::Frost, Glyph::Alpha,
        "Geistwandler. Ein riesiger Leitwolf der Geister erscheint mit einem Heulen, das alle Gegner im Umkreis von 10 m 2 Sek. lang erstarren lässt (betäubt), und jagt 20 Sek. lang mit Euch: jeder seiner Bisse {dmg} Schaden.") },
    // Druide · Sternenhüter
    AbilityDef { cost: 9.0, cooldown: 6.0, range: SPELL_RANGE, coef: 1.5, ..ab(Ab::MoonSickle, "Sichelmond", Class::Druid, 30, School::Arcane, Glyph::Crescent,
        "Sternenhüter. Sofort: eine Sichel aus Mondlicht fliegt durch das Ziel hindurch und weiter, 30 m weit, und trifft jeden Gegner auf ihrem Weg: {dmg} Arkanschaden.") },
    AbilityDef { cost: 14.0, cast: 1.5, cooldown: 20.0, range: SPELL_RANGE, coef: 0.45, radius: 5.0, duration: 8.0, target: TargetMode::Ground, ..ab(Ab::MoonWell, "Mondbrunnen", Class::Druid, 30, School::Arcane, Glyph::Well,
        "Sternenhüter. Ein Brunnen aus Mondlicht ergießt sich 8 Sek. lang auf den Zielort: jede Sekunde {dmg} Arkanschaden an allen Gegnern im Umkreis von 5 m, und Ihr und Eure Gefährten darin werden um 2 % ihrer maximalen Gesundheit geheilt.") },
    AbilityDef { cost: 20.0, cooldown: 60.0, coef: 0.7, radius: 20.0, duration: 8.0, target: TargetMode::Caster, ..ab(Ab::Starfall, "Sternenregen", Class::Druid, 30, School::Arcane, Glyph::Comet,
        "Sternenhüter. Der Himmel öffnet sich über Euch: 8 Sek. lang stürzt jede Sekunde ein Stern auf einen Gegner im Umkreis von 20 m, je {dmg} Arkanschaden an allen nahe seinem Einschlag.") },
    // Totenbeschwörer · Seelenschmied
    AbilityDef { cost: 8.0, cooldown: 6.0, range: SPELL_RANGE, coef: 1.3, ..ab(Ab::SoulRend, "Seelenriss", Class::Necromancer, 30, School::Shadow, Glyph::Shard,
        "Seelenschmied. Sofort: Ihr reißt dem Ziel einen Splitter seiner Seele heraus: {dmg} Schattenschaden, und Ihr erhaltet einen Seelensplitter (höchstens fünf).") },
    AbilityDef { cost: 6.0, range: SPELL_RANGE, coef: 1.1, radius: 10.0, ..ab(Ab::SoulBarrage, "Seelengeschoss", Class::Necromancer, 30, School::Shadow, Glyph::Souls,
        "Seelenschmied. Schleudert all Eure Seelensplitter auf das Ziel und die Gegner im Umkreis von 10 m um es: jeder trifft für {dmg} Schattenschaden und heilt Euch um 2 % Eurer maximalen Gesundheit.") },
    AbilityDef { cost: 18.0, cooldown: 60.0, range: SPELL_RANGE, coef: 0.6, radius: 8.0, duration: 10.0, target: TargetMode::Ground, ..ab(Ab::SoulForge, "Seelenschmiede", Class::Necromancer, 30, School::Shadow, Glyph::Anvil,
        "Seelenschmied. Eine Schmiede aus Seelenfeuer entsteht am Zielort und brennt 10 Sek.: jede Sekunde {dmg} Schattenschaden an allen Gegnern im Umkreis von 8 m, und jede zweite Sekunde schmiedet sie Euch einen Seelensplitter.") },

    // ---------------------------------------------------------------- the ascents (Aufstieg, level 40)
    // Krieger · Sonnenklinge
    AbilityDef { cost: 20.0, cooldown: 10.0, coef: 1.9, radius: 14.0, target: TargetMode::Caster, ..ab(Ab::RadiantLance, "Strahlenlanze", Class::Warrior, 40, School::Holy, Glyph::Beam,
        "Sonnenklinge. Sofort: Ihr fahrt als Lanze aus Licht 12 m weit nach vorn, auf Euer Ziel zu, durch alle Feinde hindurch: {dmg} Heiligschaden an jedem auf dem Weg.") },
    AbilityDef { cost: 25.0, cooldown: 24.0, range: 25.0, coef: 2.6, radius: 5.0, duration: 2.0, target: TargetMode::Ground, ..ab(Ab::Judgment, "Richtspruch", Class::Warrior, 40, School::Holy, Glyph::Ascend,
        "Sonnenklinge. Nach einem Herzschlag stürzt eine Säule aus Licht auf den Zielort: {dmg} Heiligschaden an allen Gegnern im Umkreis von 5 m, die 2 Sek. lang betäubt sind.") },
    AbilityDef { cost: 40.0, cooldown: 90.0, coef: 3.2, radius: 10.0, target: TargetMode::AroundSelf, ..ab(Ab::Supernova, "Supernova", Class::Warrior, 40, School::Holy, Glyph::Burst,
        "Sonnenklinge. Ihr sammelt das Licht einen Atemzug lang und brecht als Sonne auf: {dmg} Heiligschaden an allen Gegnern im Umkreis von 10 m, und jeder Getroffene heilt Euch um 3 % Eurer maximalen Gesundheit.") },
    // Krieger · Erdenbrecher
    AbilityDef { cost: 15.0, cooldown: 8.0, coef: 1.7, radius: 14.0, duration: 1.0, target: TargetMode::Caster, ..ab(Ab::EarthenSpires, "Erdspitzen", Class::Warrior, 40, School::Physical, Glyph::Spikes,
        "Erdenbrecher. Sofort: Spitzen aus Fels fahren in einer Linie 14 m weit vor Euch aus dem Boden, eine nach der anderen: {dmg} körperlicher Schaden an jedem Gegner auf dem Weg, der 1 Sek. lang betäubt ist.") },
    AbilityDef { cost: 25.0, cooldown: 24.0, range: 25.0, coef: 2.2, radius: 6.0, duration: 1.5, target: TargetMode::Ground, ..ab(Ab::Upheaval, "Aufbruch", Class::Warrior, 40, School::Physical, Glyph::Quake,
        "Erdenbrecher. Schollen aus Fels bäumen sich am Zielort auf: {dmg} körperlicher Schaden an allen Gegnern im Umkreis von 6 m, die 1,5 Sek. lang betäubt sind.") },
    AbilityDef { cost: 30.0, cooldown: 45.0, coef: 1.4, coef2: 2.1, radius: 18.0, duration: 6.0, target: TargetMode::Caster, ..ab(Ab::Fissure, "Glutspalte", Class::Warrior, 40, School::Fire, Glyph::Boil,
        "Erdenbrecher. Ihr treibt die Klinge in den Boden, und die Erde reißt 18 m weit vor Euch auf: {dmg} Feuerschaden an jedem Gegner auf ihr, und 6 Sek. lang blutet die Spalte Glut: {dot} Feuerschaden über die Zeit an jedem, der darauf steht.") },
    // Magier · Frostfürst
    AbilityDef { cost: 6.0, cast: 1.5, cooldown: 4.0, coef: 2.1, radius: 30.0, duration: 4.0, target: TargetMode::Caster, ..ab(Ab::FrostLance, "Eislanze", Class::Mage, 40, School::Frost, Glyph::Shard,
        "Frostfürst. Eine Lanze aus Eis fliegt 30 m weit auf Euer Ziel zu und durch es hindurch: {dmg} Frostschaden an jedem Gegner auf ihrem Weg, der 4 Sek. lang um 50 % verlangsamt ist.") },
    AbilityDef { cost: 12.0, cooldown: 20.0, range: SPELL_RANGE, coef: 1.6, radius: 6.0, duration: 3.0, target: TargetMode::Ground, ..ab(Ab::GlacialCrown, "Gletscherkrone", Class::Mage, 40, School::Frost, Glyph::Crown,
        "Frostfürst. Sofort: eine Krone aus Gletschereis wächst am Zielort aus dem Boden: {dmg} Frostschaden an allen Gegnern im Umkreis von 6 m, die 3 Sek. lang festgehalten sind.") },
    AbilityDef { cost: 20.0, cooldown: 90.0, coef: 3.0, radius: 12.0, duration: 3.0, target: TargetMode::AroundSelf, ..ab(Ab::AbsoluteZero, "Absoluter Nullpunkt", Class::Mage, 40, School::Frost, Glyph::IceTrap,
        "Frostfürst. Alles im Umkreis von 12 m um Euch erstarrt 3 Sek. lang zu Eis, dann zerspringt es: {dmg} Frostschaden an jedem Gegner darin.") },
    // Magier · Phönixrufer
    AbilityDef { cost: 7.0, cast: 1.5, cooldown: 6.0, coef: 2.0, coef2: 1.2, radius: 30.0, duration: 6.0, target: TargetMode::Caster, ..ab(Ab::Phoenix, "Phönix", Class::Mage, 40, School::Fire, Glyph::Feather,
        "Phönixrufer. Ein Vogel aus Feuer fliegt 30 m weit auf Euer Ziel zu und durch alle Feinde auf seinem Weg: {dmg} Feuerschaden, und jeder brennt danach: {dot} Feuerschaden über 6 Sek.") },
    AbilityDef { cost: 14.0, cooldown: 24.0, range: SPELL_RANGE, coef: 0.4, radius: 6.0, duration: 6.0, target: TargetMode::Ground, ..ab(Ab::FirePortal, "Glutportal", Class::Mage, 40, School::Fire, Glyph::Ring,
        "Phönixrufer. Sofort: ein Tor aus Feuer öffnet sich über dem Zielort und lässt 6 Sek. lang Glut regnen: jede halbe Sekunde {dmg} Feuerschaden an allen Gegnern im Umkreis von 6 m.") },
    AbilityDef { cost: 20.0, cooldown: 60.0, range: SPELL_RANGE, coef: 0.7, radius: 7.0, duration: 8.0, target: TargetMode::Ground, ..ab(Ab::FireTornado, "Flammenwirbel", Class::Mage, 40, School::Fire, Glyph::Tornado,
        "Phönixrufer. Sofort: ein Wirbel aus Feuer erhebt sich am Zielort und tobt 8 Sek.: er reißt alle Gegner im Umkreis von 7 m zu sich und verbrennt sie, jede Sekunde {dmg} Feuerschaden.") },
    // Waldläufer · Windläufer
    AbilityDef { cost: 25.0, cooldown: 8.0, coef: 1.8, radius: 20.0, target: TargetMode::Caster, ..ab(Ab::WindSlash, "Windschnitt", Class::Ranger, 40, School::Nature, Glyph::Swirl,
        "Windläufer. Sofort: eine Klinge aus Wind schneidet 20 m weit auf Euer Ziel zu: {dmg} Naturschaden an jedem Gegner auf ihrem Weg, die sie ein Stück zurückwirft.") },
    AbilityDef { cost: 35.0, cooldown: 30.0, range: SPELL_RANGE, coef: 0.8, radius: 4.0, duration: 6.0, target: TargetMode::Ground, ..ab(Ab::Cyclone, "Zyklon", Class::Ranger, 40, School::Nature, Glyph::Tornado,
        "Windläufer. Sofort: ein Wirbelsturm erhebt sich am Zielort und zieht 6 Sek. lang zum nächsten Feind: er reißt alle Gegner im Umkreis von 4 m mit sich, jede Sekunde {dmg} Naturschaden.") },
    AbilityDef { cost: 40.0, cooldown: 60.0, coef: 0.55, radius: 15.0, duration: 8.0, target: TargetMode::Caster, ..ab(Ab::DustDevils, "Staubteufel", Class::Ranger, 40, School::Physical, Glyph::Swirl,
        "Windläufer. Vier Wirbel aus Staub springen von Euch fort und jagen 8 Sek. lang die Gegner im Umkreis von 15 m: jeder trifft, wen er erreicht, jede Sekunde für {dmg} körperlichen Schaden.") },
    // Waldläufer · Donnerschütze
    AbilityDef { cost: 25.0, cooldown: 6.0, coef: 1.9, radius: 30.0, target: TargetMode::Caster, ..ab(Ab::StormLance, "Sturmlanze", Class::Ranger, 40, School::Nature, Glyph::Bolt,
        "Donnerschütze. Sofort: eine Lanze aus Blitz fährt 30 m weit auf Euer Ziel zu: {dmg} Naturschaden an jedem Gegner auf ihrem Weg.") },
    AbilityDef { cost: 30.0, cooldown: 25.0, range: SPELL_RANGE, coef: 0.45, radius: 5.0, duration: 4.0, target: TargetMode::Ground, ..ab(Ab::VoltaicSnare, "Voltschlinge", Class::Ranger, 40, School::Nature, Glyph::Web,
        "Donnerschütze. Sofort: eine Schlinge aus Blitz spannt sich am Zielort auf: alle Gegner im Umkreis von 5 m sind 4 Sek. lang festgehalten und nehmen jede Sekunde {dmg} Naturschaden.") },
    AbilityDef { cost: 40.0, cooldown: 45.0, range: SPELL_RANGE, coef: 1.2, radius: 8.0, duration: 2.5, target: TargetMode::Ground, ..ab(Ab::Thunderstrike, "Donnerhall", Class::Ranger, 40, School::Nature, Glyph::Cloud,
        "Donnerschütze. Sofort: über dem Zielort ballt sich der Sturm, und 2,5 Sek. lang fährt Blitz um Blitz in die Gegner im Umkreis von 8 m: sechs Schläge, jeder {dmg} Naturschaden an allen nahe seinem Einschlag.") },
    // Schamane · Gezeitenrufer
    AbilityDef { cost: 7.0, cast: 1.0, cooldown: 5.0, coef: 1.9, radius: 26.0, target: TargetMode::Caster, ..ab(Ab::TidalLance, "Gezeitenlanze", Class::Shaman, 40, School::Frost, Glyph::Wave,
        "Gezeitenrufer. Eine Lanze aus Wasser schießt 26 m weit auf Euer Ziel zu: {dmg} Frostschaden an jedem Gegner auf ihrem Weg, die sie zurückwirft.") },
    AbilityDef { cost: 14.0, cooldown: 30.0, range: SPELL_RANGE, coef: 0.55, radius: 6.0, duration: 4.0, target: TargetMode::Ground, ..ab(Ab::KrakenCrown, "Krakenkrone", Class::Shaman, 40, School::Frost, Glyph::Spikes,
        "Gezeitenrufer. Sofort: die Arme des Kraken brechen am Zielort aus dem Boden: alle Gegner im Umkreis von 6 m sind 4 Sek. lang festgehalten und nehmen jede Sekunde {dmg} Frostschaden.") },
    AbilityDef { cost: 22.0, cooldown: 75.0, coef: 2.4, radius: 22.0, target: TargetMode::AroundSelf, ..ab(Ab::Tsunami, "Flutwelle", Class::Shaman, 40, School::Frost, Glyph::Orbit,
        "Gezeitenrufer. Sofort: eine gewaltige Welle rollt 22 m weit vor Euch übers Land: {dmg} Frostschaden an allen Gegnern vor Euch, die sie weit zurückwirft.") },
    // Schamane · Vulkanrufer
    AbilityDef { cost: 9.0, cooldown: 10.0, range: SPELL_RANGE, coef: 1.9, coef2: 1.5, radius: 4.0, duration: 5.0, target: TargetMode::Ground, ..ab(Ab::LavaGeyser, "Lavageysir", Class::Shaman, 40, School::Fire, Glyph::Boil,
        "Vulkanrufer. Sofort: Lava bricht am Zielort aus dem Boden: {dmg} Feuerschaden an allen Gegnern im Umkreis von 4 m, und 5 Sek. lang bleibt sie glühend liegen: {dot} Feuerschaden über die Zeit an jedem darin.") },
    AbilityDef { cost: 13.0, cooldown: 25.0, range: SPELL_RANGE, coef: 1.5, coef2: 1.8, radius: 6.0, duration: 6.0, target: TargetMode::Ground, ..ab(Ab::PyreCrown, "Glutkrone", Class::Shaman, 40, School::Fire, Glyph::Crown,
        "Vulkanrufer. Sofort: ein Kranz aus glühendem Gestein bricht um den Zielort auf: {dmg} Feuerschaden an allen Gegnern im Umkreis von 6 m, und jeder brennt: {dot} Feuerschaden über 6 Sek.") },
    AbilityDef { cost: 20.0, cooldown: 60.0, range: SPELL_RANGE, coef: 4.0, radius: 8.0, duration: 1.5, target: TargetMode::Ground, ..ab(Ab::CinderFall, "Aschefall", Class::Shaman, 40, School::Fire, Glyph::Meteor,
        "Vulkanrufer. Ein Stein aus Asche und Feuer stürzt vom Himmel und schlägt nach einem Atemzug am Zielort ein: {dmg} Feuerschaden an allen Gegnern im Umkreis von 8 m, die 1,5 Sek. lang betäubt sind.") },
    // Druide · Polarlichthüter
    AbilityDef { cost: 14.0, cooldown: 25.0, range: SPELL_RANGE, coef: 0.3, radius: 8.0, duration: 8.0, target: TargetMode::Ground, ..ab(Ab::AuroraVeil, "Polarlichtschleier", Class::Druid, 40, School::Holy, Glyph::Veil,
        "Polarlichthüter. Sofort: ein Vorhang aus Polarlicht senkt sich 8 Sek. lang auf den Zielort: jede Sekunde werden Ihr und Eure Gefährten im Umkreis von 8 m um {heal} geheilt.") },
    AbilityDef { cost: 16.0, cooldown: 45.0, range: SPELL_RANGE, coef: 0.8, radius: 10.0, duration: 12.0, target: TargetMode::Ground, ..ab(Ab::VerdantGate, "Grünes Tor", Class::Druid, 40, School::Nature, Glyph::Tree,
        "Polarlichthüter. Sofort: ein Tor aus Ranken wächst am Zielort und steht 12 Sek.: alle 2 Sek. heilt es Euch und Eure Gefährten im Umkreis von 10 m um {heal}, und seine Dornen treffen bis zu drei Gegner darin für {dmg} Naturschaden.") },
    AbilityDef { cost: 20.0, cooldown: 90.0, radius: 8.0, duration: 8.0, target: TargetMode::Caster, ..ab(Ab::Aegis, "Ägide", Class::Druid, 40, School::Holy, Glyph::Orbit,
        "Polarlichthüter. Sofort: eine Kuppel aus Licht wölbt sich 8 Sek. lang über Euch: Ihr und Eure Gefährten darin (8 m) erleiden 40 % weniger Schaden.") },
    // Druide · Wetterwächter
    AbilityDef { cost: 12.0, cooldown: 20.0, range: SPELL_RANGE, coef: 0.6, radius: 8.0, duration: 8.0, target: TargetMode::Ground, ..ab(Ab::ElectricSphere, "Wetterleuchten", Class::Druid, 40, School::Nature, Glyph::Orb,
        "Wetterwächter. Sofort: eine Kugel aus Blitz schwebt 8 Sek. lang über dem Zielort und schlägt jede Sekunde in bis zu drei Gegner im Umkreis von 8 m: je {dmg} Naturschaden.") },
    AbilityDef { cost: 15.0, cooldown: 30.0, range: SPELL_RANGE, coef: 0.4, radius: 8.0, duration: 8.0, target: TargetMode::Ground, ..ab(Ab::Blizzard, "Schneesturm", Class::Druid, 40, School::Frost, Glyph::Snowflake,
        "Wetterwächter. Sofort: ein Sturm aus Schnee und Eis hüllt den Zielort 8 Sek. lang ein: alle Gegner im Umkreis von 8 m sind um 50 % verlangsamt und nehmen jede Sekunde {dmg} Frostschaden.") },
    AbilityDef { cost: 22.0, cooldown: 75.0, coef: 1.0, radius: 15.0, duration: 10.0, target: TargetMode::Caster, ..ab(Ab::StormFront, "Unwetter", Class::Druid, 40, School::Nature, Glyph::Cloud,
        "Wetterwächter. Ein Gewitter bricht über Euch los und zieht 10 Sek. lang mit Euch: fast jede Sekunde fährt ein Blitz in einen Gegner im Umkreis von 15 m, je {dmg} Naturschaden an allen nahe seinem Einschlag.") },
    // Totenbeschwörer · Leerenrufer
    AbilityDef { cost: 8.0, cooldown: 8.0, coef: 1.9, radius: 22.0, duration: 3.0, target: TargetMode::Caster, ..ab(Ab::Rift, "Leerenriss", Class::Necromancer, 40, School::Shadow, Glyph::Void,
        "Leerenrufer. Sofort: die Welt reißt 22 m weit vor Euch auf, auf Euer Ziel zu: {dmg} Schattenschaden an jedem Gegner auf dem Riss, der 3 Sek. lang um 30 % verlangsamt ist.") },
    AbilityDef { cost: 15.0, cooldown: 40.0, range: SPELL_RANGE, coef: 0.35, coef2: 2.0, radius: 9.0, duration: 4.0, target: TargetMode::Ground, ..ab(Ab::Singularity, "Singularität", Class::Necromancer, 40, School::Shadow, Glyph::Vortex,
        "Leerenrufer. Sofort: ein Punkt der Leere öffnet sich am Zielort und reißt 4 Sek. lang alle Gegner im Umkreis von 9 m zu sich, jede Sekunde {dmg} Schattenschaden; dann fällt er in sich zusammen: {dot} Schattenschaden an allen bei ihm.") },
    AbilityDef { cost: 18.0, cooldown: 45.0, range: SPELL_RANGE, coef: 1.0, coef2: 3.0, radius: 6.0, duration: 10.0, ..ab(Ab::BlackFlame, "Schwarze Flamme", Class::Necromancer, 40, School::Shadow, Glyph::Flame,
        "Leerenrufer. Sofort: schwarzes Feuer bricht aus dem Ziel und frisst sich durch alle Gegner im Umkreis von 6 m: {dmg} Schattenschaden, und jeder brennt: {dot} Schattenschaden über 10 Sek.") },
    // Totenbeschwörer · Säurebeschwörer
    AbilityDef { cost: 9.0, cooldown: 8.0, range: SPELL_RANGE, coef: 1.5, coef2: 1.2, radius: 5.0, duration: 6.0, target: TargetMode::Ground, ..ab(Ab::ToxicBloom, "Giftblüte", Class::Necromancer, 40, School::Nature, Glyph::Flower,
        "Säurebeschwörer. Sofort: eine Blüte aus Gift platzt am Zielort auf: {dmg} Naturschaden an allen Gegnern im Umkreis von 5 m, und jeder ist vergiftet: {dot} Naturschaden über 6 Sek.") },
    AbilityDef { cost: 14.0, cooldown: 30.0, range: SPELL_RANGE, coef: 0.35, radius: 7.0, duration: 10.0, target: TargetMode::Ground, ..ab(Ab::CorrosionCloud, "Ätzwolke", Class::Necromancer, 40, School::Nature, Glyph::Spore,
        "Säurebeschwörer. Sofort: eine Wolke aus Säure liegt 10 Sek. lang über dem Zielort: alle Gegner im Umkreis von 7 m nehmen jede Sekunde {dmg} Naturschaden und erleiden 15 % mehr Schaden.") },
    AbilityDef { cost: 20.0, cooldown: 60.0, coef: 0.55, radius: 20.0, duration: 8.0, target: TargetMode::Caster, ..ab(Ab::PlagueSwarm, "Seuchenschwarm", Class::Necromancer, 40, School::Nature, Glyph::Plague,
        "Säurebeschwörer. Ein Schwarm aus Gift steigt von Euch auf und jagt 8 Sek. lang bis zu acht Gegner im Umkreis von 20 m: jeden, den er umschwirrt, jede Sekunde für {dmg} Naturschaden.") },
];

pub fn def(id: Ab) -> &'static AbilityDef {
    ABILITIES.iter().find(|a| a.id == id).expect("ability def")
}

pub fn class_abilities(class: Class) -> impl Iterator<Item = &'static AbilityDef> {
    ABILITIES.iter().filter(move |a| a.class == class)
}

/// How many places a bar has: three crosses of four buttons (on the controller: the buttons alone, with LT held,
/// with RB held).
pub const BAR_SLOTS: usize = 12;
/// How many bars a hero lays out and switches between.
pub const BAR_SETS: usize = 3;

/// A bar of the first eight places (as the saves before the twelve kept it) made one of twelve.
pub fn widen(bar: [Option<Ab>; 8]) -> [Option<Ab>; BAR_SLOTS] {
    let mut out = [None; BAR_SLOTS];
    out[..8].copy_from_slice(&bar);
    out
}

/// Default action bar for a fresh character (slots 0..8; the four past them start empty).
pub fn default_bar(class: Class) -> [Option<Ab>; 8] {
    match class {
        Class::Warrior => [
            Some(Ab::HeroicStrike),
            Some(Ab::Charge),
            Some(Ab::Cleave),
            Some(Ab::ThunderClap),
            Some(Ab::Whirlwind),
            Some(Ab::Execute),
            Some(Ab::ShieldWall),
            Some(Ab::Enrage),
        ],
        Class::Mage => [
            Some(Ab::Fireball),
            Some(Ab::Frostbolt),
            Some(Ab::ArcaneMissiles),
            Some(Ab::FrostNova),
            Some(Ab::FireBlast),
            Some(Ab::Flamestrike),
            Some(Ab::Blink),
            Some(Ab::IceBarrier),
        ],
        Class::Ranger => [
            Some(Ab::AimedShot),
            Some(Ab::QuickShot),
            Some(Ab::SerpentSting),
            Some(Ab::MultiShot),
            Some(Ab::KillShot),
            Some(Ab::EntanglingRoots),
            Some(Ab::Disengage),
            Some(Ab::Rejuvenation),
        ],
        Class::Shaman => [
            Some(Ab::LightningBolt),
            Some(Ab::EarthShock),
            Some(Ab::FlameShock),
            Some(Ab::SearingTotem),
            Some(Ab::ChainLightning),
            Some(Ab::EarthbindTotem),
            Some(Ab::HealingWave),
            Some(Ab::HealingStreamTotem),
        ],
        Class::Druid => [
            Some(Ab::Wrath),
            Some(Ab::Moonfire),
            Some(Ab::Maul),
            Some(Ab::Shred),
            Some(Ab::Regrowth),
            Some(Ab::Entangle),
            Some(Ab::Starfire),
            Some(Ab::Barkskin),
        ],
        Class::Necromancer => [
            Some(Ab::ShadowBolt),
            Some(Ab::Corruption),
            Some(Ab::RaiseSkeleton),
            Some(Ab::DrainLife),
            Some(Ab::BoneSpear),
            Some(Ab::Fear),
            Some(Ab::CorpseExplosion),
            Some(Ab::BoneArmor),
        ],
    }
}

/// The druid's shapes: their own, the bear's and the wolf's. The shape decides which bar is shown (`active_bar`) and
/// whether an ability changes it first (`form_use`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    Own,
    Bear,
    Wolf,
}

impl Form {
    pub fn name(self) -> &'static str {
        match self {
            Form::Own => "Eigene Gestalt",
            Form::Bear => "Bärengestalt",
            Form::Wolf => "Wolfsgestalt",
        }
    }
}

/// In which shape an ability is used.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FormUse {
    /// in any shape, which it keeps (Barkskin, and every ability of the other classes)
    Any,
    /// a spell of one's own shape: from an animal's the druid changes back first
    Own,
    /// the bear's: the druid becomes the bear first
    Bear,
    /// the wolf's: the druid becomes the wolf first
    Wolf,
    /// either animal's: kept as bear or wolf, and from one's own shape the bear is taken
    Animal,
    /// the way back to one's own shape (only from an animal's)
    Leave,
}

impl FormUse {
    /// The shape the druid is in once the ability is used from `from`.
    pub fn shape_after(self, from: Form) -> Form {
        match self {
            FormUse::Any => from,
            FormUse::Own | FormUse::Leave => Form::Own,
            FormUse::Bear => Form::Bear,
            FormUse::Wolf => Form::Wolf,
            FormUse::Animal if from == Form::Own => Form::Bear,
            FormUse::Animal => from,
        }
    }
    /// Whether the ability is one of this shape's own (it neither changes nor leaves it).
    pub fn fits(self, form: Form) -> bool {
        match self {
            FormUse::Any => true,
            FormUse::Own => form == Form::Own,
            FormUse::Bear => form == Form::Bear,
            FormUse::Wolf => form == Form::Wolf,
            FormUse::Animal | FormUse::Leave => form != Form::Own,
        }
    }
}

pub fn form_use(ab: Ab) -> FormUse {
    match ab {
        Ab::Maul | Ab::Swipe | Ab::Growl | Ab::PrimalRoar => FormUse::Bear,
        Ab::Shred | Ab::FerociousBite | Ab::Dash | Ab::Pounce | Ab::PackCall => FormUse::Wolf,
        Ab::FeralCharge | Ab::FrenziedRegeneration => FormUse::Animal,
        Ab::Barkskin => FormUse::Any,
        Ab::LeaveForm => FormUse::Leave,
        a if def(a).class == Class::Druid => FormUse::Own,
        _ => FormUse::Any,
    }
}

/// The bear's bar and the wolf's, laid out alike: the main blow on the first place (the big button on the phone, RT
/// on the controller), the other animal on the seventh and the way back to one's own shape on the last (LT + B).
const BEAR_BAR: [Ab; 8] = [Ab::Maul, Ab::Swipe, Ab::Growl, Ab::FrenziedRegeneration, Ab::FeralCharge, Ab::Barkskin, Ab::Shred, Ab::LeaveForm];
const WOLF_BAR: [Ab; 8] = [Ab::Shred, Ab::FerociousBite, Ab::FeralCharge, Ab::Dash, Ab::FrenziedRegeneration, Ab::Barkskin, Ab::Maul, Ab::LeaveForm];

/// The bar the hero uses now: their own as they laid it out, or in an animal's shape that animal's. A talent's
/// ability that is not learned is left off an animal's bar (the ones after it move up), so that no place there waits
/// for a talent the druid may never take; abilities of a level not reached yet stay, shown locked as on one's own bar.
///
/// The places past the eighth (the third cross of buttons, RB on the controller) stay one's own in every shape: what
/// is laid there is used as it is from the bar of one's own shape (a spell of one's own shape leaves the animal's).
pub fn active_bar(form: Form, own: &[Option<Ab>; BAR_SLOTS], knows: impl Fn(Ab) -> bool) -> [Option<Ab>; BAR_SLOTS] {
    let list = match form {
        Form::Own => return *own,
        Form::Bear => BEAR_BAR,
        Form::Wolf => WOLF_BAR,
    };
    let mut out = *own;
    out[..8].fill(None);
    let mut i = 0;
    for ab in &list[..6] {
        // (the Wild Beast's own, once learned, take the places of those they do more than: the roar holds every foe
        // about the bear as the growl holds one, the pounce leaps as the wild charge does, the pack is called where
        // the spurt was)
        let ab = &match (form, *ab) {
            (Form::Bear, Ab::Growl) if knows(Ab::PrimalRoar) => Ab::PrimalRoar,
            (Form::Wolf, Ab::FeralCharge) if knows(Ab::Pounce) => Ab::Pounce,
            (Form::Wolf, Ab::Dash) if knows(Ab::PackCall) => Ab::PackCall,
            (_, a) => a,
        };
        if super::talents::granted_by(*ab).is_some() && !knows(*ab) {
            continue;
        }
        out[i] = Some(*ab);
        i += 1;
    }
    out[6] = Some(list[6]);
    out[7] = Some(list[7]);
    out
}

/// Whether the spellbook lists the ability (the way back to one's own shape is only ever on an animal's bar).
pub fn in_spellbook(ab: Ab) -> bool {
    ab != Ab::LeaveForm
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every place of an animal's bar holds an ability that can be used there: of that shape, of both animals, the way
    /// back, or one that takes the other animal's shape (never a spell that would do nothing in it).
    #[test]
    fn animal_bars_hold_only_what_works_there() {
        for form in [Form::Bear, Form::Wolf] {
            for talent in [false, true] {
                let mut own = widen(default_bar(Class::Druid));
                own[9] = Some(Ab::Tranquility);
                let bar = active_bar(form, &own, |a| talent || super::super::talents::granted_by(a).is_none());
                assert_eq!(bar[0].map(form_use), Some(if form == Form::Bear { FormUse::Bear } else { FormUse::Wolf }), "{form:?}: the main blow first");
                assert_eq!(bar[7], Some(Ab::LeaveForm), "{form:?}: the way back last");
                // (the places past the eighth stay one's own, in every shape)
                assert_eq!(bar[8..], own[8..], "{form:?}: the third cross is one's own");
                for ab in bar[..8].iter().flatten() {
                    assert_eq!(def(*ab).class, Class::Druid);
                    let u = form_use(*ab);
                    let other_animal = matches!((form, u), (Form::Bear, FormUse::Wolf) | (Form::Wolf, FormUse::Bear));
                    assert!(u.fits(form) || other_animal, "{form:?} bar holds {ab:?} ({u:?})");
                    assert_ne!(u, FormUse::Own, "{form:?} bar holds a spell of one's own shape: {ab:?}");
                }
                assert_eq!(bar.contains(&Some(Ab::FerociousBite)), talent && form == Form::Wolf);
            }
        }
        // (one's own shape: the bar as laid out)
        let own = widen(default_bar(Class::Druid));
        assert_eq!(active_bar(Form::Own, &own, |_| true), own);
    }

    /// Using an ability leads into the shape it is shown for, and the way back always leads home.
    #[test]
    fn abilities_lead_into_their_shape() {
        for d in class_abilities(Class::Druid) {
            let u = form_use(d.id);
            for from in [Form::Own, Form::Bear, Form::Wolf] {
                let to = u.shape_after(from);
                assert!(u.fits(to) || u == FormUse::Leave, "{:?} from {from:?} ends in {to:?}", d.id);
            }
        }
        assert_eq!(FormUse::Leave.shape_after(Form::Bear), Form::Own);
        assert_eq!(FormUse::Animal.shape_after(Form::Wolf), Form::Wolf);
        assert_eq!(FormUse::Animal.shape_after(Form::Own), Form::Bear);
        // (the other classes never change shape)
        for d in ABILITIES.iter().filter(|d| d.class != Class::Druid) {
            assert_eq!(form_use(d.id), FormUse::Any, "{:?}", d.id);
        }
    }

    /// Every default bar holds abilities of its own class only, and each class has something to press at level 1.
    #[test]
    fn default_bars_fit_their_class() {
        for class in Class::ALL {
            let bar = default_bar(class);
            for ab in bar.iter().flatten() {
                assert_eq!(def(*ab).class, class, "{ab:?}");
                assert!(super::super::talents::granted_by(*ab).is_none(), "{ab:?}: a talent's ability on a new hero's bar");
                assert!(in_spellbook(*ab));
            }
            // (something to press from the first level on, and a second button by the third)
            assert!(bar[0].is_some_and(|a| def(a).level == 1), "{class:?}: the first place is usable at level 1");
            assert!(bar.iter().flatten().filter(|a| def(**a).level <= 3).count() >= 3, "{class:?}: three abilities by level 3");
        }
    }

    /// German numbers as the tooltips write them ("5,5", "12").
    fn de(v: f32) -> String {
        if (v - v.round()).abs() < 0.01 { format!("{:.0}", v) } else { format!("{v}").replace('.', ",") }
    }

    /// The tooltips' numbers come from the data: placeholders only where there is a number behind them, radii and
    /// lengths as the data has them.
    #[test]
    fn tooltips_match_the_data() {
        for d in ABILITIES {
            let t = d.desc;
            assert!(!t.contains("{dmg}") || d.coef > 0.0, "{:?}: {{dmg}} without a coefficient", d.id);
            assert!(!t.contains("{heal}") || d.coef > 0.0, "{:?}: {{heal}} without a coefficient", d.id);
            assert!(!t.contains("{dot}") || d.coef2 > 0.0, "{:?}: {{dot}} without a second coefficient", d.id);
            assert!(d.coef2 <= 0.0 || t.contains("{dot}"), "{:?}: a second coefficient the tooltip does not show", d.id);
            if let Some(i) = t.find("Umkreis von ") {
                let rest = &t[i + "Umkreis von ".len()..];
                let n = rest.split(' ').next().unwrap();
                assert_eq!(n, de(d.radius), "{:?}: radius in the tooltip", d.id);
            }
            // (a channel or an effect lasts as long as the tooltip says)
            for (i, _) in t.match_indices(" Sek.") {
                let before = t[..i].rsplit(' ').next().unwrap();
                let Ok(v) = before.replace(',', ".").parse::<f32>() else { continue };
                let known = [d.duration, d.channel, d.cast, d.cooldown, 1.0, 2.0];
                assert!(known.iter().any(|k| (k - v).abs() < 0.01), "{:?}: {v} Sek. is none of its times", d.id);
            }
            // (a shield or a regeneration of a share of the hero's life: the share is the coefficient)
            if let Some(i) = t.find(" % Eurer maximalen Gesundheit").filter(|_| d.target == TargetMode::Caster) {
                let n: f32 = t[..i].rsplit(' ').next().unwrap().parse().unwrap();
                assert!((n / 100.0 - d.coef).abs() < 0.001, "{:?}: {n} % of the life, but a coefficient of {}", d.id, d.coef);
            }
            if d.target == TargetMode::Caster || d.target == TargetMode::AroundSelf {
                assert!(d.range <= MELEE_RANGE + 0.01, "{:?}: a range for a spell without a target", d.id);
            }
        }
    }

    /// Talents that teach an ability teach one of the level they come at, and every ability is reachable.
    #[test]
    fn talent_abilities_and_levels() {
        for d in ABILITIES {
            match super::super::talents::granted_by(d.id) {
                // (an ascent's: of level 40, and reachable with what levels 40 to 50 give)
                Some(t) if t.spec.is_some_and(|s| s.is_ascent()) => {
                    use super::super::{ascents, specs};
                    assert_eq!(t.class, d.class);
                    assert_eq!(d.level, ascents::UNLOCK_LEVEL, "{:?}", d.id);
                    assert!(ascents::points_earned(super::super::quests::MAX_LEVEL, 0) >= specs::row_requirement(t.row) + 1, "{:?}: out of reach", d.id);
                }
                // (a specialisation's: of its level, and reachable at the highest level without the endgame's points)
                Some(t) if t.spec.is_some() => {
                    use super::super::specs;
                    assert_eq!(t.class, d.class);
                    assert_eq!(d.level, specs::UNLOCK_LEVEL, "{:?}", d.id);
                    assert!(specs::points_earned(super::super::quests::MAX_LEVEL, 0, 0) >= specs::row_requirement(t.row) + 1, "{:?}: out of reach", d.id);
                }
                Some(t) => {
                    assert_eq!(t.class, d.class);
                    assert!(super::super::talents::points_for_level(d.level) >= super::super::talents::row_requirement(t.row) + 1, "{:?}: its talent needs more points than level {} gives", d.id, d.level);
                }
                // (the class's own: up to level 20, and its last two on the way to the highest level)
                None => assert!(d.level <= 20 || ENDGAME_LEVELS.contains(&d.level), "{:?}: a class ability of level {}", d.id, d.level),
            }
        }
    }

    /// Every class learns two abilities of its own past level 40 (the expansion's levels, up to 50): new ones, at the
    /// two levels set for them, usable as they come (no talent needed), and each with a sign of its own.
    #[test]
    fn every_class_has_its_last_two() {
        for class in Class::ALL {
            let last: Vec<&AbilityDef> = class_abilities(class).filter(|d| d.level > 40).collect();
            assert_eq!(last.len(), 2, "{class:?}");
            assert_eq!(last.iter().map(|d| d.level).collect::<Vec<_>>(), ENDGAME_LEVELS.to_vec(), "{class:?}");
            for d in last {
                assert!(d.level <= 50, "{:?}: out of reach", d.id);
                assert!(super::super::talents::granted_by(d.id).is_none(), "{:?}: needs no talent", d.id);
                assert!(super::super::specs::spec_of_ability(d.id).is_none(), "{:?}", d.id);
                assert_eq!(form_use(d.id), if class == Class::Druid { FormUse::Own } else { FormUse::Any });
                let mut c = crate::save::Character::new(0, "Probe".into(), class);
                c.level = d.level - 1;
                assert!(!c.knows(d.id));
                c.level = 50;
                assert!(c.knows(d.id), "{:?}: learned at level 50", d.id);
            }
        }
    }
}

/// The levels past 40 at which every class learns one more ability of its own.
pub const ENDGAME_LEVELS: [u32; 2] = [42, 47];
