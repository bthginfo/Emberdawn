//! Emberdawn's own skill tree (3.2), in place of Emberwake's talent trees, specialisations, ascents and masteries.
//!
//! Every class has seventeen active skills in six tiers (each tier opens at a level) and six passives. A point comes
//! with every level. A skill is learned with its first point and grows to rank 5 (each rank past the first: +12 %
//! damage). From rank 3 one of two enhancements can be taken (never both). Passives have up to three ranks.
//!
//! Basic skills (tier 1) bring the class's resource, core skills spend it; nothing is cast standing (no cast times)
//! and the shared pause after a skill is short. The skills' behaviour is that of the abilities they are made from
//! (`combat::abilities`); their names, costs, gains and texts here are Emberdawn's (`tuned`).
//!
//! The nodes are `TalentDef`s, so that everything that reads talents (stats, cooldowns, flags) reads these.

use super::abilities::{def, Ab, AbilityDef};
use super::talents::{TalentDef, TalentEffect, TalentFlag};
use super::{Class, School};
use std::sync::OnceLock;

/// The level each tier opens at (tier 0 … 5).
pub const TIER_LEVELS: [u32; 6] = [1, 3, 6, 10, 15, 22];
pub const TIER_NAMES: [&str; 6] = ["Grundfertigkeiten", "Kernfertigkeiten", "Taktik", "Wehr", "Mächte", "Ultimativ"];
/// The levels the six passives open at.
pub const PASSIVE_LEVELS: [u32; 6] = [4, 8, 12, 18, 26, 34];
/// The rank from which an enhancement can be taken.
pub const ENH_RANK: u32 = 3;
pub const SKILL_MAX: u32 = 5;
pub const PASSIVE_MAX: u32 = 3;
/// More damage per rank past the first.
pub const RANK_DMG: f32 = 0.12;

/// One active skill of a class: the ability it is made of, its tier, its Emberdawn name, cost, gain and text.
pub struct Sk {
    pub ab: Ab,
    pub tier: u32,
    pub name: &'static str,
    /// Glut/Fokus: absolute; Essenz: percent of the most there is. `None`: as the ability has it.
    pub cost: Option<f32>,
    /// what using it brings (Essenz: percent)
    pub gain: f32,
    /// its cooldown (`None`: as the ability has it)
    pub cd: Option<f32>,
    pub desc: &'static str,
}

const fn sk(ab: Ab, tier: u32, name: &'static str, cost: Option<f32>, gain: f32, cd: Option<f32>, desc: &'static str) -> Sk {
    Sk { ab, tier, name, cost, gain, cd, desc }
}

/// One passive of a class.
pub struct Pa {
    pub id: &'static str,
    pub name: &'static str,
    pub effect: TalentEffect,
    pub max: u32,
    pub desc: &'static str,
}

const fn pa(id: &'static str, name: &'static str, effect: TalentEffect, max: u32, desc: &'static str) -> Pa {
    Pa { id, name, effect, max, desc }
}

use Ab::*;
use TalentEffect::*;

const G: Option<f32> = Some(0.0);

/// The Aschenbrecher (warrior): blows that fan the Glut, and the Glut spent in great swings.
pub static WARRIOR: &[Sk] = &[
    sk(HeroicStrike, 0, "Glutschlag", G, 14.0, None, "Ein wuchtiger Hieb: {dmg} Schaden. Erzeugt 14 Glut."),
    sk(BladeRush, 0, "Klingenlauf", G, 16.0, Some(5.0), "Ihr stürmt durch Euer Ziel (bis 16 m) und schneidet alles auf dem Weg für {dmg} Schaden. Erzeugt 16 Glut."),
    sk(ShieldThrow, 0, "Schildwurf", G, 10.0, Some(3.0), "Euer Schild trifft das Ziel und springt auf zwei weitere Gegner: {dmg} Schaden. Erzeugt 10 Glut."),
    sk(Cleave, 1, "Aschenschwung", Some(25.0), 0.0, None, "Ein weiter Schwung gegen bis zu vier Gegner vor Euch: je {dmg} Schaden. Kostet 25 Glut."),
    sk(Whirlwind, 1, "Glutwirbel", Some(30.0), 0.0, Some(3.0), "1,5 Sek. lang wirbelt Ihr umher und trefft alles im Umkreis dreimal für je {dmg} Schaden. Kostet 30 Glut."),
    sk(MortalStrike, 1, "Wundhieb", Some(30.0), 0.0, Some(0.0), "Ein gewaltiger Doppelhieb: {dmg} Schaden, das Ziel blutet 8 Sek. für {dot}. Kostet 30 Glut."),
    sk(Charge, 2, "Ansturm", G, 20.0, None, "Ihr stürmt zum Ziel (8–25 m): {dmg} Schaden, 1,5 Sek. betäubt, 20 Glut. Unterbricht Zauber."),
    sk(HeroicLeap, 2, "Aschensprung", None, 0.0, None, "Ihr springt zum Zielort: {dmg} Schaden an allem im Umkreis von 6 m, 1 Sek. betäubt."),
    sk(ThunderClap, 2, "Donnerschlag", Some(15.0), 0.0, None, "Der Boden bebt: {dmg} Schaden im Umkreis von 7 m, 40 % langsamer für 6 Sek."),
    sk(ShieldWall, 3, "Aschenwehr", None, 0.0, None, "8 Sek. lang 60 % weniger erlittener Schaden."),
    sk(Enrage, 3, "Kampfrausch", G, 20.0, None, "12 Sek. lang +20 % Schaden und Tempo. Erzeugt sofort 20 Glut."),
    sk(IronCall, 3, "Eiserner Ruf", G, 20.0, None, "Alle Gegner im Umkreis von 10 m greifen 6 Sek. lang nur Euch an. Erzeugt 20 Glut."),
    sk(EarthenSpires, 4, "Erdspitzen", Some(20.0), 0.0, None, "Felsspitzen fahren 14 m weit vor Euch aus dem Boden: {dmg} Schaden an jedem Gegner in der Linie."),
    sk(Shockwave, 4, "Schockwelle", Some(20.0), 0.0, None, "Eine Welle aus Fels bricht nach vorn: {dmg} Schaden an allem bis 10 m vor Euch, kurz betäubt."),
    sk(Upheaval, 4, "Aufbruch", Some(25.0), 0.0, None, "Schollen bäumen sich am Zielort auf: {dmg} Schaden im Umkreis von 6 m."),
    sk(EmberWrath, 5, "Glutzorn", None, 0.0, None, "15 Sek. lang +30 % Schaden, nicht zu verlangsamen, und jeder Treffer setzt in Brand."),
    sk(UnleashedStorm, 5, "Entfesselter Sturm", Some(30.0), 0.0, None, "4 Sek. lang trefft Ihr jede halbe Sekunde alles im Umkreis von 6 m für {dmg} Schaden."),
];

