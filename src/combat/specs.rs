//! The specialisations' abilities (see `data::specs`): what each of the thirty-six does when it goes out, and the
//! systems that keep their lasting parts going: the hero's own recent past (for the time weaver's leap back), held
//! foes (the stasis), fields on the ground or about the hero (the grove, the bone wall and the storm of bones, the
//! black star, the thunder crown), a ball of lightning in flight, blows that come a moment later (the shield's
//! bounces, the shadow arrow's echo, the herd's waves), and the passive talents of the ways' trees, which answer to
//! what is dealt, taken and killed.

use super::abilities::{base_amount, dmg_roll, enemies_near, Caster, Fx};
use super::ai::{AiState, Enemy, PetAi};
use super::auras::{Aura, AuraKind, Auras};
use super::classes::{self, MinionKind, Totem, TotemKind};
use super::projectile::{spawn_projectile, GroundEffect, GroundLook, ProjStyle, Projectile};
use super::{CombatSet, DamageDone, DamageMsg, DmgKind, Died, Faction, Pet, Player, Stats, Threat, Unit, CRIT_MULT};
use crate::assets::Anim;
use crate::audio::Sfx;
use crate::data::abilities::{def, form_use, Ab, Glyph};
use crate::data::talents::TalentFlag;
use crate::data::{Class, School};
use crate::magic::{self, MagicFx};
use crate::models::{AnimCtl, ProcAssets};
use crate::player::{Dash, Knockback, Mover};
use crate::save::Character;
use crate::states::{sim_running, AppState};
use crate::util::*;
use crate::vfx;
use bevy::prelude::*;
use std::collections::VecDeque;

/// What the specialisations keep between frames for the second player's hero in a game for two: put in the place of
/// the first player's while the second player's abilities go out (see `abilities::partner_cast`).
#[derive(Resource, Default)]
pub struct PartnerSpec(pub SpecState);

/// What the specialisations keep between frames for the hero.
#[derive(Resource, Default)]
pub struct SpecState {
    /// where the hero stood, and with how much life and mana (game seconds): the last five seconds
    pub history: VecDeque<(f32, Vec3, f32, f32)>,
    /// cooldowns to clear at once (the time rift readies the leap; a marked foe's death the shadow arrow)
    pub ready: Vec<Ab>,
    /// cooldowns to shorten (Fechtfluss)
    pub shorten: Vec<(Ab, f32)>,
    /// the ancestors' ward while it holds: (what it held when cast, what it has caught since, its strength)
    pub ward: Option<(f32, f32, f32)>,
    /// the life bloom while it waits: (seconds left, how much it heals)
    pub bloom: Option<(f32, f32)>,
    /// seconds until the ancestors' guard (Ahnenwacht) can shield the hero again
    pub guard_cd: f32,
    /// seconds until the counter-stance can strike back again (one riposte for every 0.4 seconds)
    pub counter_cd: f32,
    /// the overflow of healing turned into a shield this fight (Überfluss)
    pub overflow: f32,
    /// the soul smith's soul shards (at most five; see `mastery`)
    pub shards: u32,
}

/// Something that happens a moment after an ability went out.
#[derive(Component)]
pub struct SpecDelay {
    pub t: f32,
    pub act: Delayed,
}

pub enum Delayed {
    /// a bolt sent off then (a shield bouncing on, an arrow's echo)
    Bolt(Option<Projectile>),
    /// magic in the air then (the herd's waves, a pounce landing)
    Fx(Option<Box<dyn FnOnce(&mut MagicFx) + Send + Sync>>),
}

/// A foe held in time: what it takes meanwhile is kept, and given back when the hold ends.
#[derive(Component)]
pub struct Stasis {
    pub owner: Entity,
    pub left: f32,
    pub stored: f32,
    pub base: f32,
    pub crit: bool,
}

