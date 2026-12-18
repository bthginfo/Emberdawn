//! The ascents (Aufstieg): from level 40 every hero may take, on top of their way of mastery, one of the two ascents
//! their class offers (at the guild's master in Herdmoor). Each is a fifth talent tree with points of its own, which
//! keep coming on the way to the highest level and beyond it (one at level 40, one for every level after it, one for
//! every second Glutstufe), and three new abilities learned along it. What they look like is ported from the spell
//! effects on Patch (see `magic::arcana` and `CREDITS.md`): Chiro Visuals' Elemental Sandboxes and Humpalumps' Ultra
//! Elements. The ascent can be changed at the guild for gold; its points are then given back and kept for it.

use super::abilities::{Ab, Glyph};
use super::specs::{Spec, SpecDef};
use super::talents::{needs, st, TalentDef, TalentEffect, TalentFlag};
use super::{Class, School};

/// The level from which an ascent can be taken.
pub const UNLOCK_LEVEL: u32 = 40;
/// What changing the ascent costs at the guild (copper: 15 gold). The first choice is free.
pub const RESPEC_COST: u64 = 150_000;
/// How many ascents each class offers.
pub const WAYS: usize = 2;

pub static ASCENTS: &[SpecDef] = &[
    // ---------------------------------------------------------------- Krieger
    SpecDef {
        id: Spec::SunBlade,
        class: Class::Warrior,
        name: "Sonnenklinge",
        role: "Nahkampf · heiliges Licht",
        fantasy: "Die Sonnenklinge hat ihr Schwert in die Mittagssonne gehalten, bis es das Licht nicht mehr losließ. Sie fährt als Lanze aus Licht durch die Reihen, ruft den Richtspruch des Himmels auf ihre Feinde herab und bricht zuletzt selbst als Sonne auf.",
        blurb: "Lanzen aus Licht, der Richtspruch des Himmels und die Supernova",
        glyph: Glyph::Star,
        school: School::Holy,
        skills: [Ab::RadiantLance, Ab::Judgment, Ab::Supernova],
    },
    SpecDef {
        id: Spec::EarthBreaker,
        class: Class::Warrior,
        name: "Erdenbrecher",
        role: "Nahkampf · Kontrolle",
        fantasy: "Der Erdenbrecher schlägt nicht den Feind, er schlägt den Boden, auf dem der Feind steht. Spitzen aus Fels fahren vor ihm aus der Erde, ganze Schollen bäumen sich auf, und wo er zuletzt die Klinge hineintreibt, reißt die Welt auf und blutet Glut.",
        blurb: "Felsspitzen, aufbrechende Schollen und Spalten voller Glut",
        glyph: Glyph::Quake,
        school: School::Physical,
        skills: [Ab::EarthenSpires, Ab::Upheaval, Ab::Fissure],
    },
    // ---------------------------------------------------------------- Magier
    SpecDef {
        id: Spec::FrostLord,
        class: Class::Mage,
        name: "Frostfürst",
        role: "Fernkampf · Kälte und Kontrolle",
        fantasy: "Der Frostfürst trägt den Winter nicht wie einen Mantel, er gebietet ihm. Seine Lanzen aus Eis durchbohren ganze Reihen, Kronen aus Gletschereis wachsen um seine Feinde, und wenn er ruft, fällt alles um ihn auf den absoluten Nullpunkt.",
        blurb: "Eislanzen, Gletscherkronen und der absolute Nullpunkt",
        glyph: Glyph::Snowflake,
        school: School::Frost,
        skills: [Ab::FrostLance, Ab::GlacialCrown, Ab::AbsoluteZero],
    },
    SpecDef {
        id: Spec::PhoenixCaller,
        class: Class::Mage,
        name: "Phönixrufer",
        role: "Fernkampf · Feuer über Zeit",
        fantasy: "Der Phönixrufer hat einen Vogel aus Feuer gezähmt, der stirbt und neu geboren wird, sooft er ruft. Er öffnet Tore, aus denen Glut regnet, und lässt Wirbel aus Flammen über das Feld ziehen, die alles zu sich reißen.",
        blurb: "Der Phönix, Tore voller Glut und Wirbel aus Flammen",
        glyph: Glyph::Feather,
        school: School::Fire,
        skills: [Ab::Phoenix, Ab::FirePortal, Ab::FireTornado],
    },
    // ---------------------------------------------------------------- Waldläufer
    SpecDef {
        id: Spec::WindRunner,
        class: Class::Ranger,
        name: "Windläufer",
        role: "Fernkampf · Wind und Tempo",
        fantasy: "Der Windläufer hat seine Sehne gegen den Wind getauscht. Er schneidet mit ihm wie mit einer Klinge, schickt einen Wirbelsturm übers Feld und lässt zuletzt Staubteufel los, die die Feinde jagen, während er ihnen davonläuft.",
        blurb: "Windschnitte, Wirbelstürme und jagende Staubteufel",
        glyph: Glyph::Swirl,
        school: School::Nature,
        skills: [Ab::WindSlash, Ab::Cyclone, Ab::DustDevils],
    },
    SpecDef {
        id: Spec::ThunderShot,
        class: Class::Ranger,
        name: "Donnerschütze",
        role: "Fernkampf · Blitze",
        fantasy: "Die Pfeile des Donnerschützen sind aus Blitz. Er schleudert Lanzen aus Sturm, legt Schlingen aus knisterndem Licht, die jeden festhalten, der hineintritt, und ruft den Donnerhall herab, der wieder und wieder in seine Feinde fährt.",
        blurb: "Sturmlanzen, Blitzschlingen und der Donnerhall",
        glyph: Glyph::Bolt,
        school: School::Nature,
        skills: [Ab::StormLance, Ab::VoltaicSnare, Ab::Thunderstrike],
    },
    // ---------------------------------------------------------------- Schamane
    SpecDef {
        id: Spec::TideCaller,
        class: Class::Shaman,
        name: "Gezeitenrufer",
        role: "Fernkampf · Wasser und Heilung",
        fantasy: "Der Gezeitenrufer spricht mit dem Meer, und das Meer antwortet. Es schickt Lanzen aus Wasser, den Kraken aus der Tiefe, dessen Arme die Feinde festhalten, und zuletzt die große Flut, die Feinde fortreißt und Freunde heilt.",
        blurb: "Gezeitenlanzen, die Krone des Kraken und die Flutwelle",
        glyph: Glyph::Wave,
        school: School::Frost,
        skills: [Ab::TidalLance, Ab::KrakenCrown, Ab::Tsunami],
    },
    SpecDef {
        id: Spec::VolcanoCaller,
        class: Class::Shaman,
        name: "Vulkanrufer",
        role: "Fernkampf · Feuer aus der Tiefe",
        fantasy: "Der Vulkanrufer hört das Feuer unter den Bergen atmen und ruft es herauf. Geysire aus Lava brechen unter seinen Feinden auf, Kronen aus Glut schließen sich um sie, und zuletzt fällt ein Stein aus Asche und Feuer vom Himmel.",
        blurb: "Lavageysire, Schlackenkränze und der Aschefall",
        glyph: Glyph::Meteor,
        school: School::Fire,
        skills: [Ab::LavaGeyser, Ab::PyreCrown, Ab::CinderFall],
    },
    // ---------------------------------------------------------------- Druide
    SpecDef {
        id: Spec::AuroraKeeper,
        class: Class::Druid,
        name: "Polarlichthüter",
        role: "Heilung · Schutz",
        fantasy: "Der Polarlichthüter hat das Licht des Nordhimmels zu sich herabgeholt. Sein Ruß aus Polarlicht heilt, wer darunter steht, sein grünes Tor lässt Leben in die Welt strömen, und unter seiner Ägide kann seinen Gefährten kaum etwas geschehen.",
        blurb: "Polarlichtschleier, das grüne Tor und die Ägide",
        glyph: Glyph::Veil,
        school: School::Holy,
        skills: [Ab::AuroraVeil, Ab::VerdantGate, Ab::Aegis],
    },
    SpecDef {
        id: Spec::WeatherWarden,
        class: Class::Druid,
        name: "Wetterwächter",
        role: "Fernkampf · Unwetter",
        fantasy: "Der Wetterwächter hütet das Wetter, wie andere den Wald hüten, und lässt es los, wenn es sein muss. Eine Kugel aus Wetterleuchten schwebt über seinen Feinden, ein Schneesturm hüllt sie ein, und zuletzt bricht das Unwetter über allem los.",
        blurb: "Wetterleuchten, Schneestürme und das Unwetter",
        glyph: Glyph::Cloud,
        school: School::Nature,
        skills: [Ab::ElectricSphere, Ab::Blizzard, Ab::StormFront],
    },
    // ---------------------------------------------------------------- Totenbeschwörer
    SpecDef {
        id: Spec::VoidCaller,
        class: Class::Necromancer,
        name: "Tiefenrufer",
        role: "Fernkampf · die Tiefe",
        fantasy: "Der Tiefenrufer hat gelernt, dass hinter dem Tod nicht das Ende kommt, sondern die Tiefe. Er reißt sie als Spalt in die Welt, lässt sie als Singularität alles verschlingen und setzt seine Feinde in schwarze Flammen, die nicht wärmen.",
        blurb: "Aschenrisse, die Singularität und die schwarze Flamme",
        glyph: Glyph::Void,
        school: School::Shadow,
        skills: [Ab::Rift, Ab::Singularity, Ab::BlackFlame],
    },
    SpecDef {
        id: Spec::AcidCaller,
        class: Class::Necromancer,
        name: "Säurebeschwörer",
        role: "Schaden über Zeit · Säure",
        fantasy: "Der Säurebeschwörer züchtet in den Sümpfen, was dort fault, und bringt es zum Blühen. Seine Giftblüten platzen unter den Feinden auf, eine Wolke aus Säure zerfrisst ihre Rüstung, und zuletzt lässt er den Schwarm los.",
        blurb: "Giftblüten, Ätzwolken und der Seuchenschwarm",
        glyph: Glyph::Spore,
        school: School::Nature,
        skills: [Ab::ToxicBloom, Ab::CorrosionCloud, Ab::PlagueSwarm],
    },
];

