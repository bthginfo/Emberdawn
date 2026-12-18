//! The shaman, the druid and the necromancer: what their spells do, their totems, the minions they raise and the
//! druid's shapes. (The older classes' spells are in `abilities`; this is called first and answers for these three.)

use super::abilities::{base_amount, dmg_roll, enemies_near, Fx};
use super::auras::{Aura, AuraKind, Auras};
use super::projectile::{spawn_projectile, GroundEffect, GroundLook, ProjStyle, Projectile};
use super::{DamageMsg, DmgKind, Faction, Pet, Player, Stats, Threat, ThreatMod, Unit};
use crate::assets::Anim;
use crate::audio::Sfx;
use crate::combat::ai::{AiState, Enemy, PetAi};
use crate::data::abilities::{def, form_use, Ab, Form, Glyph, TargetMode};
use crate::data::enemies::Family;
use crate::data::{CharModel, Rank, ResourceKind, School};
use crate::magic;
use crate::models::{self, AnimCtl, Look, ProcAssets, Punch};
use crate::player::{Dash, Mover};
use crate::save::Character;
use crate::states::{AppState, PlayState};
use crate::util::*;
use crate::world::meshgen::ico;
use bevy::prelude::*;

/// A minion the hero has raised or called: what it is, and how long it has left (none: until it falls).
#[derive(Component)]
pub struct Minion {
    pub kind: MinionKind,
    pub left: Option<f32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MinionKind {
    Skeleton,
    Golem,
    Treant,
    FireElemental,
    /// the specialisations': the beast binder's bear, the wild beast's pack, the ancestor speaker's ancestor
    SpiritBear,
    SpiritWolf,
    Ancestor,
    /// the spirit walker's: two wolves of frost, and their great leader
    FrostWolf,
    SpiritAlpha,
}

/// A totem standing where it was put: what it does, how long it stands, how often it acts.
#[derive(Component)]
pub struct Totem {
    pub owner: Entity,
    pub kind: TotemKind,
    pub left: f32,
    pub tick: f32,
    pub amount: f32,
    pub radius: f32,
    pub crit: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TotemKind {
    Searing,
    Earthbind,
    HealingStream,
    /// the storm herald's: lightning that leaps from foe to foe
    Storm,
    /// the stoneward's: the hero and their companions by it take less
    Stoneskin,
}

/// The druid's shape now (and so the figure shown): none, the bear, the wolf; the shaman's ghost wolf too.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Shape(pub Option<CharModel>, pub bool);

pub const BEAR: &str = "bear_form";
const WOLF: &str = "wolf_form";
pub const GHOST_WOLF: &str = "ghost_wolf";
/// How much more threat the bear's blows make than the hero's own (a shield-bearer's share: the foes stay on the bear
/// even when a companion or a summoned helper strikes as hard).
const BEAR_THREAT: f32 = 2.5;

/// The druid's shape now, read from their auras.
pub fn form_of(a: &Auras) -> Form {
    if a.has(BEAR) {
        Form::Bear
    } else if a.has(WOLF) {
        Form::Wolf
    } else {
        Form::Own
    }
}

/// Into the bear, or the wolf (and out of the other), or back into one's own shape.
pub fn set_form(a: &mut Auras, form: Form) {
    leave_shape(a);
    match form {
        Form::Own => {}
        Form::Bear => a.apply(Aura::new(BEAR, "Bärengestalt", AuraKind::DamageTaken(0.75), 3600.0, School::Nature, Glyph::Paw, true)),
        Form::Wolf => {
            a.apply(Aura::new(WOLF, "Wolfsgestalt", AuraKind::DamageDone(1.15), 3600.0, School::Nature, Glyph::Paw, true));
            a.apply(Aura::new("wolf_form_speed", "Wolfsgestalt", AuraKind::Speed(1.2), 3600.0, School::Nature, Glyph::Paw, true));
        }
    }
}

/// Back into one's own shape (a spell cast, the way back, a steed, a journey, death). The wolf's spurt ends with it.
pub fn leave_shape(a: &mut Auras) {
    a.remove(BEAR);
    a.remove(WOLF);
    a.remove("wolf_form_speed");
    a.remove("dash");
}

fn heal(fx: &mut Fx, pe: Entity, to: Entity, amount: f32) {
    fx.dmg.write(DamageMsg { src: Some(pe), dst: to, amount, school: School::Nature, kind: DmgKind::Heal, crit: false, quiet: false });
}

/// What one of the three's spells does. None: not one of theirs.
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
    let d = def(ab);
    if !matches!(d.class, crate::data::Class::Shaman | crate::data::Class::Druid | crate::data::Class::Necromancer) {
        return None;
    }
    let class = c.class;
    let pos = ptf.translation;
    let facing = Vec3::new(mv.yaw.sin(), 0.0, mv.yaw.cos());
    let hand = pos + Vec3::Y * 1.55 + facing * 0.7 + facing.cross(Vec3::Y) * 0.45;
    let tpos = target.and_then(|t| others.get(t).ok()).map(|o| o.1.translation()).unwrap_or(ground);
    let amt = base_amount(ab, stats, class);
    // (an ability that needs a foe has one by now; were it gone, nothing is done and nothing paid, rather than the
    // older classes' module taking the ability for one of its own)
    if d.target == TargetMode::Enemy && target.is_none() {
        return Some(false);
    }
    // (a druid's spell of their own shape brings them back to it; the bear's and the wolf's abilities take that
    // animal's shape, kept by those of both animals and by the bark skin)
    if class == crate::data::Class::Druid {
        if let Ok(mut a) = auras.get_mut(pe) {
            let from = form_of(&a);
            let to = form_use(ab).shape_after(from);
            if to != from {
                set_form(&mut a, to);
            }
        }
    }
    let bolt = |fx: &mut Fx, t: Entity, school: School, amount: f32, crit: bool, style: ProjStyle, speed: f32, aura: Option<Aura>| {
        let b = spawn_projectile(&mut fx.commands, &fx.vfx, Projectile {
            src: pe, target: t, speed, school, amount, crit, kind: DmgKind::Direct, aura, splash: 0.0, age: 0.0, arc: 1.2, start: hand, style,
        });
        // (each bolt flies and lands in its own way)
        fx.commands.entity(b).try_insert(magic::spells::Trail::of(ab, school, style, if style == ProjStyle::Orb { 0.7 } else { 0.45 }));
        let dir = (tpos + Vec3::Y - hand).normalize_or(facing);
        magic::with(&mut fx.commands, move |m| m.release(hand, dir, school));
    };
    match ab {
        // ------------------------------------------------------------ Shaman
        Ab::LightningBolt => {
            let t = target?;
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            fx.dmg.write(DamageMsg::new(pe, t, amount, School::Nature, DmgKind::Direct, crit));
            let (a, b) = (hand, tpos + Vec3::Y * 1.0);
            magic::with(&mut fx.commands, move |m| {
                m.lightning(a, b, magic::spells::BOLT_BLUE, 0.0, false);
                m.lightning(a, b, magic::spells::BOLT_BLUE, 0.06, false);
                m.zap_burst(b, 0.5);
                m.bolt_strike(b);
            });
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("impact_nature", tpos));
            fx.shake.add(0.12);
        }
        Ab::ChainLightning => {
            let t = target?;
            let mut hit = vec![t];
            let mut from = hand;
            let mut at = tpos + Vec3::Y;
            let mut mult = 1.0;
            for i in 0..4 {
                let cur = hit[hit.len() - 1];
                let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                fx.dmg.write(DamageMsg::new(pe, cur, amount * mult, School::Nature, DmgKind::Direct, crit));
                let (a, b) = (from, at);
                magic::with(&mut fx.commands, move |m| {
                    m.lightning(a, b, magic::spells::BOLT_BLUE, i as f32 * 0.08, false);
                    m.after(i as f32 * 0.08, move |m| m.chain_hop(b));
                });
                mult *= 0.8;
                // (on to the nearest foe not yet struck)
                let next = enemies_near(others, at, d.radius).into_iter().filter(|(e, _)| !hit.contains(e)).min_by(|x, y| x.1.distance(at).partial_cmp(&y.1.distance(at)).unwrap());
                let Some((e, p)) = next else { break };
                hit.push(e);
                from = at;
                at = p + Vec3::Y;
            }
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("impact_nature", tpos));
            fx.shake.add(0.2);
        }
        Ab::EarthShock => {
            let t = target?;
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            fx.dmg.write(DamageMsg::new(pe, t, amount, School::Nature, DmgKind::Direct, crit));
            if let Ok(mut a) = auras.get_mut(t) {
                a.apply(Aura::new("stun", "Erschüttert", AuraKind::Stun, d.duration, School::Nature, Glyph::Burst, false).from(pe));
            }
            magic::with(&mut fx.commands, move |m| m.earth_shock(pos, tpos));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("explosion", tpos));
            fx.shake.add(0.2);
        }
        Ab::FlameShock => {
            let t = target?;
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            fx.dmg.write(DamageMsg::new(pe, t, amount, School::Fire, DmgKind::Direct, crit));
            let per = d.coef2 / d.coef * amt / d.duration * 1.5;
            if let Ok(mut a) = auras.get_mut(t) {
                a.apply(Aura::new("flame_shock", "Flammenschock", AuraKind::Dot(per), d.duration, School::Fire, Glyph::Flame, false).from(pe).every(1.5));
            }
            magic::with(&mut fx.commands, move |m| m.flame_shock(tpos));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("impact_fire", tpos));
        }
        Ab::SearingTotem | Ab::EarthbindTotem | Ab::HealingStreamTotem => {
            let (kind, amount, tick) = match ab {
                Ab::SearingTotem => (TotemKind::Searing, amt, 2.0),
                Ab::EarthbindTotem => (TotemKind::Earthbind, 0.0, 1.0),
                _ => (TotemKind::HealingStream, amt * 2.5, 2.0),
            };
            let at = pos + facing * 2.0;
            spawn_totem(&mut fx.commands, server, &mut fx.meshes, pa, Totem { owner: pe, kind, left: d.duration, tick, amount, radius: d.radius, crit: stats.crit / 100.0 }, at);
            magic::with(&mut fx.commands, move |m| m.totem_rise(ab, at));
            let (st, sides, col) = match ab {
                Ab::SearingTotem => (magic::seal::style::SUN, 6.0, magic::seal::col(School::Fire)),
                Ab::EarthbindTotem => (magic::seal::style::RIPPLE, 6.0, Vec3::new(1.4, 1.0, 0.55)),
                _ => (magic::seal::style::RIPPLE, 8.0, Vec3::new(0.45, 1.25, 1.6)),
            };
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(d.school, d.radius.min(6.0), 0.7, 1.2).on_ground().style(st).sides(sides).colour(col).spin(0.5), Transform::from_translation(at), None);
            anim.trigger(Anim::Use);
            fx.sfx.write(Sfx::at("shield", at));
        }
        Ab::HealingWave | Ab::Riptide | Ab::Regrowth => {
            heal(fx, pe, pe, amt * 2.5);
            if d.coef2 > 0.0 {
                let per = d.coef2 / d.coef * amt * 2.5 / d.duration * 2.0;
                if let Ok(mut a) = auras.get_mut(pe) {
                    a.apply(Aura::new(if ab == Ab::Riptide { "riptide" } else { "regrowth" }, d.name, AuraKind::Hot(per), d.duration, School::Nature, Glyph::Leaf, true).from(pe).every(2.0));
                }
            }
            let (st, sides, col) = match ab {
                Ab::Regrowth => (magic::seal::style::STAR, 5.0, Vec3::new(1.0, 1.5, 0.5)),
                Ab::Riptide => (magic::seal::style::RIPPLE, 4.0, Vec3::new(0.45, 1.25, 1.6)),
                _ => (magic::seal::style::RIPPLE, 8.0, Vec3::new(0.45, 1.25, 1.6)),
            };
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Nature, 2.0, 0.35, 1.6).on_ground().style(st).sides(sides).colour(col).spin(0.6), Transform::from_xyz(0.0, 0.05, 0.0), Some(pe));
            magic::with(&mut fx.commands, move |m| match ab {
                Ab::Regrowth => m.regrowth(pos),
                Ab::Riptide => m.riptide(pos),
                _ => m.healing_wave(pos),
            });
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("heal", pos));
        }
        Ab::Thunderstorm => {
            let mut hits = Vec::new();
            for (e, p) in enemies_near(others, pos, d.radius) {
                let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                fx.dmg.write(DamageMsg::new(pe, e, amount, School::Nature, DmgKind::Direct, crit));
                hits.push(p);
            }
            let mut g = GroundEffect::new(pe, Faction::Player, pos, d.radius, 0.0, School::Nature);
            g.knockback = 18.0;
            g.vfx_scale = 0.0;
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.thunderstorm(pos, r, &hits));
            fx.shake.add(0.5);
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("explosion", pos));
        }
        Ab::GhostWolf => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new(GHOST_WOLF, "Geisterwolf-Gestalt", AuraKind::Speed(1.4), d.duration, School::Nature, Glyph::Paw, true));
            }
            magic::with(&mut fx.commands, move |m| m.ghost_wolf(pos));
            fx.sfx.write(Sfx::at("aggro_beast", pos));
        }
        Ab::FireElemental => {
            let at = pos + facing * 2.5;
            spawn_minion(&mut fx.commands, &mut fx.meshes, pa, server, pe, at, c.level, stats, MinionKind::FireElemental, amt, Some(d.duration));
            magic::with(&mut fx.commands, move |m| m.fire_elemental_rise(at));
            fx.shake.add(0.4);
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("explosion", at));
        }
        Ab::LavaBurst => {
            let t = target?;
            let burning = auras.get(t).is_ok_and(|a| a.has("flame_shock"));
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, if burning { 100.0 } else { 0.0 });
            bolt(fx, t, School::Fire, amount, crit, ProjStyle::Orb, 26.0, None);
            fx.sfx.write(Sfx::at("launch_fire", pos));
            anim.trigger(Anim::CastRelease);
        }
        Ab::Stormstrike => {
            let t = target?;
            for k in 0..2 {
                let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                fx.dmg.write(DamageMsg::new(pe, t, amount * 0.5, School::Nature, DmgKind::Melee, crit));
                let (a, b) = (tpos + Vec3::Y * 4.0, tpos + Vec3::Y * 0.8);
                magic::with(&mut fx.commands, move |m| m.lightning(a, b, magic::spells::BOLT_BLUE, k as f32 * 0.1, true));
            }
            let (from, dir) = (pos + Vec3::Y * 1.2, (tpos - pos).with_y(0.0).normalize_or(facing));
            magic::with(&mut fx.commands, move |m| m.slash(from, dir, 1.8, 0.9, 1.1, 0.5, magic::spells::BOLT_BLUE, 0.12));
            anim.trigger(Anim::AttackB);
            fx.sfx.write(Sfx::at("hit_2", tpos));
            fx.hitstop.t = 0.05;
        }
        // ------------------------------------------------------------ Druid
        Ab::Wrath | Ab::Starfire | Ab::Starsurge => {
            let t = target?;
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            let (style, speed) = if ab == Ab::Wrath { (ProjStyle::Bolt, 28.0) } else { (ProjStyle::Orb, 20.0) };
            bolt(fx, t, d.school, amount, crit, style, speed, None);
            if ab != Ab::Wrath {
                let r = 2.0;
                let st = if ab == Ab::Starfire { magic::seal::style::MOON } else { magic::seal::style::STAR };
                magic::with(&mut fx.commands, move |m| m.sky_circles_styled(tpos, r, 0.5, School::Arcane, st));
            }
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at(if ab == Ab::Wrath { "impact_nature" } else { "launch_arcane" }, pos));
        }
        Ab::Moonfire => {
            let t = target?;
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            fx.dmg.write(DamageMsg::new(pe, t, amount, School::Arcane, DmgKind::Direct, crit));
            let per = d.coef2 / d.coef * amt / d.duration * 1.5;
            if let Ok(mut a) = auras.get_mut(t) {
                a.apply(Aura::new("moonfire", "Mondglut", AuraKind::Dot(per), d.duration, School::Arcane, Glyph::Star, false).from(pe).every(1.5));
            }
            magic::with(&mut fx.commands, move |m| m.moonfire(tpos));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("impact_arcane", tpos));
        }
        Ab::Maul | Ab::Shred | Ab::FerociousBite => {
            let t = target?;
            let low = others.get(t).is_ok_and(|o| o.2.hp_frac() < 0.25);
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            let amount = if ab == Ab::FerociousBite && low { amount * 2.0 } else { amount };
            fx.dmg.write(DamageMsg::new(pe, t, amount, School::Physical, DmgKind::Melee, crit));
            if ab == Ab::Shred {
                // (a tick each second, so that all of the bleeding the tooltip promises is done within its 8 seconds)
                let per = d.coef2 / d.coef * amt / d.duration;
                if let Ok(mut a) = auras.get_mut(t) {
                    a.apply(Aura::new("shred_bleed", "Blutung", AuraKind::Dot(per), d.duration, School::Physical, Glyph::Drop, false).from(pe));
                }
            }
            let (from, dir, at) = (pos + Vec3::Y * 1.0, (tpos - pos).with_y(0.0).normalize_or(facing), tpos + Vec3::Y * 0.9);
            magic::with(&mut fx.commands, move |m| match ab {
                Ab::Maul => m.maul(from, dir, at, tpos, crit),
                Ab::Shred => m.shred(from, dir, at, tpos, crit),
                _ => m.ferocious_bite(from, dir, at, tpos, crit),
            });
            if crit {
                fx.hitstop.t = 0.05;
                fx.shake.add(0.2);
            }
            anim.trigger(Anim::AttackA);
            fx.sfx.write(Sfx::at("hit_1", tpos));
        }
        Ab::Swipe => {
            for (e, _) in enemies_near(others, pos, d.radius) {
                let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                fx.dmg.write(DamageMsg::new(pe, e, amount, School::Physical, DmgKind::Melee, crit));
            }
            magic::with(&mut fx.commands, move |m| m.swipe(pos, facing));
            anim.trigger(Anim::AttackA);
            fx.sfx.write(Sfx::at("swing_2", pos));
        }
        Ab::Growl => {
            let t = target?;
            // (the foe turns on the bear at once and is held to it; one standing idle is drawn into the fight)
            let secs = d.duration;
            fx.commands.queue(move |w: &mut World| {
                if let Some(mut th) = w.get_mut::<Threat>(t) {
                    th.taunt(pe, secs);
                }
                if let Some(mut en) = w.get_mut::<Enemy>(t) {
                    if en.state == AiState::Idle {
                        en.state = AiState::Chase;
                        en.target = Some(pe);
                    }
                }
                if let Some(mut u) = w.get_mut::<Unit>(t) {
                    u.combat_timer = 0.0;
                }
            });
            magic::with(&mut fx.commands, move |m| m.growl(pos, tpos));
            fx.shake.add(0.15);
            anim.trigger(Anim::Taunt);
            fx.sfx.write(Sfx::at("aggro_beast", pos));
        }
        Ab::FrenziedRegeneration => {
            let per = unit.max_hp * d.coef / d.duration;
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("frenzied_regen", d.name, AuraKind::Hot(per), d.duration, School::Nature, Glyph::Heart, true).from(pe));
            }
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Nature, 1.8, 0.3, d.duration).on_ground().style(magic::seal::style::CLAW).colour(Vec3::new(1.6, 0.9, 0.5)).spin(0.4).strength(0.7), Transform::from_xyz(0.0, 0.05, 0.0), Some(pe));
            magic::with(&mut fx.commands, move |m| m.frenzied_regen(pos));
            fx.sfx.write(Sfx::at("heal", pos));
        }
        Ab::FeralCharge => {
            // (as the warrior's charge: a bound to the foe, and a blow that stuns it where it stood)
            let dir = (tpos - pos).with_y(0.0);
            let dist = dir.length();
            let to = pos + dir.normalize_or_zero() * (dist - 1.8).max(0.0);
            let dur = (dist / 34.0).max(0.15);
            mv.dash = Some(Dash { from: pos, to, t: 0.0, dur, arc: 0.6 });
            let mut g = GroundEffect::new(pe, Faction::Player, tpos, 2.6, amt, School::Physical);
            g.delay = dur;
            g.aura = Some(Aura::new("stun", "Betäubt", AuraKind::Stun, d.duration, School::Physical, Glyph::Star, false).from(pe));
            g.vfx_scale = 0.6;
            g.look = GroundLook::Sig(Ab::FeralCharge);
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            anim.trigger(Anim::Run);
            fx.sfx.write(Sfx::at("leap", pos));
        }
        Ab::Dash => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("dash", d.name, AuraKind::Speed(1.6), d.duration, School::Nature, Glyph::Feather, true));
            }
            magic::with(&mut fx.commands, move |m| m.dash_burst(pos, facing));
            fx.sfx.write(Sfx::at("dodge", pos));
        }
        Ab::LeaveForm => {
            // (the shape was left above; a breath of leaves where the animal stood)
            magic::with(&mut fx.commands, move |m| m.shape_poof(pos));
            fx.sfx.write(Sfx::at("cast_nature", pos));
        }
        Ab::Entangle => {
            let t = target?;
            let (amount, _) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            if let Ok(mut a) = auras.get_mut(t) {
                a.apply(Aura::new("roots", "Wucherwurzeln", AuraKind::Root, d.duration, School::Nature, Glyph::Trap, false).from(pe));
                a.apply(Aura::new("roots_dot", "Wucherwurzeln", AuraKind::Dot(amount), d.duration, School::Nature, Glyph::Trap, false).from(pe));
                a.apply(Aura::new("stun", "Umschlungen", AuraKind::Stun, 0.3, School::Nature, Glyph::Trap, false).from(pe));
            }
            magic::with(&mut fx.commands, move |m| m.bloom_roots(tpos));
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Nature, 1.8, 0.5, d.duration).on_ground().style(magic::seal::style::STAR).sides(5.0).colour(Vec3::new(1.2, 1.5, 0.6)).spin(0.4), Transform::from_translation(tpos), None);
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("impact_nature", tpos));
        }
        Ab::Barkskin => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("barkskin", "Baumrinde", AuraKind::DamageTaken(0.6), d.duration, School::Nature, Glyph::Shield, true));
            }
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Nature, 1.8, 0.3, d.duration).on_ground().style(magic::seal::style::RIPPLE).sides(9.0).colour(Vec3::new(1.0, 0.75, 0.35)).spin(0.2).strength(0.8), Transform::from_xyz(0.0, 0.05, 0.0), Some(pe));
            magic::with(&mut fx.commands, move |m| m.barkskin(pos));
            fx.sfx.write(Sfx::at("shield", pos));
        }
        Ab::Hurricane | Ab::PlagueCloud => {
            let mut g = GroundEffect::new(pe, Faction::Player, ground, d.radius, amt, d.school);
            g.crit_chance = stats.crit / 100.0;
            g.ticks = if ab == Ab::Hurricane { 4 } else { 8 };
            g.interval = 1.0;
            g.delay = 0.3;
            g.vfx_scale = 0.5;
            g.look = GroundLook::Sig(ab);
            let life = g.delay + g.interval * g.ticks as f32 + 0.3;
            let (school, r) = (d.school, d.radius);
            let (st, sides, col) = if ab == Ab::Hurricane {
                (magic::seal::style::RIPPLE, 3.0, Vec3::new(0.9, 1.5, 0.8))
            } else {
                (magic::seal::style::SIGIL, 3.0, Vec3::new(0.9, 1.4, 0.2))
            };
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(school, r, 0.2, life).on_ground().style(st).sides(sides).colour(col).spin(if ab == Ab::Hurricane { 2.0 } else { -0.3 }).strength(if ab == Ab::Hurricane { 1.0 } else { 0.75 }), Transform::from_translation(ground), None);
            if ab == Ab::Hurricane {
                magic::with(&mut fx.commands, move |m| m.sky_circles_styled(ground, r, 0.6, School::Nature, magic::seal::style::RIPPLE));
            } else {
                magic::with(&mut fx.commands, move |m| m.plague_cloud_cast(ground, r));
            }
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("impact_nature", ground));
        }
        Ab::ForceOfNature => {
            for k in 0..3 {
                let a = k as f32 / 3.0 * std::f32::consts::TAU;
                let at = pos + Vec3::new(a.cos(), 0.0, a.sin()) * 2.5 + facing * 1.5;
                spawn_minion(&mut fx.commands, &mut fx.meshes, pa, server, pe, at, c.level, stats, MinionKind::Treant, amt, Some(d.duration));
                magic::with(&mut fx.commands, move |m| m.after(k as f32 * 0.15, move |m| m.treant_rise(at)));
            }
            fx.shake.add(0.3);
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("aggro_beast", pos));
        }
        Ab::WildGrowth => {
            let per = amt * 2.5 / d.duration;
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("wild_growth", "Wildwuchs", AuraKind::Hot(per), d.duration, School::Nature, Glyph::Leaf, true).from(pe));
            }
            for (e, gt, u) in others.iter() {
                if matches!(u.faction, Faction::Ally | Faction::Player) && !u.dead && gt.translation().distance(pos) <= d.radius {
                    if let Ok(mut a) = auras.get_mut(e) {
                        a.apply(Aura::new("wild_growth", "Wildwuchs", AuraKind::Hot(per), d.duration, School::Nature, Glyph::Leaf, true).from(pe));
                    }
                }
            }
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Nature, 3.0, 0.35, 2.0).on_ground().style(magic::seal::style::RIPPLE).sides(6.0).spin(0.5), Transform::from_xyz(0.0, 0.05, 0.0), Some(pe));
            magic::with(&mut fx.commands, move |m| m.wild_growth(pos, 7.0));
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("heal", pos));
        }
        // ------------------------------------------------------------ Necromancer
        Ab::ShadowBolt => {
            let t = target?;
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            bolt(fx, t, School::Shadow, amount, crit, ProjStyle::Orb, 22.0, None);
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("launch_arcane", pos));
        }
        Ab::Corruption => {
            let t = target?;
            let per = amt / d.duration * 1.5;
            if let Ok(mut a) = auras.get_mut(t) {
                a.apply(Aura::new("corruption", "Verderbnis", AuraKind::Dot(per), d.duration, School::Shadow, Glyph::Drop, false).from(pe).every(1.5));
            }
            magic::with(&mut fx.commands, move |m| m.corruption(tpos));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("impact_arcane", tpos));
        }
        Ab::RaiseSkeleton | Ab::ArmyOfTheDead => {
            let n = if ab == Ab::ArmyOfTheDead { 5 } else { 1 };
            let life = if ab == Ab::ArmyOfTheDead { Some(d.duration) } else { None };
            for k in 0..n {
                let a = k as f32 / n as f32 * std::f32::consts::TAU + 0.6;
                let at = pos + facing * 2.0 + Vec3::new(a.cos(), 0.0, a.sin()) * if n > 1 { 2.5 } else { 0.0 };
                spawn_minion(&mut fx.commands, &mut fx.meshes, pa, server, pe, at, c.level, stats, MinionKind::Skeleton, amt, life);
                // (the army's graves break open one after another)
                let wait = k as f32 * 0.12;
                magic::with(&mut fx.commands, move |m| m.after(wait, move |m| m.grave_rise(at)));
                magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Shadow, 1.6, 0.6, 1.3).on_ground().style(magic::seal::style::SIGIL).sides(5.0).colour(Vec3::new(0.6, 1.2, 0.65)).spin(0.8), Transform::from_translation(at), None);
            }
            if ab == Ab::ArmyOfTheDead {
                let c = pos + facing * 2.0;
                magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Shadow, 5.0, 0.5, 2.0).on_ground().style(magic::seal::style::RUNES).colour(Vec3::new(0.7, 1.2, 0.8)).spin(-0.5), Transform::from_translation(c), None);
            }
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("aggro_undead", pos));
        }
        Ab::DrainLife => {}
        Ab::BoneSpear => {
            let dir = (tpos - pos).with_y(0.0).normalize_or(facing);
            let end = pos + dir * d.range;
            let line = |p: Vec3| {
                let ap = flat(p - pos);
                let ab2 = flat(end - pos);
                let k = (ap.dot(ab2) / ab2.length_squared().max(1e-3)).clamp(0.0, 1.0);
                (ap - ab2 * k).length()
            };
            for (e, p) in enemies_near(others, pos, d.range) {
                if line(p) < 1.8 {
                    let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                    fx.dmg.write(DamageMsg::new(pe, e, amount, School::Physical, DmgKind::Direct, crit));
                }
            }
            let (from, to) = (hand, end + Vec3::Y * 1.2);
            magic::with(&mut fx.commands, move |m| m.bone_spear(from, to));
            fx.hitstop.t = 0.05;
            fx.shake.add(0.25);
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("hit_2", pos));
        }
        Ab::Fear => {
            let t = target?;
            if let Ok(mut a) = auras.get_mut(t) {
                a.apply(Aura::new("stun", "Todesangst", AuraKind::Stun, d.duration, School::Shadow, Glyph::Skull, false).from(pe));
            }
            magic::with(&mut fx.commands, move |m| m.fear(tpos));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("impact_arcane", tpos));
        }
        Ab::CorpseExplosion => {
            let mut g = GroundEffect::new(pe, Faction::Player, ground, d.radius, amt, School::Shadow);
            g.crit_chance = stats.crit / 100.0;
            g.delay = 0.25;
            g.vfx_scale = 1.0;
            g.look = GroundLook::Sig(Ab::CorpseExplosion);
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.corpse_explosion(ground, r));
            fx.shake.add(0.35);
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("explosion", ground));
        }
        Ab::BoneArmor => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("bone_armor", "Knochenpanzer", AuraKind::Shield(unit.max_hp * d.coef), d.duration, School::Shadow, Glyph::Shield, true));
            }
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Shadow, 1.5, 0.3, 1.6).style(magic::seal::style::RUNES).colour(Vec3::new(1.5, 1.4, 1.2)).spin(1.6), Transform::from_xyz(0.0, 1.0, 0.0).with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)), Some(pe));
            magic::with(&mut fx.commands, move |m| m.bone_armor(pos));
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("shield", pos));
        }
        Ab::DeathPact => {
            let mut n = 0;
            let mut fallen = Vec::new();
            for (e, p) in pets.iter() {
                if p.owner == pe {
                    if let Ok((_, gt, _)) = others.get(e) {
                        fallen.push(gt.translation());
                    }
                    fx.commands.entity(e).try_despawn();
                    n += 1;
                }
            }
            if n == 0 {
                fx.toasts.write(crate::ui::Toast::error("Ihr habt keine Knechte, die Ihr opfern könntet."));
                return Some(false);
            }
            heal(fx, pe, pe, unit.max_hp * 0.15 * n as f32);
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("death_pact", "Totenpakt", AuraKind::DamageDone(1.25), d.duration, School::Shadow, Glyph::Heart, true));
            }
            magic::with(&mut fx.commands, move |m| m.death_pact(pos, &fallen));
            anim.trigger(Anim::Cheer);
            fx.sfx.write(Sfx::at("buff", pos));
        }
        Ab::BoneGolem => {
            let at = pos + facing * 2.5;
            spawn_minion(&mut fx.commands, &mut fx.meshes, pa, server, pe, at, c.level, stats, MinionKind::Golem, amt, Some(d.duration));
            magic::with(&mut fx.commands, move |m| m.golem_rise(at));
            fx.shake.add(0.5);
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("explosion", at));
        }
        Ab::SoulHarvest | Ab::BloodNova => {
            if ab == Ab::BloodNova {
                unit.hp = (unit.hp - unit.max_hp * 0.08).max(1.0);
            }
            let mut n = 0;
            let mut struck = Vec::new();
            for (e, p) in enemies_near(others, pos, d.radius) {
                let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                fx.dmg.write(DamageMsg::new(pe, e, amount, d.school, DmgKind::Direct, crit));
                struck.push(p);
                n += 1;
            }
            if ab == Ab::SoulHarvest && n > 0 {
                heal(fx, pe, pe, unit.max_hp * 0.05 * n as f32);
            }
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| match ab {
                Ab::BloodNova => m.blood_nova(pos, r),
                _ => m.soul_harvest(pos, r, &struck),
            });
            fx.shake.add(0.35);
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("explosion", pos));
        }
        _ => return None,
    }
    Some(true)
}

