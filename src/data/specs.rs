//! Specialisations: from level 30 every hero may take one of the three ways of mastery their class offers (at the
//! guild's master in Herdmoor). Each brings a fourth talent tree of its own, with points of its own that keep coming
//! after the choice (one per level from 30 on, one for the first heroic clear of each hall, one for each milestone of
//! the Glutpfad), and three new abilities learned along it. The way can be changed at the guild for gold; its points
//! are then given back, while the three trees of the class keep their own reset.

use super::abilities::{Ab, Glyph};
use super::talents::{needs, st, TalentDef, TalentEffect, TalentFlag};
use super::{Class, School};
use serde::{Deserialize, Serialize};

/// The level from which a specialisation can be chosen.
pub const UNLOCK_LEVEL: u32 = 30;
/// What changing the way costs at the guild (copper: 5 gold). The first choice is free.
pub const RESPEC_COST: u64 = 50_000;
/// The Glutpfad levels (cleared in time, in any hall) that each bring a point.
pub const PATH_MILESTONES: [u32; 5] = [2, 4, 6, 8, 10];
/// How many halls' first heroic clears bring a point (of the twenty: the first six of them).
pub const HEROIC_HALLS: u32 = 6;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Spec {
    Fencer,
    Ironwall,
    Starsmith,
    Timeweaver,
    Beastbinder,
    Shadowshot,
    Stormherald,
    Ancestral,
    Bloomkeeper,
    WildBeast,
    BoneLord,
    PlagueSower,
    // ---- the third ways
    Stormbreaker,
    Astralweaver,
    Trapper,
    Spiritwalker,
    Starwarden,
    Soulsmith,
    // ---- the ascents (Aufstieg, from level 40; see `data::ascents`)
    SunBlade,
    EarthBreaker,
    FrostLord,
    PhoenixCaller,
    WindRunner,
    ThunderShot,
    TideCaller,
    VolcanoCaller,
    AuroraKeeper,
    WeatherWarden,
    VoidCaller,
    AcidCaller,
}

pub struct SpecDef {
    pub id: Spec,
    pub class: Class,
    pub name: &'static str,
    /// what the hero becomes in a fight, in a few words
    pub role: &'static str,
    /// the way told as a tale (the choice screen)
    pub fantasy: &'static str,
    /// what the tree is about (under its name)
    pub blurb: &'static str,
    pub glyph: Glyph,
    pub school: School,
    /// the three abilities its tree teaches, in the order they come
    pub skills: [Ab; 3],
}

pub static SPECS: &[SpecDef] = &[
    SpecDef {
        id: Spec::Fencer,
        class: Class::Warrior,
        name: "Fechtmeister",
        role: "Nahkampfschaden · Duellant",
        fantasy: "Kein Schild, keine schwere Rüstung – nur die Klinge und der Takt des Kampfes. Der Fechtmeister liest jeden Hieb, bevor er fällt, lenkt ihn ab und antwortet im selben Atemzug. Wer ihn angreift, schneidet sich selbst.",
        blurb: "Abwehr und Gegenstoß, Durchbrüche, Schnitte in schneller Folge",
        glyph: Glyph::Parry,
        school: School::Physical,
        skills: [Ab::Riposte, Ab::BladeRush, Ab::HundredCuts],
    },
    SpecDef {
        id: Spec::Ironwall,
        class: Class::Warrior,
        name: "Eisenwall",
        role: "Verteidiger · hält die Feinde",
        fantasy: "Wo der Eisenwall steht, kommt niemand vorbei. Er ruft die Feinde zu sich, fängt ihre Schläge mit dem Schild und wirft sie mit demselben Schild zurück. Je mehr ihn bedrängen, desto fester steht er.",
        blurb: "Herausforderung, Schildwürfe und eine Festung aus Eisen",
        glyph: Glyph::Tower,
        school: School::Holy,
        skills: [Ab::IronCall, Ab::ShieldThrow, Ab::IronBastion],
    },
    SpecDef {
        id: Spec::Starsmith,
        class: Class::Mage,
        name: "Sternenschmied",
        role: "Fernkampf · Flächenschaden",
        fantasy: "Der Sternenschmied hat gelernt, am Himmel zu arbeiten wie andere an der Esse. Er bricht Splitter aus den Sternbildern, lenkt ihr Licht als Strahl auf die Erde und schmiedet zuletzt einen schwarzen Stern, der alles zu sich reißt.",
        blurb: "Fallende Sterne, Sternenlicht und die Schwere des Himmels",
        glyph: Glyph::Stars,
        school: School::Arcane,
        skills: [Ab::StarShards, Ab::StarBeam, Ab::BlackStar],
    },
    SpecDef {
        id: Spec::Timeweaver,
        class: Class::Mage,
        name: "Zeitwirker",
        role: "Kontrolle · Einzelziel",
        fantasy: "Für den Zeitwirker ist ein Augenblick ein Faden, den man knüpfen, festhalten oder zurückziehen kann. Er hält Feinde in der Zeit gefangen, springt zurück, wenn ein Kampf schlecht steht, und reißt die Stunden auf, bis alles um ihn stillsteht.",
        blurb: "Zurückspringen, Festhalten, die Zeit verlangsamen",
        glyph: Glyph::Hourglass,
        school: School::Arcane,
        skills: [Ab::TimeLeap, Ab::Stasis, Ab::TimeRift],
    },
    SpecDef {
        id: Spec::Beastbinder,
        class: Class::Ranger,
        name: "Tierbändiger",
        role: "Begleiter · Schaden mit dem Rudel",
        fantasy: "Der Tierbändiger kämpft nie allein. Sein Geisterwolf springt auf ein Wort, ein Geisterbär stellt sich vor ihn, und in der größten Not ruft er die Herde der Wildnis, die alles vor sich niederreißt.",
        blurb: "Befehle an den Wolf, ein Bär an der Seite, die Geisterherde",
        glyph: Glyph::Fang,
        school: School::Nature,
        skills: [Ab::CommandRend, Ab::SpiritBear, Ab::SpiritHerd],
    },
    SpecDef {
        id: Spec::Shadowshot,
        class: Class::Ranger,
        name: "Schattenschütze",
        role: "Fernkampf · Einzelziel",
        fantasy: "Der Schattenschütze zeichnet seine Beute, bevor er schießt. Seine Pfeile sind aus Dunkelheit und treffen zweimal, und wenn die Nacht ihn verhüllt, verlieren ihn selbst die wütendsten Feinde aus den Augen.",
        blurb: "Todesmale, Pfeile mit Echo und die Deckung der Nacht",
        glyph: Glyph::Target,
        school: School::Shadow,
        skills: [Ab::DeathMark, Ab::ShadowArrow, Ab::Nightfall],
    },
    SpecDef {
        id: Spec::Stormherald,
        class: Class::Shaman,
        name: "Sturmherold",
        role: "Fernkampf · Flächenschaden",
        fantasy: "Der Sturmherold kündigt das Gewitter an – und bringt es mit. Sein Totem lässt Blitze von Feind zu Feind springen, eine Kugel aus Funken treibt durch ihre Reihen, und zuletzt trägt er den Sturm selbst als Krone.",
        blurb: "Springende Blitze, Kugelblitze und das Gewitter um Euch",
        glyph: Glyph::Cloud,
        school: School::Nature,
        skills: [Ab::StormTotem, Ab::BallLightning, Ab::ThunderCrown],
    },
    SpecDef {
        id: Spec::Ancestral,
        class: Class::Shaman,
        name: "Ahnensprecher",
        role: "Heilung · Schutz",
        fantasy: "Der Ahnensprecher hört die Stimmen derer, die vor ihm kamen, und sie antworten. Ein Ahne steht ihm heilend zur Seite, ihr Schild zerspringt in heiliges Feuer, und wenn er sie alle ruft, spült ihre Flut jedes Leid fort.",
        blurb: "Ahnengeister, Schilde der Ahnen und ihre heilende Flut",
        glyph: Glyph::Spirit,
        school: School::Holy,
        skills: [Ab::AncestorSpirit, Ab::AncestralWard, Ab::AncestralTide],
    },
    SpecDef {
        id: Spec::Bloomkeeper,
        class: Class::Druid,
        name: "Blütenhüter",
        role: "Heilung · Kontrolle",
        fantasy: "Wo der Blütenhüter geht, wächst etwas. Er lässt Haine um sich erblühen, deren Duft Wunden schließt, pflanzt Blüten, die im rechten Augenblick aufbrechen, und weckt zuletzt den Wald selbst, der Feinde festhält und Freunde heilt.",
        blurb: "Heilende Haine, Lebensblüten und der erwachende Wald",
        glyph: Glyph::Flower,
        school: School::Nature,
        skills: [Ab::BloomGrove, Ab::Lifebloom, Ab::GroveAwakening],
    },
    SpecDef {
        id: Spec::WildBeast,
        class: Class::Druid,
        name: "Wilde Bestie",
        role: "Nahkampf in Tiergestalt",
        fantasy: "Die Wilde Bestie hat aufgehört, zwischen Mensch und Tier zu wählen. Als Bär brüllt sie die Feinde zu sich, als Wolf springt sie ihnen an die Kehle, und ihr Heulen ruft das Rudel, mit dem sie jagt.",
        blurb: "Urgebrüll, Raubsprünge und das jagende Rudel",
        glyph: Glyph::Claw,
        school: School::Physical,
        skills: [Ab::PrimalRoar, Ab::Pounce, Ab::PackCall],
    },
    SpecDef {
        id: Spec::BoneLord,
        class: Class::Necromancer,
        name: "Knochenfürst",
        role: "Verteidiger · Kontrolle",
        fantasy: "Der Knochenfürst baut mit den Gebeinen der Gefallenen. Er zieht Mauern aus Knochen hoch, lässt Splitter als Sturm um sich kreisen und sperrt seine Feinde in Käfige, deren Gitter einst Rippen waren.",
        blurb: "Knochenmauern, Splitterstürme und Käfige für die Seelen",
        glyph: Glyph::Cage,
        school: School::Physical,
        skills: [Ab::BoneWall, Ab::BoneStorm, Ab::SoulCage],
    },
    SpecDef {
        id: Spec::PlagueSower,
        class: Class::Necromancer,
        name: "Pestsäer",
        role: "Schaden über Zeit · Flächen",
        fantasy: "Der Pestsäer sät Krankheit wie ein Bauer Korn. Seine Keime springen von Leiche zu Leiche, er lässt alle Seuchen auf einmal aufbrechen, und wenn die Große Seuche kommt, bleibt kein Feind verschont.",
        blurb: "Springende Keime, aufbrechende Seuchen, die Große Seuche",
        glyph: Glyph::Spore,
        school: School::Nature,
        skills: [Ab::PlagueSeed, Ab::PlagueBurst, Ab::GreatPlague],
    },
    // ---------------------------------------------------------------- the third ways
    SpecDef {
        id: Spec::Stormbreaker,
        class: Class::Warrior,
        name: "Sturmbrecher",
        role: "Nahkampfschaden · Berserker",
        fantasy: "Der Sturmbrecher hat aufgehört, seine Wut zu zügeln. Er sammelt sie Hieb um Hieb, entlädt sie in einem einzigen Schlag, verfällt in Raserei, wenn das Blut fließt, und wird zuletzt selbst zum Sturm aus Stahl, der alles in seine Mitte reißt.",
        blurb: "Zornesschläge, Berserkerwut und der entfesselte Sturm",
        glyph: Glyph::Tornado,
        school: School::Fire,
        skills: [Ab::RageBlow, Ab::BerserkerRage, Ab::UnleashedStorm],
    },
    SpecDef {
        id: Spec::Astralweaver,
        class: Class::Mage,
        name: "Astralweber",
        role: "Fernkampf · Schatten und Arkan",
        fantasy: "Zwischen den Sternen liegt die Leere, und der Astralweber hat gelernt, ihre Fäden zu spinnen. Seine Blitze aus Leere springen von Feind zu Feind, sein Netz bindet sie, sodass jeder den Schmerz der anderen teilt, und zuletzt löst er sich aus der Welt und jeder Zauber hallt nach.",
        blurb: "Springende Leerenblitze, ein Netz geteilten Leids, die Entrückung",
        glyph: Glyph::Weave,
        school: School::Shadow,
        skills: [Ab::VoidBolt, Ab::AstralWeb, Ab::AstralAscension],
    },
    SpecDef {
        id: Spec::Trapper,
        class: Class::Ranger,
        name: "Fallensteller",
        role: "Kontrolle · Flächenschaden",
        fantasy: "Der Fallensteller gewinnt seine Kämpfe, bevor sie beginnen. Er legt Stachelfallen auf die Wege der Feinde, lässt sie in Eis erstarren, wo sie treten, und verwandelt zuletzt den ganzen Boden in ein Feld aus Feuer.",
        blurb: "Stachelfallen, Frostfallen und ein Feld aus Minen",
        glyph: Glyph::Caltrop,
        school: School::Physical,
        skills: [Ab::SpikeTrap, Ab::FrostTrap, Ab::Minefield],
    },
    SpecDef {
        id: Spec::Spiritwalker,
        class: Class::Shaman,
        name: "Geistwandler",
        role: "Nahkampf · Geisterwölfe",
        fantasy: "Der Geistwandler geht auf beiden Seiten des Schleiers. Geisterwölfe aus Frost laufen an seiner Seite, er tritt selbst für einen Atemzug in die Geisterwelt, wo ihn nichts trifft, und ruft zuletzt den Leitwolf, dessen Heulen die Feinde erstarren lässt.",
        blurb: "Geisterwölfe, der Gang durch den Schleier, der Leitwolf",
        glyph: Glyph::WolfSpirit,
        school: School::Frost,
        skills: [Ab::FeralSpirits, Ab::SpiritWalk, Ab::SpiritAlpha],
    },
    SpecDef {
        id: Spec::Starwarden,
        class: Class::Druid,
        name: "Sternenhüter",
        role: "Fernkampf · Mond und Sterne",
        fantasy: "Der Sternenhüter wacht, wenn der Hain schläft. Er schleudert Sicheln aus Mondlicht, die durch ganze Reihen schneiden, lässt einen Brunnen aus Mondlicht entspringen, der Freunde heilt und Feinde verbrennt, und ruft zuletzt die Sterne selbst vom Himmel.",
        blurb: "Mondsicheln, Mondbrunnen und der Sternenregen",
        glyph: Glyph::Crescent,
        school: School::Arcane,
        skills: [Ab::MoonSickle, Ab::MoonWell, Ab::Starfall],
    },
    SpecDef {
        id: Spec::Soulsmith,
        class: Class::Necromancer,
        name: "Seelenschmied",
        role: "Fernkampf · Seelensplitter",
        fantasy: "Der Seelenschmied reißt Splitter aus den Seelen seiner Feinde und hämmert sie zu Waffen. Jeder Riss bringt einen Splitter, jeder Splitter wird zu einem Geschoss, das ihn heilt, und in seiner Seelenschmiede glühen sie zu Dutzenden.",
        blurb: "Seelenrisse, Splittergeschosse und die Seelenschmiede",
        glyph: Glyph::Anvil,
        school: School::Shadow,
        skills: [Ab::SoulRend, Ab::SoulBarrage, Ab::SoulForge],
    },
];

