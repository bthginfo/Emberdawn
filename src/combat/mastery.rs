//! The abilities of mastery: the two last each class learns on its way to the highest level (levels 42 and 47), and
//! the three of each class's third way (see `data::specs`: Sturmbrecher, Astralweber, Fallensteller, Geistwandler,
//! Sternenhüter, Seelenschmied). They go out before the other ways' and the classes' (see `abilities::execute`), and
//! are made of what is already there: ground effects, bolts, totems, minions, auras; what lasts is a field of this
//! module's own (a banner, a rolling orb, a wall of flame, a quake, a web, a well), a trap waiting to be stepped on, a
//! falcon diving, or an echo coming a second after its spell. What they look like is in `magic::endfx`.

use super::abilities::{base_amount, dmg_roll, enemies_near, talent_flag, Caster, Fx};
use super::auras::{Aura, AuraKind, Auras};
use super::classes::{self, MinionKind, Totem, TotemKind};
use super::projectile::{spawn_projectile, GroundEffect, GroundLook, ProjStyle, Projectile, Shape};
use super::specs::{PartnerSpec, SpecState};
use super::{CombatSet, DamageDone, DamageMsg, DmgKind, Died, Faction, Pet, Player, Stats, Threat, Unit, CRIT_MULT};
use crate::assets::Anim;
use crate::audio::Sfx;
use crate::data::abilities::{def, form_use, Ab, Glyph, TargetMode};
use crate::data::talents::TalentFlag;
use crate::data::{Class, Rank, School};
use crate::magic::{self, MagicFx};
use crate::models::{AnimCtl, ProcAssets};
use crate::player::{Knockback, Mover};
use crate::save::Character;
use crate::states::{sim_running, AppState};
use crate::util::*;
use crate::vfx;
use bevy::prelude::*;

/// The abilities this module sends out.
pub const OWN: [Ab; 30] = [
    Ab::Shockwave,
    Ab::WarBanner,
    Ab::FrostOrb,
    Ab::FlameWall,
    Ab::Barrage,
    Ab::FalconStrike,
    Ab::Earthquake,
    Ab::StoneTotem,
    Ab::Typhoon,
    Ab::Tranquility,
    Ab::DeathGrip,
    Ab::LichForm,
    Ab::RageBlow,
    Ab::BerserkerRage,
    Ab::UnleashedStorm,
    Ab::VoidBolt,
    Ab::AstralWeb,
    Ab::AstralAscension,
    Ab::SpikeTrap,
    Ab::FrostTrap,
    Ab::Minefield,
    Ab::FeralSpirits,
    Ab::SpiritWalk,
    Ab::SpiritAlpha,
    Ab::MoonSickle,
    Ab::MoonWell,
    Ab::Starfall,
    Ab::SoulRend,
    Ab::SoulBarrage,
    Ab::SoulForge,
];

/// The most soul shards a soul smith carries.
pub const MAX_SHARDS: u32 = 5;
/// The most spike traps one hero has lying ready at once.
const MAX_SPIKE_TRAPS: usize = 3;

