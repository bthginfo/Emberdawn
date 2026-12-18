//! Glutkräfte at work (Emberdawn): what the powers of the legendary pieces do on a blow and on a kill. The rest of
//! them sit where their numbers are made: Elitejäger and Glutpanzer in `combat::apply_damage`, Aschenwanderer in
//! the hero's stats, Kugelsammler at the red orbs.

use crate::combat::abilities::Caster;
use crate::combat::ai::Enemy;
use crate::combat::{DamageDone, DamageMsg, Died, DmgKind, Player, PlayerTwo, Stats, Unit};
use crate::data::powers::{has, Power};
use crate::data::{Rank, School};
use crate::states::{sim_running, AppState};
use crate::util::Rng;
use crate::vfx::{self, VfxAssets};
use bevy::prelude::*;

/// What a hero's blow sets off: embers bursting about a foe struck hard (Funkenschlag), and now and then lightning
/// jumping on to the foes beside it (Kettenfunke). Their own damage is quiet, and sets off nothing more.
#[allow(clippy::too_many_arguments)]
fn on_blows(
    mut commands: Commands,
    mut done: MessageReader<DamageDone>,
    heroes: Query<&Stats, Or<(With<Player>, With<PlayerTwo>)>>,
    foes: Query<(Entity, &GlobalTransform, &Unit), With<Enemy>>,
    mut out: MessageWriter<DamageMsg>,
    mut rng: ResMut<Rng>,
    vfxa: Res<VfxAssets>,
    time: Res<Time>,
    mut last_burst: Local<Vec<(Entity, f64)>>,
) {
    let now = time.elapsed_secs_f64();
    for d in done.read() {
        if d.quiet || d.amount <= 0.0 || matches!(d.kind, DmgKind::Heal | DmgKind::Periodic) {
            continue;
        }
        let Some(src) = d.src else { continue };
        let Ok(st) = heroes.get(src) else { continue };
        if st.powers == 0 {
            continue;
        }
        let Ok((_, at, struck)) = foes.get(d.dst) else { continue };
        let at = at.translation();
        // (the blow without the hunter's share against the strong: each spark takes its own again where it lands)
        let base = if struck.rank >= crate::data::Rank::Elite && has(st.powers, Power::EliteHunter) { d.amount / 1.3 } else { d.amount };
        let near = |r: f32| -> Vec<(Entity, f32)> {
            let mut v: Vec<(Entity, f32)> = foes
                .iter()
                .filter(|(e, t, u)| *e != d.dst && !u.dead && t.translation().distance(at) < r)
                .map(|(e, t, _)| (e, t.translation().distance(at)))
                .collect();
            v.sort_by(|a, b| a.1.total_cmp(&b.1));
            v
        };
        // (a burst at most every 0.4 s per hero: a flurry of crits is not a carpet of them)
        let ready = last_burst.iter().find(|(e, _)| *e == src).is_none_or(|(_, t)| now - t > 0.4);
        if d.crit && ready && has(st.powers, Power::Sparkburst) {
            last_burst.retain(|(e, _)| *e != src);
            last_burst.push((src, now));
            for (e, _) in near(3.0).into_iter().take(6) {
                out.write(DamageMsg { src: Some(src), dst: e, amount: base * 0.35, school: School::Fire, kind: DmgKind::Direct, crit: false, quiet: true });
            }
            vfx::aoe_burst(&mut commands, &vfxa, at, 3.0, School::Fire, 0.7);
        }
        if has(st.powers, Power::ChainSpark) && rng.chance(0.2) {
            let hit = near(3.5);
            for (e, _) in hit.iter().take(2) {
                out.write(DamageMsg { src: Some(src), dst: *e, amount: base * 0.4, school: School::Nature, kind: DmgKind::Direct, crit: false, quiet: true });
            }
            if !hit.is_empty() {
                vfx::aoe_burst(&mut commands, &vfxa, at, 1.6, School::Nature, 0.5);
            }
        }
    }
}

/// What a hero's kill gives back: life (Seelenzehrer), fury, mana or focus (Zornquell), and when one of the strong
/// falls, cooler skills (Elitejäger).
fn on_kills(mut died: MessageReader<Died>, mut units: Query<(&mut Unit, &Stats, Option<&mut Caster>)>, heroes: Query<(), Or<(With<Player>, With<PlayerTwo>)>>) {
    for d in died.read() {
        let Some(k) = d.killer.filter(|k| heroes.contains(*k)) else { continue };
        let strong = units.get(d.entity).map(|(u, _, _)| u.rank >= Rank::Elite).unwrap_or(false);
        let Ok((mut u, st, caster)) = units.get_mut(k) else { continue };
        if u.dead || st.powers == 0 {
            continue;
        }
        if has(st.powers, Power::SoulEater) {
            u.hp = (u.hp + u.max_hp * 0.03).min(u.max_hp);
        }
        if has(st.powers, Power::WrathWell) {
            // (6 fury, or 4 % of a deep pool of mana or focus, whichever is more)
            u.res = (u.res + (u.max_res * 0.04).max(6.0)).min(u.max_res);
        }
        if strong && has(st.powers, Power::EliteHunter) {
            if let Some(mut c) = caster {
                for v in c.cooldowns.values_mut() {
                    *v = (*v - 2.0).max(0.0);
                }
            }
        }
    }
}

pub struct GlutPlugin;

impl Plugin for GlutPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (on_blows, on_kills).in_set(crate::combat::CombatSet::React).run_if(in_state(AppState::Playing).and_then(sim_running)));
    }
}
