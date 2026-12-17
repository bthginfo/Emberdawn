//! How a piece of gear is to look, read from the item itself: what kind of armour it is (plate, mail, leather or
//! cloth, from the noun of its name), how far along the hero's way it was found (its level as found gives its
//! silhouette: plain and practical early on, more structure further on, big and ornate at the end), how rare it is
//! (rarer pieces have more: a trim, gems that shine, runes that glow, crystals that float), and the set it belongs to
//! (every dungeon's pieces share a motif and a palette, so that a whole set reads as one outfit). The same item always
//! looks the same: every choice is made from its name, level, rarity and set, never by chance.

use super::Finish;
use crate::data::items::{Item, Slot};
use crate::data::{Class, Rarity, School};
use bevy::prelude::*;

/// The four kinds of armour.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Family {
    Plate,
    Mail,
    Leather,
    Cloth,
}

/// What the ornaments of a piece are made of and look like: the motif of a set, or of what the piece is made of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motif {
    None,
    /// the wolves' fur: tufts, ears and snouts, fur trims
    Fur,
    /// the crypts' bones: skulls, ribs, bone spikes
    Bone,
    /// the spiders' shells: curved legs as spikes, segmented plates, mandibles
    Chitin,
    /// the robbers' straps, studs and buckles
    Strap,
    /// the tide's shells and fins, coral and pearls
    Shell,
    /// the forge's heavy rivets and glowing seams, anvil-shaped plates
    Forge,
    /// the ice's crystals
    Ice,
    /// the veil's tatters, shards and violet runes
    Veil,
    /// the steppe's tusks, horns and feathers
    Tusk,
    /// the forest's leaves, antlers and bark
    Leaf,
    /// the desert palace's sun discs and glass
    Sun,
    /// the dragons' scales, horns and wings
    Dragon,
    /// runes carved and glowing, stones floating
    Rune,
}

/// Everything that decides how one piece looks.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub f: Finish,
    pub family: Family,
    /// how far along the way the piece was found (its level as found, before any raising): 0 (level 1–9) .. 4 (45+);
    /// gives the silhouette
    pub band: u8,
    /// how ornate it is, 0 plain .. 5 grand: from the level it has now and its rarity
    pub orn: u8,
    /// its rarity: 0 poor/common .. 4 legendary
    pub tier: u8,
    pub motif: Motif,
    /// the set (`Item::look`), 0 none
    pub set: u8,
    /// a number of the piece's own, to choose among shapes (the same for every piece of a set)
    pub pick: u32,
}

impl Style {
    /// Choose one of `n` shapes: the piece's own choice, the same for the whole set.
    pub fn choose(&self, n: usize, salt: u32) -> usize {
        if n == 0 {
            return 0;
        }
        (mix(self.pick ^ salt.wrapping_mul(0x9e37_79b9)) as usize) % n
    }
    /// Grander pieces are bigger.
    pub fn grow(&self) -> f32 {
        1.0 + 0.05 * self.orn as f32
    }
    pub fn base(&self) -> LinearRgba {
        self.f.base
    }
    pub fn accent(&self) -> LinearRgba {
        self.f.accent
    }
    /// The trim: the accent from uncommon up, a darker shade of the base below.
    pub fn trim(&self) -> LinearRgba {
        if self.tier >= 1 || self.orn >= 1 {
            self.f.accent
        } else {
            self.f.base * 0.72
        }
    }
    /// Gold for the grandest pieces' filigree, else the trim.
    pub fn fine(&self) -> LinearRgba {
        if self.orn >= 4 {
            gold()
        } else {
            self.trim()
        }
    }
    pub fn dark(&self) -> LinearRgba {
        self.f.base * 0.5
    }
    /// The light of its gems and runes, brighter the rarer.
    pub fn light(&self) -> LinearRgba {
        let g = self.f.glow * (1.5 + 0.35 * self.tier as f32);
        LinearRgba::rgb(g.red, g.green, g.blue)
    }
    pub fn metal(&self) -> f32 {
        self.f.metal
    }
}

pub fn gold() -> LinearRgba {
    hex(0xd8a640)
}

pub fn hex(c: u32) -> LinearRgba {
    Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8).to_linear()
}