/// A lasting field of this module's: on the ground where it was made, or (the storm, the starfall, the veil, the
/// lich's and the ascended's air) going with the hero.
#[derive(Component)]
pub struct EndField {
    pub owner: Entity,
    pub kind: EndKind,
    pub left: f32,
    pub life: f32,
    /// seconds until it acts again
    pub tick: f32,
    pub every: f32,
    pub amount: f32,
    pub radius: f32,
    pub crit: f32,
    /// how often it has acted
    pub n: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EndKind {
    /// the war banner: the hero and their companions by it strike harder and take less (Kriegsbanner)
    Banner,
    /// a ball of ice rolling slowly on along `dir` (Frostsphäre)
    FrostOrb { dir: Vec3, speed: f32, y0: f32, y1: f32 },
    /// a wall of flame from `a` to `b`: burns and throws back whoever is at it (Flammenwand)
    FlameWall { a: Vec3, b: Vec3 },
    /// the ground shaking (Erdbeben)
    Quake,
    /// the whirlwind of steel about the hero, drawing foes in (Entfesselter Sturm)
    Tempest,
    /// threads of starlight binding the foes in it (Astralnetz)
    Web,
    /// moonlight pouring down: burns foes, heals friends (Mondbrunnen)
    MoonWell,
    /// stars falling about the hero (Sternenregen)
    Starfall,
    /// a forge of soul fire: burns, and forges shards for its smith (Seelenschmiede)
    SoulForge,
    /// the spirit walk: the storm of spirits when it ends (Geisterwandel)
    Veil,
    /// only to be seen about the hero: the lich's cold, the ascended's light
    Lich,
    Ascend,
}

/// A trap lying ready until a foe steps on it (or its time runs out).
#[derive(Component)]
pub struct Trap {
    pub owner: Entity,
    pub kind: TrapKind,
    pub left: f32,
    /// seconds until it can spring (thrown, it must land first)
    pub armed: f32,
    pub amount: f32,
    /// the bleeding of a spike trap, per second
    pub dot: f32,
    pub radius: f32,
    /// how near a foe must come for it to spring
    pub trigger: f32,
    pub crit: f32,
    /// Fallenmeister: it slows whoever it catches as well
    pub master: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrapKind {
    Spike,
    Frost,
    Mine,
}

/// A falcon of spirit light diving at its prey, again and again (Sturzfalke).
#[derive(Component)]
pub struct Falcon {
    pub owner: Entity,
    pub target: Entity,
    pub dives: u32,
    pub t: f32,
    pub every: f32,
    pub amount: f32,
    pub crit: f32,
}

/// A spell's echo out of the void, a second after it struck (Astrale Entrückung).
#[derive(Component)]
pub struct Echo {
    pub owner: Entity,
    pub dst: Entity,
    pub t: f32,
    pub amount: f32,
    pub school: School,
}

/// A bolt sent off a moment later (the void bolt leaping on, a soul shard after the one before it).
#[derive(Component)]
pub struct Later {
    pub t: f32,
    pub bolt: Option<Projectile>,
}

/// The ticks of a channelled ability of this module's (none: not one of them).
pub fn channel_ticks(ab: Ab) -> Option<u32> {
    match ab {
        Ab::Barrage => Some(8),
        Ab::Tranquility => Some(4),
        _ => None,
    }
}

fn heal(fx: &mut Fx, pe: Entity, to: Entity, amount: f32, school: School, quiet: bool) {
    fx.dmg.write(DamageMsg { src: Some(pe), dst: to, amount, school, kind: DmgKind::Heal, crit: false, quiet });
}

/// Distance of `p` from the segment a–b, on the ground.
fn off_segment(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ap = flat(p - a);
    let ab = flat(b - a);
    let k = (ap.dot(ab) / ab.length_squared().max(1e-3)).clamp(0.0, 1.0);
    (ap - ab * k).length()
}

fn field(commands: &mut Commands, at: Vec3, f: EndField) -> Entity {
    commands.spawn((Transform::from_translation(at), Visibility::default(), f, DespawnOnExit(AppState::Playing))).id()
}

#[allow(clippy::too_many_arguments)]
fn end_field(owner: Entity, kind: EndKind, life: f32, every: f32, amount: f32, radius: f32, crit: f32) -> EndField {
    EndField { owner, kind, left: life, life, tick: 0.0, every, amount, radius, crit, n: 0 }
}

/// Every foe forgets `pe`: their anger goes to whoever else is there, or comes to nothing.
fn drop_threat(commands: &mut Commands, pe: Entity) {
    commands.queue(move |w: &mut World| {
        let mut q = w.query::<&mut Threat>();
        for mut th in q.iter_mut(w) {
            th.list.retain(|x| x.0 != pe);
            if th.taunt.is_some_and(|t| t.0 == pe) {
                th.taunt = None;
            }
        }
    });
}

/// What one of this module's abilities does. None: not one of them.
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
    pa: &ProcAssets,
    server: &AssetServer,
) -> Option<bool> {
    if !OWN.contains(&ab) {
        return None;
    }
    let d = def(ab);
    let class = c.class;
    let pos = ptf.translation;
    let facing = Vec3::new(mv.yaw.sin(), 0.0, mv.yaw.cos());
    let hand = pos + Vec3::Y * 1.55 + facing * 0.7 + facing.cross(Vec3::Y) * 0.45;
    let tpos = target.and_then(|t| others.get(t).ok()).map(|o| o.1.translation()).unwrap_or(ground);
    let amt = base_amount(ab, stats, class);
    let crit = stats.crit / 100.0;
    if d.target == TargetMode::Enemy && target.is_none() {
        return Some(false);
    }
    // (a druid's spell of their own is cast in their own shape, as every other)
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
        if *fx.second {
            fx.notes.write(crate::partner::P2Note::error(msg));
        } else {
            fx.toasts.write(crate::ui::Toast::error(msg));
        }
        fx.sfx.write(Sfx::ui("ui_error"));
        Some(false)
    };
    // (where the foe in front stands, else straight ahead: the way a wave or a gust goes)
    let ahead = (tpos - pos).with_y(0.0).normalize_or(facing);
    let ahead = if flat(tpos - pos).length() < 0.5 { facing } else { ahead };
    match ab {
        // ============================================================ Krieger
        Ab::Shockwave => {
            let mut g = GroundEffect::new(pe, Faction::Player, pos, d.radius, amt, School::Physical);
            g.shape = Shape::Cone(Vec2::new(ahead.x, ahead.z), 0.62);
            g.delay = 0.12;
            g.crit_chance = crit;
            g.vfx_scale = 0.0;
            g.aura = Some(Aura::new("stun", "Schockwelle", AuraKind::Stun, d.duration, School::Physical, Glyph::Quake, false).from(pe));
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.shockwave(pos, ahead, r));
            fx.shake.add(0.5);
            fx.hitstop.t = 0.05;
            anim.trigger(Anim::Attack2H);
            fx.sfx.write(Sfx::at("hit_2", pos));
            fx.sfx.write(Sfx::at("explosion", pos + ahead * 4.0));
        }
        Ab::WarBanner => {
            let at = pos + facing * 1.2;
            field(&mut fx.commands, at, end_field(pe, EndKind::Banner, d.duration, 1.0, 0.0, d.radius, 0.0));
            let r = d.radius;
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Fire, r, 0.5, d.duration).on_ground().style(magic::seal::style::SUN).sides(6.0).spin(0.2).strength(0.6), Transform::from_translation(at), None);
            magic::with(&mut fx.commands, move |m| m.war_banner(at, r, d.duration));
            fx.shake.add(0.3);
            anim.trigger(Anim::Cheer);
            fx.sfx.write(Sfx::at("hit_metal", at));
            fx.sfx.write(Sfx::at("buff", at));
        }
        // ============================================================ Magier
        Ab::FrostOrb => {
            let start = pos + facing * 1.5 + Vec3::Y * 1.2;
            let dir = (ground - pos).with_y(0.0).normalize_or(facing);
            let dist = flat(ground - start).length();
            let speed = ((dist + 6.0) / d.duration).clamp(2.0, 8.0);
            let kind = EndKind::FrostOrb { dir, speed, y0: start.y, y1: ground.y + 1.2 };
            let mut f = end_field(pe, kind, d.duration, 1.0, amt, d.radius, crit);
            f.tick = 0.5;
            field(&mut fx.commands, start, f);
            magic::with(&mut fx.commands, move |m| m.release(hand, dir, School::Frost));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("frost_nova", pos));
        }
        Ab::FlameWall => {
            let dir = (ground - pos).with_y(0.0).normalize_or(facing);
            let side = dir.cross(Vec3::Y).normalize_or(Vec3::X);
            let (a, b) = (ground - side * d.radius, ground + side * d.radius);
            field(&mut fx.commands, ground, end_field(pe, EndKind::FlameWall { a, b }, d.duration, 1.0, amt, d.radius, crit));
            magic::with(&mut fx.commands, move |m| m.flame_wall_rise(a, b));
            fx.shake.add(0.3);
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("launch_fire", pos));
            fx.sfx.write(Sfx::at("impact_fire", ground));
        }
        // ============================================================ Waldläufer
        Ab::Barrage => {}
        Ab::FalconStrike => {
            let t = target?;
            fx.commands.spawn((Falcon { owner: pe, target: t, dives: 5, t: 0.3, every: d.duration / 5.0, amount: amt, crit }, DespawnOnExit(AppState::Playing)));
            magic::with(&mut fx.commands, move |m| m.falcon_call(pos + Vec3::Y * 1.8));
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("aggro_beast", pos));
        }
        // ============================================================ Schamane
        Ab::Earthquake => {
            let e = field(&mut fx.commands, ground, end_field(pe, EndKind::Quake, d.duration, 1.0, amt, d.radius, crit));
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Nature, d.radius, 0.4, d.duration).on_ground().style(magic::seal::style::RIPPLE).sides(5.0).colour(Vec3::new(1.2, 0.9, 0.45)).spin(0.1).strength(0.7), Transform::IDENTITY, Some(e));
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.quake_start(ground, r));
            fx.shake.add(0.5);
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("explosion", ground));
        }
        Ab::StoneTotem => {
            let at = pos + facing * 2.0;
            classes::spawn_totem(&mut fx.commands, server, &mut fx.meshes, pa, Totem { owner: pe, kind: TotemKind::Stoneskin, left: d.duration, tick: 0.0, amount: 0.0, radius: d.radius, crit }, at);
            let mut g = GroundEffect::new(pe, Faction::Player, at, d.radius, amt, School::Nature);
            g.delay = 0.15;
            g.crit_chance = crit;
            g.vfx_scale = 0.0;
            g.knockback = 12.0;
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.stone_totem_burst(at, r));
            fx.shake.add(0.45);
            anim.trigger(Anim::Use);
            fx.sfx.write(Sfx::at("hit_2", at));
            fx.sfx.write(Sfx::at("explosion", at));
        }
        // ============================================================ Druide
        Ab::Typhoon => {
            let mut g = GroundEffect::new(pe, Faction::Player, pos, d.radius, amt, School::Nature);
            g.shape = Shape::Cone(Vec2::new(ahead.x, ahead.z), 0.6);
            g.delay = 0.15;
            g.crit_chance = crit;
            g.vfx_scale = 0.0;
            g.knockback = 16.0;
            g.aura = Some(Aura::new("typhoon", "Taifun", AuraKind::Slow(0.5), d.duration, School::Nature, Glyph::Swirl, false).from(pe));
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.typhoon(pos, ahead, r));
            fx.shake.add(0.35);
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("whirlwind", pos));
        }
        Ab::Tranquility => {}
        // ============================================================ Totenbeschwörer
        Ab::DeathGrip => {
            let t = target?;
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            fx.dmg.write(DamageMsg::new(pe, t, amount, School::Shadow, DmgKind::Direct, crit));
            if let Ok(mut a) = auras.get_mut(t) {
                a.apply(Aura::new("death_grip", "Todesgriff", AuraKind::Slow(0.5), d.duration, School::Shadow, Glyph::Hands, false).from(pe));
            }
            // (pulled to the necromancer's feet: all but the great foes, who only stagger)
            let big = others.get(t).is_ok_and(|o| o.2.rank == Rank::Boss);
            let to = pos + (tpos - pos).with_y(0.0).normalize_or(facing) * 2.0;
            let pull = flat(to - tpos);
            if !big && pull.length() > 0.5 {
                let v = Vec3::new(pull.x, 0.0, pull.y) * 6.0;
                let v = v.clamp_length_max(150.0);
                fx.commands.queue(move |w: &mut World| {
                    if let Some(mut k) = w.get_mut::<Knockback>(t) {
                        k.0 = v;
                    }
                });
            }
            let h = others.get(t).map(|o| o.2.height).unwrap_or(2.0);
            magic::with(&mut fx.commands, move |m| m.death_grip(hand, tpos + Vec3::Y * h * 0.6, to));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("cast_shadow", pos));
            fx.sfx.write(Sfx::at("launch_shadow", tpos));
        }
        Ab::LichForm => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("lich_form", "Lichgestalt", AuraKind::DamageDone(1.2), d.duration, School::Frost, Glyph::Lich, true));
                a.apply(Aura::new("lich_form_ward", "Lichgestalt", AuraKind::DamageTaken(0.9), d.duration, School::Frost, Glyph::Lich, true));
            }
            field(&mut fx.commands, pos, end_field(pe, EndKind::Lich, d.duration, 99.0, 0.0, 0.0, 0.0));
            magic::with(&mut fx.commands, move |m| m.lich_form(pos));
            fx.shake.add(0.3);
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("aggro_undead", pos));
            fx.sfx.write(Sfx::at("frost_nova", pos));
        }
        // ============================================================ Krieger · Sturmbrecher
        Ab::RageBlow => {
            let t = target?;
            // (all the rage there is: its cost is taken after, what is beyond it now, each point a little harder)
            let beyond = (unit.res - d.cost).max(0.0);
            unit.res -= beyond;
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            let amount = amount * (1.0 + 0.015 * beyond);
            fx.dmg.write(DamageMsg::new(pe, t, amount, School::Physical, DmgKind::Melee, crit));
            let h = others.get(t).map(|o| o.2.height).unwrap_or(2.0);
            let k = (beyond / 80.0).clamp(0.0, 1.0);
            magic::with(&mut fx.commands, move |m| m.rage_blow(pos + Vec3::Y * 1.2, ahead, tpos + Vec3::Y * h * 0.5, k, crit));
            fx.hitstop.t = 0.05 + 0.05 * k;
            fx.shake.add(0.25 + 0.3 * k);
            anim.trigger(Anim::Attack2H);
            fx.sfx.write(Sfx::at("swing_2", pos));
            fx.sfx.write(Sfx::at(if crit { "crit" } else { "hit_2" }, tpos));
        }
        Ab::BerserkerRage => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.0.retain(|x| x.beneficial || !matches!(x.kind, AuraKind::Stun | AuraKind::Root));
                a.apply(Aura::new("berserker_rage", "Berserkerwut", AuraKind::Haste(25.0), d.duration, School::Fire, Glyph::Rage, true));
                a.apply(Aura::new("berserker_rage_crit", "Berserkerwut", AuraKind::Crit(15.0), d.duration, School::Fire, Glyph::Rage, true));
                a.apply(Aura::new("berserker_rage_risk", "Berserkerwut", AuraKind::DamageTaken(1.1), d.duration, School::Fire, Glyph::Rage, false));
            }
            magic::with(&mut fx.commands, move |m| m.berserker_rage(pos));
            fx.shake.add(0.3);
            anim.trigger(Anim::Taunt);
            fx.sfx.write(Sfx::at("boss_roar", pos));
        }
        Ab::UnleashedStorm => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("unleashed_storm", "Entfesselter Sturm", AuraKind::Speed(1.3), d.duration, School::Physical, Glyph::Tornado, true));
            }
            field(&mut fx.commands, pos, end_field(pe, EndKind::Tempest, d.duration, 0.5, amt, d.radius, crit));
            magic::with(&mut fx.commands, move |m| m.whirl_steel(pos, 3.0));
            anim.trigger(Anim::Spin);
            fx.sfx.write(Sfx::at("whirlwind", pos));
        }
        // ============================================================ Magier · Astralweber
        Ab::VoidBolt => {
            let t = target?;
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            let speed = 34.0;
            let b = spawn_projectile(&mut fx.commands, &fx.vfx, Projectile {
                src: pe, target: t, speed, school: School::Shadow, amount, crit, kind: DmgKind::Direct, aura: None, splash: 0.0, age: 0.0, arc: 0.2, start: hand, style: ProjStyle::Orb,
            });
            fx.commands.entity(b).try_insert(magic::spells::Trail::new(School::Shadow, ProjStyle::Orb, 1.1));
            // (it leaps on: to the nearest foe not struck, or two with Leerenfäden, at half its weight)
            let leaps = if talent_flag(c, TalentFlag::VoidThreads) { 2 } else { 1 };
            let mut near = enemies_near(others, tpos, d.radius);
            near.retain(|(e, _)| *e != t);
            near.sort_by(|a, b| a.1.distance(tpos).partial_cmp(&b.1.distance(tpos)).unwrap());
            let delay = hand.distance(tpos + Vec3::Y) / speed;
            let from = tpos + Vec3::Y * 1.2;
            for (k, (e, _)) in near.into_iter().take(leaps).enumerate() {
                let bolt = Projectile {
                    src: pe, target: e, speed: speed * 0.9, school: School::Shadow, amount: base_amount(ab, stats, class) * 0.5, crit: false, kind: DmgKind::Direct, aura: None, splash: 0.0, age: 0.0, arc: 0.5 + 0.3 * k as f32, start: from, style: ProjStyle::Orb,
                };
                fx.commands.spawn((Later { t: delay + 0.05 * k as f32, bolt: Some(bolt) }, DespawnOnExit(AppState::Playing)));
            }
            let dir = (tpos + Vec3::Y - hand).normalize_or(facing);
            magic::with(&mut fx.commands, move |m| {
                m.release(hand, dir, School::Shadow);
                m.void_tear(hand);
            });
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("launch_shadow", pos));
        }
        Ab::AstralWeb => {
            let mut hits = Vec::new();
            for (e, p) in enemies_near(others, ground, d.radius) {
                let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                fx.dmg.write(DamageMsg::new(pe, e, amount, School::Arcane, DmgKind::Direct, crit));
                hits.push(p);
            }
            let mut f = end_field(pe, EndKind::Web, d.duration, 0.5, 0.0, d.radius, 0.0);
            f.tick = 0.0;
            let e = field(&mut fx.commands, ground, f);
            let r = d.radius;
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Arcane, r, 0.5, d.duration).on_ground().style(magic::seal::style::STAR).sides(7.0).colour(Vec3::new(1.0, 0.8, 2.0)).spin(0.25).strength(0.8), Transform::IDENTITY, Some(e));
            magic::with(&mut fx.commands, move |m| m.astral_web(ground, r, &hits));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("impact_arcane", ground));
        }
        Ab::AstralAscension => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("astral_ascension", "Astrale Entrückung", AuraKind::Haste(20.0), d.duration, School::Shadow, Glyph::Ascend, true));
            }
            field(&mut fx.commands, pos, end_field(pe, EndKind::Ascend, d.duration, 99.0, 0.0, 0.0, 0.0));
            magic::with(&mut fx.commands, move |m| m.ascension(pos));
            fx.shake.add(0.25);
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("blink", pos));
            fx.sfx.write(Sfx::at("cast_shadow", pos));
        }
        // ============================================================ Waldläufer · Fallensteller
        Ab::SpikeTrap => lay_trap(fx, pe, c, hand, ground, TrapKind::Spike, amt, amt * d.coef2 / d.coef / d.duration, d.radius, crit),
        Ab::FrostTrap => lay_trap(fx, pe, c, hand, ground, TrapKind::Frost, amt, 0.0, d.radius, crit),
        Ab::Minefield => {
            let master = talent_flag(c, TalentFlag::TrapMaster);
            let mut spots = vec![ground];
            for k in 0..5 {
                let a = k as f32 / 5.0 * std::f32::consts::TAU + fx.rng.range(-0.4, 0.4);
                let r = fx.rng.range(d.radius * 0.45, d.radius * 0.95);
                spots.push(ground + Vec3::new(a.cos() * r, 0.0, a.sin() * r));
            }
            for (k, at) in spots.iter().enumerate() {
                let trap = Trap { owner: pe, kind: TrapKind::Mine, left: 30.0, armed: 0.7 + 0.08 * k as f32, amount: amt, dot: 0.0, radius: 2.5, trigger: if master { 2.4 } else { 1.2 }, crit, master };
                fx.commands.spawn((Transform::from_translation(*at), Visibility::default(), trap, DespawnOnExit(AppState::Playing)));
            }
            magic::with(&mut fx.commands, move |m| m.minefield_throw(hand, &spots));
            anim.trigger(Anim::Use);
            fx.sfx.write(Sfx::at("jump", pos));
        }
        // ============================================================ Schamane · Geistwandler
        Ab::FeralSpirits => {
            let mut spots = Vec::new();
            for k in [-1.0f32, 1.0] {
                let at = pos + facing * 1.2 + facing.cross(Vec3::Y) * 2.0 * k;
                classes::spawn_minion(&mut fx.commands, &mut fx.meshes, pa, server, pe, at, c.level, stats, MinionKind::FrostWolf, amt, Some(d.duration));
                spots.push(at);
            }
            magic::with(&mut fx.commands, move |m| m.feral_spirits(pos, &spots));
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("aggro_beast", pos));
        }
        Ab::SpiritWalk => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.0.retain(|x| x.beneficial || !matches!(x.kind, AuraKind::Slow(_) | AuraKind::Root));
                a.apply(Aura::new("spirit_walk", "Geisterwandel", AuraKind::DamageTaken(0.0), d.duration, School::Frost, Glyph::Veil, true));
                a.apply(Aura::new("spirit_walk_speed", "Geisterwandel", AuraKind::Speed(1.4), d.duration, School::Frost, Glyph::Veil, true));
            }
            drop_threat(&mut fx.commands, pe);
            let mut f = end_field(pe, EndKind::Veil, d.duration, 99.0, amt, d.radius, crit);
            f.tick = 99.0;
            field(&mut fx.commands, pos, f);
            magic::with(&mut fx.commands, move |m| m.spirit_walk(pos));
            anim.trigger(Anim::Dodge);
            fx.sfx.write(Sfx::at("blink", pos));
        }
        Ab::SpiritAlpha => {
            let at = pos + facing * 2.5;
            classes::spawn_minion(&mut fx.commands, &mut fx.meshes, pa, server, pe, at, c.level, stats, MinionKind::SpiritAlpha, amt, Some(d.duration));
            let mut hit = Vec::new();
            for (e, p) in enemies_near(others, at, d.radius) {
                if let Ok(mut a) = auras.get_mut(e) {
                    a.apply(Aura::new("stun", "Leitwolf der Geister", AuraKind::Stun, 2.0, School::Frost, Glyph::Alpha, false).from(pe));
                }
                hit.push(p);
            }
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.alpha_howl(at, r, &hit));
            fx.shake.add(0.45);
            anim.trigger(Anim::Taunt);
            fx.sfx.write(Sfx::at("aggro_beast", at));
            fx.sfx.write(Sfx::at("boss_roar", at));
        }
        // ============================================================ Druide · Sternenhüter
        Ab::MoonSickle => {
            let dir = (tpos - pos).with_y(0.0).normalize_or(facing);
            let from = pos + Vec3::Y * 1.3;
            let to = from + dir * d.range;
            let t = target?;
            for (e, p) in enemies_near(others, pos, d.range + 2.0) {
                let w = others.get(e).map(|o| o.2.radius).unwrap_or(0.7) + 1.2;
                if e == t || off_segment(p, pos, pos + dir * d.range) <= w {
                    let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                    fx.dmg.write(DamageMsg::new(pe, e, amount, School::Arcane, DmgKind::Direct, crit));
                }
            }
            magic::with(&mut fx.commands, move |m| m.moon_sickle(from, to));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("launch_arcane", pos));
        }
        Ab::MoonWell => {
            let mut f = end_field(pe, EndKind::MoonWell, d.duration, 1.0, amt, d.radius, crit);
            f.tick = 0.3;
            let e = field(&mut fx.commands, ground, f);
            let r = d.radius;
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Arcane, r, 0.4, d.duration).on_ground().style(magic::seal::style::MOON).sides(5.0).colour(Vec3::new(0.9, 1.2, 2.0)).spin(0.3).strength(0.8), Transform::IDENTITY, Some(e));
            magic::with(&mut fx.commands, move |m| m.moon_well_open(ground, r));
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("impact_arcane", ground));
        }
        Ab::Starfall => {
            let mut f = end_field(pe, EndKind::Starfall, d.duration, 1.0, amt, d.radius, crit);
            f.tick = 0.4;
            field(&mut fx.commands, pos, f);
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.sky_circles_styled(pos, r * 0.4, 0.5, School::Arcane, magic::seal::style::STAR));
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("launch_arcane", pos));
        }
        // ============================================================ Totenbeschwörer · Seelenschmied
        Ab::SoulRend => {
            let t = target?;
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            fx.dmg.write(DamageMsg::new(pe, t, amount, School::Shadow, DmgKind::Direct, crit));
            fx.spec.shards = (fx.spec.shards + 1).min(MAX_SHARDS);
            let h = others.get(t).map(|o| o.2.height).unwrap_or(2.0);
            magic::with(&mut fx.commands, move |m| m.soul_rend(tpos + Vec3::Y * h * 0.6, hand));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("cast_shadow", tpos));
        }
        Ab::SoulBarrage => {
            let t = target?;
            let n = fx.spec.shards;
            if n == 0 {
                return fail(fx, "Keine Seelensplitter.");
            }
            fx.spec.shards = 0;
            let mut foes = vec![t];
            let mut near = enemies_near(others, tpos, d.radius);
            near.retain(|(e, _)| *e != t);
            near.sort_by(|a, b| a.1.distance(tpos).partial_cmp(&b.1.distance(tpos)).unwrap());
            foes.extend(near.into_iter().map(|(e, _)| e));
            for k in 0..n as usize {
                let e = foes[k % foes.len()];
                let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                let a = k as f32 / n as f32 * std::f32::consts::TAU;
                let start = pos + Vec3::Y * 2.2 + Vec3::new(a.cos(), 0.0, a.sin()) * 0.9;
                let bolt = Projectile { src: pe, target: e, speed: 26.0, school: School::Shadow, amount, crit, kind: DmgKind::Direct, aura: None, splash: 0.0, age: 0.0, arc: 1.4, start, style: ProjStyle::Missile };
                fx.commands.spawn((Later { t: 0.08 * k as f32, bolt: Some(bolt) }, DespawnOnExit(AppState::Playing)));
            }
            heal(fx, pe, pe, unit.max_hp * 0.02 * n as f32, School::Shadow, false);
            magic::with(&mut fx.commands, move |m| m.soul_barrage(pos, n));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("launch_shadow", pos));
        }
        Ab::SoulForge => {
            let mut f = end_field(pe, EndKind::SoulForge, d.duration, 1.0, amt, d.radius, crit);
            f.tick = 0.5;
            let e = field(&mut fx.commands, ground, f);
            let r = d.radius;
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Shadow, r, 0.5, d.duration).on_ground().style(magic::seal::style::SIGIL).sides(6.0).colour(Vec3::new(0.7, 1.3, 1.9)).spin(-0.4).strength(0.9), Transform::IDENTITY, Some(e));
            magic::with(&mut fx.commands, move |m| m.soul_forge_open(ground, r));
            fx.shake.add(0.3);
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("hit_metal", ground));
            fx.sfx.write(Sfx::at("cast_shadow", ground));
        }
        _ => return None,
    }
    if matches!(ab, Ab::SpikeTrap | Ab::FrostTrap) {
        anim.trigger(Anim::Use);
        fx.sfx.write(Sfx::at("jump", pos));
    }
    Some(true)
}