/// The class a way belongs to (as a constant: the talent table is built from it).
pub const fn class_of(spec: Spec) -> Class {
    match spec {
        Spec::Fencer | Spec::Ironwall | Spec::Stormbreaker => Class::Warrior,
        Spec::Starsmith | Spec::Timeweaver | Spec::Astralweaver => Class::Mage,
        Spec::Beastbinder | Spec::Shadowshot | Spec::Trapper => Class::Ranger,
        Spec::Stormherald | Spec::Ancestral | Spec::Spiritwalker => Class::Shaman,
        Spec::Bloomkeeper | Spec::WildBeast | Spec::Starwarden => Class::Druid,
        Spec::BoneLord | Spec::PlagueSower | Spec::Soulsmith => Class::Necromancer,
        Spec::SunBlade | Spec::EarthBreaker => Class::Warrior,
        Spec::FrostLord | Spec::PhoenixCaller => Class::Mage,
        Spec::WindRunner | Spec::ThunderShot => Class::Ranger,
        Spec::TideCaller | Spec::VolcanoCaller => Class::Shaman,
        Spec::AuroraKeeper | Spec::WeatherWarden => Class::Druid,
        Spec::VoidCaller | Spec::AcidCaller => Class::Necromancer,
    }
}

impl Spec {
    pub const ALL: [Spec; 18] = [
        Spec::Fencer,
        Spec::Ironwall,
        Spec::Starsmith,
        Spec::Timeweaver,
        Spec::Beastbinder,
        Spec::Shadowshot,
        Spec::Stormherald,
        Spec::Ancestral,
        Spec::Bloomkeeper,
        Spec::WildBeast,
        Spec::BoneLord,
        Spec::PlagueSower,
        Spec::Stormbreaker,
        Spec::Astralweaver,
        Spec::Trapper,
        Spec::Spiritwalker,
        Spec::Starwarden,
        Spec::Soulsmith,
    ];
    pub fn def(self) -> &'static SpecDef {
        SPECS.iter().chain(super::ascents::ASCENTS).find(|d| d.id == self).expect("spec def")
    }
    /// Whether this is an ascent (the second way, from level 40) rather than a way of mastery.
    pub fn is_ascent(self) -> bool {
        super::ascents::ASCENTS.iter().any(|d| d.id == self)
    }
    pub fn class(self) -> Class {
        self.def().class
    }
    pub fn name(self) -> &'static str {
        self.def().name
    }
}

/// How many ways each class offers.
pub const WAYS: usize = 3;

/// The three ways of a class.
pub fn of_class(class: Class) -> [Spec; WAYS] {
    let mut it = SPECS.iter().filter(|d| d.class == class).map(|d| d.id);
    [it.next().expect("first way"), it.next().expect("second way"), it.next().expect("third way")]
}

/// The way whose tree teaches an ability, if one does.
pub fn spec_of_ability(ab: Ab) -> Option<Spec> {
    SPECS.iter().find(|d| d.skills.contains(&ab)).map(|d| d.id)
}

/// Points spent in a specialisation tree before a tier of it opens (fewer than the class's trees ask: its points come
/// slower).
pub fn row_requirement(row: u32) -> u32 {
    [0, 2, 4, 6, 9].get(row as usize).copied().unwrap_or(99)
}

/// The specialisation points a hero has earned: one at level 30 and one more for every level after it, one for the
/// first heroic clear of each hall (six halls at most), one for each Glutpfad milestone reached in time (in the best
/// hall).
pub fn points_earned(level: u32, heroic_halls: u32, best_path: u32) -> u32 {
    if level < UNLOCK_LEVEL {
        return 0;
    }
    // (one a level up to 40; beyond, in the Splitterlande, one every second level, so that a choice is still left;
    // beyond 50 the ascent's tree takes them)
    let levels = level.min(40) - UNLOCK_LEVEL + 1 + (level.clamp(40, 50) - 40) / 2;
    let path = PATH_MILESTONES.iter().filter(|m| best_path >= **m).count() as u32;
    levels + heroic_halls.min(HEROIC_HALLS) + path
}

/// The specialisation talents of one way.
pub fn spec_talents(spec: Spec) -> impl Iterator<Item = &'static TalentDef> {
    SPEC_TALENTS.iter().filter(move |t| t.spec == Some(spec))
}

/// Why a specialisation talent cannot be learned a rank further now (None: it can).
pub fn blocked(t: &TalentDef, rank: impl Fn(&str) -> u32, in_tree: u32, avail: u32) -> Option<String> {
    if avail == 0 {
        return Some("Keine Spezialisierungspunkte verfügbar.".into());
    }
    if rank(t.id) >= t.max_rank {
        return Some("Höchster Rang erreicht.".into());
    }
    if in_tree < row_requirement(t.row) {
        return Some(format!("Benötigt {} Punkte in diesem Baum.", row_requirement(t.row)));
    }
    if let Some(r) = t.req.and_then(super::talents::talent) {
        if rank(r.id) < r.max_rank {
            return Some(format!("Benötigt zuerst {} ({}/{}).", r.name, r.max_rank, r.max_rank));
        }
    }
    None
}

use Glyph as G;
use School::{Arcane as Arc, Fire as Fi, Frost as Fr, Holy as Ho, Nature as Na, Physical as Ph, Shadow as Sh};
use Spec::*;
use TalentEffect::*;