/// A lasting field of a specialisation's: on the ground where it was made, or about the hero.
#[derive(Component)]
pub struct SpecField {
    pub owner: Entity,
    pub kind: FieldKind,
    pub left: f32,
    pub life: f32,
    /// seconds until it acts again
    pub tick: f32,
    pub every: f32,
    pub amount: f32,
    pub radius: f32,
    pub crit: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FieldKind {
    /// heals the hero and their companions in it, slows the foes (Blütenhain)
    Grove,
    /// a wall of bones from `a` to `b` (world): holds and wounds whoever is at it (Knochenwall)
    BoneWall { a: Vec3, b: Vec3 },
    /// splinters going round the hero (Knochensturm)
    BoneStorm,
    /// a cage of bones about a held foe (Seelenkäfig): only to be seen
    Cage,
    /// draws every foe in, then falls in on itself (Schwarzer Stern)
    BlackStar,
    /// lightning from the hero's crown into a foe about them (Gewitterkrone)
    ThunderCrown,
}

/// A ball of lightning drifting to its target, sparking at whatever it passes (Kugelblitz).
#[derive(Component)]
pub struct SpecOrb {
    pub owner: Entity,
    pub target: Entity,
    pub speed: f32,
    pub zap: f32,
    pub zap_amount: f32,
    pub amount: f32,
    pub crit: bool,
    pub radius: f32,
    pub age: f32,
}

/// A minion that heals its master and their companions now and then (the ancestor's spirit).
#[derive(Component)]
pub struct Healer {
    pub every: f32,
    pub t: f32,
    pub amount: f32,
    pub radius: f32,
}

/// The ticks of a specialisation's channelled ability (none: not one of theirs).
pub fn channel_ticks(ab: Ab) -> Option<u32> {
    match ab {
        Ab::HundredCuts => Some(6),
        Ab::StarBeam => Some(6),
        _ => None,
    }
}

fn heal(fx: &mut Fx, pe: Entity, to: Entity, amount: f32, school: School) {
    fx.dmg.write(DamageMsg { src: Some(pe), dst: to, amount, school, kind: DmgKind::Heal, crit: false, quiet: false });
}

/// Hold every foe in the list to the hero (or to whoever `by` is) for `secs`; an idle one is drawn into the fight.
fn taunt_all(commands: &mut Commands, by: Entity, foes: Vec<Entity>, secs: f32) {
    commands.queue(move |w: &mut World| {
        for t in foes {
            if let Some(mut th) = w.get_mut::<Threat>(t) {
                th.taunt(by, secs);
            }
            if let Some(mut en) = w.get_mut::<Enemy>(t) {
                if en.state == AiState::Idle {
                    en.state = AiState::Chase;
                    en.target = Some(by);
                }
            }
            if let Some(mut u) = w.get_mut::<Unit>(t) {
                u.combat_timer = 0.0;
            }
        }
    });
}

/// Distance of `p` from the segment a–b, on the ground.
fn off_segment(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ap = flat(p - a);
    let ab = flat(b - a);
    let k = (ap.dot(ab) / ab.length_squared().max(1e-3)).clamp(0.0, 1.0);
    (ap - ab * k).length()
}

/// The hero's damage-over-time auras on a foe (whatever ability set them).
fn own_dots(a: &Auras, pe: Entity) -> Vec<Aura> {
    a.0.iter().filter(|x| x.src == Some(pe) && matches!(x.kind, AuraKind::Dot(_))).cloned().collect()
}

fn plague_seed(pe: Entity, per: f32, duration: f32) -> Aura {
    Aura::new("plague_seed", "Seuchenkeim", AuraKind::Dot(per), duration, School::Nature, Glyph::Spore, false).from(pe).every(1.5)
}

/// What one of the specialisations' abilities does. None: not one of theirs.
#[allow(clippy::too_many_arguments)]
pub fn execute(
    ab: Ab,
    pe: Entity,
    ptf: &Transform,
    unit: &mut Unit,
    stats: &Stats,
    c: &Character,
    target: Option<Entity>,
    ground: Vec3,
    others: &Query<(Entity, &GlobalTransform, &Unit), impl bevy::ecs::query::QueryFilter>,
    auras: &mut Query<&mut Auras>,
    fx: &mut Fx,
    mv: &mut Mover,
    anim: &mut AnimCtl,
    pets: &Query<(Entity, &Pet)>,
    pa: &ProcAssets,
    server: &AssetServer,
) -> Option<bool> {
    crate::data::specs::spec_of_ability(ab)?;
    let d = def(ab);
    let class = c.class;
    let pos = ptf.translation;
    let facing = Vec3::new(mv.yaw.sin(), 0.0, mv.yaw.cos());
    let hand = pos + Vec3::Y * 1.55 + facing * 0.7 + facing.cross(Vec3::Y) * 0.45;
    let tpos = target.and_then(|t| others.get(t).ok()).map(|o| o.1.translation()).unwrap_or(ground);
    let amt = base_amount(ab, stats, class);
    if d.target == crate::data::abilities::TargetMode::Enemy && target.is_none() {
        return Some(false);
    }
    // (the wild beast's take the animal's shape they are of, as the druid's own do)
    if class == Class::Druid {
        if let Ok(mut a) = auras.get_mut(pe) {
            let from = classes::form_of(&a);
            let to = form_use(ab).shape_after(from);
            if to != from {
                classes::set_form(&mut a, to);
            }
        }
    }
    let fail = |fx: &mut Fx, msg: &str| {
        // (6.0: no foe in reach is a sound alone, as in abilities.rs)
        if !msg.starts_with("Kein Gegner") {
            fx.toasts.write(crate::ui::Toast::error(msg));
        }
        fx.sfx.write(Sfx::ui("ui_error"));
        Some(false)
    };
    match ab {
        // ============================================================ Krieger · Fechtmeister
        Ab::Riposte => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("riposte", "Gegenhaltung", AuraKind::DamageTaken(0.3), d.duration, School::Physical, Glyph::Parry, true));
            }
            fx.spec.counter_cd = 0.0;
            magic::with(&mut fx.commands, move |m| m.riposte(pos, facing));
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Physical, 1.8, 0.2, d.duration).on_ground().style(magic::seal::style::RUNES).colour(Vec3::new(1.6, 1.55, 1.4)).spin(2.4).strength(0.7), Transform::from_xyz(0.0, 0.05, 0.0), Some(pe));
            anim.trigger(Anim::Block);
            fx.sfx.write(Sfx::at("block", pos));
        }
        Ab::BladeRush => {
            let t = target?;
            let dir = (tpos - pos).with_y(0.0).normalize_or(facing);
            let dist = flat(tpos - pos).length();
            // (on through the foe, three strides past it: unless a wall stands there, then only to the foe)
            let mut to = pos + dir * (dist + 3.0).min(d.range + 3.0);
            if !crate::world::in_sight(pos + Vec3::Y, to + Vec3::Y) {
                to = pos + dir * (dist - 1.5).max(0.0);
            }
            to.y = tpos.y;
            let dur = (pos.distance(to) / 42.0).max(0.12);
            mv.dash = Some(Dash { from: pos, to, t: 0.0, dur, arc: 0.15 });
            for (e, p) in enemies_near(others, pos, pos.distance(to) + 1.0) {
                if off_segment(p, pos, to) <= d.radius || e == t {
                    let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                    fx.dmg.write(DamageMsg::new(pe, e, amount, School::Physical, DmgKind::Melee, crit));
                }
            }
            magic::with(&mut fx.commands, move |m| m.blade_rush(pos, to));
            fx.hitstop.t = 0.04;
            fx.shake.add(0.25);
            anim.trigger(Anim::Attack2H);
            fx.sfx.write(Sfx::at("swing_2", pos));
            fx.sfx.write(Sfx::at("leap", pos));
        }
        Ab::HundredCuts => {}
        // ============================================================ Krieger · Eisenwall
        Ab::IronCall => {
            let foes: Vec<Entity> = enemies_near(others, pos, d.radius).into_iter().map(|(e, _)| e).collect();
            if foes.is_empty() {
                return fail(fx, "Kein Gegner in Reichweite.");
            }
            let n = foes.len().min(5) as f32;
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("iron_call", "Eiserner Ruf", AuraKind::DamageTaken(1.0 - 0.05 * n), d.duration, School::Holy, Glyph::Horn, true));
            }
            let at: Vec<Vec3> = foes.iter().filter_map(|e| others.get(*e).ok()).map(|o| o.1.translation()).collect();
            taunt_all(&mut fx.commands, pe, foes, d.duration);
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.iron_call(pos, r, &at));
            fx.shake.add(0.3);
            anim.trigger(Anim::Taunt);
            fx.sfx.write(Sfx::at("aggro_humanoid", pos));
            fx.sfx.write(Sfx::at("block", pos));
        }
        Ab::ShieldThrow => {
            let t = target?;
            // (the shield goes to the target, then on to the nearest foe not yet struck, twice)
            let mut chain = vec![(t, tpos)];
            while chain.len() < 3 {
                let last = chain[chain.len() - 1].1;
                let next = enemies_near(others, last, d.radius).into_iter().filter(|(e, _)| !chain.iter().any(|c| c.0 == *e)).min_by(|a, b| a.1.distance(last).partial_cmp(&b.1.distance(last)).unwrap());
                let Some(n) = next else { break };
                chain.push(n);
            }
            let speed = 32.0;
            let mut from = hand;
            let mut delay = 0.0;
            for (i, (e, p)) in chain.iter().enumerate() {
                let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                let bolt = Projectile {
                    src: pe, target: *e, speed, school: School::Holy, amount, crit, kind: DmgKind::Ranged, aura: None, splash: 0.0, age: 0.0, arc: 0.3, start: from, style: ProjStyle::Orb,
                };
                if i == 0 {
                    let b = spawn_projectile(&mut fx.commands, &fx.vfx, bolt);
                    fx.commands.entity(b).try_insert(magic::spells::Trail::of(Ab::ShieldThrow, School::Holy, ProjStyle::Orb, 0.7));
                } else {
                    fx.commands.spawn((SpecDelay { t: delay, act: Delayed::Bolt(Some(bolt)) }, DespawnOnExit(AppState::Playing)));
                }
                delay += from.distance(*p + Vec3::Y) / speed;
                from = *p + Vec3::Y * 1.1;
            }
            let dir = (tpos - pos).with_y(0.0).normalize_or(facing);
            magic::with(&mut fx.commands, move |m| m.release(hand, dir, School::Holy));
            anim.trigger(Anim::Shoot);
            fx.sfx.write(Sfx::at("hit_metal", pos));
        }
        Ab::IronBastion => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.0.retain(|x| !matches!(x.kind, AuraKind::Stun | AuraKind::Root));
                a.apply(Aura::new("iron_bastion", "Eiserne Bastion", AuraKind::DamageTaken(0.6), d.duration, School::Holy, Glyph::Tower, true));
            }
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Holy, 2.6, 0.35, d.duration).on_ground().style(magic::seal::style::STAR).spin(0.6).sides(4.0).strength(0.8), Transform::from_xyz(0.0, 0.05, 0.0), Some(pe));
            magic::with(&mut fx.commands, move |m| m.iron_bastion(pos));
            fx.shake.add(0.4);
            anim.trigger(Anim::Block);
            fx.sfx.write(Sfx::at("shield", pos));
        }
        // ============================================================ Magier · Sternenschmied
        Ab::StarShards => {
            for k in 0..3 {
                let off = if k == 0 { Vec3::ZERO } else { let a = fx.rng.range(0.0, std::f32::consts::TAU); Vec3::new(a.cos(), 0.0, a.sin()) * 1.6 };
                let at = ground + off;
                let delay = 0.35 + k as f32 * 0.3;
                let mut g = GroundEffect::new(pe, Faction::Player, at, d.radius, amt, School::Arcane);
                g.delay = delay;
                g.crit_chance = stats.crit / 100.0;
                g.vfx_scale = 0.9;
                g.look = GroundLook::Sig(Ab::StarShards);
                fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
                magic::with(&mut fx.commands, move |m| m.falling_star(at, delay, 1.0));
            }
            let r = d.radius;
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Arcane, r, 0.2, 1.5).on_ground().style(magic::seal::style::STAR).sides(5.0).colour(Vec3::new(1.4, 1.3, 2.0)).strength(1.0), Transform::from_translation(ground), None);
            magic::with(&mut fx.commands, move |m| m.sky_circles_styled(ground, r, 0.4, School::Arcane, magic::seal::style::STAR));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("launch_arcane", pos));
            fx.sfx.write(Sfx::at("explosion", ground));
        }
        Ab::StarBeam => {}
        Ab::BlackStar => {
            // (whatever it reaches is dragged, and slowed while it is)
            for (e, _) in enemies_near(others, ground, d.radius) {
                if let Ok(mut a) = auras.get_mut(e) {
                    a.apply(Aura::new("black_star", "Schwarzer Stern", AuraKind::Slow(0.5), d.duration, School::Arcane, Glyph::Vortex, false).from(pe));
                }
            }
            let e = fx
                .commands
                .spawn((
                    Transform::from_translation(ground),
                    Visibility::default(),
                    SpecField { owner: pe, kind: FieldKind::BlackStar, left: d.duration, life: d.duration, tick: 0.0, every: 99.0, amount: amt, radius: d.radius, crit: stats.crit / 100.0 },
                    DespawnOnExit(AppState::Playing),
                ))
                .id();
            let r = d.radius;
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Shadow, r, 0.3, d.duration + 0.3).on_ground().spin(-2.0).strength(1.2), Transform::IDENTITY, Some(e));
            magic::with(&mut fx.commands, move |m| m.sky_circles(ground, r * 0.6, 0.5, School::Arcane));
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("cast_shadow", ground));
        }
        // ============================================================ Magier · Zeitwirker
        Ab::TimeLeap => {
            let now = fx.spec.history.back().map(|h| h.0).unwrap_or(0.0);
            let then = fx.spec.history.iter().find(|h| now - h.0 <= d.duration + 0.05).copied();
            let Some((_, at, hp, res)) = then else { return fail(fx, "Noch keine Zeit, in die Ihr springen könntet.") };
            unit.hp = unit.hp.max(hp.min(unit.max_hp));
            unit.res = unit.res.max(res.min(unit.max_res));
            // (not across a journey: a place far off is not where the hero was a moment ago)
            let to = if at.distance(pos) < 40.0 { at } else { pos };
            mv.dash = Some(Dash { from: pos, to, t: 0.0, dur: 0.14, arc: 0.0 });
            if let Ok(mut a) = auras.get_mut(pe) {
                a.0.retain(|x| x.beneficial || !matches!(x.kind, AuraKind::Slow(_) | AuraKind::Root));
                a.apply(Aura::new("time_leap", "Zeitsprung", AuraKind::Haste(20.0), d.duration, School::Arcane, Glyph::Hourglass, true));
            }
            magic::with(&mut fx.commands, move |m| m.time_leap(pos, to));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("blink", pos));
        }
        Ab::Stasis => {
            let t = target?;
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            if let Ok(mut a) = auras.get_mut(t) {
                a.apply(Aura::new("stasis", "Zeitfessel", AuraKind::Stun, d.duration, School::Arcane, Glyph::Shackle, false).from(pe));
            }
            fx.commands.entity(t).try_insert(Stasis { owner: pe, left: d.duration, stored: 0.0, base: amount, crit });
            let h = others.get(t).map(|o| o.2.height).unwrap_or(2.0);
            // (a clock face about it, its hands stopped)
            let time_col = Vec3::new(1.0, 1.6, 1.5);
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Arcane, 1.4, 0.2, d.duration).style(magic::seal::style::CLOCK).colour(time_col).spin(0.04), Transform::from_xyz(0.0, h * 0.55, 0.0), Some(t));
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Arcane, 1.6, 0.25, d.duration).on_ground().style(magic::seal::style::CLOCK).colour(Vec3::new(1.6, 1.25, 0.6)).spin(0.0), Transform::IDENTITY, Some(t));
            let dir = (tpos + Vec3::Y - hand).normalize_or(facing);
            magic::with(&mut fx.commands, move |m| {
                m.release(hand, dir, School::Arcane);
                m.stasis_bind(tpos, h);
            });
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("impact_arcane", tpos));
        }
        Ab::TimeRift => {
            let mut hits = Vec::new();
            for (e, p) in enemies_near(others, pos, d.radius) {
                let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                fx.dmg.write(DamageMsg::new(pe, e, amount, School::Arcane, DmgKind::Direct, crit));
                if let Ok(mut a) = auras.get_mut(e) {
                    a.apply(Aura::new("time_rift_slow", "Zeitriss", AuraKind::Slow(0.7), d.duration, School::Arcane, Glyph::Clock, false).from(pe));
                }
                hits.push(p);
            }
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("time_rift", "Zeitriss", AuraKind::Haste(30.0), d.duration, School::Arcane, Glyph::Clock, true));
            }
            fx.spec.ready.push(Ab::TimeLeap);
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.time_rift(pos, r, &hits));
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Arcane, r, 0.3, d.duration).on_ground().style(magic::seal::style::CLOCK).colour(Vec3::new(1.5, 1.2, 0.6)).spin(-0.6).strength(0.8), Transform::from_translation(pos), None);
            fx.shake.add(0.45);
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("frost_nova", pos));
            fx.sfx.write(Sfx::at("impact_arcane", pos));
        }
        // ============================================================ Waldläufer · Tierbändiger
        Ab::CommandRend => {
            let t = target?;
            let wolf = pets.iter().filter(|(_, p)| p.owner == pe).map(|(e, _)| e).find(|e| others.get(*e).is_ok_and(|o| o.2.name == "Geisterwolf" && !o.2.dead));
            let dir = (tpos - pos).with_y(0.0).normalize_or(facing);
            let beside = tpos - dir * 1.4;
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            let from = match wolf {
                Some(w) => {
                    let was = others.get(w).map(|o| o.1.translation()).unwrap_or(pos);
                    fx.commands.queue(move |world: &mut World| {
                        if let Some(mut tf) = world.get_mut::<Transform>(w) {
                            tf.translation = beside;
                        }
                        if let Some(mut ai) = world.get_mut::<PetAi>(w) {
                            ai.target = Some(t);
                            ai.attack_cd = 0.6;
                        }
                    });
                    fx.dmg.write(DamageMsg::new(w, t, amount, School::Nature, DmgKind::Melee, crit));
                    if let Ok(mut a) = auras.get_mut(t) {
                        a.apply(Aura::new("stun", "Gerissen", AuraKind::Stun, d.duration, School::Nature, Glyph::Fang, false).from(pe));
                    }
                    was
                }
                None => {
                    // (no wolf: the command calls one, there by the foe)
                    crate::combat::ai::spawn_spirit_wolf(&mut fx.commands, pe, beside, c, stats, pa, &mut fx.meshes, server);
                    fx.dmg.write(DamageMsg::new(pe, t, amount, School::Nature, DmgKind::Melee, crit));
                    if let Ok(mut a) = auras.get_mut(t) {
                        a.apply(Aura::new("stun", "Gerissen", AuraKind::Stun, d.duration, School::Nature, Glyph::Fang, false).from(pe));
                    }
                    pos
                }
            };
            magic::with(&mut fx.commands, move |m| m.command_rend(from, tpos));
            fx.shake.add(0.2);
            anim.trigger(Anim::Taunt);
            fx.sfx.write(Sfx::at("aggro_beast", tpos));
        }
        Ab::SpiritBear => {
            let at = pos + facing * 2.5;
            let bear = classes::spawn_minion(&mut fx.commands, &mut fx.meshes, pa, server, pe, at, c.level, stats, MinionKind::SpiritBear, amt, Some(d.duration));
            let foes: Vec<Entity> = enemies_near(others, at, 10.0).into_iter().map(|(e, _)| e).collect();
            taunt_all(&mut fx.commands, bear, foes, 3.0);
            magic::with(&mut fx.commands, move |m| m.spirit_bear_call(at, facing));
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Nature, 2.4, 0.4, 1.8).on_ground().style(magic::seal::style::CLAW).colour(Vec3::new(0.7, 1.5, 2.2)).spin(-0.4), Transform::from_translation(at), None);
            fx.shake.add(0.25);
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("aggro_beast", at));
        }
        Ab::SpiritHerd => {
            let dir = (tpos - pos).with_y(0.0).normalize_or(facing);
            let len = 30.0;
            for wave in 0..3 {
                for i in 0..6 {
                    let at = pos + dir * (3.0 + i as f32 * 5.0);
                    let mut g = GroundEffect::new(pe, Faction::Player, at, d.radius, amt, School::Nature);
                    g.delay = 0.25 + wave as f32 * 0.45 + i as f32 * 0.06;
                    g.crit_chance = stats.crit / 100.0;
                    g.vfx_scale = 0.0;
                    g.knockback = if wave == 2 { 9.0 } else { 0.0 };
                    fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
                }
                let from = pos - dir * 2.0;
                let f: Box<dyn FnOnce(&mut MagicFx) + Send + Sync> = Box::new(move |m: &mut MagicFx| m.herd_wave(from, dir, len + 2.0));
                fx.commands.spawn((SpecDelay { t: 0.2 + wave as f32 * 0.45, act: Delayed::Fx(Some(f)) }, DespawnOnExit(AppState::Playing)));
            }
            fx.shake.add(0.35);
            anim.trigger(Anim::Cheer);
            fx.sfx.write(Sfx::at("aggro_beast", pos));
            fx.sfx.write(Sfx::at("leap", pos));
        }
        // ============================================================ Waldläufer · Schattenschütze
        Ab::DeathMark => {
            let t = target?;
            if let Ok(mut a) = auras.get_mut(t) {
                a.apply(Aura::new("death_mark", "Todesmal", AuraKind::DamageTaken(1.15), d.duration, School::Shadow, Glyph::Target, false).from(pe));
            }
            let h = others.get(t).map(|o| o.2.height).unwrap_or(2.0);
            magic::seal::spawn(
                &mut fx.commands,
                magic::seal::Seal::new(School::Shadow, 0.55, 0.25, d.duration).spin(1.8).sides(3.0),
                Transform::from_xyz(0.0, h + 0.7, 0.0),
                Some(t),
            );
            let dir = (tpos + Vec3::Y - hand).normalize_or(facing);
            magic::with(&mut fx.commands, move |m| {
                m.release(hand, dir, School::Shadow);
                m.death_mark(tpos, h);
            });
            anim.trigger(Anim::Shoot);
            fx.sfx.write(Sfx::at("cast_shadow", tpos));
        }
        Ab::ShadowArrow => {
            let t = target?;
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            let marked = auras.get(t).is_ok_and(|a| a.0.iter().any(|x| x.id == "death_mark" && x.src == Some(pe)));
            let arrow = spawn_projectile(&mut fx.commands, &fx.vfx, Projectile {
                src: pe, target: t, speed: 52.0, school: School::Shadow, amount, crit, kind: DmgKind::Ranged, aura: None, splash: 0.0, age: 0.0, arc: 0.0, start: hand, style: ProjStyle::Arrow,
            });
            fx.commands.entity(arrow).try_insert(magic::spells::Trail::of(Ab::ShadowArrow, School::Shadow, ProjStyle::Arrow, 1.0));
            // (its echo, a moment later: from where it left, at half its weight, at the full on a marked foe)
            let echo = Projectile {
                src: pe, target: t, speed: 60.0, school: School::Shadow, amount: base_amount(ab, stats, class) * if marked { 1.0 } else { 0.5 }, crit: false, kind: DmgKind::Ranged,
                aura: None, splash: 0.0, age: 0.0, arc: 0.6, start: hand + Vec3::Y * 0.4, style: ProjStyle::Arrow,
            };
            fx.commands.spawn((SpecDelay { t: 1.0, act: Delayed::Bolt(Some(echo)) }, DespawnOnExit(AppState::Playing)));
            let dir = (tpos + Vec3::Y - hand).normalize_or(facing);
            magic::with(&mut fx.commands, move |m| m.release(hand, dir, School::Shadow));
            anim.trigger(Anim::Shoot);
            fx.sfx.write(Sfx::at("crossbow", pos));
            fx.sfx.write(Sfx::at("launch_shadow", pos));
        }
        Ab::Nightfall => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("nightfall", "Nachtfall", AuraKind::Crit(40.0), d.duration, School::Shadow, Glyph::Moon, true));
                a.apply(Aura::new("nightfall_speed", "Nachtfall", AuraKind::Speed(1.25), d.duration, School::Shadow, Glyph::Moon, true));
            }
            // (every foe forgets the hero: their anger goes to whoever else is there, or comes to nothing)
            fx.commands.queue(move |w: &mut World| {
                let mut q = w.query::<&mut Threat>();
                for mut th in q.iter_mut(w) {
                    th.list.retain(|x| x.0 != pe);
                    if th.taunt.is_some_and(|t| t.0 == pe) {
                        th.taunt = None;
                    }
                }
            });
            magic::with(&mut fx.commands, move |m| m.nightfall(pos));
            anim.trigger(Anim::Dodge);
            fx.sfx.write(Sfx::at("cast_shadow", pos));
            fx.sfx.write(Sfx::at("blink", pos));
        }
        // ============================================================ Schamane · Sturmherold
        Ab::StormTotem => {
            let at = pos + facing * 2.0;
            classes::spawn_totem(&mut fx.commands, server, &mut fx.meshes, pa, Totem { owner: pe, kind: TotemKind::Storm, left: d.duration, tick: 0.4, amount: amt, radius: d.radius, crit: stats.crit / 100.0 }, at);
            magic::with(&mut fx.commands, move |m| {
                m.lightning(at + Vec3::Y * 14.0, at + Vec3::Y * 2.2, magic::spells::BOLT_BLUE, 0.0, false);
                m.zap_burst(at + Vec3::Y * 2.0, 0.8);
            });
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Nature, 3.0, 0.5, 1.4).on_ground().style(magic::seal::style::RUNES).sides(6.0).colour(magic::spells::BOLT_BLUE * 0.7).spin(1.5), Transform::from_translation(at), None);
            fx.shake.add(0.2);
            anim.trigger(Anim::Use);
            fx.sfx.write(Sfx::at("lightning", at));
        }
        Ab::BallLightning => {
            let t = target?;
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            let e = fx
                .commands
                .spawn((
                    Transform::from_translation(hand),
                    Visibility::default(),
                    SpecOrb { owner: pe, target: t, speed: 14.0, zap: 0.15, zap_amount: amt * 0.25, amount, crit, radius: d.radius, age: 0.0 },
                    magic::spells::Trail::new(School::Nature, ProjStyle::Orb, 1.3),
                    DespawnOnExit(AppState::Playing),
                ))
                .id();
            vfx::attach_projectile_visual(&mut fx.commands, &fx.vfx, e, School::Nature, ProjStyle::Orb);
            fx.commands.entity(e).try_insert(magic::spells::Trail::of(Ab::BallLightning, School::Nature, ProjStyle::Orb, 1.3));
            let dir = (tpos + Vec3::Y - hand).normalize_or(facing);
            magic::with(&mut fx.commands, move |m| m.release(hand, dir, School::Nature));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("lightning", pos));
        }
        Ab::ThunderCrown => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("thunder_crown", "Gewitterkrone", AuraKind::Haste(25.0), d.duration, School::Nature, Glyph::Cloud, true));
            }
            fx.commands.spawn((
                Transform::from_translation(pos),
                Visibility::default(),
                SpecField { owner: pe, kind: FieldKind::ThunderCrown, left: d.duration, life: d.duration, tick: 0.3, every: 1.0, amount: amt, radius: d.radius, crit: stats.crit / 100.0 },
                DespawnOnExit(AppState::Playing),
            ));
            magic::seal::spawn(
                &mut fx.commands,
                magic::seal::Seal::new(School::Nature, 0.7, 0.3, d.duration).spin(2.2).sides(8.0).colour(magic::spells::BOLT_BLUE * 0.6),
                Transform::from_xyz(0.0, 2.55, 0.0).with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
                Some(pe),
            );
            magic::with(&mut fx.commands, move |m| m.thunder_crown_call(pos));
            fx.shake.add(0.35);
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("lightning", pos));
            fx.sfx.write(Sfx::at("buff", pos));
        }
        // ============================================================ Schamane · Ahnensprecher
        Ab::AncestorSpirit => {
            let at = pos + facing * 2.0 + facing.cross(Vec3::Y) * 1.5;
            let spirit = classes::spawn_minion(&mut fx.commands, &mut fx.meshes, pa, server, pe, at, c.level, stats, MinionKind::Ancestor, amt * 2.0, Some(d.duration));
            fx.commands.entity(spirit).try_insert(Healer { every: 2.0, t: 0.3, amount: amt * 2.5, radius: 15.0 });
            magic::with(&mut fx.commands, move |m| m.ancestor_call(at));
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Holy, 2.0, 0.4, 1.8).on_ground().style(magic::seal::style::RUNES).sides(8.0).spin(0.5), Transform::from_translation(at), None);
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("resurrect", at));
        }
        Ab::AncestralWard => {
            let full = unit.max_hp * d.coef;
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("ancestral_ward", "Ahnenschild", AuraKind::Shield(full), d.duration, School::Holy, Glyph::Ward, true));
            }
            fx.spec.ward = Some((full, 0.0, stats.out_mult(School::Holy)));
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Holy, 1.5, 0.3, 1.6).style(magic::seal::style::STAR).spin(1.6).sides(6.0).strength(0.8), Transform::from_xyz(0.0, 1.0, 0.0).with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)), Some(pe));
            magic::with(&mut fx.commands, move |m| m.ancestral_ward(pos));
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("shield", pos));
        }
        Ab::AncestralTide => {
            let amount = amt * 2.5;
            heal(fx, pe, pe, amount, School::Holy);
            for (e, gt, u) in others.iter() {
                if matches!(u.faction, Faction::Ally | Faction::Player) && !u.dead && gt.translation().distance(pos) <= d.radius {
                    heal(fx, pe, e, amount, School::Holy);
                }
            }
            if let Ok(mut a) = auras.get_mut(pe) {
                a.0.retain(|x| x.beneficial);
                a.apply(Aura::new("ancestral_tide", "Flut der Ahnen", AuraKind::DamageTaken(0.7), d.duration, School::Holy, Glyph::Wave, true));
            }
            magic::with(&mut fx.commands, move |m| m.ancestral_tide(pos));
            fx.shake.add(0.25);
            anim.trigger(Anim::Cheer);
            fx.sfx.write(Sfx::at("heal", pos));
            fx.sfx.write(Sfx::at("resurrect", pos));
        }
        // ============================================================ Druide · Blütenhüter
        Ab::BloomGrove => {
            let e = fx
                .commands
                .spawn((
                    Transform::from_translation(pos),
                    Visibility::default(),
                    SpecField { owner: pe, kind: FieldKind::Grove, left: d.duration, life: d.duration, tick: 0.0, every: 2.0, amount: amt * 2.5, radius: d.radius, crit: 0.0 },
                    DespawnOnExit(AppState::Playing),
                ))
                .id();
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Nature, d.radius, 0.6, d.duration).on_ground().style(magic::seal::style::STAR).spin(0.15).sides(5.0).colour(Vec3::new(1.1, 1.2, 0.6)).strength(0.7), Transform::IDENTITY, Some(e));
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.grove_bloom(pos, r));
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("heal", pos));
        }
        Ab::Lifebloom => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("lifebloom", "Lebensblüte", AuraKind::Marker, d.duration + 0.5, School::Nature, Glyph::Flower, true));
            }
            fx.spec.bloom = Some((d.duration, amt * 2.5));
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Nature, 0.6, 0.3, d.duration).style(magic::seal::style::STAR).spin(0.8).sides(5.0).colour(Vec3::new(1.6, 0.9, 1.1)), Transform::from_xyz(0.0, 2.3, 0.0).with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)), Some(pe));
            magic::with(&mut fx.commands, move |m| m.bloom_open(pos));
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("cast_nature", pos));
        }
        Ab::GroveAwakening => {
            let mut g = GroundEffect::new(pe, Faction::Player, ground, d.radius, amt, School::Nature);
            g.delay = 0.35;
            g.crit_chance = stats.crit / 100.0;
            g.aura = Some(Aura::new("roots", "Erwachter Hain", AuraKind::Root, d.duration, School::Nature, Glyph::Sprout, false).from(pe));
            g.vfx_scale = 1.2;
            g.look = GroundLook::Sig(Ab::GroveAwakening);
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            let amount = amt * 2.5;
            heal(fx, pe, pe, amount, School::Nature);
            for (e, gt, u) in others.iter() {
                if matches!(u.faction, Faction::Ally | Faction::Player) && !u.dead && gt.translation().distance(pos) <= 30.0 {
                    heal(fx, pe, e, amount, School::Nature);
                }
            }
            let r = d.radius;
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Nature, r, 0.3, 1.8).on_ground().style(magic::seal::style::RIPPLE).sides(7.0).strength(1.0), Transform::from_translation(ground), None);
            magic::with(&mut fx.commands, move |m| m.grove_awakening(ground, r, pos));
            fx.shake.add(0.4);
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("impact_nature", ground));
            fx.sfx.write(Sfx::at("heal", pos));
        }
        // ============================================================ Druide · Wilde Bestie
        Ab::PrimalRoar => {
            let foes: Vec<Entity> = enemies_near(others, pos, d.radius).into_iter().map(|(e, _)| e).collect();
            if foes.is_empty() {
                return fail(fx, "Kein Gegner in Reichweite.");
            }
            for e in &foes {
                if let Ok(mut a) = auras.get_mut(*e) {
                    a.apply(Aura::new("primal_roar", "Urgebrüll", AuraKind::DamageDone(0.8), d.duration, School::Physical, Glyph::Roar, false).from(pe));
                }
            }
            taunt_all(&mut fx.commands, pe, foes, d.duration);
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.primal_roar(pos, r));
            fx.shake.add(0.5);
            anim.trigger(Anim::Taunt);
            fx.sfx.write(Sfx::at("boss_roar", pos));
        }
        Ab::Pounce => {
            let t = target?;
            let dir = (tpos - pos).with_y(0.0).normalize_or(facing);
            let dist = flat(tpos - pos).length();
            let to = pos + dir * (dist - 1.6).max(0.0);
            let dur = (dist / 30.0).max(0.2);
            mv.dash = Some(Dash { from: pos, to, t: 0.0, dur, arc: 1.8 });
            let bleeding = auras.get(t).is_ok_and(|a| a.0.iter().any(|x| x.src == Some(pe) && matches!(x.kind, AuraKind::Dot(_)) && x.school == School::Physical));
            let mut g = GroundEffect::new(pe, Faction::Player, tpos, 2.4, amt, School::Physical);
            g.delay = dur;
            g.crit_chance = stats.crit / 100.0;
            g.vfx_scale = 0.0;
            g.aura = Some(Aura::new("pounce_bleed", "Raubsprung", AuraKind::Dot(amt * d.coef2 / d.coef / d.duration), d.duration, School::Physical, Glyph::Claw, false).from(pe));
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            if bleeding {
                if let Ok(mut a) = auras.get_mut(t) {
                    a.apply(Aura::new("stun", "Niedergerissen", AuraKind::Stun, 2.0, School::Physical, Glyph::Claw, false).from(pe));
                }
            }
            let at = tpos;
            let f: Box<dyn FnOnce(&mut MagicFx) + Send + Sync> = Box::new(move |m: &mut MagicFx| m.pounce_land(at, dir));
            fx.commands.spawn((SpecDelay { t: dur, act: Delayed::Fx(Some(f)) }, DespawnOnExit(AppState::Playing)));
            anim.trigger(Anim::Jump);
            fx.sfx.write(Sfx::at("leap", pos));
        }
        Ab::PackCall => {
            let mut spots = Vec::new();
            for k in [-1.0f32, 1.0] {
                let at = pos + facing * 1.5 + facing.cross(Vec3::Y) * 2.2 * k;
                classes::spawn_minion(&mut fx.commands, &mut fx.meshes, pa, server, pe, at, c.level, stats, MinionKind::SpiritWolf, amt, Some(d.duration));
                spots.push(at);
            }
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("pack_call", "Rudelruf", AuraKind::Haste(20.0), d.duration, School::Nature, Glyph::Howl, true));
            }
            magic::with(&mut fx.commands, move |m| m.pack_call(pos, &spots));
            fx.shake.add(0.3);
            anim.trigger(Anim::Taunt);
            fx.sfx.write(Sfx::at("aggro_beast", pos));
        }
        // ============================================================ Totenbeschwörer · Knochenfürst
        Ab::BoneWall => {
            let dir = (ground - pos).with_y(0.0).normalize_or(facing);
            let side = dir.cross(Vec3::Y).normalize_or(Vec3::X);
            let (a, b) = (ground - side * d.radius, ground + side * d.radius);
            let yaw = side.x.atan2(side.z) - std::f32::consts::FRAC_PI_2;
            let e = fx
                .commands
                .spawn((
                    Transform::from_translation(ground).with_rotation(Quat::from_rotation_y(yaw)).with_scale(Vec3::new(1.0, 0.05, 1.0)),
                    Visibility::default(),
                    SpecField { owner: pe, kind: FieldKind::BoneWall { a, b }, left: d.duration, life: d.duration, tick: 0.2, every: 1.0, amount: amt, radius: d.radius, crit: stats.crit / 100.0 },
                    DespawnOnExit(AppState::Playing),
                ))
                .id();
            spikes(&mut fx.commands, &mut fx.meshes, pa, e, (0..13).map(|i| Vec3::new(-d.radius + i as f32 * d.radius * 2.0 / 12.0, 0.0, 0.0)).collect(), 1.0, &mut fx.rng);
            magic::with(&mut fx.commands, move |m| m.bone_wall(a, b));
            fx.shake.add(0.35);
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("hit_2", ground));
            fx.sfx.write(Sfx::at("death_skeleton", ground));
        }
        Ab::BoneStorm => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("bone_storm", "Knochensturm", AuraKind::Marker, d.duration, School::Shadow, Glyph::Orbit, true));
            }
            fx.commands.spawn((
                Transform::from_translation(pos),
                Visibility::default(),
                SpecField { owner: pe, kind: FieldKind::BoneStorm, left: d.duration, life: d.duration, tick: 0.2, every: 1.0, amount: amt, radius: d.radius, crit: stats.crit / 100.0 },
                DespawnOnExit(AppState::Playing),
            ));
            magic::with(&mut fx.commands, move |m| m.bone_storm_call(pos));
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("whirlwind", pos));
        }
        Ab::SoulCage => {
            let mut n = 0;
            for (e, p) in enemies_near(others, pos, d.radius) {
                let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                fx.dmg.write(DamageMsg::new(pe, e, amount, School::Shadow, DmgKind::Direct, crit));
                if let Ok(mut a) = auras.get_mut(e) {
                    a.apply(Aura::new("stun", "Seelenkäfig", AuraKind::Stun, d.duration, School::Shadow, Glyph::Cage, false).from(pe));
                }
                let r = others.get(e).map(|o| o.2.radius).unwrap_or(0.7) + 0.6;
                let cage = fx
                    .commands
                    .spawn((
                        Transform::from_translation(p).with_scale(Vec3::new(1.0, 0.05, 1.0)),
                        Visibility::default(),
                        SpecField { owner: pe, kind: FieldKind::Cage, left: d.duration, life: d.duration, tick: 99.0, every: 99.0, amount: 0.0, radius: r, crit: 0.0 },
                        DespawnOnExit(AppState::Playing),
                    ))
                    .id();
                spikes(&mut fx.commands, &mut fx.meshes, pa, cage, (0..7).map(|k| { let a = k as f32 / 7.0 * std::f32::consts::TAU; Vec3::new(a.cos() * r, 0.0, a.sin() * r) }).collect(), 0.85, &mut fx.rng);
                magic::with(&mut fx.commands, move |m| m.soul_cage(p));
                n += 1;
            }
            if n > 0 {
                if let Ok(mut a) = auras.get_mut(pe) {
                    a.apply(Aura::new("soul_cage", "Seelenkäfig", AuraKind::Shield(unit.max_hp * 0.06 * n as f32), 10.0, School::Shadow, Glyph::Cage, true));
                }
            }
            let r = d.radius;
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Shadow, r, 0.25, 1.4).on_ground().style(magic::seal::style::RUNES).colour(Vec3::new(1.2, 1.1, 1.6)).spin(-1.0).strength(1.0), Transform::from_translation(pos), None);
            fx.shake.add(0.4);
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("death_skeleton", pos));
            fx.sfx.write(Sfx::at("cast_shadow", pos));
        }
        // ============================================================ Totenbeschwörer · Pestsäer
        Ab::PlagueSeed => {
            let t = target?;
            if let Ok(mut a) = auras.get_mut(t) {
                a.apply(plague_seed(pe, amt / d.duration * 1.5, d.duration));
            }
            let dir = (tpos + Vec3::Y - hand).normalize_or(facing);
            magic::with(&mut fx.commands, move |m| {
                m.release(hand, dir, School::Nature);
                m.plague_seed_sig(tpos);
            });
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("slime", tpos));
        }
        Ab::PlagueBurst => {
            let virulent = super::abilities::talent_flag(c, TalentFlag::Virulence);
            let mut hit = Vec::new();
            for (e, p) in enemies_near(others, pos, d.radius) {
                let Ok(mut a) = auras.get_mut(e) else { continue };
                let dots = own_dots(&a, pe);
                if dots.is_empty() {
                    continue;
                }
                // (what the plagues would still have done, ticking on to their end)
                let left: f32 = dots.iter().map(|x| if let AuraKind::Dot(per) = x.kind { per * (x.remaining / x.interval.max(0.1)).floor() } else { 0.0 }).sum();
                a.0.retain(|x| !(x.src == Some(pe) && matches!(x.kind, AuraKind::Dot(_))));
                let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                fx.dmg.write(DamageMsg::new(pe, e, amount + left * 0.6, School::Nature, DmgKind::Direct, crit));
                hit.push(p);
            }
            if hit.is_empty() {
                return fail(fx, "Keine Eurer Seuchen in Reichweite.");
            }
            if virulent {
                heal(fx, pe, pe, unit.max_hp * 0.02 * hit.len() as f32, School::Nature);
            }
            magic::with(&mut fx.commands, move |m| m.plague_burst(pos, &hit));
            fx.shake.add(0.35);
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("slime", pos));
            fx.sfx.write(Sfx::at("explosion", pos));
        }
        Ab::GreatPlague => {
            // (only foes already fighting, or close by: across its whole reach it went through walls and woke every
            // pack of a dungeon at once)
            let mut near = enemies_near(others, pos, d.radius);
            near.retain(|(e, p)| p.distance(pos) <= 15.0 || others.get(*e).is_ok_and(|o| o.2.in_combat()));
            if near.is_empty() {
                return fail(fx, "Kein Gegner in Reichweite.");
            }
            // (every kind of plague the hero has on any foe about them, the strongest of each)
            let mut kinds: Vec<Aura> = Vec::new();
            for (e, _) in &near {
                if let Ok(a) = auras.get(*e) {
                    for x in own_dots(&a, pe) {
                        let per = |a: &Aura| if let AuraKind::Dot(p) = a.kind { p / a.interval.max(0.1) } else { 0.0 };
                        match kinds.iter_mut().find(|k| k.id == x.id) {
                            Some(k) if per(&x) > per(k) => *k = x,
                            Some(_) => {}
                            None => kinds.push(x),
                        }
                    }
                }
            }
            if kinds.is_empty() {
                let seed = def(Ab::PlagueSeed);
                kinds.push(plague_seed(pe, base_amount(Ab::PlagueSeed, stats, class) / seed.duration * 1.5, seed.duration));
            }
            let mut spots = Vec::new();
            for (e, p) in &near {
                if let Ok(mut a) = auras.get_mut(*e) {
                    for k in &kinds {
                        let mut x = k.clone();
                        x.duration = d.duration;
                        x.remaining = d.duration;
                        x.interval = (k.interval * 0.5).max(0.25);
                        x.tick = 0.0;
                        a.apply(x);
                    }
                }
                spots.push(*p);
            }
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.great_plague(pos, r, &spots));
            fx.shake.add(0.4);
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("slime", pos));
            fx.sfx.write(Sfx::at("cast_nature", pos));
        }
        _ => return None,
    }
    Some(true)
}