/// A good mix of the bits of a number (so that neighbouring numbers choose differently).
pub fn mix(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

fn hash(s: &str) -> u32 {
    s.bytes().fold(2166136261u32, |a, b| (a ^ b as u32).wrapping_mul(16777619))
}

/// The name as it was found: without the steps it has been raised by (" +2" at its end).
pub fn base_name(it: &Item) -> &str {
    match it.name.rsplit_once(" +") {
        Some((n, steps)) if steps.parse::<u32>().is_ok() => n,
        _ => it.name.as_str(),
    }
}

/// How many steps a piece has been raised by (three item levels each).
fn steps(it: &Item) -> u32 {
    it.name.rsplit_once(" +").and_then(|(_, n)| n.parse::<u32>().ok()).unwrap_or(0)
}

/// The noun of a piece's name: what it is ("Glühender Sturmstab des Blitzes" → "Sturmstab", "Eichenast des Hains" →
/// "Eichenast").
pub fn noun(it: &Item) -> &str {
    let n = base_name(it);
    let n = n.split(" des ").next().unwrap_or(n);
    let n = n.split(" der ").next().unwrap_or(n);
    n.rsplit(' ').next().unwrap_or(n)
}

/// What kind of armour a piece is, by its noun (whoever wears it), else as its wearer's class wears.
pub fn family_of(noun: &str, class: Class) -> Family {
    let n = noun.to_lowercase();
    let has = |ws: &[&str]| ws.iter().any(|w| n.contains(w));
    if has(&["ketten", "fell", "hörner"]) {
        Family::Mail
    } else if has(&["toten", "knochen", "grab", "leichen", "seelen", "robe", "gewand", "seide", "beinkleider", "sandalen", "spitzhut", "stirnreif", "polster"]) {
        Family::Cloth
    } else if has(&["leder", "jagd", "jäger", "wander", "rinde", "moos", "haube", "wams", "weste", "geweih", "blätter", "stücke"]) {
        Family::Leather
    } else if has(&["platte", "panzer", "helm", "schiene"]) {
        Family::Plate
    } else if n.contains("kapuze") {
        Family::Cloth
    } else {
        match class {
            Class::Warrior => Family::Plate,
            Class::Shaman => Family::Mail,
            Class::Ranger | Class::Druid => Family::Leather,
            Class::Mage | Class::Necromancer => Family::Cloth,
        }
    }
}

/// The level band a level falls in.
pub fn band_of(ilvl: u32) -> u8 {
    match ilvl {
        0..=9 => 0,
        10..=19 => 1,
        20..=29 => 2,
        30..=44 => 3,
        _ => 4,
    }
}

/// The motif of what a piece is made of, read from its name: the first word (the material) and the noun (bone, fur,
/// bark, leaves, antlers).
fn motif_of_name(it: &Item, noun: &str) -> Motif {
    let n = it.name.as_str();
    let w = noun.to_lowercase();
    match () {
        _ if w.contains("knochen") || w.contains("schädel") || w.contains("toten") || w.contains("grab") || w.contains("leichen") => Motif::Bone,
        _ if w.contains("fell") => Motif::Fur,
        _ if w.contains("rinde") || w.contains("geweih") || w.contains("blätter") || w.contains("hain") || w.contains("moos") => Motif::Leaf,
        _ if w.contains("seelen") => Motif::Veil,
        _ if n.starts_with("Moosbedeckt") => Motif::Leaf,
        _ if n.starts_with("Verstärkt") || n.starts_with("Gehärtet") => Motif::Strap,
        _ if n.starts_with("Bestickt") || n.starts_with("Geweiht") || n.starts_with("Erhaben") => Motif::Sun,
        _ if n.starts_with("Wachsam") => Motif::Fur,
        _ if n.starts_with("Glühend") => Motif::Forge,
        _ if n.starts_with("Runenverziert") || n.starts_with("Uralt") => Motif::Rune,
        _ if n.starts_with("Schimmernd") || n.starts_with("Reifbedeckt") || n.starts_with("Sternengeschmiedet") => Motif::Ice,
        _ if n.starts_with("Glutgeboren") => Motif::Dragon,
        _ if n.starts_with("Schattengewirkt") => Motif::Veil,
        _ => Motif::None,
    }
}

/// A set's look: its motif, its colours (main, trim, the light of its gems), how much of it is metal, and the magic
/// drifting off its finest weapons.
pub struct SetLook {
    pub motif: Motif,
    pub base: u32,
    pub accent: u32,
    pub glow: u32,
    pub metal: f32,
    pub school: Option<School>,
}

/// The sets' looks, by `Item::look` (see `crate::data::items::SETS`).
pub fn set_look(set: u8) -> Option<SetLook> {
    let s = |motif, base, accent, glow, metal, school| Some(SetLook { motif, base, accent, glow, metal, school });
    match set {
        // Rudelfell: grey wolf fur over brown leather, bone toggles
        1 => s(Motif::Fur, 0x6a5848, 0x9a9aa2, 0xbfe6ff, 0.25, None),
        // Grabwacht: bone white over dusty grave-green, a cold teal light
        2 => s(Motif::Bone, 0x5a6658, 0xd8ceb0, 0x5ff0d0, 0.35, Some(School::Shadow)),
        // Spinnenseide: black-violet chitin, acid green
        3 => s(Motif::Chitin, 0x2c2238, 0x5a3a6e, 0x9cff4a, 0.55, Some(School::Nature)),
        // Räuberzunft: blood-red cloth, dark leather, brass
        4 => s(Motif::Strap, 0x8a2a24, 0x3a2a22, 0xffc060, 0.3, None),
        // Gezeitenwacht: sea teal, pearl, coral light
        5 => s(Motif::Shell, 0x2a7080, 0xe8dcc8, 0xff8a70, 0.55, Some(School::Frost)),
        // Glutesse: blackened iron, embers in the seams
        6 => s(Motif::Forge, 0x3a3634, 0xb0562a, 0xff7a24, 0.85, Some(School::Fire)),
        // Eisherz: pale blue and silver, white crystal light
        7 => s(Motif::Ice, 0x9cc4dc, 0xe8f2ff, 0xbaf4ff, 0.75, Some(School::Frost)),
        // Schleierwacht: violet black and silver, violet runes
        8 => s(Motif::Veil, 0x46345e, 0xb4b4cc, 0xb46cff, 0.5, Some(School::Shadow)),
        // Krummzahn: ochre hide and red paint, bone
        9 => s(Motif::Tusk, 0x9a6a30, 0xb8342a, 0xffd070, 0.2, Some(School::Nature)),
        // Wurzelhain: leaf green and old gold
        10 => s(Motif::Leaf, 0x3e6a32, 0xc8a048, 0x9cff7a, 0.3, Some(School::Nature)),
        // Sonnenglas: sand gold and turquoise glass
        11 => s(Motif::Sun, 0xd2a85a, 0x2ab0b0, 0x7af8ff, 0.8, Some(School::Holy)),
        // Drachenbrut: dragon red, black and gold, fire
        12 => s(Motif::Dragon, 0x7a1e1a, 0xd8a038, 0xff8a2a, 0.75, Some(School::Fire)),
        // ---- the Splitterlande
        // Sturmschwinge: storm grey and white feathers, lightning yellow
        13 => s(Motif::Tusk, 0x5a6a86, 0xe8ecf4, 0xfff070, 0.55, Some(School::Arcane)),
        // Urzeithorn: bone and dark green scale, the volcano's ember light
        14 => s(Motif::Dragon, 0x34442a, 0xd8c8a0, 0xff9a3a, 0.45, Some(School::Fire)),
        // Sporenchitin: violet-black chitin, glowing teal spores
        15 => s(Motif::Chitin, 0x3a2a4a, 0x2a8a7a, 0x5affd0, 0.5, Some(School::Nature)),
        // Prismenglanz: pale rose crystal and silver, white-rose light
        16 => s(Motif::Ice, 0xd8b0c8, 0xf0f0ff, 0xffc8f0, 0.85, Some(School::Holy)),
        // Sternenleere: deep night blue, silver runes, starlight
        17 => s(Motif::Rune, 0x1a1a40, 0xc8c8e8, 0xa890ff, 0.7, Some(School::Arcane)),
        // Leerenfürst (the throne): black and violet, floating shards, void light
        18 => s(Motif::Veil, 0x140c20, 0x7a3ab0, 0xd070ff, 0.8, Some(School::Shadow)),
        // ---- the Dämmermark
        // Tiefenperle: deep sea blue and mother-of-pearl, turquoise light
        19 => s(Motif::Shell, 0x1a4a6a, 0xf0e8f0, 0x40f0e0, 0.7, Some(School::Frost)),
        // Titanengebein: titan bone and cold iron, the heart's ember glow
        20 => s(Motif::Bone, 0x4a4a52, 0xe0d4b8, 0xffa040, 0.6, Some(School::Fire)),
        // Mondsilber: night blue and moon silver, pale moonlight
        21 => s(Motif::Rune, 0x2a2a50, 0xd8dcf0, 0xe0e8ff, 0.85, Some(School::Arcane)),
        // Dämmerkrone (the crown): dusk violet and black gold, twilight fire
        22 => s(Motif::Dragon, 0x24183a, 0xc8a060, 0xb080ff, 0.85, Some(School::Shadow)),
        _ => None,
    }
}

/// How a piece of gear is to look, worn by someone of this class.
pub fn style_of(it: &Item, slot: Slot, class: Class) -> Style {
    let mut f = super::finish(it);
    let noun = noun(it);
    let family = family_of(noun, class);
    let found = it.ilvl.saturating_sub(3 * steps(it));
    let band = band_of(found);
    let tier = f.tier;
    let rare = match it.rarity {
        Rarity::Poor | Rarity::Common => -1,
        Rarity::Uncommon | Rarity::Rare => 0,
        Rarity::Epic | Rarity::Legendary => 1,
    };
    let orn = (band_of(it.ilvl) as i32 + rare).clamp(0, 5) as u8;
    let mut motif = motif_of_name(it, noun);
    let mut pick = hash(base_name(it)) ^ (slot as u32).wrapping_mul(0x51ed_270b);
    if let Some(s) = set_look(it.look) {
        motif = s.motif;
        f.base = hex(s.base);
        f.accent = hex(s.accent);
        f.glow = hex(s.glow);
        f.metal = s.metal;
        f.school = s.school.or(f.school);
        // (every piece of a set chooses alike)
        pick = mix(it.look as u32 * 7919 + 13);
    }
    Style { f, family, band, orn, tier, motif, set: it.look, pick }
}