/// Each way's tree: five tiers, thirteen talents, 28 ranks (more than a hero ever earns points for: what is left out is
/// a choice). Its abilities come on the first, the third and the last tier.
pub static SPEC_TALENTS: &[TalentDef] = &[
    // ================================================================ Krieger · Fechtmeister
    st(Fencer, "fm_riposte", "Gegenhaltung", 0, 0, 1, Grants(Ab::Riposte), G::Parry, Ph, "Erlernt Gegenhaltung: Ihr wehrt Nahkampfhiebe ab und antwortet mit Gegenstößen."),
    st(Fencer, "fm_edge", "Feine Klinge", 0, 1, 3, SchoolDamage(Ph, 3.0), G::Sword, Ph, "+3 % körperlicher Schaden pro Rang."),
    st(Fencer, "fm_eye", "Fechterauge", 0, 2, 3, Crit(1.5), G::Eye, Ph, "+1,5 % kritische Trefferchance pro Rang."),
    needs(st(Fencer, "fm_counter", "Scharfe Antwort", 1, 0, 3, AbilityDamage(Ab::Riposte, 15.0), G::Parry, Ph, "Die Gegenstöße der Gegenhaltung verursachen 15 % mehr Schaden pro Rang."), "fm_riposte"),
    st(Fencer, "fm_step", "Leichter Schritt", 1, 2, 2, Speed(4.0), G::Boot, Ph, "+4 % Bewegungstempo pro Rang."),
    st(Fencer, "fm_tempo", "Takt der Klinge", 2, 0, 3, Haste(2.0), G::Swirl, Ph, "+2 % Tempo pro Rang."),
    st(Fencer, "fm_rush", "Klingenlauf", 2, 1, 1, Grants(Ab::BladeRush), G::Rush, Ph, "Erlernt Klingenlauf: Ihr stürmt durch Euer Ziel hindurch und schneidet alles auf dem Weg."),
    st(Fencer, "fm_hs", "Präziser Stoß", 2, 2, 3, AbilityDamage(Ab::HeroicStrike, 8.0), G::Sword, Ph, "Heldenhafter Stoß verursacht 8 % mehr Schaden pro Rang."),
    needs(st(Fencer, "fm_flow", "Fechtfluss", 3, 0, 1, Flag(TalentFlag::FencerFlow), G::Rush, Ph, "Jeder kritische Nahkampftreffer verkürzt die Abklingzeit von Klingenlauf um 2 Sek."), "fm_rush"),
    needs(st(Fencer, "fm_rush2", "Wirbelnde Schneide", 3, 1, 3, AbilityDamage(Ab::BladeRush, 12.0), G::Rush, Ph, "Klingenlauf verursacht 12 % mehr Schaden pro Rang."), "fm_rush"),
    st(Fencer, "fm_all", "Meisterschaft", 3, 2, 2, AllDamage(3.0), G::Crown, Ph, "+3 % Schaden pro Rang."),
    st(Fencer, "fm_parry", "Schnelle Parade", 4, 0, 2, Cooldown(Ab::Riposte, 3.0), G::Parry, Ph, "Abklingzeit von Gegenhaltung −3 Sek. pro Rang."),
    needs(st(Fencer, "fm_cuts", "Hundert Schnitte", 4, 1, 1, Grants(Ab::HundredCuts), G::Cuts, Ph, "Erlernt Hundert Schnitte: sechs blitzschnelle Schnitte, der letzte immer kritisch."), "fm_rush2"),
    // ================================================================ Krieger · Eisenwall
    st(Ironwall, "ew_call", "Eiserner Ruf", 0, 0, 1, Grants(Ab::IronCall), G::Horn, Ho, "Erlernt Eiserner Ruf: alle Gegner um Euch greifen nur noch Euch an, und jeder macht Euch härter."),
    st(Ironwall, "ew_hp", "Eisenleib", 0, 1, 3, Health(4.0), G::Heart, Ph, "+4 % maximale Gesundheit pro Rang."),
    st(Ironwall, "ew_armor", "Gehärteter Stahl", 0, 2, 3, Armor(2.0), G::Shield, Ph, "−2 % erlittener Schaden pro Rang."),
    needs(st(Ironwall, "ew_call2", "Donnernde Stimme", 1, 0, 3, Cooldown(Ab::IronCall, 3.0), G::Horn, Ho, "Abklingzeit von Eiserner Ruf −3 Sek. pro Rang."), "ew_call"),
    st(Ironwall, "ew_wall", "Ehernes Bollwerk", 1, 2, 2, Cooldown(Ab::ShieldWall, 10.0), G::Shield, Ho, "Abklingzeit von Schildwall −10 Sek. pro Rang."),
    st(Ironwall, "ew_rage", "Zorn des Verteidigers", 2, 0, 3, Regen(10.0), G::Fist, Ph, "Ihr erzeugt 10 % mehr Wut pro Rang."),
    st(Ironwall, "ew_throw", "Schildwurf", 2, 1, 1, Grants(Ab::ShieldThrow), G::ShieldThrow, Ph, "Erlernt Schildwurf: Euer Schild springt von Feind zu Feind und unterbricht Zauber."),
    st(Ironwall, "ew_clap", "Bebender Boden", 2, 2, 3, AbilityDamage(Ab::ThunderClap, 10.0), G::Burst, Ph, "Donnerschlag verursacht 10 % mehr Schaden pro Rang."),
    needs(st(Ironwall, "ew_reflect", "Vergeltung", 3, 0, 1, Flag(TalentFlag::IronReprisal), G::Tower, Ho, "Solange Schildwall wirkt, fallen 30 % des erlittenen Schadens auf den Angreifer zurück."), "ew_throw"),
    needs(st(Ironwall, "ew_throw2", "Wuchtiger Wurf", 3, 1, 3, AbilityDamage(Ab::ShieldThrow, 12.0), G::ShieldThrow, Ph, "Schildwurf verursacht 12 % mehr Schaden pro Rang."), "ew_throw"),
    st(Ironwall, "ew_hp2", "Unverwüstlich", 3, 2, 2, Health(5.0), G::Heart, Ph, "+5 % maximale Gesundheit pro Rang."),
    st(Ironwall, "ew_throw3", "Rückkehrender Schild", 4, 0, 2, Cooldown(Ab::ShieldThrow, 2.0), G::ShieldThrow, Ph, "Abklingzeit von Schildwurf −2 Sek. pro Rang."),
    needs(st(Ironwall, "ew_bastion", "Eiserne Bastion", 4, 1, 1, Grants(Ab::IronBastion), G::Tower, Ho, "Erlernt Eiserne Bastion: Ihr werdet zur Festung, die Schläge zurückwirft."), "ew_throw2"),
    // ================================================================ Magier · Sternenschmied
    st(Starsmith, "ss_shards", "Sternsplitter", 0, 0, 1, Grants(Ab::StarShards), G::Stars, Arc, "Erlernt Sternsplitter: drei Sterne stürzen nacheinander auf den Zielort."),
    st(Starsmith, "ss_arcane", "Himmelsglut", 0, 1, 3, SchoolDamage(Arc, 4.0), G::Star, Arc, "+4 % Arkanschaden pro Rang."),
    st(Starsmith, "ss_crit", "Funkelnde Gedanken", 0, 2, 3, Crit(1.5), G::Star, Arc, "+1,5 % kritische Trefferchance pro Rang."),
    needs(st(Starsmith, "ss_shards2", "Schwere Sterne", 1, 0, 3, AbilityDamage(Ab::StarShards, 10.0), G::Stars, Arc, "Sternsplitter verursacht 10 % mehr Schaden pro Rang."), "ss_shards"),
    st(Starsmith, "ss_cast", "Rasche Schmiede", 1, 2, 2, CastTime(Ab::StarShards, 0.3), G::Stars, Arc, "Zauberzeit von Sternsplitter −0,3 Sek. pro Rang."),
    st(Starsmith, "ss_regen", "Sternenquell", 2, 0, 3, Regen(8.0), G::Drop, Arc, "+8 % Manaregeneration pro Rang."),
    st(Starsmith, "ss_beam", "Sternenstrahl", 2, 1, 1, Grants(Ab::StarBeam), G::Beam, Arc, "Erlernt Sternenstrahl: ein Strahl aus Sternenlicht folgt Eurem Ziel."),
    st(Starsmith, "ss_missiles", "Kometenschweif", 2, 2, 3, AbilityDamage(Ab::ArcaneMissiles, 8.0), G::Star, Arc, "Arkane Geschosse verursachen 8 % mehr Schaden pro Rang."),
    needs(st(Starsmith, "ss_fall", "Sternschnuppen", 3, 0, 1, Flag(TalentFlag::Starfall), G::Stars, Arc, "Kritische Arkantreffer lassen einen kleinen Stern auf das Ziel fallen: 30 % des Treffers an allen Gegnern im Umkreis von 3 m."), "ss_beam"),
    needs(st(Starsmith, "ss_beam2", "Gebündeltes Licht", 3, 1, 3, AbilityDamage(Ab::StarBeam, 10.0), G::Beam, Arc, "Sternenstrahl verursacht 10 % mehr Schaden pro Rang."), "ss_beam"),
    st(Starsmith, "ss_all", "Sternenmacht", 3, 2, 2, AllDamage(3.0), G::Crown, Arc, "+3 % Schaden pro Rang."),
    st(Starsmith, "ss_beamcd", "Unstillbares Licht", 4, 0, 2, Cooldown(Ab::StarBeam, 2.0), G::Beam, Arc, "Abklingzeit von Sternenstrahl −2 Sek. pro Rang."),
    needs(st(Starsmith, "ss_black", "Schwarzer Stern", 4, 1, 1, Grants(Ab::BlackStar), G::Vortex, Arc, "Erlernt Schwarzer Stern: ein Stern, der alle Feinde zu sich reißt und in sich zusammenfällt."), "ss_beam2"),
    // ================================================================ Magier · Zeitwirker
    st(Timeweaver, "zw_leap", "Zeitsprung", 0, 0, 1, Grants(Ab::TimeLeap), G::Hourglass, Arc, "Erlernt Zeitsprung: Ihr springt an den Ort und in den Zustand von vor 4 Sek. zurück."),
    st(Timeweaver, "zw_haste", "Beschleunigter Puls", 0, 1, 3, Haste(2.5), G::Hourglass, Arc, "+2,5 % Tempo pro Rang."),
    st(Timeweaver, "zw_hp", "Zähe Gegenwart", 0, 2, 3, Health(4.0), G::Heart, Arc, "+4 % maximale Gesundheit pro Rang."),
    needs(st(Timeweaver, "zw_leap2", "Kurze Schleife", 1, 0, 3, Cooldown(Ab::TimeLeap, 4.0), G::Hourglass, Arc, "Abklingzeit von Zeitsprung −4 Sek. pro Rang."), "zw_leap"),
    st(Timeweaver, "zw_blink", "Gefaltete Wege", 1, 2, 2, Cooldown(Ab::Blink, 3.0), G::Eye, Arc, "Abklingzeit von Blinzeln −3 Sek. pro Rang."),
    st(Timeweaver, "zw_arcane", "Arkane Fäden", 2, 0, 3, SchoolDamage(Arc, 4.0), G::Star, Arc, "+4 % Arkanschaden pro Rang."),
    st(Timeweaver, "zw_stasis", "Zeitfessel", 2, 1, 1, Grants(Ab::Stasis), G::Shackle, Arc, "Erlernt Zeitfessel: hält ein Ziel in der Zeit fest und lässt seinen Schaden nachhallen."),
    st(Timeweaver, "zw_frost", "Kalte Ewigkeit", 2, 2, 3, AbilityDamage(Ab::Frostbolt, 8.0), G::Snowflake, Arc, "Frostblitz verursacht 8 % mehr Schaden pro Rang."),
    needs(st(Timeweaver, "zw_echo", "Nachhall", 3, 0, 1, Flag(TalentFlag::TimeEcho), G::Shackle, Arc, "Zeitfessel gibt bei ihrem Ende den ganzen gespeicherten Schaden frei statt der Hälfte."), "zw_stasis"),
    needs(st(Timeweaver, "zw_stasis2", "Enge Fessel", 3, 1, 3, Cooldown(Ab::Stasis, 3.0), G::Shackle, Arc, "Abklingzeit von Zeitfessel −3 Sek. pro Rang."), "zw_stasis"),
    st(Timeweaver, "zw_crit", "Vorausschau", 3, 2, 2, Crit(2.0), G::Eye, Arc, "+2 % kritische Trefferchance pro Rang."),
    st(Timeweaver, "zw_stasisdmg", "Aufgestaute Zeit", 4, 0, 2, AbilityDamage(Ab::Stasis, 15.0), G::Shackle, Arc, "Zeitfessel verursacht 15 % mehr Schaden pro Rang."),
    needs(st(Timeweaver, "zw_rift", "Zeitriss", 4, 1, 1, Grants(Ab::TimeRift), G::Clock, Arc, "Erlernt Zeitriss: die Zeit um Euch reißt auf und alles verlangsamt sich."), "zw_stasis2"),
    // ================================================================ Waldläufer · Tierbändiger
    st(Beastbinder, "tb_rend", "Befehl: Reißen", 0, 0, 1, Grants(Ab::CommandRend), G::Fang, Na, "Erlernt Befehl: Reißen: Euer Geisterwolf springt Euer Ziel an und betäubt es."),
    st(Beastbinder, "tb_nature", "Geist der Wildnis", 0, 1, 3, SchoolDamage(Na, 4.0), G::Leaf, Na, "+4 % Naturschaden pro Rang."),
    st(Beastbinder, "tb_hp", "Rudelfell", 0, 2, 3, Health(4.0), G::Heart, Na, "+4 % maximale Gesundheit pro Rang."),
    needs(st(Beastbinder, "tb_rend2", "Scharfe Fänge", 1, 0, 3, AbilityDamage(Ab::CommandRend, 12.0), G::Fang, Na, "Befehl: Reißen verursacht 12 % mehr Schaden pro Rang."), "tb_rend"),
    st(Beastbinder, "tb_wolf", "Treuer Ruf", 1, 2, 2, CastTime(Ab::SpiritWolf, 0.6), G::Paw, Na, "Zauberzeit von Geisterwolf −0,6 Sek. pro Rang."),
    st(Beastbinder, "tb_regen", "Ruhiger Atem", 2, 0, 3, Regen(8.0), G::Feather, Na, "+8 % Fokusregeneration pro Rang."),
    st(Beastbinder, "tb_bear", "Geisterbär", 2, 1, 1, Grants(Ab::SpiritBear), G::Bear, Na, "Erlernt Geisterbär: ein Bär aus Geisterlicht stellt sich vor Euch und zieht die Feinde auf sich."),
    st(Beastbinder, "tb_rejuv", "Pflege des Rudels", 2, 2, 3, AbilityDamage(Ab::Rejuvenation, 12.0), G::Leaf, Na, "Verjüngung heilt 12 % mehr pro Rang."),
    needs(st(Beastbinder, "tb_bond", "Rudelbindung", 3, 0, 1, Flag(TalentFlag::PackBond), G::Paw, Na, "Jeder Biss Eures Geisterwolfs und Geisterbären heilt Euch um 1 % Eurer max. Gesundheit."), "tb_bear"),
    needs(st(Beastbinder, "tb_bear2", "Großer Bär", 3, 1, 3, Cooldown(Ab::SpiritBear, 5.0), G::Bear, Na, "Abklingzeit von Geisterbär −5 Sek. pro Rang."), "tb_bear"),
    st(Beastbinder, "tb_all", "Ruf der Jagd", 3, 2, 2, AllDamage(3.0), G::Crown, Na, "+3 % Schaden pro Rang."),
    st(Beastbinder, "tb_rendcd", "Schneller Befehl", 4, 0, 2, Cooldown(Ab::CommandRend, 2.0), G::Fang, Na, "Abklingzeit von Befehl: Reißen −2 Sek. pro Rang."),
    needs(st(Beastbinder, "tb_herd", "Geisterherde", 4, 1, 1, Grants(Ab::SpiritHerd), G::Antlers, Na, "Erlernt Geisterherde: eine Herde aus Geistern stürmt durch die Reihen der Feinde."), "tb_bear2"),
    // ================================================================ Waldläufer · Schattenschütze
    st(Shadowshot, "sc_mark", "Todesmal", 0, 0, 1, Grants(Ab::DeathMark), G::Target, Sh, "Erlernt Todesmal: das gezeichnete Ziel erleidet mehr Schaden und gibt im Tod Fokus zurück."),
    st(Shadowshot, "sc_phys", "Dunkle Spitzen", 0, 1, 3, SchoolDamage(Sh, 5.0), G::Arrow, Sh, "+5 % Schattenschaden pro Rang."),
    st(Shadowshot, "sc_crit", "Kaltes Auge", 0, 2, 3, Crit(1.5), G::Eye, Sh, "+1,5 % kritische Trefferchance pro Rang."),
    needs(st(Shadowshot, "sc_mark2", "Tiefes Mal", 1, 0, 3, Cooldown(Ab::DeathMark, 1.0), G::Target, Sh, "Abklingzeit von Todesmal −1 Sek. pro Rang."), "sc_mark"),
    st(Shadowshot, "sc_aimed", "Stille Hand", 1, 2, 2, CastTime(Ab::AimedShot, 0.25), G::Crossbow, Ph, "Zauberzeit von Gezieltem Schuss −0,25 Sek. pro Rang."),
    st(Shadowshot, "sc_haste", "Lautlose Sehne", 2, 0, 3, Haste(2.0), G::Feather, Sh, "+2 % Tempo pro Rang."),
    st(Shadowshot, "sc_arrow", "Schattenpfeil", 2, 1, 1, Grants(Ab::ShadowArrow), G::TwinArrow, Sh, "Erlernt Schattenpfeil: ein Pfeil aus Dunkelheit, dessen Echo ein zweites Mal trifft."),
    st(Shadowshot, "sc_kill", "Letzter Schatten", 2, 2, 3, AbilityDamage(Ab::KillShot, 10.0), G::Skull, Ph, "Tödlicher Schuss verursacht 10 % mehr Schaden pro Rang."),
    needs(st(Shadowshot, "sc_harvest", "Schattenernte", 3, 0, 1, Flag(TalentFlag::ShadowHarvest), G::Target, Sh, "Stirbt ein Ziel mit Todesmal, sind Schattenpfeil und Tödlicher Schuss sofort wieder bereit."), "sc_arrow"),
    needs(st(Shadowshot, "sc_arrow2", "Schwarze Federn", 3, 1, 3, AbilityDamage(Ab::ShadowArrow, 12.0), G::TwinArrow, Sh, "Schattenpfeil verursacht 12 % mehr Schaden pro Rang."), "sc_arrow"),
    st(Shadowshot, "sc_speed", "Leiser Gang", 3, 2, 2, Speed(4.0), G::Boot, Sh, "+4 % Bewegungstempo pro Rang."),
    st(Shadowshot, "sc_arrowcd", "Rascher Schatten", 4, 0, 2, Cooldown(Ab::ShadowArrow, 2.0), G::TwinArrow, Sh, "Abklingzeit von Schattenpfeil −2 Sek. pro Rang."),
    needs(st(Shadowshot, "sc_night", "Nachtfall", 4, 1, 1, Grants(Ab::Nightfall), G::Moon, Sh, "Erlernt Nachtfall: die Nacht verbirgt Euch, und jeder Schuss sucht die Schwachstelle."), "sc_arrow2"),
    // ================================================================ Schamane · Sturmherold
    st(Stormherald, "sh_totem", "Sturmtotem", 0, 0, 1, Grants(Ab::StormTotem), G::Totem, Na, "Erlernt Sturmtotem: ein Totem, dessen Blitze von Feind zu Feind springen."),
    st(Stormherald, "sh_nature", "Gewitterblut", 0, 1, 3, SchoolDamage(Na, 4.0), G::Bolt, Na, "+4 % Naturschaden pro Rang."),
    st(Stormherald, "sh_crit", "Funkenflug", 0, 2, 3, Crit(1.5), G::Star, Na, "+1,5 % kritische Trefferchance pro Rang."),
    needs(st(Stormherald, "sh_totem2", "Hohes Totem", 1, 0, 3, AbilityDamage(Ab::StormTotem, 12.0), G::Totem, Na, "Das Sturmtotem verursacht 12 % mehr Schaden pro Rang."), "sh_totem"),
    st(Stormherald, "sh_chain", "Weite Sprünge", 1, 2, 2, Cooldown(Ab::ChainLightning, 1.5), G::Bolt, Na, "Abklingzeit von Kettenblitz −1,5 Sek. pro Rang."),
    st(Stormherald, "sh_haste", "Wirbelwind", 2, 0, 3, Haste(2.0), G::Feather, Na, "+2 % Tempo pro Rang."),
    st(Stormherald, "sh_ball", "Kugelblitz", 2, 1, 1, Grants(Ab::BallLightning), G::Orb, Na, "Erlernt Kugelblitz: eine Kugel aus Blitzen treibt durch die Feinde und entlädt sich."),
    st(Stormherald, "sh_bolt", "Grelle Blitze", 2, 2, 3, AbilityDamage(Ab::LightningBolt, 8.0), G::Bolt, Na, "Blitzschlag verursacht 8 % mehr Schaden pro Rang."),
    needs(st(Stormherald, "sh_over", "Überladung", 3, 0, 1, Flag(TalentFlag::Overcharge), G::Bolt, Na, "Eure Naturtreffer lassen mit 15 % Chance einen Blitz auf einen nahen Gegner überspringen (50 % des Treffers)."), "sh_ball"),
    needs(st(Stormherald, "sh_ball2", "Dichte Ladung", 3, 1, 3, AbilityDamage(Ab::BallLightning, 12.0), G::Orb, Na, "Kugelblitz verursacht 12 % mehr Schaden pro Rang."), "sh_ball"),
    st(Stormherald, "sh_all", "Sturmgewalt", 3, 2, 2, AllDamage(3.0), G::Crown, Na, "+3 % Schaden pro Rang."),
    st(Stormherald, "sh_ballcast", "Schnelle Ladung", 4, 0, 2, CastTime(Ab::BallLightning, 0.4), G::Orb, Na, "Zauberzeit von Kugelblitz −0,4 Sek. pro Rang."),
    needs(st(Stormherald, "sh_crown", "Gewitterkrone", 4, 1, 1, Grants(Ab::ThunderCrown), G::Cloud, Na, "Erlernt Gewitterkrone: das Gewitter krönt Euch, und seine Blitze schlagen in Eure Feinde."), "sh_ball2"),
    // ================================================================ Schamane · Ahnensprecher
    st(Ancestral, "as_spirit", "Ahnengeist", 0, 0, 1, Grants(Ab::AncestorSpirit), G::Spirit, Ho, "Erlernt Ahnengeist: ein Ahne kämpft an Eurer Seite und heilt Euch."),
    st(Ancestral, "as_holy", "Stimme der Ahnen", 0, 1, 3, SchoolDamage(Ho, 5.0), G::Spirit, Ho, "+5 % Heiligschaden und -heilung pro Rang."),
    st(Ancestral, "as_hp", "Ahnenblut", 0, 2, 3, Health(4.0), G::Heart, Ho, "+4 % maximale Gesundheit pro Rang."),
    needs(st(Ancestral, "as_spirit2", "Alter Geist", 1, 0, 3, AbilityDamage(Ab::AncestorSpirit, 15.0), G::Spirit, Ho, "Der Ahnengeist heilt und trifft 15 % stärker pro Rang."), "as_spirit"),
    st(Ancestral, "as_wave", "Ruhige Wasser", 1, 2, 2, CastTime(Ab::HealingWave, 0.3), G::Drop, Na, "Zauberzeit von Welle der Heilung −0,3 Sek. pro Rang."),
    st(Ancestral, "as_regen", "Ahnenquell", 2, 0, 3, Regen(8.0), G::Drop, Ho, "+8 % Manaregeneration pro Rang."),
    st(Ancestral, "as_ward", "Ahnenschild", 2, 1, 1, Grants(Ab::AncestralWard), G::Ward, Ho, "Erlernt Ahnenschild: ein Schild, der beim Brechen in heiliges Licht zerspringt."),
    st(Ancestral, "as_heal", "Tiefe Gezeiten", 2, 2, 3, AbilityDamage(Ab::HealingWave, 10.0), G::Drop, Na, "Welle der Heilung heilt 10 % mehr pro Rang."),
    needs(st(Ancestral, "as_guard", "Ahnenwacht", 3, 0, 1, Flag(TalentFlag::AncestralGuard), G::Ward, Ho, "Fallt Ihr unter 30 % Gesundheit, legt sich ein Schild von 20 % Eurer max. Gesundheit um Euch (einmal alle 60 Sek.)."), "as_ward"),
    needs(st(Ancestral, "as_ward2", "Fester Glaube", 3, 1, 3, Cooldown(Ab::AncestralWard, 3.0), G::Ward, Ho, "Abklingzeit von Ahnenschild −3 Sek. pro Rang."), "as_ward"),
    st(Ancestral, "as_armor", "Geisterpanzer", 3, 2, 2, Armor(3.0), G::Shield, Ho, "−3 % erlittener Schaden pro Rang."),
    st(Ancestral, "as_spiritcd", "Gerufen", 4, 0, 2, Cooldown(Ab::AncestorSpirit, 6.0), G::Spirit, Ho, "Abklingzeit von Ahnengeist −6 Sek. pro Rang."),
    needs(st(Ancestral, "as_tide", "Flut der Ahnen", 4, 1, 1, Grants(Ab::AncestralTide), G::Wave, Ho, "Erlernt Flut der Ahnen: eine Flut aus Geistern heilt alle und spült jedes Leid fort."), "as_ward2"),
    // ================================================================ Druide · Blütenhüter
    st(Bloomkeeper, "bh_grove", "Blütenhain", 0, 0, 1, Grants(Ab::BloomGrove), G::Tree, Na, "Erlernt Blütenhain: ein Hain um Euch heilt Euch und Eure Gefährten und hemmt die Feinde."),
    st(Bloomkeeper, "bh_nature", "Lebenssaft", 0, 1, 3, SchoolDamage(Na, 4.0), G::Leaf, Na, "+4 % Naturschaden und -heilung pro Rang."),
    st(Bloomkeeper, "bh_hp", "Tiefe Wurzeln", 0, 2, 3, Health(4.0), G::Heart, Na, "+4 % maximale Gesundheit pro Rang."),
    needs(st(Bloomkeeper, "bh_grove2", "Duftende Blüten", 1, 0, 3, AbilityDamage(Ab::BloomGrove, 12.0), G::Tree, Na, "Blütenhain heilt 12 % mehr pro Rang."), "bh_grove"),
    st(Bloomkeeper, "bh_regrow", "Schnelles Grün", 1, 2, 2, CastTime(Ab::Regrowth, 0.3), G::Leaf, Na, "Zauberzeit von Nachwachsen −0,3 Sek. pro Rang."),
    st(Bloomkeeper, "bh_regen", "Morgentau", 2, 0, 3, Regen(8.0), G::Drop, Na, "+8 % Manaregeneration pro Rang."),
    st(Bloomkeeper, "bh_bloom", "Lebensblüte", 2, 1, 1, Grants(Ab::Lifebloom), G::Flower, Na, "Erlernt Lebensblüte: eine Blüte, die heilend aufbricht, wenn Ihr sie braucht."),
    st(Bloomkeeper, "bh_entangle", "Zähe Ranken", 2, 2, 3, AbilityDamage(Ab::Entangle, 15.0), G::Trap, Na, "Wucherwurzeln verursachen 15 % mehr Schaden pro Rang."),
    needs(st(Bloomkeeper, "bh_plenty", "Überfluss", 3, 0, 1, Flag(TalentFlag::Overgrowth), G::Flower, Na, "Heilung über Eure volle Gesundheit hinaus wird zu einem Schild (bis zu 15 % Eurer max. Gesundheit)."), "bh_bloom"),
    needs(st(Bloomkeeper, "bh_bloom2", "Volle Blüte", 3, 1, 3, AbilityDamage(Ab::Lifebloom, 12.0), G::Flower, Na, "Lebensblüte heilt 12 % mehr pro Rang."), "bh_bloom"),
    st(Bloomkeeper, "bh_armor", "Rindenschutz", 3, 2, 2, Armor(3.0), G::Shield, Na, "−3 % erlittener Schaden pro Rang."),
    st(Bloomkeeper, "bh_grovecd", "Rasches Erblühen", 4, 0, 2, Cooldown(Ab::BloomGrove, 3.0), G::Tree, Na, "Abklingzeit von Blütenhain −3 Sek. pro Rang."),
    needs(st(Bloomkeeper, "bh_wake", "Erwachen des Hains", 4, 1, 1, Grants(Ab::GroveAwakening), G::Sprout, Na, "Erlernt Erwachen des Hains: der Wald erwacht, hält die Feinde fest und heilt Euch."), "bh_bloom2"),
    // ================================================================ Druide · Wilde Bestie
    st(WildBeast, "wb_roar", "Urgebrüll", 0, 0, 1, Grants(Ab::PrimalRoar), G::Roar, Ph, "Erlernt Urgebrüll (Bärengestalt): alle Feinde um Euch greifen nur Euch an und werden geschwächt."),
    st(WildBeast, "wb_claws", "Reißende Krallen", 0, 1, 3, SchoolDamage(Ph, 3.0), G::Claw, Ph, "+3 % körperlicher Schaden pro Rang."),
    st(WildBeast, "wb_hide", "Wildes Fell", 0, 2, 3, Armor(2.0), G::Shield, Ph, "−2 % erlittener Schaden pro Rang."),
    needs(st(WildBeast, "wb_roar2", "Grollende Kehle", 1, 0, 3, Cooldown(Ab::PrimalRoar, 3.0), G::Roar, Ph, "Abklingzeit von Urgebrüll −3 Sek. pro Rang."), "wb_roar"),
    st(WildBeast, "wb_maul", "Schwere Pranke", 1, 2, 2, AbilityDamage(Ab::Maul, 10.0), G::Paw, Ph, "Prankenhieb verursacht 10 % mehr Schaden pro Rang."),
    st(WildBeast, "wb_crit", "Witterung", 2, 0, 3, Crit(1.5), G::Eye, Ph, "+1,5 % kritische Trefferchance pro Rang."),
    st(WildBeast, "wb_pounce", "Raubsprung", 2, 1, 1, Grants(Ab::Pounce), G::Claw, Ph, "Erlernt Raubsprung (Wolfsgestalt): Ihr springt Eure Beute an und lasst sie bluten."),
    st(WildBeast, "wb_shred", "Tiefe Wunden", 2, 2, 3, AbilityDamage(Ab::Shred, 10.0), G::Fist, Ph, "Zerfetzen verursacht 10 % mehr Schaden pro Rang."),
    needs(st(WildBeast, "wb_blood", "Blutwitterung", 3, 0, 1, Flag(TalentFlag::BloodScent), G::Drop, Ph, "Eure Nahkampftreffer gegen blutende Ziele verursachen 15 % zusätzlichen Schaden."), "wb_pounce"),
    needs(st(WildBeast, "wb_pounce2", "Weiter Sprung", 3, 1, 3, AbilityDamage(Ab::Pounce, 12.0), G::Claw, Ph, "Raubsprung verursacht 12 % mehr Schaden pro Rang."), "wb_pounce"),
    st(WildBeast, "wb_hp", "Zähes Tier", 3, 2, 2, Health(5.0), G::Heart, Ph, "+5 % maximale Gesundheit pro Rang."),
    st(WildBeast, "wb_pouncecd", "Lauernd", 4, 0, 2, Cooldown(Ab::Pounce, 2.0), G::Claw, Ph, "Abklingzeit von Raubsprung −2 Sek. pro Rang."),
    needs(st(WildBeast, "wb_pack", "Rudelruf", 4, 1, 1, Grants(Ab::PackCall), G::Howl, Ph, "Erlernt Rudelruf (Wolfsgestalt): Euer Heulen ruft zwei Geisterwölfe an Eure Seite."), "wb_pounce2"),
    // ================================================================ Totenbeschwörer · Knochenfürst
    st(BoneLord, "kf_wall", "Knochenwall", 0, 0, 1, Grants(Ab::BoneWall), G::Spikes, Ph, "Erlernt Knochenwall: eine Mauer aus Knochen hält die Feinde fest."),
    st(BoneLord, "kf_hp", "Knochengerüst", 0, 1, 3, Health(4.0), G::Heart, Ph, "+4 % maximale Gesundheit pro Rang."),
    st(BoneLord, "kf_phys", "Splitternde Gebeine", 0, 2, 3, SchoolDamage(Ph, 4.0), G::Bone, Ph, "+4 % körperlicher Schaden pro Rang."),
    needs(st(BoneLord, "kf_wall2", "Spitze Mauer", 1, 0, 3, AbilityDamage(Ab::BoneWall, 15.0), G::Spikes, Ph, "Knochenwall verursacht 15 % mehr Schaden pro Rang."), "kf_wall"),
    st(BoneLord, "kf_armor", "Dichtes Gebein", 1, 2, 2, Cooldown(Ab::BoneArmor, 5.0), G::Shield, Sh, "Abklingzeit von Knochenpanzer −5 Sek. pro Rang."),
    st(BoneLord, "kf_skin", "Beinhaut", 2, 0, 3, Armor(2.0), G::Shield, Ph, "−2 % erlittener Schaden pro Rang."),
    st(BoneLord, "kf_storm", "Knochensturm", 2, 1, 1, Grants(Ab::BoneStorm), G::Orbit, Ph, "Erlernt Knochensturm: Splitter wirbeln um Euch und stärken Euren Schild."),
    st(BoneLord, "kf_spear", "Lange Speere", 2, 2, 3, AbilityDamage(Ab::BoneSpear, 10.0), G::Bone, Ph, "Knochenspeer verursacht 10 % mehr Schaden pro Rang."),
    needs(st(BoneLord, "kf_grave", "Totengräber", 3, 0, 1, Flag(TalentFlag::Gravedigger), G::Bone, Sh, "Stirbt ein Gegner in Eurer Nähe (15 m), erhebt sich mit 30 % Chance ein Skelettkrieger, der Euch 20 Sek. lang dient."), "kf_storm"),
    needs(st(BoneLord, "kf_storm2", "Wirbelnde Splitter", 3, 1, 3, AbilityDamage(Ab::BoneStorm, 12.0), G::Orbit, Ph, "Knochensturm verursacht 12 % mehr Schaden pro Rang."), "kf_storm"),
    st(BoneLord, "kf_hp2", "Unzerbrechlich", 3, 2, 2, Health(5.0), G::Heart, Ph, "+5 % maximale Gesundheit pro Rang."),
    st(BoneLord, "kf_wallcd", "Schnelles Mauern", 4, 0, 2, Cooldown(Ab::BoneWall, 3.0), G::Spikes, Ph, "Abklingzeit von Knochenwall −3 Sek. pro Rang."),
    needs(st(BoneLord, "kf_cage", "Seelenkäfig", 4, 1, 1, Grants(Ab::SoulCage), G::Cage, Sh, "Erlernt Seelenkäfig: Käfige aus Knochen schließen alle Feinde um Euch ein."), "kf_storm2"),
    // ================================================================ Totenbeschwörer · Pestsäer
    st(PlagueSower, "ps_seed", "Seuchenkeim", 0, 0, 1, Grants(Ab::PlagueSeed), G::Spore, Na, "Erlernt Seuchenkeim: eine Seuche, die beim Tod ihres Wirts auf die Nächsten überspringt."),
    st(PlagueSower, "ps_nature", "Faules Blut", 0, 1, 3, SchoolDamage(Na, 4.0), G::Drop, Na, "+4 % Naturschaden pro Rang."),
    st(PlagueSower, "ps_shadow", "Dunkle Saat", 0, 2, 3, SchoolDamage(Sh, 4.0), G::Skull, Sh, "+4 % Schattenschaden pro Rang."),
    needs(st(PlagueSower, "ps_seed2", "Bösartiger Keim", 1, 0, 3, AbilityDamage(Ab::PlagueSeed, 12.0), G::Spore, Na, "Seuchenkeim verursacht 12 % mehr Schaden pro Rang."), "ps_seed"),
    st(PlagueSower, "ps_cloud", "Dicke Luft", 1, 2, 2, Cooldown(Ab::PlagueCloud, 2.0), G::Drop, Na, "Abklingzeit von Seuchenwolke −2 Sek. pro Rang."),
    st(PlagueSower, "ps_regen", "Pestquell", 2, 0, 3, Regen(8.0), G::Drop, Sh, "+8 % Manaregeneration pro Rang."),
    st(PlagueSower, "ps_burst", "Pestausbruch", 2, 1, 1, Grants(Ab::PlagueBurst), G::Boil, Na, "Erlernt Pestausbruch: alle Eure Seuchen brechen auf einmal auf."),
    st(PlagueSower, "ps_corrupt", "Tiefe Verderbnis", 2, 2, 3, AbilityDamage(Ab::Corruption, 10.0), G::Drop, Sh, "Verderbnis verursacht 10 % mehr Schaden pro Rang."),
    needs(st(PlagueSower, "ps_virulence", "Virulenz", 3, 0, 1, Flag(TalentFlag::Virulence), G::Spore, Na, "Seuchenkeim springt auf bis zu 4 statt 2 Gegner über, und Pestausbruch heilt Euch um 2 % je getroffenen Gegner."), "ps_burst"),
    needs(st(PlagueSower, "ps_burst2", "Eitrige Wunden", 3, 1, 3, AbilityDamage(Ab::PlagueBurst, 12.0), G::Boil, Na, "Pestausbruch verursacht 12 % mehr Schaden pro Rang."), "ps_burst"),
    st(PlagueSower, "ps_haste", "Fieber", 3, 2, 2, Haste(3.0), G::Feather, Sh, "+3 % Tempo pro Rang."),
    st(PlagueSower, "ps_burstcd", "Reife Beulen", 4, 0, 2, Cooldown(Ab::PlagueBurst, 2.0), G::Boil, Na, "Abklingzeit von Pestausbruch −2 Sek. pro Rang."),
    needs(st(PlagueSower, "ps_great", "Große Seuche", 4, 1, 1, Grants(Ab::GreatPlague), G::Plague, Na, "Erlernt Große Seuche: Eure Seuchen springen auf alle Feinde über und wüten doppelt so schnell."), "ps_burst2"),
    // ================================================================ Krieger · Sturmbrecher
    st(Stormbreaker, "sb_blow", "Zornesschlag", 0, 0, 1, Grants(Ab::RageBlow), G::Axe, Ph, "Erlernt Zornesschlag: ein Hieb, der all Eure Wut verbraucht und mit jedem Punkt härter trifft."),
    st(Stormbreaker, "sb_edge", "Schartige Klinge", 0, 1, 3, SchoolDamage(Ph, 3.0), G::Sword, Ph, "+3 % körperlicher Schaden pro Rang."),
    st(Stormbreaker, "sb_crit", "Blutdurst", 0, 2, 3, Crit(1.5), G::Eye, Fi, "+1,5 % kritische Trefferchance pro Rang."),
    needs(st(Stormbreaker, "sb_blow2", "Schwerer Zorn", 1, 0, 3, AbilityDamage(Ab::RageBlow, 12.0), G::Axe, Ph, "Zornesschlag verursacht 12 % mehr Schaden pro Rang."), "sb_blow"),
    st(Stormbreaker, "sb_speed", "Stürmischer Schritt", 1, 2, 2, Speed(4.0), G::Boot, Fi, "+4 % Bewegungstempo pro Rang."),
    st(Stormbreaker, "sb_rage", "Brodelndes Blut", 2, 0, 3, Regen(10.0), G::Fist, Fi, "Ihr erzeugt 10 % mehr Wut pro Rang."),
    st(Stormbreaker, "sb_berserk", "Berserkerwut", 2, 1, 1, Grants(Ab::BerserkerRage), G::Rage, Fi, "Erlernt Berserkerwut: Ihr verfallt in Raserei, schneller und tödlicher, doch ungeschützt."),
    st(Stormbreaker, "sb_ww", "Wirbelnder Stahl", 2, 2, 3, AbilityDamage(Ab::Whirlwind, 10.0), G::Swirl, Ph, "Wirbelwind verursacht 10 % mehr Schaden pro Rang."),
    needs(st(Stormbreaker, "sb_flag", "Unstillbarer Zorn", 3, 0, 1, Flag(TalentFlag::EndlessRage), G::Rage, Ph, "Jeder kritische Nahkampftreffer erzeugt 5 Wut."), "sb_berserk"),
    needs(st(Stormbreaker, "sb_berserk2", "Kurzer Atem", 3, 1, 3, Cooldown(Ab::BerserkerRage, 5.0), G::Rage, Fi, "Abklingzeit von Berserkerwut −5 Sek. pro Rang."), "sb_berserk"),
    st(Stormbreaker, "sb_all", "Sturmgewalt des Kriegers", 3, 2, 2, AllDamage(3.0), G::Crown, Fi, "+3 % Schaden pro Rang."),
    st(Stormbreaker, "sb_hp", "Narbenhaut", 4, 0, 2, Health(5.0), G::Heart, Ph, "+5 % maximale Gesundheit pro Rang."),
    needs(st(Stormbreaker, "sb_storm", "Entfesselter Sturm", 4, 1, 1, Grants(Ab::UnleashedStorm), G::Tornado, Ph, "Erlernt Entfesselter Sturm: Ihr wirbelt als Sturm aus Stahl umher und reißt die Feinde zu Euch."), "sb_berserk2"),
    // ================================================================ Magier · Astralweber
    st(Astralweaver, "aw_void", "Leerenblitz", 0, 0, 1, Grants(Ab::VoidBolt), G::Void, Sh, "Erlernt Leerenblitz: ein Blitz aus Leere, der auf einen weiteren Gegner überspringt."),
    st(Astralweaver, "aw_shadow", "Dunkle Fäden", 0, 1, 3, SchoolDamage(Sh, 4.0), G::Skull, Sh, "+4 % Schattenschaden pro Rang."),
    st(Astralweaver, "aw_arc", "Sternfäden", 0, 2, 3, SchoolDamage(Arc, 4.0), G::Star, Arc, "+4 % Arkanschaden pro Rang."),
    needs(st(Astralweaver, "aw_void2", "Tiefe Leere", 1, 0, 3, AbilityDamage(Ab::VoidBolt, 12.0), G::Void, Sh, "Leerenblitz verursacht 12 % mehr Schaden pro Rang."), "aw_void"),
    st(Astralweaver, "aw_cast", "Rasches Weben", 1, 2, 2, CastTime(Ab::VoidBolt, 0.25), G::Void, Sh, "Zauberzeit von Leerenblitz −0,25 Sek. pro Rang."),
    st(Astralweaver, "aw_regen", "Astralquell", 2, 0, 3, Regen(8.0), G::Drop, Arc, "+8 % Manaregeneration pro Rang."),
    st(Astralweaver, "aw_web", "Astralnetz", 2, 1, 1, Grants(Ab::AstralWeb), G::Weave, Arc, "Erlernt Astralnetz: ein Netz, in dem jeder Gefangene den Schmerz der anderen teilt."),
    st(Astralweaver, "aw_crit", "Klarer Blick", 2, 2, 3, Crit(1.5), G::Eye, Sh, "+1,5 % kritische Trefferchance pro Rang."),
    needs(st(Astralweaver, "aw_threads", "Leerenfäden", 3, 0, 1, Flag(TalentFlag::VoidThreads), G::Weave, Sh, "Leerenblitz springt auf zwei statt einen weiteren Gegner über."), "aw_web"),
    needs(st(Astralweaver, "aw_web2", "Dichtes Netz", 3, 1, 3, AbilityDamage(Ab::AstralWeb, 12.0), G::Weave, Arc, "Astralnetz verursacht 12 % mehr Schaden pro Rang."), "aw_web"),
    st(Astralweaver, "aw_haste", "Fließende Zeit", 3, 2, 2, Haste(3.0), G::Feather, Arc, "+3 % Tempo pro Rang."),
    st(Astralweaver, "aw_webcd", "Weites Netz", 4, 0, 2, Cooldown(Ab::AstralWeb, 2.0), G::Weave, Sh, "Abklingzeit von Astralnetz −2 Sek. pro Rang."),
    needs(st(Astralweaver, "aw_ascend", "Astrale Entrückung", 4, 1, 1, Grants(Ab::AstralAscension), G::Ascend, Sh, "Erlernt Astrale Entrückung: Ihr löst Euch aus der Welt, und jeder Zauber hallt nach."), "aw_web2"),
    // ================================================================ Waldläufer · Fallensteller
    st(Trapper, "fs_spike", "Stachelfalle", 0, 0, 1, Grants(Ab::SpikeTrap), G::Caltrop, Ph, "Erlernt Stachelfalle: eine Falle voller Stacheln, die tief schneidet und bluten lässt."),
    st(Trapper, "fs_phys", "Scharfe Eisen", 0, 1, 3, SchoolDamage(Ph, 3.0), G::Arrow, Ph, "+3 % körperlicher Schaden pro Rang."),
    st(Trapper, "fs_eye", "Geduldiges Auge", 0, 2, 3, Crit(1.5), G::Eye, Ph, "+1,5 % kritische Trefferchance pro Rang."),
    needs(st(Trapper, "fs_spike2", "Lange Stacheln", 1, 0, 3, AbilityDamage(Ab::SpikeTrap, 12.0), G::Caltrop, Ph, "Stachelfalle verursacht 12 % mehr Schaden pro Rang."), "fs_spike"),
    st(Trapper, "fs_step", "Leiser Fallensteller", 1, 2, 2, Speed(4.0), G::Boot, Ph, "+4 % Bewegungstempo pro Rang."),
    st(Trapper, "fs_focus", "Ruhige Hände", 2, 0, 3, Regen(10.0), G::Feather, Ph, "+10 % Fokusregeneration pro Rang."),
    st(Trapper, "fs_frost", "Frostfalle", 2, 1, 1, Grants(Ab::FrostTrap), G::IceTrap, Fr, "Erlernt Frostfalle: eine Falle, die ihre Opfer in Eis erstarren lässt."),
    st(Trapper, "fs_explo", "Mehr Pulver", 2, 2, 3, AbilityDamage(Ab::ExplosiveTrap, 10.0), G::Burst, Fi, "Sprengfalle verursacht 10 % mehr Schaden pro Rang."),
    needs(st(Trapper, "fs_master", "Fallenmeister", 3, 0, 1, Flag(TalentFlag::TrapMaster), G::Caltrop, Fr, "Eure Fallen lösen im doppelten Umkreis aus und verlangsamen ihre Opfer 3 Sek. lang um 50 %."), "fs_frost"),
    needs(st(Trapper, "fs_frost2", "Bittere Kälte", 3, 1, 3, AbilityDamage(Ab::FrostTrap, 12.0), G::IceTrap, Fr, "Frostfalle verursacht 12 % mehr Schaden pro Rang."), "fs_frost"),
    st(Trapper, "fs_all", "Jagdglück", 3, 2, 2, AllDamage(3.0), G::Crown, Ph, "+3 % Schaden pro Rang."),
    st(Trapper, "fs_spikecd", "Flinke Finger", 4, 0, 2, Cooldown(Ab::SpikeTrap, 1.5), G::Caltrop, Fr, "Abklingzeit von Stachelfalle −1,5 Sek. pro Rang."),
    needs(st(Trapper, "fs_mines", "Minenfeld", 4, 1, 1, Grants(Ab::Minefield), G::Mine, Fi, "Erlernt Minenfeld: sechs Minen verteilen sich um den Zielort und warten auf ihre Opfer."), "fs_frost2"),
    // ================================================================ Schamane · Geistwandler
    st(Spiritwalker, "gw_wolves", "Geisterwölfe", 0, 0, 1, Grants(Ab::FeralSpirits), G::WolfSpirit, Fr, "Erlernt Geisterwölfe: zwei Wölfe aus Frost und Geisterlicht kämpfen an Eurer Seite."),
    st(Spiritwalker, "gw_nat", "Ruf der Wildnis", 0, 1, 3, SchoolDamage(Na, 4.0), G::Leaf, Na, "+4 % Naturschaden pro Rang."),
    st(Spiritwalker, "gw_frost", "Eisiger Atem", 0, 2, 3, SchoolDamage(Fr, 4.0), G::Snowflake, Fr, "+4 % Frostschaden pro Rang."),
    needs(st(Spiritwalker, "gw_wolves2", "Scharfe Geisterfänge", 1, 0, 3, AbilityDamage(Ab::FeralSpirits, 12.0), G::WolfSpirit, Fr, "Geisterwölfe verursachen 12 % mehr Schaden pro Rang."), "gw_wolves"),
    st(Spiritwalker, "gw_hp", "Fell des Winters", 1, 2, 2, Health(4.0), G::Heart, Fr, "+4 % maximale Gesundheit pro Rang."),
    st(Spiritwalker, "gw_regen", "Geisterquell", 2, 0, 3, Regen(8.0), G::Drop, Fr, "+8 % Manaregeneration pro Rang."),
    st(Spiritwalker, "gw_walk", "Geisterwandel", 2, 1, 1, Grants(Ab::SpiritWalk), G::Veil, Fr, "Erlernt Geisterwandel: Ihr tretet durch den Schleier, wo Euch nichts trifft."),
    st(Spiritwalker, "gw_ls", "Heulender Blitz", 2, 2, 3, AbilityDamage(Ab::LightningBolt, 8.0), G::Bolt, Na, "Blitzschlag verursacht 8 % mehr Schaden pro Rang."),
    needs(st(Spiritwalker, "gw_storm", "Sturmfell", 3, 0, 1, Flag(TalentFlag::StormFur), G::WolfSpirit, Na, "Die Bisse Eurer Geisterwölfe rufen mit 20 % Chance einen Blitz auf ihr Ziel herab (die Hälfte des Bisses)."), "gw_walk"),
    needs(st(Spiritwalker, "gw_walk2", "Frostiger Schleier", 3, 1, 3, AbilityDamage(Ab::SpiritWalk, 12.0), G::Veil, Fr, "Geisterwandel verursacht bei seinem Ende 12 % mehr Schaden pro Rang."), "gw_walk"),
    st(Spiritwalker, "gw_haste", "Rastlose Pfoten", 3, 2, 2, Haste(3.0), G::Feather, Fr, "+3 % Tempo pro Rang."),
    st(Spiritwalker, "gw_wolvescd", "Treues Rudel", 4, 0, 2, Cooldown(Ab::FeralSpirits, 3.0), G::WolfSpirit, Na, "Abklingzeit von Geisterwölfe −3 Sek. pro Rang."),
    needs(st(Spiritwalker, "gw_alpha", "Leitwolf der Geister", 4, 1, 1, Grants(Ab::SpiritAlpha), G::Alpha, Fr, "Erlernt Leitwolf der Geister: ein gewaltiger Geisterwolf, dessen Heulen die Feinde erstarren lässt."), "gw_walk2"),
    // ================================================================ Druide · Sternenhüter
    st(Starwarden, "sw_sickle", "Sichelmond", 0, 0, 1, Grants(Ab::MoonSickle), G::Crescent, Arc, "Erlernt Sichelmond: eine Sichel aus Mondlicht, die durch alle Feinde in einer Linie schneidet."),
    st(Starwarden, "sw_arc", "Mondlicht", 0, 1, 3, SchoolDamage(Arc, 4.0), G::Star, Arc, "+4 % Arkanschaden pro Rang."),
    st(Starwarden, "sw_crit", "Sternenblick", 0, 2, 3, Crit(1.5), G::Eye, Arc, "+1,5 % kritische Trefferchance pro Rang."),
    needs(st(Starwarden, "sw_sickle2", "Scharfe Sichel", 1, 0, 3, AbilityDamage(Ab::MoonSickle, 12.0), G::Crescent, Arc, "Sichelmond verursacht 12 % mehr Schaden pro Rang."), "sw_sickle"),
    st(Starwarden, "sw_cast", "Leuchtende Glut", 1, 2, 2, CastTime(Ab::Starfire, 0.4), G::Star, Na, "Zauberzeit von Sternenglut −0,4 Sek. pro Rang."),
    st(Starwarden, "sw_regen", "Nachttau", 2, 0, 3, Regen(8.0), G::Drop, Arc, "+8 % Manaregeneration pro Rang."),
    st(Starwarden, "sw_well", "Mondbrunnen", 2, 1, 1, Grants(Ab::MoonWell), G::Well, Arc, "Erlernt Mondbrunnen: ein Brunnen aus Mondlicht, der Feinde verbrennt und Freunde heilt."),
    st(Starwarden, "sw_moonfire", "Volle Glut", 2, 2, 3, AbilityDamage(Ab::Moonfire, 10.0), G::Star, Na, "Mondglut verursacht 10 % mehr Schaden pro Rang."),
    needs(st(Starwarden, "sw_light", "Sternenlicht", 3, 0, 1, Flag(TalentFlag::Starlight), G::Crescent, Na, "Eure kritischen Arkantreffer heilen Euch um 2 % Eurer max. Gesundheit."), "sw_well"),
    needs(st(Starwarden, "sw_well2", "Tiefer Brunnen", 3, 1, 3, AbilityDamage(Ab::MoonWell, 12.0), G::Well, Arc, "Mondbrunnen verursacht 12 % mehr Schaden pro Rang."), "sw_well"),
    st(Starwarden, "sw_all", "Wacht der Sterne", 3, 2, 2, AllDamage(3.0), G::Crown, Arc, "+3 % Schaden pro Rang."),
    st(Starwarden, "sw_wellcd", "Steigende Flut", 4, 0, 2, Cooldown(Ab::MoonWell, 2.0), G::Well, Na, "Abklingzeit von Mondbrunnen −2 Sek. pro Rang."),
    needs(st(Starwarden, "sw_starfall", "Sternenregen", 4, 1, 1, Grants(Ab::Starfall), G::Comet, Arc, "Erlernt Sternenregen: Sterne fallen um Euch vom Himmel, solange Ihr kämpft."), "sw_well2"),
    // ================================================================ Totenbeschwörer · Seelenschmied
    st(Soulsmith, "sm_rend", "Seelenriss", 0, 0, 1, Grants(Ab::SoulRend), G::Shard, Sh, "Erlernt Seelenriss: Ihr reißt einen Splitter aus der Seele Eures Ziels."),
    st(Soulsmith, "sm_shadow", "Schwarzer Hammer", 0, 1, 3, SchoolDamage(Sh, 4.0), G::Skull, Sh, "+4 % Schattenschaden pro Rang."),
    st(Soulsmith, "sm_crit", "Glühende Esse", 0, 2, 3, Crit(1.5), G::Eye, Sh, "+1,5 % kritische Trefferchance pro Rang."),
    needs(st(Soulsmith, "sm_rend2", "Tiefer Riss", 1, 0, 3, AbilityDamage(Ab::SoulRend, 12.0), G::Shard, Sh, "Seelenriss verursacht 12 % mehr Schaden pro Rang."), "sm_rend"),
    st(Soulsmith, "sm_hp", "Seelenpanzer", 1, 2, 2, Health(4.0), G::Heart, Sh, "+4 % maximale Gesundheit pro Rang."),
    st(Soulsmith, "sm_regen", "Seelenquell", 2, 0, 3, Regen(8.0), G::Drop, Sh, "+8 % Manaregeneration pro Rang."),
    st(Soulsmith, "sm_barrage", "Seelengeschoss", 2, 1, 1, Grants(Ab::SoulBarrage), G::Souls, Sh, "Erlernt Seelengeschoss: jeder Splitter wird zu einem Geschoss, das Euch heilt."),
    st(Soulsmith, "sm_bolt", "Geschärfte Schatten", 2, 2, 3, AbilityDamage(Ab::ShadowBolt, 8.0), G::Bolt, Sh, "Schattenblitz verursacht 8 % mehr Schaden pro Rang."),
    needs(st(Soulsmith, "sm_hunger", "Seelenhunger", 3, 0, 1, Flag(TalentFlag::SoulHunger), G::Shard, Na, "Stirbt ein Gegner in Eurer Nähe (15 m), erhaltet Ihr einen Seelensplitter."), "sm_barrage"),
    needs(st(Soulsmith, "sm_barrage2", "Schwere Splitter", 3, 1, 3, AbilityDamage(Ab::SoulBarrage, 12.0), G::Souls, Sh, "Seelengeschoss verursacht 12 % mehr Schaden pro Rang."), "sm_barrage"),
    st(Soulsmith, "sm_haste", "Hammertakt", 3, 2, 2, Haste(3.0), G::Feather, Sh, "+3 % Tempo pro Rang."),
    st(Soulsmith, "sm_rendcd", "Rascher Riss", 4, 0, 2, Cooldown(Ab::SoulRend, 1.0), G::Shard, Na, "Abklingzeit von Seelenriss −1 Sek. pro Rang."),
    needs(st(Soulsmith, "sm_forge", "Seelenschmiede", 4, 1, 1, Grants(Ab::SoulForge), G::Anvil, Sh, "Erlernt Seelenschmiede: eine Esse aus Seelenfeuer, die Feinde verbrennt und Splitter schmiedet."), "sm_barrage2"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::abilities::def;

    /// Every class has three ways; each way's tree has thirteen talents on five tiers of three places, teaches its three
    /// abilities on the first, third and last tier (the last its capstone), and asks only for talents of its own tree.
    #[test]
    fn every_way_has_its_tree() {
        for class in Class::ALL {
            let ways = of_class(class);
            assert!(ways[0] != ways[1] && ways[1] != ways[2] && ways[0] != ways[2]);
            for w in ways {
                let d = w.def();
                assert_eq!(d.class, class);
                let all: Vec<&TalentDef> = spec_talents(w).collect();
                assert_eq!(all.len(), 13, "{w:?}");
                assert_eq!(all.iter().map(|t| t.max_rank).sum::<u32>(), 28, "{w:?}: ranks");
                for (k, ab) in d.skills.iter().enumerate() {
                    let t = all.iter().find(|t| t.effect == TalentEffect::Grants(*ab)).unwrap_or_else(|| panic!("{w:?}: nothing teaches {ab:?}"));
                    assert_eq!(t.row, [0, 2, 4][k], "{w:?}: {ab:?} on the wrong tier");
                    assert_eq!(def(*ab).class, class, "{ab:?}");
                    assert_eq!(spec_of_ability(*ab), Some(w));
                }
                let cap = all.iter().find(|t| t.row == 4 && t.col == 1).expect("capstone");
                assert_eq!(cap.effect, TalentEffect::Grants(d.skills[2]), "{w:?}: the capstone teaches the last ability");
                for t in &all {
                    assert_eq!(t.class, class);
                    assert!(t.row < 5 && t.col < 3, "{}", t.id);
                    assert_eq!(all.iter().filter(|o| o.row == t.row && o.col == t.col).count(), 1, "{}: two talents in one place", t.id);
                    if let Some(r) = t.req {
                        let req = all.iter().find(|o| o.id == r).unwrap_or_else(|| panic!("{}: needs {r} of another tree", t.id));
                        assert!(req.row < t.row, "{}: needs a talent of its own tier or later", t.id);
                    }
                }
            }
        }
        // (talent ids are one name space with the class trees)
        let mut ids: Vec<&str> = super::super::talents::TALENTS.iter().chain(SPEC_TALENTS).map(|t| t.id).collect();
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), n, "a talent id is used twice");
    }

    /// Every ability of the ways has its own sign: a glyph and colour no other ability shares, and no painting of
    /// another's; the wild beast's are on the animals' bars in the places of what they do more than.
    #[test]
    fn spec_abilities_have_their_own_signs_and_places() {
        use crate::data::abilities::{active_bar, default_bar, widen, Form, ABILITIES};
        for d in ABILITIES.iter().filter(|d| spec_of_ability(d.id).is_some()) {
            assert!(crate::icons::painted_medallion(d.id).is_none(), "{:?}", d.id);
            // (one with a painting of its own, as the ascents' are, is told apart by it)
            for o in ABILITIES.iter().filter(|o| o.id != d.id && crate::icons::painted_medallion(o.id).is_none()) {
                assert!(!(o.glyph == d.glyph && o.school == d.school), "{:?} and {:?} look alike", d.id, o.id);
            }
        }
        let own = widen(default_bar(Class::Druid));
        let all = |_: Ab| true;
        let bear = active_bar(Form::Bear, &own, all);
        assert!(bear.contains(&Some(Ab::PrimalRoar)) && !bear.contains(&Some(Ab::Growl)));
        let wolf = active_bar(Form::Wolf, &own, all);
        assert!(wolf.contains(&Some(Ab::Pounce)) && wolf.contains(&Some(Ab::PackCall)));
        assert!(!wolf.contains(&Some(Ab::FeralCharge)) && !wolf.contains(&Some(Ab::Dash)));
        // (not learned: the animals' bars as they were)
        let none = |a: Ab| spec_of_ability(a).is_none();
        assert!(active_bar(Form::Bear, &own, none).contains(&Some(Ab::Growl)));
        assert!(active_bar(Form::Wolf, &own, none).contains(&Some(Ab::Dash)));
    }

    /// The points come as promised: none before level 30, one at 30, one per level after it, one per first heroic clear
    /// and per Glutpfad milestone; the capstone is out of reach at 30 and within reach at the highest level with a
    /// little of the endgame done.
    #[test]
    fn points_come_with_level_and_endgame() {
        assert_eq!(points_earned(29, 4, 20), 0);
        assert_eq!(points_earned(30, 0, 0), 1);
        assert_eq!(points_earned(40, 0, 0), 11);
        assert_eq!(points_earned(40, 4, 0), 15);
        assert_eq!(points_earned(40, 4, 10), 20);
        assert_eq!(points_earned(40, 0, 3), 12);
        assert!(points_earned(30, 0, 0) > row_requirement(0));
        assert!(points_earned(40, 0, 0) > row_requirement(4), "the capstone at the highest level");
        assert_eq!(points_earned(40, 20, 10), 22);
        assert!(points_earned(40, 20, 99) < 28, "never the whole tree: a choice is left");
        assert!(points_earned(50, 20, 99) < 28, "not at the highest level either");
        assert_eq!(points_earned(60, 0, 0), points_earned(50, 0, 0), "beyond 50 the ascent takes them");
        let mut last = 0;
        for r in 0..5 {
            assert!(row_requirement(r) >= last);
            last = row_requirement(r);
        }
    }
}
