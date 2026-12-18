//! The abilities of the ascents (see `data::ascents`): the second way each hero takes from level 40 on, on top of the
//! way they took at level 10, three abilities each. They go out before every other (see `abilities::execute`) and are
//! made of what is already there (ground effects, auras, a dash, knockback) and of this module's own: a lasting field
//! ([`AscField`]: a portal, a tornado, a snare, a storm, a gate, a dome, a swarm …) and a blow that lands a moment later
//! ([`AscLater`]: a lance reaching a foe, the phoenix coming back, an aftershock). What they look like is in
//! `magic::ascfx`.

use super::abilities::{base_amount, talent_flag, Caster, Fx};
use super::auras::{Aura, AuraKind, Auras};
use super::classes;
use super::projectile::GroundEffect;
use super::{CombatSet, DamageMsg, DmgKind, Faction, Player, Stats, Unit, CRIT_MULT};
use crate::assets::Anim;
use crate::audio::Sfx;
use crate::data::abilities::{def, form_use, Ab, Glyph};
use crate::data::talents::TalentFlag;
use crate::data::{Class, Rank, School};
use crate::magic::{self, MagicFx};
use crate::models::{AnimCtl, ProcAssets};
use crate::player::{Dash, Knockback, Mover};
use crate::save::Character;
use crate::states::{sim_running, AppState};
use crate::util::*;
use bevy::prelude::*;

/// The abilities this module sends out: every ascent's three.
pub const OWN: [Ab; 36] = [
    Ab::RadiantLance,
    Ab::Judgment,
    Ab::Supernova,
    Ab::EarthenSpires,
    Ab::Upheaval,
    Ab::Fissure,
    Ab::FrostLance,
    Ab::GlacialCrown,
    Ab::AbsoluteZero,
    Ab::Phoenix,
    Ab::FirePortal,
    Ab::FireTornado,
    Ab::WindSlash,
    Ab::Cyclone,
    Ab::DustDevils,
    Ab::StormLance,
    Ab::VoltaicSnare,
    Ab::Thunderstrike,
    Ab::TidalLance,
    Ab::KrakenCrown,
    Ab::Tsunami,
    Ab::LavaGeyser,
    Ab::PyreCrown,
    Ab::CinderFall,
    Ab::AuroraVeil,
    Ab::VerdantGate,
    Ab::Aegis,
    Ab::ElectricSphere,
    Ab::Blizzard,
    Ab::StormFront,
    Ab::Rift,
    Ab::Singularity,
    Ab::BlackFlame,
    Ab::ToxicBloom,
    Ab::CorrosionCloud,
    Ab::PlagueSwarm,
];

/// How far either side of a lance's or a rift's way a foe is still struck.
const LINE_WIDE: f32 = 1.6;