/// The two ascents of a class.
pub fn of_class(class: Class) -> [Spec; WAYS] {
    let mut it = ASCENTS.iter().filter(|d| d.class == class).map(|d| d.id);
    [it.next().expect("first ascent"), it.next().expect("second ascent")]
}

/// The ascent whose tree teaches an ability, if one does.
pub fn ascent_of_ability(ab: Ab) -> Option<Spec> {
    ASCENTS.iter().find(|d| d.skills.contains(&ab)).map(|d| d.id)
}

/// The ascent points a hero has earned: one at level 40 and one for every level after it, then one for every second
/// Glutstufe (as many as the tree has ranks).
pub fn points_earned(level: u32, paragon: u32) -> u32 {
    if level < UNLOCK_LEVEL {
        return 0;
    }
    (level.min(super::quests::MAX_LEVEL) - UNLOCK_LEVEL + 1 + paragon / 2).min(28)
}

/// The talents of one ascent.
pub fn asc_talents(spec: Spec) -> impl Iterator<Item = &'static TalentDef> {
    ASC_TALENTS.iter().filter(move |t| t.spec == Some(spec))
}

/// An ascent's talent (its own fifth tree).
const fn at(d: TalentDef) -> TalentDef {
    let mut d = d;
    d.tree = 4;
    d
}

use Glyph as G;
use School::{Fire as Fi, Frost as Fr, Holy as Ho, Nature as Na, Physical as Ph, Shadow as Sh};
use Spec::*;
use TalentEffect::*;

