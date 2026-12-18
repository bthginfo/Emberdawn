//! Player abilities: input → validation → cast/channel → execution. Plus auto-attack & targeting.

use super::auras::{Aura, AuraKind, Auras};
use super::projectile::{spawn_projectile, GroundEffect, GroundLook, ProjStyle, Projectile};
use crate::magic;
use super::{roll_crit, CombatSet, DamageDone, DamageMsg, DmgKind, Faction, Pet, Player, PlayerTwo, Stats, Target, Unit, CRIT_MULT};
use crate::assets::Anim;
use crate::audio::Sfx;
use crate::data::abilities::{active_bar, def, form_use, Ab, Form, FormUse, Glyph, TargetMode, BAR_SLOTS, MELEE_RANGE};
use crate::data::talents::{self, TalentEffect, TalentFlag};
use crate::data::{Class, Rank, ResourceKind, School};
use crate::input::{Btn, Controls};
use crate::models::AnimCtl;
use crate::player::{Dash, Mover};
use crate::save::Character;
use crate::states::{in_world, sim_running, AppState};
use crate::ui::Toast;
use crate::util::*;
use crate::vfx::{self, HitStop, LightBudget, Shake, VfxAssets};
use bevy::ecs::query::QueryFilter;
use bevy::ecs::system::SystemParam;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

/// (Emberdawn: a brisker fight than Emberwake's 1.2 s)
/// (Emberdawn 3.2: a short beat between skills, not Emberwake's global cooldown)
pub const GCD: f32 = 0.45;
/// Emberdawn: cast times are this share of those in the ability data.
pub const CAST_TEMPO: f32 = 0.6;

#[derive(Clone, Debug)]
pub struct Cast {
    pub ab: Ab,
    pub target: Option<Entity>,
    pub ground: Vec3,
    pub elapsed: f32,
    pub cast_time: f32,
    pub channel: bool,
    pub move_slow: bool,
    pub ticks: u32,
    pub sigils: Vec<Entity>,
}

#[derive(Component, Default)]
pub struct Caster {
    pub casting: Option<Cast>,
    pub gcd: f32,
    pub gcd_max: f32,
    pub cooldowns: HashMap<Ab, f32>,
    pub swing: f32,
    pub face: Option<Vec3>,
    /// how much longer to keep facing `face` once a blow or an instant spell is done (then the hero turns where they
    /// go again)
    pub face_hold: f32,
    pub engaged: Option<Entity>,
    pub engaged_t: f32,
    pub last_error: f32,
    pub interrupted: bool,
    /// input buffer: (slot, seconds left)
    pub queued: Option<(usize, f32)>,
}

impl Caster {
    pub fn cd(&self, ab: Ab) -> f32 {
        self.cooldowns.get(&ab).copied().unwrap_or(0.0)
    }
    pub fn interrupt(&mut self) {
        if self.casting.is_some() {
            self.interrupted = true;
        }
    }
}

/// Talent lookups for the active character.
pub fn talent_flag(c: &Character, flag: TalentFlag) -> bool {
    talents::hero_talents(c.class).any(|t| t.effect == TalentEffect::Flag(flag) && c.talent_rank(t.id) > 0)
}

pub fn talent_cd_reduction(c: &Character, ab: Ab) -> f32 {
    talents::hero_talents(c.class)
        .filter_map(|t| match t.effect {
            TalentEffect::Cooldown(a, v) if a == ab => Some(v * c.talent_rank(t.id) as f32),
            _ => None,
        })
        .sum()
}

pub fn talent_cast_reduction(c: &Character, ab: Ab) -> f32 {
    talents::hero_talents(c.class)
        .filter_map(|t| match t.effect {
            TalentEffect::CastTime(a, v) if a == ab => Some(v * c.talent_rank(t.id) as f32),
            _ => None,
        })
        .sum()
}

pub fn effective_cooldown(c: &Character, ab: Ab) -> f32 {
    // (Emberdawn: shorter cooldowns from gear, at most a third off)
    let cdr: f32 = c.equipment.iter().flatten().map(|it| it.stats.cdr).sum::<f32>().min(33.0);
    let rune = c.rune(ab).map(|r| r.cd_mult()).unwrap_or(1.0);
    ((def(ab).cooldown - talent_cd_reduction(c, ab)) * (1.0 - cdr / 100.0) * rune).max(0.0)
}

/// Start a skill's cooldown after it was used, unless its Echorune brings it back at once (Emberdawn 2.0).
pub fn start_cooldown(caster: &mut Caster, c: &Character, ab: Ab, rng: &mut Rng) -> bool {
    let cd = effective_cooldown(c, ab);
    if cd <= 0.0 {
        return false;
    }
    if c.rune(ab) == Some(crate::data::runes::Rune::Echo) && rng.chance(crate::data::runes::ECHO_CHANCE) {
        return true;
    }
    caster.cooldowns.insert(ab, cd);
    false
}

/// The echo rune rang: the spell is ready again at once (a bright ring and a clear note at the hero, so it is felt).
fn echo_shown(fx: &mut Fx, at: Vec3) {
    vfx::impact(&mut fx.commands, &fx.vfx, at + Vec3::Y * 1.2, School::Arcane, 0.8);
    fx.sfx.write(Sfx::at("impact_arcane", at));
}

pub fn effective_cast(c: &Character, ab: Ab, stats: &Stats) -> f32 {
    ((def(ab).cast - talent_cast_reduction(c, ab)).max(0.0)) * CAST_TEMPO * stats.haste_mult()
}

/// Resource cost in absolute units.
pub fn cost_of(ab: Ab, unit: &Unit) -> f32 {
    let d = def(ab);
    match unit.res_kind {
        ResourceKind::Mana => d.cost / 100.0 * unit.max_res,
        _ => d.cost,
    }
}

/// Damage estimate shown in tooltips and used by execution.
pub fn base_amount(ab: Ab, stats: &Stats, class: Class) -> f32 {
    let d = def(ab);
    // (the casters' spells from their spell power; the druid's claws and the shaman's blows from the weapon)
    let base = match class {
        Class::Mage => stats.spell_base,
        Class::Shaman | Class::Druid | Class::Necromancer if d.school != School::Physical || d.range > MELEE_RANGE + 0.1 => stats.spell_base,
        _ => stats.weapon_avg(),
    };
    let school_base = if d.school == School::Nature && class == Class::Ranger { stats.spell_base * 0.9 } else { base };
    let bonus: f32 = stats.ab_bonus.iter().filter(|(a, _)| *a == ab).map(|(_, v)| v).sum();
    d.coef * school_base * stats.out_mult(d.school) * (1.0 + bonus)
}

pub fn tooltip(ab: Ab, stats: &Stats, class: Class) -> String {
    let d = def(ab);
    let amt = base_amount(ab, stats, class);
    // (the lasting part from the same base as the direct one, its talents included: as the spells reckon it)
    let dot = if d.coef > 0.0 { amt * d.coef2 / d.coef } else { 0.0 };
    let dot = if d.desc.contains("{heal}") && d.coef2 > 0.0 { dot * 2.5 } else { dot };
    let heal = amt * 2.5;
    d.desc
        .replace("{dmg}", &format!("{:.0}", amt))
        .replace("{dot}", &format!("{:.0}", dot))
        .replace("{heal}", &format!("{:.0}", heal))
}

#[derive(SystemParam)]
pub struct Fx<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub vfx: Res<'w, VfxAssets>,
    pub rng: ResMut<'w, Rng>,
    pub dmg: MessageWriter<'w, DamageMsg>,
    pub sfx: MessageWriter<'w, Sfx>,
    pub shake: ResMut<'w, Shake>,
    pub hitstop: ResMut<'w, HitStop>,
    pub budget: ResMut<'w, LightBudget>,
    pub toasts: MessageWriter<'w, Toast>,
    pub meshes: ResMut<'w, Assets<Mesh>>,
    /// the foes casting a long spell now, and how long until the hero can interrupt again
    pub casting: ResMut<'w, crate::combat::ai::Casting>,
    /// what the specialisations keep between frames (the hero's recent past, the ward, the bloom)
    pub spec: ResMut<'w, super::specs::SpecState>,
    /// the second player's hero acts (in a game for two): what goes wrong is told in their half of the screen
    pub second: Local<'s, bool>,
    pub notes: MessageWriter<'w, crate::partner::P2Note>,
}

/// The ability of each class that stops a foe's long spell (when the hero's interruption is ready): the warrior's
/// charge, the mage's fire blast, the ranger's quick shot, the shaman's earth shock, the druid's moonfire, the
/// necromancer's bone spear.
pub fn interrupts(ab: Ab) -> bool {
    matches!(ab, Ab::Charge | Ab::ShieldSlam | Ab::ShieldThrow | Ab::FireBlast | Ab::QuickShot | Ab::EarthShock | Ab::Moonfire | Ab::FeralCharge | Ab::BoneSpear | Ab::DeathGrip)
}

/// The bar the hero's buttons work now: for a druid in an animal's shape that animal's, else their own.
pub fn current_bar(c: &Character, auras: Option<&Auras>) -> [Option<Ab>; BAR_SLOTS] {
    if c.class != Class::Druid {
        return c.slots();
    }
    let form = auras.map(super::classes::form_of).unwrap_or(Form::Own);
    active_bar(form, &c.slots(), |a| c.knows(a))
}

/// Find hostile units around a point. (`others`: everyone but the hero who acts: the first player's, or in a game for
/// two the second player's; the foes are told by their faction.)
pub(crate) fn enemies_near<F: QueryFilter>(others: &Query<(Entity, &GlobalTransform, &Unit), F>, p: Vec3, r: f32) -> Vec<(Entity, Vec3)> {
    others
        .iter()
        .filter(|(_, _, u)| u.faction == Faction::Hostile && !u.dead)
        .filter(|(_, t, u)| flat(t.translation()).distance(flat(p)) <= r + u.radius)
        .map(|(e, t, _)| (e, t.translation()))
        .collect()
}

/// Pick the best hostile target in front of the player.
pub fn best_target<F: QueryFilter>(
    others: &Query<(Entity, &GlobalTransform, &Unit), F>,
    from: Vec3,
    facing: Vec3,
    range: f32,
    exclude: Option<Entity>,
) -> Option<Entity> {
    let mut best: Option<(f32, Entity)> = None;
    for (e, t, u) in others.iter() {
        if u.faction != Faction::Hostile || u.dead || Some(e) == exclude {
            continue;
        }
        let d = t.translation() - from;
        let dist = flat(d).length();
        // (not through a dungeon's walls: the foes do not shoot through them either)
        if dist > range + u.radius || !crate::world::in_sight(from, t.translation()) {
            continue;
        }
        let dir = flat(d).normalize_or_zero();
        let ang = dir.dot(flat(facing).normalize_or_zero());
        let score = dist * (1.6 - ang) - if u.in_combat() { 6.0 } else { 0.0 };
        if best.is_none_or(|(s, _)| score < s) {
            best = Some((score, e));
        }
    }
    best.map(|(_, e)| e)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn targeting(
    mut controls: ResMut<Controls>,
    mut player: Query<(&Transform, &mut Target), With<Player>>,
    others: Query<(Entity, &GlobalTransform, &Unit), Without<Player>>,
    cam: Query<&crate::player::GameCamera>,
    mut sfx: MessageWriter<Sfx>,
    mut held: Local<f32>,
    time: Res<Time<Real>>,
) {
    let Ok((tf, mut target)) = player.single_mut() else { return };
    let yaw = cam.single().ok().map(|c| c.yaw);
    target_cycle(&mut controls, tf, &mut target, &others, yaw, &mut sfx, &mut held, time.delta_secs());
}

/// The second player's choice of foe (RB on their controller, seen from their camera), as the first player's.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn partner_targeting(
    mut controls: ResMut<crate::input::PartnerControls>,
    mut hero: Query<(&Transform, &mut Target), With<PlayerTwo>>,
    others: Query<(Entity, &GlobalTransform, &Unit), Without<PlayerTwo>>,
    cam: Query<&crate::player::PartnerCamera>,
    mut sfx: MessageWriter<Sfx>,
    mut held: Local<f32>,
    time: Res<Time<Real>>,
) {
    let Ok((tf, mut target)) = hero.single_mut() else { return };
    let yaw = cam.single().ok().map(|c| c.0.yaw);
    target_cycle(&mut controls.c, tf, &mut target, &others, yaw, &mut sfx, &mut held, time.delta_secs());
}

