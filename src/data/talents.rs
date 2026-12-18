//! Talent trees: three per class (WoW-like specialisations), five tiers each. A tier opens once five points per tier
//! have been spent in that tree; some talents need another to be learned to the full first; the last tier of each
//! tree teaches a new ability.

use super::abilities::{Ab, Glyph};
use super::{Class, School};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TalentEffect {
    /// +x% damage for a school (per rank)
    SchoolDamage(School, f32),
    /// +x% all damage
    AllDamage(f32),
    /// +x crit percent
    Crit(f32),
    /// +x haste percent
    Haste(f32),
    /// +x% max health
    Health(f32),
    /// reduce cooldown of an ability by x seconds
    Cooldown(Ab, f32),
    /// reduce cast time of an ability by x seconds
    CastTime(Ab, f32),
    /// +x% resource regeneration
    Regen(f32),
    /// -x% damage taken
    Armor(f32),
    /// +x% movement speed
    Speed(f32),
    /// +x% damage (and healing) of one ability
    AbilityDamage(Ab, f32),
    /// learns a new ability
    Grants(Ab),
    /// (Emberdawn 4.1) using this ability gives back x% of what it cost
    Refund(Ab, f32),
    /// (Emberdawn 4.1) using this ability brings x% more of its resource
    Gain(Ab, f32),
    /// (Emberdawn 4.1) using this ability heals x% of the most life there is
    Mend(Ab, f32),
    /// special flags handled in code
    Flag(TalentFlag),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TalentFlag {
    /// Fire crits apply Ignite
    Ignite,
    /// Frost Nova deals triple damage and slows after root
    ShatterNova,
    /// Cheat death once per 3 min
    PhoenixHeart,
    /// +10% damage while above 80% mana
    ArcanePower,
    /// Execute usable below 35%
    SuddenDeath,
    /// Heals 2% max HP per hit while Enraged
    BloodFrenzy,
    /// Thunder Clap stuns for 1s
    Earthshaker,
    /// Wolf gains +50% damage and taunts
    AlphaWolf,
    /// Serpent sting spreads to a nearby enemy on death
    Contagion,
    /// Disengage leaves a trap that roots
    TrapperLeap,
    /// Shield Wall also reflects 30% damage
    Bulwark,
    /// Ranged crits refund 8 focus
    Efficiency,
    // ---- the ascents' trees (see `data::ascents`; their effects are in `combat::ascension`)
    SolarGlow,
    Aftershock,
    ShatterFrost,
    Rebirth,
    Tailwind,
    Overload,
    HealingTide,
    Afterglow,
    LightWard,
    WeatherSense,
    EventHorizon,
    Corrode,
    // ---- the specialisations' trees (see `data::specs`; their effects are in `combat::specs`)
    /// Melee crits shorten Blade Rush's cooldown by 2 s
    FencerFlow,
    /// Shield Wall throws 30 % of the damage taken back at the attacker
    IronReprisal,
    /// Arcane crits drop a small star on the target
    Starfall,
    /// Stasis releases all of the damage it held, not half
    TimeEcho,
    /// The spirit wolf's and bear's bites heal the hero
    PackBond,
    /// A marked foe's death readies Shadow Arrow and Kill Shot
    ShadowHarvest,
    /// Nature hits may leap to a nearby foe
    Overcharge,
    /// A shield of the ancestors below 30 % life, once a minute
    AncestralGuard,
    /// Overhealing becomes a shield
    Overgrowth,
    /// Melee hits on bleeding foes strike harder
    BloodScent,
    /// Foes dying nearby may rise as skeletons
    Gravedigger,
    /// Plague Seed leaps to more foes, Plague Burst heals
    Virulence,
    // ---- the third ways (their effects are in `combat::mastery`)
    /// Melee crits bring 5 rage
    EndlessRage,
    /// Void Bolt leaps to two more foes, not one
    VoidThreads,
    /// Traps spring in twice the reach and slow
    TrapMaster,
    /// The spirit wolves' bites may call lightning
    StormFur,
    /// Arcane crits heal the hero
    Starlight,
    /// Foes dying nearby give a soul shard
    SoulHunger,
}

pub struct TalentDef {
    pub id: &'static str,
    pub name: &'static str,
    pub class: Class,
    /// which of the class's three trees
    pub tree: u32,
    pub row: u32,
    pub col: u32,
    pub max_rank: u32,
    pub effect: TalentEffect,
    pub glyph: Glyph,
    pub school: School,
    pub desc: &'static str,
    /// a talent that must be learned to its last rank first
    pub req: Option<&'static str>,
    /// the specialisation whose tree it is of (none: one of the class's three trees)
    pub spec: Option<super::specs::Spec>,
}

#[allow(clippy::too_many_arguments)]
const fn t(
    id: &'static str,
    name: &'static str,
    class: Class,
    tree: u32,
    row: u32,
    col: u32,
    max_rank: u32,
    effect: TalentEffect,
    glyph: Glyph,
    school: School,
    desc: &'static str,
) -> TalentDef {
    TalentDef { id, name, class, tree, row, col, max_rank, effect, glyph, school, desc, req: None, spec: None }
}

/// A talent of a specialisation's tree (its fourth: `tree` 3).
#[allow(clippy::too_many_arguments)]
pub(crate) const fn st(
    spec: super::specs::Spec,
    id: &'static str,
    name: &'static str,
    row: u32,
    col: u32,
    max_rank: u32,
    effect: TalentEffect,
    glyph: Glyph,
    school: School,
    desc: &'static str,
) -> TalentDef {
    TalentDef { id, name, class: super::specs::class_of(spec), tree: 3, row, col, max_rank, effect, glyph, school, desc, req: None, spec: Some(spec) }
}

pub(crate) const fn needs(mut d: TalentDef, req: &'static str) -> TalentDef {
    d.req = Some(req);
    d
}

use Class::*;
use TalentEffect::*;
use School::{Arcane as Arc, Fire as Fi, Frost as Fr, Holy as Ho, Nature as Na, Physical as Ph, Shadow as Sh};
use Glyph as G;

/// The names of each class's three trees.
pub fn tree_names(class: Class) -> [&'static str; 3] {
    match class {
        Warrior => ["Klinge", "Raserei", "Bollwerk"],
        Mage => ["Feuer", "Frost", "Arkan"],
        Ranger => ["Kimme", "Rudel", "Wildnis"],
        Shaman => ["Elementar", "Verstärkung", "Wiederherstellung"],
        Druid => ["Gleichgewicht", "Wildheit", "Wiederherstellung"],
        Necromancer => ["Seuche", "Beschwörung", "Blut"],
    }
}

/// What each tree is for (shown under its name).
pub fn tree_blurbs(class: Class) -> [&'static str; 3] {
    match class {
        Warrior => ["Schwere Hiebe, Kritische Treffer, Hinrichten", "Wut, Tempo, Glut und Blut", "Rüstung, Leben, Donner und Schild"],
        Mage => ["Brennen, Explosionen, Meteore", "Verlangsamen, Einfrieren, Eisrüstung", "Mana, Tempo und reine Magie"],
        Ranger => ["Gezielte Schüsse aus der Ferne", "Der Geisterwolf und die Kraft des Rudels", "Gifte, Fallen und Ausweichen"],
        Shaman => ["Blitz, Lava und Totems der Glut", "Schläge voller Blitze, Tempo, Wölfe", "Heilendes Wasser, Totems und Ausdauer"],
        Druid => ["Mond, Sterne und Zorn der Natur", "Bär und Wolf, Krallen und Rinde", "Wachstum, Heilung, Ranken"],
        Necromancer => ["Verderbnis, Seuche, Lebensentzug", "Skelette, Golem und Knechte", "Blut, Knochen und Härte"],
    }
}

pub static TALENTS: &[TalentDef] = &[
    // ================================================================ Krieger · Klinge
    t("w_might", "Rohe Kraft", Warrior, 0, 0, 0, 5, SchoolDamage(Ph, 3.0), G::Fist, Ph, "+3 % körperlicher Schaden pro Rang."),
    t("w_crit", "Grausamkeit", Warrior, 0, 0, 2, 5, Crit(1.0), G::Skull, Ph, "+1 % kritische Trefferchance pro Rang."),
    t("w_hs", "Klingenmeister", Warrior, 0, 1, 0, 3, AbilityDamage(Ab::HeroicStrike, 8.0), G::Sword, Ph, "Heldenhafter Stoß verursacht 8 % mehr Schaden pro Rang."),
    t("w_charge", "Ungestüm", Warrior, 0, 1, 2, 3, Cooldown(Ab::Charge, 2.0), G::Boot, Ph, "Abklingzeit von Sturmangriff −2 Sek. pro Rang."),
    t("w_cleave", "Weiter Schwung", Warrior, 0, 2, 0, 3, AbilityDamage(Ab::Cleave, 10.0), G::Swords, Ph, "Spalten verursacht 10 % mehr Schaden pro Rang."),
    t("w_sudden", "Plötzlicher Tod", Warrior, 0, 2, 1, 1, Flag(TalentFlag::SuddenDeath), G::Skull, Ph, "Hinrichten ist bereits unter 35 % Gesundheit des Ziels einsetzbar."),
    t("w_exec", "Henker", Warrior, 0, 2, 2, 3, AbilityDamage(Ab::Execute, 10.0), G::Skull, Ph, "Hinrichten verursacht 10 % mehr Schaden pro Rang."),
    t("w_leap", "Himmelssturz", Warrior, 0, 3, 0, 2, Cooldown(Ab::HeroicLeap, 5.0), G::Boot, Ph, "Abklingzeit von Heldensprung −5 Sek. pro Rang."),
    needs(t("w_weapon", "Waffenmeisterschaft", Warrior, 0, 3, 1, 3, AllDamage(2.0), G::Sword, Ph, "+2 % Schaden pro Rang."), "w_hs"),
    needs(t("w_mortal", "Wundhieb", Warrior, 0, 4, 1, 1, Grants(Ab::MortalStrike), G::Swords, Ph, "Erlernt Wundhieb: ein gewaltiger Hieb, der das Ziel 8 Sek. lang bluten lässt."), "w_weapon"),
    // ================================================================ Krieger · Raserei
    t("w_haste", "Kampffluss", Warrior, 1, 0, 0, 5, Haste(2.0), G::Swirl, Ph, "+2 % Tempo pro Rang."),
    t("w_rage", "Ungezügelte Wut", Warrior, 1, 0, 2, 3, Regen(10.0), G::Fist, Fi, "Ihr erzeugt 10 % mehr Wut pro Rang."),
    t("w_enrage", "Zorniges Herz", Warrior, 1, 1, 0, 3, Cooldown(Ab::Enrage, 6.0), G::Fist, Fi, "Abklingzeit von Kampfrausch −6 Sek. pro Rang."),
    t("w_ww", "Wirbelnde Klingen", Warrior, 1, 1, 2, 3, AbilityDamage(Ab::Whirlwind, 10.0), G::Swirl, Ph, "Wirbelwind verursacht 10 % mehr Schaden pro Rang."),
    needs(t("w_frenzy", "Blutrausch", Warrior, 1, 2, 0, 1, Flag(TalentFlag::BloodFrenzy), G::Heart, Fi, "Während Kampfrausch heilt Euch jeder Treffer um 2 % Eurer max. Gesundheit."), "w_enrage"),
    t("w_ember", "Glutblut", Warrior, 1, 2, 1, 3, SchoolDamage(Fi, 8.0), G::Flame, Fi, "+8 % Feuerschaden pro Rang (Glutzorn, Brennen)."),
    t("w_speed", "Ansturm", Warrior, 1, 2, 2, 2, Speed(3.0), G::Boot, Ph, "+3 % Bewegungstempo pro Rang."),
    needs(t("w_wrath", "Glutherz", Warrior, 1, 3, 1, 2, Cooldown(Ab::EmberWrath, 15.0), G::Crown, Fi, "Abklingzeit von Glutzorn −15 Sek. pro Rang."), "w_ember"),
    t("w_crit2", "Blutgier", Warrior, 1, 3, 2, 3, Crit(1.5), G::Skull, Ph, "+1,5 % kritische Trefferchance pro Rang."),
    t("w_bloodthirst", "Blutzoll", Warrior, 1, 4, 1, 1, Grants(Ab::Bloodthirst), G::Heart, Fi, "Erlernt Blutzoll: ein wilder Hieb, der Euch um einen Teil des Schadens heilt."),
    // ================================================================ Krieger · Bollwerk
    t("w_tough", "Zähigkeit", Warrior, 2, 0, 0, 5, Health(3.0), G::Heart, Ph, "+3 % maximale Gesundheit pro Rang."),
    t("w_armor", "Eiserne Haut", Warrior, 2, 0, 2, 5, Armor(2.0), G::Shield, Ph, "−2 % erlittener Schaden pro Rang."),
    t("w_wall", "Unbeugsam", Warrior, 2, 1, 0, 3, Cooldown(Ab::ShieldWall, 10.0), G::Shield, Ho, "Abklingzeit von Schildwall −10 Sek. pro Rang."),
    t("w_clap", "Donnerfaust", Warrior, 2, 1, 2, 2, Cooldown(Ab::ThunderClap, 1.0), G::Burst, Ph, "Abklingzeit von Donnerschlag −1 Sek. pro Rang."),
    t("w_phoenix", "Letztes Gefecht", Warrior, 2, 2, 0, 1, Flag(TalentFlag::PhoenixHeart), G::Heart, Ho, "Ein tödlicher Treffer lässt Euch mit 30 % Gesundheit stehen (einmal alle 3 Min.)."),
    t("w_thunder", "Grollender Donner", Warrior, 2, 2, 1, 3, AbilityDamage(Ab::ThunderClap, 12.0), G::Burst, Ph, "Donnerschlag verursacht 12 % mehr Schaden pro Rang."),
    needs(t("w_quake", "Erdbeben", Warrior, 2, 2, 2, 1, Flag(TalentFlag::Earthshaker), G::Burst, Ph, "Donnerschlag betäubt Gegner zusätzlich für 1 Sek."), "w_clap"),
    t("w_bastion", "Standhaftigkeit", Warrior, 2, 3, 0, 2, Health(4.0), G::Shield, Ph, "+4 % maximale Gesundheit pro Rang."),
    needs(t("w_shieldx", "Schildmeister", Warrior, 2, 3, 2, 2, Armor(3.0), G::Shield, Ph, "−3 % erlittener Schaden pro Rang."), "w_armor"),
    t("w_shieldslam", "Schildramme", Warrior, 2, 4, 1, 1, Grants(Ab::ShieldSlam), G::Shield, Ho, "Erlernt Schildramme: ein Stoß mit dem Schild, der das Ziel betäubt."),
    // ================================================================ Magier · Feuer
    t("m_fire", "Brennende Seele", Mage, 0, 0, 0, 5, SchoolDamage(Fi, 3.0), G::Flame, Fi, "+3 % Feuerschaden pro Rang."),
    t("m_fbcast", "Feuersturm", Mage, 0, 0, 2, 5, CastTime(Ab::Fireball, 0.1), G::Flame, Fi, "Zauberzeit von Feuerball −0,1 Sek. pro Rang."),
    t("m_blast", "Funkenflug", Mage, 0, 1, 0, 3, Cooldown(Ab::FireBlast, 1.0), G::Bolt, Fi, "Abklingzeit von Feuerschlag −1 Sek. pro Rang."),
    t("m_flame", "Flammenmeer", Mage, 0, 1, 2, 3, AbilityDamage(Ab::Flamestrike, 10.0), G::Flame, Fi, "Flammenstoß verursacht 10 % mehr Schaden pro Rang."),
    t("m_ignite", "Entzünden", Mage, 0, 2, 0, 1, Flag(TalentFlag::Ignite), G::Flame, Fi, "Kritische Feuertreffer setzen das Ziel in Brand: 40 % des Schadens über 4 Sek."),
    t("m_crit", "Glühende Gedanken", Mage, 0, 2, 1, 3, Crit(1.5), G::Star, Fi, "+1,5 % kritische Trefferchance pro Rang."),
    t("m_fbdmg", "Sengende Kugel", Mage, 0, 2, 2, 3, AbilityDamage(Ab::Fireball, 6.0), G::Flame, Fi, "Feuerball verursacht 6 % mehr Schaden pro Rang."),
    needs(t("m_meteor", "Sternenfall", Mage, 0, 3, 0, 3, Cooldown(Ab::Meteor, 6.0), G::Meteor, Fi, "Abklingzeit von Meteor −6 Sek. pro Rang."), "m_flame"),
    t("m_phoenix", "Phönixherz", Mage, 0, 3, 2, 1, Flag(TalentFlag::PhoenixHeart), G::Heart, Fi, "Ein tödlicher Treffer lässt Euch mit 30 % Gesundheit stehen (einmal alle 3 Min.)."),
    needs(t("m_pyro", "Pyroschlag", Mage, 0, 4, 1, 1, Grants(Ab::Pyroblast), G::Meteor, Fi, "Erlernt Pyroschlag: eine gewaltige Feuerkugel, die das Ziel lange brennen lässt."), "m_ignite"),
    // ================================================================ Magier · Frost
    t("m_frost", "Eisige Adern", Mage, 1, 0, 0, 5, SchoolDamage(Fr, 3.0), G::Snowflake, Fr, "+3 % Frostschaden pro Rang."),
    t("m_fbolt", "Eissplitter", Mage, 1, 0, 2, 5, CastTime(Ab::Frostbolt, 0.1), G::Snowflake, Fr, "Zauberzeit von Frostblitz −0,1 Sek. pro Rang."),
    t("m_nova", "Durchdringende Kälte", Mage, 1, 1, 0, 3, Cooldown(Ab::FrostNova, 3.0), G::Snowflake, Fr, "Abklingzeit von Frostnova −3 Sek. pro Rang."),
    t("m_barrier", "Eisrüstung", Mage, 1, 1, 2, 3, Cooldown(Ab::IceBarrier, 4.0), G::Shield, Fr, "Abklingzeit von Eisbarriere −4 Sek. pro Rang."),
    needs(t("m_shatter", "Zerschmettern", Mage, 1, 2, 0, 1, Flag(TalentFlag::ShatterNova), G::Snowflake, Fr, "Frostnova verursacht dreifachen Schaden."), "m_nova"),
    t("m_armor", "Frostpanzer", Mage, 1, 2, 1, 3, Armor(2.0), G::Shield, Fr, "−2 % erlittener Schaden pro Rang."),
    t("m_fbdmg2", "Winterkälte", Mage, 1, 2, 2, 3, AbilityDamage(Ab::Frostbolt, 8.0), G::Snowflake, Fr, "Frostblitz verursacht 8 % mehr Schaden pro Rang."),
    t("m_icehp", "Gletscherblut", Mage, 1, 3, 0, 3, Health(4.0), G::Heart, Fr, "+4 % maximale Gesundheit pro Rang."),
    t("m_crit2", "Eiskristalle", Mage, 1, 3, 2, 2, Crit(1.5), G::Star, Fr, "+1,5 % kritische Trefferchance pro Rang."),
    t("m_cone", "Frostfächer", Mage, 1, 4, 1, 1, Grants(Ab::ConeOfCold), G::Snowflake, Fr, "Erlernt Frostfächer: ein Fächer aus Frost vor Euch, der alle Getroffenen stark verlangsamt."),
    // ================================================================ Magier · Arkan
    t("m_arcane", "Arkane Konzentration", Mage, 2, 0, 0, 5, Crit(1.0), G::Star, Arc, "+1 % kritische Trefferchance pro Rang."),
    t("m_regen", "Geistesgegenwart", Mage, 2, 0, 2, 5, Regen(8.0), G::Rune, Arc, "+8 % Manaregeneration pro Rang."),
    t("m_blink", "Phasenschritt", Mage, 2, 1, 0, 3, Cooldown(Ab::Blink, 2.0), G::Eye, Arc, "Abklingzeit von Blinzeln −2 Sek. pro Rang."),
    t("m_missiles", "Arkane Bündelung", Mage, 2, 1, 2, 3, AbilityDamage(Ab::ArcaneMissiles, 8.0), G::Star, Arc, "Arkane Geschosse verursachen 8 % mehr Schaden pro Rang."),
    t("m_power", "Arkane Macht", Mage, 2, 2, 0, 1, Flag(TalentFlag::ArcanePower), G::Star, Arc, "+10 % Schaden, solange Euer Mana über 80 % liegt."),
    t("m_haste", "Zeitverzerrung", Mage, 2, 2, 1, 3, Haste(2.0), G::Eye, Arc, "+2 % Tempo pro Rang."),
    t("m_evoc", "Tiefe Hervorrufung", Mage, 2, 2, 2, 2, Cooldown(Ab::Evocation, 20.0), G::Rune, Arc, "Abklingzeit von Hervorrufung −20 Sek. pro Rang."),
    needs(t("m_all", "Arkane Brillanz", Mage, 2, 3, 1, 3, AllDamage(2.0), G::Star, Arc, "+2 % Schaden pro Rang."), "m_power"),
    t("m_speed", "Leichtfüßig", Mage, 2, 3, 2, 2, Speed(3.0), G::Feather, Arc, "+3 % Bewegungstempo pro Rang."),
    t("m_aexplo", "Arkane Explosion", Mage, 2, 4, 1, 1, Grants(Ab::ArcaneExplosion), G::Burst, Arc, "Erlernt Arkane Explosion: eine Welle reiner Magie trifft alle Gegner um Euch."),
    // ================================================================ Waldläufer · Kimme
    t("r_marks", "Scharfschütze", Ranger, 0, 0, 0, 5, SchoolDamage(Ph, 3.0), G::Arrow, Ph, "+3 % körperlicher Schaden pro Rang."),
    t("r_crit", "Falkenauge", Ranger, 0, 0, 2, 5, Crit(1.0), G::Eye, Ph, "+1 % kritische Trefferchance pro Rang."),
    t("r_aimed", "Ruhige Hand", Ranger, 0, 1, 0, 3, CastTime(Ab::AimedShot, 0.15), G::Crossbow, Ph, "Zauberzeit von Gezieltem Schuss −0,15 Sek. pro Rang."),
    t("r_quick", "Flinke Sehne", Ranger, 0, 1, 2, 3, AbilityDamage(Ab::QuickShot, 8.0), G::Arrow, Ph, "Schneller Schuss verursacht 8 % mehr Schaden pro Rang."),
    t("r_eff", "Effizienz", Ranger, 0, 2, 0, 1, Flag(TalentFlag::Efficiency), G::Bolt, Ph, "Kritische Schüsse erstatten 8 Fokus."),
    t("r_kill", "Gnadenstoß", Ranger, 0, 2, 1, 3, Cooldown(Ab::KillShot, 1.0), G::Skull, Ph, "Abklingzeit von Tödlicher Schuss −1 Sek. pro Rang."),
    t("r_multi", "Pfeilhagel", Ranger, 0, 2, 2, 3, AbilityDamage(Ab::MultiShot, 10.0), G::Arrow, Ph, "Mehrfachschuss verursacht 10 % mehr Schaden pro Rang."),
    t("r_haste", "Schnellladen", Ranger, 0, 3, 0, 3, Haste(2.0), G::Crossbow, Ph, "+2 % Tempo pro Rang."),
    needs(t("r_aimdmg", "Tödliche Präzision", Ranger, 0, 3, 2, 3, AbilityDamage(Ab::AimedShot, 8.0), G::Eye, Ph, "Gezielter Schuss verursacht 8 % mehr Schaden pro Rang."), "r_aimed"),
    t("r_pierce", "Durchbohrender Schuss", Ranger, 0, 4, 1, 1, Grants(Ab::PiercingShot), G::Arrow, Ph, "Erlernt Durchbohrender Schuss: ein Pfeil, der alle Gegner in einer Linie durchschlägt."),
    // ================================================================ Waldläufer · Rudel
    t("r_hp", "Wildes Herz", Ranger, 1, 0, 0, 5, Health(3.0), G::Heart, Na, "+3 % maximale Gesundheit pro Rang."),
    t("r_nature", "Gift der Wildnis", Ranger, 1, 0, 2, 5, SchoolDamage(Na, 4.0), G::Drop, Na, "+4 % Naturschaden pro Rang."),
    // (the wolf's cooldown is only ten seconds: what is waited for is its call, shortened here)
    t("r_wolfcd", "Geisterbund", Ranger, 1, 1, 0, 3, CastTime(Ab::SpiritWolf, 0.5), G::Paw, Na, "Zauberzeit von Geisterwolf −0,5 Sek. pro Rang."),
    t("r_rejuv", "Erneuerung", Ranger, 1, 1, 2, 3, AbilityDamage(Ab::Rejuvenation, 12.0), G::Leaf, Na, "Verjüngung heilt 12 % mehr pro Rang."),
    needs(t("r_alpha", "Leitwolf", Ranger, 1, 2, 0, 1, Flag(TalentFlag::AlphaWolf), G::Paw, Na, "Euer Geisterwolf verursacht 50 % mehr Schaden und lenkt Gegner auf sich."), "r_wolfcd"),
    t("r_storm", "Sturmherz", Ranger, 1, 2, 1, 3, Cooldown(Ab::WildStorm, 10.0), G::Crown, Na, "Abklingzeit von Sturm der Wildnis −10 Sek. pro Rang."),
    t("r_regen", "Atemkontrolle", Ranger, 1, 2, 2, 3, Regen(8.0), G::Leaf, Na, "+8 % Fokusregeneration pro Rang."),
    t("r_all", "Ruf des Rudels", Ranger, 1, 3, 0, 3, AllDamage(2.0), G::Paw, Na, "+2 % Schaden pro Rang."),
    t("r_hide", "Dickes Fell", Ranger, 1, 3, 2, 2, Armor(2.0), G::Shield, Na, "−2 % erlittener Schaden pro Rang."),
    needs(t("r_bestial", "Wilder Zorn", Ranger, 1, 4, 1, 1, Grants(Ab::BestialWrath), G::Paw, Na, "Erlernt Wilder Zorn: Ihr und Euer Wolf gehen in Raserei: +30 % Schaden, 10 Sek."), "r_alpha"),
    // ================================================================ Waldläufer · Wildnis
    t("r_speed", "Pfadfinder", Ranger, 2, 0, 0, 3, Speed(3.0), G::Feather, Na, "+3 % Bewegungstempo pro Rang."),
    t("r_leather", "Lederhaut", Ranger, 2, 0, 2, 5, Armor(1.5), G::Shield, Ph, "−1,5 % erlittener Schaden pro Rang."),
    t("r_roots", "Dornige Ranken", Ranger, 2, 1, 0, 3, Cooldown(Ab::EntanglingRoots, 3.0), G::Trap, Na, "Abklingzeit von Wurzelfalle −3 Sek. pro Rang."),
    t("r_sting", "Viperngift", Ranger, 2, 1, 2, 3, AbilityDamage(Ab::SerpentSting, 12.0), G::Drop, Na, "Giftpfeil verursacht 12 % mehr Schaden pro Rang."),
    needs(t("r_contagion", "Seuche", Ranger, 2, 2, 0, 1, Flag(TalentFlag::Contagion), G::Drop, Na, "Stirbt ein vergiftetes Ziel, springt Giftpfeil auf einen nahen Gegner über."), "r_sting"),
    t("r_trap", "Fallensteller", Ranger, 2, 2, 1, 1, Flag(TalentFlag::TrapperLeap), G::Trap, Na, "Rückzug hinterlässt eine Falle, die Verfolger festhält."),
    t("r_disengage", "Flinker Rückzug", Ranger, 2, 2, 2, 3, Cooldown(Ab::Disengage, 3.0), G::Feather, Ph, "Abklingzeit von Rückzug −3 Sek. pro Rang."),
    t("r_volley", "Dornenregen", Ranger, 2, 3, 0, 3, AbilityDamage(Ab::ThornVolley, 12.0), G::Trap, Na, "Dornensalve verursacht 12 % mehr Schaden pro Rang."),
    t("r_crit2", "Jägerinstinkt", Ranger, 2, 3, 2, 3, Crit(1.5), G::Eye, Ph, "+1,5 % kritische Trefferchance pro Rang."),
    needs(t("r_trapx", "Sprengfalle", Ranger, 2, 4, 1, 1, Grants(Ab::ExplosiveTrap), G::Burst, Fi, "Erlernt Sprengfalle: eine geworfene Falle, die in Flammen aufgeht."), "r_trap"),
    // ================================================================ Schamane · Elementar
    t("s_nature", "Ruf der Stürme", Shaman, 0, 0, 0, 5, SchoolDamage(Na, 3.0), G::Bolt, Na, "+3 % Naturschaden pro Rang."),
    t("s_fire", "Glutadern", Shaman, 0, 0, 2, 5, SchoolDamage(Fi, 3.0), G::Flame, Fi, "+3 % Feuerschaden pro Rang."),
    t("s_bolt", "Schnelle Blitze", Shaman, 0, 1, 0, 3, CastTime(Ab::LightningBolt, 0.15), G::Bolt, Na, "Zauberzeit von Blitzschlag −0,15 Sek. pro Rang."),
    t("s_chain", "Kettenreaktion", Shaman, 0, 1, 2, 3, AbilityDamage(Ab::ChainLightning, 8.0), G::Bolt, Na, "Kettenblitz verursacht 8 % mehr Schaden pro Rang."),
    t("s_searing", "Glühendes Totem", Shaman, 0, 2, 0, 3, AbilityDamage(Ab::SearingTotem, 12.0), G::Rune, Fi, "Das Totem der Glut verursacht 12 % mehr Schaden pro Rang."),
    t("s_crit", "Elementarzorn", Shaman, 0, 2, 1, 3, Crit(1.5), G::Star, Na, "+1,5 % kritische Trefferchance pro Rang."),
    t("s_shock", "Erschütterung", Shaman, 0, 2, 2, 3, Cooldown(Ab::EarthShock, 1.0), G::Burst, Na, "Abklingzeit von Erdschock −1 Sek. pro Rang."),
    needs(t("s_storm", "Sturmgewalt", Shaman, 0, 3, 0, 3, AbilityDamage(Ab::Thunderstorm, 10.0), G::Swirl, Na, "Gewittersturm verursacht 10 % mehr Schaden pro Rang."), "s_chain"),
    t("s_flame", "Brennende Erde", Shaman, 0, 3, 2, 3, AbilityDamage(Ab::FlameShock, 10.0), G::Flame, Fi, "Flammenschock verursacht 10 % mehr Schaden pro Rang."),
    needs(t("s_lava", "Lavaeruption", Shaman, 0, 4, 1, 1, Grants(Ab::LavaBurst), G::Meteor, Fi, "Erlernt Lavaeruption: glühende Lava, gegen ein brennendes Ziel immer kritisch."), "s_crit"),
    // ================================================================ Schamane · Verstärkung
    t("s_might", "Ahnenkraft", Shaman, 1, 0, 0, 5, AllDamage(2.0), G::Fist, Ph, "+2 % Schaden pro Rang."),
    t("s_haste", "Wilder Wind", Shaman, 1, 0, 2, 5, Haste(2.0), G::Feather, Na, "+2 % Tempo pro Rang."),
    t("s_wolf", "Schneller Wolf", Shaman, 1, 1, 0, 3, Cooldown(Ab::GhostWolf, 4.0), G::Paw, Na, "Abklingzeit von Geisterwolf-Gestalt −4 Sek. pro Rang."),
    t("s_speed", "Leichter Schritt", Shaman, 1, 1, 2, 2, Speed(4.0), G::Boot, Na, "+4 % Bewegungstempo pro Rang."),
    t("s_elem", "Glutbund", Shaman, 1, 2, 0, 2, Cooldown(Ab::FireElemental, 25.0), G::Crown, Fi, "Abklingzeit von Feuerelementar −25 Sek. pro Rang."),
    t("s_crit2", "Donnerfaust", Shaman, 1, 2, 1, 3, Crit(1.5), G::Fist, Ph, "+1,5 % kritische Trefferchance pro Rang."),
    t("s_armor", "Kettenpanzer", Shaman, 1, 2, 2, 3, Armor(2.0), G::Shield, Ph, "−2 % erlittener Schaden pro Rang."),
    t("s_hp", "Bärenkraft", Shaman, 1, 3, 0, 3, Health(4.0), G::Heart, Na, "+4 % maximale Gesundheit pro Rang."),
    needs(t("s_storm2", "Gewitterrufer", Shaman, 1, 3, 2, 3, Cooldown(Ab::Thunderstorm, 2.0), G::Swirl, Na, "Abklingzeit von Gewittersturm −2 Sek. pro Rang."), "s_speed"),
    needs(t("s_strike", "Sturmschlag", Shaman, 1, 4, 1, 1, Grants(Ab::Stormstrike), G::Swords, Na, "Erlernt Sturmschlag: zwei Schläge voller Blitze aus nächster Nähe."), "s_crit2"),
    // ================================================================ Schamane · Wiederherstellung
    t("s_regen", "Quellwasser", Shaman, 2, 0, 0, 5, Regen(8.0), G::Drop, Na, "+8 % Manaregeneration pro Rang."),
    t("s_wave", "Tiefe Wellen", Shaman, 2, 0, 2, 5, CastTime(Ab::HealingWave, 0.15), G::Drop, Na, "Zauberzeit von Welle der Heilung −0,15 Sek. pro Rang."),
    t("s_stream", "Starker Strom", Shaman, 2, 1, 0, 3, AbilityDamage(Ab::HealingStreamTotem, 15.0), G::Rune, Na, "Das Totem des heilenden Stroms heilt 15 % mehr pro Rang."),
    t("s_bind", "Zähe Erde", Shaman, 2, 1, 2, 3, Cooldown(Ab::EarthbindTotem, 4.0), G::Rune, Na, "Abklingzeit von Totem der Erdbindung −4 Sek. pro Rang."),
    t("s_heal", "Gezeitenkraft", Shaman, 2, 2, 0, 3, AbilityDamage(Ab::HealingWave, 10.0), G::Drop, Na, "Welle der Heilung heilt 10 % mehr pro Rang."),
    t("s_hp2", "Zähigkeit", Shaman, 2, 2, 1, 3, Health(4.0), G::Heart, Na, "+4 % maximale Gesundheit pro Rang."),
    t("s_totem", "Totemmeister", Shaman, 2, 2, 2, 2, Cooldown(Ab::HealingStreamTotem, 5.0), G::Rune, Na, "Abklingzeit von Totem des heilenden Stroms −5 Sek. pro Rang."),
    needs(t("s_ward", "Wasserschild", Shaman, 2, 3, 0, 3, Armor(2.0), G::Shield, Na, "−2 % erlittener Schaden pro Rang."), "s_heal"),
    t("s_haste2", "Strömung", Shaman, 2, 3, 2, 3, Haste(2.0), G::Feather, Na, "+2 % Tempo pro Rang."),
    needs(t("s_tide", "Springflut", Shaman, 2, 4, 1, 1, Grants(Ab::Riptide), G::Drop, Na, "Erlernt Springflut: eine sofortige Heilung mit heilendem Nachstrom."), "s_hp2"),
    // ================================================================ Druide · Gleichgewicht
    t("d_arcane", "Mondglanz", Druid, 0, 0, 0, 5, SchoolDamage(Arc, 3.0), G::Star, Arc, "+3 % Arkanschaden pro Rang."),
    t("d_nature", "Zorn des Hains", Druid, 0, 0, 2, 5, SchoolDamage(Na, 3.0), G::Leaf, Na, "+3 % Naturschaden pro Rang."),
    t("d_wrath", "Schneller Zorn", Druid, 0, 1, 0, 3, CastTime(Ab::Wrath, 0.15), G::Leaf, Na, "Zauberzeit von Zorn −0,15 Sek. pro Rang."),
    t("d_moon", "Mondsichel", Druid, 0, 1, 2, 3, AbilityDamage(Ab::Moonfire, 10.0), G::Star, Arc, "Mondglut verursacht 10 % mehr Schaden pro Rang."),
    t("d_star", "Sternenstaub", Druid, 0, 2, 0, 3, CastTime(Ab::Starfire, 0.2), G::Meteor, Arc, "Zauberzeit von Sternenglut −0,2 Sek. pro Rang."),
    t("d_crit", "Himmelsfunke", Druid, 0, 2, 1, 3, Crit(1.5), G::Star, Arc, "+1,5 % kritische Trefferchance pro Rang."),
    t("d_hurricane", "Auge des Sturms", Druid, 0, 2, 2, 3, AbilityDamage(Ab::Hurricane, 10.0), G::Swirl, Na, "Hurrikan verursacht 10 % mehr Schaden pro Rang."),
    needs(t("d_force", "Uralte Bäume", Druid, 0, 3, 0, 2, Cooldown(Ab::ForceOfNature, 25.0), G::Crown, Na, "Abklingzeit von Macht der Natur −25 Sek. pro Rang."), "d_star"),
    t("d_regen", "Mondsee", Druid, 0, 3, 2, 3, Regen(8.0), G::Drop, Arc, "+8 % Manaregeneration pro Rang."),
    needs(t("d_surge", "Sternensog", Druid, 0, 4, 1, 1, Grants(Ab::Starsurge), G::Star, Arc, "Erlernt Sternensog: ein sofortiger Sog aus Sternenlicht."), "d_crit"),
    // ================================================================ Druide · Wildheit
    t("d_claws", "Scharfe Krallen", Druid, 1, 0, 0, 5, SchoolDamage(Ph, 3.0), G::Paw, Ph, "+3 % körperlicher Schaden pro Rang."),
    t("d_hide", "Dickes Fell", Druid, 1, 0, 2, 5, Armor(1.5), G::Shield, Ph, "−1,5 % erlittener Schaden pro Rang."),
    t("d_maul", "Bärenpranke", Druid, 1, 1, 0, 3, AbilityDamage(Ab::Maul, 10.0), G::Paw, Ph, "Prankenhieb verursacht 10 % mehr Schaden pro Rang."),
    t("d_shred", "Reißzähne", Druid, 1, 1, 2, 3, AbilityDamage(Ab::Shred, 10.0), G::Fist, Ph, "Zerfetzen verursacht 10 % mehr Schaden pro Rang."),
    t("d_swipe", "Weiter Hieb", Druid, 1, 2, 0, 3, AbilityDamage(Ab::Swipe, 12.0), G::Swirl, Ph, "Prankenwirbel verursacht 12 % mehr Schaden pro Rang."),
    t("d_crit2", "Raubtierinstinkt", Druid, 1, 2, 1, 3, Crit(1.5), G::Paw, Ph, "+1,5 % kritische Trefferchance pro Rang."),
    t("d_bark", "Eichenhaut", Druid, 1, 2, 2, 3, Cooldown(Ab::Barkskin, 6.0), G::Shield, Na, "Abklingzeit von Baumrinde −6 Sek. pro Rang."),
    t("d_hp", "Wilde Ausdauer", Druid, 1, 3, 0, 3, Health(4.0), G::Heart, Ph, "+4 % maximale Gesundheit pro Rang."),
    needs(t("d_speed", "Rudelläufer", Druid, 1, 3, 2, 2, Speed(4.0), G::Boot, Ph, "+4 % Bewegungstempo pro Rang."), "d_shred"),
    needs(t("d_bite", "Wilder Biss", Druid, 1, 4, 1, 1, Grants(Ab::FerociousBite), G::Paw, Ph, "Erlernt Wilder Biss: ein reißender Biss, gegen geschwächte Ziele doppelt."), "d_crit2"),
    // ================================================================ Druide · Wiederherstellung
    t("d_regen2", "Lebensquell", Druid, 2, 0, 0, 5, Regen(8.0), G::Drop, Na, "+8 % Manaregeneration pro Rang."),
    t("d_regrow", "Üppiges Wachstum", Druid, 2, 0, 2, 5, AbilityDamage(Ab::Regrowth, 6.0), G::Leaf, Na, "Nachwachsen heilt 6 % mehr pro Rang."),
    t("d_rcast", "Schnelles Grün", Druid, 2, 1, 0, 3, CastTime(Ab::Regrowth, 0.15), G::Leaf, Na, "Zauberzeit von Nachwachsen −0,15 Sek. pro Rang."),
    t("d_roots", "Würgende Ranken", Druid, 2, 1, 2, 3, Cooldown(Ab::Entangle, 3.0), G::Trap, Na, "Abklingzeit von Wucherwurzeln −3 Sek. pro Rang."),
    t("d_hp2", "Zähes Holz", Druid, 2, 2, 0, 3, Health(4.0), G::Heart, Na, "+4 % maximale Gesundheit pro Rang."),
    t("d_haste", "Frühling", Druid, 2, 2, 1, 3, Haste(2.0), G::Feather, Na, "+2 % Tempo pro Rang."),
    t("d_armor", "Borkenpanzer", Druid, 2, 2, 2, 3, Armor(2.0), G::Shield, Na, "−2 % erlittener Schaden pro Rang."),
    needs(t("d_nature2", "Wilde Saat", Druid, 2, 3, 0, 3, SchoolDamage(Na, 3.0), G::Leaf, Na, "+3 % Naturschaden und -heilung pro Rang."), "d_regrow"),
    t("d_all", "Einklang", Druid, 2, 3, 2, 3, AllDamage(2.0), G::Star, Na, "+2 % Schaden pro Rang."),
    needs(t("d_growth", "Wildwuchs", Druid, 2, 4, 1, 1, Grants(Ab::WildGrowth), G::Leaf, Na, "Erlernt Wildwuchs: heilt Euch und alle Gefährten über einige Sekunden."), "d_haste"),
    // ================================================================ Totenbeschwörer · Seuche
    t("n_shadow", "Schattenseele", Necromancer, 0, 0, 0, 5, SchoolDamage(Sh, 3.0), G::Skull, Sh, "+3 % Schattenschaden pro Rang."),
    t("n_plague", "Pestatem", Necromancer, 0, 0, 2, 5, SchoolDamage(Na, 3.0), G::Drop, Na, "+3 % Naturschaden pro Rang."),
    t("n_bolt", "Dunkle Eile", Necromancer, 0, 1, 0, 3, CastTime(Ab::ShadowBolt, 0.15), G::Bolt, Sh, "Zauberzeit von Schattenblitz −0,15 Sek. pro Rang."),
    t("n_corrupt", "Tiefe Fäulnis", Necromancer, 0, 1, 2, 3, AbilityDamage(Ab::Corruption, 10.0), G::Drop, Sh, "Verderbnis verursacht 10 % mehr Schaden pro Rang."),
    t("n_drain", "Gier", Necromancer, 0, 2, 0, 3, AbilityDamage(Ab::DrainLife, 10.0), G::Heart, Sh, "Lebensentzug verursacht 10 % mehr Schaden pro Rang."),
    t("n_crit", "Todesahnung", Necromancer, 0, 2, 1, 3, Crit(1.5), G::Skull, Sh, "+1,5 % kritische Trefferchance pro Rang."),
    t("n_cloud", "Dichter Nebel", Necromancer, 0, 2, 2, 3, AbilityDamage(Ab::PlagueCloud, 10.0), G::Drop, Na, "Seuchenwolke verursacht 10 % mehr Schaden pro Rang."),
    needs(t("n_explode", "Berstende Leiber", Necromancer, 0, 3, 0, 3, AbilityDamage(Ab::CorpseExplosion, 10.0), G::Burst, Sh, "Leichenexplosion verursacht 10 % mehr Schaden pro Rang."), "n_drain"),
    t("n_regen", "Seelenbrunnen", Necromancer, 0, 3, 2, 3, Regen(8.0), G::Rune, Sh, "+8 % Manaregeneration pro Rang."),
    needs(t("n_harvest", "Seelenernte", Necromancer, 0, 4, 1, 1, Grants(Ab::SoulHarvest), G::Skull, Sh, "Erlernt Seelenernte: Schattenschaden um Euch, jeder Getroffene heilt Euch."), "n_crit"),
    // ================================================================ Totenbeschwörer · Beschwörung
    t("n_bones", "Knochenmeister", Necromancer, 1, 0, 0, 5, AllDamage(2.0), G::Bone, Sh, "+2 % Schaden pro Rang (auch Eurer Knechte)."),
    t("n_raise", "Rasches Erwecken", Necromancer, 1, 0, 2, 3, CastTime(Ab::RaiseSkeleton, 0.3), G::Bone, Sh, "Zauberzeit von Skelett erwecken −0,3 Sek. pro Rang."),
    t("n_minion", "Starke Knochen", Necromancer, 1, 1, 0, 3, AbilityDamage(Ab::RaiseSkeleton, 12.0), G::Bone, Sh, "Eure Skelette verursachen 12 % mehr Schaden pro Rang."),
    t("n_golem", "Golembauer", Necromancer, 1, 1, 2, 2, Cooldown(Ab::BoneGolem, 25.0), G::Crown, Sh, "Abklingzeit von Knochengolem −25 Sek. pro Rang."),
    t("n_pact", "Blutiger Pakt", Necromancer, 1, 2, 0, 2, Cooldown(Ab::DeathPact, 12.0), G::Heart, Sh, "Abklingzeit von Totenpakt −12 Sek. pro Rang."),
    t("n_haste", "Totentanz", Necromancer, 1, 2, 1, 3, Haste(2.0), G::Feather, Sh, "+2 % Tempo pro Rang."),
    t("n_spear", "Spitze Knochen", Necromancer, 1, 2, 2, 3, AbilityDamage(Ab::BoneSpear, 10.0), G::Bone, Ph, "Knochenspeer verursacht 10 % mehr Schaden pro Rang."),
    needs(t("n_crit2", "Kalter Blick", Necromancer, 1, 3, 0, 3, Crit(1.5), G::Eye, Sh, "+1,5 % kritische Trefferchance pro Rang."), "n_minion"),
    t("n_fear", "Grauen", Necromancer, 1, 3, 2, 3, Cooldown(Ab::Fear, 3.0), G::Skull, Sh, "Abklingzeit von Todesangst −3 Sek. pro Rang."),
    needs(t("n_army", "Armee der Toten", Necromancer, 1, 4, 1, 1, Grants(Ab::ArmyOfTheDead), G::Bone, Sh, "Erlernt Armee der Toten: fünf Skelette kämpfen für kurze Zeit an Eurer Seite."), "n_haste"),
    // ================================================================ Totenbeschwörer · Blut
    t("n_blood", "Dickes Blut", Necromancer, 2, 0, 0, 5, Health(3.0), G::Heart, Ph, "+3 % maximale Gesundheit pro Rang."),
    t("n_armor", "Knochenhaut", Necromancer, 2, 0, 2, 5, Armor(1.5), G::Shield, Sh, "−1,5 % erlittener Schaden pro Rang."),
    t("n_barmor", "Dichter Panzer", Necromancer, 2, 1, 0, 3, Cooldown(Ab::BoneArmor, 4.0), G::Shield, Sh, "Abklingzeit von Knochenpanzer −4 Sek. pro Rang."),
    t("n_phys", "Blutige Knochen", Necromancer, 2, 1, 2, 3, SchoolDamage(Ph, 4.0), G::Bone, Ph, "+4 % körperlicher Schaden pro Rang."),
    t("n_drain2", "Lebenshunger", Necromancer, 2, 2, 0, 3, Cooldown(Ab::CorpseExplosion, 1.0), G::Burst, Sh, "Abklingzeit von Leichenexplosion −1 Sek. pro Rang."),
    t("n_crit3", "Aderlass", Necromancer, 2, 2, 1, 3, Crit(1.5), G::Heart, Ph, "+1,5 % kritische Trefferchance pro Rang."),
    t("n_speed", "Ruheloser Geist", Necromancer, 2, 2, 2, 2, Speed(4.0), G::Boot, Sh, "+4 % Bewegungstempo pro Rang."),
    needs(t("n_all", "Totenkraft", Necromancer, 2, 3, 0, 3, AllDamage(2.0), G::Skull, Sh, "+2 % Schaden pro Rang."), "n_barmor"),
    t("n_regen2", "Kaltes Blut", Necromancer, 2, 3, 2, 3, Regen(8.0), G::Drop, Sh, "+8 % Manaregeneration pro Rang."),
    needs(t("n_nova", "Blutnova", Necromancer, 2, 4, 1, 1, Grants(Ab::BloodNova), G::Heart, Ph, "Erlernt Blutnova: Euer eigenes Blut bricht als Welle aus Euch hervor."), "n_crit3"),
];

pub fn class_talents(class: Class) -> impl Iterator<Item = &'static TalentDef> {
    TALENTS.iter().filter(move |t| t.class == class)
}

