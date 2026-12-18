//! Kopfgelder (Emberdawn 2.0): three tasks a day at every guild, the same for the whole day, drawn from the day and
//! the hero's level. Each one done is paid at a guild; all three done bring a veiled legendary piece besides.

use crate::data::dungeons::{DungeonId, DUNGEONS};
use crate::util::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Bounty {
    /// clear this hall (any difficulty, any depth)
    Clear(DungeonId),
    /// go down to this depth in any hall (and clear it)
    Depth(u32),
    /// slay this many elites, champions or rare masters in the halls
    Elites(u32),
}

impl Bounty {
    pub fn text(self) -> String {
        match self {
            Bounty::Clear(id) => {
                // (the hall's article small inside the sentence: „Bezwingt die Glutschmiede“)
                let name = crate::data::dungeons::def(id).name;
                let name = ["Die ", "Der ", "Das ", "Den "].iter().find(|a| name.starts_with(**a)).map(|a| format!("{}{}", a.to_lowercase(), &name[a.len()..])).unwrap_or(name.to_string());
                format!("Bezwingt {name}")
            }
            Bounty::Depth(n) => format!("Räumt Tiefe {n} eines beliebigen Dungeons"),
            Bounty::Elites(n) => format!("Besiegt {n} Elite- oder Champion-Gegner in Dungeons"),
        }
    }
    /// How far a count must go for it to be done (1 for a clear or a depth).
    pub fn goal(self) -> u32 {
        match self {
            Bounty::Elites(n) => n,
            _ => 1,
        }
    }
}

/// What a single bounty pays, in marks (a piece of gear of rare or better comes with it).
pub const BOUNTY_MARKS: u32 = 15;

/// The day's three bounties for a hero of this level: a hall that suits them, a depth, and elites.
pub fn of_day(day: u64, level: u32) -> [Bounty; 3] {
    let mut rng = Rng::new(day.wrapping_mul(0x9E37_79B9) ^ 0xB0_0B7E);
    // (a hall of the hero's own levels, of those raised from plans; else the first one)
    let fits: Vec<DungeonId> = DUNGEONS
        .iter()
        .filter(|d| !d.id.is_raid() && d.levels.0 <= level + 2 && d.levels.1 + 6 >= level)
        .map(|d| d.id)
        .collect();
    let hall = if fits.is_empty() { DungeonId::WolfDen } else { *rng.pick(&fits) };
    let depth = 2 + (rng.next_u32() % 2) + (level / 25).min(3);
    let elites = 8 + 2 * (rng.next_u32() % 4);
    [Bounty::Clear(hall), Bounty::Depth(depth), Bounty::Elites(elites)]
}

/// A hero's bounties as they stand: the day they are of, how far each has come, and which are paid.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BountyLog {
    pub day: u64,
    /// the hero's level when the day's bounties were drawn (they stay the same all day, however the hero grows)
    pub level: u32,
    pub progress: [u32; 3],
    pub paid: [bool; 3],
    /// the veiled legendary piece for all three, given
    pub crowned: bool,
}

impl BountyLog {
    /// Begun anew on a new day.
    pub fn fresh(&mut self, day: u64, level: u32) {
        if self.day != day || self.level == 0 {
            *self = BountyLog { day, level: level.max(1), ..Default::default() };
        }
    }
    /// The day's three.
    pub fn list(&self) -> [Bounty; 3] {
        of_day(self.day, self.level.max(1))
    }
    pub fn done(&self, i: usize) -> bool {
        self.progress[i] >= self.list()[i].goal()
    }
    /// Count something done towards the day's bounties (how much for each, by `by`); the ones just finished.
    pub fn note(&mut self, day: u64, level: u32, by: impl Fn(Bounty) -> u32) -> Vec<Bounty> {
        self.fresh(day, level);
        let list = self.list();
        let mut finished = Vec::new();
        for (i, b) in list.iter().enumerate() {
            if self.progress[i] >= b.goal() {
                continue;
            }
            self.progress[i] = (self.progress[i] + by(*b)).min(b.goal());
            if self.progress[i] >= b.goal() {
                finished.push(*b);
            }
        }
        finished
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_has_the_same_three_bounties_and_they_can_be_done() {
        for day in 20_000..20_040u64 {
            for level in [1, 10, 25, 40, 60] {
                let a = of_day(day, level);
                assert_eq!(a, of_day(day, level));
                assert!(matches!(a[0], Bounty::Clear(_)) && matches!(a[1], Bounty::Depth(_)) && matches!(a[2], Bounty::Elites(_)));
                for b in a {
                    assert!(b.goal() >= 1 && b.goal() <= 20, "{b:?}");
                    assert!(!b.text().is_empty());
                }
            }
        }
    }

    #[test]
    fn bounties_count_up_once_and_start_anew_the_next_day() {
        let mut log = BountyLog::default();
        let done = log.note(20_000, 10, |b| matches!(b, Bounty::Elites(_)) as u32 * 30);
        assert_eq!(done.len(), 1);
        assert!(log.done(2) && !log.done(0));
        // (already done: not finished a second time)
        assert!(log.note(20_000, 12, |_| 0).is_empty());
        assert!(log.note(20_000, 12, |b| matches!(b, Bounty::Elites(_)) as u32).is_empty());
        // (the level a day was drawn at holds all day)
        assert_eq!(log.level, 10);
        log.note(20_001, 12, |_| 0);
        assert_eq!((log.day, log.level, log.progress), (20_001, 12, [0, 0, 0]));
    }
}