/// A lasting field of an ascent's: on the ground where it was made, going after the foes (a cyclone, a dust devil),
/// or (the storm, the dome, the swarm) going with the hero.
#[derive(Component)]
pub struct AscField {
    pub owner: Entity,
    pub kind: AscKind,
    pub left: f32,
    pub life: f32,
    /// seconds until it acts again
    pub tick: f32,
    pub every: f32,
    pub amount: f32,
    /// what it heals each time it acts (the veil, the gate)
    pub heal: f32,
    pub radius: f32,
    pub crit: f32,
    /// how often it has acted
    pub n: u32,
    /// the foes it holds (the absolute zero's)
    pub held: Vec<Entity>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AscKind {
    /// the glowing tear from `a` to `b` (Glutspalte)
    Fissure { a: Vec3, b: Vec3 },
    /// the cold holding its foes, and breaking (Absoluter Nullpunkt)
    AbsoluteZero,
    /// the ring of fire raining embers (Glutportal)
    FirePortal,
    /// the tornado of fire drawing foes in (Flammenwirbel)
    FireTornado,
    /// a cyclone going to the nearest foe (Zyklon), or a dust devil hunting one (Staubteufel: its number)
    Cyclone { speed: f32 },
    DustDevil { k: u32, dir: Vec3 },
    /// the snare of lightning (Voltschlinge)
    Snare,
    /// strokes out of the gathered storm (Donnerhall)
    Thunder,
    /// the kraken's arms (Krakenkrone)
    Kraken,
    /// the lava lying (Lavageysir)
    Lava,
    /// the crown's glow, only to be seen (Glutkrone)
    Pyre,
    /// the northern lights healing (Polarlichtschleier)
    Aurora,
    /// the gate of vines (Grünes Tor), facing the hero who grew it
    Gate { facing: Vec3 },
    /// the dome over the hero (Ägide)
    Aegis,
    /// the sphere of lightning (Wetterleuchten)
    Sphere,
    /// the storm of snow (Schneesturm)
    Blizzard,
    /// the storm over the hero (Unwetter)
    StormFront,
    /// the point of the void drawing in, and its collapse (Singularität)
    Singularity,
    /// the cloud of acid (Ätzwolke)
    Corrosion,
    /// the swarm hunting about the hero (Seuchenschwarm)
    Swarm,
}

impl AscKind {
    /// Whether it goes with its hero (and ends when they fall).
    fn follows(self) -> bool {
        matches!(self, AscKind::Aegis | AscKind::StormFront | AscKind::Swarm)
    }
}

/// A blow landing a moment after its ability (a lance reaching the foe, the phoenix coming back, an aftershock).
#[derive(Component)]
pub struct AscLater {
    pub t: f32,
    pub src: Entity,
    pub dst: Entity,
    pub amount: f32,
    pub school: School,
    pub crit: bool,
    pub aura: Option<Aura>,
    /// thrown this way (not the great foes)
    pub knock: Vec3,
}

fn field(commands: &mut Commands, at: Vec3, f: AscField) -> Entity {
    commands.spawn((Transform::from_translation(at), Visibility::default(), f, DespawnOnExit(AppState::Playing))).id()
}

#[allow(clippy::too_many_arguments)]
fn asc_field(owner: Entity, kind: AscKind, life: f32, every: f32, amount: f32, radius: f32, crit: f32) -> AscField {
    AscField { owner, kind, left: life, life, tick: 0.0, every, amount, heal: 0.0, radius, crit, n: 0, held: Vec::new() }
}

/// Distance of `p` from the segment a–b, on the ground, and how far along it (0 at `a`, 1 at `b`).
fn off_segment(p: Vec3, a: Vec3, b: Vec3) -> (f32, f32) {
    let ap = flat(p - a);
    let ab = flat(b - a);
    let k = (ap.dot(ab) / ab.length_squared().max(1e-3)).clamp(0.0, 1.0);
    ((ap - ab * k).length(), k)
}

/// A foe as this module needs it: who, where, how tall, how wide, whether one of the great.
#[derive(Clone, Copy)]
struct Foe {
    e: Entity,
    p: Vec3,
    h: f32,
    big: bool,
}

/// The foes on the way from `a` to `b`, nearest first.
fn foes_on_line(others: &Query<(Entity, &GlobalTransform, &Unit), impl bevy::ecs::query::QueryFilter>, a: Vec3, b: Vec3, wide: f32) -> Vec<(Foe, f32)> {
    let mut out: Vec<(Foe, f32)> = others
        .iter()
        .filter(|(_, _, u)| u.faction == Faction::Hostile && !u.dead)
        .filter_map(|(e, g, u)| {
            let p = g.translation();
            let (off, k) = off_segment(p, a, b);
            (off <= wide + u.radius).then_some((Foe { e, p, h: u.height, big: u.rank == Rank::Boss }, k))
        })
        .collect();
    out.sort_by(|x, y| x.1.partial_cmp(&y.1).unwrap());
    out
}

fn foes_near(others: &Query<(Entity, &GlobalTransform, &Unit), impl bevy::ecs::query::QueryFilter>, c: Vec3, r: f32) -> Vec<Foe> {
    others
        .iter()
        .filter(|(_, _, u)| u.faction == Faction::Hostile && !u.dead)
        .filter(|(_, g, u)| flat(g.translation() - c).length() <= r + u.radius)
        .map(|(e, g, u)| Foe { e, p: g.translation(), h: u.height, big: u.rank == Rank::Boss })
        .collect()
}

fn roll(fx: &mut Fx, amount: f32, crit: f32) -> (f32, bool) {
    let c = fx.rng.chance(crit);
    (amount * fx.rng.range(0.92, 1.08) * if c { CRIT_MULT } else { 1.0 }, c)
}

fn heal(fx: &mut Fx, pe: Entity, to: Entity, amount: f32, school: School, quiet: bool) {
    fx.dmg.write(DamageMsg { src: Some(pe), dst: to, amount, school, kind: DmgKind::Heal, crit: false, quiet });
}

fn later(fx: &mut Fx, l: AscLater) {
    fx.commands.spawn((l, DespawnOnExit(AppState::Playing)));
}

/// What one of the ascents' abilities does. None: not one of them.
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
    _pa: &ProcAssets,
    _server: &AssetServer,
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
    let flag = |f: TalentFlag| talent_flag(c, f);
    if d.target == crate::data::abilities::TargetMode::Enemy && target.is_none() {
        return Some(false);
    }
    // (a druid's spell is cast in the shape it wants, as every other)
    if class == Class::Druid {
        if let Ok(mut a) = auras.get_mut(pe) {
            let from = classes::form_of(&a);
            let to = form_use(ab).shape_after(from);
            if to != from {
                classes::set_form(&mut a, to);
            }
        }
    }
    // (the way a lance, a slash, a wave goes: to the foe in front if there is one, else straight ahead)
    let ahead = if target.is_some() && flat(tpos - pos).length() > 0.5 { (tpos - pos).with_y(0.0).normalize_or(facing) } else { facing };
    // (the friends about a place: the hero, and every companion of theirs; for the heals)
    let friends = |at: Vec3, r: f32| -> Vec<(Entity, Vec3, f32)> {
        let mut v = vec![(pe, pos, unit.max_hp)];
        v.retain(|x| flat(x.1 - at).length() <= r);
        for (e, g, u) in others.iter() {
            if matches!(u.faction, Faction::Ally | Faction::Player) && !u.dead && flat(g.translation() - at).length() <= r {
                v.push((e, g.translation(), u.max_hp));
            }
        }
        v
    };
    let tailwind = |auras: &mut Query<&mut Auras>| {
        if talent_flag(c, TalentFlag::Tailwind) {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("tailwind", "Rückenwind", AuraKind::Speed(1.3), 4.0, School::Nature, Glyph::Boot, true));
            }
        }
    };
    match ab {
        // ============================================================ Krieger · Sonnenklinge
        Ab::RadiantLance => {
            let to = pos + ahead * 12.0;
            mv.dash = Some(Dash { from: pos, to, t: 0.0, dur: 0.22, arc: 0.0 });
            let mut dealt = 0.0;
            for (f, _) in foes_on_line(others, pos, to + ahead * 2.0, LINE_WIDE) {
                let (amount, cr) = roll(fx, amt, crit);
                fx.dmg.write(DamageMsg::new(pe, f.e, amount, School::Holy, DmgKind::Direct, cr));
                dealt += amount;
            }
            if flag(TalentFlag::SolarGlow) && dealt > 0.0 {
                heal(fx, pe, pe, dealt * 0.2, School::Holy, false);
            }
            magic::with(&mut fx.commands, move |m| m.radiant_lance(pos, to));
            fx.hitstop.t = 0.04;
            fx.shake.add(0.3);
            anim.trigger(Anim::Stab);
            fx.sfx.write(Sfx::at("blink", pos));
            fx.sfx.write(Sfx::at("impact_holy", to));
        }
        Ab::Judgment => {
            let mut g = GroundEffect::new(pe, Faction::Player, ground, d.radius, amt, School::Holy);
            g.delay = 0.8;
            g.crit_chance = crit;
            g.vfx_scale = 0.0;
            g.aura = Some(Aura::new("stun", "Richtspruch", AuraKind::Stun, d.duration, School::Holy, Glyph::Ascend, false).from(pe));
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| {
                m.judgment_call(ground, r, 0.8);
                m.after(0.8, move |m| m.judgment_fall(ground, r));
            });
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("telegraph", ground));
            fx.sfx.write(Sfx::at("impact_holy", ground));
        }
        Ab::Supernova => {
            let mut g = GroundEffect::new(pe, Faction::Player, pos, d.radius, amt, School::Holy);
            g.delay = 0.6;
            g.crit_chance = crit;
            g.vfx_scale = 0.0;
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            let n = foes_near(others, pos, d.radius).len().min(10);
            if n > 0 {
                heal(fx, pe, pe, unit.max_hp * 0.03 * n as f32, School::Holy, false);
            }
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| {
                m.supernova_gather(pos, 0.6);
                m.after(0.6, move |m| m.supernova(pos, r));
            });
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("buff", pos));
            fx.sfx.write(Sfx::at("explosion", pos));
        }
        // ============================================================ Krieger · Erdenbrecher
        Ab::EarthenSpires => {
            let len = d.radius;
            let after = flag(TalentFlag::Aftershock);
            for (f, k) in foes_on_line(others, pos, pos + ahead * len, LINE_WIDE) {
                let (amount, cr) = roll(fx, amt, crit);
                let t = k * len / 1.6 * 0.045;
                later(fx, AscLater { t, src: pe, dst: f.e, amount, school: School::Physical, crit: cr, aura: Some(Aura::new("stun", "Erdspitzen", AuraKind::Stun, d.duration, School::Physical, Glyph::Spikes, false).from(pe)), knock: Vec3::ZERO });
                if after {
                    later(fx, AscLater { t: t + 1.0, src: pe, dst: f.e, amount: amount * 0.4, school: School::Physical, crit: false, aura: None, knock: Vec3::ZERO });
                }
            }
            magic::with_ground(&mut fx.commands, pos, move |m, gr| m.earthen_spires(pos, ahead, len, gr));
            if after {
                magic::with_ground(&mut fx.commands, pos, move |m, gr| {
                    let p: Vec<Vec3> = (0..6).map(|i| pos + ahead * len * (i as f32 + 0.5) / 6.0).map(|p| p.with_y(gr(p))).collect();
                    m.after(1.0, move |m| p.iter().for_each(|p| m.dust_ring(*p, 2.0, 0.6)));
                });
            }
            anim.trigger(Anim::Attack2H);
            fx.shake.add(0.4);
            fx.sfx.write(Sfx::at("hit_2", pos));
            fx.sfx.write(Sfx::at("explosion", pos + ahead * len * 0.5));
        }
        Ab::Upheaval => {
            let mut g = GroundEffect::new(pe, Faction::Player, ground, d.radius, amt, School::Physical);
            g.delay = 0.1;
            g.crit_chance = crit;
            g.vfx_scale = 0.0;
            g.aura = Some(Aura::new("stun", "Aufbruch", AuraKind::Stun, d.duration, School::Physical, Glyph::Quake, false).from(pe));
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            if flag(TalentFlag::Aftershock) {
                let mut g = GroundEffect::new(pe, Faction::Player, ground, d.radius, amt * 0.4, School::Physical);
                g.delay = 1.1;
                g.crit_chance = crit;
                g.vfx_scale = 0.0;
                fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
                let r = d.radius;
                magic::with(&mut fx.commands, move |m| m.after(1.1, move |m| m.dust_ring(ground, r, 1.0)));
            }
            let r = d.radius;
            magic::with_ground(&mut fx.commands, ground, move |m, gr| m.upheaval(ground, r, gr));
            anim.trigger(Anim::Attack2H);
            fx.sfx.write(Sfx::at("explosion", ground));
            fx.sfx.write(Sfx::at("hit_2", ground));
        }
        Ab::Fissure => {
            let len = d.radius;
            let (a, b) = (pos + ahead * 1.0, pos + ahead * len);
            for (f, _) in foes_on_line(others, a, b, LINE_WIDE) {
                let (amount, cr) = roll(fx, amt, crit);
                fx.dmg.write(DamageMsg::new(pe, f.e, amount, School::Fire, DmgKind::Direct, cr));
            }
            let per = amt * d.coef2 / d.coef / d.duration;
            field(&mut fx.commands, a, asc_field(pe, AscKind::Fissure { a, b }, d.duration, 1.0, per, LINE_WIDE, crit));
            let secs = d.duration;
            magic::with_ground(&mut fx.commands, pos, move |m, gr| m.fissure(a, ahead, len - 1.0, secs, gr));
            fx.shake.add(0.5);
            anim.trigger(Anim::Attack2H);
            fx.sfx.write(Sfx::at("explosion", pos + ahead * 4.0));
            fx.sfx.write(Sfx::at("impact_fire", b));
        }
        // ============================================================ Magier · Frostfürst
        Ab::FrostLance => {
            let len = d.radius;
            let to = hand + ahead * len;
            let shatter = flag(TalentFlag::ShatterFrost);
            for (f, k) in foes_on_line(others, pos, pos + ahead * len, LINE_WIDE) {
                let held = auras.get(f.e).is_ok_and(|a| a.0.iter().any(|x| matches!(x.kind, AuraKind::Root | AuraKind::Stun | AuraKind::Slow(_))));
                let (amount, cr) = roll(fx, amt * if shatter && held { 1.3 } else { 1.0 }, crit);
                let aura = Aura::new("frost_lance", "Eislanze", AuraKind::Slow(0.5), d.duration, School::Frost, Glyph::Shard, false).from(pe);
                later(fx, AscLater { t: k * len / 55.0, src: pe, dst: f.e, amount, school: School::Frost, crit: cr, aura: Some(aura), knock: Vec3::ZERO });
            }
            magic::with_ground(&mut fx.commands, pos, move |m, gr| m.frost_lance(hand, to, gr));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("frost_nova", pos));
            fx.sfx.write(Sfx::at("launch_arcane", pos));
        }
        Ab::GlacialCrown => {
            let mut g = GroundEffect::new(pe, Faction::Player, ground, d.radius, amt, School::Frost);
            g.delay = 0.15;
            g.crit_chance = crit;
            g.vfx_scale = 0.0;
            g.aura = Some(Aura::new("glacial_crown", "Gletscherkrone", AuraKind::Root, d.duration, School::Frost, Glyph::Crown, false).from(pe));
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            let (r, secs) = (d.radius, d.duration);
            magic::with_ground(&mut fx.commands, ground, move |m, gr| m.glacial_crown(ground, r, secs, gr));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("frost_nova", ground));
        }
        Ab::AbsoluteZero => {
            let foes = foes_near(others, pos, d.radius);
            for f in &foes {
                if let Ok(mut a) = auras.get_mut(f.e) {
                    let kind = if f.big { AuraKind::Slow(0.7) } else { AuraKind::Stun };
                    a.apply(Aura::new("absolute_zero", "Absoluter Nullpunkt", kind, d.duration, School::Frost, Glyph::IceTrap, false).from(pe));
                }
            }
            let mut f = asc_field(pe, AscKind::AbsoluteZero, d.duration, 99.0, amt, d.radius, crit);
            f.tick = 99.0;
            f.held = foes.iter().map(|f| f.e).collect();
            field(&mut fx.commands, pos, f);
            let (r, secs) = (d.radius, d.duration);
            let at: Vec<Vec3> = foes.iter().map(|f| f.p).collect();
            magic::with(&mut fx.commands, move |m| m.absolute_zero(pos, r, secs, &at));
            fx.shake.add(0.4);
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("frost_nova", pos));
        }
        // ============================================================ Magier · Phönixrufer
        Ab::Phoenix => {
            let len = d.radius;
            let speed = 30.0;
            let to = hand + ahead * len;
            let dot = amt * d.coef2 / d.coef / d.duration;
            let rebirth = flag(TalentFlag::Rebirth);
            for (f, k) in foes_on_line(others, pos, pos + ahead * len, LINE_WIDE) {
                let (amount, cr) = roll(fx, amt, crit);
                let aura = Aura::new("phoenix_burn", "Phönix", AuraKind::Dot(dot), d.duration, School::Fire, Glyph::Feather, false).from(pe);
                later(fx, AscLater { t: k * len / speed, src: pe, dst: f.e, amount, school: School::Fire, crit: cr, aura: Some(aura), knock: Vec3::ZERO });
                if rebirth {
                    let (amount, cr) = roll(fx, amt * 0.5, crit);
                    later(fx, AscLater { t: (2.0 - k) * len / speed, src: pe, dst: f.e, amount, school: School::Fire, crit: cr, aura: None, knock: Vec3::ZERO });
                }
            }
            magic::with(&mut fx.commands, move |m| {
                m.phoenix(hand, to, speed);
                if rebirth {
                    m.after(len / speed, move |m| m.phoenix(to, hand, speed));
                }
            });
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("launch_fire", pos));
        }
        Ab::FirePortal => {
            let mut f = asc_field(pe, AscKind::FirePortal, d.duration, 0.5, amt, d.radius, crit);
            f.tick = 0.4;
            field(&mut fx.commands, ground, f);
            let (r, secs) = (d.radius, d.duration);
            magic::with(&mut fx.commands, move |m| m.fire_portal(ground, r, secs));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("launch_fire", ground));
        }
        Ab::FireTornado => {
            let mut f = asc_field(pe, AscKind::FireTornado, d.duration, 1.0, amt, d.radius, crit);
            f.tick = 0.5;
            let e = field(&mut fx.commands, ground, f);
            let (r, secs) = (d.radius, d.duration);
            magic::with(&mut fx.commands, move |m| m.fire_tornado(e, r, secs));
            fx.shake.add(0.3);
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("whirlwind", ground));
            fx.sfx.write(Sfx::at("impact_fire", ground));
        }
        // ============================================================ Waldläufer · Windläufer
        Ab::WindSlash => {
            let len = d.radius;
            for (f, k) in foes_on_line(others, pos, pos + ahead * len, LINE_WIDE + 0.4) {
                let (amount, cr) = roll(fx, amt, crit);
                let knock = if f.big { Vec3::ZERO } else { ahead * 10.0 };
                later(fx, AscLater { t: k * 0.32, src: pe, dst: f.e, amount, school: School::Nature, crit: cr, aura: None, knock });
            }
            tailwind(auras);
            magic::with(&mut fx.commands, move |m| m.wind_slash(pos, ahead, len));
            anim.trigger(Anim::Shoot);
            fx.sfx.write(Sfx::at("whirlwind", pos));
            fx.sfx.write(Sfx::at("swing_2", pos));
        }
        Ab::Cyclone => {
            let mut f = asc_field(pe, AscKind::Cyclone { speed: 4.0 }, d.duration, 1.0, amt, d.radius, crit);
            f.tick = 0.3;
            let e = field(&mut fx.commands, ground, f);
            let (r, secs) = (d.radius, d.duration);
            magic::with(&mut fx.commands, move |m| m.cyclone(e, r, secs, false));
            tailwind(auras);
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("whirlwind", ground));
        }
        Ab::DustDevils => {
            for k in 0..4 {
                let a = mv.yaw + k as f32 * std::f32::consts::FRAC_PI_2 + 0.4;
                let dir = Vec3::new(a.sin(), 0.0, a.cos());
                let mut f = asc_field(pe, AscKind::DustDevil { k, dir }, d.duration, 1.0, amt, 2.0, crit);
                f.tick = 0.6;
                f.heal = d.radius;
                let e = field(&mut fx.commands, pos + dir * 1.5, f);
                let secs = d.duration;
                magic::with(&mut fx.commands, move |m| m.cyclone(e, 2.2, secs, true));
            }
            tailwind(auras);
            magic::with(&mut fx.commands, move |m| m.dust_ring(pos, 4.0, 1.0));
            anim.trigger(Anim::Spin);
            fx.sfx.write(Sfx::at("whirlwind", pos));
        }
        // ============================================================ Waldläufer · Donnerschütze
        Ab::StormLance => {
            let len = d.radius;
            let to = hand + ahead * len;
            let hit = foes_on_line(others, pos, pos + ahead * len, LINE_WIDE);
            for (f, _) in &hit {
                let (amount, cr) = roll(fx, amt, crit);
                fx.dmg.write(DamageMsg::new(pe, f.e, amount, School::Nature, DmgKind::Direct, cr));
            }
            // (Überladung: it leaps on from the last it struck to two more)
            if flag(TalentFlag::Overload) {
                if let Some((last, _)) = hit.last().copied() {
                    let mut near = foes_near(others, last.p, 12.0);
                    near.retain(|n| !hit.iter().any(|(h, _)| h.e == n.e));
                    near.sort_by(|a, b| a.p.distance(last.p).partial_cmp(&b.p.distance(last.p)).unwrap());
                    let mut from = last.p + Vec3::Y * last.h * 0.6;
                    let mut arcs = Vec::new();
                    for n in near.into_iter().take(2) {
                        let (amount, cr) = roll(fx, amt * 0.5, crit);
                        fx.dmg.write(DamageMsg::new(pe, n.e, amount, School::Nature, DmgKind::Direct, cr));
                        let p = n.p + Vec3::Y * n.h * 0.6;
                        arcs.push((from, p));
                        from = p;
                    }
                    magic::with(&mut fx.commands, move |m| {
                        for (k, (a, b)) in arcs.iter().enumerate() {
                            m.lightning(*a, *b, Vec3::new(1.6, 2.2, 3.0), 0.08 * (k + 1) as f32, false);
                        }
                    });
                }
            }
            magic::with(&mut fx.commands, move |m| m.storm_lance(hand, to));
            fx.shake.add(0.25);
            anim.trigger(Anim::Shoot);
            fx.sfx.write(Sfx::at("lightning", pos));
        }
        Ab::VoltaicSnare => {
            for f in foes_near(others, ground, d.radius) {
                if let Ok(mut a) = auras.get_mut(f.e) {
                    a.apply(Aura::new("voltaic_snare", "Voltschlinge", AuraKind::Root, d.duration, School::Nature, Glyph::Web, false).from(pe));
                }
            }
            let mut f = asc_field(pe, AscKind::Snare, d.duration, 1.0, amt, d.radius, crit);
            f.tick = 0.2;
            field(&mut fx.commands, ground, f);
            let (r, secs) = (d.radius, d.duration);
            magic::with(&mut fx.commands, move |m| m.voltaic_snare(ground, r, secs));
            anim.trigger(Anim::Shoot);
            fx.sfx.write(Sfx::at("lightning", ground));
        }
        Ab::Thunderstrike => {
            let mut f = asc_field(pe, AscKind::Thunder, d.duration, d.duration / 6.0, amt, d.radius, crit);
            f.tick = 0.15;
            field(&mut fx.commands, ground, f);
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("lightning", ground));
        }
        // ============================================================ Schamane · Gezeitenrufer
        Ab::TidalLance => {
            let len = d.radius;
            let to = hand + ahead * len;
            for (f, k) in foes_on_line(others, pos, pos + ahead * len, LINE_WIDE) {
                let (amount, cr) = roll(fx, amt, crit);
                let knock = if f.big { Vec3::ZERO } else { ahead * 12.0 };
                later(fx, AscLater { t: k * len / 60.0, src: pe, dst: f.e, amount, school: School::Frost, crit: cr, aura: None, knock });
            }
            if flag(TalentFlag::HealingTide) {
                let list = friends(pos, 10.0);
                for (e, _, max) in &list {
                    heal(fx, pe, *e, max * 0.04, School::Frost, *e != pe);
                }
            }
            magic::with(&mut fx.commands, move |m| m.tidal_lance(hand, to));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("frost_nova", pos));
            fx.sfx.write(Sfx::at("slime", to));
        }
        Ab::KrakenCrown => {
            for f in foes_near(others, ground, d.radius) {
                if let Ok(mut a) = auras.get_mut(f.e) {
                    a.apply(Aura::new("kraken_crown", "Krakenkrone", AuraKind::Root, d.duration, School::Frost, Glyph::Spikes, false).from(pe));
                }
            }
            let mut f = asc_field(pe, AscKind::Kraken, d.duration, 1.0, amt, d.radius, crit);
            f.tick = 0.4;
            field(&mut fx.commands, ground, f);
            let (r, secs) = (d.radius, d.duration);
            magic::with_ground(&mut fx.commands, ground, move |m, gr| m.kraken_crown(ground, r, secs, gr));
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("slime", ground));
            fx.sfx.write(Sfx::at("aggro_beast", ground));
        }
        Ab::Tsunami => {
            let len = d.radius;
            let speed = 16.0;
            for f in foes_near(others, pos, len) {
                let to = flat(f.p - pos);
                let dir = Vec3::new(to.x, 0.0, to.y).normalize_or(ahead);
                if dir.dot(ahead) < 0.55 {
                    continue;
                }
                let (amount, cr) = roll(fx, amt, crit);
                let knock = if f.big { Vec3::ZERO } else { ahead * 22.0 };
                later(fx, AscLater { t: to.length() / speed, src: pe, dst: f.e, amount, school: School::Frost, crit: cr, aura: None, knock });
            }
            if flag(TalentFlag::HealingTide) {
                let list = friends(pos, 10.0);
                for (e, _, max) in &list {
                    heal(fx, pe, *e, max * 0.04, School::Frost, *e != pe);
                }
            }
            magic::with(&mut fx.commands, move |m| m.tsunami(pos, ahead, len, len * 0.9));
            fx.shake.add(0.4);
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("whirlwind", pos));
            fx.sfx.write(Sfx::at("slime", pos));
        }
        // ============================================================ Schamane · Vulkanrufer
        Ab::LavaGeyser => {
            let mut g = GroundEffect::new(pe, Faction::Player, ground, d.radius, amt, School::Fire);
            g.crit_chance = crit;
            g.vfx_scale = 0.0;
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            let secs = d.duration * if flag(TalentFlag::Afterglow) { 1.5 } else { 1.0 };
            let per = amt * d.coef2 / d.coef / d.duration;
            let mut f = asc_field(pe, AscKind::Lava, secs, 1.0, per, d.radius, crit);
            f.tick = 1.0;
            field(&mut fx.commands, ground, f);
            let r = d.radius;
            magic::with_ground(&mut fx.commands, ground, move |m, gr| m.lava_geyser(ground, r, secs, gr));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("explosion", ground));
            fx.sfx.write(Sfx::at("impact_fire", ground));
        }
        Ab::PyreCrown => {
            let secs = d.duration * if flag(TalentFlag::Afterglow) { 1.5 } else { 1.0 };
            let per = amt * d.coef2 / d.coef / d.duration;
            let mut g = GroundEffect::new(pe, Faction::Player, ground, d.radius, amt, School::Fire);
            g.delay = 0.12;
            g.crit_chance = crit;
            g.vfx_scale = 0.0;
            g.aura = Some(Aura::new("pyre_burn", "Schlackenkranz", AuraKind::Dot(per), secs, School::Fire, Glyph::Crown, false).from(pe));
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            field(&mut fx.commands, ground, asc_field(pe, AscKind::Pyre, secs, 99.0, 0.0, d.radius, 0.0));
            let r = d.radius;
            magic::with_ground(&mut fx.commands, ground, move |m, gr| m.pyre_crown(ground, r, secs, gr));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("impact_fire", ground));
            fx.sfx.write(Sfx::at("explosion", ground));
        }
        Ab::CinderFall => {
            let fall = 1.0;
            let mut g = GroundEffect::new(pe, Faction::Player, ground, d.radius, amt, School::Fire);
            g.delay = fall;
            g.crit_chance = crit;
            g.vfx_scale = 0.0;
            g.aura = Some(Aura::new("stun", "Aschefall", AuraKind::Stun, d.duration, School::Fire, Glyph::Meteor, false).from(pe));
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| {
                m.cinder_fall(ground, r, fall);
                m.after(fall, move |m| m.cinder_impact(ground, r));
            });
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("telegraph", ground));
            fx.sfx.write(Sfx::at("explosion", ground));
        }
        // ============================================================ Druide · Polarlichthüter
        Ab::AuroraVeil => {
            let mut f = asc_field(pe, AscKind::Aurora, d.duration, 1.0, 0.0, d.radius, 0.0);
            f.heal = amt * 2.5;
            f.tick = 0.3;
            if flag(TalentFlag::LightWard) {
                f.crit = -1.0; // (a mark: Lichtschild)
            }
            field(&mut fx.commands, ground, f);
            let (r, secs) = (d.radius, d.duration);
            magic::with(&mut fx.commands, move |m| m.aurora_veil(ground, r, secs));
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("heal", ground));
            fx.sfx.write(Sfx::at("buff", ground));
        }
        Ab::VerdantGate => {
            let facing = (pos - ground).with_y(0.0).normalize_or(-facing);
            let mut f = asc_field(pe, AscKind::Gate { facing }, d.duration, 2.0, amt, d.radius, crit);
            f.heal = amt * 2.5;
            f.tick = 1.0;
            field(&mut fx.commands, ground, f);
            let secs = d.duration;
            magic::with(&mut fx.commands, move |m| m.verdant_gate(ground, facing, secs));
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("cast_nature", ground));
            fx.sfx.write(Sfx::at("impact_nature", ground));
        }
        Ab::Aegis => {
            let mut f = asc_field(pe, AscKind::Aegis, d.duration, 0.5, 0.0, d.radius, 0.0);
            f.tick = 0.0;
            field(&mut fx.commands, pos, f);
            let (r, secs) = (d.radius, d.duration);
            magic::with(&mut fx.commands, move |m| {
                m.aegis(pe, r, secs);
                m.aegis_flash(pos, r);
            });
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("shield", pos));
            fx.sfx.write(Sfx::at("buff", pos));
        }
        // ============================================================ Druide · Wetterwächter
        Ab::ElectricSphere => {
            let mut f = asc_field(pe, AscKind::Sphere, d.duration, 1.0, amt, d.radius, crit);
            f.tick = 0.5;
            if flag(TalentFlag::WeatherSense) {
                f.n = 100; // (a mark: one foe more each time)
            }
            field(&mut fx.commands, ground, f);
            let secs = d.duration;
            magic::with(&mut fx.commands, move |m| m.electric_sphere(ground, secs));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("lightning", ground));
        }
        Ab::Blizzard => {
            let mut f = asc_field(pe, AscKind::Blizzard, d.duration, 1.0, amt, d.radius, crit);
            f.tick = 0.3;
            field(&mut fx.commands, ground, f);
            let (r, secs) = (d.radius, d.duration);
            magic::with(&mut fx.commands, move |m| m.blizzard(ground, r, secs));
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("frost_nova", ground));
        }
        Ab::StormFront => {
            let every = if flag(TalentFlag::WeatherSense) { 0.53 } else { 0.8 };
            let mut f = asc_field(pe, AscKind::StormFront, d.duration, every, amt, d.radius, crit);
            f.tick = 0.6;
            field(&mut fx.commands, pos, f);
            fx.shake.add(0.2);
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("lightning", pos));
        }
        // ============================================================ Totenbeschwörer · Leerenrufer
        Ab::Rift => {
            let len = d.radius;
            for (f, _) in foes_on_line(others, pos, pos + ahead * len, LINE_WIDE) {
                let (amount, cr) = roll(fx, amt, crit);
                fx.dmg.write(DamageMsg::new(pe, f.e, amount, School::Shadow, DmgKind::Direct, cr));
                if let Ok(mut a) = auras.get_mut(f.e) {
                    a.apply(Aura::new("rift", "Aschenriss", AuraKind::Slow(0.3), d.duration, School::Shadow, Glyph::Void, false).from(pe));
                }
            }
            magic::with(&mut fx.commands, move |m| m.rift(pos + ahead * 0.8, ahead, len));
            fx.shake.add(0.3);
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("launch_shadow", pos));
            fx.sfx.write(Sfx::at("cast_shadow", pos + ahead * len * 0.5));
        }
        Ab::Singularity => {
            let mut f = asc_field(pe, AscKind::Singularity, d.duration, 1.0, amt, d.radius, crit);
            f.tick = 0.5;
            f.heal = amt * d.coef2 / d.coef;
            if flag(TalentFlag::EventHorizon) {
                f.held = vec![pe]; // (a mark: Ereignishorizont)
            }
            field(&mut fx.commands, ground, f);
            let (r, secs) = (d.radius, d.duration);
            magic::with(&mut fx.commands, move |m| m.singularity(ground, r, secs));
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("cast_shadow", ground));
        }
        Ab::BlackFlame => {
            let per = amt * d.coef2 / d.coef / d.duration;
            let mut g = GroundEffect::new(pe, Faction::Player, tpos, d.radius, amt, School::Shadow);
            g.crit_chance = crit;
            g.vfx_scale = 0.0;
            g.aura = Some(Aura::new("black_flame", "Schwarze Flamme", AuraKind::Dot(per), d.duration, School::Shadow, Glyph::Flame, false).from(pe));
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.black_flame(tpos, r));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("launch_shadow", pos));
            fx.sfx.write(Sfx::at("impact_fire", tpos));
        }
        // ============================================================ Totenbeschwörer · Säurebeschwörer
        Ab::ToxicBloom => {
            let per = amt * d.coef2 / d.coef / d.duration;
            let secs = d.duration * if flag(TalentFlag::Corrode) { 2.0 } else { 1.0 };
            let mut g = GroundEffect::new(pe, Faction::Player, ground, d.radius, amt, School::Nature);
            g.delay = 0.35;
            g.crit_chance = crit;
            g.vfx_scale = 0.0;
            g.aura = Some(Aura::new("toxic_bloom", "Giftblüte", AuraKind::Dot(per), secs, School::Nature, Glyph::Flower, false).from(pe));
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.toxic_bloom(ground, r));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("slime", ground));
        }
        Ab::CorrosionCloud => {
            let mut f = asc_field(pe, AscKind::Corrosion, d.duration, 1.0, amt, d.radius, crit);
            f.tick = 0.3;
            if flag(TalentFlag::Corrode) {
                f.heal = 1.0; // (a mark: Zersetzung)
            }
            field(&mut fx.commands, ground, f);
            let (r, secs) = (d.radius, d.duration);
            magic::with(&mut fx.commands, move |m| m.corrosion_cloud(ground, r, secs));
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("slime", ground));
        }
        Ab::PlagueSwarm => {
            let mut f = asc_field(pe, AscKind::Swarm, d.duration, 1.0, amt, d.radius, crit);
            f.tick = 0.5;
            field(&mut fx.commands, pos, f);
            magic::with(&mut fx.commands, move |m| m.plague_rise(pos));
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("spider", pos));
            fx.sfx.write(Sfx::at("slime", pos));
        }
        _ => return None,
    }
    let _ = unit;
    Some(true)
}