/// A channelled spell's tick for the three (Drain Life).
pub fn channel_tick(ab: Ab, pe: Entity, ptf: &Transform, stats: &Stats, c: &Character, target: Option<Entity>, others: &Query<(Entity, &GlobalTransform, &Unit), impl bevy::ecs::query::QueryFilter>, fx: &mut Fx) -> bool {
    if ab != Ab::DrainLife {
        return false;
    }
    let Some(t) = target else { return true };
    let Ok((_, gt, _)) = others.get(t) else { return true };
    let (amount, crit) = dmg_roll(ab, stats, c.class, &mut fx.rng, 0.0);
    fx.dmg.write(DamageMsg::new(pe, t, amount, School::Shadow, DmgKind::Direct, crit));
    heal(fx, pe, pe, amount * 0.5);
    let (a, b) = (gt.translation() + Vec3::Y * 1.0, ptf.translation + Vec3::Y * 1.3);
    magic::with(&mut fx.commands, move |m| m.drain_tick(a, b));
    true
}

// ---------------------------------------------------------------- minions

/// Raise or call a minion beside the hero (the skeletons at most three at once: the oldest crumbles).
#[allow(clippy::too_many_arguments)]
pub fn spawn_minion(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    pa: &ProcAssets,
    server: &AssetServer,
    owner: Entity,
    pos: Vec3,
    level: u32,
    stats: &Stats,
    kind: MinionKind,
    hit: f32,
    life: Option<f32>,
) -> Entity {
    let (name, model, scale, hp, threat, look) = match kind {
        MinionKind::Skeleton => ("Skelettkrieger", CharModel::SkeletonWarrior, 0.95, 0.5, 0.6, Look { show: vec!["Skeleton_Blade".into()], tint: None, glow: Some(LinearRgba::rgb(0.5, 0.2, 1.2)), ghost: false, skin: 0, gear: None }),
        MinionKind::Golem => ("Knochengolem", CharModel::Colossus, 1.1, 2.5, 4.0, Look { show: vec![], tint: Some(Color::srgb(0.92, 0.88, 0.78)), glow: None, ghost: false, skin: 0, gear: None }),
        MinionKind::Treant => ("Baumhirte", CharModel::Treant, 0.85, 0.8, 1.5, Look { show: vec![], tint: None, glow: None, ghost: false, skin: 0, gear: None }),
        MinionKind::FireElemental => ("Feuerelementar", CharModel::Elemental, 1.1, 1.2, 1.0, Look { show: vec![], tint: None, glow: Some(LinearRgba::rgb(2.0, 0.7, 0.2)), ghost: false, skin: 0, gear: None }),
        // (the spirits are seen through, in the light of their kind: the bear's green-blue, the wolves' green, the
        // ancestor's gold)
        MinionKind::SpiritBear => ("Geisterbär", CharModel::Bear, 1.05, 2.0, 3.0, Look { show: vec![], tint: Some(Color::srgb(0.55, 0.95, 0.9)), glow: Some(LinearRgba::rgb(0.2, 1.0, 0.8)), ghost: true, skin: 0, gear: None }),
        MinionKind::SpiritWolf => ("Rudelwolf", CharModel::Wolf, 1.0, 0.6, 0.3, Look { show: vec![], tint: Some(Color::srgb(0.7, 1.0, 0.6)), glow: Some(LinearRgba::rgb(0.4, 1.3, 0.3)), ghost: true, skin: 0, gear: None }),
        MinionKind::Ancestor => ("Ahnengeist", CharModel::Barbarian, 1.0, 1.0, 0.8, Look { show: vec!["2H_Axe".into()], tint: Some(Color::srgb(1.0, 0.9, 0.6)), glow: Some(LinearRgba::rgb(1.4, 1.1, 0.5)), ghost: true, skin: 0, gear: None }),
        // (the spirit walker's wolves in the pale blue of frost; their leader half again as large)
        MinionKind::FrostWolf => ("Frostwolf", CharModel::Wolf, 0.95, 0.7, 0.4, Look { show: vec![], tint: Some(Color::srgb(0.7, 0.88, 1.0)), glow: Some(LinearRgba::rgb(0.4, 0.9, 1.7)), ghost: true, skin: 0, gear: None }),
        MinionKind::SpiritAlpha => ("Leitwolf", CharModel::Wolf, 1.55, 2.2, 2.5, Look { show: vec![], tint: Some(Color::srgb(0.82, 0.92, 1.0)), glow: Some(LinearRgba::rgb(0.7, 1.2, 2.2)), ghost: true, skin: 0, gear: None }),
    };
    let mut s = Stats::default();
    s.weapon_min = hit * 0.9;
    s.weapon_max = hit * 1.1;
    s.weapon_speed = 1.8;
    s.armor = stats.armor;
    let max_hp = (60.0 + level as f32 * 40.0) * hp;
    let e = commands
        .spawn((
            Pet { owner },
            PetAi { owner, target: None, attack_cd: 0.0, yaw: 0.0 },
            ThreatMod(threat),
            Minion { kind, left: life },
            Unit {
                name: name.into(),
                level,
                faction: Faction::Ally,
                hp: max_hp,
                max_hp,
                res: 0.0,
                max_res: 0.0,
                res_kind: ResourceKind::None,
                rank: Rank::Normal,
                family: match kind {
                    MinionKind::Skeleton => Family::Undead,
                    MinionKind::SpiritBear | MinionKind::SpiritWolf | MinionKind::FrostWolf | MinionKind::SpiritAlpha => Family::Beast,
                    _ => Family::Elemental,
                },
                dead: false,
                radius: 0.7 * scale,
                height: 2.0 * scale,
                combat_timer: 99.0,
                recent_damage: 0.0,
            },
            s,
            Auras::default(),
            AnimCtl { rate: 1.0, ..default() },
            Punch::default(),
            Transform::from_translation(pos),
            Visibility::default(),
            DespawnOnExit(AppState::Playing),
        ))
        .id();
    models::spawn_visual(commands, server, e, model, scale, look, pa, meshes);
    e
}