/// The Funkenwirker (mage): sparks that gather Essenz, and fire, frost and stars it is spent on.
pub static MAGE: &[Sk] = &[
    sk(FireBlast, 0, "Funkenstich", G, 4.0, Some(0.0), "Ein Funke schlägt ins Ziel: {dmg} Feuerschaden, +25 % Krit. Erzeugt 4 % Essenz."),
    sk(Frostbolt, 0, "Frostsplitter", G, 4.0, None, "Ein Splitter aus Eis: {dmg} Frostschaden, 40 % langsamer für 5 Sek. Erzeugt 4 % Essenz."),
    sk(VoidBolt, 0, "Aschenfunke", G, 4.0, None, "Ein Funke aus der Tiefe: {dmg} Schattenschaden, er springt auf einen weiteren Gegner. Erzeugt 4 % Essenz."),
    sk(Fireball, 1, "Glutball", Some(12.0), 0.0, None, "Ein Ball aus Glut: {dmg} Feuerschaden, das Ziel brennt 6 Sek. für {dot}. Kostet 12 % Essenz."),
    sk(Phoenix, 1, "Glutvogel", Some(14.0), 0.0, Some(0.0), "Ein Vogel aus Feuer fliegt 30 m weit durch alle Feinde auf seinem Weg: {dmg} Feuerschaden. Kostet 14 % Essenz."),
    sk(ArcaneExplosion, 1, "Funkenbruch", Some(14.0), 0.0, None, "Eine Welle reiner Magie: {dmg} Arkanschaden an allem im Umkreis von 8 m. Kostet 14 % Essenz."),
    sk(Blink, 2, "Funkensprung", None, 0.0, None, "Ihr springt 14 m nach vorn und löst Euch aus Wurzeln und Betäubung."),
    sk(FrostNova, 2, "Frostring", None, 0.0, None, "Eisige Druckwelle: {dmg} Frostschaden im Umkreis von 9 m, die Gegner frieren 5 Sek. fest."),
    sk(Stasis, 2, "Zeitfessel", None, 0.0, None, "Das Ziel steht 4 Sek. in der Zeit still; dann trifft es alles auf einmal."),
    sk(IceBarrier, 3, "Eispanzer", None, 0.0, None, "Ein Panzer aus Eis fängt 30 Sek. lang bis zu 30 % Eurer Gesundheit an Schaden ab."),
    sk(TimeLeap, 3, "Zeitsprung", None, 0.0, None, "Ihr springt 4 Sek. in Eurer Zeit zurück: an den Ort, mit dem Leben von damals."),
    sk(AstralWeb, 3, "Astralnetz", None, 0.0, None, "Sternenfäden verweben alle Gegner im Umkreis von 8 m um den Zielort 8 Sek. lang: {dmg} Arkanschaden."),
    sk(Flamestrike, 4, "Glutsäule", Some(16.0), 0.0, None, "Eine Säule aus Glut am Zielort: {dmg} Feuerschaden im Umkreis von 7 m, dazu {dot} über 6 Sek."),
    sk(FrostOrb, 4, "Frostsphäre", None, 0.0, None, "Eine Kugel aus Eis rollt 6 Sek. über den Zielort: jede Sekunde {dmg} Frostschaden."),
    sk(StarShards, 4, "Sternsplitter", None, 0.0, None, "Drei Sterne stürzen auf den Zielort: je {dmg} Arkanschaden."),
    sk(Meteor, 5, "Aschenmeteor", None, 0.0, None, "Ein Brocken glühender Asche stürzt vom Himmel: {dmg} Feuerschaden im Umkreis von 9 m."),
    sk(FireTornado, 5, "Flammenwirbel", None, 0.0, None, "Ein Wirbel aus Feuer tobt 8 Sek. am Zielort und reißt alles mit."),
];