/// A channelled specialisation ability's tick (the `n`th, from 1). False: not one of theirs.
#[allow(clippy::too_many_arguments)]
pub fn channel_tick(ab: Ab, n: u32, pe: Entity, ptf: &Transform, stats: &Stats, c: &Character, target: Option<Entity>, others: &Query<(Entity, &GlobalTransform, &Unit), impl bevy::ecs::query::QueryFilter>, fx: &mut Fx) -> bool {
    let Some(ticks) = channel_ticks(ab) else { return false };
    let Some(t) = target else { return true };
    let Ok((_, gt, tu)) = others.get(t) else { return true };
    let tpos = gt.translation();
    let pos = ptf.translation;
    match ab {
        Ab::HundredCuts => {
            // (the last cut always finds its mark)
            let (amount, crit) = dmg_roll(ab, stats, c.class, &mut fx.rng, if n >= ticks { 1000.0 } else { 0.0 });
            fx.dmg.write(DamageMsg::new(pe, t, amount, School::Physical, DmgKind::Melee, crit));
            let dir = (tpos - pos).with_y(0.0).normalize_or(Vec3::Z);
            let (from, at, k) = (pos + Vec3::Y * 1.15, tpos + Vec3::Y * tu.height * 0.5, n);
            magic::with(&mut fx.commands, move |m| m.hundred_cuts(from, dir, at, k, crit));
            if n >= ticks {
                fx.hitstop.t = 0.08;
                fx.shake.add(0.4);
                fx.sfx.write(Sfx::at("crit", tpos));
            } else {
                fx.sfx.write(Sfx::at(if n % 2 == 0 { "swing_1" } else { "swing_2" }, pos));
            }
        }
        Ab::StarBeam => {
            let (amount, crit) = dmg_roll(ab, stats, c.class, &mut fx.rng, 0.0);
            fx.dmg.write(DamageMsg::new(pe, t, amount, School::Arcane, DmgKind::Direct, crit));
            for (e, _) in enemies_near(others, tpos, def(ab).radius) {
                if e != t {
                    fx.dmg.write(DamageMsg::new(pe, e, amount * 0.5, School::Arcane, DmgKind::Direct, false));
                }
            }
            let hand = pos + Vec3::Y * 1.6;
            magic::with(&mut fx.commands, move |m| m.star_beam(hand, tpos));
            if n == 1 || n % 3 == 0 {
                fx.sfx.write(Sfx::at("impact_arcane", tpos));
            }
        }
        _ => {}
    }
    true
}