/// RB: the next foe in front (tapped), or none (held); a target fallen or run far off is let go. RB held with RT, X, Y
/// or B works the third cluster of the bar instead (see `pressed_slot`).
#[allow(clippy::too_many_arguments)]
fn target_cycle<F: QueryFilter>(controls: &mut Controls, tf: &Transform, target: &mut Target, others: &Query<(Entity, &GlobalTransform, &Unit), F>, cam_yaw: Option<f32>, sfx: &mut MessageWriter<Sfx>, held: &mut f32, dt: f32) {
    // drop dead / far targets
    if let Some(t) = target.0 {
        match others.get(t) {
            Ok((_, gt, u)) => {
                if (u.dead && u.faction == Faction::Hostile) || gt.translation().distance(tf.translation) > 60.0 {
                    if !u.dead {
                        target.0 = None;
                    }
                }
            }
            Err(_) => target.0 = None,
        }
    }
    if controls.pressed(Btn::RB) {
        // (a frame drawn slowly does not make a tap a hold)
        *held += dt.min(1.0 / 15.0);
    }
    if controls.just_released(Btn::RB) {
        // (held long and let go, the target is let go; held as the shift to the third cluster of the bar, it neither
        // lets the target go nor picks another)
        if *held >= 0.55 && target.0.is_some() && !controls.rb_chord {
            target.0 = None;
            sfx.write(Sfx::ui("ui_back"));
        }
        if *held < 0.55 && !controls.rb_chord {
            let facing = cam_yaw.map(|yaw| Vec3::new(-yaw.sin(), 0.0, -yaw.cos())).unwrap_or(Vec3::Z);
            // cycle: candidates sorted by score
            let mut cands: Vec<(f32, Entity)> = others
                .iter()
                .filter(|(_, _, u)| u.faction == Faction::Hostile && !u.dead)
                .filter_map(|(e, t, _)| {
                    let d = t.translation() - tf.translation;
                    let dist = flat(d).length();
                    if dist > 40.0 {
                        return None;
                    }
                    let ang = flat(d).normalize_or_zero().dot(flat(facing));
                    if ang < -0.2 && dist > 8.0 {
                        return None;
                    }
                    Some((dist * (1.6 - ang), e))
                })
                .collect();
            cands.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            if !cands.is_empty() {
                let next = match target.0.and_then(|t| cands.iter().position(|(_, e)| *e == t)) {
                    Some(i) => cands[(i + 1) % cands.len()].1,
                    None => cands[0].1,
                };
                target.0 = Some(next);
                sfx.write(Sfx::ui("ui_move"));
            }
        }
        *held = 0.0;
    }
    if !controls.pressed(Btn::RB) {
        *held = 0.0;
        controls.rb_chord = false;
    }
}

/// Read the action bar input → which slot was pressed this frame.
fn pressed_slot(c: &mut Controls) -> Option<usize> {
    if let Some(s) = c.key_slot {
        return Some(s);
    }
    // (LT held: the second cluster, slots 5–8; RB held: the third, slots 9–12)
    let rb = c.pressed(Btn::RB);
    let lt = c.pressed(Btn::LT);
    let base = if rb { 8 } else if lt { 4 } else { 0 };
    for (i, b) in [Btn::RT, Btn::X, Btn::Y, Btn::B].iter().enumerate() {
        if c.just_pressed(*b) {
            c.consume(*b);
            if rb {
                c.rb_chord = true;
            }
            return Some(base + i);
        }
    }
    None
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn player_cast(
    time: Res<Time>,
    mut controls: ResMut<Controls>,
    character: Res<Character>,
    mut player: Query<(Entity, &Transform, &mut Unit, &Stats, &mut Caster, &mut Target, &mut Mover, &mut AnimCtl), With<Player>>,
    others: Query<(Entity, &GlobalTransform, &Unit), Without<Player>>,
    mut auras: Query<&mut Auras>,
    mut fx: Fx,
    pets: Query<(Entity, &Pet)>,
    proc_assets: Res<crate::models::ProcAssets>,
    server: Res<AssetServer>,
    settings: Res<crate::settings::Settings>,
) {
    let Ok((pe, ptf, mut unit, stats, mut caster, mut target, mut mv, mut anim)) = player.single_mut() else { return };
    let hero = Hero { pe, ptf, unit: &mut unit, stats, caster: &mut caster, target: &mut target, mv: &mut mv, anim: &mut anim };
    cast_for(time.delta_secs(), &mut controls, &character, hero, &others, &mut auras, &mut fx, &pets, &proc_assets, &server, settings.auto_attack);
}

/// The second player's hero at their action bar: the same abilities, global cooldown, cooldowns, casts, channels and
/// blows between spells as the first player's, with their own controller and their own character (talents, way,
/// bar). What the specialisations keep between frames is theirs as well (`specs::PartnerSpec`, put in place for them).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn partner_cast(
    time: Res<Time>,
    mut controls: ResMut<crate::input::PartnerControls>,
    partner: Option<Res<crate::save::Partner>>,
    mut kept: ResMut<super::specs::PartnerSpec>,
    mut hero: Query<(Entity, &Transform, &mut Unit, &Stats, &mut Caster, &mut Target, &mut Mover, &mut AnimCtl), With<PlayerTwo>>,
    others: Query<(Entity, &GlobalTransform, &Unit), Without<PlayerTwo>>,
    mut auras: Query<&mut Auras>,
    mut fx: Fx,
    pets: Query<(Entity, &Pet)>,
    proc_assets: Res<crate::models::ProcAssets>,
    server: Res<AssetServer>,
    settings: Res<crate::settings::Settings>,
) {
    let Some(partner) = partner else { return };
    let Ok((pe, ptf, mut unit, stats, mut caster, mut target, mut mv, mut anim)) = hero.single_mut() else { return };
    std::mem::swap(&mut *fx.spec, &mut kept.0);
    *fx.second = true;
    let h = Hero { pe, ptf, unit: &mut unit, stats, caster: &mut caster, target: &mut target, mv: &mut mv, anim: &mut anim };
    cast_for(time.delta_secs(), &mut controls.c, &partner.0, h, &others, &mut auras, &mut fx, &pets, &proc_assets, &server, settings.auto_attack);
    std::mem::swap(&mut *fx.spec, &mut kept.0);
}

/// The hero who acts, and what of them the action bar works with.
pub struct Hero<'a> {
    pub pe: Entity,
    pub ptf: &'a Transform,
    pub unit: &'a mut Unit,
    pub stats: &'a Stats,
    pub caster: &'a mut Caster,
    pub target: &'a mut Target,
    pub mv: &'a mut Mover,
    pub anim: &'a mut AnimCtl,
}