/// The Aschenjäger (ranger): quick shots that build Fokus, and volleys that spend it.
pub static RANGER: &[Sk] = &[
    sk(AimedShot, 0, "Kernschuss", G, 14.0, None, "Ein sauberer Schuss: {dmg} Schaden. Erzeugt 14 Fokus."),
    sk(QuickShot, 0, "Hastschuss", G, 10.0, None, "Ein schneller Schuss aus der Bewegung: {dmg} Schaden. Erzeugt 10 Fokus."),
    sk(SerpentSting, 0, "Giftpfeil", G, 8.0, None, "Vergiftet das Ziel: {dmg} Naturschaden über 12 Sek. Erzeugt 8 Fokus."),
    sk(MultiShot, 1, "Fächersalve", Some(30.0), 0.0, None, "Eine Salve auf das Ziel und bis zu vier Gegner daneben: je {dmg} Schaden. Kostet 30 Fokus."),
    sk(PiercingShot, 1, "Bohrpfeil", Some(30.0), 0.0, Some(0.0), "Ein Pfeil, der alles auf seiner Bahn durchschlägt: {dmg} Schaden an jedem Gegner. Kostet 30 Fokus."),
    sk(WindSlash, 1, "Windschnitt", Some(25.0), 0.0, Some(0.0), "Eine Klinge aus Wind schneidet 20 m weit: {dmg} Naturschaden an jedem Gegner. Kostet 25 Fokus."),
    sk(Disengage, 2, "Rückzug", None, 0.0, None, "Ihr springt 12 m zurück."),
    sk(SpikeTrap, 2, "Stachelfalle", None, 0.0, None, "Eine Falle am Zielort schnappt zu, sobald ein Gegner hineintritt: {dmg} Schaden."),
    sk(EntanglingRoots, 2, "Wurzelfalle", None, 0.0, None, "Ranken halten das Ziel 6 Sek. fest: {dmg} Naturschaden pro Sekunde. Unterbricht Zauber."),
    sk(SpiritWolf, 3, "Aschenwolf", None, 0.0, None, "Ein Wolf aus Asche kämpft an Eurer Seite, bis er fällt."),
    sk(Rejuvenation, 3, "Glutbalsam", None, 0.0, None, "Heilt Euch und Euren Begleiter über 12 Sek. um {heal}."),
    sk(DeathMark, 3, "Todesmal", None, 0.0, None, "Das Ziel erleidet 15 Sek. lang 15 % mehr Schaden."),
    sk(ThornVolley, 4, "Dornenhagel", None, 0.0, None, "Ein Hagel aus Dornen: 6-mal {dmg} Schaden im Umkreis von 8 m."),
    sk(Barrage, 4, "Sperrfeuer", None, 0.0, None, "2 Sek. lang acht Pfeile auf das Ziel und alles um es: je {dmg} Schaden."),
    sk(Cyclone, 4, "Zyklon", None, 0.0, None, "Ein Wirbelsturm zieht 6 Sek. lang zum nächsten Feind und reißt alles mit."),
    sk(WildStorm, 5, "Sturm der Wildnis", None, 0.0, None, "12 Sek. lang +40 % Tempo, und jeder Schuss feuert zwei Dornen mit."),
    sk(Minefield, 5, "Minenfeld", None, 0.0, None, "Sechs Minen fliegen um den Zielort und warten auf Gegner."),
];

/// The Sturmrufer (shaman): lightning and embers, the earth and the ancestors.
pub static SHAMAN: &[Sk] = &[
    sk(LightningBolt, 0, "Funkenblitz", G, 4.0, None, "Ein Blitz ins Ziel: {dmg} Naturschaden. Erzeugt 4 % Essenz."),
    sk(EarthShock, 0, "Erdstoß", G, 5.0, Some(2.0), "Die Erde bebt unter dem Ziel: {dmg} Naturschaden. Unterbricht Zauber. Erzeugt 5 % Essenz."),
    sk(FlameShock, 0, "Glutmal", G, 3.0, None, "{dmg} Feuerschaden, das Ziel brennt 12 Sek. für {dot}. Erzeugt 3 % Essenz."),
    sk(ChainLightning, 1, "Kettenblitz", Some(12.0), 0.0, Some(0.0), "Ein Blitz springt auf drei weitere Gegner: {dmg} Naturschaden. Kostet 12 % Essenz."),
    sk(LavaBurst, 1, "Lavastoß", Some(12.0), 0.0, Some(0.0), "Glühende Lava: {dmg} Feuerschaden, gegen ein Ziel mit Glutmal immer kritisch. Kostet 12 % Essenz."),
    sk(Stormstrike, 1, "Sturmhieb", Some(10.0), 0.0, Some(0.0), "Zwei Schläge voller Blitze: zusammen {dmg} Naturschaden. Kostet 10 % Essenz."),
    sk(Thunderstorm, 2, "Donnerwall", None, 0.0, None, "Donner bricht um Euch los: {dmg} Naturschaden im Umkreis von 8 m, die Gegner fliegen zurück."),
    sk(GhostWolf, 2, "Geisterlauf", None, 0.0, None, "15 Sek. lang +40 % Bewegungstempo."),
    sk(EarthbindTotem, 2, "Fesseltotem", None, 0.0, None, "Ein Totem, das 20 Sek. lang alles im Umkreis von 10 m um 50 % verlangsamt."),
    sk(HealingStreamTotem, 3, "Quelltotem", None, 0.0, None, "Ein Totem, das 20 Sek. lang alle 2 Sek. Euch und Eure Gefährten heilt."),
    sk(AncestralWard, 3, "Ahnenschild", None, 0.0, None, "Ein Schild der Ahnen fängt 10 Sek. lang bis zu 20 % Eurer Gesundheit an Schaden ab."),
    sk(SearingTotem, 3, "Gluttotem", None, 0.0, None, "Ein Totem, das 30 Sek. lang alle 2 Sek. einen Feuerblitz für {dmg} schleudert."),
    sk(Earthquake, 4, "Erdbeben", None, 0.0, None, "Die Erde bebt 6 Sek. am Zielort: jede Sekunde {dmg} Naturschaden."),
    sk(BallLightning, 4, "Kugelblitz", None, 0.0, None, "Eine Kugel aus Blitzen treibt zum Ziel und versengt alles unterwegs."),
    sk(LavaGeyser, 4, "Lavageysir", None, 0.0, None, "Lava bricht am Zielort aus dem Boden: {dmg} Feuerschaden."),
    sk(FireElemental, 5, "Feuergeist", None, 0.0, None, "Ein Geist aus Feuer kämpft 30 Sek. an Eurer Seite."),
    sk(ThunderCrown, 5, "Gewitterkrone", None, 0.0, None, "12 Sek. lang schlägt jede Sekunde ein Blitz in einen Gegner um Euch."),
];