/// Each ascent's tree: five tiers, thirteen talents, 28 ranks, laid out as the ways' (and opened by the same points
/// spent: see `specs::row_requirement`). Its abilities come on the first, the third and the last tier.
pub static ASC_TALENTS: &[TalentDef] = &[
    // ================================================================ Krieger · Sonnenklinge
    at(st(SunBlade, "sk_lance", "Strahlenlanze", 0, 0, 1, Grants(Ab::RadiantLance), G::Beam, Ho, "Erlernt Strahlenlanze: Ihr fahrt als Lanze aus Licht durch die Reihen Eurer Feinde.")),
    at(st(SunBlade, "sk_holy", "Mittagsglut", 0, 1, 3, SchoolDamage(Ho, 4.0), G::Star, Ho, "+4 % Heiligschaden pro Rang.")),
    at(st(SunBlade, "sk_hp", "Sonnenleib", 0, 2, 3, Health(4.0), G::Heart, Ho, "+4 % maximale Gesundheit pro Rang.")),
    at(needs(st(SunBlade, "sk_lance2", "Gleißende Spitze", 1, 0, 3, AbilityDamage(Ab::RadiantLance, 12.0), G::Beam, Ho, "Strahlenlanze verursacht 12 % mehr Schaden pro Rang."), "sk_lance")),
    at(st(SunBlade, "sk_crit", "Blendendes Licht", 1, 2, 2, Crit(2.0), G::Eye, Ho, "+2 % kritische Trefferchance pro Rang.")),
    at(st(SunBlade, "sk_rage", "Glühender Zorn", 2, 0, 3, Regen(8.0), G::Fist, Fi, "Ihr erzeugt 8 % mehr Wut pro Rang.")),
    at(st(SunBlade, "sk_judge", "Richtspruch", 2, 1, 1, Grants(Ab::Judgment), G::Ascend, Ho, "Erlernt Richtspruch: eine Säule aus Licht stürzt auf den Zielort und betäubt, wen sie trifft.")),
    at(st(SunBlade, "sk_armor", "Sonnenpanzer", 2, 2, 3, Armor(2.0), G::Shield, Ho, "−2 % erlittener Schaden pro Rang.")),
    at(needs(st(SunBlade, "sk_glow", "Sonnenglut", 3, 0, 1, Flag(TalentFlag::SolarGlow), G::Ascend, Ho, "Strahlenlanze heilt Euch um 20 % des Schadens, den sie anrichtet."), "sk_judge")),
    at(needs(st(SunBlade, "sk_judge2", "Endgültiges Urteil", 3, 1, 3, AbilityDamage(Ab::Judgment, 12.0), G::Ascend, Ho, "Richtspruch verursacht 12 % mehr Schaden pro Rang."), "sk_judge")),
    at(st(SunBlade, "sk_all", "Zenit", 3, 2, 2, AllDamage(3.0), G::Crown, Ho, "+3 % Schaden pro Rang.")),
    at(st(SunBlade, "sk_judgecd", "Rasches Urteil", 4, 0, 2, Cooldown(Ab::Judgment, 5.0), G::Ascend, Ho, "Abklingzeit von Richtspruch −5 Sek. pro Rang.")),
    at(needs(st(SunBlade, "sk_nova", "Supernova", 4, 1, 1, Grants(Ab::Supernova), G::Burst, Ho, "Erlernt Supernova: Ihr brecht als Sonne auf und verbrennt alles um Euch."), "sk_judge2")),
    // ================================================================ Krieger · Erdenbrecher
    at(st(EarthBreaker, "eb_spires", "Erdspitzen", 0, 0, 1, Grants(Ab::EarthenSpires), G::Spikes, Ph, "Erlernt Erdspitzen: Spitzen aus Fels fahren in einer Linie vor Euch aus dem Boden.")),
    at(st(EarthBreaker, "eb_phys", "Felsenfaust", 0, 1, 3, SchoolDamage(Ph, 3.0), G::Fist, Ph, "+3 % körperlicher Schaden pro Rang.")),
    at(st(EarthBreaker, "eb_hp", "Steinhaut", 0, 2, 3, Armor(2.0), G::Shield, Ph, "−2 % erlittener Schaden pro Rang.")),
    at(needs(st(EarthBreaker, "eb_spires2", "Spitzer Fels", 1, 0, 3, AbilityDamage(Ab::EarthenSpires, 12.0), G::Spikes, Ph, "Erdspitzen verursacht 12 % mehr Schaden pro Rang."), "eb_spires")),
    at(st(EarthBreaker, "eb_health", "Bergesleib", 1, 2, 3, Health(5.0), G::Heart, Ph, "+5 % maximale Gesundheit pro Rang.")),
    at(st(EarthBreaker, "eb_haste", "Rollender Stein", 2, 0, 3, Haste(2.0), G::Boot, Ph, "+2 % Tempo pro Rang.")),
    at(st(EarthBreaker, "eb_heave", "Aufbruch", 2, 1, 1, Grants(Ab::Upheaval), G::Quake, Ph, "Erlernt Aufbruch: Schollen aus Fels bäumen sich am Zielort auf und betäuben, wen sie treffen.")),
    at(st(EarthBreaker, "eb_spirescd", "Unruhiger Boden", 2, 2, 2, Cooldown(Ab::EarthenSpires, 2.0), G::Spikes, Ph, "Abklingzeit von Erdspitzen −2 Sek. pro Rang.")),
    at(needs(st(EarthBreaker, "eb_after", "Nachbeben", 3, 0, 1, Flag(TalentFlag::Aftershock), G::Quake, Ph, "Erdspitzen und Aufbruch beben eine Sekunde später nach: noch einmal 40 % ihres Schadens."), "eb_heave")),
    at(needs(st(EarthBreaker, "eb_heave2", "Schwere Schollen", 3, 1, 3, AbilityDamage(Ab::Upheaval, 12.0), G::Quake, Ph, "Aufbruch verursacht 12 % mehr Schaden pro Rang."), "eb_heave")),
    at(st(EarthBreaker, "eb_all", "Gewalt des Berges", 3, 2, 2, AllDamage(3.0), G::Crown, Ph, "+3 % Schaden pro Rang.")),
    at(st(EarthBreaker, "eb_heavecd", "Ruheloser Fels", 4, 0, 2, Cooldown(Ab::Upheaval, 4.0), G::Quake, Ph, "Abklingzeit von Aufbruch −4 Sek. pro Rang.")),
    at(needs(st(EarthBreaker, "eb_fissure", "Glutspalte", 4, 1, 1, Grants(Ab::Fissure), G::Boil, Fi, "Erlernt Glutspalte: die Erde reißt vor Euch auf und blutet Glut."), "eb_heave2")),
    // ================================================================ Magier · Frostfürst
    at(st(FrostLord, "ff_lance", "Eislanze", 0, 0, 1, Grants(Ab::FrostLance), G::Snowflake, Fr, "Erlernt Eislanze: eine Lanze aus Eis durchbohrt jeden Gegner auf ihrem Weg.")),
    at(st(FrostLord, "ff_frost", "Ewiges Eis", 0, 1, 3, SchoolDamage(Fr, 4.0), G::Snowflake, Fr, "+4 % Frostschaden pro Rang.")),
    at(st(FrostLord, "ff_crit", "Klirrende Kälte", 0, 2, 3, Crit(1.5), G::Star, Fr, "+1,5 % kritische Trefferchance pro Rang.")),
    at(needs(st(FrostLord, "ff_lance2", "Gehärtete Spitze", 1, 0, 3, AbilityDamage(Ab::FrostLance, 10.0), G::Snowflake, Fr, "Eislanze verursacht 10 % mehr Schaden pro Rang."), "ff_lance")),
    at(st(FrostLord, "ff_cast", "Schnelles Eis", 1, 2, 2, CastTime(Ab::FrostLance, 0.25), G::Hourglass, Fr, "Zauberzeit von Eislanze −0,25 Sek. pro Rang.")),
    at(st(FrostLord, "ff_regen", "Schmelzwasser", 2, 0, 3, Regen(8.0), G::Drop, Fr, "+8 % Manaregeneration pro Rang.")),
    at(st(FrostLord, "ff_crown", "Gletscherkrone", 2, 1, 1, Grants(Ab::GlacialCrown), G::Crown, Fr, "Erlernt Gletscherkrone: eine Krone aus Eis wächst am Zielort und hält die Gegner darin fest.")),
    at(st(FrostLord, "ff_hp", "Winterleib", 2, 2, 3, Health(4.0), G::Heart, Fr, "+4 % maximale Gesundheit pro Rang.")),
    at(needs(st(FrostLord, "ff_shatter", "Splitterfrost", 3, 0, 1, Flag(TalentFlag::ShatterFrost), G::Shard, Fr, "Eislanze verursacht an festgehaltenen, eingefrorenen oder verlangsamten Gegnern 30 % mehr Schaden."), "ff_crown")),
    at(needs(st(FrostLord, "ff_crown2", "Krone des Winters", 3, 1, 3, AbilityDamage(Ab::GlacialCrown, 12.0), G::Crown, Fr, "Gletscherkrone verursacht 12 % mehr Schaden pro Rang."), "ff_crown")),
    at(st(FrostLord, "ff_all", "Herrschaft des Winters", 3, 2, 2, AllDamage(3.0), G::Crown, Fr, "+3 % Schaden pro Rang.")),
    at(st(FrostLord, "ff_crowncd", "Wachsendes Eis", 4, 0, 2, Cooldown(Ab::GlacialCrown, 4.0), G::Crown, Fr, "Abklingzeit von Gletscherkrone −4 Sek. pro Rang.")),
    at(needs(st(FrostLord, "ff_zero", "Absoluter Nullpunkt", 4, 1, 1, Grants(Ab::AbsoluteZero), G::IceTrap, Fr, "Erlernt Absoluter Nullpunkt: alles um Euch erstarrt und zerspringt."), "ff_crown2")),
    // ================================================================ Magier · Phönixrufer
    at(st(PhoenixCaller, "pr_phoenix", "Phönix", 0, 0, 1, Grants(Ab::Phoenix), G::Feather, Fi, "Erlernt Phönix: ein Vogel aus Feuer fliegt durch Eure Feinde und setzt sie in Brand.")),
    at(st(PhoenixCaller, "pr_fire", "Glutherz", 0, 1, 3, SchoolDamage(Fi, 4.0), G::Flame, Fi, "+4 % Feuerschaden pro Rang.")),
    at(st(PhoenixCaller, "pr_crit", "Funkenflug", 0, 2, 3, Crit(1.5), G::Star, Fi, "+1,5 % kritische Trefferchance pro Rang.")),
    at(needs(st(PhoenixCaller, "pr_phoenix2", "Lodernde Schwingen", 1, 0, 3, AbilityDamage(Ab::Phoenix, 10.0), G::Feather, Fi, "Phönix verursacht 10 % mehr Schaden pro Rang."), "pr_phoenix")),
    at(st(PhoenixCaller, "pr_haste", "Hitzeflimmern", 1, 2, 2, Haste(2.5), G::Hourglass, Fi, "+2,5 % Tempo pro Rang.")),
    at(st(PhoenixCaller, "pr_regen", "Glimmende Asche", 2, 0, 3, Regen(8.0), G::Drop, Fi, "+8 % Manaregeneration pro Rang.")),
    at(st(PhoenixCaller, "pr_portal", "Glutportal", 2, 1, 1, Grants(Ab::FirePortal), G::Ring, Fi, "Erlernt Glutportal: ein Tor aus Feuer öffnet sich über dem Zielort und lässt Glut regnen.")),
    at(st(PhoenixCaller, "pr_hp", "Feuerfeste Haut", 2, 2, 3, Health(4.0), G::Heart, Fi, "+4 % maximale Gesundheit pro Rang.")),
    at(needs(st(PhoenixCaller, "pr_rebirth", "Wiedergeburt", 3, 0, 1, Flag(TalentFlag::Rebirth), G::Feather, Fi, "Der Phönix kehrt um und fliegt noch einmal durch die Feinde: 50 % seines Schadens."), "pr_portal")),
    at(needs(st(PhoenixCaller, "pr_portal2", "Weites Tor", 3, 1, 3, AbilityDamage(Ab::FirePortal, 12.0), G::Ring, Fi, "Glutportal verursacht 12 % mehr Schaden pro Rang."), "pr_portal")),
    at(st(PhoenixCaller, "pr_all", "Flammenseele", 3, 2, 2, AllDamage(3.0), G::Crown, Fi, "+3 % Schaden pro Rang.")),
    at(st(PhoenixCaller, "pr_portalcd", "Offene Tore", 4, 0, 2, Cooldown(Ab::FirePortal, 4.0), G::Ring, Fi, "Abklingzeit von Glutportal −4 Sek. pro Rang.")),
    at(needs(st(PhoenixCaller, "pr_tornado", "Flammenwirbel", 4, 1, 1, Grants(Ab::FireTornado), G::Tornado, Fi, "Erlernt Flammenwirbel: ein Wirbel aus Feuer reißt die Feinde zu sich und verbrennt sie."), "pr_portal2")),
    // ================================================================ Waldläufer · Windläufer
    at(st(WindRunner, "wl_slash", "Windschnitt", 0, 0, 1, Grants(Ab::WindSlash), G::Swirl, Na, "Erlernt Windschnitt: eine Klinge aus Wind schneidet in einer Linie durch Eure Feinde und wirft sie zurück.")),
    at(st(WindRunner, "wl_nature", "Scharfer Wind", 0, 1, 3, SchoolDamage(Na, 4.0), G::Leaf, Na, "+4 % Naturschaden pro Rang.")),
    at(st(WindRunner, "wl_speed", "Leichtfuß", 0, 2, 3, Speed(3.0), G::Boot, Na, "+3 % Bewegungstempo pro Rang.")),
    at(needs(st(WindRunner, "wl_slash2", "Schneidende Böe", 1, 0, 3, AbilityDamage(Ab::WindSlash, 12.0), G::Swirl, Na, "Windschnitt verursacht 12 % mehr Schaden pro Rang."), "wl_slash")),
    at(st(WindRunner, "wl_slashcd", "Rastloser Wind", 1, 2, 2, Cooldown(Ab::WindSlash, 1.5), G::Swirl, Na, "Abklingzeit von Windschnitt −1,5 Sek. pro Rang.")),
    at(st(WindRunner, "wl_haste", "Atem des Sturms", 2, 0, 3, Haste(2.0), G::Hourglass, Na, "+2 % Tempo pro Rang.")),
    at(st(WindRunner, "wl_cyclone", "Zyklon", 2, 1, 1, Grants(Ab::Cyclone), G::Tornado, Na, "Erlernt Zyklon: ein Wirbelsturm zieht über das Feld und reißt die Feinde mit.")),
    at(st(WindRunner, "wl_crit", "Falkenblick", 2, 2, 3, Crit(1.5), G::Eye, Na, "+1,5 % kritische Trefferchance pro Rang.")),
    at(needs(st(WindRunner, "wl_tail", "Rückenwind", 3, 0, 1, Flag(TalentFlag::Tailwind), G::Boot, Na, "Jede Fertigkeit des Windläufers gibt Euch 4 Sek. lang 30 % Bewegungstempo."), "wl_cyclone")),
    at(needs(st(WindRunner, "wl_cyclone2", "Tosender Sturm", 3, 1, 3, AbilityDamage(Ab::Cyclone, 12.0), G::Tornado, Na, "Zyklon verursacht 12 % mehr Schaden pro Rang."), "wl_cyclone")),
    at(st(WindRunner, "wl_all", "Herr der Winde", 3, 2, 2, AllDamage(3.0), G::Crown, Na, "+3 % Schaden pro Rang.")),
    at(st(WindRunner, "wl_cyclonecd", "Sturmzeit", 4, 0, 2, Cooldown(Ab::Cyclone, 4.0), G::Tornado, Na, "Abklingzeit von Zyklon −4 Sek. pro Rang.")),
    at(needs(st(WindRunner, "wl_devils", "Staubteufel", 4, 1, 1, Grants(Ab::DustDevils), G::Swirl, Ph, "Erlernt Staubteufel: vier Wirbel aus Staub jagen Eure Feinde."), "wl_cyclone2")),
    // ================================================================ Waldläufer · Donnerschütze
    at(st(ThunderShot, "ds_lance", "Sturmlanze", 0, 0, 1, Grants(Ab::StormLance), G::Bolt, Na, "Erlernt Sturmlanze: eine Lanze aus Blitz fährt durch alle Feinde auf ihrem Weg.")),
    at(st(ThunderShot, "ds_nature", "Geladene Luft", 0, 1, 3, SchoolDamage(Na, 4.0), G::Bolt, Na, "+4 % Naturschaden pro Rang.")),
    at(st(ThunderShot, "ds_crit", "Zuckender Blick", 0, 2, 3, Crit(1.5), G::Eye, Na, "+1,5 % kritische Trefferchance pro Rang.")),
    at(needs(st(ThunderShot, "ds_lance2", "Heller Blitz", 1, 0, 3, AbilityDamage(Ab::StormLance, 12.0), G::Bolt, Na, "Sturmlanze verursacht 12 % mehr Schaden pro Rang."), "ds_lance")),
    at(st(ThunderShot, "ds_lancecd", "Schnelle Entladung", 1, 2, 2, Cooldown(Ab::StormLance, 1.5), G::Clock, Na, "Abklingzeit von Sturmlanze −1,5 Sek. pro Rang.")),
    at(st(ThunderShot, "ds_regen", "Spannung", 2, 0, 3, Regen(8.0), G::Drop, Na, "Ihr gewinnt 8 % mehr Fokus pro Rang.")),
    at(st(ThunderShot, "ds_snare", "Voltschlinge", 2, 1, 1, Grants(Ab::VoltaicSnare), G::Web, Na, "Erlernt Voltschlinge: eine Schlinge aus Blitz hält jeden am Zielort fest und schockt ihn.")),
    at(st(ThunderShot, "ds_hp", "Geerdet", 2, 2, 3, Health(4.0), G::Heart, Na, "+4 % maximale Gesundheit pro Rang.")),
    at(needs(st(ThunderShot, "ds_over", "Überladung", 3, 0, 1, Flag(TalentFlag::Overload), G::Bolt, Na, "Sturmlanze springt danach auf zwei weitere Gegner: je 50 % ihres Schadens."), "ds_snare")),
    at(needs(st(ThunderShot, "ds_snare2", "Starke Schlinge", 3, 1, 3, AbilityDamage(Ab::VoltaicSnare, 12.0), G::Web, Na, "Voltschlinge verursacht 12 % mehr Schaden pro Rang."), "ds_snare")),
    at(st(ThunderShot, "ds_all", "Gewitterjäger", 3, 2, 2, AllDamage(3.0), G::Crown, Na, "+3 % Schaden pro Rang.")),
    at(st(ThunderShot, "ds_snarecd", "Gespannte Fäden", 4, 0, 2, Cooldown(Ab::VoltaicSnare, 4.0), G::Web, Na, "Abklingzeit von Voltschlinge −4 Sek. pro Rang.")),
    at(needs(st(ThunderShot, "ds_strike", "Donnerhall", 4, 1, 1, Grants(Ab::Thunderstrike), G::Cloud, Na, "Erlernt Donnerhall: Blitz um Blitz fährt in die Feinde am Zielort."), "ds_snare2")),
    // ================================================================ Schamane · Gezeitenrufer
    at(st(TideCaller, "gr_lance", "Gezeitenlanze", 0, 0, 1, Grants(Ab::TidalLance), G::Wave, Fr, "Erlernt Gezeitenlanze: eine Lanze aus Wasser durchschlägt die Reihen der Feinde.")),
    at(st(TideCaller, "gr_frost", "Kalte Tiefe", 0, 1, 3, SchoolDamage(Fr, 4.0), G::Drop, Fr, "+4 % Frostschaden pro Rang.")),
    at(st(TideCaller, "gr_hp", "Zähes Meer", 0, 2, 3, Health(4.0), G::Heart, Fr, "+4 % maximale Gesundheit pro Rang.")),
    at(needs(st(TideCaller, "gr_lance2", "Reißende Strömung", 1, 0, 3, AbilityDamage(Ab::TidalLance, 12.0), G::Wave, Fr, "Gezeitenlanze verursacht 12 % mehr Schaden pro Rang."), "gr_lance")),
    at(st(TideCaller, "gr_crit", "Gischt", 1, 2, 2, Crit(2.0), G::Star, Fr, "+2 % kritische Trefferchance pro Rang.")),
    at(st(TideCaller, "gr_regen", "Ebbe und Flut", 2, 0, 3, Regen(8.0), G::Drop, Fr, "+8 % Manaregeneration pro Rang.")),
    at(st(TideCaller, "gr_kraken", "Krakenkrone", 2, 1, 1, Grants(Ab::KrakenCrown), G::Spikes, Fr, "Erlernt Krakenkrone: die Arme des Kraken brechen am Zielort aus dem Boden und halten die Feinde fest.")),
    at(st(TideCaller, "gr_armor", "Muschelpanzer", 2, 2, 3, Armor(2.0), G::Shield, Fr, "−2 % erlittener Schaden pro Rang.")),
    at(needs(st(TideCaller, "gr_heal", "Heilende Flut", 3, 0, 1, Flag(TalentFlag::HealingTide), G::Drop, Fr, "Gezeitenlanze und Flutwelle heilen Euch und Eure Gefährten in der Nähe um 4 % ihrer maximalen Gesundheit."), "gr_kraken")),
    at(needs(st(TideCaller, "gr_kraken2", "Griff der Tiefe", 3, 1, 3, AbilityDamage(Ab::KrakenCrown, 12.0), G::Spikes, Fr, "Krakenkrone verursacht 12 % mehr Schaden pro Rang."), "gr_kraken")),
    at(st(TideCaller, "gr_all", "Macht der Gezeiten", 3, 2, 2, AllDamage(3.0), G::Crown, Fr, "+3 % Schaden pro Rang.")),
    at(st(TideCaller, "gr_krakencd", "Hungrige Tiefe", 4, 0, 2, Cooldown(Ab::KrakenCrown, 4.0), G::Spikes, Fr, "Abklingzeit von Krakenkrone −4 Sek. pro Rang.")),
    at(needs(st(TideCaller, "gr_tsunami", "Flutwelle", 4, 1, 1, Grants(Ab::Tsunami), G::Wave, Na, "Erlernt Flutwelle: eine gewaltige Welle reißt die Feinde vor Euch fort."), "gr_kraken2")),
    // ================================================================ Schamane · Vulkanrufer
    at(st(VolcanoCaller, "vr_geyser", "Lavageysir", 0, 0, 1, Grants(Ab::LavaGeyser), G::Boil, Fi, "Erlernt Lavageysir: Lava bricht unter den Feinden aus dem Boden und bleibt glühend liegen.")),
    at(st(VolcanoCaller, "vr_fire", "Magma im Blut", 0, 1, 3, SchoolDamage(Fi, 4.0), G::Flame, Fi, "+4 % Feuerschaden pro Rang.")),
    at(st(VolcanoCaller, "vr_crit", "Funkenregen", 0, 2, 3, Crit(1.5), G::Star, Fi, "+1,5 % kritische Trefferchance pro Rang.")),
    at(needs(st(VolcanoCaller, "vr_geyser2", "Heiße Quelle", 1, 0, 3, AbilityDamage(Ab::LavaGeyser, 12.0), G::Boil, Fi, "Lavageysir verursacht 12 % mehr Schaden pro Rang."), "vr_geyser")),
    at(st(VolcanoCaller, "vr_geysercd", "Brodelnder Grund", 1, 2, 2, Cooldown(Ab::LavaGeyser, 1.5), G::Clock, Fi, "Abklingzeit von Lavageysir −1,5 Sek. pro Rang.")),
    at(st(VolcanoCaller, "vr_regen", "Erdwärme", 2, 0, 3, Regen(8.0), G::Drop, Fi, "+8 % Manaregeneration pro Rang.")),
    at(st(VolcanoCaller, "vr_crown", "Schlackenkranz", 2, 1, 1, Grants(Ab::PyreCrown), G::Crown, Fi, "Erlernt Schlackenkranz: ein Kranz aus glühendem Gestein bricht um den Zielort auf.")),
    at(st(VolcanoCaller, "vr_hp", "Basaltleib", 2, 2, 3, Health(4.0), G::Heart, Fi, "+4 % maximale Gesundheit pro Rang.")),
    at(needs(st(VolcanoCaller, "vr_after", "Nachglut", 3, 0, 1, Flag(TalentFlag::Afterglow), G::Boil, Fi, "Die Lava des Lavageysirs und die Glut der Glutkrone glühen 50 % länger."), "vr_crown")),
    at(needs(st(VolcanoCaller, "vr_crown2", "Feuerkranz", 3, 1, 3, AbilityDamage(Ab::PyreCrown, 12.0), G::Crown, Fi, "Schlackenkranz verursacht 12 % mehr Schaden pro Rang."), "vr_crown")),
    at(st(VolcanoCaller, "vr_all", "Zorn des Berges", 3, 2, 2, AllDamage(3.0), G::Crown, Fi, "+3 % Schaden pro Rang.")),
    at(st(VolcanoCaller, "vr_crowncd", "Unruhiger Vulkan", 4, 0, 2, Cooldown(Ab::PyreCrown, 4.0), G::Crown, Fi, "Abklingzeit von Schlackenkranz −4 Sek. pro Rang.")),
    at(needs(st(VolcanoCaller, "vr_cinder", "Aschefall", 4, 1, 1, Grants(Ab::CinderFall), G::Meteor, Fi, "Erlernt Aschefall: ein Stein aus Asche und Feuer stürzt vom Himmel."), "vr_crown2")),
    // ================================================================ Druide · Polarlichthüter
    at(st(AuroraKeeper, "ph_veil", "Polarlichtschleier", 0, 0, 1, Grants(Ab::AuroraVeil), G::Veil, Ho, "Erlernt Polarlichtschleier: ein Vorhang aus Polarlicht heilt, wer darunter steht.")),
    at(st(AuroraKeeper, "ph_holy", "Nordlicht", 0, 1, 3, SchoolDamage(Ho, 4.0), G::Star, Ho, "+4 % Heiligschaden und Heilung pro Rang.")),
    at(st(AuroraKeeper, "ph_hp", "Lebenskraft", 0, 2, 3, Health(4.0), G::Heart, Ho, "+4 % maximale Gesundheit pro Rang.")),
    at(needs(st(AuroraKeeper, "ph_veil2", "Heller Ruß", 1, 0, 3, AbilityDamage(Ab::AuroraVeil, 12.0), G::Veil, Ho, "Polarlichtschleier heilt 12 % mehr pro Rang."), "ph_veil")),
    at(st(AuroraKeeper, "ph_veilcd", "Lange Nächte", 1, 2, 2, Cooldown(Ab::AuroraVeil, 3.0), G::Clock, Ho, "Abklingzeit von Polarlichtschleier −3 Sek. pro Rang.")),
    at(st(AuroraKeeper, "ph_regen", "Stilles Licht", 2, 0, 3, Regen(8.0), G::Drop, Ho, "+8 % Manaregeneration pro Rang.")),
    at(st(AuroraKeeper, "ph_gate", "Grünes Tor", 2, 1, 1, Grants(Ab::VerdantGate), G::Tree, Na, "Erlernt Grünes Tor: ein Tor aus Ranken lässt Leben in die Welt strömen.")),
    at(st(AuroraKeeper, "ph_armor", "Rindenhaut", 2, 2, 3, Armor(2.0), G::Shield, Na, "−2 % erlittener Schaden pro Rang.")),
    at(needs(st(AuroraKeeper, "ph_ward", "Lichtschild", 3, 0, 1, Flag(TalentFlag::LightWard), G::Ward, Ho, "Polarlichtschleier legt um jeden, den er heilt, einen Schild von 5 % seiner maximalen Gesundheit (höchstens einmal je 6 Sek.)."), "ph_gate")),
    at(needs(st(AuroraKeeper, "ph_gate2", "Weit offenes Tor", 3, 1, 3, AbilityDamage(Ab::VerdantGate, 12.0), G::Tree, Na, "Grünes Tor heilt und schadet 12 % mehr pro Rang."), "ph_gate")),
    at(st(AuroraKeeper, "ph_all", "Glanz des Nordens", 3, 2, 2, AllDamage(3.0), G::Crown, Ho, "+3 % Schaden und Heilung pro Rang.")),
    at(st(AuroraKeeper, "ph_gatecd", "Ewiges Grün", 4, 0, 2, Cooldown(Ab::VerdantGate, 6.0), G::Clock, Na, "Abklingzeit von Grünes Tor −6 Sek. pro Rang.")),
    at(needs(st(AuroraKeeper, "ph_aegis", "Ägide", 4, 1, 1, Grants(Ab::Aegis), G::Tower, Ho, "Erlernt Ägide: eine Kuppel aus Licht schützt Euch und Eure Gefährten."), "ph_gate2")),
    // ================================================================ Druide · Wetterwächter
    at(st(WeatherWarden, "ww_sphere", "Wetterleuchten", 0, 0, 1, Grants(Ab::ElectricSphere), G::Orb, Na, "Erlernt Wetterleuchten: eine Kugel aus Blitz schwebt über dem Zielort und schlägt in die Feinde.")),
    at(st(WeatherWarden, "ww_nature", "Gewitterluft", 0, 1, 3, SchoolDamage(Na, 4.0), G::Bolt, Na, "+4 % Naturschaden pro Rang.")),
    at(st(WeatherWarden, "ww_crit", "Wetterauge", 0, 2, 3, Crit(1.5), G::Eye, Na, "+1,5 % kritische Trefferchance pro Rang.")),
    at(needs(st(WeatherWarden, "ww_sphere2", "Helles Leuchten", 1, 0, 3, AbilityDamage(Ab::ElectricSphere, 12.0), G::Orb, Na, "Wetterleuchten verursacht 12 % mehr Schaden pro Rang."), "ww_sphere")),
    at(st(WeatherWarden, "ww_haste", "Aufziehender Sturm", 1, 2, 2, Haste(2.5), G::Hourglass, Na, "+2,5 % Tempo pro Rang.")),
    at(st(WeatherWarden, "ww_regen", "Regenzeit", 2, 0, 3, Regen(8.0), G::Drop, Na, "+8 % Manaregeneration pro Rang.")),
    at(st(WeatherWarden, "ww_blizzard", "Schneesturm", 2, 1, 1, Grants(Ab::Blizzard), G::Snowflake, Na, "Erlernt Schneesturm: ein Sturm aus Schnee und Eis hüllt den Zielort ein.")),
    at(st(WeatherWarden, "ww_hp", "Wetterfest", 2, 2, 3, Health(4.0), G::Heart, Na, "+4 % maximale Gesundheit pro Rang.")),
    at(needs(st(WeatherWarden, "ww_sense", "Wetterfühligkeit", 3, 0, 1, Flag(TalentFlag::WeatherSense), G::Cloud, Na, "Das Unwetter schlägt 50 % öfter zu, und Wetterleuchten trifft einen Gegner mehr."), "ww_blizzard")),
    at(needs(st(WeatherWarden, "ww_blizzard2", "Bitterer Frost", 3, 1, 3, AbilityDamage(Ab::Blizzard, 12.0), G::Snowflake, Na, "Schneesturm verursacht 12 % mehr Schaden pro Rang."), "ww_blizzard")),
    at(st(WeatherWarden, "ww_all", "Herr des Wetters", 3, 2, 2, AllDamage(3.0), G::Crown, Na, "+3 % Schaden pro Rang.")),
    at(st(WeatherWarden, "ww_blizzardcd", "Langer Winter", 4, 0, 2, Cooldown(Ab::Blizzard, 4.0), G::Clock, Na, "Abklingzeit von Schneesturm −4 Sek. pro Rang.")),
    at(needs(st(WeatherWarden, "ww_storm", "Unwetter", 4, 1, 1, Grants(Ab::StormFront), G::Cloud, Na, "Erlernt Unwetter: ein Gewitter bricht über Euch los und schlägt Blitz um Blitz in die Feinde."), "ww_blizzard2")),
    // ================================================================ Totenbeschwörer · Leerenrufer
    at(st(VoidCaller, "lr_rift", "Aschenriss", 0, 0, 1, Grants(Ab::Rift), G::Void, Sh, "Erlernt Aschenriss: die Welt reißt in einer Linie vor Euch auf.")),
    at(st(VoidCaller, "lr_shadow", "Kalte Tiefe", 0, 1, 3, SchoolDamage(Sh, 4.0), G::Skull, Sh, "+4 % Schattenschaden pro Rang.")),
    at(st(VoidCaller, "lr_crit", "Blick ins Nichts", 0, 2, 3, Crit(1.5), G::Eye, Sh, "+1,5 % kritische Trefferchance pro Rang.")),
    at(needs(st(VoidCaller, "lr_rift2", "Tiefer Riss", 1, 0, 3, AbilityDamage(Ab::Rift, 12.0), G::Void, Sh, "Aschenriss verursacht 12 % mehr Schaden pro Rang."), "lr_rift")),
    at(st(VoidCaller, "lr_riftcd", "Dünner Ruß", 1, 2, 2, Cooldown(Ab::Rift, 2.0), G::Clock, Sh, "Abklingzeit von Aschenriss −2 Sek. pro Rang.")),
    at(st(VoidCaller, "lr_regen", "Hunger der Tiefe", 2, 0, 3, Regen(8.0), G::Drop, Sh, "+8 % Manaregeneration pro Rang.")),
    at(st(VoidCaller, "lr_sing", "Singularität", 2, 1, 1, Grants(Ab::Singularity), G::Vortex, Sh, "Erlernt Singularität: ein Punkt der Tiefe reißt alle Feinde zu sich und fällt in sich zusammen.")),
    at(st(VoidCaller, "lr_hp", "Aschener Leib", 2, 2, 3, Health(4.0), G::Heart, Sh, "+4 % maximale Gesundheit pro Rang.")),
    at(needs(st(VoidCaller, "lr_horizon", "Ereignishorizont", 3, 0, 1, Flag(TalentFlag::EventHorizon), G::Vortex, Sh, "Wenn die Singularität in sich zusammenfällt, trifft sie 50 % härter und betäubt 2 Sek. lang."), "lr_sing")),
    at(needs(st(VoidCaller, "lr_sing2", "Schwerer Punkt", 3, 1, 3, AbilityDamage(Ab::Singularity, 12.0), G::Vortex, Sh, "Singularität verursacht 12 % mehr Schaden pro Rang."), "lr_sing")),
    at(st(VoidCaller, "lr_all", "Fürst der Tiefe", 3, 2, 2, AllDamage(3.0), G::Crown, Sh, "+3 % Schaden pro Rang.")),
    at(st(VoidCaller, "lr_singcd", "Ewiges Fallen", 4, 0, 2, Cooldown(Ab::Singularity, 5.0), G::Clock, Sh, "Abklingzeit von Singularität −5 Sek. pro Rang.")),
    at(needs(st(VoidCaller, "lr_flame", "Schwarze Flamme", 4, 1, 1, Grants(Ab::BlackFlame), G::Flame, Sh, "Erlernt Schwarze Flamme: schwarzes Feuer frisst sich durch das Ziel und die Feinde um es."), "lr_sing2")),
    // ================================================================ Totenbeschwörer · Säurebeschwörer
    at(st(AcidCaller, "sb_bloom", "Giftblüte", 0, 0, 1, Grants(Ab::ToxicBloom), G::Flower, Na, "Erlernt Giftblüte: eine Blüte aus Gift platzt am Zielort auf.")),
    at(st(AcidCaller, "sb_nature", "Ätzender Saft", 0, 1, 3, SchoolDamage(Na, 4.0), G::Drop, Na, "+4 % Naturschaden pro Rang.")),
    at(st(AcidCaller, "sb_hp", "Sumpfleib", 0, 2, 3, Health(4.0), G::Heart, Na, "+4 % maximale Gesundheit pro Rang.")),
    at(needs(st(AcidCaller, "sb_bloom2", "Giftige Pracht", 1, 0, 3, AbilityDamage(Ab::ToxicBloom, 12.0), G::Flower, Na, "Giftblüte verursacht 12 % mehr Schaden pro Rang."), "sb_bloom")),
    at(st(AcidCaller, "sb_crit", "Fauliger Atem", 1, 2, 2, Crit(2.0), G::Star, Na, "+2 % kritische Trefferchance pro Rang.")),
    at(st(AcidCaller, "sb_regen", "Moorquelle", 2, 0, 3, Regen(8.0), G::Drop, Na, "+8 % Manaregeneration pro Rang.")),
    at(st(AcidCaller, "sb_cloud", "Ätzwolke", 2, 1, 1, Grants(Ab::CorrosionCloud), G::Cloud, Na, "Erlernt Ätzwolke: eine Wolke aus Säure zerfrisst Leib und Rüstung der Feinde.")),
    at(st(AcidCaller, "sb_haste", "Gärung", 2, 2, 3, Haste(2.0), G::Hourglass, Na, "+2 % Tempo pro Rang.")),
    at(needs(st(AcidCaller, "sb_corrode", "Zersetzung", 3, 0, 1, Flag(TalentFlag::Corrode), G::Spore, Na, "Feinde in der Ätzwolke erleiden 10 % mehr Schaden zusätzlich, und das Gift der Giftblüte wirkt doppelt so lange."), "sb_cloud")),
    at(needs(st(AcidCaller, "sb_cloud2", "Dichte Schwaden", 3, 1, 3, AbilityDamage(Ab::CorrosionCloud, 12.0), G::Cloud, Na, "Ätzwolke verursacht 12 % mehr Schaden pro Rang."), "sb_cloud")),
    at(st(AcidCaller, "sb_all", "Herr der Fäulnis", 3, 2, 2, AllDamage(3.0), G::Crown, Na, "+3 % Schaden pro Rang.")),
    at(st(AcidCaller, "sb_cloudcd", "Wabernder Nebel", 4, 0, 2, Cooldown(Ab::CorrosionCloud, 4.0), G::Clock, Na, "Abklingzeit von Ätzwolke −4 Sek. pro Rang.")),
    at(needs(st(AcidCaller, "sb_swarm", "Seuchenschwarm", 4, 1, 1, Grants(Ab::PlagueSwarm), G::Plague, Na, "Erlernt Seuchenschwarm: ein Schwarm aus Gift jagt Eure Feinde."), "sb_cloud2")),
];