/// A trap thrown to where it is to lie.
#[allow(clippy::too_many_arguments)]
fn lay_trap(fx: &mut Fx, pe: Entity, c: &Character, hand: Vec3, at: Vec3, kind: TrapKind, amount: f32, dot: f32, radius: f32, crit: f32) {
    let master = talent_flag(c, TalentFlag::TrapMaster);
    let trap = Trap { owner: pe, kind, left: 30.0, armed: 0.6, amount, dot, radius, trigger: if master { 3.0 } else { 1.5 }, crit, master };
    fx.commands.spawn((Transform::from_translation(at), Visibility::default(), trap, DespawnOnExit(AppState::Playing)));
    magic::with(&mut fx.commands, move |m| m.trap_set(hand, at, radius, kind));
}

/// A channelled ability's tick (the `n`th, from 1). False: not one of this module's.
#[allow(clippy::too_many_arguments)]
pub fn channel_tick(ab: Ab, n: u32, pe: Entity, ptf: &Transform, stats: &Stats, c: &Character, target: Option<Entity>, others: &Query<(Entity, &GlobalTransform, &Unit), impl bevy::ecs::query::QueryFilter>, fx: &mut Fx) -> bool {
    if channel_ticks(ab).is_none() {
        return false;
    }
    let pos = ptf.translation;
    let d = def(ab);
    match ab {
        Ab::Barrage => {
            let Some(t) = target else { return true };
            let Ok((_, gt, _)) = others.get(t) else { return true };
            let tpos = gt.translation();
            // (the first arrow and every other at the target, the rest at whoever stands about it)
            let near = enemies_near(others, tpos, d.radius);
            let e = if n % 2 == 1 || near.is_empty() { t } else { near[(n as usize / 2) % near.len()].0 };
            if others.get(e).is_ok_and(|o| o.2.dead) {
                return true;
            }
            let (amount, crit) = dmg_roll(ab, stats, c.class, &mut fx.rng, 0.0);
            let side = ptf.right() * fx.rng.range(-0.5, 0.5);
            let start = pos + Vec3::Y * 1.6 + *ptf.forward() * 0.6 + side;
            let arrow = spawn_projectile(&mut fx.commands, &fx.vfx, Projectile {
                src: pe, target: e, speed: 46.0, school: School::Physical, amount, crit, kind: DmgKind::Ranged, aura: None, splash: 0.0, age: 0.0, arc: 1.2, start, style: ProjStyle::Arrow,
            });
            fx.commands.entity(arrow).try_insert(magic::spells::Trail::new(School::Physical, ProjStyle::Arrow, 0.8));
            let dir = (tpos - pos).with_y(0.0).normalize_or(Vec3::Z);
            magic::with(&mut fx.commands, move |m| m.barrage_loose(start, dir));
            fx.sfx.write(Sfx::at("crossbow", pos));
        }
        Ab::Tranquility => {
            let amount = base_amount(ab, stats, c.class) * 2.5;
            heal(fx, pe, pe, amount, School::Nature, false);
            let mut to = vec![pos];
            for (e, gt, u) in others.iter() {
                if matches!(u.faction, Faction::Ally | Faction::Player) && !u.dead && gt.translation().distance(pos) <= d.radius {
                    heal(fx, pe, e, amount, School::Nature, true);
                    to.push(gt.translation());
                }
            }
            magic::with(&mut fx.commands, move |m| m.tranquility(pos, n, &to));
            if n == 1 || n % 2 == 0 {
                fx.sfx.write(Sfx::at("heal", pos));
            }
        }
        _ => {}
    }
    true
}