/// The Wildwandler (druid): thorns and moonlight, the bear and the wolf.
pub static DRUID: &[Sk] = &[
    sk(Wrath, 0, "Dornenschuss", G, 4.0, None, "Ein Geschoss aus Dornen: {dmg} Naturschaden. Erzeugt 4 % Essenz. Verlässt die Tiergestalt."),
    sk(Maul, 0, "Prankenhieb", None, 4.0, None, "Als Bär: ein schwerer Prankenschlag für {dmg} Schaden (nimmt die Bärengestalt an). Erzeugt 4 % Essenz."),
    sk(Shred, 0, "Zerfetzen", None, 4.0, None, "Als Wolf: {dmg} Schaden, das Ziel blutet 8 Sek. für {dot} (nimmt die Wolfsgestalt an). Erzeugt 4 % Essenz."),
    sk(Moonfire, 1, "Mondglut", Some(10.0), 0.0, None, "Mondlicht brennt auf das Ziel: {dmg} Arkanschaden und {dot} über 12 Sek. Kostet 10 % Essenz."),
    sk(Swipe, 1, "Prankenwirbel", Some(10.0), 0.0, None, "Als Bär: ein weiter Prankenschlag, {dmg} Schaden an allem im Umkreis von 5,5 m. Kostet 10 % Essenz."),
    sk(Starsurge, 1, "Sternensog", Some(12.0), 0.0, Some(0.0), "Ein Sog aus Sternenlicht: {dmg} Arkanschaden. Kostet 12 % Essenz."),
    sk(Entangle, 2, "Wucherwurzeln", None, 0.0, None, "Wurzeln halten das Ziel 8 Sek. fest: {dmg} Naturschaden pro Sekunde."),
    sk(FeralCharge, 2, "Wilder Ansturm", None, 0.0, None, "Als Tier: Ihr stürmt zum Ziel (8–25 m), {dmg} Schaden, 1,5 Sek. betäubt."),
    sk(Dash, 2, "Spurt", None, 0.0, None, "Als Wolf: 6 Sek. lang +60 % Bewegungstempo."),
    sk(Barkskin, 3, "Kohlenhaut", None, 0.0, None, "10 Sek. lang 40 % weniger erlittener Schaden, in jeder Gestalt."),
    sk(Regrowth, 3, "Keimglut", None, 0.0, Some(8.0), "Heilt Euch sofort um {heal} und um {dot} über 12 Sek."),
    sk(FrenziedRegeneration, 3, "Wilde Regeneration", None, 0.0, None, "Als Tier: 6 Sek. lang regeneriert Ihr 25 % Eurer Gesundheit."),
    sk(Hurricane, 4, "Hurrikan", None, 0.0, None, "Ein Sturm tobt 4 Sek. am Zielort: viermal {dmg} Naturschaden."),
    sk(Typhoon, 4, "Windsog", None, 0.0, None, "Ein Wirbel aus Wind: {dmg} Naturschaden an allem bis 10 m vor Euch, die Gegner fliegen weit zurück."),
    sk(MoonSickle, 4, "Sichelmond", None, 0.0, None, "Eine Sichel aus Mondlicht fliegt 30 m weit durch alle Gegner: {dmg} Arkanschaden."),
    sk(ForceOfNature, 5, "Macht der Natur", None, 0.0, None, "Drei Baumhirten erwachen und kämpfen 20 Sek. an Eurer Seite."),
    sk(Starfall, 5, "Himmelsfeuer", None, 0.0, None, "8 Sek. lang stürzt jede Sekunde ein Stern auf einen Gegner um Euch."),
];

/// The Knochenbinder (necromancer): shadow and bone, plague and the risen dead.
pub static NECRO: &[Sk] = &[
    sk(ShadowBolt, 0, "Schattenfunke", G, 4.0, None, "Ein Geschoss aus Schatten: {dmg} Schattenschaden. Erzeugt 4 % Essenz."),
    sk(SoulRend, 0, "Seelenriss", G, 5.0, Some(2.0), "Ihr reißt dem Ziel einen Splitter der Seele heraus: {dmg} Schattenschaden. Erzeugt 5 % Essenz."),
    sk(Corruption, 0, "Verderbnis", G, 3.0, None, "Verderbnis frisst sich durch das Ziel: {dmg} Schattenschaden über 15 Sek. Erzeugt 3 % Essenz."),
    sk(BoneSpear, 1, "Knochenspeer", Some(12.0), 0.0, Some(0.0), "Ein Speer aus Knochen durchbohrt alles in einer Linie von 32 m: {dmg} Schaden. Kostet 12 % Essenz."),
    sk(SoulHarvest, 1, "Seelenernte", Some(12.0), 0.0, Some(2.0), "Reißt den Gegnern um Euch die Seele aus dem Leib: {dmg} Schattenschaden. Kostet 12 % Essenz."),
    sk(PlagueSeed, 1, "Seuchenkeim", Some(10.0), 0.0, None, "Ein Keim nistet sich im Ziel ein: {dmg} Naturschaden über 12 Sek.; stirbt es, springt er weiter. Kostet 10 % Essenz."),
    sk(Fear, 2, "Todesangst", None, 0.0, None, "Das Ziel erstarrt 4 Sek. vor Angst. Unterbricht Zauber."),
    sk(DeathGrip, 2, "Knochenhaken", None, 0.0, None, "Eine Hand aus Schatten reißt das Ziel zu Euch: {dmg} Schattenschaden."),
    sk(BoneWall, 2, "Knochenwall", None, 0.0, None, "Eine Mauer aus Knochen bricht am Zielort hervor und hält 8 Sek. die Gegner auf."),
    sk(RaiseSkeleton, 3, "Skelett erwecken", None, 0.0, None, "Ein Skelettkrieger kämpft für Euch; bis zu drei folgen Euch."),
    sk(BoneArmor, 3, "Knochenpanzer", None, 0.0, None, "Knochen fangen 30 Sek. lang bis zu 25 % Eurer Gesundheit an Schaden ab."),
    sk(DrainLife, 3, "Lebensentzug", None, 0.0, Some(6.0), "3 Sek. lang fünfmal {dmg} Schattenschaden; die Hälfte heilt Euch."),
    sk(CorpseExplosion, 4, "Leichenexplosion", None, 0.0, None, "Leichengift birst am Zielort hervor: {dmg} Schattenschaden im Umkreis von 6 m."),
    sk(BoneStorm, 4, "Knochensturm", None, 0.0, None, "Splitter wirbeln 8 Sek. um Euch: jede Sekunde {dmg} Schattenschaden."),
    sk(PlagueCloud, 4, "Seuchenwolke", None, 0.0, None, "Eine Wolke am Zielort: 8 Sek. lang jede Sekunde {dmg} Naturschaden."),
    sk(BoneGolem, 5, "Knochengolem", None, 0.0, None, "Ein Golem aus Knochen zieht 45 Sek. lang die Feinde auf sich."),
    sk(ArmyOfTheDead, 5, "Heer der Toten", None, 0.0, None, "Fünf Skelette brechen aus dem Boden und kämpfen 15 Sek. für Euch."),
];