/// A talent by its id, of the class trees or a specialisation's.
pub fn talent(id: &str) -> Option<&'static TalentDef> {
    TALENTS.iter().chain(super::specs::SPEC_TALENTS).chain(super::ascents::ASC_TALENTS).find(|t| t.id == id).or_else(|| super::skilltree::node(id))
}

/// Every talent a hero of the class can have: its three trees and both of its specialisations' (those of the way not
/// taken are never learned, so reading their ranks costs nothing).
///
/// Emberdawn 3.2: what a hero has is the nodes of their class's skill tree (`skilltree`); Emberwake's trees,
/// specialisations and ascents are kept as data only.
pub fn hero_talents(class: Class) -> impl Iterator<Item = &'static TalentDef> {
    super::skilltree::class_nodes(class)
}

/// Whether the talent is of a specialisation's tree.
pub fn is_spec_talent(id: &str) -> bool {
    talent(id).is_some_and(|t| t.spec.is_some_and(|s| !s.is_ascent()))
}

/// Whether the talent is of an ascent's tree (the second way, from level 40).
pub fn is_ascent_talent(id: &str) -> bool {
    talent(id).is_some_and(|t| t.spec.is_some_and(|s| s.is_ascent()))
}

/// Points needed in a tree before a tier of it opens.
pub fn row_requirement(row: u32) -> u32 {
    row * 5
}

