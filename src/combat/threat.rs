//! Threat: whom an enemy goes for. Every blow against it, and every heal given to those it fights, makes threat for
//! whoever dealt or gave it; the enemy turns to whoever has made the most (and only when someone has made clearly
//! more than whom it fights now, so that it does not dither). A tank makes more of it with every blow and can taunt:
//! the enemy turns to them at once and is held for a few seconds.

use super::{DamageDone, DmgKind, Unit};
use bevy::prelude::*;

#[derive(Component, Default, Clone, Debug)]
pub struct Threat {
    pub list: Vec<(Entity, f32)>,
    /// taunted by: held to them for the seconds left
    pub taunt: Option<(Entity, f32)>,
}

impl Threat {
    pub fn add(&mut self, e: Entity, amount: f32) {
        if let Some(x) = self.list.iter_mut().find(|x| x.0 == e) {
            x.1 += amount;
        } else {
            self.list.push((e, amount));
        }
    }
    pub fn of(&self, e: Entity) -> f32 {
        self.list.iter().find(|x| x.0 == e).map(|x| x.1).unwrap_or(0.0)
    }
    pub fn top(&self) -> f32 {
        self.list.iter().map(|x| x.1).fold(0.0, f32::max)
    }
    /// Taunt: the taunter is put above everyone else, and holds the enemy for `secs`.
    pub fn taunt(&mut self, e: Entity, secs: f32) {
        let top = self.top();
        let have = self.of(e);
        self.add(e, (top * 1.1 + 10.0 - have).max(0.0));
        self.taunt = Some((e, secs));
    }
    pub fn clear(&mut self) {
        self.list.clear();
        self.taunt = None;
    }
    /// Whom to fight: the taunter while held; else whoever has made the most threat, among those `valid` says can be
    /// fought (and where they are), unless the one fought now still has nearly as much.
    pub fn pick(&self, current: Option<Entity>, valid: impl Fn(Entity) -> Option<Vec3>) -> Option<(Entity, Vec3)> {
        if let Some((t, left)) = self.taunt {
            if left > 0.0 {
                if let Some(p) = valid(t) {
                    return Some((t, p));
                }
            }
        }
        let cur = current.and_then(|t| valid(t).map(|p| (t, p)));
        let cur_thr = cur.map(|c| self.of(c.0)).unwrap_or(-1.0);
        let best = self
            .list
            .iter()
            .filter_map(|(t, v)| valid(*t).map(|p| (*t, p, *v)))
            .max_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal));
        match (cur, best) {
            (Some(_), Some(b)) if b.2 > cur_thr * 1.1 + 1.0 => Some((b.0, b.1)),
            (Some(c), _) => Some(c),
            (None, Some(b)) => Some((b.0, b.1)),
            (None, None) => None,
        }
    }
}

/// How much threat a unit's blows make: more for a tank, less for a pet.
#[derive(Component, Clone, Copy, Debug)]
pub struct ThreatMod(pub f32);

/// Damage makes threat for whoever dealt it; heals make threat (less) with every enemy that fights the healed.
pub fn threat_from_damage(mut done: MessageReader<DamageDone>, mut enemies: Query<&mut Threat>, mods: Query<&ThreatMod>, units: Query<&Unit>) {
    for d in done.read() {
        let Some(src) = d.src else { continue };
        if src == d.dst {
            continue;
        }
        let m = mods.get(src).map(|m| m.0).unwrap_or(1.0);
        if d.kind == DmgKind::Heal {
            if d.amount <= 0.0 {
                continue;
            }
            // (a heal is shared out among the enemies that fight whom it healed)
            let n = enemies.iter().filter(|t| t.of(d.dst) > 0.0).count();
            if n == 0 {
                continue;
            }
            let each = d.amount * 0.45 * m / n as f32;
            for mut t in &mut enemies {
                if t.of(d.dst) > 0.0 {
                    t.add(src, each);
                }
            }
            continue;
        }
        if units.get(d.dst).is_ok_and(|u| u.dead) {
            continue;
        }
        if let Ok(mut t) = enemies.get_mut(d.dst) {
            t.add(src, (d.amount + d.absorbed) * m);
        }
    }
}

/// Taunts run out.
pub fn threat_tick(time: Res<Time>, mut q: Query<&mut Threat>) {
    let dt = time.delta_secs();
    for mut t in &mut q {
        if let Some((_, left)) = t.taunt.as_mut() {
            *left -= dt;
            if *left <= 0.0 {
                t.taunt = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_by_threat_with_a_margin() {
        let a = Entity::from_raw_u32(1).unwrap();
        let b = Entity::from_raw_u32(2).unwrap();
        let mut t = Threat::default();
        t.add(a, 100.0);
        t.add(b, 105.0);
        let at = |_: Entity| Some(Vec3::ZERO);
        // (b is not clearly ahead: a is held)
        assert_eq!(t.pick(Some(a), at).map(|x| x.0), Some(a));
        t.add(b, 20.0);
        assert_eq!(t.pick(Some(a), at).map(|x| x.0), Some(b));
        // a taunt takes it back at once
        t.taunt(a, 3.0);
        assert_eq!(t.pick(Some(b), at).map(|x| x.0), Some(a));
        assert!(t.of(a) > t.of(b));
        // whom it cannot reach is passed over
        t.taunt = None;
        assert_eq!(t.pick(Some(b), |e| (e == b).then_some(Vec3::ZERO)).map(|x| x.0), Some(b));
    }
}