/// Minions called for a while go when their time is up; skeletons beyond three crumble, the oldest first.
fn minion_life(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Minion, &Pet, &Transform)>) {
    let dt = time.delta_secs();
    let mut skeletons: Vec<(Entity, Entity)> = Vec::new();
    for (e, mut m, pet, tf) in &mut q {
        if let Some(l) = m.left.as_mut() {
            *l -= dt;
            if *l <= 0.0 {
                let at = tf.translation;
                magic::with(&mut commands, move |m| m.dust_ring(at, 1.2, 0.6));
                commands.entity(e).try_despawn();
                continue;
            }
        } else if m.kind == MinionKind::Skeleton {
            skeletons.push((pet.owner, e));
        }
    }
    // (entity ids grow: the first are the oldest)
    skeletons.sort_by_key(|(_, e)| e.to_bits());
    let n = skeletons.len();
    if n > 3 {
        for (_, e) in skeletons.iter().take(n - 3) {
            commands.entity(*e).try_despawn();
        }
    }
}

// ---------------------------------------------------------------- totems

/// Put up a totem: a carved pole with bands of colour and a glowing crown, of the element it serves.
pub(crate) fn spawn_totem(commands: &mut Commands, server: &AssetServer, meshes: &mut Assets<Mesh>, pa: &ProcAssets, t: Totem, at: Vec3) {
    // (a carved pole of faces, as tall as a man; a stone of its element burning on its top, motes of it rising, its
    // seal on the ground about it)
    let school = match t.kind {
        TotemKind::Searing => School::Fire,
        TotemKind::Earthbind => School::Nature,
        TotemKind::HealingStream => School::Frost,
        TotemKind::Storm => School::Arcane,
        TotemKind::Stoneskin => School::Physical,
    };
    let yaw = (t.owner.index_u32() as f32 * 1.7).sin() * 0.6;
    let scene: Handle<bevy::world_serialization::WorldAsset> = server.load(GltfAssetLabel::Scene(0).from_asset("models/props/totem_pole.glb"));
    let pole = commands
        .spawn((Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw)), Visibility::default(), t, DespawnOnExit(AppState::Playing)))
        .with_children(|c| {
            c.spawn((WorldAssetRoot(scene), Transform::from_scale(Vec3::splat(2.0)), crate::world::towns::WorldModel));
            c.spawn((Mesh3d(meshes.add(ico(0.16, 1))), MeshMaterial3d(pa.glow_mat.clone()), Transform::from_xyz(0.0, 2.15, 0.0), bevy::light::NotShadowCaster));
            c.spawn((
                Transform::from_xyz(0.0, 2.15, 0.0),
                Visibility::default(),
                crate::vfx::Emitter { school, rate: 9.0, acc: 0.0, size: 0.3, life: 1.3, speed: 1.4, smoke: false },
            ));
        })
        .id();
    crate::vfx::ground_sigil_on(commands, pole, 1.3, school, 0.8, f32::INFINITY);
}