/// One hero's frame at the action bar: their timers, the cast or channel under way, the blows between spells, and a
/// press of a button of their bar.
#[allow(clippy::too_many_arguments)]
fn cast_for<F: QueryFilter>(
    dt: f32,
    controls: &mut Controls,
    character: &Character,
    hero: Hero,
    others: &Query<(Entity, &GlobalTransform, &Unit), F>,
    auras: &mut Query<&mut Auras>,
    fx: &mut Fx,
    pets: &Query<(Entity, &Pet)>,
    proc_assets: &crate::models::ProcAssets,
    server: &AssetServer,
    auto_attack: bool,
) {
    let Hero { pe, ptf, unit, stats, caster, target, mv, anim } = hero;
    let (mut unit, mut caster, target, mut mv, mut anim) = (unit, caster, target, mv, anim);
    let (mut controls, mut auras, mut fx) = (controls, auras, fx);
    // timers
    caster.gcd = (caster.gcd - dt).max(0.0);
    caster.last_error -= dt;
    caster.engaged_t -= dt;
    for v in caster.cooldowns.values_mut() {
        *v = (*v - dt).max(0.0);
    }
    if unit.dead {
        if let Some(c) = caster.casting.take() {
            vfx::release_seals(&mut fx.commands, c.sigils);
        }
        // (a press just before falling is not kept for the moment of rising again)
        caster.queued = None;
        return;
    }
    let stunned = auras.get(pe).map(|a| a.stunned()).unwrap_or(false);
    if stunned {
        caster.interrupt();
    }

    // ---------------- active cast / channel
    if caster.interrupted {
        caster.interrupted = false;
        if let Some(c) = caster.casting.take() {
            vfx::release_seals(&mut fx.commands, c.sigils);
            anim.hold = None;
            caster.face = None;
            fx.sfx.write(Sfx::at("interrupt", ptf.translation));
            debug!("cast interrupted: {:?}", c.ab);
        }
    }
    if let Some(mut cast) = caster.casting.take() {
        cast.elapsed += dt;
        // face the target
        if let Some(t) = cast.target.and_then(|t| others.get(t).ok()) {
            let d = (t.1.translation() - ptf.translation).with_y(0.0);
            if d.length() > 0.1 {
                caster.face = Some(d.normalize());
            }
        }
        // target died mid cast
        let tgt_dead = cast.target.map(|t| others.get(t).map(|o| o.2.dead).unwrap_or(true)).unwrap_or(false);
        if tgt_dead && def(cast.ab).target == TargetMode::Enemy {
            vfx::release_seals(&mut fx.commands, cast.sigils.drain(..));
            anim.hold = None;
            caster.face = None;
        } else if cast.channel {
            // channel ticks
            let d = def(cast.ab);
            let tick_count = match cast.ab {
                Ab::ArcaneMissiles => 5,
                Ab::Whirlwind => 3,
                Ab::Evocation => 4,
                Ab::DrainLife => 5,
                a => super::specs::channel_ticks(a).or(super::mastery::channel_ticks(a)).unwrap_or(1),
            };
            let interval = cast.cast_time / tick_count as f32;
            while cast.ticks < tick_count && cast.elapsed >= interval * cast.ticks as f32 + if cast.ab == Ab::Whirlwind { 0.0 } else { interval * 0.5 } {
                cast.ticks += 1;
                channel_tick(cast.ab, cast.ticks, pe, ptf, &unit, stats, &character, cast.target, &others, &mut auras, &mut fx);
                unit.combat_timer = 0.0;
            }
            if cast.elapsed >= cast.cast_time {
                vfx::release_seals(&mut fx.commands, cast.sigils.drain(..));
                anim.hold = None;
                caster.face = None;
                let _ = d;
            } else {
                caster.casting = Some(cast);
            }
        } else if cast.elapsed >= cast.cast_time {
            vfx::release_seals(&mut fx.commands, cast.sigils.drain(..));
            anim.hold = None;
            let ok = execute(cast.ab, pe, ptf, &mut unit, stats, &character, cast.target, cast.ground, &others, &mut auras, &mut fx, &mut mv, &mut anim, &pets, &proc_assets, &server);
            if ok {
                unit.res -= cost_of(cast.ab, &unit);
                unit.res = unit.res.max(0.0);
                if start_cooldown(&mut caster, &character, cast.ab, &mut fx.rng) {
                    echo_shown(&mut fx, ptf.translation);
                }
                gain_resource(&mut unit, def(cast.ab).gain, stats);
            }
            caster.face = None;
        } else {
            caster.casting = Some(cast);
        }
    }

    // ---------------- auto attack
    // (between spells the hero fights on by themself: the blade or the claws, the bow, or a staff's bolt, weaker than
    // any spell and free, for the moments without mana or with every spell cooling. The foe is the one last struck
    // with a spell, or the one chosen, but only once it is in the fight: a spell broken off at a foe not yet roused
    // does not rouse it after all. A foe charmed asleep is left so, for the next foe of the fight.)
    if unit.in_combat() {
        let fighting = |e: Entity| {
            others.get(e).is_ok_and(|(_, _, u)| !u.dead && u.faction == Faction::Hostile && u.in_combat()) && !auras.get(e).is_ok_and(|a| a.polymorphed())
        };
        if let Some(t) = target.0.filter(|t| Some(*t) != caster.engaged && fighting(*t)) {
            caster.engaged = Some(t);
        }
        if caster.engaged.is_some_and(|e| auras.get(e).is_ok_and(|a| a.polymorphed())) {
            let here = flat(ptf.translation);
            caster.engaged = others
                .iter()
                .filter(|(e, t, _)| fighting(*e) && flat(t.translation()).distance(here) < AUTO_NEXT_FOE)
                .min_by(|a, b| flat(a.1.translation()).distance(here).total_cmp(&flat(b.1.translation()).distance(here)))
                .map(|(e, ..)| e);
        }
    }
    if let (Some(eng), true) = (caster.engaged, caster.engaged_t > 0.0 || unit.in_combat()) {
        match others.get(eng) {
            Ok((_, et, eu)) if !eu.dead && eu.faction == Faction::Hostile => {
                let asleep = auras.get(eng).is_ok_and(|a| a.polymorphed());
                if auto_attack && eu.in_combat() && !asleep && !mv.mounted && !stunned {
                    let dist = flat(et.translation()).distance(flat(ptf.translation)) - eu.radius;
                    // (the shaman's ghost wolf bites as the druid's wolf does)
                    let form = match auras.get(pe) {
                        Ok(a) if a.has(super::classes::GHOST_WOLF) => Form::Wolf,
                        Ok(a) => super::classes::form_of(a),
                        Err(_) => Form::Own,
                    };
                    let way = auto_way(character.class, form, dist);
                    let range = match way {
                        AutoWay::Blade => MELEE_RANGE,
                        AutoWay::Bow | AutoWay::Bolt(_) => AUTO_SHOT_RANGE,
                    };
                    caster.swing -= dt * (1.0 + stats.haste / 100.0);
                    let casting = caster.casting.is_some();
                    // (a shot or a bolt only at a foe in sight: not through a dungeon's walls)
                    if dist <= range && caster.swing <= 0.0 && !casting && (way == AutoWay::Blade || crate::world::in_sight(ptf.translation, et.translation())) {
                        caster.swing = match way {
                            AutoWay::Bolt(_) => auto_bolt_every(stats),
                            _ => stats.weapon_speed,
                        };
                        let school = match way {
                            AutoWay::Bolt(sc) => sc,
                            _ => School::Physical,
                        };
                        let crit = roll_crit(stats, 0.0, &mut fx.rng);
                        let mut amount = match way {
                            AutoWay::Blade => stats.weapon_hit(&mut fx.rng),
                            AutoWay::Bow => stats.weapon_hit(&mut fx.rng) * 0.8,
                            AutoWay::Bolt(_) => auto_bolt_hit(stats) * fx.rng.range(0.9, 1.1),
                        } * stats.out_mult(school);
                        if crit {
                            amount *= CRIT_MULT;
                        }
                        let dir = (et.translation() - ptf.translation).with_y(0.0).normalize_or_zero();
                        caster.face = Some(dir);
                        caster.face_hold = 0.5;
                        match way {
                            AutoWay::Bow => {
                                spawn_projectile(&mut fx.commands, &fx.vfx, Projectile {
                                    src: pe, target: eng, speed: 48.0, school: School::Physical, amount, crit, kind: DmgKind::Ranged,
                                    aura: None, splash: 0.0, age: 0.0, arc: 0.0, start: ptf.translation + Vec3::Y * 1.3 + dir * 0.6, style: ProjStyle::Arrow,
                                });
                                // (the storm of the wild: every shot draws two thorns after it, the crossbow's own as well)
                                if auras.get(pe).is_ok_and(|a| a.has("wild_storm")) {
                                    for (e, _) in enemies_near(&others, et.translation(), 10.0).into_iter().take(2) {
                                        spawn_projectile(&mut fx.commands, &fx.vfx, Projectile {
                                            src: pe, target: e, speed: 46.0, school: School::Nature, amount: amount * 0.5, crit: false, kind: DmgKind::Ranged,
                                            aura: None, splash: 0.0, age: 0.0, arc: 1.0, start: ptf.translation + Vec3::Y * 1.6 + dir * 0.6, style: ProjStyle::Arrow,
                                        });
                                    }
                                }
                                anim.trigger(Anim::Shoot);
                                fx.sfx.write(Sfx::at("crossbow", ptf.translation));
                            }
                            AutoWay::Bolt(sc) => {
                                // (a small bolt from the staff's head, the colour of the class's magic, and a spark at
                                // the hand it leaves from: smaller than any spell's, so as not to be taken for one)
                                let hand = ptf.translation + Vec3::Y * 1.45 + dir * 0.55;
                                let bolt = spawn_projectile(&mut fx.commands, &fx.vfx, Projectile {
                                    src: pe, target: eng, speed: 34.0, school: sc, amount, crit, kind: DmgKind::Ranged,
                                    aura: None, splash: 0.0, age: 0.0, arc: 0.15, start: hand, style: ProjStyle::Missile,
                                });
                                fx.commands.entity(bolt).try_insert(magic::spells::Trail::staff(sc));
                                magic::with(&mut fx.commands, move |m| m.staff_shot(hand, dir, sc));
                                anim.trigger(Anim::CastRelease);
                                fx.sfx.write(Sfx { volume: 0.45, ..Sfx::at(auto_bolt_sound(sc), ptf.translation) });
                            }
                            AutoWay::Blade => {
                                fx.dmg.write(DamageMsg::new(pe, eng, amount, School::Physical, DmgKind::Melee, crit));
                                // the sweep of the blade, from one side or the other, and where it bites
                                let (at, hit, tilt) = (ptf.translation + Vec3::Y * 1.1, et.translation() + Vec3::Y * 0.9, if fx.rng.chance(0.5) { 0.55 } else { -0.55 });
                                magic::with(&mut fx.commands, move |m| {
                                    m.slash(at, dir, 1.45, tilt, 1.0, 0.3, magic::spells::STEEL, 0.09);
                                    m.blow(hit, if crit { 0.5 } else { 0.1 });
                                });
                                anim.trigger(*fx.rng.pick(&[Anim::AttackA, Anim::AttackB, Anim::AttackC]));
                                fx.sfx.write(Sfx::at(if fx.rng.chance(0.5) { "swing_1" } else { "swing_2" }, ptf.translation));
                                // (Emberdawn 4.0: a plain blow brings little Glut; the basic skills are what fill it)
                                gain_resource(&mut unit, 3.0, stats);
                                // (Ember Wrath's burning: in `hit_reactions`, for every melee blow alike)
                            }
                        }
                    }
                }
            }
            // (fallen, gone, or no foe at all: the next one is chosen anew)
            _ => caster.engaged = None,
        }
    }
    // stop facing the target a moment after the blow or the spell (this hung on for ever when the foe fell to the
    // blow: the swing's clock, which let go of it, only runs against a living foe)
    if caster.casting.is_none() {
        caster.face_hold -= dt;
        if caster.face_hold <= 0.0 {
            caster.face = None;
        }
    }

    // ---------------- new ability input
    if let Some((_, t)) = caster.queued.as_mut() {
        *t -= dt;
    }
    caster.queued = caster.queued.filter(|q| q.1 > 0.0);
    let pressed = pressed_slot(&mut controls);
    let from_queue = pressed.is_none();
    let Some(slot) = pressed.or(caster.queued.map(|q| q.0)) else { return };
    // (a druid in an animal's shape presses that animal's bar: the one the HUD shows)
    let form = auras.get(pe).map(super::classes::form_of).unwrap_or(Form::Own);
    let bar = current_bar(&character, auras.get(pe).ok());
    let Some(ab) = bar.get(slot).copied().flatten() else { return };
    let d = def(ab);
    // buffer presses that arrive during the global cooldown / an active cast
    let blocked = (d.gcd && caster.gcd > 0.0) || (caster.casting.is_some() && d.gcd);
    if blocked {
        if !from_queue {
            caster.queued = Some((slot, 0.45));
        }
        return;
    }
    if from_queue {
        caster.queued = None;
    }
    let mut fail = |msg: &str, fx: &mut Fx, caster: &mut Caster| {
        debug!("ability failed: {msg}");
        if caster.last_error <= 0.0 {
            // (the second player's sound comes with the note in their half, and not at all while no one plays them)
            if *fx.second {
                fx.notes.write(crate::partner::P2Note::error(msg));
            } else {
                fx.toasts.write(Toast::error(msg));
                fx.sfx.write(Sfx::ui("ui_error"));
            }
            caster.last_error = 0.6;
        }
    };
    // (6.0: what happens in every fight, a skill still cooling or no foe in reach, is a soft sound and no line of text)
    let quiet = |fx: &mut Fx, caster: &mut Caster| {
        if caster.last_error <= 0.0 {
            if !*fx.second {
                fx.sfx.write(Sfx::ui("ui_error"));
            }
            caster.last_error = 0.6;
        }
    };
    if !character.knows(ab) {
        let why = match crate::data::skilltree::teaches(ab) {
            Some(t) => format!("{} wird im Fertigkeitsbaum erlernt (ab Stufe {}).", d.name, crate::data::skilltree::opens_at(t)),
            None => format!("{} gehört nicht zu Euren Fertigkeiten.", d.name),
        };
        fail(&why, &mut fx, &mut caster);
        return;
    }
    // (Blink frees the mage from a stun, as it says: the one ability that can be used in one; a sheep cannot)
    let polymorphed = auras.get(pe).is_ok_and(|a| a.polymorphed());
    if stunned && (ab != Ab::Blink || polymorphed) {
        fail("Ihr seid betäubt.", &mut fx, &mut caster);
        return;
    }
    if caster.casting.is_some() {
        if d.gcd {
            return;
        }
    }
    if d.gcd && caster.gcd > 0.0 {
        return;
    }
    // (out of a shape at once, whatever the cooldowns: the way back to one's own, and the ghost wolf pressed again)
    if ab == Ab::LeaveForm && form == Form::Own {
        fail("Ihr seid bereits in Eurer eigenen Gestalt.", &mut fx, &mut caster);
        return;
    }
    if ab == Ab::GhostWolf {
        if let Ok(mut a) = auras.get_mut(pe) {
            if a.has(super::classes::GHOST_WOLF) {
                a.remove(super::classes::GHOST_WOLF);
                fx.sfx.write(Sfx::at("cast_nature", ptf.translation));
                return;
            }
        }
    }
    if caster.cd(ab) > 0.0 {
        quiet(&mut fx, &mut caster);
        return;
    }
    let cost = cost_of(ab, &unit);
    if unit.res + 0.01 < cost {
        fail(&format!("Nicht genug {}.", unit.res_kind.name()), &mut fx, &mut caster);
        return;
    }
    // (a spell with a cast time is not begun on the run: moving would only break it off again at once)
    let cast_time = if d.channel > 0.0 { d.channel * stats.haste_mult() } else { effective_cast(&character, ab, stats) };
    if cast_time > 0.0 && ab != Ab::Whirlwind && controls.move_axis.length() > 0.1 {
        fail("Nicht während der Bewegung.", &mut fx, &mut caster);
        return;
    }
    // (a blow or a burst about the hero needs a foe within its reach: none there, nothing is spent)
    if d.target == TargetMode::AroundSelf && d.coef > 0.0 && enemies_near(&others, ptf.translation, d.radius.max(MELEE_RANGE)).is_empty() {
        quiet(&mut fx, &mut caster);
        return;
    }
    let facing = Vec3::new(mv.yaw.sin(), 0.0, mv.yaw.cos());
    // resolve target
    let mut tgt = target.0.filter(|t| others.get(*t).map(|o| o.2.faction == Faction::Hostile && !o.2.dead).unwrap_or(false));
    let mut ground = ptf.translation + facing * 10.0;
    match d.target {
        TargetMode::Enemy => {
            let range = d.range.max(MELEE_RANGE);
            let in_range = |t: Entity| others.get(t).map(|o| flat(o.1.translation()).distance(flat(ptf.translation)) <= range + o.2.radius).unwrap_or(false);
            let seen = |t: Entity| others.get(t).is_ok_and(|o| crate::world::in_sight(ptf.translation, o.1.translation()));
            if tgt.is_none_or(|t| !in_range(t) || !seen(t)) {
                if let Some(best) = best_target(&others, ptf.translation, facing, range, None) {
                    tgt = Some(best);
                    target.0 = Some(best);
                }
            }
            let Some(t) = tgt else {
                quiet(&mut fx, &mut caster);
                return;
            };
            if !seen(t) {
                fail("Das Ziel ist nicht in Sicht.", &mut fx, &mut caster);
                return;
            }
            if !in_range(t) {
                // melee assist: lunge toward a target that is just out of reach
                let lunge = others.get(t).ok().and_then(|o| {
                    let dist = flat(o.1.translation()).distance(flat(ptf.translation)) - o.2.radius;
                    (d.range <= MELEE_RANGE + 0.01 && dist <= 7.5).then(|| (o.1.translation(), dist))
                });
                match lunge {
                    Some((tp, dist)) if mv.dash.is_none() && !auras.get(pe).map(|a| a.rooted()).unwrap_or(false) => {
                        let dir = (tp - ptf.translation).with_y(0.0).normalize_or_zero();
                        let to = ptf.translation + dir * (dist - MELEE_RANGE * 0.6).max(0.0);
                        mv.dash = Some(Dash { from: ptf.translation, to, t: 0.0, dur: 0.16, arc: 0.15 });
                    }
                    _ => {
                        fail("Ziel ist außer Reichweite.", &mut fx, &mut caster);
                        return;
                    }
                }
            }
            let (_, ot, ou) = others.get(t).unwrap();
            // (Emberdawn: a charge from close range is no longer refused; it becomes a short stomp on the spot)
            let thresh = if talent_flag(&character, TalentFlag::SuddenDeath) { 0.35 } else { 0.25 };
            if ab == Ab::Execute && ou.hp_frac() > thresh {
                fail("Das Ziel ist noch zu stark.", &mut fx, &mut caster);
                return;
            }
            if ab == Ab::KillShot && ou.hp_frac() > 0.2 {
                fail("Das Ziel ist noch zu stark.", &mut fx, &mut caster);
                return;
            }
            if ab == Ab::Polymorph && matches!(ou.rank, Rank::Boss | Rank::Rare) {
                fail("Dieses Ziel ist immun.", &mut fx, &mut caster);
                return;
            }
            ground = ot.translation();
            caster.engaged = Some(t);
            caster.engaged_t = 10.0;
        }
        TargetMode::Ground => {
            if let Some(t) = tgt.and_then(|t| others.get(t).ok()) {
                if flat(t.1.translation()).distance(flat(ptf.translation)) <= d.range + 2.0 && crate::world::in_sight(ptf.translation, t.1.translation()) {
                    ground = t.1.translation();
                }
            } else if let Some(best) = best_target(&others, ptf.translation, facing, d.range, None) {
                ground = others.get(best).unwrap().1.translation();
                target.0 = Some(best);
                tgt = Some(best);
            }
            if ab == Ab::HeroicLeap && tgt.is_none() {
                ground = ptf.translation + facing * 15.0;
            }
            if let Some(t) = tgt {
                caster.engaged = Some(t);
                caster.engaged_t = 10.0;
            }
        }
        _ => {}
    }
    // (only now, the ability going out: a steed is left, the ghost wolf's shape ends with any other ability, and a
    // druid's spell of their own shape is cast in it, not by the bear)
    if mv.mounted {
        mv.mounted = false;
    }
    if let Ok(mut a) = auras.get_mut(pe) {
        if ab != Ab::GhostWolf {
            a.remove(super::classes::GHOST_WOLF);
        }
        if character.class == Class::Druid && form != Form::Own && form_use(ab) == FormUse::Own {
            super::classes::set_form(&mut a, Form::Own);
        }
    }
    if d.gcd {
        caster.gcd = GCD * stats.haste_mult();
        caster.gcd_max = caster.gcd;
    }
    if let Some(t) = tgt.and_then(|t| others.get(t).ok()) {
        let dir = (t.1.translation() - ptf.translation).with_y(0.0).normalize_or_zero();
        caster.face = Some(dir);
        caster.face_hold = 0.6;
        mv.yaw = dir.x.atan2(dir.z);
    }
    if cast_time > 0.0 {
        // start casting
        // the spell's circles, written while it is cast (before the hands, under the feet, and where it will fall),
        // each spell's own, and let go when it is
        let fall = (d.target == TargetMode::Ground).then_some((ground, d.radius));
        let sigils = magic::sigs::cast_seals(&mut fx.commands, pe, ab, d.school, cast_time, fall);
        anim.hold = Some(match (character.class, ab) {
            (_, Ab::Whirlwind) => Anim::Spin,
            (_, Ab::HundredCuts) => Anim::Stab,
            (Class::Ranger, Ab::SpiritWolf) => Anim::Raise,
            (Class::Ranger, _) => Anim::Aim,
            (_, Ab::Evocation) => Anim::Raise,
            _ => Anim::CastLoop,
        });
        let snd = match d.school {
            School::Fire => "cast_fire",
            School::Frost => "cast_frost",
            School::Arcane => "cast_arcane",
            School::Nature => "cast_nature",
            School::Shadow => "cast_shadow",
            School::Holy => "cast_holy",
            School::Physical => "cast_holy",
        };
        if d.channel <= 0.0 || ab != Ab::Whirlwind {
            fx.sfx.write(Sfx::at(snd, ptf.translation));
        } else {
            fx.sfx.write(Sfx::at("whirlwind", ptf.translation));
        }
        caster.casting = Some(Cast {
            ab,
            target: tgt,
            ground,
            elapsed: 0.0,
            cast_time,
            channel: d.channel > 0.0,
            move_slow: ab == Ab::Whirlwind,
            ticks: 0,
            sigils,
        });
        if d.channel > 0.0 {
            unit.res -= cost;
            if d.cooldown > 0.0 && start_cooldown(&mut caster, &character, ab, &mut fx.rng) {
                echo_shown(&mut fx, ptf.translation);
            }
        }
    } else {
        let ok = execute(ab, pe, ptf, &mut unit, stats, &character, tgt, ground, &others, &mut auras, &mut fx, &mut mv, &mut anim, &pets, &proc_assets, &server);
        if ok {
            // (Emberdawn 4.1: a skill's enhancement may give back cost, bring more, or mend)
            let extra = stats.ab_use.iter().filter(|(a, _)| *a == ab).fold([0.0f32; 3], |s, (_, v)| [s[0] + v[0], s[1] + v[1], s[2] + v[2]]);
            unit.res -= cost * (1.0 - extra[0]).max(0.0);
            unit.res = unit.res.max(0.0);
            gain_resource(&mut unit, d.gain * (1.0 + extra[1]), stats);
            if extra[2] > 0.0 && !unit.dead {
                unit.hp = (unit.hp + unit.max_hp * extra[2]).min(unit.max_hp);
            }
            if start_cooldown(&mut caster, &character, ab, &mut fx.rng) {
                echo_shown(&mut fx, ptf.translation);
            }
            unit.combat_timer = unit.combat_timer.min(4.0);
        }
    }
}

