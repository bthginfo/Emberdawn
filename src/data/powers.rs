//! Glutkräfte (Emberdawn): the one power a legendary piece carries beside its rolled values. Each changes how the
//! hero fights, not only how hard; a hero wears as many as they have legendary pieces on.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Power {
    /// a critical blow bursts in embers about the foe struck
    Sparkburst,
    /// each kill gives back a little life
    SoulEater,
    /// each kill gives back fury, mana or focus
    WrathWell,
    /// below a third of life, the blows taken are softened
    EmberMail,
    /// now and then a blow jumps on as lightning to the foes about
    ChainSpark,
    /// far harder against the strong, and their deaths cool the hero's skills
    EliteHunter,
    /// quicker on foot
    AshWalker,
    /// the red orbs heal twice as much, and give fury, mana or focus
    OrbGatherer,
}

impl Power {
    pub const ALL: [Power; 8] = [
        Power::Sparkburst,
        Power::SoulEater,
        Power::WrathWell,
        Power::EmberMail,
        Power::ChainSpark,
        Power::EliteHunter,
        Power::AshWalker,
        Power::OrbGatherer,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Power::Sparkburst => "Funkenschlag",
            Power::SoulEater => "Seelenzehrer",
            Power::WrathWell => "Zornquell",
            Power::EmberMail => "Glutpanzer",
            Power::ChainSpark => "Kettenfunke",
            Power::EliteHunter => "Elitejäger",
            Power::AshWalker => "Aschenwanderer",
            Power::OrbGatherer => "Kugelsammler",
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Power::Sparkburst => "Kritische Treffer lassen Glut um das Ziel bersten (35 % des Treffers an allen Gegnern im Umkreis von 3 m).",
            Power::SoulEater => "Jeder besiegte Gegner heilt Euch um 3 % Eures Lebens.",
            Power::WrathWell => "Jeder besiegte Gegner gibt Euch 6 Wut, Mana oder Fokus zurück.",
            Power::EmberMail => "Unter 35 % Leben erleidet Ihr 25 % weniger Schaden.",
            Power::ChainSpark => "Treffer springen mit 20 % Chance als Blitz auf Gegner im Umkreis von 3,5 m über (40 % des Treffers).",
            Power::EliteHunter => "+30 % Schaden gegen Elite, Champions und Bosse; stirbt einer, kühlen Eure Fertigkeiten 2 s ab.",
            Power::AshWalker => "+15 % Laufgeschwindigkeit.",
            Power::OrbGatherer => "Gesundheitskugeln heilen doppelt so viel und geben 10 Wut, Mana oder Fokus.",
        }
    }
    /// Its place in a set of powers (a bit of `Stats::powers`).
    pub fn bit(self) -> u32 {
        1 << (self as u32)
    }
}

/// Whether a set of powers (`Stats::powers`) holds this one.
pub fn has(set: u32, p: Power) -> bool {
    set & p.bit() != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_power_has_its_own_bit_and_words() {
        let mut seen = 0u32;
        for p in Power::ALL {
            assert_eq!(seen & p.bit(), 0, "{:?} shares a bit", p);
            seen |= p.bit();
            assert!(!p.name().is_empty() && p.text().len() > 20);
            assert!(has(seen, p));
        }
    }
}