/// Talent points available at a level (one per level from 5 on).
pub fn points_for_level(level: u32) -> u32 {
    level.saturating_sub(4)
}

/// The talent that teaches an ability, if one does.
pub fn granted_by(ab: Ab) -> Option<&'static TalentDef> {
    TALENTS.iter().chain(super::specs::SPEC_TALENTS).chain(super::ascents::ASC_TALENTS).find(|t| t.effect == TalentEffect::Grants(ab))
}

/// Why a talent cannot be learned a rank further now (None: it can). `rank` and `in_tree` read the character.
pub fn blocked(t: &TalentDef, rank: impl Fn(&str) -> u32, in_tree: u32, avail: u32) -> Option<String> {
    if avail == 0 {
        return Some("Keine Talentpunkte verfügbar.".into());
    }
    if rank(t.id) >= t.max_rank {
        return Some("Höchster Rang erreicht.".into());
    }
    if in_tree < row_requirement(t.row) {
        return Some(format!("Benötigt {} Punkte in diesem Baum.", row_requirement(t.row)));
    }
    if let Some(r) = t.req.and_then(talent) {
        if rank(r.id) < r.max_rank {
            return Some(format!("Benötigt zuerst {} ({}/{}).", r.name, r.max_rank, r.max_rank));
        }
    }
    None
}