/// Rage or focus an ability or a blow brings. (Rage the more with the talents that promise more of it: for the
/// warrior, whose rage is not regenerated, those are the "regeneration" talents.)
/// How far a bow's or a staff's shot between spells reaches (m).
pub const AUTO_SHOT_RANGE: f32 = 30.0;
/// A staff's bolt between spells: its share of a weapon's blow, or (the more of the two) of the spell power, so that
/// it is about a fifth of a caster's own bolt's damage a second (Frostbolt: 1.35 of it in 1.8 s), whatever the staff.
pub const AUTO_BOLT_SHARE: f32 = 0.7;
pub const AUTO_BOLT_SPELL: f32 = 0.33;
/// Seconds between two staff's bolts (haste shortens it, down to the least).
pub const AUTO_BOLT_EVERY: f32 = 2.0;
pub const AUTO_BOLT_LEAST: f32 = 1.5;
/// How near the next foe of the fight must be to be fought instead of one charmed asleep (m).
pub const AUTO_NEXT_FOE: f32 = 15.0;

/// What a staff's bolt between spells deals (before crits and the school's talents).
pub fn auto_bolt_hit(stats: &Stats) -> f32 {
    (stats.weapon_avg() * AUTO_BOLT_SHARE).max(stats.spell_base * AUTO_BOLT_SPELL)
}

/// The seconds a staff's bolt takes to come again; the swing's clock already runs faster with haste, so this is the
/// unhasted time, made long enough that the hasted one stays above the least.
pub fn auto_bolt_every(stats: &Stats) -> f32 {
    AUTO_BOLT_EVERY.max(AUTO_BOLT_LEAST * (1.0 + stats.haste.max(0.0) / 100.0))
}

/// Damage a second of the blows, shots or bolts between spells (shown in the hero's sheet).
pub fn auto_dps(class: Class, stats: &Stats) -> f32 {
    let haste = 1.0 + stats.haste.max(0.0) / 100.0;
    let crit = 1.0 + (stats.crit / 100.0).clamp(0.0, 1.0) * (CRIT_MULT - 1.0);
    let (hit, every, school) = match auto_way(class, Form::Own, AUTO_SHOT_RANGE) {
        AutoWay::Blade => (stats.weapon_avg(), stats.weapon_speed, School::Physical),
        AutoWay::Bow => (stats.weapon_avg() * 0.8, stats.weapon_speed, School::Physical),
        AutoWay::Bolt(sc) => (auto_bolt_hit(stats), auto_bolt_every(stats), sc),
    };
    hit * stats.out_mult(school) * crit * haste / every.max(0.1)
}

/// How a hero fights between spells.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AutoWay {
    /// a blow of the weapon (or of the claws), in reach of it
    Blade,
    /// the ranger's bow
    Bow,
    /// a small bolt of this school from the staff or the wand
    Bolt(School),
}

/// The warrior strikes and the ranger shoots; the mage and the necromancer cast a staff's bolt at any distance; the
/// shaman and the druid strike when the foe is in reach and cast a bolt when it is not; the bear and the wolf only bite
/// and claw.
pub fn auto_way(class: Class, form: Form, dist: f32) -> AutoWay {
    match class {
        Class::Warrior => AutoWay::Blade,
        Class::Ranger => AutoWay::Bow,
        Class::Mage => AutoWay::Bolt(School::Arcane),
        Class::Necromancer => AutoWay::Bolt(School::Shadow),
        Class::Druid if form != Form::Own => AutoWay::Blade,
        Class::Shaman | Class::Druid if dist <= MELEE_RANGE => AutoWay::Blade,
        Class::Shaman | Class::Druid => AutoWay::Bolt(School::Nature),
    }
}

fn auto_bolt_sound(school: School) -> &'static str {
    match school {
        School::Shadow => "launch_shadow",
        School::Nature => "launch_nature",
        School::Fire => "launch_fire",
        School::Frost => "launch_frost",
        _ => "launch_arcane",
    }
}

fn gain_resource(unit: &mut Unit, amount: f32, stats: &Stats) {
    // (Glut and Fokus alike: what raises the gain from all sources counts for both)
    let amount = if matches!(unit.res_kind, ResourceKind::Rage | ResourceKind::Focus) { amount * stats.regen_mult } else { amount };
    if amount > 0.0 && matches!(unit.res_kind, ResourceKind::Rage | ResourceKind::Focus) {
        unit.res = (unit.res + amount).min(unit.max_res);
    }
    // (Emberdawn 3.2: a caster's basic skills bring Essenz, as percent of the most there is)
    if amount > 0.0 && unit.res_kind == ResourceKind::Mana {
        unit.res = (unit.res + amount / 100.0 * unit.max_res * stats.regen_mult).min(unit.max_res);
    }
}

pub(crate) fn dmg_roll(ab: Ab, stats: &Stats, class: Class, rng: &mut Rng, crit_bonus: f32) -> (f32, bool) {
    let base = base_amount(ab, stats, class) * rng.range(0.92, 1.08);
    let crit = roll_crit(stats, crit_bonus, rng);
    (if crit { base * CRIT_MULT } else { base }, crit)
}

