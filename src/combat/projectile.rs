//! Projectiles (homing bolts, arrows) and ground effects (AoE, telegraphed boss attacks).

use super::{Auras, CombatSet, DamageMsg, DmgKind, Faction, Unit};
use crate::combat::auras::Aura;
use crate::data::School;
use crate::states::{sim_running, AppState};
use crate::vfx::{self, VfxAssets};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProjStyle {
    Orb,
    Bolt,
    Arrow,
    Missile,
}

#[derive(Component)]
pub struct Projectile {
    pub src: Entity,
    pub target: Entity,
    pub speed: f32,
    pub school: School,
    pub amount: f32,
    pub crit: bool,
    pub kind: DmgKind,
    pub aura: Option<Aura>,
    /// splash damage radius around the target (0 = single target)
    pub splash: f32,
    pub age: f32,
    pub arc: f32,
    pub start: Vec3,
    pub style: ProjStyle,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Circle,
    /// cone in direction (xz) with half angle
    Cone(Vec2, f32),
    /// donut: safe inside `inner`
    Ring(f32),
}

/// How a ground effect looks when it strikes (Auto: by its school and shape).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum GroundLook {
    #[default]
    Auto,
    Volley,
    Charge,
    Leap,
    Flamestrike,
    Meteor,
    /// a thrown trap bursting into flame
    Trap,
    /// as that ability's own (see `magic::sigs::MagicFx::ground_tick`)
    Sig(crate::data::abilities::Ab),
}

/// A bolt whose burst where it lands is bigger than its kind's (a Pyroblast).
#[derive(Component)]
pub struct ImpactScale(pub f32);

#[derive(Component)]
pub struct GroundEffect {
    pub src: Entity,
    pub faction: Faction,
    pub center: Vec3,
    pub radius: f32,
    pub shape: Shape,
    pub delay: f32,
    pub ticks: u32,
    pub interval: f32,
    pub amount: f32,
    pub school: School,
    pub crit_chance: f32,
    pub aura: Option<Aura>,
    pub timer: f32,
    pub done: u32,
    pub telegraph: Option<Entity>,
    pub knockback: f32,
    /// impact VFX scale (0 = none)
    pub vfx_scale: f32,
    pub look: GroundLook,
}

impl GroundEffect {
    pub fn new(src: Entity, faction: Faction, center: Vec3, radius: f32, amount: f32, school: School) -> Self {
        Self {
            src,
            faction,
            center,
            radius,
            shape: Shape::Circle,
            delay: 0.0,
            ticks: 1,
            interval: 0.5,
            amount,
            school,
            crit_chance: 0.0,
            aura: None,
            timer: 0.0,
            done: 0,
            telegraph: None,
            knockback: 0.0,
            vfx_scale: 1.0,
            look: GroundLook::Auto,
        }
    }
    pub fn contains(&self, p: Vec3) -> bool {
        let d = Vec2::new(p.x - self.center.x, p.z - self.center.z);
        let dist = d.length();
        match self.shape {
            Shape::Circle => dist <= self.radius,
            Shape::Ring(inner) => dist <= self.radius && dist >= inner,
            Shape::Cone(dir, half) => {
                if dist > self.radius {
                    return false;
                }
                if dist < 0.5 {
                    return true;
                }
                // (clamped: two directions that agree can give a hair over 1, and the angle of that is no number,
                // so whoever stood dead centre in a cone went unharmed)
                d.normalize_or_zero().dot(dir.normalize_or_zero()).clamp(-1.0, 1.0).acos() <= half
            }
        }
    }
}

pub fn spawn_projectile(commands: &mut Commands, vfx: &VfxAssets, p: Projectile) -> Entity {
    let start = p.start;
    let style = p.style;
    let school = p.school;
    let e = commands
        .spawn((p, Transform::from_translation(start), Visibility::default(), DespawnOnExit(AppState::Playing)))
        .id();
    vfx::attach_projectile_visual(commands, vfx, e, school, style);
    e
}