// ---------------------------------------------------------------- systems

/// The fields at work.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn fields_tick(
    mut commands: Commands,
    time: Res<Time>,
    mut fields: Query<(Entity, &mut AscField, &mut Transform), Without<Caster>>,
    heroes: Query<(Entity, &Transform, &Unit), With<Caster>>,
    units: Query<(Entity, &GlobalTransform, &Unit), Without<Player>>,
    mut auras: Query<&mut Auras>,
    mut knock: Query<&mut Knockback>,
    mut dmg: MessageWriter<DamageMsg>,
    mut sfx: MessageWriter<Sfx>,
    mut m: ResMut<MagicFx>,
    mut rng: ResMut<Rng>,
) {
    let dt = time.delta_secs();
    // (what the dust devils hunt: one each, told apart by their number)
    let devils_prey: Vec<(Entity, Vec3)> = units.iter().filter(|(_, _, u)| u.faction == Faction::Hostile && !u.dead).map(|(e, g, _)| (e, g.translation())).collect();
    for (e, mut f, mut tf) in &mut fields {
        f.left -= dt;
        f.tick -= dt;
        if f.kind.follows() {
            match heroes.get(f.owner) {
                Ok((_, ptf, pu)) if !pu.dead => tf.translation = ptf.translation,
                _ => f.left = 0.0,
            }
        }
        let foes = || units.iter().filter(|(_, _, u)| u.faction == Faction::Hostile && !u.dead);
        let roll = |rng: &mut Rng, amount: f32, crit: f32| {
            let crit = rng.chance(crit);
            (amount * rng.range(0.92, 1.08) * if crit { CRIT_MULT } else { 1.0 }, crit)
        };
        // ---- the moving ones: on toward their prey
        match f.kind {
            AscKind::Cyclone { speed } => {
                let c = tf.translation;
                let near = foes().map(|(_, g, _)| g.translation()).min_by(|a, b| a.distance(c).partial_cmp(&b.distance(c)).unwrap());
                if let Some(p) = near.filter(|p| flat(*p - c).length() < 25.0) {
                    let to = (p - c).with_y(0.0);
                    if to.length() > 0.5 {
                        tf.translation += to.normalize() * speed * dt;
                        tf.translation.y += (p.y - tf.translation.y) * (dt * 4.0).min(1.0);
                    }
                }
            }
            AscKind::DustDevil { k, dir } => {
                let c = tf.translation;
                let home = heroes.get(f.owner).map(|h| h.1.translation).unwrap_or(c);
                let mut prey: Vec<&(Entity, Vec3)> = devils_prey.iter().filter(|(_, p)| flat(*p - home).length() <= f.heal).collect();
                prey.sort_by(|a, b| a.1.distance(home).partial_cmp(&b.1.distance(home)).unwrap());
                let to = if prey.is_empty() { home + dir * 6.0 } else { prey[k as usize % prey.len()].1 };
                let way = (to - c).with_y(0.0);
                if way.length() > 0.4 {
                    tf.translation += way.normalize() * 7.0 * dt;
                    tf.translation.y += (to.y - tf.translation.y) * (dt * 4.0).min(1.0);
                }
            }
            _ => {}
        }
        let c = tf.translation;
        let acts = f.tick <= 0.0 && f.left > 0.0;
        if acts {
            f.tick = f.every;
            f.n += 1;
        }
        // (the hero and every companion about the field: whom the veil, the gate, the dome are for)
        let friends = |r: f32| -> Vec<(Entity, Vec3, f32)> {
            let mut v: Vec<(Entity, Vec3, f32)> = heroes.iter().filter(|(_, t, u)| !u.dead && flat(t.translation - c).length() <= r).map(|(h, t, u)| (h, t.translation, u.max_hp)).collect();
            for (u, g, unit) in units.iter() {
                if matches!(unit.faction, Faction::Ally | Faction::Player) && !unit.dead && flat(g.translation() - c).length() <= r && !v.iter().any(|x| x.0 == u) {
                    v.push((u, g.translation(), unit.max_hp));
                }
            }
            v
        };
        let owner = f.owner;
        // (strike every foe within `r` of `at`; what was struck)
        let strike = |rng: &mut Rng, dmg: &mut MessageWriter<DamageMsg>, at: Vec3, r: f32, amount: f32, crit: f32, school: School| -> Vec<(Entity, Vec3, f32, bool)> {
            let mut hits = Vec::new();
            for (u, g, unit) in units.iter().filter(|(_, _, u)| u.faction == Faction::Hostile && !u.dead) {
                if flat(g.translation() - at).length() <= r + unit.radius {
                    let (a, cr) = roll(rng, amount, crit);
                    dmg.write(DamageMsg::new(owner, u, a, school, DmgKind::Direct, cr));
                    hits.push((u, g.translation(), unit.height, unit.rank == Rank::Boss));
                }
            }
            hits
        };
        match f.kind {
            AscKind::Fissure { a, b } => {
                m.fissure_air(a, b, dt);
                if acts {
                    for (u, g, unit) in foes() {
                        if off_segment(g.translation(), a, b).0 <= f.radius + unit.radius {
                            let (amount, crit) = roll(&mut rng, f.amount, f.crit);
                            dmg.write(DamageMsg::new(owner, u, amount, School::Fire, DmgKind::Periodic, crit));
                        }
                    }
                }
            }
            AscKind::AbsoluteZero => {
                m.absolute_zero_air(c, f.radius, dt);
                if f.left <= 0.0 {
                    let mut at = Vec::new();
                    for (u, g, unit) in foes() {
                        if f.held.contains(&u) || flat(g.translation() - c).length() <= f.radius + unit.radius {
                            let (amount, crit) = roll(&mut rng, f.amount, f.crit);
                            dmg.write(DamageMsg::new(owner, u, amount, School::Frost, DmgKind::Direct, crit));
                            at.push(g.translation());
                        }
                    }
                    m.absolute_zero_shatter(c, f.radius, &at);
                    sfx.write(Sfx::at("frost_nova", c));
                    sfx.write(Sfx::at("explosion", c));
                }
            }
            AscKind::FirePortal => {
                m.fire_portal_air(c, f.radius, dt);
                if acts {
                    strike(&mut rng, &mut dmg, c, f.radius, f.amount, f.crit, School::Fire);
                    m.fire_portal_tick(c, f.radius);
                    if f.n % 2 == 0 {
                        sfx.write(Sfx::at("impact_fire", c));
                    }
                }
            }
            AscKind::FireTornado => {
                m.fire_tornado_air(c, f.radius, dt);
                for (u, g, unit) in foes() {
                    let to = flat(c - g.translation());
                    if to.length() <= f.radius && to.length() > 1.2 && unit.rank != Rank::Boss {
                        if let Ok(mut k) = knock.get_mut(u) {
                            k.0 = Vec3::new(to.x, 0.0, to.y).normalize_or_zero() * 6.0;
                        }
                    }
                }
                if acts {
                    strike(&mut rng, &mut dmg, c, f.radius * 0.6, f.amount, f.crit, School::Fire);
                    sfx.write(Sfx::at(if f.n % 2 == 0 { "whirlwind" } else { "impact_fire" }, c));
                }
            }
            AscKind::Cyclone { .. } | AscKind::DustDevil { .. } => {
                let dusty = matches!(f.kind, AscKind::DustDevil { .. });
                m.cyclone_air(c, f.radius, dt, dusty);
                if !dusty {
                    for (u, g, unit) in foes() {
                        let to = flat(c - g.translation());
                        if to.length() <= f.radius + 1.0 && to.length() > 0.8 && unit.rank != Rank::Boss {
                            if let Ok(mut k) = knock.get_mut(u) {
                                k.0 = Vec3::new(to.x, 0.0, to.y).normalize_or_zero() * 5.0;
                            }
                        }
                    }
                }
                if acts {
                    let school = if dusty { School::Physical } else { School::Nature };
                    let hits = strike(&mut rng, &mut dmg, c, f.radius, f.amount, f.crit, school);
                    if !hits.is_empty() {
                        sfx.write(Sfx::at(if dusty { "hit_1" } else { "whirlwind" }, c));
                    }
                }
            }
            AscKind::Snare => {
                m.voltaic_snare_air(c, f.radius, dt);
                if acts {
                    let hits = strike(&mut rng, &mut dmg, c, f.radius, f.amount, f.crit, School::Nature);
                    let at: Vec<Vec3> = hits.iter().map(|h| h.1 + Vec3::Y * h.2 * 0.6).collect();
                    m.voltaic_snare_zap(c, &at);
                    if !at.is_empty() {
                        sfx.write(Sfx::at("lightning", c));
                    }
                }
            }
            AscKind::Thunder => {
                m.storm_cloud(c, f.radius, dt);
                if acts {
                    let list: Vec<Vec3> = foes().filter(|(_, g, _)| flat(g.translation() - c).length() <= f.radius).map(|(_, g, _)| g.translation()).collect();
                    let at = if list.is_empty() {
                        let a = rng.range(0.0, std::f32::consts::TAU);
                        c + Vec3::new(a.cos(), 0.0, a.sin()) * rng.range(0.0, f.radius * 0.8)
                    } else {
                        list[rng.range(0.0, list.len() as f32 - 0.001) as usize]
                    };
                    strike(&mut rng, &mut dmg, at, 2.5, f.amount, f.crit, School::Nature);
                    m.thunderstrike(at, MagicFx::storm_col());
                    sfx.write(Sfx::at("lightning", at));
                }
            }
            AscKind::Kraken => {
                m.kraken_air(c, f.radius, dt);
                if acts {
                    strike(&mut rng, &mut dmg, c, f.radius, f.amount, f.crit, School::Frost);
                    if f.n % 2 == 1 {
                        sfx.write(Sfx::at("slime", c));
                    }
                }
            }
            AscKind::Lava => {
                m.lava_air(c, f.radius, dt);
                if acts {
                    for (u, g, unit) in foes() {
                        if flat(g.translation() - c).length() <= f.radius + unit.radius {
                            let (amount, crit) = roll(&mut rng, f.amount, f.crit);
                            dmg.write(DamageMsg::new(owner, u, amount, School::Fire, DmgKind::Periodic, crit));
                        }
                    }
                }
            }
            AscKind::Pyre => m.pyre_air(c, f.radius, dt),
            AscKind::Aurora => {
                m.aurora_air(c, f.radius, dt);
                if acts {
                    let ward = f.crit < 0.0;
                    let list = friends(f.radius);
                    for (u, _, max) in &list {
                        dmg.write(DamageMsg { src: Some(owner), dst: *u, amount: f.heal, school: School::Holy, kind: DmgKind::Heal, crit: false, quiet: *u != owner });
                        if ward {
                            if let Ok(mut a) = auras.get_mut(*u) {
                                if !a.has("light_ward_cd") {
                                    a.apply(Aura::new("light_ward", "Lichtschild", AuraKind::Shield(max * 0.05), 6.0, School::Holy, Glyph::Ward, true).from(owner));
                                    a.apply(Aura::new("light_ward_cd", "Lichtschild", AuraKind::Marker, 6.0, School::Holy, Glyph::Ward, true));
                                }
                            }
                        }
                    }
                    let at: Vec<Vec3> = list.iter().map(|x| x.1).collect();
                    m.aurora_heal(&at);
                }
            }
            AscKind::Gate { facing } => {
                m.verdant_air(c, facing, dt);
                if acts {
                    let list = friends(f.radius);
                    for (u, _, _) in &list {
                        dmg.write(DamageMsg { src: Some(owner), dst: *u, amount: f.heal, school: School::Nature, kind: DmgKind::Heal, crit: false, quiet: *u != owner });
                    }
                    let mut near: Vec<(Entity, Vec3, f32)> = foes().filter(|(_, g, u)| flat(g.translation() - c).length() <= f.radius + u.radius).map(|(u, g, _)| (u, g.translation(), g.translation().distance(c))).collect();
                    near.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
                    let mut struck = Vec::new();
                    for (u, p, _) in near.into_iter().take(3) {
                        let (amount, crit) = roll(&mut rng, f.amount, f.crit);
                        dmg.write(DamageMsg::new(owner, u, amount, School::Nature, DmgKind::Direct, crit));
                        struck.push(p);
                    }
                    let healed: Vec<Vec3> = list.iter().map(|x| x.1).collect();
                    m.verdant_pulse(c, &healed, &struck);
                    sfx.write(Sfx::at("heal", c));
                }
            }
            AscKind::Aegis => {
                if acts {
                    for (u, _, _) in friends(f.radius) {
                        if let Ok(mut a) = auras.get_mut(u) {
                            a.apply(Aura::new("aegis", "Ägide", AuraKind::DamageTaken(0.6), f.every + 0.4, School::Holy, Glyph::Tower, true).from(owner));
                        }
                    }
                }
            }
            AscKind::Sphere => {
                m.electric_sphere_air(c, dt);
                if acts {
                    let most = if f.n > 100 { 4 } else { 3 };
                    let mut near: Vec<(Entity, Vec3, f32, f32)> = foes().filter(|(_, g, u)| flat(g.translation() - c).length() <= f.radius + u.radius).map(|(u, g, unit)| (u, g.translation(), unit.height, g.translation().distance(c))).collect();
                    near.sort_by(|a, b| a.3.partial_cmp(&b.3).unwrap());
                    let mut at = Vec::new();
                    for (u, p, h, _) in near.into_iter().take(most) {
                        let (amount, crit) = roll(&mut rng, f.amount, f.crit);
                        dmg.write(DamageMsg::new(owner, u, amount, School::Nature, DmgKind::Direct, crit));
                        at.push(p + Vec3::Y * h * 0.1);
                    }
                    m.electric_sphere_zap(c, &at);
                    if !at.is_empty() {
                        sfx.write(Sfx::at("lightning", c));
                    }
                }
            }
            AscKind::Blizzard => {
                m.blizzard_air(c, f.radius, dt);
                if acts {
                    let hits = strike(&mut rng, &mut dmg, c, f.radius, f.amount, f.crit, School::Frost);
                    for h in hits {
                        if let Ok(mut a) = auras.get_mut(h.0) {
                            a.apply(Aura::new("blizzard", "Schneesturm", AuraKind::Slow(0.5), f.every + 0.5, School::Frost, Glyph::Snowflake, false).from(owner));
                        }
                    }
                }
            }
            AscKind::StormFront => {
                m.storm_cloud(c, f.radius * 0.6, dt);
                if acts {
                    let list: Vec<Vec3> = foes().filter(|(_, g, _)| flat(g.translation() - c).length() <= f.radius).map(|(_, g, _)| g.translation()).collect();
                    if !list.is_empty() {
                        let at = list[rng.range(0.0, list.len() as f32 - 0.001) as usize];
                        strike(&mut rng, &mut dmg, at, 2.5, f.amount, f.crit, School::Nature);
                        m.thunderstrike(at, MagicFx::storm_col());
                        sfx.write(Sfx::at("lightning", at));
                    }
                }
            }
            AscKind::Singularity => {
                m.singularity_air(c, f.radius, dt);
                for (u, g, unit) in foes() {
                    let to = flat(c - g.translation());
                    if to.length() <= f.radius + 1.0 && to.length() > 1.0 && unit.rank != Rank::Boss {
                        if let Ok(mut k) = knock.get_mut(u) {
                            k.0 = Vec3::new(to.x, 0.0, to.y).normalize_or_zero() * 6.5;
                        }
                    }
                }
                if acts {
                    strike(&mut rng, &mut dmg, c, f.radius, f.amount, f.crit, School::Shadow);
                }
                if f.left <= 0.0 {
                    let horizon = !f.held.is_empty();
                    let amount = f.heal * if horizon { 1.5 } else { 1.0 };
                    let hits = strike(&mut rng, &mut dmg, c, 5.0, amount, f.crit, School::Shadow);
                    if horizon {
                        for h in hits {
                            if let Ok(mut a) = auras.get_mut(h.0) {
                                a.apply(Aura::new("stun", "Ereignishorizont", AuraKind::Stun, 2.0, School::Shadow, Glyph::Vortex, false).from(owner));
                            }
                        }
                    }
                    m.singularity_collapse(c, 5.0);
                    sfx.write(Sfx::at("explosion", c));
                    sfx.write(Sfx::at("cast_shadow", c));
                }
            }
            AscKind::Corrosion => {
                m.corrosion_air(c, f.radius, dt);
                if acts {
                    let hits = strike(&mut rng, &mut dmg, c, f.radius, f.amount, f.crit, School::Nature);
                    let mult = if f.heal > 0.0 { 1.25 } else { 1.15 };
                    for h in hits {
                        if let Ok(mut a) = auras.get_mut(h.0) {
                            a.apply(Aura::new("corrosion", "Ätzwolke", AuraKind::DamageTaken(mult), f.every + 0.4, School::Nature, Glyph::Spore, false).from(owner));
                        }
                    }
                }
            }
            AscKind::Swarm => {
                let mut near: Vec<(Entity, Vec3, f32)> = foes().filter(|(_, g, u)| flat(g.translation() - c).length() <= f.radius + u.radius).map(|(u, g, _)| (u, g.translation(), g.translation().distance(c))).collect();
                near.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
                near.truncate(8);
                let at: Vec<Vec3> = near.iter().map(|x| x.1).collect();
                m.plague_swarm(&at, dt);
                if acts {
                    for (u, _, _) in &near {
                        let (amount, crit) = roll(&mut rng, f.amount, f.crit);
                        dmg.write(DamageMsg::new(owner, *u, amount, School::Nature, DmgKind::Direct, crit));
                    }
                    if !near.is_empty() && f.n % 2 == 0 {
                        sfx.write(Sfx::at("spider", c));
                    }
                }
            }
        }
        if f.left <= 0.0 {
            commands.entity(e).try_despawn();
        }
    }
}

