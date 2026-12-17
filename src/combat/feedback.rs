//! How a blow feels: a critical strike lands with a larger burst and a small jolt; a foe the hero fells gives up its
//! light in rising sparks of its school (more of them, and a flash, for elites and masters); healing rises about the
//! healed in soft motes.

use super::{DamageDone, Died, DmgKind, Pet, Player, Unit};
use crate::combat::ai::Enemy;
use crate::data::{Rank, School};
use crate::util::Rng;
use crate::vfx::{self, LightBudget, Shake, VfxAssets};
use bevy::prelude::*;

#[allow(clippy::too_many_arguments)]
pub fn hit_feedback(
    mut commands: Commands,
    mut done: MessageReader<DamageDone>,
    mut died: MessageReader<Died>,
    vfxa: Res<VfxAssets>,
    mut shake: ResMut<Shake>,
    mut budget: ResMut<LightBudget>,
    mut rng: ResMut<Rng>,
    hero: Query<Entity, Or<(With<Player>, With<super::PlayerTwo>)>>,
    pets: Query<Entity, With<Pet>>,
    units: Query<(&Transform, &Unit)>,
    foes: Query<&Enemy>,
) {
    // (either hero's, in a game for two)
    let ours = |e: Option<Entity>| e.is_some_and(|e| hero.contains(e) || pets.contains(e));
    let mut crits = 0;
    let mut motes = 0;
    for d in done.read() {
        let Ok((tf, u)) = units.get(d.dst) else { continue };
        let at = tf.translation + Vec3::Y * (u.height * 0.6).max(0.8);
        match d.kind {
            DmgKind::Heal if d.amount > 1.0 && !d.quiet && motes < 6 => {
                motes += 1;
                for _ in 0..4 {
                    let o = rng.in_circle(0.7);
                    vfx::particle(&mut commands, &vfxa, tf.translation + Vec3::new(o.x, 0.3 + rng.f() * 0.8, o.y), Vec3::new(0.0, 1.4 + rng.f(), 0.0), School::Holy, 1.1, 0.5, -0.4, false);
                }
            }
            DmgKind::Heal => {}
            _ if d.crit && d.amount > 0.0 && ours(d.src) && crits < 3 => {
                crits += 1;
                vfx::impact(&mut commands, &vfxa, at, d.school, 1.55);
                shake.add(0.07);
            }
            _ => {}
        }
    }
    for d in died.read() {
        if !ours(d.killer) {
            continue;
        }
        let (Ok((tf, u)), Ok(en)) = (units.get(d.entity), foes.get(d.entity)) else { continue };
        let school = crate::data::enemies::def(en.id).school;
        let school = if school == School::Physical { School::Holy } else { school };
        let big = matches!(u.rank, Rank::Elite | Rank::Rare | Rank::Boss);
        let n = if big { 18 } else { 7 };
        for _ in 0..n {
            let o = rng.in_circle(u.radius.max(0.5));
            let v = Vec3::new(o.x * 0.6, 2.2 + rng.f() * 2.0, o.y * 0.6);
            vfx::particle(&mut commands, &vfxa, tf.translation + Vec3::new(o.x, 0.4 + rng.f() * u.height * 0.6, o.y), v, school, 1.4 + rng.f() * 0.6, if big { 0.8 } else { 0.55 }, -0.6, rng.f() < 0.35);
        }
        if big {
            vfx::aoe_burst(&mut commands, &vfxa, tf.translation, 3.5, school, 1.2);
            vfx::flash(&mut commands, tf.translation + Vec3::Y * 2.0, school, 400_000.0, 14.0, &mut budget);
            shake.add(if u.rank == Rank::Boss { 0.45 } else { 0.2 });
        }
    }
}