#[allow(clippy::too_many_arguments)]
fn channel_tick(
    ab: Ab,
    n: u32,
    pe: Entity,
    ptf: &Transform,
    unit: &Unit,
    stats: &Stats,
    c: &Character,
    target: Option<Entity>,
    others: &Query<(Entity, &GlobalTransform, &Unit), impl QueryFilter>,
    _auras: &mut Query<&mut Auras>,
    fx: &mut Fx,
) {
    if super::mastery::channel_tick(ab, n, pe, ptf, stats, c, target, others, fx) {
        return;
    }
    if super::specs::channel_tick(ab, n, pe, ptf, stats, c, target, others, fx) {
        return;
    }
    if super::classes::channel_tick(ab, pe, ptf, stats, c, target, others, fx) {
        return;
    }
    let _ = unit;
    match ab {
        Ab::ArcaneMissiles => {
            if let Some(t) = target {
                let (amount, crit) = dmg_roll(ab, stats, c.class, &mut fx.rng, 0.0);
                let side = Vec3::new(fx.rng.range(-0.6, 0.6), fx.rng.range(0.0, 0.6), 0.0);
                let m = spawn_projectile(&mut fx.commands, &fx.vfx, Projectile {
                    src: pe, target: t, speed: 30.0, school: School::Arcane, amount, crit, kind: DmgKind::Direct, aura: None, splash: 0.0,
                    age: 0.0, arc: 2.0, start: ptf.translation + Vec3::Y * 1.4 + ptf.forward() * 0.8 + side, style: ProjStyle::Missile,
                });
                fx.commands.entity(m).try_insert(magic::spells::Trail::of(Ab::ArcaneMissiles, School::Arcane, ProjStyle::Missile, 0.0));
                let (hand, fwd) = (ptf.translation + Vec3::Y * 1.4 + ptf.forward() * 0.8 + side, *ptf.forward());
                magic::with(&mut fx.commands, move |m| m.release(hand, fwd, School::Arcane));
                fx.sfx.write(Sfx::at("launch_arcane", ptf.translation));
            }
        }
        Ab::Whirlwind => {
            // (the plain amount: each foe has its own roll for a critical hit below, and a roll here as well made some
            // hits critical twice over)
            let amount = base_amount(ab, stats, c.class) * fx.rng.range(0.92, 1.08);
            for (e, _) in enemies_near(others, ptf.translation, def(ab).radius) {
                let crit = roll_crit(stats, 0.0, &mut fx.rng);
                fx.dmg.write(DamageMsg::new(pe, e, amount * if crit { CRIT_MULT } else { 1.0 }, School::Physical, DmgKind::Melee, crit));
            }
            let at = ptf.translation;
            magic::with(&mut fx.commands, move |m| m.whirl_steel(at, 4.5));
            fx.sfx.write(Sfx::at("swing_2", ptf.translation));
        }
        Ab::Evocation => {
            // handled through a mana gain on the unit in a separate system (needs mut unit) -> use heal-like message
            fx.dmg.write(DamageMsg { src: Some(pe), dst: pe, amount: -unit.max_res * 0.15, school: School::Arcane, kind: DmgKind::Heal, crit: false, quiet: true });
            vfx::impact(&mut fx.commands, &fx.vfx, ptf.translation + Vec3::Y * 1.2, School::Arcane, 0.4);
        }
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn execute(
    ab: Ab,
    pe: Entity,
    ptf: &Transform,
    unit: &mut Unit,
    stats: &Stats,
    c: &Character,
    target: Option<Entity>,
    ground: Vec3,
    others: &Query<(Entity, &GlobalTransform, &Unit), impl QueryFilter>,
    auras: &mut Query<&mut Auras>,
    fx: &mut Fx,
    mv: &mut Mover,
    anim: &mut AnimCtl,
    pets: &Query<(Entity, &Pet)>,
    pa: &crate::models::ProcAssets,
    server: &AssetServer,
) -> bool {
    // a foe's long spell stopped (one interruption every ten seconds)
    if interrupts(ab) {
        if let Some(t) = target.filter(|t| fx.casting.foes.contains(t) && fx.casting.ready <= 0.0) {
            if let Ok(mut a) = auras.get_mut(t) {
                a.apply(Aura::new("interrupt", "Unterbrochen", AuraKind::Stun, 0.4, School::Physical, Glyph::Star, false).from(pe));
                fx.casting.ready = 10.0;
                fx.casting.foes.retain(|f| *f != t);
                if let Ok((_, ot, ou)) = others.get(t) {
                    let at = ot.translation() + Vec3::Y * ou.height * 0.8;
                    vfx::impact(&mut fx.commands, &fx.vfx, at, School::Holy, 1.4);
                }
                fx.toasts.write(Toast::emote("Unterbrochen!"));
                fx.sfx.write(Sfx::ui("interrupt"));
            }
        }
    }
    // (the specialisations' abilities are their own module's, and so are the shaman's, the druid's and the
    // necromancer's spells)
    if let Some(done) = super::ascension::execute(ab, pe, ptf, unit, stats, c, target, ground, others, auras, fx, mv, anim, pa, server) {
        return done;
    }
    if let Some(done) = super::mastery::execute(ab, pe, ptf, unit, stats, c, target, ground, others, auras, fx, mv, anim, pa, server) {
        return done;
    }
    if let Some(done) = super::specs::execute(ab, pe, ptf, unit, stats, c, target, ground, others, auras, fx, mv, anim, pets, pa, server) {
        return done;
    }
    if let Some(done) = super::classes::execute(ab, pe, ptf, unit, stats, c, target, ground, others, auras, fx, mv, anim, pets, pa, server) {
        return done;
    }
    let d = def(ab);
    let pos = ptf.translation;
    let facing = Vec3::new(mv.yaw.sin(), 0.0, mv.yaw.cos());
    // (the right hand, raised: where a bolt leaves from, beside the caster and not out of their back)
    let hand = pos + Vec3::Y * 1.55 + facing * 0.7 + facing.cross(Vec3::Y) * 0.45;
    let tpos = target.and_then(|t| others.get(t).ok()).map(|o| o.1.translation()).unwrap_or(ground);
    let class = c.class;
    let mut melee_hit = |fx: &mut Fx, t: Entity, mult: f32, crit_bonus: f32| -> (f32, bool) {
        let (mut amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, crit_bonus);
        amount *= mult;
        fx.dmg.write(DamageMsg::new(pe, t, amount, d.school, DmgKind::Melee, crit));
        (amount, crit)
    };
    match ab {
        // ------------------------------------------------------------ Warrior
        Ab::HeroicStrike => {
            let Some(t) = target else { return false };
            let (_, crit) = melee_hit(fx, t, 1.0, 0.0);
            anim.trigger(Anim::AttackB);
            fx.sfx.write(Sfx::at("hit_1", tpos));
            let at = tpos + Vec3::Y * 1.0;
            let (from, dir) = (pos + Vec3::Y * 1.2, (tpos - pos).with_y(0.0).normalize_or(facing));
            magic::with(&mut fx.commands, move |m| m.heroic_strike(from, dir, at, tpos, crit));
            if crit {
                fx.hitstop.t = 0.05;
                fx.shake.add(0.2);
            }
        }
        Ab::Charge => {
            let Some(t) = target else { return false };
            let dir = (tpos - pos).with_y(0.0);
            let dist = dir.length();
            let to = pos + dir.normalize_or_zero() * (dist - 1.8).max(0.0);
            let dur = (dist / 34.0).max(0.15);
            mv.dash = Some(Dash { from: pos, to, t: 0.0, dur, arc: 0.3 });
            let mut g = GroundEffect::new(pe, Faction::Player, tpos, 2.6, base_amount(ab, stats, class), School::Physical);
            g.delay = dur;
            g.aura = Some(Aura::new("stun", "Betäubt", AuraKind::Stun, d.duration, School::Physical, Glyph::Star, false).from(pe));
            g.vfx_scale = 0.6;
            g.look = GroundLook::Charge;
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            magic::with(&mut fx.commands, move |m| m.charge_go(pos, to, dur));
            anim.trigger(Anim::Run);
            fx.sfx.write(Sfx::at("leap", pos));
            let _ = t;
        }
        Ab::Cleave => {
            let mut n = 0;
            for (e, p) in enemies_near(others, pos, d.radius) {
                let dir = flat(p - pos).normalize_or_zero();
                if dir.dot(flat(facing)) > 0.2 && n < 4 {
                    melee_hit(fx, e, 1.0, 0.0);
                    n += 1;
                }
            }
            let (from, r) = (pos + Vec3::Y * 1.0, d.radius.min(3.2));
            magic::with(&mut fx.commands, move |m| m.cleave(from, facing, r));
            anim.trigger(Anim::AttackC);
            fx.sfx.write(Sfx::at("swing_2", pos));
        }
        Ab::ThunderClap => {
            let quake = talent_flag(c, TalentFlag::Earthshaker);
            let mut hits = Vec::new();
            for (e, hp) in enemies_near(others, pos, d.radius) {
                hits.push(hp);
                melee_hit(fx, e, 1.0, 0.0);
                if let Ok(mut a) = auras.get_mut(e) {
                    a.apply(Aura::new("thunder_slow", "Donnerschlag", AuraKind::Slow(0.4), d.duration, School::Physical, Glyph::Burst, false).from(pe));
                    if quake {
                        a.apply(Aura::new("stun", "Betäubt", AuraKind::Stun, 1.0, School::Physical, Glyph::Star, false).from(pe));
                    }
                }
            }
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.thunder_slam(pos, r, &hits));
            fx.shake.add(0.45);
            fx.hitstop.t = 0.04;
            anim.trigger(Anim::Attack2H);
            fx.sfx.write(Sfx::at("explosion", pos));
        }
        Ab::Enrage => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("enrage", "Kampfrausch", AuraKind::DamageDone(1.2), d.duration, School::Fire, Glyph::Fist, true));
                a.apply(Aura::new("enrage_haste", "Kampfrausch", AuraKind::Haste(20.0), d.duration, School::Fire, Glyph::Fist, true));
            }
            magic::with(&mut fx.commands, move |m| m.enrage(pos));
            anim.trigger(Anim::Cheer);
            fx.sfx.write(Sfx::at("buff", pos));
        }
        Ab::Whirlwind => {}
        Ab::ShieldWall => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("shield_wall", "Schildwall", AuraKind::DamageTaken(0.4), d.duration, School::Holy, Glyph::Shield, true));
            }
            let steel = Vec3::new(1.7, 1.5, 0.95);
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Holy, 2.2, 0.3, d.duration).on_ground().style(magic::seal::style::STAR).sides(4.0).colour(steel * 0.8).spin(0.3), Transform::from_xyz(0.0, 0.05, 0.0), Some(pe));
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Holy, 1.3, 0.15, 1.3).style(magic::seal::style::STAR).sides(6.0).colour(steel).spin(1.2).fade(0.4), Transform::from_xyz(0.0, 1.2, 0.95), Some(pe));
            magic::with(&mut fx.commands, move |m| m.shield_wall(pos, facing));
            anim.trigger(Anim::Block);
            fx.sfx.write(Sfx::at("shield", pos));
        }
        Ab::Execute => {
            let Some(t) = target else { return false };
            let extra = (unit.res - 20.0).clamp(0.0, 40.0);
            unit.res -= extra;
            let (_, crit) = melee_hit(fx, t, 1.0 + extra / 40.0, 10.0);
            let at = tpos + Vec3::Y;
            let (from, dir) = (pos + Vec3::Y * 1.3, (tpos - pos).with_y(0.0).normalize_or(facing));
            magic::with(&mut fx.commands, move |m| m.execute(from, dir, at, tpos, crit));
            fx.hitstop.t = if crit { 0.09 } else { 0.05 };
            fx.shake.add(0.5);
            anim.trigger(Anim::Attack2H);
            fx.sfx.write(Sfx::at("crit", tpos));
        }
        Ab::HeroicLeap => {
            let mut to = ground;
            let dir = (to - pos).with_y(0.0);
            if dir.length() > d.range {
                to = pos + dir.normalize() * d.range;
            }
            let dur = 0.75;
            mv.dash = Some(Dash { from: pos, to, t: 0.0, dur, arc: 5.0 });
            let mut g = GroundEffect::new(pe, Faction::Player, to, d.radius, base_amount(ab, stats, class), School::Physical);
            g.delay = dur;
            g.crit_chance = stats.crit / 100.0;
            g.aura = Some(Aura::new("stun", "Niedergeschmettert", AuraKind::Stun, d.duration, School::Physical, Glyph::Star, false).from(pe));
            g.vfx_scale = 1.3;
            g.look = GroundLook::Leap;
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            vfx::ground_sigil(&mut fx.commands, &fx.vfx, to, d.radius, School::Fire, dur + 0.3);
            anim.trigger(Anim::Jump);
            fx.sfx.write(Sfx::at("leap", pos));
        }
        Ab::EmberWrath => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("ember_wrath", "Glutzorn", AuraKind::DamageDone(1.3), d.duration, School::Fire, Glyph::Crown, true));
            }
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Fire, 4.0, 0.2, 1.6).on_ground().style(magic::seal::style::SUN).sides(8.0).spin(1.0), Transform::from_translation(pos), None);
            magic::with(&mut fx.commands, move |m| m.ember_wrath(pos));
            fx.shake.add(0.5);
            anim.trigger(Anim::Cheer);
            fx.sfx.write(Sfx::at("buff", pos));
        }
        // ------------------------------------------------------------ Mage
        Ab::Fireball | Ab::Frostbolt | Ab::FireBlast | Ab::Polymorph => {
            let Some(t) = target else { return false };
            let crit_bonus = if ab == Ab::FireBlast { 25.0 } else { 0.0 };
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, crit_bonus);
            // (the burning as the tooltip gives it: the second coefficient's share of the direct part, over its time;
            // Ignite's burning on a critical hit comes on top of it, in `hit_reactions`)
            let aura = match ab {
                Ab::Fireball => Some(Aura::new("burn", "Brennen", AuraKind::Dot(base_amount(ab, stats, class) * d.coef2 / d.coef / d.duration), d.duration, School::Fire, Glyph::Flame, false).from(pe)),
                Ab::Frostbolt => Some(Aura::new("frost_slow", "Frostblitz", AuraKind::Slow(0.4), d.duration, School::Frost, Glyph::Snowflake, false).from(pe)),
                Ab::Polymorph => Some(Aura::new("polymorph", "Verwandlung", AuraKind::Polymorph, d.duration, School::Arcane, Glyph::Sheep, false).from(pe)),
                _ => None,
            };
            match ab {
                Ab::FireBlast => {
                    fx.dmg.write(DamageMsg::new(pe, t, amount, School::Fire, DmgKind::Direct, crit));
                    magic::with(&mut fx.commands, move |m| m.fire_blast(tpos + Vec3::Y * 0.9, tpos));
                    if let (Some(a), Ok(mut ta)) = (aura, auras.get_mut(t)) {
                        ta.apply(a);
                    }
                    fx.sfx.write(Sfx::at("impact_fire", tpos));
                }
                Ab::Polymorph => {
                    if let (Some(a), Ok(mut ta)) = (aura, auras.get_mut(t)) {
                        ta.apply(a);
                    }
                    magic::with(&mut fx.commands, move |m| m.polymorph_sig(tpos));
                    fx.sfx.write(Sfx::at("impact_arcane", tpos));
                }
                _ => {
                    let style = if ab == Ab::Fireball { ProjStyle::Orb } else { ProjStyle::Bolt };
                    let b = spawn_projectile(&mut fx.commands, &fx.vfx, Projectile {
                        src: pe, target: t, speed: if ab == Ab::Fireball { 21.0 } else { 26.0 }, school: d.school, amount, crit, kind: DmgKind::Direct,
                        aura, splash: 0.0, age: 0.0, arc: 1.5, start: hand, style,
                    });
                    fx.commands.entity(b).try_insert(magic::spells::Trail::of(ab, d.school, style, if ab == Ab::Fireball { 0.7 } else { 0.45 }));
                    fx.sfx.write(Sfx::at(if ab == Ab::Fireball { "launch_fire" } else { "launch_frost" }, pos));
                }
            }
            let (school, dir) = (d.school, (tpos + Vec3::Y - hand).normalize_or(facing));
            magic::with(&mut fx.commands, move |m| m.release(hand, dir, school));
            anim.trigger(Anim::CastRelease);
        }
        Ab::ArcaneMissiles | Ab::Evocation => {}
        Ab::FrostNova => {
            let shatter = talent_flag(c, TalentFlag::ShatterNova);
            for (e, _) in enemies_near(others, pos, d.radius) {
                let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                fx.dmg.write(DamageMsg::new(pe, e, amount * if shatter { 3.0 } else { 1.0 }, School::Frost, DmgKind::Direct, crit));
                if let Ok(mut a) = auras.get_mut(e) {
                    a.apply(Aura::new("root", "Festgefroren", AuraKind::Root, d.duration, School::Frost, Glyph::Snowflake, false).from(pe));
                }
            }
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.frost_nova(pos, r));
            fx.shake.add(0.3);
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("frost_nova", pos));
        }
        Ab::Blink => {
            let mut to = pos;
            for i in 1..=28 {
                let p = pos + facing * (i as f32 * 0.5);
                to = p;
                if p.x <= 1200.0 && p.y > -100.0 {
                    // ok
                }
            }
            if let Ok(mut a) = auras.get_mut(pe) {
                a.0.retain(|x| !matches!(x.kind, AuraKind::Root | AuraKind::Stun));
            }
            mv.dash = Some(Dash { from: pos, to, t: 0.0, dur: 0.08, arc: 0.0 });
            magic::with(&mut fx.commands, move |m| m.blink(pos, to));
            fx.sfx.write(Sfx::at("blink", pos));
        }
        Ab::Flamestrike | Ab::Meteor | Ab::ThornVolley => {
            let mut g = GroundEffect::new(pe, Faction::Player, ground, d.radius, base_amount(ab, stats, class), d.school);
            g.crit_chance = stats.crit / 100.0;
            match ab {
                Ab::Flamestrike => {
                    g.delay = 0.5;
                    g.aura = Some(Aura::new("flamestrike_burn", "Flammenstoß", AuraKind::Dot(base_amount(ab, stats, class) * d.coef2 / d.coef / d.duration), d.duration, School::Fire, Glyph::Flame, false).from(pe));
                    g.vfx_scale = 1.2;
                    g.look = GroundLook::Sig(Ab::Flamestrike);
                    let r = d.radius;
                    let secs = g.delay;
                    magic::with(&mut fx.commands, move |m| {
                        let tf = Transform::from_translation(ground + Vec3::Y * 7.0).looking_to(Vec3::NEG_Y, Vec3::Z);
                        m.seal(magic::seal::Seal::new(School::Fire, r * 0.75, 0.3, 1.1).style(magic::seal::style::SUN).sides(4.0).spin(-1.2).fade(0.35), tf);
                        m.flamestrike_fall(ground, r, secs);
                    });
                    fx.sfx.write(Sfx::at("impact_fire", ground));
                }
                Ab::Meteor => {
                    g.delay = 1.0;
                    g.vfx_scale = 2.0;
                    g.look = GroundLook::Meteor;
                    // the circles it falls through, and the burning rock
                    let r = d.radius;
                    magic::with(&mut fx.commands, move |m| m.sky_circles(ground, r.max(5.0), 0.75, School::Fire));
                    spawn_meteor(&mut fx.commands, &fx.vfx, ground, 1.0);
                    fx.sfx.write(Sfx::at("explosion", ground));
                }
                _ => {
                    g.ticks = 6;
                    g.interval = 0.5;
                    g.delay = 0.3;
                    g.vfx_scale = 0.6;
                    g.look = GroundLook::Volley;
                    fx.sfx.write(Sfx::at("crossbow", pos));
                }
            }
            let life = g.delay + g.interval * g.ticks as f32 + 0.3;
            let (st, sides) = match ab {
                Ab::ThornVolley => (magic::seal::style::STAR, 8.0),
                Ab::Meteor => (magic::seal::style::SIGIL, 6.0),
                _ => (magic::seal::style::SIGIL, 3.0),
            };
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(d.school, d.radius, if class == Class::Ranger { 0.25 } else { 0.05 }, life).on_ground().style(st).sides(sides).strength(1.15), Transform::from_translation(ground), None);
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            anim.trigger(if class == Class::Ranger { Anim::Shoot } else { Anim::CastRelease });
        }
        Ab::IceBarrier => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("ice_barrier", "Eisbarriere", AuraKind::Shield(unit.max_hp * d.coef), d.duration, School::Frost, Glyph::Shield, true));
            }
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Frost, 1.5, 0.3, 1.6).style(magic::seal::style::STAR).sides(6.0).spin(1.6), Transform::from_xyz(0.0, 1.0, 0.0).with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)), Some(pe));
            magic::with(&mut fx.commands, move |m| m.ice_barrier(pos));
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("shield", pos));
        }
        // ------------------------------------------------------------ Ranger
        Ab::AimedShot | Ab::QuickShot | Ab::SerpentSting | Ab::KillShot | Ab::EntanglingRoots => {
            let Some(t) = target else { return false };
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            let wild = auras.get(pe).map(|a| a.has("wild_storm")).unwrap_or(false);
            match ab {
                Ab::SerpentSting => {
                    if let Ok(mut a) = auras.get_mut(t) {
                        a.apply(Aura::new("serpent", "Giftpfeil", AuraKind::Dot(amount / d.duration * 1.5), d.duration, School::Nature, Glyph::Drop, false).from(pe).every(1.5));
                    }
                    let b = spawn_projectile(&mut fx.commands, &fx.vfx, Projectile {
                        src: pe, target: t, speed: 46.0, school: School::Nature, amount: amount * 0.15, crit: false, kind: DmgKind::Ranged,
                        aura: None, splash: 0.0, age: 0.0, arc: 0.0, start: hand, style: ProjStyle::Arrow,
                    });
                    fx.commands.entity(b).try_insert(magic::spells::Trail::of(Ab::SerpentSting, School::Nature, ProjStyle::Arrow, 0.5));
                }
                Ab::EntanglingRoots => {
                    if let Ok(mut a) = auras.get_mut(t) {
                        a.apply(Aura::new("roots", "Wurzelfalle", AuraKind::Root, d.duration, School::Nature, Glyph::Trap, false).from(pe));
                        a.apply(Aura::new("roots_dot", "Wurzelfalle", AuraKind::Dot(amount), d.duration, School::Nature, Glyph::Trap, false).from(pe));
                        a.apply(Aura::new("stun", "Umschlungen", AuraKind::Stun, 0.3, School::Nature, Glyph::Trap, false).from(pe));
                    }
                    magic::with(&mut fx.commands, move |m| m.thorn_snare(tpos));
                    magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Nature, 1.8, 0.5, d.duration).on_ground().style(magic::seal::style::RIPPLE).sides(7.0).colour(Vec3::new(0.5, 0.9, 0.25)).spin(-0.4), Transform::from_translation(tpos), None);
                    fx.sfx.write(Sfx::at("impact_nature", tpos));
                }
                _ => {
                    let school = if wild { School::Nature } else { School::Physical };
                    let arrow = spawn_projectile(&mut fx.commands, &fx.vfx, Projectile {
                        src: pe, target: t, speed: 50.0, school, amount, crit, kind: DmgKind::Ranged,
                        aura: None, splash: 0.0, age: 0.0, arc: 0.0, start: hand, style: ProjStyle::Arrow,
                    });
                    // (each shot flies its own way: the aimed and the killing one with a heavier line)
                    if !wild {
                        fx.commands.entity(arrow).try_insert(magic::spells::Trail::of(ab, school, ProjStyle::Arrow, if ab == Ab::QuickShot { 0.3 } else { 1.0 }));
                    } else if matches!(ab, Ab::AimedShot | Ab::KillShot) {
                        fx.commands.entity(arrow).try_insert(magic::spells::Trail::new(school, ProjStyle::Arrow, 1.0));
                    }
                    if wild {
                        for (e, _) in enemies_near(others, tpos, 10.0).into_iter().take(2) {
                            spawn_projectile(&mut fx.commands, &fx.vfx, Projectile {
                                src: pe, target: e, speed: 46.0, school: School::Nature, amount: amount * 0.5, crit: false, kind: DmgKind::Ranged,
                                aura: None, splash: 0.0, age: 0.0, arc: 1.0, start: hand + Vec3::Y * 0.3, style: ProjStyle::Arrow,
                            });
                        }
                    }
                    if ab == Ab::KillShot {
                        fx.hitstop.t = 0.06;
                        fx.shake.add(0.3);
                    }
                    if crit && talent_flag(c, TalentFlag::Efficiency) {
                        unit.res = (unit.res + 8.0).min(unit.max_res);
                    }
                }
            }
            let (dir, school) = ((tpos + Vec3::Y - hand).normalize_or(facing), if ab == Ab::SerpentSting || wild { School::Nature } else { School::Physical });
            magic::with(&mut fx.commands, move |m| {
                if school == School::Physical {
                    m.loose(ab, hand, dir);
                } else {
                    m.release(hand, dir, school);
                }
            });
            anim.trigger(Anim::Shoot);
            fx.sfx.write(Sfx::at("crossbow", pos));
        }
        Ab::MultiShot => {
            let Some(t) = target else { return false };
            let mut list = vec![t];
            for (e, _) in enemies_near(others, tpos, d.radius) {
                if e != t && list.len() < 5 {
                    list.push(e);
                }
            }
            for e in list {
                let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                let b = spawn_projectile(&mut fx.commands, &fx.vfx, Projectile {
                    src: pe, target: e, speed: 46.0, school: School::Physical, amount, crit, kind: DmgKind::Ranged,
                    aura: None, splash: 0.0, age: 0.0, arc: 0.5, start: hand + Vec3::new(fx.rng.range(-0.3, 0.3), fx.rng.range(0.0, 0.3), 0.0), style: ProjStyle::Arrow,
                });
                fx.commands.entity(b).try_insert(magic::spells::Trail::of(Ab::MultiShot, School::Physical, ProjStyle::Arrow, 0.5));
            }
            let dir = (tpos + Vec3::Y - hand).normalize_or(facing);
            magic::with(&mut fx.commands, move |m| m.loose(Ab::MultiShot, hand, dir));
            anim.trigger(Anim::Shoot);
            fx.sfx.write(Sfx::at("crossbow", pos));
        }
        Ab::Disengage => {
            let back = -facing;
            let to = pos + back * d.radius;
            mv.dash = Some(Dash { from: pos, to, t: 0.0, dur: 0.45, arc: 2.2 });
            if talent_flag(c, TalentFlag::TrapperLeap) {
                // (a snare left where they stood)
                let mut g = GroundEffect::new(pe, Faction::Player, pos, 3.0, 0.0, School::Nature);
                g.delay = 0.4;
                g.aura = Some(Aura::new("roots", "Fallenschlinge", AuraKind::Root, 3.0, School::Nature, Glyph::Trap, false).from(pe));
                g.vfx_scale = 0.5;
                fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
                magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Nature, 3.0, 0.2, 1.2).on_ground(), Transform::from_translation(pos), None);
            }
            magic::with(&mut fx.commands, move |m| m.disengage(pos, back));
            anim.trigger(Anim::Dodge);
            fx.sfx.write(Sfx::at("dodge", pos));
        }
        Ab::SpiritWolf => {
            for (e, p) in pets.iter() {
                if p.owner == pe {
                    fx.commands.entity(e).try_despawn();
                }
            }
            crate::combat::ai::spawn_spirit_wolf(&mut fx.commands, pe, pos + facing * 2.0, c, stats, pa, &mut fx.meshes, server);
            let at = pos + facing * 2.0;
            magic::with(&mut fx.commands, move |m| m.spirit_wolf_call(at));
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Nature, 2.0, 0.3, 1.6).on_ground().style(magic::seal::style::CLAW).colour(Vec3::new(0.8, 1.9, 1.3)).spin(0.5), Transform::from_translation(at), None);
            fx.sfx.write(Sfx::at("aggro_beast", pos));
        }
        Ab::Rejuvenation => {
            let per = base_amount(ab, stats, class) * 2.5 / d.duration;
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("rejuv", "Verjüngung", AuraKind::Hot(per), d.duration, School::Nature, Glyph::Leaf, true).from(pe));
            }
            for (e, p) in pets.iter() {
                if p.owner == pe {
                    if let Ok(mut a) = auras.get_mut(e) {
                        a.apply(Aura::new("rejuv", "Verjüngung", AuraKind::Hot(per * 0.6), d.duration, School::Nature, Glyph::Leaf, true).from(pe));
                    }
                }
            }
            magic::seal::spawn(&mut fx.commands, magic::seal::Seal::new(School::Nature, 2.0, 0.35, 1.8).on_ground().style(magic::seal::style::RIPPLE).sides(5.0).spin(0.6), Transform::from_xyz(0.0, 0.05, 0.0), Some(pe));
            magic::with(&mut fx.commands, move |m| m.rejuvenation(pos));
            anim.trigger(Anim::Raise);
            fx.sfx.write(Sfx::at("heal", pos));
        }
        // ------------------------------------------------------------ learned from talents
        Ab::MortalStrike => {
            let Some(t) = target else { return false };
            let (amount, crit) = melee_hit(fx, t, 1.0, 0.0);
            if let Ok(mut a) = auras.get_mut(t) {
                a.apply(Aura::new("mortal", "Tödliche Wunde", AuraKind::Dot(amount * d.coef2 / d.coef / d.duration), d.duration, School::Physical, Glyph::Drop, false).from(pe));
            }
            let (from, dir, at) = (pos + Vec3::Y * 1.2, (tpos - pos).with_y(0.0).normalize_or(facing), tpos + Vec3::Y);
            magic::with(&mut fx.commands, move |m| m.mortal_strike(from, dir, at, crit));
            fx.hitstop.t = if crit { 0.1 } else { 0.06 };
            fx.shake.add(0.45);
            anim.trigger(Anim::Attack2H);
            fx.sfx.write(Sfx::at("crit", tpos));
        }
        Ab::Bloodthirst => {
            let Some(t) = target else { return false };
            let (_, crit) = melee_hit(fx, t, 1.0, 0.0);
            fx.dmg.write(DamageMsg { src: Some(pe), dst: pe, amount: unit.max_hp * 0.05, school: School::Fire, kind: DmgKind::Heal, crit: false, quiet: false });
            let (from, dir, at) = (pos + Vec3::Y * 1.2, (tpos - pos).with_y(0.0).normalize_or(facing), tpos + Vec3::Y);
            magic::with(&mut fx.commands, move |m| m.bloodthirst(from, dir, at, pos + Vec3::Y * 1.1, crit));
            fx.hitstop.t = 0.05;
            anim.trigger(Anim::AttackB);
            fx.sfx.write(Sfx::at("hit_2", tpos));
        }
        Ab::ShieldSlam => {
            let Some(t) = target else { return false };
            melee_hit(fx, t, 1.0, 0.0);
            if let Ok(mut a) = auras.get_mut(t) {
                a.apply(Aura::new("stun", "Betäubt", AuraKind::Stun, d.duration, School::Physical, Glyph::Star, false).from(pe));
            }
            let (at, dir) = (tpos + Vec3::Y, (tpos - pos).with_y(0.0).normalize_or(facing));
            magic::with(&mut fx.commands, move |m| m.shield_slam(at, dir));
            fx.hitstop.t = 0.07;
            fx.shake.add(0.4);
            anim.trigger(Anim::Block);
            fx.sfx.write(Sfx::at("shield", tpos));
        }
        Ab::Pyroblast => {
            let Some(t) = target else { return false };
            let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
            let aura = Aura::new("pyro_burn", "Pyroschlag", AuraKind::Dot(base_amount(ab, stats, class) * d.coef2 / d.coef / d.duration), d.duration, School::Fire, Glyph::Flame, false).from(pe);
            let e = spawn_projectile(&mut fx.commands, &fx.vfx, Projectile {
                src: pe, target: t, speed: 17.0, school: School::Fire, amount, crit, kind: DmgKind::Direct,
                aura: Some(aura), splash: 3.0, age: 0.0, arc: 1.2, start: hand, style: ProjStyle::Orb,
            });
            fx.commands.entity(e).try_insert((magic::spells::Trail::of(Ab::Pyroblast, School::Fire, ProjStyle::Orb, 0.9), super::projectile::ImpactScale(2.0)));
            let dir = (tpos + Vec3::Y - hand).normalize_or(facing);
            magic::with(&mut fx.commands, move |m| m.pyro_release(hand, dir));
            fx.shake.add(0.2);
            anim.trigger(Anim::CastRelease);
            fx.sfx.write(Sfx::at("launch_fire", pos));
        }
        Ab::ConeOfCold => {
            for (e, p) in enemies_near(others, pos, d.radius) {
                let dir = flat(p - pos).normalize_or_zero();
                if dir.dot(flat(facing)) > 0.6 {
                    let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                    fx.dmg.write(DamageMsg::new(pe, e, amount, School::Frost, DmgKind::Direct, crit));
                    if let Ok(mut a) = auras.get_mut(e) {
                        a.apply(Aura::new("cone_slow", "Frostfächer", AuraKind::Slow(0.6), d.duration, School::Frost, Glyph::Snowflake, false).from(pe));
                    }
                }
            }
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.cone_of_cold(pos, facing, r));
            fx.shake.add(0.2);
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("frost_nova", pos));
        }
        Ab::ArcaneExplosion => {
            for (e, _) in enemies_near(others, pos, d.radius) {
                let (amount, crit) = dmg_roll(ab, stats, class, &mut fx.rng, 0.0);
                fx.dmg.write(DamageMsg::new(pe, e, amount, School::Arcane, DmgKind::Direct, crit));
            }
            let r = d.radius;
            magic::with(&mut fx.commands, move |m| m.arcane_explosion(pos, r));
            fx.shake.add(0.25);
            anim.trigger(Anim::CastLong);
            fx.sfx.write(Sfx::at("impact_arcane", pos));
        }
        Ab::PiercingShot => {
            let Some(t) = target else { return false };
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
                    fx.dmg.write(DamageMsg::new(pe, e, amount, School::Physical, DmgKind::Ranged, crit));
                }
            }
            let _ = t;
            let (from, to) = (hand, end + Vec3::Y * 1.2);
            magic::with(&mut fx.commands, move |m| m.piercing_sig(from, to));
            fx.hitstop.t = 0.05;
            fx.shake.add(0.25);
            anim.trigger(Anim::Shoot);
            fx.sfx.write(Sfx::at("crossbow", pos));
        }
        Ab::BestialWrath => {
            let buff = |a: &mut Auras| {
                a.apply(Aura::new("bestial", "Wilder Zorn", AuraKind::DamageDone(1.3), d.duration, School::Nature, Glyph::Paw, true));
                a.apply(Aura::new("bestial_haste", "Wilder Zorn", AuraKind::Haste(20.0), d.duration, School::Nature, Glyph::Paw, true));
            };
            if let Ok(mut a) = auras.get_mut(pe) {
                buff(&mut a);
            }
            let mut wolves = Vec::new();
            for (e, p) in pets.iter() {
                if p.owner == pe {
                    if let Ok(mut a) = auras.get_mut(e) {
                        buff(&mut a);
                    }
                    wolves.push(e);
                }
            }
            magic::with(&mut fx.commands, move |m| m.bestial_wrath(pos));
            fx.shake.add(0.35);
            anim.trigger(Anim::Cheer);
            fx.sfx.write(Sfx::at("aggro_beast", pos));
        }
        Ab::ExplosiveTrap => {
            let mut g = GroundEffect::new(pe, Faction::Player, ground, d.radius, base_amount(ab, stats, class), School::Fire);
            g.delay = 0.55;
            g.crit_chance = stats.crit / 100.0;
            g.aura = Some(Aura::new("trap_burn", "Sprengfalle", AuraKind::Dot(base_amount(ab, stats, class) * d.coef2 / d.coef / d.duration), d.duration, School::Fire, Glyph::Flame, false).from(pe));
            g.look = GroundLook::Trap;
            fx.commands.spawn((g, DespawnOnExit(AppState::Playing)));
            let (from, r) = (hand, d.radius);
            magic::with(&mut fx.commands, move |m| m.trap_throw(from, ground, r));
            anim.trigger(Anim::Shoot);
            fx.sfx.write(Sfx::at("dodge", pos));
        }
        Ab::WildStorm => {
            if let Ok(mut a) = auras.get_mut(pe) {
                a.apply(Aura::new("wild_storm", "Sturm der Wildnis", AuraKind::Haste(40.0), d.duration, School::Nature, Glyph::Crown, true));
            }
            magic::with(&mut fx.commands, move |m| m.wild_storm(pos, 6.0));
            vfx::ground_sigil(&mut fx.commands, &fx.vfx, pos, 4.0, School::Nature, 1.4);
            anim.trigger(Anim::Cheer);
            fx.sfx.write(Sfx::at("buff", pos));
        }
        // (the shaman's, druid's and necromancer's: answered above)
        _ => {}
    }
    true
}