pub static PASSIVES_WARRIOR: &[Pa] = &[
    pa("ed:p:w1", "Glutblut", Health(4.0), 3, "+4 % Gesundheit pro Rang."),
    pa("ed:p:w2", "Schwere Hand", SchoolDamage(School::Physical, 5.0), 3, "+5 % körperlicher Schaden pro Rang."),
    pa("ed:p:w3", "Glutadern", Regen(12.0), 3, "+12 % Glut aus allen Quellen pro Rang."),
    pa("ed:p:w4", "Unbeugsam", Armor(3.0), 3, "−3 % erlittener Schaden pro Rang."),
    pa("ed:p:w5", "Kriegsschritt", Speed(4.0), 3, "+4 % Bewegungstempo pro Rang."),
    pa("ed:p:w6", "Blutrausch", Flag(TalentFlag::BloodFrenzy), 1, "Im Kampfrausch heilt Euch jeder Treffer um 2 % Eurer Gesundheit."),
];
pub static PASSIVES_MAGE: &[Pa] = &[
    pa("ed:p:m1", "Glutfunke", SchoolDamage(School::Fire, 5.0), 3, "+5 % Feuerschaden pro Rang."),
    pa("ed:p:m2", "Eisherz", SchoolDamage(School::Frost, 5.0), 3, "+5 % Frostschaden pro Rang."),
    pa("ed:p:m3", "Funkenstrom", Regen(12.0), 3, "+12 % Essenz-Regeneration pro Rang."),
    pa("ed:p:m4", "Klarer Geist", Crit(2.0), 3, "+2 % kritische Trefferchance pro Rang."),
    pa("ed:p:m5", "Entzünden", Flag(TalentFlag::Ignite), 1, "Kritische Feuertreffer setzen das Ziel in Brand."),
    pa("ed:p:m6", "Phönixherz", Flag(TalentFlag::PhoenixHeart), 1, "Einmal alle 3 Min. überlebt Ihr einen tödlichen Treffer."),
];
pub static PASSIVES_RANGER: &[Pa] = &[
    pa("ed:p:r1", "Ruhige Hand", Crit(2.0), 3, "+2 % kritische Trefferchance pro Rang."),
    pa("ed:p:r2", "Jägerblick", SchoolDamage(School::Physical, 5.0), 3, "+5 % körperlicher Schaden pro Rang."),
    pa("ed:p:r3", "Wildnis", SchoolDamage(School::Nature, 5.0), 3, "+5 % Naturschaden pro Rang."),
    pa("ed:p:r4", "Langer Atem", Regen(12.0), 3, "+12 % Fokus-Regeneration pro Rang."),
    pa("ed:p:r5", "Leichtfuß", Speed(4.0), 3, "+4 % Bewegungstempo pro Rang."),
    pa("ed:p:r6", "Sparsam", Flag(TalentFlag::Efficiency), 1, "Kritische Fernkampftreffer geben 8 Fokus zurück."),
];
pub static PASSIVES_SHAMAN: &[Pa] = &[
    pa("ed:p:s1", "Sturmkraft", SchoolDamage(School::Nature, 5.0), 3, "+5 % Naturschaden pro Rang."),
    pa("ed:p:s2", "Flammenherz", SchoolDamage(School::Fire, 5.0), 3, "+5 % Feuerschaden pro Rang."),
    pa("ed:p:s3", "Ahnenblut", Health(4.0), 3, "+4 % Gesundheit pro Rang."),
    pa("ed:p:s4", "Quellwasser", Regen(12.0), 3, "+12 % Essenz-Regeneration pro Rang."),
    pa("ed:p:s5", "Erdhaut", Armor(3.0), 3, "−3 % erlittener Schaden pro Rang."),
    pa("ed:p:s6", "Überladung", Crit(2.0), 3, "+2 % kritische Trefferchance pro Rang."),
];
pub static PASSIVES_DRUID: &[Pa] = &[
    pa("ed:p:d1", "Mondkraft", SchoolDamage(School::Arcane, 5.0), 3, "+5 % Arkanschaden pro Rang."),
    pa("ed:p:d2", "Wildheit", SchoolDamage(School::Physical, 5.0), 3, "+5 % körperlicher Schaden pro Rang."),
    pa("ed:p:d3", "Dornenkraft", SchoolDamage(School::Nature, 5.0), 3, "+5 % Naturschaden pro Rang."),
    pa("ed:p:d4", "Borke", Armor(3.0), 3, "−3 % erlittener Schaden pro Rang."),
    pa("ed:p:d5", "Wurzelkraft", Health(4.0), 3, "+4 % Gesundheit pro Rang."),
    pa("ed:p:d6", "Waldquell", Regen(12.0), 3, "+12 % Essenz-Regeneration pro Rang."),
];
pub static PASSIVES_NECRO: &[Pa] = &[
    pa("ed:p:n1", "Schattenmacht", SchoolDamage(School::Shadow, 5.0), 3, "+5 % Schattenschaden pro Rang."),
    pa("ed:p:n2", "Seuchenhauch", SchoolDamage(School::Nature, 5.0), 3, "+5 % Naturschaden pro Rang."),
    pa("ed:p:n3", "Knochenhaut", Armor(3.0), 3, "−3 % erlittener Schaden pro Rang."),
    pa("ed:p:n4", "Totenkraft", AllDamage(2.0), 3, "+2 % Schaden pro Rang."),
    pa("ed:p:n5", "Kaltes Blut", Regen(12.0), 3, "+12 % Essenz-Regeneration pro Rang."),
    pa("ed:p:n6", "Ansteckung", Flag(TalentFlag::Contagion), 1, "Stirbt ein vergiftetes Ziel, springt das Gift auf einen Gegner daneben."),
];

