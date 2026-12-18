//! Runen (Emberdawn 2.0): one rune laid on a skill changes how it is used: harder and slower, quicker and lighter,
//! or now and then at once again. Chosen in the spell book (X), one per skill, free to change outside a fight.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Rune {
    /// harder, but slower to come back
    Ember,
    /// quicker to come back, a little lighter
    Storm,
    /// now and then ready again at once
    Echo,
}

/// How often an Echorune brings its skill back at once.
pub const ECHO_CHANCE: f32 = 0.18;

impl Rune {
    pub const ALL: [Rune; 3] = [Rune::Ember, Rune::Storm, Rune::Echo];
    pub fn name(self) -> &'static str {
        match self {
            Rune::Ember => "Glutrune",
            Rune::Storm => "Sturmrune",
            Rune::Echo => "Echorune",
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Rune::Ember => "+40 % Schaden, aber 15 % längere Abklingzeit.",
            Rune::Storm => "30 % kürzere Abklingzeit, aber 15 % weniger Schaden.",
            Rune::Echo => "Nach jedem Einsatz 18 % Chance, dass die Fertigkeit sofort wieder bereit ist.",
        }
    }
    /// The hero's level from which it can be laid on.
    pub fn level(self) -> u32 {
        match self {
            Rune::Ember => 8,
            Rune::Storm => 14,
            Rune::Echo => 20,
        }
    }
    /// What it does to the skill's damage (added to the skill's own bonus) and to its cooldown (a factor).
    pub fn dmg_bonus(self) -> f32 {
        match self {
            Rune::Ember => 0.40,
            Rune::Storm => -0.15,
            Rune::Echo => 0.0,
        }
    }
    pub fn cd_mult(self) -> f32 {
        match self {
            Rune::Ember => 1.15,
            Rune::Storm => 0.7,
            Rune::Echo => 1.0,
        }
    }
    /// The next rune in the spell book's turn for a hero of this level: none, then each one open to them, then none.
    pub fn next(cur: Option<Rune>, level: u32) -> Option<Rune> {
        let open: Vec<Rune> = Rune::ALL.iter().copied().filter(|r| r.level() <= level).collect();
        match cur {
            None => open.first().copied(),
            Some(r) => open.iter().position(|x| *x == r).and_then(|i| open.get(i + 1).copied()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runes_turn_through_those_open_and_back_to_none() {
        assert_eq!(Rune::next(None, 1), None);
        assert_eq!(Rune::next(None, 8), Some(Rune::Ember));
        assert_eq!(Rune::next(Some(Rune::Ember), 8), None);
        assert_eq!(Rune::next(Some(Rune::Ember), 20), Some(Rune::Storm));
        assert_eq!(Rune::next(Some(Rune::Storm), 20), Some(Rune::Echo));
        assert_eq!(Rune::next(Some(Rune::Echo), 20), None);
        for r in Rune::ALL {
            assert!(r.cd_mult() > 0.5 && r.dmg_bonus() > -0.5 && !r.text().is_empty());
        }
    }

    #[test]
    fn no_rune_outweighs_the_others_over_time() {
        // (damage over time against the bare skill: harder, quicker or now and then again)
        let worth = |r: Rune| {
            let echo = if r == Rune::Echo { 1.0 / (1.0 - ECHO_CHANCE) } else { 1.0 };
            (1.0 + r.dmg_bonus()) / r.cd_mult() * echo
        };
        let w: Vec<f32> = Rune::ALL.iter().map(|r| worth(*r)).collect();
        let (lo, hi) = (w.iter().cloned().fold(f32::MAX, f32::min), w.iter().cloned().fold(0.0, f32::max));
        assert!(lo > 1.15 && hi - lo < 0.03, "{w:?}");
    }
}
