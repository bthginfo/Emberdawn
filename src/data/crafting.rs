//! Crafting: what is gathered in the wild (herbs, ore, wood, in three tiers as the land grows harder), and what is
//! made of it (potions, elixirs, food; weapons, armour and jewellery of the hero's class). The craft grows with every
//! piece made (Handwerk 0–150), and the better recipes open as it does.

use super::items::{Consumable, Slot};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Mat {
    Silverleaf,
    Firethorn,
    Frostlotus,
    Copper,
    Iron,
    Moonsilver,
    Oak,
    Pine,
    Shadowwood,
    /// from the dungeons' chests: for the finest work
    EmberCrystal,
    // ---- the Splitterlande (a fourth tier)
    Starbloom,
    Astralite,
    Ironfern,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MatKind {
    Herb,
    Ore,
    Wood,
    Crystal,
}

impl Mat {
    pub const ALL: [Mat; 13] = [
        Mat::Silverleaf,
        Mat::Firethorn,
        Mat::Frostlotus,
        Mat::Starbloom,
        Mat::Copper,
        Mat::Iron,
        Mat::Moonsilver,
        Mat::Astralite,
        Mat::Oak,
        Mat::Pine,
        Mat::Shadowwood,
        Mat::Ironfern,
        Mat::EmberCrystal,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Mat::Silverleaf => "Silberblatt",
            Mat::Firethorn => "Feuerdorn",
            Mat::Frostlotus => "Frostlotus",
            Mat::Copper => "Kupfererz",
            Mat::Iron => "Eisenerz",
            Mat::Moonsilver => "Mondsilbererz",
            Mat::Oak => "Eichenholz",
            Mat::Pine => "Kiefernholz",
            Mat::Shadowwood => "Schattenholz",
            Mat::EmberCrystal => "Glutkristall",
            Mat::Starbloom => "Sternenblüte",
            Mat::Astralite => "Astralit",
            Mat::Ironfern => "Eisenfarnholz",
        }
    }
    pub fn kind(self) -> MatKind {
        match self {
            Mat::Silverleaf | Mat::Firethorn | Mat::Frostlotus | Mat::Starbloom => MatKind::Herb,
            Mat::Copper | Mat::Iron | Mat::Moonsilver | Mat::Astralite => MatKind::Ore,
            Mat::Oak | Mat::Pine | Mat::Shadowwood | Mat::Ironfern => MatKind::Wood,
            Mat::EmberCrystal => MatKind::Crystal,
        }
    }
    /// 1 (Morgentau-Tal, Flüsterwald), 2 (Sturmküste, Aschenöde), 3 (Frostgipfel, Schattenmoor), 4 (the
    /// Splitterlande), 5 (dungeons)
    pub fn tier(self) -> u32 {
        match self {
            Mat::Silverleaf | Mat::Copper | Mat::Oak => 1,
            Mat::Firethorn | Mat::Iron | Mat::Pine => 2,
            Mat::Frostlotus | Mat::Moonsilver | Mat::Shadowwood => 3,
            Mat::Starbloom | Mat::Astralite | Mat::Ironfern => 4,
            Mat::EmberCrystal => 5,
        }
    }
    /// where it is found
    pub fn whence(self) -> &'static str {
        match self.tier() {
            1 => "Morgentau-Tal, Flüsterwald",
            2 => "Sturmküste, Aschenöde",
            3 => "Frostgipfel, Schattenmoor",
            4 => "Die Splitterlande",
            _ => "Truhen der Dungeons",
        }
    }
}

pub const MAX_SKILL: u32 = 200;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Alchemy,
    Cooking,
    Smithing,
    Jewelcraft,
}