/// Bone spikes rising out of the ground about a field (a wall, a cage): white cones, leaning a little.
fn spikes(commands: &mut Commands, meshes: &mut Assets<Mesh>, pa: &ProcAssets, parent: Entity, at: Vec<Vec3>, height: f32, rng: &mut Rng) {
    let mesh = meshes.add(crate::world::meshgen::cone(0.22, 1.0, 7));
    let tip = meshes.add(crate::world::meshgen::cone(0.12, 0.5, 6));
    commands.entity(parent).with_children(|c| {
        for p in at {
            let h = height * rng.range(1.2, 2.1);
            let lean = Quat::from_euler(EulerRot::XYZ, rng.range(-0.25, 0.25), rng.range(0.0, 6.28), rng.range(-0.25, 0.25));
            c.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(pa.mat.clone()), Transform::from_translation(p + Vec3::Y * h * 0.5).with_rotation(lean).with_scale(Vec3::new(1.0, h, 1.0))));
            let side = Vec3::new(rng.range(-0.3, 0.3), 0.0, rng.range(-0.3, 0.3));
            c.spawn((Mesh3d(tip.clone()), MeshMaterial3d(pa.mat.clone()), Transform::from_translation(p + side + Vec3::Y * 0.25).with_rotation(lean.inverse())));
        }
    });
}