// ---------------------------------------------------------------- systems

/// The fields at work.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn fields_tick(
    mut commands: Commands,
    time: Res<Time>,
    mut fields: Query<(Entity, &mut EndField, &mut Transform), Without<Caster>>,
    heroes: Query<(Entity, &Transform, &Unit, Has<Player>), With<Caster>>,
    units: Query<(Entity, &GlobalTransform, &Unit), Without<Player>>,
    mut auras: Query<&mut Auras>,
    mut knock: Query<&mut Knockback>,
    mut dmg: MessageWriter<DamageMsg>,
    mut sfx: MessageWriter<Sfx>,
    mut m: ResMut<MagicFx>,
    mut rng: ResMut<Rng>,
    mut st: ResMut<SpecState>,
    mut second: ResMut<PartnerSpec>,
) {
    let dt = time.delta_secs();
    for (e, mut f, mut tf) in &mut fields {
        f.left -= dt;
        f.tick -= dt;
        let age = f.life - f.left;
        // (fields about the hero go with them, and end when they fall)
        if matches!(f.kind, EndKind::Tempest | EndKind::Starfall | EndKind::Veil | EndKind::Lich | EndKind::Ascend) {
            match heroes.get(f.owner) {
                Ok((_, ptf, pu, _)) if !pu.dead => tf.translation = ptf.translation,
                _ => f.left = 0.0,
            }
        }
        if let EndKind::FrostOrb { dir, speed, y0, y1 } = f.kind {
            let k = (age / f.life).clamp(0.0, 1.0);
            tf.translation += dir * speed * dt;
            tf.translation.y = y0 + (y1 - y0) * (k * 3.0).min(1.0);
        }
        let c = tf.translation;
        let foes = || units.iter().filter(|(_, _, u)| u.faction == Faction::Hostile && !u.dead);
        let roll = |rng: &mut Rng, amount: f32, crit: f32| {
            let crit = rng.chance(crit);
            (amount * rng.range(0.92, 1.08) * if crit { CRIT_MULT } else { 1.0 }, crit)
        };
        // (the hero and every companion: whom a banner, a well, a totem is for)
        let mut friends: Vec<(Entity, Vec3, f32)> = Vec::new();
        if matches!(f.kind, EndKind::Banner | EndKind::MoonWell) && f.tick <= 0.0 {
            for (h, htf, hu, _) in heroes.iter() {
                if !hu.dead && flat(htf.translation - c).length() <= f.radius {
                    friends.push((h, htf.translation, hu.max_hp));
                }
            }
            for (u, g, unit) in units.iter() {
                if matches!(unit.faction, Faction::Ally | Faction::Player) && !unit.dead && flat(g.translation() - c).length() <= f.radius && !friends.iter().any(|x| x.0 == u) {
                    friends.push((u, g.translation(), unit.max_hp));
                }
            }
        }
        let acts = f.tick <= 0.0 && f.left > 0.0;
        if acts {
            f.tick = f.every;
            f.n += 1;
        }
        match f.kind {
            EndKind::Banner => {
                m.war_banner_air(c, f.radius, dt);
                if acts {
                    for (u, _, _) in &friends {
                        if let Ok(mut a) = auras.get_mut(*u) {
                            a.apply(Aura::new("war_banner", "Kriegsbanner", AuraKind::DamageDone(1.15), f.every + 0.5, School::Fire, Glyph::Banner, true).from(f.owner));
                            a.apply(Aura::new("war_banner_guard", "Kriegsbanner", AuraKind::DamageTaken(0.9), f.every + 0.5, School::Fire, Glyph::Banner, true).from(f.owner));
                        }
                    }
                }
            }
            EndKind::FrostOrb { .. } => {
                m.frost_orb_roll(c, f.radius, dt);
                if acts {
                    let mut hits = Vec::new();
                    for (u, g, unit) in foes() {
                        if flat(g.translation() - c).length() <= f.radius + unit.radius {
                            let (amount, crit) = roll(&mut rng, f.amount, f.crit);
                            dmg.write(DamageMsg::new(f.owner, u, amount, School::Frost, DmgKind::Direct, crit));
                            if let Ok(mut a) = auras.get_mut(u) {
                                a.apply(Aura::new("frost_orb", "Frostsphäre", AuraKind::Slow(0.4), f.every + 0.6, School::Frost, Glyph::Snowflake, false).from(f.owner));
                            }
                            hits.push(g.translation() + Vec3::Y * unit.height * 0.5);
                        }
                    }
                    m.frost_orb_pulse(c, f.radius, &hits);
                    if !hits.is_empty() {
                        sfx.write(Sfx::at("frost_nova", c));
                    }
                }
                if f.left <= 0.0 {
                    m.frost_burst(c, 1.0);
                }
            }
            EndKind::FlameWall { a, b } => {
                m.flame_wall_air(a, b, (f.left / 0.4).min(1.0), dt);
                if acts {
                    let along = (b - a).with_y(0.0).normalize_or(Vec3::X);
                    for (u, g, unit) in foes() {
                        let p = g.translation();
                        if off_segment(p, a, b) <= 1.3 + unit.radius {
                            let (amount, crit) = roll(&mut rng, f.amount, f.crit);
                            dmg.write(DamageMsg::new(f.owner, u, amount, School::Fire, DmgKind::Direct, crit));
                            // (thrown back from the wall, on the side it stood)
                            let off = (p - a).with_y(0.0);
                            let side = Vec3::Y.cross(along);
                            let away = if off.dot(side) >= 0.0 { side } else { -side };
                            if unit.rank != Rank::Boss {
                                if let Ok(mut k) = knock.get_mut(u) {
                                    k.0 = away * 9.0;
                                }
                            }
                            m.fire_burst(p + Vec3::Y * unit.height * 0.5, 0.4);
                        }
                    }
                }
            }
            EndKind::Quake => {
                m.quake_air(c, f.radius, dt);
                if acts {
                    let mut hits = Vec::new();
                    for (u, g, unit) in foes() {
                        if flat(g.translation() - c).length() <= f.radius + unit.radius {
                            let (amount, crit) = roll(&mut rng, f.amount, f.crit);
                            dmg.write(DamageMsg::new(f.owner, u, amount, School::Nature, DmgKind::Direct, crit));
                            if let Ok(mut a) = auras.get_mut(u) {
                                a.apply(Aura::new("earthquake", "Erdbeben", AuraKind::Slow(0.5), f.every + 0.6, School::Nature, Glyph::Quake, false).from(f.owner));
                                if rng.chance(0.25) && unit.rank != Rank::Boss {
                                    a.apply(Aura::new("stun", "Erdbeben", AuraKind::Stun, 1.0, School::Nature, Glyph::Quake, false).from(f.owner));
                                }
                            }
                            hits.push(g.translation());
                        }
                    }
                    m.quake_tick(c, f.radius, &hits);
                    sfx.write(Sfx::at("hit_2", c));
                }
            }
            EndKind::Tempest => {
                m.tempest_air(c, f.radius, age, dt);
                // (whoever is in reach is drawn in toward the hero)
                for (u, g, unit) in foes() {
                    let to = flat(c - g.translation());
                    if to.length() <= f.radius && to.length() > 1.6 && unit.rank != Rank::Boss {
                        if let Ok(mut k) = knock.get_mut(u) {
                            k.0 = Vec3::new(to.x, 0.0, to.y).normalize_or_zero() * 5.0;
                        }
                    }
                }
                if acts {
                    let mut n = 0;
                    for (u, g, unit) in foes() {
                        if flat(g.translation() - c).length() <= f.radius + unit.radius {
                            let (amount, crit) = roll(&mut rng, f.amount, f.crit);
                            dmg.write(DamageMsg::new(f.owner, u, amount, School::Physical, DmgKind::Melee, crit));
                            m.blow(g.translation() + Vec3::Y * unit.height * 0.5, 0.15);
                            n += 1;
                        }
                    }
                    if n > 0 {
                        sfx.write(Sfx::at(if f.n % 2 == 0 { "swing_1" } else { "swing_2" }, c));
                    }
                }
            }
            EndKind::Web => {
                m.web_air(c, f.radius, dt);
                if acts {
                    let mut held = Vec::new();
                    for (u, g, unit) in foes() {
                        if flat(g.translation() - c).length() <= f.radius + unit.radius {
                            if let Ok(mut a) = auras.get_mut(u) {
                                a.apply(Aura::new("astral_web", "Astralnetz", AuraKind::Slow(0.3), f.every + 0.4, School::Arcane, Glyph::Weave, false).from(f.owner));
                            }
                            held.push(g.translation() + Vec3::Y * unit.height * 0.6);
                        }
                    }
                    m.web_threads(c, &held);
                }
            }
            EndKind::MoonWell => {
                m.moon_well_air(c, f.radius, dt);
                if acts {
                    for (u, g, unit) in foes() {
                        if flat(g.translation() - c).length() <= f.radius + unit.radius {
                            let (amount, crit) = roll(&mut rng, f.amount, f.crit);
                            dmg.write(DamageMsg::new(f.owner, u, amount, School::Arcane, DmgKind::Direct, crit));
                        }
                    }
                    let mut healed = Vec::new();
                    for (u, p, max) in &friends {
                        dmg.write(DamageMsg { src: Some(f.owner), dst: *u, amount: max * 0.02, school: School::Arcane, kind: DmgKind::Heal, crit: false, quiet: *u != f.owner });
                        healed.push(*p);
                    }
                    m.moon_well_pulse(c, f.radius, &healed);
                }
            }
            EndKind::Starfall => {
                m.starfall_air(c, dt);
                if acts {
                    let list: Vec<Vec3> = foes().filter(|(_, g, _)| flat(g.translation() - c).length() <= f.radius).map(|(_, g, _)| g.translation()).collect();
                    if !list.is_empty() {
                        let at = list[rng.range(0.0, list.len() as f32 - 0.001) as usize];
                        let mut g = GroundEffect::new(f.owner, Faction::Player, at, 3.0, f.amount, School::Arcane);
                        g.delay = 0.45;
                        g.crit_chance = f.crit;
                        g.vfx_scale = 0.7;
                        g.look = GroundLook::Auto;
                        commands.spawn((g, DespawnOnExit(AppState::Playing)));
                        m.falling_star(at, 0.45, 0.9);
                    }
                }
            }
            EndKind::SoulForge => {
                m.soul_forge_air(c, f.radius, dt);
                if acts {
                    for (u, g, unit) in foes() {
                        if flat(g.translation() - c).length() <= f.radius + unit.radius {
                            let (amount, crit) = roll(&mut rng, f.amount, f.crit);
                            dmg.write(DamageMsg::new(f.owner, u, amount, School::Shadow, DmgKind::Direct, crit));
                        }
                    }
                    // (every second blow of the hammer, a shard for the smith)
                    if f.n % 2 == 0 {
                        let first = heroes.get(f.owner).is_ok_and(|h| h.3);
                        let s = if first { &mut st.shards } else { &mut second.0.shards };
                        *s = (*s + 1).min(MAX_SHARDS);
                        let to = heroes.get(f.owner).map(|h| h.1.translation).unwrap_or(c);
                        m.soul_forge_strike(c, to);
                        sfx.write(Sfx::at("hit_metal", c));
                    } else {
                        m.soul_forge_strike(c, c);
                    }
                }
            }
            EndKind::Veil => {
                m.veil_air(c, dt);
                if f.left <= 0.0 {
                    let mut hits = Vec::new();
                    for (u, g, unit) in foes() {
                        if flat(g.translation() - c).length() <= f.radius + unit.radius {
                            let (amount, crit) = roll(&mut rng, f.amount, f.crit);
                            dmg.write(DamageMsg::new(f.owner, u, amount, School::Frost, DmgKind::Direct, crit));
                            hits.push(g.translation() + Vec3::Y * unit.height * 0.5);
                        }
                    }
                    m.veil_burst(c, f.radius, &hits);
                    sfx.write(Sfx::at("frost_nova", c));
                }
            }
            EndKind::Lich => m.lich_air(c, dt),
            EndKind::Ascend => m.ascension_air(c, dt),
        }
        if f.left <= 0.0 {
            commands.entity(e).try_despawn();
        }
    }
}

