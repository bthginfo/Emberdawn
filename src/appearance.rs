//! How someone looks, beyond what they wear: the tone of their skin, the colour and cut of their hair, a beard, the
//! colour of their plain clothes and how tall they stand. Every hero chooses theirs when they are made (and a hero
//! from before is given one of their own, read from their name); every townsperson, quest giver and companion has
//! one of their own too, always the same for the same person.
//!
//! Skin and hair are the figures' own (KayKit's adventurers paint their skin, hair and eyes from three fields of one
//! palette), recoloured as they are painted (see `actor.wesl`); the cuts of hair and the beards are painted pieces
//! fixed to the head (see `gear.rs`).

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Appearance {
    pub skin: u8,
    pub hair_col: u8,
    pub hair: u8,
    pub beard: u8,
    pub cloth: u8,
    pub size: u8,
}

/// Skin tones (the lightest point of the skin; its shading is kept).
pub const SKINS: &[(&str, u32)] = &[
    ("Hell", 0xf8ccab),
    ("Blass", 0xf6d4bc),
    ("Rosig", 0xfcc0a8),
    ("Sonnengebräunt", 0xe4ad84),
    ("Oliv", 0xcfa178),
    ("Bronze", 0xb07a52),
    ("Braun", 0x8e5c3c),
    ("Dunkelbraun", 0x65402c),
];

/// Hair colours (the light end of a strand; it darkens toward its root).
pub const HAIR_COLS: &[(&str, u32)] = &[
    ("Schwarz", 0x3c3638),
    ("Dunkelbraun", 0x5e3e2a),
    ("Braun", 0x8a5a38),
    ("Kastanie", 0xa24a2a),
    ("Feuerrot", 0xc8542a),
    ("Kupferblond", 0xd08a4c),
    ("Blond", 0xe8c88c),
    ("Weißblond", 0xf2e6c8),
    ("Grau", 0xa8a6a4),
    ("Silberweiß", 0xe8e8ec),
    ("Nachtblau", 0x2c3c6c),
    ("Violett", 0x6c3c8c),
];

/// The cuts of hair added to the figure's own.
pub const HAIRS: &[&str] = &["Eigene", "Pferdeschwanz", "Dutt", "Zwei Zöpfe", "Lange Mähne", "Irokesenkamm", "Haarknoten"];

pub const BEARDS: &[&str] = &["Kein Bart", "Kinnbart", "Schnurrbart", "Vollbart", "Langer Bart"];

/// The colour of plain clothes (and of the trim of a cape): none keeps the figure's own.
pub const CLOTHS: &[(&str, Option<u32>)] = &[
    ("Eigene Farben", None),
    ("Weinrot", Some(0x8c2a2e)),
    ("Waldgrün", Some(0x2e6a34)),
    ("Königsblau", Some(0x2c4c9c)),
    ("Ocker", Some(0xb8862c)),
    ("Violett", Some(0x5c2e7c)),
    ("Nachtschwarz", Some(0x26222c)),
    ("Leinen", Some(0xd8ccb0)),
    ("Türkis", Some(0x24847c)),
    ("Rostbraun", Some(0x8a4a26)),
];

pub const SIZES: &[(&str, f32)] = &[("Zierlich", 0.93), ("Mittel", 1.0), ("Stattlich", 1.07)];

/// The builder's rows: what each is called and how many choices it has.
pub const ROWS: &[(&str, usize)] = &[
    ("Haut", SKINS.len()),
    ("Haarfarbe", HAIR_COLS.len()),
    ("Frisur", HAIRS.len()),
    ("Bart", BEARDS.len()),
    ("Kleidung", CLOTHS.len()),
    ("Statur", SIZES.len()),
];

fn lin(c: u32) -> LinearRgba {
    Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8).to_linear()
}

impl Appearance {
    /// One of their own for whoever this seed names (always the same for the same seed): mostly natural colours,
    /// now and then a bold one; a beard for some.
    pub fn from_seed(seed: u64) -> Self {
        // (splitmix64: neighbouring seeds give unrelated looks)
        let mut s = seed;
        let mut next = |n: usize| -> usize {
            s = s.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = s;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^= z >> 31;
            (z % n as u64) as usize
        };
        let hair_col = if next(10) == 0 { 8 + next(4) } else { next(8) };
        Appearance {
            skin: next(SKINS.len()) as u8,
            hair_col: hair_col as u8,
            hair: if next(3) == 0 { 0 } else { 1 + next(HAIRS.len() - 1) } as u8,
            beard: if next(5) < 2 { 1 + next(BEARDS.len() - 1) } else { 0 } as u8,
            cloth: (1 + next(CLOTHS.len() - 1)) as u8,
            size: next(SIZES.len()) as u8,
        }
    }

    /// A hero made before heroes chose their looks: one of their own, from their name.
    pub fn of_name(name: &str, class: crate::data::Class) -> Self {
        let h = name.bytes().fold(1469598103934665603u64, |a, b| (a ^ b as u64).wrapping_mul(1099511628211));
        Self::from_seed(h ^ (class as u64) << 7)
    }

    pub fn get(&self, row: usize) -> usize {
        [self.skin, self.hair_col, self.hair, self.beard, self.cloth, self.size][row] as usize
    }
    pub fn set(&mut self, row: usize, v: usize) {
        let v = (v % ROWS[row].1) as u8;
        match row {
            0 => self.skin = v,
            1 => self.hair_col = v,
            2 => self.hair = v,
            3 => self.beard = v,
            4 => self.cloth = v,
            _ => self.size = v,
        }
    }
    /// The name of the choice in a row.
    pub fn label(&self, row: usize) -> &'static str {
        let i = self.get(row);
        match row {
            0 => SKINS[i].0,
            1 => HAIR_COLS[i].0,
            2 => HAIRS[i],
            3 => BEARDS[i],
            4 => CLOTHS[i].0,
            _ => SIZES[i].0,
        }
    }
    /// The colour shown beside a row's choice (none for the cuts).
    pub fn swatch(&self, row: usize) -> Option<Color> {
        let i = self.get(row);
        let s = |c: u32| Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8);
        match row {
            0 => Some(s(SKINS[i].1)),
            1 => Some(s(HAIR_COLS[i].1)),
            4 => CLOTHS[i].1.map(s),
            _ => None,
        }
    }

    pub fn skin_tone(&self) -> LinearRgba {
        lin(SKINS[self.skin as usize % SKINS.len()].1)
    }
    pub fn hair_color(&self) -> LinearRgba {
        lin(HAIR_COLS[self.hair_col as usize % HAIR_COLS.len()].1)
    }
    pub fn cloth_color(&self) -> Option<LinearRgba> {
        CLOTHS[self.cloth as usize % CLOTHS.len()].1.map(lin)
    }
    pub fn scale(&self) -> f32 {
        SIZES[self.size as usize % SIZES.len()].1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Seeds give everyone a look in range, and many different ones.
    #[test]
    fn looks_from_seeds_vary() {
        let mut seen = std::collections::HashSet::new();
        for s in 0..200u64 {
            let a = Appearance::from_seed(s * 7919);
            for (row, (_, n)) in ROWS.iter().enumerate() {
                assert!(a.get(row) < *n);
            }
            seen.insert((a.skin, a.hair_col, a.hair, a.beard));
        }
        assert!(seen.len() > 150, "only {} different looks", seen.len());
    }
}