/// The totems at work: the searing one throws fire at the nearest foe, the earthbinding one slows all about it, the
/// healing stream heals the hero and their companions.
#[allow(clippy::type_complexity)]
fn totem_tick(
    mut commands: Commands,
    time: Res<Time>,
    vfx: Res<crate::vfx::VfxAssets>,
    mut totems: Query<(Entity, &mut Totem, &Transform)>,
    units: Query<(Entity, &GlobalTransform, &Unit, Option<&Enemy>), Without<Totem>>,
    mut auras: Query<&mut Auras>,
    mut dmg: MessageWriter<DamageMsg>,
    mut rng: ResMut<Rng>,
    mut sfx: MessageWriter<Sfx>,
) {
    let dt = time.delta_secs();
    // (one totem of each kind: a new one takes the old one's place, as the cooldowns are shorter than a totem stands)
    let mut newest: Vec<((Entity, TotemKind), Entity, f32)> = Vec::new();
    for (e, t, _) in totems.iter() {
        match newest.iter_mut().find(|n| n.0 == (t.owner, t.kind)) {
            Some(n) if t.left > n.2 => {
                n.1 = e;
                n.2 = t.left;
            }
            Some(_) => {}
            None => newest.push(((t.owner, t.kind), e, t.left)),
        }
    }
    for (e, mut t, tf) in &mut totems {
        t.left -= dt;
        let replaced = !newest.iter().any(|n| n.1 == e);
        if t.left <= 0.0 || replaced || units.get(t.owner).is_err() {
            let at = tf.translation;
            magic::with(&mut commands, move |m| m.dust_ring(at, 1.0, 0.5));
            commands.entity(e).try_despawn();
            continue;
        }
        t.tick -= dt;
        if t.tick > 0.0 {
            continue;
        }
        let at = tf.translation;
        match t.kind {
            TotemKind::Searing => {
                t.tick = 2.0;
                let near = units
                    .iter()
                    .filter(|(_, g, u, en)| en.is_some() && !u.dead && u.faction == Faction::Hostile && g.translation().distance(at) <= t.radius)
                    .min_by(|a, b| a.1.translation().distance(at).partial_cmp(&b.1.translation().distance(at)).unwrap());
                if let Some((target, _, _, _)) = near {
                    let crit = rng.chance(t.crit);
                    let b = spawn_projectile(&mut commands, &vfx, Projectile {
                        src: t.owner, target, speed: 24.0, school: School::Fire, amount: t.amount * if crit { super::CRIT_MULT } else { 1.0 }, crit, kind: DmgKind::Direct,
                        aura: None, splash: 0.0, age: 0.0, arc: 1.0, start: at + Vec3::Y * 1.9, style: ProjStyle::Orb,
                    });
                    commands.entity(b).try_insert(magic::spells::Trail::of(crate::data::abilities::Ab::SearingTotem, School::Fire, ProjStyle::Orb, 0.3));
                }
            }
            TotemKind::Earthbind => {
                t.tick = 1.0;
                for (u, g, unit, en) in units.iter() {
                    if en.is_some() && !unit.dead && g.translation().distance(at) <= t.radius {
                        if let Ok(mut a) = auras.get_mut(u) {
                            a.apply(Aura::new("earthbind", "Erdbindung", AuraKind::Slow(0.5), 1.5, School::Nature, Glyph::Rune, false).from(t.owner));
                        }
                    }
                }
                let r = t.radius;
                magic::with(&mut commands, move |m| m.dust_ring(at, r * 0.6, 0.4));
            }
            TotemKind::Storm => {
                // (lightning from its crown to the nearest foe, and on from each to the nearest not yet struck, up
                // to four, a little weaker with every leap)
                t.tick = 2.0;
                let mut hit: Vec<Entity> = Vec::new();
                let mut from = at + Vec3::Y * 2.2;
                let mut mult = 1.0;
                for k in 0..4 {
                    let next = units
                        .iter()
                        .filter(|(e, g, u, en)| en.is_some() && !u.dead && u.faction == Faction::Hostile && !hit.contains(e) && g.translation().distance(if k == 0 { at } else { from }) <= if k == 0 { t.radius } else { 10.0 })
                        .min_by(|a, b| a.1.translation().distance(from).partial_cmp(&b.1.translation().distance(from)).unwrap());
                    let Some((e, g, u, _)) = next else { break };
                    let crit = rng.chance(t.crit);
                    dmg.write(DamageMsg::new(t.owner, e, t.amount * mult * rng.range(0.92, 1.08) * if crit { super::CRIT_MULT } else { 1.0 }, School::Nature, DmgKind::Direct, crit));
                    let to = g.translation() + Vec3::Y * u.height * 0.6;
                    let (a, b, delay) = (from, to, k as f32 * 0.07);
                    magic::with(&mut commands, move |m| {
                        m.lightning(a, b, magic::spells::BOLT_BLUE, delay, false);
                        m.after(delay, move |m| m.zap_burst(b, 0.1));
                    });
                    hit.push(e);
                    from = to;
                    mult *= 0.85;
                }
                if !hit.is_empty() {
                    sfx.write(Sfx::at("lightning", at));
                }
            }
            TotemKind::Stoneskin => {
                // (a skin of stone on the hero and every companion by it, renewed each second while they stay)
                t.tick = 1.0;
                for (u, g, unit, en) in units.iter() {
                    let friend = u == t.owner || (en.is_none() && matches!(unit.faction, Faction::Ally | Faction::Player));
                    if friend && !unit.dead && g.translation().distance(at) <= t.radius {
                        if let Ok(mut a) = auras.get_mut(u) {
                            a.apply(Aura::new("stoneskin", "Steinwacht", AuraKind::DamageTaken(0.75), 1.5, School::Nature, Glyph::Rune, true).from(t.owner));
                        }
                    }
                }
                let r = t.radius;
                magic::with(&mut commands, move |m| m.stone_pulse(at, r));
            }
            TotemKind::HealingStream => {
                t.tick = 2.0;
                for (u, g, unit, en) in units.iter() {
                    let friend = u == t.owner || (en.is_none() && matches!(unit.faction, Faction::Ally | Faction::Player));
                    if friend && !unit.dead && g.translation().distance(at) <= t.radius && unit.hp < unit.max_hp {
                        dmg.write(DamageMsg { src: Some(t.owner), dst: u, amount: t.amount, school: School::Nature, kind: DmgKind::Heal, crit: false, quiet: true });
                        let p = g.translation();
                        magic::with(&mut commands, move |m| m.stream_heal(p));
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- shapes

/// The hero's figure follows their shape: the bear, the wolf, the ghost wolf, or their own. The bear's blows make more
/// threat than the hero's own.
fn follow_shape(
    mut commands: Commands,
    mut shape: ResMut<Shape>,
    player: Query<(Entity, &Auras, Has<ThreatMod>), With<Player>>,
    mut look: MessageWriter<crate::player::RefreshPlayerLook>,
) {
    let Ok((pe, a, held)) = player.single() else { return };
    if a.has(BEAR) && !held {
        commands.entity(pe).try_insert(ThreatMod(BEAR_THREAT));
    } else if !a.has(BEAR) && held {
        commands.entity(pe).try_remove::<ThreatMod>();
    }
    let want = shape_of(a);
    if *shape != want {
        *shape = want;
        look.write(crate::player::RefreshPlayerLook);
    }
}

/// No animal's shape on a steed or on a journey (a coach, a portal, the way into a dungeon): the hero gets on, or
/// arrives, as themselves. (Death clears every aura, the shapes with them.) Both heroes in a game for two.
fn shape_rules(state: Option<Res<State<PlayState>>>, mut heroes: Query<(&mut Auras, &Mover), With<super::abilities::Caster>>) {
    let travel = state.is_some_and(|s| *s.get() == PlayState::Travel);
    for (mut a, mv) in &mut heroes {
        if (mv.mounted || mv.mount_cast > 0.0 || travel) && (form_of(&a) != Form::Own || a.has(GHOST_WOLF)) {
            leave_shape(&mut a);
            a.remove(GHOST_WOLF);
        }
    }
}

/// The figure a hero's auras call for: an animal's (and whether it is the shaman's ghost wolf), or their own.
pub fn shape_of(a: &Auras) -> Shape {
    if a.has(BEAR) {
        Shape(Some(CharModel::Bear), false)
    } else if a.has(WOLF) {
        Shape(Some(CharModel::Wolf), false)
    } else if a.has(GHOST_WOLF) {
        Shape(Some(CharModel::Wolf), true)
    } else {
        Shape(None, false)
    }
}

/// How much more threat the bear's blows make (see `follow_shape`), for the second player's bear as well.
pub fn bear_threat() -> f32 {
    BEAR_THREAT
}

pub struct ClassesPlugin;

impl Plugin for ClassesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shape>().add_systems(Update, (minion_life, totem_tick, shape_rules, follow_shape).chain().run_if(in_state(AppState::Playing)));
    }
}