/// The blows landing late.
#[allow(clippy::type_complexity)]
fn laters_tick(
    mut commands: Commands,
    time: Res<Time>,
    mut list: Query<(Entity, &mut AscLater)>,
    units: Query<(&GlobalTransform, &Unit)>,
    mut auras: Query<&mut Auras>,
    mut knock: Query<&mut Knockback>,
    mut dmg: MessageWriter<DamageMsg>,
    mut m: ResMut<MagicFx>,
) {
    let dt = time.delta_secs();
    for (e, mut l) in &mut list {
        l.t -= dt;
        if l.t > 0.0 {
            continue;
        }
        commands.entity(e).try_despawn();
        let Ok((g, u)) = units.get(l.dst) else { continue };
        if u.dead {
            continue;
        }
        dmg.write(DamageMsg::new(l.src, l.dst, l.amount, l.school, DmgKind::Direct, l.crit));
        if let Some(a) = l.aura.take() {
            if let Ok(mut x) = auras.get_mut(l.dst) {
                x.apply(a);
            }
        }
        if l.knock != Vec3::ZERO && u.rank != Rank::Boss {
            if let Ok(mut k) = knock.get_mut(l.dst) {
                k.0 = l.knock;
            }
        }
        let p = g.translation() + Vec3::Y * u.height * 0.5;
        match l.school {
            School::Frost => m.frost_burst(p, 0.4),
            School::Fire => m.fire_burst(p, 0.4),
            _ => m.blow(p, 0.15),
        }
    }
}