/// The traps: lying ready, and springing when a foe comes near; a hero has three spike traps at most, the oldest
/// gives way.
#[allow(clippy::type_complexity)]
fn traps_tick(
    mut commands: Commands,
    time: Res<Time>,
    mut traps: Query<(Entity, &mut Trap, &Transform)>,
    units: Query<(Entity, &GlobalTransform, &Unit)>,
    mut auras: Query<&mut Auras>,
    mut knock: Query<&mut Knockback>,
    mut dmg: MessageWriter<DamageMsg>,
    mut sfx: MessageWriter<Sfx>,
    mut m: ResMut<MagicFx>,
    mut rng: ResMut<Rng>,
    mut shake: ResMut<vfx::Shake>,
) {
    let dt = time.delta_secs();
    // (the spike traps beyond three, the oldest first)
    let mut spikes: Vec<(Entity, Entity, f32)> = traps.iter().filter(|t| t.1.kind == TrapKind::Spike).map(|t| (t.0, t.1.owner, t.1.left)).collect();
    spikes.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap());
    let mut gone = Vec::new();
    let mut owners: Vec<(Entity, usize)> = Vec::new();
    for (e, o, _) in spikes {
        match owners.iter_mut().find(|x| x.0 == o) {
            Some(x) => {
                x.1 += 1;
                if x.1 > MAX_SPIKE_TRAPS {
                    gone.push(e);
                }
            }
            None => owners.push((o, 1)),
        }
    }
    for (e, mut t, tf) in &mut traps {
        let at = tf.translation;
        t.left -= dt;
        t.armed -= dt;
        if t.left <= 0.0 || gone.contains(&e) || units.get(t.owner).is_err() {
            m.dust_ring(at, 0.8, 0.4);
            commands.entity(e).try_despawn();
            continue;
        }
        m.trap_idle(at, t.kind, t.armed <= 0.0, dt);
        if t.armed > 0.0 {
            continue;
        }
        let foes = || units.iter().filter(|(_, _, u)| u.faction == Faction::Hostile && !u.dead);
        if !foes().any(|(_, g, u)| flat(g.translation() - at).length() <= t.trigger + u.radius) {
            continue;
        }
        // ---- it springs
        let mut hits = Vec::new();
        for (u, g, unit) in foes() {
            let p = g.translation();
            if flat(p - at).length() > t.radius + unit.radius {
                continue;
            }
            let c = rng.chance(t.crit);
            let amount = t.amount * rng.range(0.92, 1.08) * if c { CRIT_MULT } else { 1.0 };
            let school = match t.kind {
                TrapKind::Spike => School::Physical,
                TrapKind::Frost => School::Frost,
                TrapKind::Mine => School::Fire,
            };
            dmg.write(DamageMsg::new(t.owner, u, amount, school, DmgKind::Direct, c));
            if let Ok(mut a) = auras.get_mut(u) {
                match t.kind {
                    TrapKind::Spike => {
                        a.apply(Aura::new("spike_trap", "Stachelfalle", AuraKind::Dot(t.dot), def(Ab::SpikeTrap).duration, School::Physical, Glyph::Caltrop, false).from(t.owner));
                    }
                    TrapKind::Frost => {
                        if unit.rank != Rank::Boss {
                            a.apply(Aura::new("stun", "Frostfalle", AuraKind::Stun, def(Ab::FrostTrap).duration, School::Frost, Glyph::IceTrap, false).from(t.owner));
                        }
                        a.apply(Aura::new("frost_trap", "Frostfalle", AuraKind::Slow(0.5), def(Ab::FrostTrap).duration + 3.0, School::Frost, Glyph::IceTrap, false).from(t.owner));
                    }
                    TrapKind::Mine => {}
                }
                if t.master {
                    a.apply(Aura::new("trap_master", "Fallenmeister", AuraKind::Slow(0.5), 3.0, School::Frost, Glyph::Caltrop, false).from(t.owner));
                }
            }
            if t.kind == TrapKind::Mine && unit.rank != Rank::Boss {
                if let Ok(mut k) = knock.get_mut(u) {
                    k.0 = (p - at).with_y(0.0).normalize_or(Vec3::X) * 11.0;
                }
            }
            hits.push(p + Vec3::Y * unit.height * 0.5);
        }
        match t.kind {
            TrapKind::Spike => {
                m.spike_trap_spring(at, t.radius, &hits);
                sfx.write(Sfx::at("hit_metal", at));
            }
            TrapKind::Frost => {
                m.frost_trap_spring(at, t.radius, &hits);
                sfx.write(Sfx::at("frost_nova", at));
            }
            TrapKind::Mine => {
                m.mine_blast(at, t.radius);
                shake.add(0.25);
                sfx.write(Sfx::at("explosion", at));
            }
        }
        commands.entity(e).try_despawn();
    }
}