// ---------------------------------------------------------------- systems

/// The hero's recent past (for the leap back in time): where they stood, with how much life and mana. (The second
/// player's hero's in a game for two as well, kept with their own.)
fn record_history(time: Res<Time>, mut st: ResMut<SpecState>, mut second: ResMut<PartnerSpec>, player: Query<(&Transform, &Unit), With<Player>>, partner: Query<(&Transform, &Unit), With<super::PlayerTwo>>, mut acc: Local<[f32; 2]>) {
    let now = time.elapsed_secs();
    let dt = time.delta_secs();
    if let Ok((tf, u)) = player.single() {
        remember(&mut st, &mut acc[0], now, dt, tf, u);
    }
    if let Ok((tf, u)) = partner.single() {
        remember(&mut second.0, &mut acc[1], now, dt, tf, u);
    }
}

fn remember(st: &mut SpecState, acc: &mut f32, now: f32, dt: f32, tf: &Transform, u: &Unit) {
    *acc += dt;
    if *acc < 0.1 && !st.history.is_empty() {
        return;
    }
    *acc = 0.0;
    if u.dead {
        st.history.clear();
        return;
    }
    st.history.push_back((now, tf.translation, u.hp, u.res));
    while st.history.front().is_some_and(|h| now - h.0 > 5.0) {
        st.history.pop_front();
    }
}

/// Things that come a moment after their ability: bolts sent on, magic drawn then.
fn delays(mut commands: Commands, time: Res<Time>, vfx: Res<vfx::VfxAssets>, mut q: Query<(Entity, &mut SpecDelay)>, mut m: ResMut<MagicFx>, targets: Query<&Unit>) {
    for (e, mut d) in &mut q {
        d.t -= time.delta_secs();
        if d.t > 0.0 {
            continue;
        }
        match &mut d.act {
            Delayed::Bolt(b) => {
                if let Some(b) = b.take() {
                    if targets.get(b.target).is_ok_and(|u| !u.dead) {
                        let style = b.style;
                        let school = b.school;
                        let p = spawn_projectile(&mut commands, &vfx, b);
                        // (a shield bouncing on, or a shadow arrow's echo: a ghost of the arrow)
                        let trail = match school {
                            School::Holy => magic::spells::Trail::of(Ab::ShieldThrow, school, style, 0.7),
                            School::Shadow => magic::spells::Trail::of(Ab::ShadowArrow, school, style, 0.4),
                            _ => magic::spells::Trail::new(school, style, 0.7),
                        };
                        commands.entity(p).try_insert(trail);
                    }
                }
            }
            Delayed::Fx(f) => {
                if let Some(f) = f.take() {
                    f(&mut m);
                }
            }
        }
        commands.entity(e).try_despawn();
    }
}