pub fn skills(class: Class) -> &'static [Sk] {
    match class {
        Class::Warrior => WARRIOR,
        Class::Mage => MAGE,
        Class::Ranger => RANGER,
        Class::Shaman => SHAMAN,
        Class::Druid => DRUID,
        Class::Necromancer => NECRO,
    }
}

pub fn passives(class: Class) -> &'static [Pa] {
    match class {
        Class::Warrior => PASSIVES_WARRIOR,
        Class::Mage => PASSIVES_MAGE,
        Class::Ranger => PASSIVES_RANGER,
        Class::Shaman => PASSIVES_SHAMAN,
        Class::Druid => PASSIVES_DRUID,
        Class::Necromancer => PASSIVES_NECRO,
    }
}

/// The skill an ability is made into, of any class.
pub fn skill_of(ab: Ab) -> Option<&'static Sk> {
    Class::ALL.iter().flat_map(|c| skills(*c).iter()).find(|s| s.ab == ab)
}

/// What a node is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Skill,
    /// an enhancement of a skill (0 or 1: the two to choose between)
    Enh(u32),
    Passive,
}

/// Node kinds by `TalentDef::tree`.
pub const TREE_SKILL: u32 = 10;
pub const TREE_ENH: u32 = 11;
pub const TREE_PASSIVE: u32 = 12;

pub fn kind(t: &TalentDef) -> Kind {
    match t.tree {
        TREE_ENH => Kind::Enh(t.col % 2),
        TREE_PASSIVE => Kind::Passive,
        _ => Kind::Skill,
    }
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// The ability as Emberdawn has it: renamed, at once (no cast time), its cost, gain, cooldown and text its own.
pub fn tuned(base: &AbilityDef) -> AbilityDef {
    let mut d = base.clone();
    if let Some(s) = skill_of(base.id) {
        d.name = s.name;
        d.desc = s.desc;
        if let Some(c) = s.cost {
            d.cost = c;
        }
        d.gain = s.gain;
        if let Some(cd) = s.cd {
            d.cooldown = cd;
        }
        // (nothing is cast standing; a skill with a cooldown of its own takes no shared pause)
        d.cast = 0.0;
        if d.cooldown > 0.0 {
            d.gcd = false;
        }
    }
    d
}

/// Every node of every class: the skills, their enhancements, the passives.
pub fn nodes() -> &'static [TalentDef] {
    static N: OnceLock<Vec<TalentDef>> = OnceLock::new();
    N.get_or_init(|| {
        let mut v = Vec::new();
        for class in Class::ALL {
            let mut per_tier = [0u32; 6];
            for s in skills(class) {
                let base = def(s.ab);
                let col = per_tier[s.tier as usize];
                per_tier[s.tier as usize] += 1;
                let id = leak(format!("ed:{:?}", s.ab));
                v.push(TalentDef {
                    id,
                    name: s.name,
                    class,
                    tree: TREE_SKILL,
                    row: s.tier,
                    col,
                    max_rank: SKILL_MAX,
                    effect: Grants(s.ab),
                    glyph: base.glyph,
                    school: base.school,
                    desc: s.desc,
                    req: None,
                    spec: None,
                });
                // the two enhancements, each skill's own by what it is: a striking one hits harder (named after its
                // school), one that strikes nothing mends; the second brings more, comes back sooner or costs less
                let tuned = super::abilities::def(s.ab);
                let cd = tuned.cooldown;
                let strikes = base.coef > 0.0;
                let (an, ae, ad) = if strikes {
                    let n = match base.school {
                        School::Fire => "Weißglut",
                        School::Frost => "Tiefer Frost",
                        School::Nature => "Wildwuchs",
                        School::Shadow => "Schwarzer Ruß",
                        School::Arcane => "Sternkern",
                        School::Holy => "Reine Glut",
                        _ => "Wucht",
                    };
                    (n, AbilityDamage(s.ab, 30.0), format!("{}: +30 % Wirkung.", s.name))
                } else {
                    ("Labsal", Mend(s.ab, 8.0), format!("{}: heilt Euch beim Einsatz um 8 % Eurer Gesundheit.", s.name))
                };
                let a = TalentDef {
                    id: leak(format!("ed:{:?}:a", s.ab)),
                    name: an,
                    class,
                    tree: TREE_ENH,
                    row: s.tier,
                    col: col * 2,
                    max_rank: 1,
                    effect: ae,
                    glyph: base.glyph,
                    school: base.school,
                    desc: leak(ad),
                    req: Some(id),
                    spec: None,
                };
                let res = class.resource().name();
                let (bn, be, bd) = if s.gain > 0.0 {
                    ("Zustrom", Gain(s.ab, 50.0), format!("{}: bringt die Hälfte mehr {res}.", s.name))
                } else if cd >= 4.0 {
                    let v = (cd * 0.3 * 10.0).round() / 10.0;
                    ("Takt", Cooldown(s.ab, v), format!("{}: Abklingzeit −{} Sek.", s.name, crate::util::dec1(v)))
                } else if tuned.cost > 0.0 {
                    ("Rückfluss", Refund(s.ab, 35.0), format!("{}: gibt 35 % der Kosten zurück.", s.name))
                } else if strikes {
                    ("Blutzoll", Mend(s.ab, 3.0), format!("{}: heilt Euch beim Einsatz um 3 % Eurer Gesundheit.", s.name))
                } else {
                    ("Schärfe", Crit(3.0), format!("{}: +3 % kritische Trefferchance (für alles).", s.name))
                };
                let b = TalentDef { id: leak(format!("ed:{:?}:b", s.ab)), name: bn, col: col * 2 + 1, effect: be, desc: leak(bd), ..a };
                v.push(a);
                v.push(b);
            }
            for (i, p) in passives(class).iter().enumerate() {
                v.push(TalentDef {
                    id: p.id,
                    name: p.name,
                    class,
                    tree: TREE_PASSIVE,
                    row: i as u32,
                    col: i as u32,
                    max_rank: p.max,
                    effect: p.effect,
                    glyph: super::abilities::Glyph::Star,
                    school: School::Holy,
                    desc: p.desc,
                    req: None,
                    spec: None,
                });
            }
        }
        v
    })
}