#[cfg(test)]
mod tests {
    use super::*;
    // (Emberdawn 3.2: the ascents are Emberwake's and kept as data; they speak of Emberwake's abilities)
    use crate::data::abilities::base_def as def;

    /// Each class has two ascents, each with three abilities of its class at level 40, each taught by a talent of its
    /// tree; the trees are as the ways' (thirteen talents, 28 ranks), and no ability is in two of them.
    #[test]
    fn every_class_has_two_whole_ascents() {
        for class in Class::ALL {
            let ways = of_class(class);
            for w in ways {
                assert!(w.is_ascent());
                let d = w.def();
                assert_eq!(d.class, class);
                for ab in d.skills {
                    let a = def(ab);
                    assert_eq!(a.class, class, "{ab:?}");
                    assert_eq!(a.level, UNLOCK_LEVEL, "{ab:?}");
                    assert!(a.desc.starts_with(&format!("{}. ", d.name)), "{ab:?}: {}", a.desc);
                    let t = crate::data::talents::granted_by(ab).expect("taught");
                    assert_eq!(t.spec, Some(w), "{ab:?}");
                    assert_eq!(ascent_of_ability(ab), Some(w));
                }
                let tree: Vec<_> = asc_talents(w).collect();
                assert_eq!(tree.len(), 13, "{w:?}");
                assert_eq!(tree.iter().map(|t| t.max_rank).sum::<u32>(), 28, "{w:?}");
                assert!(tree.iter().all(|t| t.tree == 4 && t.class == class));
                for t in &tree {
                    if let Some(r) = t.req {
                        let r = crate::data::talents::talent(r).expect("req");
                        assert_eq!(r.spec, Some(w), "{}", t.id);
                        assert!(r.row < t.row, "{}", t.id);
                    }
                }
            }
        }
        assert!(!crate::data::talents::is_spec_talent("sk_lance"));
        assert!(crate::data::talents::is_ascent_talent("sk_lance"));
    }

    #[test]
    fn points_come_from_forty_on_and_beyond_fifty() {
        assert_eq!(points_earned(39, 0), 0);
        assert_eq!(points_earned(40, 0), 1);
        assert_eq!(points_earned(50, 0), 11);
        assert_eq!(points_earned(50, 5), 13);
        assert_eq!(points_earned(50, 400), 28);
        assert_eq!(points_earned(60, 0), 21);
        assert_eq!(points_earned(60, 14), 28);
        assert!(points_earned(60, 0) < 28, "the whole tree only with Glutstufen");
    }
}
