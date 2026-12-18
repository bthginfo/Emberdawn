//! Items: data model, procedural equipment generation, consumables, junk and named loot.

use super::abilities::Glyph;
use super::{Class, Rarity};
use crate::util::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Slot {
    Head,
    Shoulders,
    Chest,
    Hands,
    Legs,
    Feet,
    MainHand,
    OffHand,
    Neck,
    Ring,
    Trinket,
}

impl Slot {
    pub const ALL: [Slot; 11] = [
        Slot::Head,
        Slot::Shoulders,
        Slot::Chest,
        Slot::Hands,
        Slot::Legs,
        Slot::Feet,
        Slot::MainHand,
        Slot::OffHand,
        Slot::Neck,
        Slot::Ring,
        Slot::Trinket,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Slot::Head => "Kopf",
            Slot::Shoulders => "Schultern",
            Slot::Chest => "Brust",
            Slot::Hands => "Hände",
            Slot::Legs => "Beine",
            Slot::Feet => "Füße",
            Slot::MainHand => "Waffenhand",
            Slot::OffHand => "Nebenhand",
            Slot::Neck => "Hals",
            Slot::Ring => "Finger",
            Slot::Trinket => "Schmuckstück",
        }
    }
    pub fn index(self) -> usize {
        Slot::ALL.iter().position(|s| *s == self).unwrap()
    }
    pub fn glyph(self) -> Glyph {
        match self {
            Slot::Head => Glyph::Helm,
            Slot::Shoulders => Glyph::Shoulder,
            Slot::Chest => Glyph::Chest,
            Slot::Hands => Glyph::Hands,
            Slot::Legs => Glyph::Legs,
            Slot::Feet => Glyph::Boot,
            Slot::MainHand => Glyph::Sword,
            Slot::OffHand => Glyph::Shield,
            Slot::Neck => Glyph::Amulet,
            Slot::Ring => Glyph::Ring2,
            Slot::Trinket => Glyph::Gem,
        }
    }
    fn budget(self) -> f32 {
        match self {
            Slot::Chest | Slot::Legs => 1.0,
            Slot::MainHand => 0.9,
            Slot::Head | Slot::Shoulders => 0.85,
            Slot::Hands | Slot::Feet => 0.72,
            Slot::OffHand => 0.62,
            Slot::Neck | Slot::Ring | Slot::Trinket => 0.6,
        }
    }
    fn armor_mult(self) -> f32 {
        match self {
            Slot::Chest | Slot::Legs => 1.0,
            Slot::Head | Slot::Shoulders => 0.8,
            Slot::Hands | Slot::Feet => 0.65,
            Slot::OffHand => 0.9,
            _ => 0.0,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StatBlock {
    pub str: i32,
    pub agi: i32,
    pub int: i32,
    pub sta: i32,
    pub crit: f32,
    pub haste: f32,
    pub armor: i32,
    // ---- Emberdawn: the rolled properties of magic, rare and better gear (all 0 on old saves)
    /// % more damage on a critical hit
    pub crit_dmg: f32,
    /// life gained with every hit that lands
    pub life_hit: i32,
    /// life gained each second
    pub regen: i32,
    /// % faster on foot
    pub speed: f32,
    /// % more damage against elites, champions and masters
    pub elite_dmg: f32,
    /// % shorter cooldowns
    pub cdr: f32,
    /// % better chance of magic and better items from foes
    pub find: f32,
    /// % more damage of every kind
    pub all_dmg: f32,
}

impl StatBlock {
    pub fn add(&mut self, o: &StatBlock) {
        self.str += o.str;
        self.agi += o.agi;
        self.int += o.int;
        self.sta += o.sta;
        self.crit += o.crit;
        self.haste += o.haste;
        self.armor += o.armor;
        self.crit_dmg += o.crit_dmg;
        self.life_hit += o.life_hit;
        self.regen += o.regen;
        self.speed += o.speed;
        self.elite_dmg += o.elite_dmg;
        self.cdr += o.cdr;
        self.find += o.find;
        self.all_dmg += o.all_dmg;
    }
    /// Rough desirability score for a class (used for comparisons and "upgrade" arrows).
    pub fn score(&self, class: Class) -> f32 {
        let primary = match class {
            Class::Warrior => self.str,
            Class::Ranger => self.agi,
            _ => self.int,
        } as f32;
        primary * 1.0
            + self.sta as f32 * 0.7
            + self.crit * 2.2
            + self.haste * 2.0
            + self.armor as f32 * 0.02
            + self.crit_dmg * 0.35
            + self.life_hit as f32 * 0.3
            + self.regen as f32 * 0.25
            + self.speed * 1.2
            + self.elite_dmg * 0.6
            + self.cdr * 1.8
            + self.find * 0.25
            + self.all_dmg * 2.4
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeaponStats {
    pub min: f32,
    pub max: f32,
    pub speed: f32,
}

impl WeaponStats {
    pub fn dps(&self) -> f32 {
        (self.min + self.max) * 0.5 / self.speed
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Consumable {
    HealthPotion,
    ResourcePotion,
    Food,
    /// more damage for a while (its strength in the item's power)
    ElixirMight,
    /// less damage taken for a while
    ElixirStone,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ItemKind {
    Equip(Slot),
    Use(Consumable),
    Quest,
    Junk,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub key: String,
    pub name: String,
    pub kind: ItemKind,
    pub rarity: Rarity,
    pub ilvl: u32,
    pub req_level: u32,
    #[serde(default)]
    pub stats: StatBlock,
    #[serde(default)]
    pub weapon: Option<WeaponStats>,
    pub value: u32,
    #[serde(default)]
    pub flavor: String,
    pub glyph: Glyph,
    #[serde(default = "one")]
    pub count: u32,
    #[serde(default = "one")]
    pub max_stack: u32,
    #[serde(default)]
    pub class: Option<Class>,
    /// strength of a consumable (fraction of max) or similar
    #[serde(default)]
    pub power: f32,
    /// the set a piece of gear belongs to, which gives it its look (one of `SETS`; 0 none: its look is read from its
    /// name, level and rarity). Saves from before the sets have none.
    #[serde(default)]
    pub look: u8,
    /// the Glutkraft of a legendary piece (Emberdawn); none on all else and in saves from before
    #[serde(default)]
    pub glut: Option<crate::data::powers::Power>,
}

fn one() -> u32 {
    1
}

impl Item {
    pub fn slot(&self) -> Option<Slot> {
        match self.kind {
            ItemKind::Equip(s) => Some(s),
            _ => None,
        }
    }
    pub fn stackable_with(&self, other: &Item) -> bool {
        self.max_stack > 1 && self.key == other.key && self.name == other.name
    }
    pub fn usable_by(&self, class: Class) -> bool {
        self.class.is_none_or(|c| c == class)
    }
    pub fn score(&self, class: Class) -> f32 {
        let mut s = self.stats.score(class);
        if let Some(w) = &self.weapon {
            s += w.dps() * 3.0;
        }
        s
    }
}

// ------------------------------------------------------------------ generation

#[derive(Clone, Copy)]
enum Gender {
    M,
    F,
    N,
    Pl,
}

fn adj(stem: &str, g: Gender) -> String {
    let end = match g {
        Gender::M => "er",
        Gender::F => "e",
        Gender::N => "es",
        Gender::Pl => "e",
    };
    format!("{stem}{end}")
}

/// Armour flavour by class affinity: plate / cloth / leather.
fn base_noun(slot: Slot, class: Class, rng: &mut Rng) -> (&'static str, Gender, Glyph) {
    use Gender::*;
    let pick = |rng: &mut Rng, opts: &[(&'static str, Gender, Glyph)]| *rng.pick(opts);
    match (slot, class) {
        (Slot::Head, Class::Warrior) => pick(rng, &[("Helm", M, Glyph::Helm), ("Visierhelm", M, Glyph::Helm)]),
        (Slot::Head, Class::Mage) => pick(rng, &[("Kapuze", F, Glyph::Helm), ("Spitzhut", M, Glyph::Helm), ("Stirnreif", M, Glyph::Crown)]),
        (Slot::Head, Class::Ranger) => pick(rng, &[("Haube", F, Glyph::Helm), ("Jägerkapuze", F, Glyph::Helm)]),
        (Slot::Shoulders, Class::Warrior) => ("Schulterplatten", Pl, Glyph::Shoulder),
        (Slot::Shoulders, Class::Mage) => ("Schulterpolster", Pl, Glyph::Shoulder),
        (Slot::Shoulders, Class::Ranger) => ("Schulterstücke", Pl, Glyph::Shoulder),
        (Slot::Chest, Class::Warrior) => pick(rng, &[("Brustplatte", F, Glyph::Chest), ("Kettenhemd", N, Glyph::Chest)]),
        (Slot::Chest, Class::Mage) => pick(rng, &[("Robe", F, Glyph::Chest), ("Gewandung", F, Glyph::Chest)]),
        (Slot::Chest, Class::Ranger) => pick(rng, &[("Lederwams", N, Glyph::Chest), ("Jagdweste", F, Glyph::Chest)]),
        // the shaman in mail and furs, the druid in leather and bark, the necromancer in robes and bone
        (Slot::Head, Class::Shaman) => pick(rng, &[("Fellhaube", F, Glyph::Helm), ("Hörnerhelm", M, Glyph::Helm)]),
        (Slot::Head, Class::Druid) => pick(rng, &[("Geweihkrone", F, Glyph::Crown), ("Blätterkapuze", F, Glyph::Helm)]),
        (Slot::Head, Class::Necromancer) => pick(rng, &[("Totenhaube", F, Glyph::Helm), ("Knochenreif", M, Glyph::Crown)]),
        (Slot::Shoulders, Class::Shaman) => ("Fellschultern", Pl, Glyph::Shoulder),
        (Slot::Shoulders, Class::Druid) => ("Rindenschultern", Pl, Glyph::Shoulder),
        (Slot::Shoulders, Class::Necromancer) => ("Knochenschultern", Pl, Glyph::Shoulder),
        (Slot::Chest, Class::Shaman) => pick(rng, &[("Kettenrüstung", F, Glyph::Chest), ("Fellharnisch", M, Glyph::Chest)]),
        (Slot::Chest, Class::Druid) => pick(rng, &[("Rindenwams", N, Glyph::Chest), ("Hainrobe", F, Glyph::Chest)]),
        (Slot::Chest, Class::Necromancer) => pick(rng, &[("Grabrobe", F, Glyph::Chest), ("Seelengewand", N, Glyph::Chest)]),
        (Slot::Hands, Class::Shaman) => ("Kettenhandschuhe", Pl, Glyph::Hands),
        (Slot::Hands, Class::Druid) => ("Rindenhandschuhe", Pl, Glyph::Hands),
        (Slot::Hands, Class::Necromancer) => ("Leichenhandschuhe", Pl, Glyph::Hands),
        (Slot::Legs, Class::Shaman) => ("Kettenbeinlinge", Pl, Glyph::Legs),
        (Slot::Legs, Class::Druid) => ("Wildlederhosen", Pl, Glyph::Legs),
        (Slot::Legs, Class::Necromancer) => ("Grabbeinkleider", Pl, Glyph::Legs),
        (Slot::Feet, Class::Shaman) => ("Fellstiefel", Pl, Glyph::Boot),
        (Slot::Feet, Class::Druid) => ("Moosstiefel", Pl, Glyph::Boot),
        (Slot::Feet, Class::Necromancer) => ("Totenschuhe", Pl, Glyph::Boot),
        (Slot::MainHand, Class::Shaman) => pick(rng, &[("Totemstab", M, Glyph::Staff), ("Sturmstab", M, Glyph::Staff), ("Streitkolben", M, Glyph::Sword), ("Axt", F, Glyph::Sword)]),
        (Slot::MainHand, Class::Druid) => pick(rng, &[("Hainstab", M, Glyph::Staff), ("Mondstab", M, Glyph::Staff), ("Krallenstab", M, Glyph::Staff)]),
        (Slot::MainHand, Class::Necromancer) => pick(rng, &[("Knochenstab", M, Glyph::Staff), ("Schädelstab", M, Glyph::Staff), ("Zauberstab", M, Glyph::Staff)]),
        (Slot::OffHand, Class::Shaman) => pick(rng, &[("Totemschild", M, Glyph::Shield), ("Rundschild", M, Glyph::Shield)]),
        (Slot::OffHand, Class::Druid) => pick(rng, &[("Götze", M, Glyph::Rune), ("Mondsichel", F, Glyph::Rune)]),
        (Slot::OffHand, Class::Necromancer) => pick(rng, &[("Schädel", M, Glyph::Skull), ("Totenbuch", N, Glyph::Book)]),
        (Slot::Hands, Class::Warrior) => ("Panzerhandschuhe", Pl, Glyph::Hands),
        (Slot::Hands, Class::Mage) => ("Seidenhandschuhe", Pl, Glyph::Hands),
        (Slot::Hands, Class::Ranger) => ("Lederhandschuhe", Pl, Glyph::Hands),
        (Slot::Legs, Class::Warrior) => ("Beinschienen", Pl, Glyph::Legs),
        (Slot::Legs, Class::Mage) => ("Beinkleider", Pl, Glyph::Legs),
        (Slot::Legs, Class::Ranger) => ("Lederhosen", Pl, Glyph::Legs),
        (Slot::Feet, Class::Warrior) => ("Plattenstiefel", Pl, Glyph::Boot),
        (Slot::Feet, Class::Mage) => ("Sandalen", Pl, Glyph::Boot),
        (Slot::Feet, Class::Ranger) => ("Wanderstiefel", Pl, Glyph::Boot),
        (Slot::MainHand, Class::Warrior) => pick(
            rng,
            &[
                ("Schwert", N, Glyph::Sword),
                ("Langschwert", N, Glyph::Sword),
                ("Breitschwert", N, Glyph::Sword),
                ("Axt", F, Glyph::Sword),
                ("Streitaxt", F, Glyph::Sword),
                ("Kriegshammer", M, Glyph::Sword),
                ("Streitkolben", M, Glyph::Sword),
                ("Hellebarde", F, Glyph::Sword),
                ("Speer", M, Glyph::Sword),
            ],
        ),
        (Slot::MainHand, Class::Mage) => pick(rng, &[("Stab", M, Glyph::Staff), ("Zauberstab", M, Glyph::Staff), ("Runenstab", M, Glyph::Staff), ("Kristallstab", M, Glyph::Staff)]),
        (Slot::MainHand, Class::Ranger) => pick(
            rng,
            &[("Armbrust", F, Glyph::Crossbow), ("Repetierarmbrust", F, Glyph::Crossbow), ("Langbogen", M, Glyph::Crossbow), ("Kurzbogen", M, Glyph::Crossbow), ("Kompositbogen", M, Glyph::Crossbow)],
        ),
        (Slot::OffHand, Class::Warrior) => pick(rng, &[("Schild", M, Glyph::Shield), ("Rundschild", M, Glyph::Shield), ("Turmschild", M, Glyph::Shield), ("Wappenschild", N, Glyph::Shield)]),
        (Slot::OffHand, Class::Mage) => pick(rng, &[("Foliant", M, Glyph::Book), ("Zauberbuch", N, Glyph::Book)]),
        (Slot::OffHand, Class::Ranger) => pick(rng, &[("Parierdolch", M, Glyph::Sword), ("Jagdmesser", N, Glyph::Sword), ("Kurzschwert", N, Glyph::Sword)]),
        (Slot::Neck, _) => pick(rng, &[("Halskette", F, Glyph::Amulet), ("Amulett", N, Glyph::Amulet), ("Anhänger", M, Glyph::Amulet)]),
        (Slot::Ring, _) => pick(rng, &[("Ring", M, Glyph::Ring2), ("Siegelring", M, Glyph::Ring2), ("Reif", M, Glyph::Ring2)]),
        (Slot::Trinket, _) => pick(rng, &[("Talisman", M, Glyph::Gem), ("Glücksbringer", M, Glyph::Gem), ("Runenstein", M, Glyph::Rune)]),
    }
}

const ADJ_BY_TIER: [&[&str]; 4] = [
    &["Grob", "Schlicht", "Abgenutzt", "Robust"],
    &["Verstärkt", "Moosbedeckt", "Gehärtet", "Bestickt", "Wachsam"],
    &["Glühend", "Runenverziert", "Schimmernd", "Geweiht", "Reifbedeckt"],
    &["Uralt", "Sternengeschmiedet", "Glutgeboren", "Schattengewirkt", "Erhaben"],
];

fn suffix(primary: char, secondary: char) -> &'static str {
    match (primary, secondary) {
        ('s', 'v') => "des Ambosses",
        ('a', 'v') => "des Rußläufers",
        ('i', 'v') => "der Weisen Glut",
        ('s', 'c') => "der Schlacke",
        ('a', 'c') => "des Funkenflugs",
        ('i', 'c') => "der Flamme",
        ('s', 'h') => "des Sturms",
        ('a', 'h') => "des Windes",
        ('i', 'h') => "des Blitzes",
        _ => "der Wacht",
    }
}

pub fn rarity_mult(r: Rarity) -> f32 {
    match r {
        Rarity::Poor => 0.3,
        Rarity::Common => 0.65,
        Rarity::Uncommon => 1.0,
        Rarity::Rare => 1.35,
        Rarity::Epic => 1.8,
        Rarity::Legendary => 2.3,
    }
}

/// Weapon damage per second for an item level (before rarity).
pub fn weapon_dps(ilvl: u32) -> f32 {
    3.2 + ilvl as f32 * 1.55
}

/// The first halves of the names of rare and better gear (Emberdawn): "Aschenwacht-Stiefel".
const RARE_HEADS: [&str; 24] = [
    "Aschen", "Dämmer", "Grabes", "Glut", "Schlund", "Blut", "Sturm", "Nacht", "Knochen", "Eisen", "Rauch", "Funken", "Schatten", "Krähen",
    "Wolfs", "Dorn", "Runen", "Frost", "Sonnen", "Moder", "Hexen", "Wyrm", "Klagen", "Tiefen",
];
const RARE_TAILS: [&str; 16] = ["wacht", "biss", "ruf", "schwur", "zorn", "fang", "sang", "last", "hauch", "kralle", "flucht", "mal", "glanz", "herz", "pakt", "wende"];

/// One rolled property of a piece of gear (Emberdawn). `ilvl` scales those that are flat numbers.
fn roll_affix(k: u32, ilvl: u32, slot: Slot, st: &mut StatBlock, rng: &mut Rng) {
    let l = ilvl as f32;
    let r = |rng: &mut Rng, a: f32, b: f32| (rng.range(a, b) * 10.0).round() / 10.0;
    match k {
        0 => st.crit += r(rng, 1.0, 3.5 + l * 0.03),
        1 => st.haste += r(rng, 1.0, 3.5 + l * 0.03),
        2 => st.crit_dmg += r(rng, 6.0, 18.0 + l * 0.25).round(),
        3 => st.life_hit += (rng.range(1.0, 2.5) * (2.0 + l * 0.6)).round() as i32,
        4 => st.regen += (rng.range(1.0, 2.5) * (1.0 + l * 0.5)).round() as i32,
        5 => st.speed += r(rng, 3.0, if matches!(slot, Slot::Feet) { 12.0 } else { 7.0 }).round(),
        6 => st.elite_dmg += r(rng, 4.0, 12.0 + l * 0.08).round(),
        7 => st.cdr += r(rng, 2.0, 5.0 + l * 0.04),
        8 => st.find += r(rng, 5.0, 20.0).round(),
        9 => st.all_dmg += r(rng, 2.0, 4.5 + l * 0.04),
        10 => st.sta += (rng.range(0.6, 1.2) * (2.0 + l * 0.9)).round() as i32,
        _ => st.armor += (rng.range(0.5, 1.0) * (6.0 + l * 4.0)).round() as i32,
    }
}

/// How many properties a piece of gear of a rarity rolls (Emberdawn: magic one or two, rare three or four, epic four
/// or five, legendary five or six).
pub fn affix_count(rarity: Rarity, rng: &mut Rng) -> u32 {
    match rarity {
        Rarity::Poor | Rarity::Common => 0,
        Rarity::Uncommon => rng.int(1, 2) as u32,
        Rarity::Rare => rng.int(3, 4) as u32,
        Rarity::Epic => rng.int(4, 5) as u32,
        Rarity::Legendary => rng.int(5, 6) as u32,
    }
}

/// Roll the properties onto a generated piece of gear: different ones each, the strongest kinds rarer (and the swift
/// step most often on boots).
pub fn roll_affixes(it: &mut Item, rng: &mut Rng) {
    let Some(slot) = it.slot() else { return };
    let n = affix_count(it.rarity, rng);
    // (weights of the twelve kinds: crit, haste, crit damage, life per hit, life per second, speed, elite damage,
    // cooldowns, magic find, all damage, stamina, armour)
    let mut w: [f32; 12] = [1.0, 1.0, 0.9, 0.8, 0.8, 0.3, 0.7, 0.5, 0.7, 0.45, 1.1, 0.9];
    if slot == Slot::Feet {
        w[5] = 2.0;
    }
    if matches!(slot, Slot::MainHand | Slot::OffHand) {
        w[2] = 1.6;
        w[3] = 1.3;
    }
    if matches!(slot, Slot::Neck | Slot::Ring | Slot::Trinket) {
        w[9] = 0.9;
        w[2] = 1.3;
    }
    for _ in 0..n {
        let total: f32 = w.iter().sum();
        if total <= 0.0 {
            break;
        }
        let mut x = rng.f() * total;
        let mut k = 0;
        for (i, wi) in w.iter().enumerate() {
            if x < *wi {
                k = i;
                break;
            }
            x -= wi;
        }
        w[k] = 0.0;
        roll_affix(k as u32, it.ilvl, slot, &mut it.stats, rng);
    }
    if it.rarity >= Rarity::Rare && !it.key.starts_with("named_") {
        let base = it.name.split(' ').nth(1).unwrap_or("Stück").to_string();
        it.name = format!("{}{}-{}", rng.pick(&RARE_HEADS), rng.pick(&RARE_TAILS), base);
    }
}

/// Generate an equipment piece.
pub fn generate_equipment(level: u32, rarity: Rarity, slot: Slot, class: Class, rng: &mut Rng) -> Item {
    let bonus = match rarity {
        Rarity::Poor | Rarity::Common => 0,
        Rarity::Uncommon => 1,
        Rarity::Rare => 3,
        Rarity::Epic => 5,
        Rarity::Legendary => 7,
    };
    let ilvl = (level + bonus).max(1);
    let budget = (ilvl as f32 * 1.45 + 2.0) * rarity_mult(rarity) * slot.budget();
    let (noun, gender, glyph) = base_noun(slot, class, rng);
    let mut stats = StatBlock::default();
    let pchar = match class {
        Class::Warrior => 's',
        Class::Ranger => 'a',
        _ => 'i',
    };
    let secondary = if rarity >= Rarity::Uncommon { *rng.pick(&['v', 'c', 'h', 'v']) } else { 'v' };
    let p_share = if secondary == 'v' { 0.55 } else { 0.5 };
    let primary_pts = (budget * p_share).round().max(1.0) as i32;
    let rest = budget - primary_pts as f32;
    match pchar {
        's' => stats.str = primary_pts,
        'i' => stats.int = primary_pts,
        _ => stats.agi = primary_pts,
    }
    match secondary {
        'c' => {
            stats.crit = ((rest * 0.45 / 3.0) * 10.0).round() / 10.0;
            stats.sta = (rest * 0.55).round() as i32;
        }
        'h' => {
            stats.haste = ((rest * 0.45 / 3.0) * 10.0).round() / 10.0;
            stats.sta = (rest * 0.55).round() as i32;
        }
        _ => stats.sta = rest.round().max(1.0) as i32,
    }
    let armor_type = match class {
        Class::Warrior => 3.0,
        Class::Shaman => 2.3,
        Class::Ranger | Class::Druid => 1.8,
        Class::Mage | Class::Necromancer => 1.0,
    };
    let am = slot.armor_mult();
    if am > 0.0 && !(slot == Slot::OffHand && !matches!(class, Class::Warrior | Class::Shaman)) {
        stats.armor = (ilvl as f32 * 6.0 * armor_type * am * (0.8 + 0.2 * rarity_mult(rarity))).round() as i32;
    }
    let weapon = if slot == Slot::MainHand {
        let speed = match class {
            Class::Warrior => 2.4,
            _ => 2.8,
        };
        let dps = weapon_dps(ilvl) * (0.75 + 0.25 * rarity_mult(rarity));
        let avg = dps * speed;
        Some(WeaponStats { min: (avg * 0.8).round(), max: (avg * 1.2).round(), speed })
    } else {
        None
    };
    let tier = match rarity {
        Rarity::Poor | Rarity::Common => 0,
        Rarity::Uncommon => 1,
        Rarity::Rare => 2,
        _ => 3,
    };
    let a = *rng.pick(ADJ_BY_TIER[tier]);
    let name = if rarity >= Rarity::Uncommon {
        format!("{} {} {}", adj(a, gender), noun, suffix(pchar, secondary))
    } else {
        format!("{} {}", adj(a, gender), noun)
    };
    let value = ((ilvl as f32).powf(1.6) * 6.0 * rarity_mult(rarity) * (1.0 + slot.budget())).round() as u32 + 5;
    let weapon_class = if matches!(slot, Slot::MainHand | Slot::OffHand) { Some(class) } else { None };
    let mut it = Item {
        key: format!("gen_{:?}_{}", slot, rng.next_u32()),
        name,
        kind: ItemKind::Equip(slot),
        rarity,
        ilvl,
        req_level: level.saturating_sub(1).max(1),
        stats,
        weapon,
        value,
        flavor: String::new(),
        glyph,
        count: 1,
        max_stack: 1,
        class: weapon_class,
        power: 0.0,
        look: 0,
        glut: None,
    };
    roll_affixes(&mut it, rng);
    // (Emberdawn: a legendary piece carries one Glutkraft besides its values)
    if rarity == Rarity::Legendary {
        it.glut = Some(*rng.pick(&crate::data::powers::Power::ALL));
    }
    it
}

/// Named unique item (boss loot / quest reward) built on top of generation.
pub fn named(
    name: &str,
    flavor: &str,
    level: u32,
    rarity: Rarity,
    slot: Slot,
    class: Class,
    seed: u64,
) -> Item {
    let mut rng = Rng::new(seed);
    let mut it = generate_equipment(level, rarity, slot, class, &mut rng);
    it.name = name.to_string();
    it.flavor = flavor.to_string();
    it.key = format!("named_{name}");
    it
}

pub fn starter_weapon(class: Class) -> Item {
    let mut rng = Rng::new(7);
    let mut it = generate_equipment(1, Rarity::Common, Slot::MainHand, class, &mut rng);
    it.name = match class {
        Class::Warrior => "Abgenutztes Kurzschwert".into(),
        Class::Mage => "Lehrlingsstab".into(),
        Class::Ranger => "Alte Jagdarmbrust".into(),
        Class::Shaman => "Knorriger Totemstab".into(),
        Class::Druid => "Eichenast des Hains".into(),
        Class::Necromancer => "Vergilbter Knochenstab".into(),
    };
    it.key = "starter_weapon".into();
    it.req_level = 1;
    it
}

pub fn starter_offhand(class: Class) -> Item {
    let mut rng = Rng::new(8);
    let mut it = generate_equipment(1, Rarity::Common, Slot::OffHand, class, &mut rng);
    it.name = match class {
        Class::Warrior => "Zerbeulter Rundschild".into(),
        Class::Mage => "Abgegriffenes Zauberbuch".into(),
        Class::Ranger => "Rostiges Jagdmesser".into(),
        Class::Shaman => "Bemalter Totemschild".into(),
        Class::Druid => "Geschnitzter Götze".into(),
        Class::Necromancer => "Rissiger Schädel".into(),
    };
    it.key = "starter_offhand".into();
    it
}

pub fn starter_chest(class: Class) -> Item {
    let mut rng = Rng::new(9);
    let mut it = generate_equipment(1, Rarity::Common, Slot::Chest, class, &mut rng);
    it.name = match class {
        Class::Warrior => "Rekrutenwams".into(),
        Class::Mage => "Novizenrobe".into(),
        Class::Ranger => "Lederweste des Spähers".into(),
        Class::Shaman => "Fellharnisch des Lehrlings".into(),
        Class::Druid => "Moosgrüner Wams".into(),
        Class::Necromancer => "Staubige Grabrobe".into(),
    };
    it.key = "starter_chest".into();
    it
}

pub fn potion(kind: Consumable, tier: u32) -> Item {
    let (name, glyph, power, req, value) = match (kind, tier) {
        (Consumable::HealthPotion, 0) => ("Kleiner Heiltrank", Glyph::Potion, 0.35, 1, 25),
        (Consumable::HealthPotion, 1) => ("Heiltrank", Glyph::Potion, 0.45, 8, 120),
        (Consumable::HealthPotion, 2) => ("Großer Heiltrank", Glyph::Potion, 0.55, 15, 400),
        (Consumable::HealthPotion, 3) => ("Glutheiltrank", Glyph::Potion, 0.7, 25, 900),
        (Consumable::HealthPotion, _) => ("Sternenheiltrank", Glyph::Potion, 0.85, 42, 2400),
        (Consumable::ResourcePotion, 0) => ("Kleiner Erfrischungstrank", Glyph::Drop, 0.35, 1, 25),
        (Consumable::ResourcePotion, 1) => ("Erfrischungstrank", Glyph::Drop, 0.45, 8, 120),
        (Consumable::ResourcePotion, 2) => ("Großer Erfrischungstrank", Glyph::Drop, 0.55, 15, 400),
        (Consumable::ResourcePotion, 3) => ("Glut-Erfrischungstrank", Glyph::Drop, 0.7, 25, 900),
        (Consumable::ResourcePotion, _) => ("Sternen-Erfrischungstrank", Glyph::Drop, 0.85, 42, 2400),
        (Consumable::Food, _) => ("Kohlstatter Honigbrot", Glyph::Food, 0.05, 1, 40),
        (Consumable::ElixirMight, _) => ("Elixier der Wucht", Glyph::Potion, 0.08, 15, 300),
        (Consumable::ElixirStone, _) => ("Elixier des Steins", Glyph::Potion, 0.08, 15, 300),
    };
    let flavor = match kind {
        Consumable::HealthPotion => format!("Stellt sofort {:.0} % Eurer maximalen Gesundheit wieder her.", power * 100.0),
        Consumable::ResourcePotion => format!("Stellt sofort {:.0} % Eures Manas, Fokus bzw. Wut wieder her.", power * 100.0),
        Consumable::Food => "Wohlgenährt: +5 % Ausdauer für 15 Minuten.".to_string(),
        Consumable::ElixirMight => format!("+{:.0} % Schaden für 20 Minuten.", power * 100.0),
        Consumable::ElixirStone => format!("−{:.0} % erlittener Schaden für 20 Minuten.", power * 100.0),
    };
    Item {
        key: format!("potion_{kind:?}_{tier}"),
        name: name.into(),
        kind: ItemKind::Use(kind),
        rarity: Rarity::Common,
        ilvl: req,
        req_level: req,
        stats: StatBlock::default(),
        weapon: None,
        value,
        flavor,
        glyph,
        count: 1,
        max_stack: 20,
        class: None,
        power,
        look: 0,
        glut: None,
    }
}

/// An elixir of a strength (made, not found: the greater ones named so).
pub fn elixir(kind: Consumable, power: f32) -> Item {
    let mut it = potion(kind, 0);
    let great = power > 0.1;
    it.power = power;
    it.name = match (kind, great) {
        (Consumable::ElixirMight, false) => "Elixier der Wucht",
        (Consumable::ElixirMight, true) => "Großes Elixier der Wucht",
        (_, false) => "Elixier des Steins",
        (_, true) => "Großes Elixier des Steins",
    }
    .into();
    it.key = format!("elixir_{kind:?}_{}", (power * 100.0) as u32);
    it.rarity = if great { Rarity::Rare } else { Rarity::Uncommon };
    it.req_level = if great { 25 } else { 15 };
    it.flavor = match kind {
        Consumable::ElixirMight => format!("+{:.0} % Schaden für 20 Minuten.", power * 100.0),
        _ => format!("−{:.0} % erlittener Schaden für 20 Minuten.", power * 100.0),
    };
    it
}

pub fn quest_item(key: &str, name: &str, glyph: Glyph) -> Item {
    Item {
        key: key.into(),
        name: name.into(),
        kind: ItemKind::Quest,
        rarity: Rarity::Common,
        ilvl: 1,
        req_level: 1,
        stats: StatBlock::default(),
        weapon: None,
        value: 0,
        flavor: "Questgegenstand".into(),
        glyph,
        count: 1,
        max_stack: 50,
        class: None,
        power: 0.0,
        look: 0,
        glut: None,
    }
}

pub fn junk(family: super::enemies::Family, level: u32, rng: &mut Rng) -> Item {
    use super::enemies::Family::*;
    let opts: &[(&str, Glyph)] = match family {
        Beast => &[("Zerrissener Pelz", Glyph::Paw), ("Abgebrochener Reißzahn", Glyph::Bone), ("Borstiges Fell", Glyph::Paw)],
        Humanoid => &[("Rostige Münze", Glyph::Coin), ("Zerbrochene Klinge", Glyph::Sword), ("Fleckiges Tuch", Glyph::Scroll)],
        Undead => &[("Brüchiger Knochen", Glyph::Bone), ("Grabstaub", Glyph::Drop), ("Verrosteter Ring", Glyph::Ring2)],
        Elemental => &[("Glimmende Asche", Glyph::Flame), ("Matter Splitter", Glyph::Gem)],
        Slime => &[("Schleimklumpen", Glyph::Drop), ("Klebriger Glibber", Glyph::Drop)],
        Plant => &[("Morsches Holz", Glyph::Leaf), ("Dornige Ranke", Glyph::Leaf)],
    };
    let (name, glyph) = *rng.pick(opts);
    Item {
        key: format!("junk_{name}"),
        name: name.into(),
        kind: ItemKind::Junk,
        rarity: Rarity::Poor,
        ilvl: level,
        req_level: 1,
        stats: StatBlock::default(),
        weapon: None,
        value: (8.0 + (level as f32).powf(1.5) * 4.0) as u32,
        flavor: String::new(),
        glyph,
        count: 1,
        max_stack: 20,
        class: None,
        power: 0.0,
        look: 0,
        glut: None,
    }
}

/// The sets of gear the dungeons give, by the motif all their pieces share (index = `Item::look`; 0 is none). Each
/// set's look is drawn in `crate::gear`; its name is what the piece says it belongs to.
pub const SETS: [&str; 23] = [
    "",
    "Rudelfell",
    "Grabwacht",
    "Spinnenseide",
    "Räuberzunft",
    "Gezeitenwacht",
    "Glutesse",
    "Eisherz",
    "Schleierwacht",
    "Krummzahn",
    "Wurzelhain",
    "Sonnenglas",
    "Drachenbrut",
    "Sturmschwinge",
    "Urzeithorn",
    "Sporenchitin",
    "Prismenglanz",
    "Sternenleere",
    "Aschenfürst",
    "Tiefenperle",
    "Titanengebein",
    "Mondsilber",
    "Dämmerkrone",
];

/// The set a dungeon's gear belongs to: the halls of one kind and one land give the same (the wolves' dens their
/// fur, the crypts their bones, the forges their iron and embers, the ice halls their crystals).
pub fn set_of(d: super::dungeons::DungeonId) -> u8 {
    use super::dungeons::DungeonId::*;
    match d {
        WolfDen => 1,
        MillCrypt => 2,
        WebMaw => 3,
        RobberKeep => 4,
        TideCatacombs | Grotto => 5,
        MagmaMaw | Forge => 6,
        GlacierKeep | Frost => 7,
        AbbeyCrypt | Veil => 8,
        GoblinWarrens | TrollBarrow => 9,
        RootTemple | BatGrotto => 10,
        GlassPalace | WormNest => 11,
        BroodCaves | CultKeep => 12,
        CloudTemple | StormEyrie => 13,
        CraterPits | LizardNest => 14,
        MyceliumBrood | RotGrottoes => 15,
        PrismMines | SingingDome => 16,
        Observatory | SoulWell => 17,
        VoidThrone => 18,
        SighingWreck | SunkenCity => 19,
        SkullHalls | TitanHeart => 20,
        DuskTower | MoonGrave => 21,
        DuskCrown => 22,
    }
}

/// What a piece of a set says of it (shown with its other words).
pub fn set_line(look: u8) -> Option<String> {
    SETS.get(look as usize).filter(|n| !n.is_empty()).map(|n| format!("Teil der Garnitur „{n}“."))
}

/// Random equipment slot weighted toward armour.
pub fn random_slot(rng: &mut Rng) -> Slot {
    *rng.pick(&[
        Slot::Head,
        Slot::Shoulders,
        Slot::Chest,
        Slot::Hands,
        Slot::Legs,
        Slot::Feet,
        Slot::MainHand,
        Slot::OffHand,
        Slot::Neck,
        Slot::Ring,
        Slot::Trinket,
        Slot::Chest,
        Slot::Legs,
        Slot::Feet,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A piece of gear saved before gear had a look (no `look` in its record) still loads, as a piece of no set.
    #[test]
    fn old_items_load_without_a_look() {
        let mut rng = crate::util::Rng::new(5);
        let mut it = generate_equipment(12, Rarity::Rare, Slot::Head, Class::Warrior, &mut rng);
        it.look = 3;
        let mut v = serde_json::to_value(&it).unwrap();
        v.as_object_mut().unwrap().remove("look");
        let old: Item = serde_json::from_value(v).expect("an old piece loads");
        assert_eq!(old.look, 0);
        assert_eq!(old.name, it.name);
        // (and a whole bag of them, as an old save holds them)
        let bag = format!("[{}]", serde_json::to_string(&old).unwrap().replace(",\"look\":0", ""));
        assert!(!bag.contains("look"));
        let back: Vec<Item> = serde_json::from_str(&bag).unwrap();
        assert_eq!(back[0].look, 0);
    }

    /// Every dungeon gives a set, and every set has a name.
    #[test]
    fn every_dungeon_has_a_set() {
        for d in super::super::dungeons::DUNGEONS.iter() {
            let s = set_of(d.id);
            assert!(s >= 1 && (s as usize) < SETS.len(), "{}", d.name);
            assert!(set_line(s).is_some());
        }
        assert!(set_line(0).is_none());
    }
}