pub fn class_nodes(class: Class) -> impl Iterator<Item = &'static TalentDef> {
    nodes().iter().filter(move |t| t.class == class)
}

pub fn node(id: &str) -> Option<&'static TalentDef> {
    nodes().iter().find(|t| t.id == id)
}

/// The node that teaches an ability (its skill), of any class.
pub fn teaches(ab: Ab) -> Option<&'static TalentDef> {
    nodes().iter().find(|t| t.tree == TREE_SKILL && t.effect == Grants(ab))
}

/// The level a node opens at.
pub fn opens_at(t: &TalentDef) -> u32 {
    match kind(t) {
        Kind::Passive => PASSIVE_LEVELS[(t.row as usize).min(5)],
        _ => TIER_LEVELS[(t.row as usize).min(5)],
    }
}

/// Skill points earned by a level: one with every level.
pub fn points_for_level(level: u32) -> u32 {
    level
}

/// Why a node cannot be learned a rank further now (None: it can). `rank` reads the character.
pub fn blocked(t: &TalentDef, rank: impl Fn(&str) -> u32, level: u32, avail: u32) -> Option<String> {
    if rank(t.id) >= t.max_rank {
        return Some("Höchster Rang erreicht.".into());
    }
    if level < opens_at(t) {
        return Some(format!("Ab Stufe {}.", opens_at(t)));
    }
    if avail == 0 {
        return Some("Keine Fertigkeitspunkte frei – mit der nächsten Stufe kommt einer.".into());
    }
    if let Kind::Enh(i) = kind(t) {
        let of = t.req.and_then(node);
        if let Some(of) = of {
            if rank(of.id) < ENH_RANK {
                return Some(format!("{} braucht erst Rang {}.", of.name, ENH_RANK));
            }
        }
        let other = if i == 0 { t.id.replace(":a", ":b") } else { t.id.replace(":b", ":a") };
        if rank(&other) > 0 {
            return Some("Nur eine der beiden Ausprägungen.".into());
        }
    }
    None
}

/// The class's display name and the name of its resource, Emberdawn's own.
pub fn class_name(class: Class) -> &'static str {
    match class {
        Class::Warrior => "Aschenbrecher",
        Class::Mage => "Funkenwirker",
        Class::Ranger => "Aschenjäger",
        Class::Shaman => "Sturmrufer",
        Class::Druid => "Wildwandler",
        Class::Necromancer => "Knochenbinder",
    }
}

/// What a level brings, as the banner says it: a skill point, and the tier or passive that opens.
pub fn level_lines(lvl: u32) -> Vec<String> {
    let mut v = vec!["+1 Fertigkeitspunkt (Menü → Fertigkeiten)".to_string()];
    if let Some(i) = TIER_LEVELS.iter().position(|l| *l == lvl) {
        v.push(format!("Neu offen: {}", TIER_NAMES[i]));
    }
    if PASSIVE_LEVELS.contains(&lvl) {
        v.push("Neu offen: eine passive Fertigkeit".into());
    }
    v
}

/// The skills a class starts out with: its first basic skill (learned, on the first place of the bar).
pub fn first_skill(class: Class) -> Ab {
    skills(class)[0].ab
}

/// Spend a hero's free points as a player starting out might (for heroes from before 3.2, the bots and a computer-led
/// second hero): one skill of every tier as they open, the core and the basic skill to rank 3 with their first
/// enhancement, the passives, then the ranks of the rest. Every skill learned goes onto an empty place of the bar.
pub fn auto_spend(c: &mut crate::save::Character) {
    let class = c.class;
    let firsts: Vec<&'static TalentDef> = (0..6).filter_map(|tier| class_nodes(class).find(|t| t.tree == TREE_SKILL && t.row == tier && t.col == 0)).collect();
    let id_of = |ab: Ab| format!("ed:{:?}", ab);
    let core = firsts.get(1).map(|t| t.id).unwrap_or_default();
    let basic = firsts.first().map(|t| t.id).unwrap_or_default();
    let mut wish: Vec<String> = Vec::new();
    for t in &firsts {
        wish.push(t.id.to_string());
    }
    for _ in 0..2 {
        wish.push(core.to_string());
        wish.push(basic.to_string());
    }
    wish.push(format!("{core}:a"));
    wish.push(format!("{basic}:a"));
    for p in passives(class) {
        wish.push(p.id.to_string());
    }
    // (the second core skill and the second basic, then ranks of all)
    for k in skills(class).iter().filter(|k| k.tier <= 1) {
        wish.push(id_of(k.ab));
    }
    for _ in 0..4 {
        for t in &firsts {
            wish.push(t.id.to_string());
        }
        for p in passives(class) {
            wish.push(p.id.to_string());
        }
    }
    for k in skills(class) {
        wish.push(format!("ed:{:?}:a", k.ab));
    }
    // (each mention of a node is one point, taken in the order of the list; what is left goes round again)
    let mut spent = true;
    while spent && c.skill_points_left() > 0 {
        spent = false;
        for t in wish.iter().filter_map(|id| node(id)) {
            let left = c.skill_points_left();
            if left == 0 {
                break;
            }
            if blocked(t, |id| c.talent_rank(id), c.level, left).is_none() {
                *c.talents.entry(t.id.to_string()).or_insert(0) += 1;
                spent = true;
            }
        }
    }
    place_learned(c);
}

