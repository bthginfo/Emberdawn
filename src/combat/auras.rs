//! Buffs and debuffs.

use super::{CombatSet, DamageMsg, DmgKind, Unit};
use crate::data::abilities::Glyph;
use crate::data::School;
use crate::states::{sim_running, AppState};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AuraKind {
    /// movement slow (0.4 = 40% slower)
    Slow(f32),
    Root,
    Stun,
    /// damage per tick
    Dot(f32),
    /// heal per tick
    Hot(f32),
    /// absorb remaining
    Shield(f32),
    /// multiply damage taken
    DamageTaken(f32),
    /// multiply damage done
    DamageDone(f32),
    /// +haste percent
    Haste(f32),
    /// movement speed multiplier
    Speed(f32),
    Polymorph,
    /// +x crit percent (Nachtfall)
    Crit(f32),
    /// generic marker (Ember Wrath, Wild Storm, Well Fed, Weakened ...)
    Marker,
}

#[derive(Clone, Debug)]
pub struct Aura {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: AuraKind,
    pub remaining: f32,
    pub duration: f32,
    pub interval: f32,
    pub tick: f32,
    pub src: Option<Entity>,
    pub school: School,
    pub glyph: Glyph,
    pub beneficial: bool,
}

impl Aura {
    pub fn new(id: &'static str, name: &'static str, kind: AuraKind, duration: f32, school: School, glyph: Glyph, beneficial: bool) -> Self {
        Self { id, name, kind, remaining: duration, duration, interval: 1.0, tick: 0.0, src: None, school, glyph, beneficial }
    }
    pub fn from(mut self, src: Entity) -> Self {
        self.src = Some(src);
        self
    }
    pub fn every(mut self, interval: f32) -> Self {
        self.interval = interval;
        self
    }
}

#[derive(Component, Default, Clone)]
pub struct Auras(pub Vec<Aura>);

impl Auras {
    /// Add or refresh (same id + same source replaces).
    pub fn apply(&mut self, a: Aura) {
        if let Some(existing) = self.0.iter_mut().find(|x| x.id == a.id && x.src == a.src) {
            *existing = a;
        } else {
            self.0.push(a);
        }
    }
    pub fn has(&self, id: &str) -> bool {
        self.0.iter().any(|a| a.id == id)
    }
    pub fn remove(&mut self, id: &str) {
        self.0.retain(|a| a.id != id);
    }
    pub fn rooted(&self) -> bool {
        self.0.iter().any(|a| matches!(a.kind, AuraKind::Root | AuraKind::Stun | AuraKind::Polymorph))
    }
    pub fn stunned(&self) -> bool {
        self.0.iter().any(|a| matches!(a.kind, AuraKind::Stun | AuraKind::Polymorph))
    }
    pub fn polymorphed(&self) -> bool {
        self.0.iter().any(|a| matches!(a.kind, AuraKind::Polymorph))
    }
    pub fn speed_mult(&self) -> f32 {
        let mut m = 1.0;
        let mut slow: f32 = 0.0;
        for a in &self.0 {
            match a.kind {
                AuraKind::Slow(s) => slow = slow.max(s),
                AuraKind::Speed(s) => m *= s,
                _ => {}
            }
        }
        if self.has("ember_wrath") {
            slow = 0.0;
        }
        m * (1.0 - slow)
    }
    pub fn dmg_mult(&self) -> f32 {
        self.0.iter().fold(1.0, |acc, a| if let AuraKind::DamageDone(m) = a.kind { acc * m } else { acc })
    }
    pub fn taken_mult(&self) -> f32 {
        self.0.iter().fold(1.0, |acc, a| if let AuraKind::DamageTaken(m) = a.kind { acc * m } else { acc })
    }
    pub fn haste(&self) -> f32 {
        self.0.iter().fold(0.0, |acc, a| if let AuraKind::Haste(h) = a.kind { acc + h } else { acc })
    }
    pub fn crit(&self) -> f32 {
        self.0.iter().fold(0.0, |acc, a| if let AuraKind::Crit(c) = a.kind { acc + c } else { acc })
    }
    pub fn shield(&self) -> f32 {
        self.0.iter().fold(0.0, |acc, a| if let AuraKind::Shield(s) = a.kind { acc + s } else { acc })
    }
}

fn tick_auras(time: Res<Time>, mut q: Query<(Entity, &mut Auras, &Unit)>, mut dmg: MessageWriter<DamageMsg>) {
    let dt = time.delta_secs();
    for (e, mut auras, unit) in &mut q {
        if unit.dead {
            if !auras.0.is_empty() {
                auras.0.clear();
            }
            continue;
        }
        for a in auras.0.iter_mut() {
            a.remaining -= dt;
            match a.kind {
                AuraKind::Dot(per) | AuraKind::Hot(per) => {
                    a.tick += dt;
                    while a.tick >= a.interval {
                        a.tick -= a.interval;
                        let heal = matches!(a.kind, AuraKind::Hot(_));
                        dmg.write(DamageMsg {
                            src: a.src,
                            dst: e,
                            amount: per,
                            school: a.school,
                            kind: if heal { DmgKind::Heal } else { DmgKind::Periodic },
                            crit: false,
                            quiet: false,
                        });
                    }
                }
                _ => {}
            }
        }
        auras.0.retain(|a| a.remaining > 0.0);
    }
}

pub struct AurasPlugin;

impl Plugin for AurasPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            tick_auras.in_set(CombatSet::Act).run_if(in_state(AppState::Playing).and_then(sim_running)),
        );
    }
}