/// The falcon diving at its prey, until its dives are done or the prey has fallen.
#[allow(clippy::type_complexity)]
fn falcons_tick(mut commands: Commands, time: Res<Time>, mut falcons: Query<(Entity, &mut Falcon)>, units: Query<(&GlobalTransform, &Unit)>, mut auras: Query<&mut Auras>, mut dmg: MessageWriter<DamageMsg>, mut sfx: MessageWriter<Sfx>, mut m: ResMut<MagicFx>, mut rng: ResMut<Rng>) {
    for (e, mut f) in &mut falcons {
        f.t -= time.delta_secs();
        let prey = units.get(f.target).ok().filter(|(_, u)| !u.dead);
        let Some((g, u)) = prey else {
            commands.entity(e).try_despawn();
            continue;
        };
        if f.t > 0.0 {
            continue;
        }
        f.t = f.every;
        f.dives = f.dives.saturating_sub(1);
        let c = rng.chance(f.crit);
        let amount = f.amount * rng.range(0.92, 1.08) * if c { CRIT_MULT } else { 1.0 };
        let at = g.translation() + Vec3::Y * u.height * 0.6;
        // (the blow lands as the falcon does, a moment after it stoops)
        dmg.write(DamageMsg::new(f.owner, f.target, amount, School::Nature, DmgKind::Direct, c));
        if let Ok(mut a) = auras.get_mut(f.target) {
            a.apply(Aura::new("falcon_strike", "Sturzfalke", AuraKind::Slow(0.3), 2.0, School::Nature, Glyph::Falcon, false).from(f.owner));
        }
        let side = rng.range(0.0, std::f32::consts::TAU);
        m.falcon_dive(at, side);
        sfx.write(Sfx::at("aggro_beast", at));
        if f.dives == 0 {
            commands.entity(e).try_despawn();
        }
    }
}