/// Foes held in time keep what they take, and take it again (half, or all with Nachhall) when the hold ends.
fn stasis_tick(
    mut commands: Commands,
    time: Res<Time>,
    character: Res<Character>,
    mut done: MessageReader<DamageDone>,
    mut q: Query<(Entity, &mut Stasis, &GlobalTransform, &Unit)>,
    mut dmg: MessageWriter<DamageMsg>,
    mut sfx: MessageWriter<Sfx>,
    mut m: ResMut<MagicFx>,
) {
    for d in done.read() {
        if d.kind == DmgKind::Heal {
            continue;
        }
        if let Ok((_, mut s, _, _)) = q.get_mut(d.dst) {
            s.stored += d.amount + d.absorbed;
        }
    }
    let all = super::abilities::talent_flag(&character, TalentFlag::TimeEcho);
    for (e, mut s, gt, u) in &mut q {
        s.left -= time.delta_secs();
        if s.left > 0.0 && !u.dead {
            continue;
        }
        commands.entity(e).try_remove::<Stasis>();
        if u.dead {
            continue;
        }
        // (base is the rolled amount, a critical hit already in it)
        let amount = s.base + s.stored * if all { 1.0 } else { 0.5 };
        dmg.write(DamageMsg::new(s.owner, e, amount, School::Arcane, DmgKind::Direct, s.crit));
        let at = gt.translation() + Vec3::Y * u.height * 0.5;
        m.stasis_release(at);
        sfx.write(Sfx::at("explosion", at));
    }
}

/// The fields of the specialisations at work.
#[allow(clippy::type_complexity)]
fn fields_tick(
    mut commands: Commands,
    time: Res<Time>,
    mut fields: Query<(Entity, &mut SpecField, &mut Transform), Without<Caster>>,
    heroes: Query<(Entity, &Transform, &Unit, Has<Player>), With<Caster>>,
    units: Query<(Entity, &GlobalTransform, &Unit), Without<Player>>,
    mut auras: Query<&mut Auras>,
    mut knock: Query<&mut Knockback>,
    mut dmg: MessageWriter<DamageMsg>,
    mut sfx: MessageWriter<Sfx>,
    mut m: ResMut<MagicFx>,
    mut rng: ResMut<Rng>,
    mut shake: ResMut<vfx::Shake>,
) {
    let dt = time.delta_secs();
    // (the first player's hero: the second player's is among `units`, one of the allies)
    let hero = heroes.iter().find(|h| h.3).map(|h| (h.0, h.1, h.2));
    for (e, mut f, mut tf) in &mut fields {
        f.left -= dt;
        f.tick -= dt;
        let age = f.life - f.left;
        // (fields about the hero go with them)
        if matches!(f.kind, FieldKind::BoneStorm | FieldKind::ThunderCrown) {
            match heroes.get(f.owner) {
                Ok((_, ptf, pu, _)) if !pu.dead => tf.translation = ptf.translation,
                _ => f.left = 0.0,
            }
        }
        // (walls and cages of bone rise fast and sink at their end)
        if matches!(f.kind, FieldKind::BoneWall { .. } | FieldKind::Cage) {
            let up = (age / 0.18).min(1.0) * (f.left / 0.35).clamp(0.0, 1.0);
            tf.scale = Vec3::new(1.0, up.max(0.02), 1.0);
        }
        let c = tf.translation;
        let foes = || units.iter().filter(|(_, _, u)| u.faction == Faction::Hostile && !u.dead);
        let roll = |rng: &mut Rng, amount: f32, crit: f32| {
            let crit = rng.chance(crit);
            (amount * rng.range(0.92, 1.08) * if crit { CRIT_MULT } else { 1.0 }, crit)
        };
        match f.kind {
            FieldKind::Grove => {
                m.grove_air(c, f.radius, dt);
                if f.tick <= 0.0 {
                    f.tick = f.every;
                    let mut healed = Vec::new();
                    if let Some((pe, ptf, pu)) = hero {
                        if !pu.dead && flat(ptf.translation - c).length() <= f.radius {
                            dmg.write(DamageMsg { src: Some(f.owner), dst: pe, amount: f.amount, school: School::Nature, kind: DmgKind::Heal, crit: false, quiet: false });
                            healed.push(ptf.translation);
                        }
                    }
                    for (u, g, unit) in units.iter() {
                        if unit.faction == Faction::Ally && !unit.dead && flat(g.translation() - c).length() <= f.radius {
                            dmg.write(DamageMsg { src: Some(f.owner), dst: u, amount: f.amount, school: School::Nature, kind: DmgKind::Heal, crit: false, quiet: true });
                            healed.push(g.translation());
                        }
                    }
                    for (u, g, _) in foes() {
                        if flat(g.translation() - c).length() <= f.radius {
                            if let Ok(mut a) = auras.get_mut(u) {
                                a.apply(Aura::new("grove_slow", "Blütenhain", AuraKind::Slow(0.3), f.every + 0.6, School::Nature, Glyph::Tree, false).from(f.owner));
                            }
                        }
                    }
                    m.grove_pulse(c, f.radius, &healed);
                }
            }
            FieldKind::BoneWall { a, b } => {
                if f.tick <= 0.0 && f.left > 0.3 {
                    f.tick = f.every;
                    for (u, g, unit) in foes() {
                        if off_segment(g.translation(), a, b) <= 1.1 + unit.radius {
                            let (amount, crit) = roll(&mut rng, f.amount, f.crit);
                            dmg.write(DamageMsg::new(f.owner, u, amount, School::Physical, DmgKind::Direct, crit));
                            if let Ok(mut au) = auras.get_mut(u) {
                                au.apply(Aura::new("bone_wall", "Knochenwall", AuraKind::Root, f.every + 0.3, School::Physical, Glyph::Spikes, false).from(f.owner));
                            }
                            m.blow(g.translation() + Vec3::Y * 0.8, 0.2);
                        }
                    }
                }
                if f.left <= 0.0 {
                    m.dust_ring(c, f.radius, 0.7);
                }
            }
            FieldKind::BoneStorm => {
                m.bone_storm(c, f.radius, age, dt);
                if f.tick <= 0.0 {
                    f.tick = f.every;
                    let mut n = 0;
                    for (u, g, _) in foes() {
                        if flat(g.translation() - c).length() <= f.radius {
                            let (amount, crit) = roll(&mut rng, f.amount, f.crit);
                            dmg.write(DamageMsg::new(f.owner, u, amount, School::Shadow, DmgKind::Direct, crit));
                            m.blow(g.translation() + Vec3::Y * 0.9, 0.15);
                            n += 1;
                        }
                    }
                    // (each splinter that strikes thickens the shield of bone about the hero, up to a fifth of their life)
                    if let Some((pe, _, pu)) = hero.filter(|h| h.0 == f.owner && n > 0) {
                        if let Ok(mut a) = auras.get_mut(pe) {
                            let cap = pu.max_hp * 0.2;
                            let have = a.0.iter().find(|x| x.id == "bone_storm_shield").and_then(|x| if let AuraKind::Shield(s) = x.kind { Some(s) } else { None }).unwrap_or(0.0);
                            let s = (have + pu.max_hp * 0.01 * n as f32).min(cap);
                            a.apply(Aura::new("bone_storm_shield", "Knochenschild", AuraKind::Shield(s), 10.0, School::Shadow, Glyph::Orbit, true));
                        }
                        sfx.write(Sfx::at("hit_1", c));
                    }
                }
            }
            FieldKind::Cage => {}
            FieldKind::BlackStar => {
                m.black_star(c, f.radius, age / f.life, dt);
                // (every foe in reach is drawn in toward its heart, the harder the nearer the end)
                for (u, g, _) in foes() {
                    let to = flat(c - g.translation());
                    if to.length() <= f.radius && to.length() > 0.8 {
                        if let Ok(mut k) = knock.get_mut(u) {
                            let d = Vec3::new(to.x, 0.0, to.y).normalize_or_zero();
                            k.0 = d * (4.0 + 6.0 * age / f.life).min(to.length() * 4.0);
                        }
                    }
                }
                if f.left <= 0.0 {
                    let mut hits = Vec::new();
                    for (u, g, _) in foes() {
                        if flat(g.translation() - c).length() <= f.radius {
                            let (amount, crit) = roll(&mut rng, f.amount, f.crit);
                            dmg.write(DamageMsg::new(f.owner, u, amount, School::Arcane, DmgKind::Direct, crit));
                            hits.push(g.translation());
                        }
                    }
                    m.black_star_collapse(c, f.radius, &hits);
                    shake.add(0.7);
                    sfx.write(Sfx::at("explosion", c));
                }
            }
            FieldKind::ThunderCrown => {
                m.thunder_crown(c, dt);
                if f.tick <= 0.0 {
                    f.tick = f.every;
                    let list: Vec<(Entity, Vec3, f32)> = foes().filter(|(_, g, _)| flat(g.translation() - c).length() <= f.radius).map(|(u, g, unit)| (u, g.translation(), unit.height)).collect();
                    if !list.is_empty() {
                        let (u, p, h) = list[rng.range(0.0, list.len() as f32 - 0.001) as usize];
                        let (amount, crit) = roll(&mut rng, f.amount, f.crit);
                        dmg.write(DamageMsg::new(f.owner, u, amount, School::Nature, DmgKind::Direct, crit));
                        m.lightning(c + Vec3::new(rng.range(-3.0, 3.0), 18.0, rng.range(-3.0, 3.0)), p + Vec3::Y * h * 0.6, magic::spells::BOLT_BLUE, 0.0, true);
                        m.zap_burst(p + Vec3::Y * h * 0.5, 0.3);
                        sfx.write(Sfx::at("lightning", p));
                    }
                }
            }
        }
        if f.left <= 0.0 {
            commands.entity(e).try_despawn();
        }
    }
}