/// Visual meteor falling onto a point over `dur` seconds.
pub fn spawn_meteor(commands: &mut Commands, vfx: &VfxAssets, at: Vec3, dur: f32) {
    let start = at + Vec3::new(-18.0, 36.0, -10.0);
    commands.spawn((
        Transform::from_translation(start),
        Visibility::default(),
        Meteor { from: start, to: at, t: 0.0, dur },
        DespawnOnExit(AppState::Playing),
    ));
    let _ = vfx;
}

#[derive(Component)]
pub struct Meteor {
    pub from: Vec3,
    pub to: Vec3,
    pub t: f32,
    pub dur: f32,
}

fn meteors(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Meteor, &mut Transform, Option<&magic::spells::Trail>)>, mut shake: ResMut<Shake>, mut hs: ResMut<HitStop>) {
    for (e, mut m, mut tf, trail) in &mut q {
        if trail.is_none() {
            commands.entity(e).try_insert(magic::spells::Trail::new(School::Fire, ProjStyle::Orb, 1.0));
        }
        m.t += time.delta_secs();
        let k = (m.t / m.dur).clamp(0.0, 1.0);
        tf.translation = m.from.lerp(m.to, k * k);
        if k >= 1.0 {
            let at = m.to;
            magic::with(&mut commands, move |fx| {
                fx.fire_burst(at + Vec3::Y * 0.3, 1.0);
                fx.meteor_crater(at);
            });
            shake.add(0.8);
            hs.t = 0.08;
            commands.entity(e).try_despawn();
        }
    }
}