impl Group {
    pub fn name(self) -> &'static str {
        match self {
            Group::Alchemy => "Alchemie",
            Group::Cooking => "Kochen",
            Group::Smithing => "Schmieden",
            Group::Jewelcraft => "Schmuck",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Make {
    /// potions of a kind and tier, so many
    Potion(Consumable, u32, u32),
    /// an elixir: might (more damage) or stone (less taken), how strong, so many
    Elixir(Consumable, f32, u32),
    Food(u32),
    /// a piece of gear for the hero's class: its slot, at a level and rarity of the tier (1, 2, 3)
    Gear(Slot, u32),
}

#[derive(Clone, Debug)]
pub struct Recipe {
    pub name: String,
    pub group: Group,
    /// the craft it takes
    pub skill: u32,
    pub needs: Vec<(Mat, u32)>,
    pub makes: Make,
}

impl Recipe {
    pub fn tier(&self) -> u32 {
        match self.skill {
            0..=49 => 1,
            50..=99 => 2,
            100..=149 => 3,
            _ => 4,
        }
    }
}

/// How much the craft grows for making a recipe at a skill: much while the recipe is still hard, nothing once it is
/// far below.
pub fn skill_gain(r: &Recipe, skill: u32) -> u32 {
    if skill >= MAX_SKILL {
        0
    } else if skill < r.skill + 20 {
        2
    } else if skill < r.skill + 40 {
        1
    } else {
        0
    }
}

/// The gear a tier makes: (level of the piece, its rarity's place: 0 uncommon, 1 rare, 2 epic).
pub fn gear_tier(t: u32) -> (u32, u32) {
    match t {
        1 => (11, 0),
        2 => (21, 1),
        3 => (31, 2),
        _ => (46, 2),
    }
}

fn slot_name(s: Slot) -> &'static str {
    match s {
        Slot::MainHand => "Waffe",
        Slot::OffHand => "Nebenhand",
        Slot::Head => "Kopfschutz",
        Slot::Chest => "Brustschutz",
        Slot::Legs => "Beinschutz",
        Slot::Hands => "Handschutz",
        Slot::Feet => "Stiefel",
        Slot::Shoulders => "Schulterschutz",
        Slot::Ring => "Ring",
        Slot::Neck => "Amulett",
        Slot::Trinket => "Talisman",
    }
}

/// Every recipe.
pub fn recipes() -> &'static [Recipe] {
    static R: std::sync::LazyLock<Vec<Recipe>> = std::sync::LazyLock::new(|| {
        use Mat::*;
        let mut v = Vec::new();
        let mut rec = |name: &str, group: Group, skill: u32, needs: &[(Mat, u32)], makes: Make| {
            v.push(Recipe { name: name.into(), group, skill, needs: needs.to_vec(), makes });
        };
        // ------------------------------------------------ alchemy
        rec("Heiltrank", Group::Alchemy, 0, &[(Silverleaf, 2)], Make::Potion(Consumable::HealthPotion, 1, 2));
        rec("Erfrischungstrank", Group::Alchemy, 0, &[(Silverleaf, 1), (Oak, 1)], Make::Potion(Consumable::ResourcePotion, 1, 2));
        rec("Großer Heiltrank", Group::Alchemy, 50, &[(Firethorn, 2), (Silverleaf, 1)], Make::Potion(Consumable::HealthPotion, 2, 2));
        rec("Großer Erfrischungstrank", Group::Alchemy, 50, &[(Firethorn, 1), (Pine, 1)], Make::Potion(Consumable::ResourcePotion, 2, 2));
        rec("Elixier der Wucht", Group::Alchemy, 60, &[(Firethorn, 3), (Iron, 1)], Make::Elixir(Consumable::ElixirMight, 0.08, 1));
        rec("Elixier des Steins", Group::Alchemy, 60, &[(Iron, 2), (Silverleaf, 2)], Make::Elixir(Consumable::ElixirStone, 0.08, 1));
        rec("Glutheiltrank", Group::Alchemy, 100, &[(Frostlotus, 2), (Firethorn, 1)], Make::Potion(Consumable::HealthPotion, 3, 2));
        rec("Glut-Erfrischungstrank", Group::Alchemy, 100, &[(Frostlotus, 1), (Shadowwood, 1)], Make::Potion(Consumable::ResourcePotion, 3, 2));
        rec("Großes Elixier der Wucht", Group::Alchemy, 110, &[(Frostlotus, 3), (Moonsilver, 1)], Make::Elixir(Consumable::ElixirMight, 0.12, 1));
        rec("Großes Elixier des Steins", Group::Alchemy, 110, &[(Moonsilver, 2), (Frostlotus, 1)], Make::Elixir(Consumable::ElixirStone, 0.12, 1));
        rec("Sternenheiltrank", Group::Alchemy, 150, &[(Starbloom, 2), (Frostlotus, 1)], Make::Potion(Consumable::HealthPotion, 4, 2));
        rec("Sternen-Erfrischungstrank", Group::Alchemy, 150, &[(Starbloom, 1), (Ironfern, 1)], Make::Potion(Consumable::ResourcePotion, 4, 2));
        rec("Astrales Elixier der Wucht", Group::Alchemy, 160, &[(Starbloom, 3), (Astralite, 1)], Make::Elixir(Consumable::ElixirMight, 0.16, 1));
        rec("Astrales Elixier des Steins", Group::Alchemy, 160, &[(Astralite, 2), (Starbloom, 1)], Make::Elixir(Consumable::ElixirStone, 0.16, 1));
        // ------------------------------------------------ cooking
        rec("Kräuterbrot", Group::Cooking, 0, &[(Silverleaf, 1), (Oak, 1)], Make::Food(3));
        rec("Feuerdorn-Eintopf", Group::Cooking, 50, &[(Firethorn, 1), (Pine, 1)], Make::Food(4));
        rec("Glutfestmahl", Group::Cooking, 100, &[(Frostlotus, 1), (Shadowwood, 1), (Firethorn, 1)], Make::Food(6));
        rec("Urzeitbraten", Group::Cooking, 150, &[(Starbloom, 1), (Ironfern, 2)], Make::Food(8));
        rec("Sternenfestmahl", Group::Cooking, 170, &[(Starbloom, 2), (Ironfern, 1), (Frostlotus, 1)], Make::Food(10));
        // ------------------------------------------------ smithing and jewellery, three tiers
        for (t, skill, ore, wood, herb) in [(1u32, 10u32, Copper, Oak, Silverleaf), (2, 60, Iron, Pine, Firethorn), (3, 110, Moonsilver, Shadowwood, Frostlotus), (4, 160, Astralite, Ironfern, Starbloom)] {
            let k = |n: u32| n + (t.min(3) - 1) * n / 2;
            let crystal: &[(Mat, u32)] = match t {
                3 => &[(EmberCrystal, 1)],
                4 => &[(EmberCrystal, 2)],
                _ => &[],
            };
            let tier_name = ["", "Kupfer", "Eisen", "Mondsilber", "Astralit"][t as usize];
            for (slot, ore_n, wood_n) in [
                (Slot::MainHand, 4, 3),
                (Slot::OffHand, 3, 2),
                (Slot::Head, 4, 0),
                (Slot::Chest, 6, 0),
                (Slot::Legs, 5, 0),
                (Slot::Shoulders, 4, 0),
                (Slot::Hands, 3, 0),
                (Slot::Feet, 3, 0),
            ] {
                let mut needs = vec![(ore, k(ore_n))];
                if wood_n > 0 {
                    needs.push((wood, k(wood_n)));
                }
                needs.extend_from_slice(crystal);
                rec(&format!("{} ({tier_name})", slot_name(slot)), Group::Smithing, skill, &needs, Make::Gear(slot, t));
            }
            for (slot, herb_n) in [(Slot::Ring, 2), (Slot::Neck, 3), (Slot::Trinket, 3)] {
                let mut needs = vec![(ore, k(2)), (herb, k(herb_n))];
                needs.extend_from_slice(crystal);
                rec(&format!("{} ({tier_name})", slot_name(slot)), Group::Jewelcraft, skill + 5, &needs, Make::Gear(slot, t));
            }
        }
        v.sort_by_key(|r| (r.skill, r.group as u8));
        v
    });
    &R
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tier_has_its_recipes() {
        let r = recipes();
        assert!(r.len() >= 40);
        for t in 1..=4 {
            assert!(r.iter().filter(|x| x.tier() == t).count() >= 12, "tier {t}");
        }
        // (every material is used for something)
        for m in Mat::ALL {
            assert!(r.iter().any(|x| x.needs.iter().any(|n| n.0 == m)), "{m:?} unused");
        }
    }
}