/// Echoes out of the void, and bolts sent on a moment later.
fn echoes_tick(mut commands: Commands, time: Res<Time>, vfx_assets: Res<vfx::VfxAssets>, mut echoes: Query<(Entity, &mut Echo)>, mut later: Query<(Entity, &mut Later)>, units: Query<(&GlobalTransform, &Unit)>, mut dmg: MessageWriter<DamageMsg>, mut m: ResMut<MagicFx>) {
    let dt = time.delta_secs();
    for (e, mut x) in &mut echoes {
        x.t -= dt;
        if x.t > 0.0 {
            continue;
        }
        commands.entity(e).try_despawn();
        let Ok((g, u)) = units.get(x.dst) else { continue };
        if u.dead {
            continue;
        }
        dmg.write(DamageMsg { src: Some(x.owner), dst: x.dst, amount: x.amount, school: x.school, kind: DmgKind::Periodic, crit: false, quiet: false });
        m.void_echo(g.translation() + Vec3::Y * u.height * 0.55);
    }
    for (e, mut l) in &mut later {
        l.t -= dt;
        if l.t > 0.0 {
            continue;
        }
        commands.entity(e).try_despawn();
        if let Some(b) = l.bolt.take() {
            if units.get(b.target).is_ok_and(|(_, u)| !u.dead) {
                let (school, style) = (b.school, b.style);
                let p = spawn_projectile(&mut commands, &vfx_assets, b);
                commands.entity(p).try_insert(magic::spells::Trail::new(school, style, 0.8));
            }
        }
    }
}