#[cfg(test)]
mod class_tests {
    use super::*;

    /// Every class has three trees of ten talents, each ending in an ability of its own class.
    #[test]
    fn every_class_has_its_trees() {
        for class in Class::ALL {
            let all: Vec<&TalentDef> = TALENTS.iter().filter(|t| t.class == class).collect();
            assert_eq!(all.len(), 30, "{class:?}");
            for tree in 0..3 {
                let n = all.iter().filter(|t| t.tree == tree).count();
                assert_eq!(n, 10, "{class:?} tree {tree}");
                let cap = all.iter().find(|t| t.tree == tree && t.row == 4).expect("capstone");
                let TalentEffect::Grants(ab) = cap.effect else { panic!("{class:?} tree {tree}: capstone grants nothing") };
                assert_eq!(super::super::abilities::def(ab).class, class);
            }
            for t in &all {
                if let Some(r) = t.req {
                    assert!(all.iter().any(|o| o.id == r), "{}: needs unknown {r}", t.id);
                }
            }
        }
    }

    /// A talent that shortens a cooldown or a cast does so for every rank (none is wasted on a time already gone), and
    /// one that strengthens an ability or names its time is about an ability of its own class, named in its text.
    #[test]
    fn talents_change_what_they_say() {
        // (Emberdawn 3.2: these tables are Emberwake's and kept as data; they speak of Emberwake's abilities)
        use super::super::abilities::base_def as def;
        for t in TALENTS.iter().chain(super::super::specs::SPEC_TALENTS).chain(super::super::ascents::ASC_TALENTS) {
            let (ab, left) = match t.effect {
                TalentEffect::Cooldown(ab, v) => (ab, def(ab).cooldown - v * t.max_rank as f32),
                TalentEffect::CastTime(ab, v) => (ab, def(ab).cast - v * t.max_rank as f32),
                TalentEffect::AbilityDamage(ab, _) => (ab, 1.0),
                _ => continue,
            };
            assert!(left > 0.0, "{}: at its last rank nothing is left of {:?}'s time", t.id, ab);
            assert_eq!(def(ab).class, t.class, "{}", t.id);
            // (as German declines it: "Gezieltem Schuss" names "Gezielter Schuss")
            let stem: String = def(ab).name.to_lowercase().chars().take(5).collect();
            assert!(t.desc.to_lowercase().contains(&stem), "{}: its text does not name {}", t.id, def(ab).name);
        }
    }
}