/// The character of a hero: the first player's, or the second player's in a game for two.
pub fn character_of<'a>(second: bool, c: &'a Character, partner: Option<&'a crate::save::Partner>) -> Option<&'a Character> {
    if second {
        partner.map(|p| &p.0)
    } else {
        Some(c)
    }
}

/// The talents "Letztes Gefecht" and "Phönixherz": a reprieve from a killing blow, ready again after 3 minutes.
fn reprieve_tick(mut commands: Commands, time: Res<Time>, character: Res<Character>, partner: Option<Res<crate::save::Partner>>, mut q: Query<(Entity, Option<&mut super::Reprieve>, Has<PlayerTwo>), With<Caster>>) {
    for (e, r, second) in &mut q {
        let has = character_of(second, &character, partner.as_deref()).is_some_and(|c| talent_flag(c, TalentFlag::PhoenixHeart));
        match (has, r) {
            (true, Some(mut r)) => r.0 = (r.0 - time.delta_secs()).max(0.0),
            (true, None) => {
                commands.entity(e).try_insert(super::Reprieve(0.0));
            }
            (false, Some(_)) => {
                commands.entity(e).try_remove::<super::Reprieve>();
            }
            (false, None) => {}
        }
    }
}

/// While a spell is cast, it gathers at the hands (and Evocation draws the light of the air into the caster).
fn cast_fx(time: Res<Time>, q: Query<(&Transform, &Caster)>, mut m: ResMut<magic::MagicFx>) {
    let dt = time.delta_secs();
    for (tf, c) in &q {
        let Some(cast) = &c.casting else { continue };
        let d = def(cast.ab);
        let fwd = tf.rotation * Vec3::Z;
        let hand = tf.translation + Vec3::Y * 1.3 + fwd * 0.95;
        let k = cast.elapsed / cast.cast_time.max(0.01);
        match cast.ab {
            Ab::Evocation => m.evocation(tf.translation + Vec3::Y * 1.2, dt),
            ab => m.gather_sig(ab, d.school, hand, tf.translation, k, dt),
        }
    }
}