/// The ball of lightning: on its way it sparks at every foe near it, at its target it bursts.
#[allow(clippy::type_complexity)]
fn orbs_tick(
    mut commands: Commands,
    time: Res<Time>,
    mut orbs: Query<(Entity, &mut SpecOrb, &mut Transform)>,
    units: Query<(Entity, &GlobalTransform, &Unit), Without<SpecOrb>>,
    mut dmg: MessageWriter<DamageMsg>,
    mut sfx: MessageWriter<Sfx>,
    mut m: ResMut<MagicFx>,
    mut rng: ResMut<Rng>,
    mut shake: ResMut<vfx::Shake>,
) {
    let dt = time.delta_secs();
    for (e, mut o, mut tf) in &mut orbs {
        o.age += dt;
        let aim = units.get(o.target).ok().filter(|t| !t.2.dead).map(|t| t.1.translation() + Vec3::Y * t.2.height * 0.55);
        let here = tf.translation;
        let arrived = match aim {
            Some(a) => {
                let to = a - here;
                let step = o.speed * dt;
                if to.length() <= step.max(0.5) {
                    true
                } else {
                    // (it drifts, wavering a little as it goes)
                    let side = Vec3::new((o.age * 9.0).sin(), (o.age * 7.0).cos() * 0.5, 0.0) * 0.6 * dt;
                    tf.translation += to.normalize() * step + side;
                    false
                }
            }
            None => true,
        } || o.age > 6.0;
        o.zap -= dt;
        if o.zap <= 0.0 && !arrived {
            o.zap = 0.3;
            for (u, g, unit) in units.iter() {
                if unit.faction == Faction::Hostile && !unit.dead && g.translation().distance(here) <= 4.5 {
                    dmg.write(DamageMsg { src: Some(o.owner), dst: u, amount: o.zap_amount * rng.range(0.9, 1.1), school: School::Nature, kind: DmgKind::Direct, crit: false, quiet: false });
                    m.lightning(here, g.translation() + Vec3::Y * unit.height * 0.5, magic::spells::BOLT_BLUE, 0.0, false);
                }
            }
        }
        if arrived {
            let at = tf.translation;
            let mut hits = Vec::new();
            for (u, g, unit) in units.iter() {
                if unit.faction == Faction::Hostile && !unit.dead && g.translation().distance(at) <= o.radius + unit.radius {
                    let first = Some(u) == Some(o.target);
                    dmg.write(DamageMsg::new(o.owner, u, o.amount * if first { 1.0 } else { 0.9 }, School::Nature, DmgKind::Direct, o.crit && first));
                    hits.push(g.translation() + Vec3::Y * unit.height * 0.5);
                }
            }
            m.ball_lightning_burst(at, o.radius, &hits);
            shake.add(0.35);
            sfx.write(Sfx::at("explosion", at));
            commands.entity(e).try_despawn();
        }
    }
}

/// The ancestors' spirits heal whom they stand by.
#[allow(clippy::type_complexity)]
fn healers_tick(
    time: Res<Time>,
    mut healers: Query<(&mut Healer, &GlobalTransform, &Pet, &Unit)>,
    friends: Query<(Entity, &GlobalTransform, &Unit), Without<Healer>>,
    mut dmg: MessageWriter<DamageMsg>,
    mut m: ResMut<MagicFx>,
) {
    for (mut h, gt, pet, u) in &mut healers {
        if u.dead {
            continue;
        }
        h.t -= time.delta_secs();
        if h.t > 0.0 {
            continue;
        }
        h.t = h.every;
        let at = gt.translation();
        let mut to = Vec::new();
        for (e, g, fu) in friends.iter() {
            let friend = e == pet.owner || matches!(fu.faction, Faction::Ally | Faction::Player);
            if friend && !fu.dead && g.translation().distance(at) <= h.radius && fu.hp < fu.max_hp {
                dmg.write(DamageMsg { src: Some(pet.owner), dst: e, amount: h.amount, school: School::Holy, kind: DmgKind::Heal, crit: false, quiet: e != pet.owner });
                to.push(g.translation() + Vec3::Y * fu.height * 0.6);
            }
        }
        m.ancestor_heal(at + Vec3::Y * 1.4, &to);
    }
}

/// What the specialisations answer to: blows dealt and taken, healing, deaths; the hero's own lasting effects (the
/// ward, the bloom, the bastion) and the passive talents of the ways' trees.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn reactions(
    mut commands: Commands,
    time: Res<Time>,
    character: Res<Character>,
    mut st: ResMut<SpecState>,
    mut done: MessageReader<DamageDone>,
    mut died: MessageReader<Died>,
    mut player: Query<(Entity, &Transform, &mut Unit, &Stats), With<Player>>,
    units: Query<(Entity, &GlobalTransform, &Unit), Without<Player>>,
    pets: Query<&Pet>,
    mut auras: Query<&mut Auras>,
    mut dmg: MessageWriter<DamageMsg>,
    mut sfx: MessageWriter<Sfx>,
    mut m: ResMut<MagicFx>,
    mut rng: ResMut<Rng>,
    mut extra: SpecExtra,
) {
    let dt = time.delta_secs();
    let Ok((pe, ptf, mut pu, stats)) = player.single_mut() else {
        for _ in done.read() {}
        for _ in died.read() {}
        return;
    };
    let c = &*character;
    let flag = |f: TalentFlag| super::abilities::talent_flag(c, f);
    st.counter_cd -= dt;
    st.guard_cd -= dt;
    let pos = ptf.translation;
    let (riposte, wall, bastion) = auras.get(pe).map(|a| (a.has("riposte"), a.has("shield_wall"), a.has("iron_bastion"))).unwrap_or_default();
    let reprisal = flag(TalentFlag::IronReprisal);
    let (fencer, starfall, bond, over, scent) = (flag(TalentFlag::FencerFlow), flag(TalentFlag::Starfall), flag(TalentFlag::PackBond), flag(TalentFlag::Overcharge), flag(TalentFlag::BloodScent));
    for d in done.read() {
        // ---- taken
        if d.dst == pe && d.kind != DmgKind::Heal {
            if let Some(src) = d.src.filter(|s| units.get(*s).is_ok_and(|u| u.2.faction == Faction::Hostile && !u.2.dead)) {
                let at = units.get(src).map(|u| u.1.translation()).unwrap_or(pos);
                // (the counter-stance: a riposte for a blow, one every 0.4 seconds)
                if riposte && d.kind == DmgKind::Melee && st.counter_cd <= 0.0 {
                    st.counter_cd = 0.4;
                    let (amount, crit) = dmg_roll(Ab::Riposte, stats, c.class, &mut rng, 0.0);
                    dmg.write(DamageMsg::new(pe, src, amount, School::Physical, DmgKind::Melee, crit));
                    let dir = (at - pos).with_y(0.0).normalize_or(Vec3::Z);
                    m.riposte_strike(pos + Vec3::Y * 1.1, dir, at + Vec3::Y * 1.0);
                    sfx.write(Sfx::at("hit_metal", pos));
                }
                // (a wall that strikes back: the shield wall with Vergeltung, the iron bastion)
                let back = if bastion { 0.25 } else { 0.0 } + if wall && reprisal { 0.3 } else { 0.0 };
                if back > 0.0 && d.amount + d.absorbed > 0.5 {
                    dmg.write(DamageMsg { src: Some(pe), dst: src, amount: (d.amount + d.absorbed) * back, school: School::Holy, kind: DmgKind::Direct, crit: false, quiet: false });
                    m.holy_burst(at + Vec3::Y * 1.0, 0.15);
                }
            }
            if st.ward.is_some() {
                if let Some(w) = st.ward.as_mut() {
                    w.1 += d.absorbed;
                }
            }
        }
        // ---- dealt
        let mine = d.src == Some(pe);
        let my_pet = d.src.is_some_and(|s| pets.get(s).is_ok_and(|p| p.owner == pe));
        if d.kind == DmgKind::Heal || d.dst == pe || d.amount <= 0.0 {
            continue;
        }
        let Ok((_, dgt, du)) = units.get(d.dst) else { continue };
        if du.faction != Faction::Hostile {
            continue;
        }
        let dpos = dgt.translation();
        if mine && fencer && d.kind == DmgKind::Melee && d.crit {
            st.shorten.push((Ab::BladeRush, 2.0));
        }
        if mine && starfall && d.crit && d.school == School::Arcane && d.kind != DmgKind::Periodic {
            let mut g = GroundEffect::new(pe, Faction::Player, dpos, 3.0, d.amount * 0.3, School::Arcane);
            g.delay = 0.45;
            g.vfx_scale = 0.6;
            g.look = GroundLook::Auto;
            commands.spawn((g, DespawnOnExit(AppState::Playing)));
            m.falling_star(dpos, 0.45, 0.6);
        }
        if my_pet && bond && d.kind == DmgKind::Melee && units.get(d.src.unwrap()).is_ok_and(|u| matches!(u.2.name.as_str(), "Geisterwolf" | "Geisterbär")) && !pu.dead {
            dmg.write(DamageMsg { src: Some(pe), dst: pe, amount: pu.max_hp * 0.01, school: School::Nature, kind: DmgKind::Heal, crit: false, quiet: true });
        }
        if mine && over && d.school == School::Nature && d.kind == DmgKind::Direct && rng.chance(0.15) {
            let next = units
                .iter()
                .filter(|(e, g, u)| *e != d.dst && u.faction == Faction::Hostile && !u.dead && g.translation().distance(dpos) <= 10.0)
                .min_by(|a, b| a.1.translation().distance(dpos).partial_cmp(&b.1.translation().distance(dpos)).unwrap());
            if let Some((n, ng, nu)) = next {
                dmg.write(DamageMsg::new(pe, n, d.amount * 0.5, School::Nature, DmgKind::Direct, false));
                m.lightning(dpos + Vec3::Y * du.height * 0.6, ng.translation() + Vec3::Y * nu.height * 0.6, magic::spells::BOLT_BLUE, 0.0, false);
            }
        }
        if mine && scent && d.kind == DmgKind::Melee {
            let bleeding = auras.get(d.dst).is_ok_and(|a| a.0.iter().any(|x| x.src == Some(pe) && x.school == School::Physical && matches!(x.kind, AuraKind::Dot(_))));
            if bleeding {
                dmg.write(DamageMsg { src: Some(pe), dst: d.dst, amount: d.amount * 0.15, school: School::Physical, kind: DmgKind::Direct, crit: false, quiet: true });
            }
        }
    }
    // ---- deaths: the plague leaps on, a marked foe gives back, the dead rise for the bone lord
    let virulent = flag(TalentFlag::Virulence);
    let harvest = flag(TalentFlag::ShadowHarvest);
    let grave = flag(TalentFlag::Gravedigger);
    for x in died.read() {
        if x.entity == pe {
            continue;
        }
        let Ok((_, xg, xu)) = units.get(x.entity) else { continue };
        if xu.faction != Faction::Hostile {
            continue;
        }
        let at = xg.translation();
        let (seed, marked) = auras
            .get(x.entity)
            .map(|a| (a.0.iter().find(|s| s.id == "plague_seed" && s.src == Some(pe)).cloned(), a.0.iter().any(|s| s.id == "death_mark" && s.src == Some(pe))))
            .unwrap_or((None, false));
        if let Some(seed) = seed {
            let mut near: Vec<(Entity, Vec3, f32)> = units
                .iter()
                .filter(|(e, g, u)| *e != x.entity && u.faction == Faction::Hostile && !u.dead && g.translation().distance(at) <= def(Ab::PlagueSeed).radius)
                .map(|(e, g, u)| (e, g.translation(), u.height))
                .collect();
            near.sort_by(|a, b| a.1.distance(at).partial_cmp(&b.1.distance(at)).unwrap());
            let to: Vec<Vec3> = near.iter().take(if virulent { 4 } else { 2 }).map(|n| n.1 + Vec3::Y * n.2 * 0.6).collect();
            for (e, _, _) in near.into_iter().take(if virulent { 4 } else { 2 }) {
                if let Ok(mut a) = auras.get_mut(e) {
                    let mut s = seed.clone();
                    s.remaining = s.duration;
                    s.tick = 0.0;
                    a.apply(s);
                }
            }
            m.plague_leap(at + Vec3::Y, &to);
        }
        if marked {
            pu.res = (pu.res + 30.0).min(pu.max_res);
            if harvest {
                st.ready.push(Ab::ShadowArrow);
                st.ready.push(Ab::KillShot);
            }
            m.shadow_burst(at + Vec3::Y, 0.6);
        }
        if grave && at.distance(pos) <= 15.0 && rng.chance(0.3) {
            let hit = base_amount(Ab::RaiseSkeleton, stats, c.class);
            classes::spawn_minion(&mut commands, &mut extra.meshes, &extra.pa, &extra.server, pe, at, c.level, stats, MinionKind::Skeleton, hit, Some(20.0));
            m.dust_ring(at, 1.5, 0.8);
            m.shadow_burst(at + Vec3::Y * 0.4, 0.4);
            sfx.write(Sfx::at("aggro_undead", at));
        }
    }
    if pu.dead {
        st.ward = None;
        st.bloom = None;
        return;
    }
    let Ok(mut a) = auras.get_mut(pe) else { return };
    // ---- the bastion: neither stun nor hold
    if bastion {
        a.0.retain(|x| !(matches!(x.kind, AuraKind::Stun | AuraKind::Root) && !x.beneficial));
    }
    // ---- the ancestors' ward: once broken or faded, it bursts for what it caught, and what was left heals
    if let Some((full, caught, mult)) = st.ward {
        if !a.has("ancestral_ward") {
            st.ward = None;
            let caught = caught.min(full);
            let left = (full - caught).max(0.0);
            let mut hits = Vec::new();
            if caught > 1.0 {
                for (e, g, u) in units.iter() {
                    if u.faction == Faction::Hostile && !u.dead && flat(g.translation() - pos).length() <= def(Ab::AncestralWard).radius {
                        dmg.write(DamageMsg::new(pe, e, caught * mult, School::Holy, DmgKind::Direct, false));
                        hits.push(g.translation());
                    }
                }
            }
            if left > 1.0 {
                dmg.write(DamageMsg { src: Some(pe), dst: pe, amount: left, school: School::Holy, kind: DmgKind::Heal, crit: false, quiet: false });
            }
            m.ancestral_ward_burst(pos, def(Ab::AncestralWard).radius, &hits);
            sfx.write(Sfx::at("impact_holy", pos));
        }
    }
    // ---- the life bloom: after its time, or at once when life runs low
    if let Some((left, amount)) = st.bloom.as_mut() {
        *left -= dt;
        if *left <= 0.0 || pu.hp_frac() < 0.35 || !a.has("lifebloom") {
            let amount = *amount;
            st.bloom = None;
            a.remove("lifebloom");
            dmg.write(DamageMsg { src: Some(pe), dst: pe, amount, school: School::Nature, kind: DmgKind::Heal, crit: false, quiet: false });
            m.bloom_burst(pos);
            sfx.write(Sfx::at("heal", pos));
        }
    }
    // ---- the ancestors' guard: a shield when life runs low, once a minute
    if flag(TalentFlag::AncestralGuard) && st.guard_cd <= 0.0 && pu.hp_frac() < 0.3 {
        st.guard_cd = 60.0;
        a.apply(Aura::new("ancestral_guard", "Ahnenwacht", AuraKind::Shield(pu.max_hp * 0.2), 10.0, School::Holy, Glyph::Ward, true));
        m.ancestral_ward(pos);
        sfx.write(Sfx::at("shield", pos));
    }
    // ---- cooldowns readied or shortened
    if !st.ready.is_empty() || !st.shorten.is_empty() {
        if let Ok(mut cs) = extra.caster.single_mut() {
            for ab in st.ready.drain(..) {
                cs.cooldowns.remove(&ab);
            }
            for (ab, s) in st.shorten.drain(..) {
                if let Some(v) = cs.cooldowns.get_mut(&ab) {
                    *v = (*v - s).max(0.0);
                }
            }
        }
    }
}