/// What the abilities of mastery answer to: blows dealt (the web shares them, the ascended's echo, the lich's leech,
/// the passive talents of the third ways) and deaths (soul hunger); the soul shards seen going round their smith.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn reactions(
    mut commands: Commands,
    time: Res<Time>,
    character: Res<Character>,
    mut st: ResMut<SpecState>,
    mut done: MessageReader<DamageDone>,
    mut died: MessageReader<Died>,
    mut player: Query<(Entity, &Transform, &mut Unit), With<Player>>,
    units: Query<(Entity, &GlobalTransform, &Unit), Without<Player>>,
    pets: Query<&Pet>,
    auras: Query<&Auras>,
    mut dmg: MessageWriter<DamageMsg>,
    mut m: ResMut<MagicFx>,
    mut rng: ResMut<Rng>,
    mut age: Local<f32>,
) {
    let dt = time.delta_secs();
    *age += dt;
    let Ok((pe, ptf, mut pu)) = player.single_mut() else {
        for _ in done.read() {}
        for _ in died.read() {}
        return;
    };
    let c = &*character;
    let flag = |f: TalentFlag| talent_flag(c, f);
    let pos = ptf.translation;
    let (endless, starlight, storm_fur) = (flag(TalentFlag::EndlessRage), flag(TalentFlag::Starlight), flag(TalentFlag::StormFur));
    let (ascended, lich) = auras.get(pe).map(|a| (a.has("astral_ascension"), a.has("lich_form"))).unwrap_or_default();
    // (the foes held in the hero's web, gathered once a frame when they are needed)
    let mut webbed: Option<Vec<(Entity, Vec3)>> = None;
    for d in done.read() {
        if d.kind == DmgKind::Heal || d.dst == pe || d.amount <= 0.0 {
            continue;
        }
        let mine = d.src == Some(pe);
        let my_pet = d.src.and_then(|s| pets.get(s).ok()).is_some_and(|p| p.owner == pe);
        if !mine && !my_pet {
            continue;
        }
        let Ok((_, dgt, du)) = units.get(d.dst) else { continue };
        if du.faction != Faction::Hostile {
            continue;
        }
        let dpos = dgt.translation() + Vec3::Y * du.height * 0.6;
        // (what the web or an echo deals itself goes on no further)
        let echo_of = d.kind == DmgKind::Periodic && d.quiet;
        if mine && endless && d.kind == DmgKind::Melee && d.crit && !pu.dead {
            pu.res = (pu.res + 5.0).min(pu.max_res);
        }
        if mine && starlight && d.crit && d.school == School::Arcane && d.kind != DmgKind::Periodic && !pu.dead {
            dmg.write(DamageMsg { src: Some(pe), dst: pe, amount: pu.max_hp * 0.02, school: School::Arcane, kind: DmgKind::Heal, crit: false, quiet: true });
            m.starlight_mend(pos);
        }
        if my_pet && storm_fur && d.kind == DmgKind::Melee && units.get(d.src.unwrap()).is_ok_and(|u| matches!(u.2.name.as_str(), "Frostwolf" | "Leitwolf")) && rng.chance(0.2) {
            dmg.write(DamageMsg::new(pe, d.dst, d.amount * 0.5, School::Nature, DmgKind::Direct, false));
            m.lightning(dpos + Vec3::new(rng.range(-2.0, 2.0), 16.0, rng.range(-2.0, 2.0)), dpos, magic::spells::BOLT_BLUE, 0.0, true);
        }
        if mine && lich && !pu.dead {
            dmg.write(DamageMsg { src: Some(pe), dst: pe, amount: d.amount * 0.1, school: School::Shadow, kind: DmgKind::Heal, crit: false, quiet: true });
        }
        if echo_of {
            continue;
        }
        if mine && ascended && d.kind == DmgKind::Direct {
            commands.spawn((Echo { owner: pe, dst: d.dst, t: 1.0, amount: d.amount * 0.3, school: d.school }, DespawnOnExit(AppState::Playing)));
        }
        let held = auras.get(d.dst).is_ok_and(|a| a.0.iter().any(|x| x.id == "astral_web" && x.src == Some(pe)));
        if held {
            let list = webbed.get_or_insert_with(|| {
                units
                    .iter()
                    .filter(|(e, _, u)| u.faction == Faction::Hostile && !u.dead && auras.get(*e).is_ok_and(|a| a.0.iter().any(|x| x.id == "astral_web" && x.src == Some(pe))))
                    .map(|(e, g, u)| (e, g.translation() + Vec3::Y * u.height * 0.6))
                    .collect()
            });
            let share = d.amount * 0.3;
            for (e, p) in list.iter().filter(|(e, _)| *e != d.dst).take(8) {
                dmg.write(DamageMsg { src: Some(pe), dst: *e, amount: share, school: d.school, kind: DmgKind::Periodic, crit: false, quiet: true });
                m.web_share(dpos, *p);
            }
        }
    }
    // ---- deaths: a soul for the smith's hunger
    let hunger = flag(TalentFlag::SoulHunger);
    for x in died.read() {
        if !hunger || x.entity == pe {
            continue;
        }
        let Ok((_, xg, xu)) = units.get(x.entity) else { continue };
        if xu.faction == Faction::Hostile && xg.translation().distance(pos) <= 15.0 && st.shards < MAX_SHARDS {
            st.shards += 1;
            m.soul_rend(xg.translation() + Vec3::Y * xu.height * 0.6, pos + Vec3::Y * 1.6);
        }
    }
    if pu.dead {
        st.shards = 0;
    }
    // ---- the shards going round their smith
    if st.shards > 0 && c.class == Class::Necromancer {
        m.soul_shards(pos, st.shards, *age, dt);
    }
}

pub struct MasteryPlugin;

impl Plugin for MasteryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (fields_tick, traps_tick, falcons_tick, echoes_tick).in_set(CombatSet::Act).run_if(in_state(AppState::Playing).and_then(sim_running)))
            .add_systems(Update, reactions.in_set(CombatSet::React).run_if(in_state(AppState::Playing).and_then(sim_running)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::abilities::{ABILITIES, ENDGAME_LEVELS};

    /// Every ability of mastery goes out through this module: the two last of each class and the third ways', and no
    /// other; each channelled one has its ticks.
    #[test]
    fn every_ability_of_mastery_is_handled() {
        let src = include_str!("mastery.rs");
        let third: Vec<Ab> = crate::data::specs::Spec::ALL.iter().filter(|s| crate::data::specs::of_class(s.class())[2] == **s).flat_map(|s| s.def().skills).collect();
        let last: Vec<Ab> = ABILITIES.iter().filter(|d| ENDGAME_LEVELS.contains(&d.level)).map(|d| d.id).collect();
        assert_eq!(third.len(), 18);
        assert_eq!(last.len(), 12);
        for ab in third.iter().chain(last.iter()) {
            assert!(OWN.contains(ab), "{ab:?}");
            assert!(src.contains(&format!("Ab::{ab:?} =>")) || src.contains(&format!("Ab::{ab:?} |")), "{ab:?}: not handled");
            if def(*ab).channel > 0.0 {
                assert!(channel_ticks(*ab).is_some(), "{ab:?}: a channel without ticks");
            }
        }
        assert_eq!(OWN.len(), third.len() + last.len());
    }
}