/// The black fire on whoever burns in it, each frame.
fn black_fire_seen(time: Res<Time>, units: Query<(&GlobalTransform, &Unit, &Auras)>, mut m: ResMut<MagicFx>) {
    let dt = time.delta_secs();
    for (g, u, a) in units.iter() {
        if !u.dead && u.faction == Faction::Hostile && a.has("black_flame") {
            m.black_burn(g.translation(), dt);
        }
    }
}

pub struct AscensionPlugin;

impl Plugin for AscensionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (fields_tick, laters_tick, black_fire_seen).in_set(CombatSet::Act).run_if(in_state(AppState::Playing).and_then(sim_running)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every ability of the ascents goes out through this module, and nothing else does.
    #[test]
    fn every_ascent_ability_is_handled() {
        let src = include_str!("ascension.rs");
        let all: Vec<Ab> = crate::data::ascents::ASCENTS.iter().flat_map(|s| s.skills).collect();
        assert_eq!(all.len(), 36);
        for ab in &all {
            assert!(OWN.contains(ab), "{ab:?}");
            assert!(src.contains(&format!("Ab::{ab:?} =>")), "{ab:?}: not handled");
            assert!(def(*ab).channel <= 0.0, "{ab:?}: a channel");
        }
        assert_eq!(OWN.len(), all.len());
    }
}