/// Healing beyond the full becomes a shield (Überfluss): what was asked for the hero this frame against what came.
fn overgrowth(
    character: Res<Character>,
    mut st: ResMut<SpecState>,
    mut asked: MessageReader<DamageMsg>,
    mut done: MessageReader<DamageDone>,
    mut player: Query<(Entity, &Unit, &mut Auras), With<Player>>,
) {
    let on = super::abilities::talent_flag(&character, TalentFlag::Overgrowth);
    let Ok((pe, pu, mut a)) = player.single_mut() else {
        for _ in asked.read() {}
        for _ in done.read() {}
        return;
    };
    let asked_heal: f32 = asked.read().filter(|m| m.dst == pe && m.kind == DmgKind::Heal && m.amount > 0.0).map(|m| m.amount).sum();
    let healed: f32 = done.read().filter(|d| d.dst == pe && d.kind == DmgKind::Heal).map(|d| d.amount).sum();
    if !on || pu.dead || pu.hp < pu.max_hp - 0.5 || asked_heal <= healed + 0.5 {
        return;
    }
    let cap = pu.max_hp * 0.15;
    let have = a.0.iter().find(|x| x.id == "overgrowth").and_then(|x| if let AuraKind::Shield(s) = x.kind { Some(s) } else { None }).unwrap_or(0.0);
    let s = (have + asked_heal - healed).min(cap);
    if s > have + 0.5 {
        a.apply(Aura::new("overgrowth", "Überfluss", AuraKind::Shield(s), 12.0, School::Nature, Glyph::Flower, true));
        st.overflow = s;
    }
}

/// More of what the reactions work with (Bevy takes only so many parameters per system).
#[derive(bevy::ecs::system::SystemParam)]
struct SpecExtra<'w, 's> {
    caster: Query<'w, 's, &'static mut Caster, With<Player>>,
    meshes: ResMut<'w, Assets<Mesh>>,
    pa: Res<'w, ProcAssets>,
    server: Res<'w, AssetServer>,
}

/// Fields and orbs end with the minions of a hero who has left the world (a fresh start of the game clears them).
fn clear_state(mut st: ResMut<SpecState>, mut second: ResMut<PartnerSpec>) {
    *st = SpecState::default();
    second.0 = SpecState::default();
}

pub struct SpecsPlugin;

impl Plugin for SpecsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpecState>()
            .init_resource::<PartnerSpec>()
            .add_systems(OnEnter(AppState::Playing), clear_state)
            .add_systems(
                Update,
                (record_history, delays, fields_tick, orbs_tick, healers_tick).in_set(CombatSet::Act).run_if(in_state(AppState::Playing).and_then(sim_running)),
            )
            .add_systems(Update, (stasis_tick, reactions, overgrowth).chain().in_set(CombatSet::React).run_if(in_state(AppState::Playing).and_then(sim_running)));
    }
}

#[cfg(test)]
mod tests {
    use super::super::abilities::{effective_cast, effective_cooldown, talent_flag};
    use super::*;
    use crate::data::specs::{spec_talents, Spec};
    use crate::data::talents::TalentEffect;

    /// Every talent of every way changes what it names, once learned to its last rank: the stat it promises, the
    /// cooldown, cast or strength of its ability, the ability it teaches; a passive one is read by this module.
    #[test]
    #[ignore = "Emberdawn 3.2: Spezialisierungen sind nicht mehr im Spiel (Fertigkeitsbaum statt Talenten), ihre Talente wirken nicht mehr"]
    fn spec_talents_change_what_they_name() {
        let src = &format!("{}{}", include_str!("specs.rs"), include_str!("mastery.rs"));
        for spec in Spec::ALL {
            let class = spec.class();
            let mut base = Character::new(0, "Probe".into(), class);
            base.level = 40;
            base.choose_spec(spec);
            let (s0, hp0, _) = crate::player::compute_stats(&base, &Auras::default());
            for t in spec_talents(spec) {
                let mut c = base.clone();
                c.talents.insert(t.id.into(), t.max_rank);
                let (s1, hp1, _) = crate::player::compute_stats(&c, &Auras::default());
                let changed = match t.effect {
                    TalentEffect::SchoolDamage(sc, _) => s1.school_mult[super::super::school_index(sc)] > s0.school_mult[super::super::school_index(sc)],
                    TalentEffect::AllDamage(_) => s1.dmg_mult > s0.dmg_mult,
                    TalentEffect::Crit(_) => s1.crit > s0.crit,
                    TalentEffect::Haste(_) => s1.haste > s0.haste,
                    TalentEffect::Health(_) => hp1 > hp0,
                    TalentEffect::Armor(_) => s1.taken_mult < s0.taken_mult,
                    TalentEffect::Regen(_) => s1.regen_mult > s0.regen_mult,
                    TalentEffect::Speed(_) => s1.speed_mult > s0.speed_mult,
                    TalentEffect::Cooldown(ab, _) => effective_cooldown(&c, ab) < effective_cooldown(&base, ab),
                    TalentEffect::CastTime(ab, _) => effective_cast(&c, ab, &s1) < effective_cast(&base, ab, &s0),
                    TalentEffect::AbilityDamage(ab, _) => base_amount(ab, &s1, class) > base_amount(ab, &s0, class),
                    TalentEffect::Grants(ab) => c.knows(ab) && !base.knows(ab),
                    TalentEffect::Refund(..) | TalentEffect::Gain(..) | TalentEffect::Mend(..) => s1.ab_use.len() > s0.ab_use.len(),
                    TalentEffect::Flag(f) => talent_flag(&c, f) && !talent_flag(&base, f) && src.matches(&format!("TalentFlag::{f:?}")).count() >= 1,
                };
                assert!(changed, "{} ({:?}): learning it changes nothing", t.id, t.effect);
            }
        }
    }

    /// Each of the ways' abilities goes out through this module (none is left to the classes' modules, which would
    /// not know it), and every channelled one has its ticks.
    #[test]
    fn every_spec_ability_is_handled() {
        let src = &format!("{}{}", include_str!("specs.rs"), include_str!("mastery.rs"));
        for spec in Spec::ALL {
            for ab in spec.def().skills {
                assert!(src.contains(&format!("Ab::{ab:?} =>")), "{ab:?}: not handled");
                if def(ab).channel > 0.0 {
                    assert!(channel_ticks(ab).or(super::super::mastery::channel_ticks(ab)).is_some(), "{ab:?}: a channel without ticks");
                }
            }
        }
    }
}