/// Evocation uses negative heals as mana restore; rage on damage taken; focus/rage misc.
fn resource_reactions(mut done: MessageReader<DamageDone>, mut q: Query<(Entity, &mut Unit, &Stats), With<Caster>>) {
    for d in done.read() {
        let Ok((_, mut u, stats)) = q.get_mut(d.dst) else { continue };
        if d.kind != DmgKind::Heal && u.res_kind == ResourceKind::Rage {
            // (Emberdawn 4.0: less from blows taken, so that Glut is earned by the basic skills, not by standing in a pack)
            let gain = (d.amount / u.max_hp.max(1.0) * 30.0).min(6.0) * stats.regen_mult;
            u.res = (u.res + gain).min(u.max_res);
        }
    }
}

/// What the hero's blows bring about besides their damage: Ember Wrath sets every melee blow's foe burning, Blood
/// Frenzy heals with every melee blow while enraged, Ignite sets a burning after every critical fire hit (whichever
/// spell or ground fire it was), and a foe dying of the serpent's venom passes it to the next (Contagion). (For each
/// hero by their own talents: in a game for two the second player's as well.)
#[allow(clippy::type_complexity)]
fn hit_reactions(
    mut done: MessageReader<DamageDone>,
    mut died: MessageReader<super::Died>,
    character: Res<Character>,
    partner: Option<Res<crate::save::Partner>>,
    heroes: Query<(Entity, &Unit, Has<PlayerTwo>), With<Caster>>,
    units: Query<(Entity, &GlobalTransform, &Unit), Without<Caster>>,
    mut auras: Query<&mut Auras>,
    mut dmg: MessageWriter<DamageMsg>,
) {
    struct H {
        pe: Entity,
        dead: bool,
        max_hp: f32,
        ignite: bool,
        frenzy: bool,
        contagion: bool,
        ember: bool,
        enraged: bool,
    }
    let list: Vec<H> = heroes
        .iter()
        .filter_map(|(pe, pu, second)| {
            let c = character_of(second, &character, partner.as_deref())?;
            let (ember, enraged) = auras.get(pe).map(|a| (a.has("ember_wrath"), a.has("enrage"))).unwrap_or((false, false));
            Some(H { pe, dead: pu.dead, max_hp: pu.max_hp, ignite: talent_flag(c, TalentFlag::Ignite), frenzy: talent_flag(c, TalentFlag::BloodFrenzy), contagion: talent_flag(c, TalentFlag::Contagion), ember, enraged })
        })
        .collect();
    for d in done.read() {
        let Some(h) = list.iter().find(|h| d.src == Some(h.pe)) else { continue };
        let pe = h.pe;
        if d.dst == pe || d.kind == DmgKind::Heal || d.amount <= 0.0 {
            continue;
        }
        if d.kind == DmgKind::Melee && h.ember {
            if let Ok(mut a) = auras.get_mut(d.dst) {
                a.apply(Aura::new("ember_burn", "Glutbrand", AuraKind::Dot(d.amount * 0.12), 4.0, School::Fire, Glyph::Flame, false).from(pe));
            }
        }
        if d.kind == DmgKind::Melee && h.frenzy && h.enraged && !h.dead {
            dmg.write(DamageMsg { src: Some(pe), dst: pe, amount: h.max_hp * 0.02, school: School::Fire, kind: DmgKind::Heal, crit: false, quiet: true });
        }
        if h.ignite && d.crit && d.school == School::Fire && d.kind != DmgKind::Periodic {
            if let Ok(mut a) = auras.get_mut(d.dst) {
                a.apply(Aura::new("ignite", "Entzünden", AuraKind::Dot(d.amount * 0.4 / 4.0), 4.0, School::Fire, Glyph::Flame, false).from(pe));
            }
        }
    }
    if !list.iter().any(|h| h.contagion) {
        for _ in died.read() {}
        return;
    }
    for x in died.read() {
        // (the dead still bear their auras this frame: they are cleared when the auras next tick)
        let Some(venom) = auras.get(x.entity).ok().and_then(|a| a.0.iter().find(|a| a.id == "serpent" && list.iter().any(|h| h.contagion && a.src == Some(h.pe))).cloned()) else { continue };
        let Ok((_, at, _)) = units.get(x.entity) else { continue };
        let at = at.translation();
        let next = units
            .iter()
            .filter(|(e, t, u)| *e != x.entity && u.faction == Faction::Hostile && !u.dead && t.translation().distance(at) <= 12.0)
            .min_by(|a, b| a.1.translation().distance(at).partial_cmp(&b.1.translation().distance(at)).unwrap())
            .map(|(e, ..)| e);
        if let Some(n) = next {
            if let Ok(mut a) = auras.get_mut(n) {
                let mut v = venom;
                v.remaining = v.duration;
                v.tick = 0.0;
                a.apply(v);
            }
        }
    }
}

fn evocation_mana(mut msgs: MessageReader<DamageMsg>, mut q: Query<&mut Unit, With<Caster>>) {
    for m in msgs.read() {
        if m.kind == DmgKind::Heal && m.amount < 0.0 {
            if let Ok(mut u) = q.get_mut(m.dst) {
                u.res = (u.res - m.amount).min(u.max_res);
            }
        }
    }
}

pub struct AbilitiesPlugin;

impl Plugin for AbilitiesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (targeting.run_if(in_world), player_cast.run_if(in_world), partner_targeting.run_if(in_world), partner_cast.run_if(in_world), meteors)
                .chain()
                .in_set(CombatSet::Act)
                .run_if(in_state(AppState::Playing).and_then(sim_running)),
        )
        .add_systems(
            Update,
            (resource_reactions, hit_reactions, evocation_mana, cast_fx, reprieve_tick)
                .in_set(CombatSet::React)
                .run_if(in_state(AppState::Playing).and_then(sim_running)),
        );
    }
}

#[cfg(test)]
mod auto_tests {
    use super::*;

    #[test]
    fn every_class_fights_on_between_spells() {
        let far = 20.0;
        let near = 1.5;
        assert_eq!(auto_way(Class::Warrior, Form::Own, near), AutoWay::Blade);
        assert_eq!(auto_way(Class::Ranger, Form::Own, far), AutoWay::Bow);
        // (the casters' staffs reach as far as a bow, close by as well)
        for d in [near, far] {
            assert_eq!(auto_way(Class::Mage, Form::Own, d), AutoWay::Bolt(School::Arcane));
            assert_eq!(auto_way(Class::Necromancer, Form::Own, d), AutoWay::Bolt(School::Shadow));
        }
        for c in [Class::Shaman, Class::Druid] {
            assert_eq!(auto_way(c, Form::Own, near), AutoWay::Blade);
            assert_eq!(auto_way(c, Form::Own, far), AutoWay::Bolt(School::Nature));
        }
        // (the bear and the wolf only bite and claw)
        assert_eq!(auto_way(Class::Druid, Form::Bear, far), AutoWay::Blade);
        assert_eq!(auto_way(Class::Druid, Form::Wolf, far), AutoWay::Blade);
        assert!(AUTO_BOLT_SHARE < 1.0 && AUTO_SHOT_RANGE > MELEE_RANGE);
    }

    #[test]
    fn a_staffs_bolt_is_a_fifth_of_a_spell() {
        // (a caster of the 20th level: the staff's bolt is about a fifth of Frostbolt's damage a second, whatever
        // staff is held, and never comes faster than the least, haste or none)
        let mut stats = Stats::default();
        stats.spell_base = 124.0;
        stats.weapon_min = 5.0;
        stats.weapon_max = 8.0;
        stats.weapon_speed = 2.8;
        let frostbolt = 1.35 * stats.spell_base / 1.8;
        let share = auto_dps(Class::Mage, &stats) / frostbolt;
        assert!((0.15..0.3).contains(&share), "share {share}");
        stats.haste = 60.0;
        assert!(auto_bolt_every(&stats) / (1.0 + stats.haste / 100.0) >= AUTO_BOLT_LEAST - 1e-4);
    }
}