fn move_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Projectile, &mut Transform, Option<&ImpactScale>, Option<&crate::magic::spells::Trail>)>,
    targets: Query<(&GlobalTransform, &Unit)>,
    all_units: Query<(Entity, &GlobalTransform, &Unit)>,
    mut dmg: MessageWriter<DamageMsg>,
    mut auras: Query<&mut Auras>,
    vfx: Res<VfxAssets>,
) {
    let dt = time.delta_secs();
    for (e, mut p, mut tf, big, trail) in &mut q {
        p.age += dt;
        let Ok((tgt_tf, tgt_unit)) = targets.get(p.target) else {
            commands.entity(e).try_despawn();
            continue;
        };
        let aim = tgt_tf.translation() + Vec3::Y * tgt_unit.height * 0.55;
        let to = aim - tf.translation;
        let dist = to.length();
        let step = p.speed * dt;
        if dist <= step.max(0.6) || p.age > 6.0 {
            // hit
            if !tgt_unit.dead {
                dmg.write(DamageMsg { src: Some(p.src), dst: p.target, amount: p.amount, school: p.school, kind: p.kind, crit: p.crit, quiet: false });
                if let Some(a) = p.aura.clone() {
                    if let Ok(mut au) = auras.get_mut(p.target) {
                        au.apply(a);
                    }
                }
            }
            if p.splash > 0.0 {
                for (oe, otf, ou) in &all_units {
                    if oe == p.target || ou.dead || ou.faction != tgt_unit.faction {
                        continue;
                    }
                    if otf.translation().distance(aim) <= p.splash {
                        dmg.write(DamageMsg { src: Some(p.src), dst: oe, amount: p.amount * 0.6, school: p.school, kind: p.kind, crit: false, quiet: false });
                    }
                }
            }
            let scale = big.map(|b| b.0).unwrap_or(if p.style == ProjStyle::Arrow || p.style == ProjStyle::Missile { 0.5 } else { 1.0 });
            let scale = scale * if p.crit { 1.4 } else { 1.0 };
            // (a bolt of an ability that lands in a way of its own)
            // (and a staff's little bolt between spells lands with a spark, not a spell's burst)
            match trail.and_then(|t| t.look) {
                _ if trail.is_some_and(|t| t.small) => {
                    let (school, crit) = (p.school, p.crit);
                    crate::magic::with(&mut commands, move |m| m.staff_hit(aim, school, crit));
                }
                Some(ab) => {
                    let (school, crit, dir) = (p.school, p.crit, (aim - p.start).normalize_or(Vec3::Z));
                    crate::magic::with(&mut commands, move |m| {
                        if !m.bolt_hit(ab, aim, dir, scale, crit) {
                            m.burst(aim, school, scale);
                        }
                    });
                }
                None => vfx::impact(&mut commands, &vfx, aim, p.school, scale),
            }
            commands.entity(e).try_despawn();
            continue;
        }
        let dir = to / dist;
        tf.translation += dir * step;
        // lobbed bolts go up and over, as a thrown thing does (Small Magic's fire is thrown so): the higher the further,
        // so that the bolt is seen in flight from behind whoever threw it
        if p.arc > 0.0 {
            let total = p.start.distance(aim).max(1.0);
            let t = (1.0 - dist / total).clamp(0.0, 1.0);
            let apex = p.arc * (0.07 * total + 0.35);
            let secs = total / p.speed.max(1.0);
            tf.translation.y += (t * std::f32::consts::PI).cos() * apex * std::f32::consts::PI / secs * dt;
        }
        tf.look_to(dir, Vec3::Y);
    }
}

fn tick_ground_effects(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut GroundEffect)>,
    units: Query<(Entity, &GlobalTransform, &Unit)>,
    mut auras: Query<&mut Auras>,
    mut dmg: MessageWriter<DamageMsg>,
    vfx: Res<VfxAssets>,
    mut rng: ResMut<crate::util::Rng>,
    mut knock: Query<&mut crate::player::Knockback>,
    mut shake: ResMut<vfx::Shake>,
) {
    let dt = time.delta_secs();
    for (e, mut g) in &mut q {
        g.timer += dt;
        if g.timer < g.delay {
            continue;
        }
        let next_tick_at = g.delay + g.done as f32 * g.interval;
        if g.timer >= next_tick_at {
            g.done += 1;
            if g.vfx_scale > 0.0 {
                match (g.look, g.shape) {
                    (GroundLook::Auto, Shape::Circle | Shape::Ring(_)) => vfx::aoe_burst(&mut commands, &vfx, g.center, g.radius, g.school, g.vfx_scale),
                    (GroundLook::Auto, Shape::Cone(dir, half)) => vfx::cone_burst(&mut commands, &vfx, g.center, dir, half, g.radius, g.school),
                    (GroundLook::Sig(ab), _) => {
                        let (c, r, s, n) = (g.center, g.radius, g.vfx_scale, g.done);
                        crate::magic::with(&mut commands, move |m| m.ground_tick(ab, c, r, s, n));
                    }
                    (look, _) => vfx::ground_look(&mut commands, look, g.center, g.radius, g.vfx_scale),
                }
                if g.faction == Faction::Hostile || g.radius > 6.0 {
                    shake.add(0.25 * g.vfx_scale);
                }
            }
            for (ue, utf, u) in &units {
                if u.dead || !g.faction.hostile_to(u.faction) {
                    continue;
                }
                let p = utf.translation();
                if !g.contains(p) {
                    continue;
                }
                let crit = rng.chance(g.crit_chance);
                // (the hero's effects that only push or hold (the thunderstorm's blast, a snare left behind) strike for
                // nothing: no empty number over the foe, and no sheep woken by it)
                if g.amount > 0.0 || g.faction != Faction::Player {
                    dmg.write(DamageMsg {
                        src: Some(g.src),
                        dst: ue,
                        amount: g.amount * if crit { super::CRIT_MULT } else { 1.0 },
                        school: g.school,
                        kind: DmgKind::Direct,
                        crit,
                        quiet: false,
                    });
                }
                if let Some(a) = g.aura.clone() {
                    if let Ok(mut au) = auras.get_mut(ue) {
                        au.apply(a);
                    }
                }
                if g.knockback > 0.0 {
                    if let Ok(mut k) = knock.get_mut(ue) {
                        let d = Vec3::new(p.x - g.center.x, 0.0, p.z - g.center.z).normalize_or_zero();
                        k.0 = d * g.knockback;
                    }
                }
            }
        }
        if g.done >= g.ticks {
            if let Some(t) = g.telegraph {
                if let Ok(mut ec) = commands.get_entity(t) {
                    ec.despawn();
                }
            }
            commands.entity(e).try_despawn();
        }
    }
}

pub struct ProjectilePlugin;

impl Plugin for ProjectilePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (move_projectiles, tick_ground_effects)
                .in_set(CombatSet::Act)
                .run_if(in_state(AppState::Playing).and_then(sim_running)),
        );
    }
}