/// Put every learned skill not yet on the bar in use onto an empty place of it (in the tree's order), and take off
/// what is not known.
pub fn place_learned(c: &mut crate::save::Character) {
    let slots = c.slots();
    for (i, s) in slots.iter().enumerate() {
        if s.is_some_and(|a| !c.knows(a)) {
            c.set_slot(i, None);
        }
    }
    for k in skills(c.class) {
        if c.knows(k.ab) && !c.slots().contains(&Some(k.ab)) {
            if let Some(i) = c.slots().iter().position(|s| s.is_none()) {
                c.set_slot(i, Some(k.ab));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every class has seventeen skills of its own (no ability twice, each of its class), each tier at least two,
    /// three to start with, six passives; every skill two enhancements.
    #[test]
    fn every_class_has_its_tree() {
        for class in Class::ALL {
            let s = skills(class);
            assert_eq!(s.len(), 17, "{class:?}");
            for k in s {
                assert_eq!(def(k.ab).class, class, "{:?}", k.ab);
                assert_eq!(s.iter().filter(|o| o.ab == k.ab).count(), 1, "{:?} twice", k.ab);
            }
            for tier in 0..6 {
                assert!(s.iter().filter(|k| k.tier == tier).count() >= 2, "{class:?} tier {tier}");
            }
            assert_eq!(s.iter().filter(|k| k.tier == 0).count(), 3);
            assert_eq!(passives(class).len(), 6);
            let n: Vec<_> = class_nodes(class).collect();
            assert_eq!(n.iter().filter(|t| t.tree == TREE_ENH).count(), 34, "{class:?}");
            for t in &n {
                if let Some(r) = t.req {
                    assert!(node(r).is_some(), "{}", t.id);
                }
            }
        }
        // (no two nodes share an id)
        let all = nodes();
        for t in all {
            assert_eq!(all.iter().filter(|o| o.id == t.id).count(), 1, "{}", t.id);
        }
    }

    /// Basic skills bring the resource and cost nothing; core skills cost it and bring nothing; nothing has a cast
    /// time.
    #[test]
    fn basics_bring_and_cores_spend() {
        for class in Class::ALL {
            for k in skills(class) {
                let d = def(k.ab);
                assert_eq!(d.cast, 0.0, "{:?}: a cast time", k.ab);
                if k.tier == 0 {
                    assert!(d.gain > 0.0 && d.cost == 0.0, "{:?}: a basic skill must bring and cost nothing", k.ab);
                }
                if k.tier == 1 {
                    assert!(d.cost > 0.0 && d.gain == 0.0, "{:?}: a core skill must spend", k.ab);
                }
                assert_eq!(d.name, k.name);
            }
        }
    }

    /// A hero spent as a player might has a full bar of known skills and no point left while something could be
    /// learned; one of level 1 knows their first skill.
    #[test]
    fn auto_spend_fills_the_bar() {
        for class in Class::ALL {
            let mut c = crate::save::Character::new(0, "Probe".into(), class);
            assert!(c.knows(first_skill(class)), "{class:?}");
            assert_eq!(c.slot(0), Some(first_skill(class)));
            c.level = 30;
            c.talents.clear();
            auto_spend(&mut c);
            assert_eq!(c.skill_points_left(), 0, "{class:?}");
            let known = c.slots().iter().flatten().filter(|a| c.knows(**a)).count();
            assert!(known >= 6, "{class:?}: {known} skills on the bar");
            assert!(c.slots().iter().flatten().all(|a| c.knows(*a)));
        }
    }

    /// Points given out by themselves (old saves, the second hero) are spread: enhancements and passives get some too.
    #[test]
    fn auto_spend_spreads_the_points() {
        for class in Class::ALL {
            let mut c = crate::save::Character::new(0, "Probe".into(), class);
            c.level = 30;
            c.talents.clear();
            auto_spend(&mut c);
            let rank_of = |k: Kind| c.talents.iter().filter(|(id, _)| node(id).is_some_and(|t| kind(t) == k)).map(|(_, r)| *r).sum::<u32>();
            assert!(rank_of(Kind::Passive) >= 3, "{class:?}: passives {}", rank_of(Kind::Passive));
            let enh = c.talents.keys().filter(|id| node(id).is_some_and(|t| matches!(kind(t), Kind::Enh(_)))).count();
            assert!(enh >= 2, "{class:?}: enhancements {enh}");
            assert!(c.talents.values().all(|r| *r <= SKILL_MAX), "{class:?}");
        }
    }

    /// The two enhancements of a skill exclude each other, need rank 3 of it and its level.
    #[test]
    fn enhancements_need_their_skill_and_exclude_each_other() {
        let a = node("ed:HeroicStrike:a").unwrap();
        let b = node("ed:HeroicStrike:b").unwrap();
        let mut ranks: std::collections::HashMap<&str, u32> = Default::default();
        assert!(blocked(a, |id| ranks.get(id).copied().unwrap_or(0), 10, 5).is_some(), "needs the skill at rank 3");
        ranks.insert("ed:HeroicStrike", 3);
        assert!(blocked(a, |id| ranks.get(id).copied().unwrap_or(0), 10, 5).is_none());
        ranks.insert("ed:HeroicStrike:a", 1);
        assert!(blocked(b, |id| ranks.get(id).copied().unwrap_or(0), 10, 5).is_some(), "only one of the two");
        // (a skill of a higher tier waits for its level)
        let ult = node("ed:EmberWrath").unwrap();
        assert!(blocked(ult, |_| 0, TIER_LEVELS[5] - 1, 5).is_some());
        assert!(blocked(ult, |_| 0, TIER_LEVELS[5], 5).is_none());
    }
}
