//! Player character: spawning, stats, movement (run/jump/dodge/mount), camera.

use crate::assets::Anim;
use crate::combat::abilities::Caster;
use crate::combat::{Auras, Faction, Player, PlayerTwo, Stats, Target, Unit};
use crate::data::abilities::Glyph;
use crate::data::enemies::Family;
use crate::data::items::Slot;
use crate::data::talents::{self, TalentEffect};
use crate::data::{Class, Rank, ResourceKind, School};
use crate::input::{Btn, Controls};
use crate::models::{self, AnimCtl, Look, ProcAssets, Punch};
use crate::save::Character;
use crate::settings::Settings;
use crate::states::{in_world, AppState, PlayState};
use crate::util::*;
use crate::vfx::Shake;
use crate::world::meshgen::*;
use crate::world::props::Colliders;
use crate::world::terrain::{ground_height, Terrain};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

pub const RUN_SPEED: f32 = 6.6;
pub const MOUNT_MULT: f32 = 1.75;
pub const GRAVITY: f32 = 24.0;

#[derive(Component, Default)]
pub struct Mover {
    pub vel_y: f32,
    pub grounded: bool,
    pub yaw: f32,
    pub dodge_t: f32,
    pub dodge_cd: f32,
    pub dodge_dir: Vec3,
    pub mounted: bool,
    pub mount_cast: f32,
    /// how much faster the steed under them goes (set as they mount)
    pub mount_mult: f32,
    pub moving: bool,
    pub last_safe: Vec3,
    /// forced movement (leaps, charges, blink) – handled by abilities
    pub dash: Option<Dash>,
}

#[derive(Clone, Copy)]
pub struct Dash {
    pub from: Vec3,
    pub to: Vec3,
    pub t: f32,
    pub dur: f32,
    pub arc: f32,
}

#[derive(Component, Default)]
pub struct Knockback(pub Vec3);

#[derive(Component)]
pub struct MountVisual;

/// The steed's own animation: its clip player, and which clip it runs.
#[derive(Component, Default)]
pub struct Steed {
    player: Option<Entity>,
    current: Option<crate::assets::Anim>,
    /// which of the stable's beasts it is
    kind: &'static str,
}

/// The slant the camera looks down at the hero from (radians below the horizon, as `GameCamera::pitch`).
pub const ISO_PITCH: f32 = -0.94;
/// Which way it looks from by default: from the south-east, across the grid of the halls.
pub const ISO_YAW: f32 = std::f32::consts::FRAC_PI_4;
/// Its field of view (degrees).
pub const ISO_FOV: f32 = 48.0;

#[derive(Component, Clone)]
pub struct GameCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub target_dist: f32,
    pub idle_look: f32,
    pub fov_kick: f32,
    /// how far back the camera really stands (eased toward `dist`, pulled in by crowns)
    pub held: f32,
    /// the height it looks at (eased, so that it does not bob over every bump of the ground)
    pub focus_y: Option<f32>,
    /// how far the ground behind lifts it (eased, so that it glides over the hills behind rather than bumping)
    pub lift: f32,
}

/// The second player's camera in a game for two (see `partner`): as the first player's, on the right half of the
/// screen (it also carries `coop::CoopCam`, which the split screen and the rest of the world know).
#[derive(Component)]
pub struct PartnerCamera(pub GameCamera);

/// Compute derived stats for the player from level, class, gear, talents and auras.
pub fn compute_stats(c: &Character, auras: &Auras) -> (Stats, f32, f32) {
    let l = c.level as f32;
    let (mut str_, mut agi, mut int, mut sta) = match c.class {
        Class::Warrior => (12.0 + 2.2 * (l - 1.0), 8.0 + 1.0 * (l - 1.0), 5.0 + 0.5 * (l - 1.0), 12.0 + 2.0 * (l - 1.0)),
        Class::Mage => (5.0 + 0.5 * (l - 1.0), 6.0 + 0.7 * (l - 1.0), 13.0 + 2.4 * (l - 1.0), 9.0 + 1.5 * (l - 1.0)),
        Class::Ranger => (7.0 + 0.8 * (l - 1.0), 13.0 + 2.3 * (l - 1.0), 7.0 + 0.8 * (l - 1.0), 10.0 + 1.8 * (l - 1.0)),
        // (the shaman sturdier, the druid more agile, the necromancer frail but sharp)
        Class::Shaman => (9.0 + 1.0 * (l - 1.0), 7.0 + 0.7 * (l - 1.0), 12.0 + 2.2 * (l - 1.0), 11.0 + 1.8 * (l - 1.0)),
        Class::Druid => (8.0 + 1.0 * (l - 1.0), 10.0 + 1.4 * (l - 1.0), 12.0 + 2.1 * (l - 1.0), 10.0 + 1.7 * (l - 1.0)),
        Class::Necromancer => (5.0 + 0.5 * (l - 1.0), 6.0 + 0.7 * (l - 1.0), 13.0 + 2.4 * (l - 1.0), 9.5 + 1.6 * (l - 1.0)),
    };
    let mut gear = crate::data::items::StatBlock::default();
    let mut weapon = (3.0, 5.0, 2.4);
    for (i, it) in c.equipment.iter().enumerate() {
        if let Some(it) = it {
            gear.add(&it.stats);
            if Slot::ALL[i] == Slot::MainHand {
                if let Some(w) = &it.weapon {
                    weapon = (w.min, w.max, w.speed);
                }
            }
        }
    }
    str_ += gear.str as f32;
    agi += gear.agi as f32;
    int += gear.int as f32;
    sta += gear.sta as f32;
    if auras.has("well_fed") {
        sta *= 1.05;
    }
    let mut s = Stats::default();
    // (the druid's bear is the sturdier for its shape: a fifth more life, besides the blows it shrugs off)
    let mut hp_mult = if auras.has(crate::combat::classes::BEAR) { 1.2 } else { 1.0 };
    let mut crit = 5.0 + gear.crit + auras.crit();
    let mut haste = gear.haste + auras.haste();
    let mut taken = auras.taken_mult();
    let mut speed = 1.0;
    let mut regen = 1.0;
    // (the class's trees and the specialisation's)
    for t in talents::hero_talents(c.class) {
        let r = c.talent_rank(t.id) as f32;
        if r <= 0.0 {
            continue;
        }
        match t.effect {
            TalentEffect::SchoolDamage(sc, v) => s.school_mult[crate::combat::school_index(sc)] += v * r / 100.0,
            TalentEffect::AllDamage(v) => s.dmg_mult += v * r / 100.0,
            TalentEffect::Crit(v) => crit += v * r,
            TalentEffect::Haste(v) => haste += v * r,
            TalentEffect::Health(v) => hp_mult += v * r / 100.0,
            TalentEffect::Regen(v) => regen += v * r / 100.0,
            TalentEffect::Armor(v) => taken *= 1.0 - v * r / 100.0,
            TalentEffect::Speed(v) => speed += v * r / 100.0,
            TalentEffect::AbilityDamage(ab, v) => s.ab_bonus.push((ab, v * r / 100.0)),
            TalentEffect::Refund(ab, v) => s.ab_use.push((ab, [v * r / 100.0, 0.0, 0.0])),
            TalentEffect::Gain(ab, v) => s.ab_use.push((ab, [0.0, v * r / 100.0, 0.0])),
            TalentEffect::Mend(ab, v) => s.ab_use.push((ab, [0.0, 0.0, v * r / 100.0])),
            // (Emberdawn 3.2: a skill's ranks past the first)
            TalentEffect::Grants(ab) if r > 1.0 => s.ab_bonus.push((ab, crate::data::skilltree::RANK_DMG * (r - 1.0))),
            _ => {}
        }
    }
    // (Emberdawn 2.0: the runes laid on skills)
    for (ab, r) in &c.runes {
        s.ab_bonus.push((*ab, r.dmg_bonus()));
    }
    // (the Glutstufen beyond the highest level)
    let pg = crate::progression::paragon_bonus(c.paragon);
    s.dmg_mult += pg;
    hp_mult += pg;
    match c.class {
        Class::Warrior => {
            s.power = str_ * 2.0 + l * 2.0;
            crit += str_ * 0.015;
        }
        Class::Ranger => {
            s.power = agi * 2.0 + l * 2.0;
            crit += agi * 0.03;
        }
        Class::Mage | Class::Shaman | Class::Druid | Class::Necromancer => {
            s.power = int * 1.6 + l * 1.5;
            crit += int * 0.02;
        }
    }
    s.crit = crit;
    s.haste = haste;
    s.armor = gear.armor as f32 + agi * 0.5;
    s.dmg_mult *= auras.dmg_mult();
    s.taken_mult = taken;
    s.speed_mult = speed * auras.speed_mult();
    s.weapon_min = weapon.0;
    s.weapon_max = weapon.1;
    s.weapon_speed = weapon.2;
    s.spell_base = 8.0 + 3.2 * l + s.power * 0.55;
    s.regen_mult = regen;
    // (Emberdawn: the rolled properties of the gear)
    s.crit_dmg = gear.crit_dmg;
    s.life_hit = gear.life_hit as f32;
    s.regen_flat = gear.regen as f32;
    s.elite_dmg = gear.elite_dmg;
    s.dmg_mult += gear.all_dmg / 100.0;
    s.speed_mult *= 1.0 + gear.speed.min(40.0) / 100.0;
    // (the Glutkräfte of the legendary pieces worn)
    s.powers = c.equipment.iter().flatten().filter_map(|it| it.glut).fold(0, |a, p| a | p.bit());
    if crate::data::powers::has(s.powers, crate::data::powers::Power::AshWalker) {
        s.speed_mult *= 1.15;
    }
    let max_hp = (40.0 + l * 12.0 + sta * 6.0) * hp_mult;
    let max_res = match c.class.resource() {
        ResourceKind::Mana => 60.0 + l * 15.0 + int * 8.0,
        _ => 100.0,
    };
    (s, max_hp, max_res)
}

/// Which optional model parts to show for the player's equipment.
pub fn player_look(c: &Character) -> Vec<String> {
    let mut show = Vec::new();
    let has = |s: Slot| c.equipped(s).is_some();
    match c.class {
        Class::Warrior => {
            if has(Slot::MainHand) {
                let rare = c.equipped(Slot::MainHand).map(|i| i.rarity >= crate::data::Rarity::Rare).unwrap_or(false);
                show.push(if rare { "2H_Sword" } else { "1H_Sword" }.to_string());
            }
            if has(Slot::OffHand) {
                let r = c.equipped(Slot::OffHand).map(|i| i.rarity).unwrap_or(crate::data::Rarity::Common);
                show.push(match r {
                    crate::data::Rarity::Epic | crate::data::Rarity::Legendary => "Spike_Shield",
                    crate::data::Rarity::Rare => "Badge_Shield",
                    _ => "Round_Shield",
                }
                .to_string());
            }
            if has(Slot::Head) {
                show.push("Knight_Helmet".into());
            }
        }
        Class::Mage => {
            if has(Slot::MainHand) {
                show.push("2H_Staff".into());
            }
            if has(Slot::OffHand) {
                show.push("Spellbook".into());
            }
            if has(Slot::Head) {
                show.push("Mage_Hat".into());
            }
        }
        Class::Ranger => {
            if has(Slot::MainHand) {
                show.push("2H_Crossbow".into());
            }
            if has(Slot::OffHand) {
                show.push("Knife".into());
            }
        }
        Class::Shaman | Class::Druid | Class::Necromancer => {
            if has(Slot::MainHand) {
                show.push("2H_Staff".into());
            }
        }
    }
    show
}

#[derive(Message)]
pub struct RefreshPlayerLook;

pub fn spawn_player(
    mut commands: Commands,
    character: Res<Character>,
    server: Res<AssetServer>,
    pa: Res<ProcAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    terrain: Res<Terrain>,
) {
    let c = &*character;
    let pos = Vec3::new(c.pos[0], ground_height(&terrain, c.pos[0], c.pos[2]), c.pos[2]);
    let e = spawn_hero(&mut commands, c, pos, Faction::Player, &server, &pa, &mut meshes);
    commands.entity(e).try_insert(Player);
    // camera
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection { fov: ISO_FOV.to_radians(), far: 6000.0, ..default() }),
        bevy::core_pipeline::tonemapping::Tonemapping::None,
        Transform::from_translation(pos + Vec3::new(0.0, 5.0, 9.0)).looking_at(pos, Vec3::Y),
        GameCamera::behind(c.yaw),
        DistanceFog {
            color: Color::srgb(0.56, 0.74, 0.96),
            falloff: FogFalloff::Exponential { density: 0.0036 },
            ..default()
        },
        DespawnOnExit(AppState::Playing),
    ));
}

/// A hero as the character makes them (their class, look, gear and weapons), standing at `pos`: the first player's
/// (`Player` is added by the caller) or the second's in a game for two (see `partner`).
pub fn spawn_hero(commands: &mut Commands, c: &Character, pos: Vec3, faction: Faction, server: &AssetServer, pa: &ProcAssets, meshes: &mut Assets<Mesh>) -> Entity {
    let (stats, max_hp, max_res) = compute_stats(c, &Auras::default());
    let res_kind = c.class.resource();
    let res = match res_kind {
        ResourceKind::Mana => max_res,
        ResourceKind::Focus => max_res,
        _ => 0.0,
    };
    let e = commands
        .spawn((
            Unit {
                name: c.name.clone(),
                level: c.level,
                faction,
                hp: max_hp * c.hp_frac.clamp(0.2, 1.0),
                max_hp,
                res,
                max_res,
                res_kind,
                rank: Rank::Normal,
                family: Family::Humanoid,
                dead: false,
                radius: 0.55,
                height: 2.0,
                combat_timer: 99.0,
                recent_damage: 0.0,
            },
            stats,
            Auras::default(),
            Target::default(),
            Caster::default(),
            AnimCtl { rate: 1.0, ..default() },
            Mover { yaw: c.yaw, grounded: true, last_safe: pos, ..default() },
            Knockback::default(),
            Punch::default(),
            Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(c.yaw)),
            Visibility::default(),
            DespawnOnExit(AppState::Playing),
        ))
        .id();
    models::spawn_visual(commands, server, e, crate::gear::hero_model(c), 1.0, crate::gear::hero_look(c, meshes), pa, meshes);
    e
}

impl GameCamera {
    /// A camera behind a hero facing `yaw`.
    pub fn behind(yaw: f32) -> Self {
        let _ = yaw;
        GameCamera { yaw: ISO_YAW, pitch: ISO_PITCH, dist: 18.0, target_dist: 18.0, idle_look: 0.0, fov_kick: 0.0, held: 18.0, focus_y: None, lift: 0.0 }
    }
}

/// The figure a hero is drawn as: a druid's or shaman's shape (`classes::shape_of`), else their own in their gear.
#[allow(clippy::too_many_arguments)]
pub fn dress_hero(
    commands: &mut Commands,
    pe: Entity,
    children: Option<&Children>,
    character: &Character,
    shape: Option<(crate::data::CharModel, bool)>,
    visuals: &Query<Entity, With<models::VisualRoot>>,
    shadows: &Query<Entity, With<models::BlobShadow>>,
    server: &AssetServer,
    pa: &ProcAssets,
    meshes: &mut Assets<Mesh>,
) {
    for c in children.into_iter().flat_map(|c| c.iter()) {
        if visuals.get(c).is_ok() || shadows.get(c).is_ok() {
            commands.entity(c).try_despawn();
        }
    }
    // (the druid in the bear's or the wolf's shape, the shaman as a ghost wolf: that figure instead of their own)
    if let Some((model, ghost)) = shape {
        let look = Look {
            show: vec![],
            tint: Some(if ghost { Color::srgb(0.55, 0.9, 1.0) } else if model == crate::data::CharModel::Bear { Color::srgb(0.62, 0.45, 0.3) } else { Color::srgb(0.75, 0.7, 0.62) }),
            glow: if ghost { Some(LinearRgba::rgb(0.3, 0.9, 1.4)) } else { None },
            ghost,
            skin: 0,
            gear: None,
        };
        models::spawn_visual(commands, server, pe, model, if model == crate::data::CharModel::Bear { 1.0 } else { 1.15 }, look, pa, meshes);
        return;
    }
    models::spawn_visual(commands, server, pe, crate::gear::hero_model(character), character.appearance().scale(), crate::gear::hero_look(character, meshes), pa, meshes);
}

/// Re-spawn the visual when equipment changes (weapons/hats).
fn refresh_look(
    mut commands: Commands,
    mut ev: MessageReader<RefreshPlayerLook>,
    character: Res<Character>,
    player: Single<(Entity, &Children), With<Player>>,
    visuals: Query<Entity, With<models::VisualRoot>>,
    server: Res<AssetServer>,
    pa: Res<ProcAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    shadows: Query<Entity, With<models::BlobShadow>>,
    shape: Res<crate::combat::classes::Shape>,
) {
    if ev.read().count() == 0 {
        return;
    }
    let (pe, children) = *player;
    let crate::combat::classes::Shape(model, ghost) = *shape;
    dress_hero(&mut commands, pe, Some(children), &character, model.map(|m| (m, ghost)), &visuals, &shadows, &server, &pa, &mut meshes);
}

/// Both heroes' stats from their characters (the second player's from `save::Partner`).
pub(crate) fn update_player_stats(character: Res<Character>, partner: Option<Res<crate::save::Partner>>, mut q: Query<(&mut Unit, &mut Stats, &Auras, Has<PlayerTwo>), With<Caster>>) {
    for (mut u, mut s, auras, second) in &mut q {
        let Some(character) = crate::combat::abilities::character_of(second, &character, partner.as_deref()) else { continue };
        let arcane_power = crate::combat::abilities::talent_flag(character, talents::TalentFlag::ArcanePower);
        let (mut ns, max_hp, max_res) = compute_stats(character, auras);
        // (the talent Arcane Power: a tenth more damage while the mana is above four fifths; the mana now is the
        // unit's, which the stats alone do not know)
        if arcane_power && u.res_kind == ResourceKind::Mana && u.res > u.max_res * 0.8 {
            ns.dmg_mult *= 1.1;
        }
        *s = ns;
        if (u.max_hp - max_hp).abs() > 0.01 {
            let frac = u.hp_frac();
            u.max_hp = max_hp;
            if !u.dead {
                u.hp = max_hp * frac;
            }
        }
        if u.res_kind == ResourceKind::Mana && (u.max_res - max_res).abs() > 0.01 {
            let frac = u.res / u.max_res.max(1.0);
            u.max_res = max_res;
            u.res = max_res * frac;
        }
        u.level = character.level;
    }
}

/// Health/resource regeneration (fast out of combat – respect the player's time).
fn regen(time: Res<Time>, mut q: Query<(&mut Unit, &Stats), With<Caster>>) {
    let dt = time.delta_secs();
    for (mut u, s) in &mut q {
        if u.dead {
            continue;
        }
        let ooc = !u.in_combat();
        let hp_rate = if ooc { 0.06 } else { 0.004 };
        u.hp = (u.hp + (u.max_hp * hp_rate + s.regen_flat) * dt).min(u.max_hp);
        match u.res_kind {
            ResourceKind::Mana => {
                // (Emberdawn: more in a fight, for the brisker casting)
                let r = if ooc { 0.07 } else { 0.03 } * s.regen_mult;
                u.res = (u.res + u.max_res * r * dt).min(u.max_res);
            }
            ResourceKind::Focus => {
                u.res = (u.res + 15.0 * s.regen_mult * (1.0 + s.haste / 100.0) * dt).min(u.max_res);
            }
            ResourceKind::Rage => {
                if ooc {
                    u.res = (u.res - 8.0 * dt).max(0.0);
                }
            }
            _ => {}
        }
    }
}

/// Forward and right on the ground for a camera turned to `yaw`.
pub fn camera_basis(yaw: f32) -> (Vec3, Vec3) {
    let fwd = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
    let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
    (fwd, right)
}

#[allow(clippy::too_many_arguments)]
fn move_player(
    time: Res<Time>,
    mut controls: ResMut<Controls>,
    terrain: Res<Terrain>,
    colliders: Option<Res<Colliders>>,
    mut q: Query<(&mut Transform, &mut Mover, &mut Unit, &Stats, &Auras, &mut AnimCtl, &mut Knockback, &mut Caster), With<Player>>,
    cam: Query<&GameCamera>,
    character: Res<Character>,
    mut shake: ResMut<Shake>,
    mut sfx: MessageWriter<crate::audio::Sfx>,
) {
    let dt = time.delta_secs();
    let Ok(cam) = cam.single() else { return };
    let Ok((mut tf, mut mv, mut unit, stats, auras, mut anim, mut knock, mut caster)) = q.single_mut() else { return };
    let body = Body { tf: &mut tf, mv: &mut mv, unit: &mut unit, stats, auras, anim: &mut anim, knock: &mut knock, caster: &mut caster };
    move_hero(dt, &mut controls, cam.yaw, &terrain, colliders.as_deref(), body, Some(&mut shake), &mut sfx);
    unit.level = character.level;
}

/// A hero's body, for `move_hero`.
pub struct Body<'a> {
    pub tf: &'a mut Transform,
    pub mv: &'a mut Mover,
    pub unit: &'a mut Unit,
    pub stats: &'a Stats,
    pub auras: &'a Auras,
    pub anim: &'a mut AnimCtl,
    pub knock: &'a mut Knockback,
    pub caster: &'a mut Caster,
}

/// A hero's run, dodge (LB), jump (A), forced movement and facing for the frame, from a pad's stick and buttons
/// turned by their camera (`cam_yaw`); the first player's and, in a game for two, the second's.
#[allow(clippy::too_many_arguments)]
pub fn move_hero(dt: f32, controls: &mut Controls, cam_yaw: f32, terrain: &Terrain, colliders: Option<&Colliders>, body: Body, mut shake: Option<&mut Shake>, sfx: &mut MessageWriter<crate::audio::Sfx>) {
    let Body { tf, mv, unit, stats, auras, anim, knock, caster } = body;
    if unit.dead {
        anim.speed = 0.0;
        return;
    }
    mv.dodge_cd = (mv.dodge_cd - dt).max(0.0);
    let rooted = auras.rooted();
    let (fwd, right) = camera_basis(cam_yaw);
    let input = controls.move_axis;
    let mut wish = fwd * input.y + right * input.x;
    if wish.length() > 1.0 {
        wish = wish.normalize();
    }
    let mut pos = tf.translation;

    // forced movement (charge / leap / blink / disengage)
    if let Some(mut d) = mv.dash {
        d.t += dt;
        let mut t = (d.t / d.dur).clamp(0.0, 1.0);
        let mut p = d.from.lerp(d.to, ease_out_cubic(t));
        // (a blink, a leap back or a charge ends at a dungeon's wall or the water's edge rather than passing through
        // it: the way from here to where the dash would put the hero this frame is walked in short steps, as a slow
        // frame may carry them metres at once)
        let here = Vec2::new(tf.translation.x, tf.translation.z);
        let want = Vec2::new(p.x, p.z);
        let steps = (here.distance(want) / 0.4).ceil().max(1.0) as i32;
        if let Some(i) = (1..=steps).find(|i| !crate::world::walkable_at(&terrain, here.lerp(want, *i as f32 / steps as f32))) {
            let stop = here.lerp(want, (i - 1) as f32 / steps as f32);
            p.x = stop.x;
            p.z = stop.y;
            t = 1.0;
        }
        if t >= 1.0 {
            if let Some(col) = colliders {
                let r = col.resolve(Vec2::new(p.x, p.z), unit.radius);
                if crate::world::walkable_at(&terrain, r) {
                    p.x = r.x;
                    p.z = r.y;
                }
            }
        }
        let g = ground_height(&terrain, p.x, p.z);
        p.y = g + (t * std::f32::consts::PI).sin() * d.arc;
        tf.translation = p;
        if t >= 1.0 {
            mv.dash = None;
            tf.translation.y = g;
            if d.arc > 2.0 {
                if let Some(s) = shake.as_deref_mut() {
                    s.add(0.35);
                }
                sfx.write(crate::audio::Sfx::at("land", p));
            }
        } else {
            mv.dash = Some(d);
        }
        anim.speed = 8.0;
        return;
    }

    // dodge roll
    if controls.just_pressed(Btn::LB) && mv.dodge_cd <= 0.0 && !rooted && mv.grounded && !mv.mounted {
        controls.consume(Btn::LB);
        let dir = if wish.length() > 0.2 { wish.normalize() } else { -Vec3::new(mv.yaw.sin(), 0.0, mv.yaw.cos()) };
        mv.dodge_dir = dir;
        mv.dodge_t = 0.38;
        mv.dodge_cd = 3.5;
        caster.interrupt();
        anim.trigger(Anim::Dodge);
        sfx.write(crate::audio::Sfx::at("dodge", pos));
        if dir.dot(Vec3::new(mv.yaw.sin(), 0.0, mv.yaw.cos())) > -0.3 {
            mv.yaw = dir.x.atan2(dir.z);
        }
    }
    let mut speed = RUN_SPEED * stats.speed_mult;
    if mv.mounted {
        speed *= if mv.mount_mult > 1.0 { mv.mount_mult } else { MOUNT_MULT };
    }
    let mut vel = Vec3::ZERO;
    if mv.dodge_t > 0.0 {
        mv.dodge_t -= dt;
        vel = mv.dodge_dir * 15.0;
    } else if !rooted {
        vel = wish * speed;
        // casting with a cast time stops when moving (handled in abilities), channel slows
        if caster.casting.as_ref().is_some_and(|c| c.move_slow) {
            vel *= 0.6;
        }
    }
    if knock.0.length_squared() > 0.01 {
        vel += knock.0;
        knock.0 *= (1.0 - 6.0 * dt).max(0.0);
    }
    mv.moving = vel.length() > 0.5;
    if wish.length() > 0.1 && caster.casting.as_ref().is_some_and(|c| c.cast_time > 0.0 && !c.move_slow) && mv.dodge_t <= 0.0 {
        caster.interrupt();
    }
    if mv.moving && mv.mount_cast > 0.0 {
        mv.mount_cast = 0.0;
    }

    // jump / interact handled elsewhere first (A is contextual)
    if controls.just_pressed(Btn::A) && mv.grounded && !rooted {
        controls.consume(Btn::A);
        mv.vel_y = 8.0;
        mv.grounded = false;
        anim.trigger(Anim::Jump);
        sfx.write(crate::audio::Sfx::at("jump", pos));
    }

    let new_xz = Vec2::new(pos.x + vel.x * dt, pos.z + vel.z * dt);
    let mut np = new_xz;
    if let Some(col) = colliders {
        np = col.resolve(np, unit.radius);
    }
    let walk_ok = crate::world::walkable_at(&terrain, np);
    if walk_ok {
        pos.x = np.x;
        pos.z = np.y;
    } else if terrain.walkable(np.x, pos.z) && np.x <= 1200.0 {
        pos.x = np.x;
    } else if terrain.walkable(pos.x, np.y) && np.x <= 1200.0 {
        pos.z = np.y;
    }
    let ground = ground_height(&terrain, pos.x, pos.z);
    mv.vel_y -= GRAVITY * dt;
    pos.y += mv.vel_y * dt;
    if pos.y <= ground {
        if !mv.grounded && mv.vel_y < -9.0 {
            sfx.write(crate::audio::Sfx::at("land", pos));
        }
        pos.y = ground;
        mv.vel_y = 0.0;
        mv.grounded = true;
    } else if pos.y > ground + 0.3 {
        mv.grounded = false;
    }
    tf.translation = pos;
    if mv.grounded {
        mv.last_safe = pos;
    }

    // facing: toward the target while casting (or while not going anywhere, just after a blow), else where they go
    let moving_on = wish.length() > 0.15;
    let face_dir = if mv.dodge_t > 0.0 {
        None
    } else if let Some(f) = caster.face.filter(|_| caster.casting.is_some() || !moving_on) {
        Some(f)
    } else if moving_on {
        Some(wish)
    } else {
        None
    };
    if let Some(d) = face_dir {
        let target_yaw = d.x.atan2(d.z);
        let diff = wrap_angle(target_yaw - mv.yaw);
        mv.yaw += diff * (12.0 * dt).min(1.0);
    }
    tf.rotation = Quat::from_rotation_y(mv.yaw);
    anim.speed = if mv.dodge_t > 0.0 { 0.0 } else { Vec2::new(vel.x, vel.z).length() };
    anim.in_combat = unit.in_combat();
    anim.rate = 1.0 + stats.haste / 100.0;
}

pub fn update_camera(
    clock: Res<crate::pacing::FrameClock>,
    vtime: Res<Time>,
    controls: Res<Controls>,
    settings: Res<Settings>,
    mut cams: Query<(&mut GameCamera, &mut Transform, &mut Projection), Without<Player>>,
    player: Query<(&Transform, &Mover), With<Player>>,
    terrain: Res<Terrain>,
    mut shake: ResMut<Shake>,
    state: Res<State<PlayState>>,
    crowns: Option<Res<crate::world::props::Crowns>>,
) {
    // (the paced time, in even steps as the hero's, but running on through a pause or a heavy blow's slowing)
    let dt = clock.dt.min(0.05);
    let Ok((ptf, mv)) = player.single() else { return };
    let Ok((mut cam, mut tf, mut proj)) = cams.single_mut() else { return };
    let interactive = matches!(state.get(), PlayState::World | PlayState::Dead);
    let look = if interactive { controls.look_axis } else { Vec2::ZERO };
    let recenter = interactive && controls.just_pressed(Btn::R3);
    rig_camera(dt, look, recenter, controls.zoom, interactive, &settings, &mut cam, &mut tf, &mut proj, ptf, mv, &terrain, crowns.as_deref());
    // shake (rotational, summed sines)
    let tr = shake.trauma * settings.screen_shake;
    if tr > 0.001 {
        let t = vtime.elapsed_secs();
        let a = tr * tr;
        let pitch = (t * 37.0).sin() * 0.03 * a + (t * 61.0).sin() * 0.01 * a;
        let yaw = (t * 43.0).cos() * 0.03 * a;
        let roll = (t * 29.0).sin() * 0.018 * a;
        tf.rotate_local(Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll));
    }
    shake.trauma = (shake.trauma - 2.2 * dt).max(0.0);
}

/// A hero's camera for the frame: fixed in its slant (the right stick no longer turns it), R3 to change how far back it
/// stands, held over their shoulder, kept out of tree crowns, dungeon walls and the ground.
#[allow(clippy::too_many_arguments)]
pub fn rig_camera(
    dt: f32,
    look: Vec2,
    recenter: bool,
    zoom: f32,
    interactive: bool,
    settings: &Settings,
    cam: &mut GameCamera,
    tf: &mut Transform,
    proj: &mut Projection,
    ptf: &Transform,
    mv: &Mover,
    terrain: &Terrain,
    crowns: Option<&crate::world::props::Crowns>,
) {
    // Emberdawn: the camera of an action RPG of the old kind. It hangs high over the hero at a fixed slant and looks
    // down at them from the south-east, in the open land as in the halls underground (3.1: it no longer turns with
    // the right stick; one view of the world everywhere, so that north is always up-right and the map reads the same).
    let _ = (settings.invert_y, settings.camera_sensitivity, look);
    let underground = ptf.translation.x > 1200.0;
    cam.idle_look += dt;
    let diff = wrap_angle(ISO_YAW - cam.yaw);
    cam.yaw += diff * (5.0 * dt).min(1.0);
    cam.pitch += (ISO_PITCH - cam.pitch) * (6.0 * dt).min(1.0);
    if recenter {
        cam.yaw = ISO_YAW;
        cam.target_dist = match cam.target_dist as i32 {
            0..=14 => 18.0,
            15..=19 => 23.0,
            _ => 14.0,
        };
    }
    if zoom.abs() > 0.0 {
        cam.target_dist = (cam.target_dist + zoom * 1.2).clamp(11.0, 27.0);
    }
    let _ = (mv.moving, interactive, settings.camera_auto_follow);
    cam.dist += (cam.target_dist - cam.dist) * (6.0 * dt).min(1.0);
    // (the height it looks at is eased a little, so that it does not bob over every bump; a leap or a fall is
    // followed at once)
    let fy = ptf.translation.y + if mv.mounted { 1.6 } else { 0.9 };
    let y = match cam.focus_y {
        Some(y) if (y - fy).abs() < 3.0 => y + (fy - y) * (1.0 - (-14.0 * dt).exp()),
        _ => fy,
    };
    cam.focus_y = Some(y);
    let focus = Vec3::new(ptf.translation.x, y, ptf.translation.z);
    let off = Vec3::new(cam.yaw.sin() * cam.pitch.cos(), -cam.pitch.sin(), cam.yaw.cos() * cam.pitch.cos());
    // pull the camera in before something solid (a house; tree crowns are drawn away about the line of sight)
    let mut dist = cam.dist;
    if let Some(cr) = crowns.filter(|_| !underground) {
        let mut d = 3.0;
        while d < dist {
            if cr.hit(focus + off * d) {
                d = (d - 1.0).max(3.0);
                break;
            }
            d += 0.5;
        }
        dist = dist.min(d);
    }
    // The camera is held rigidly to the hero: only how far back it stands is eased (pulled in quickly before a crown,
    // let out slowly after it). A camera that trailed after them by a distance that changed with every uneven frame
    // made the whole world shiver about the hero as they ran.
    let k = if dist < cam.held { 30.0 } else { 6.0 };
    cam.held += (dist - cam.held) * (1.0 - (-k * dt).exp());
    let mut desired = focus + off * cam.held;
    let need = (ground_height(terrain, desired.x, desired.z) + 0.6 - desired.y).max(0.0);
    let k = if need > cam.lift { 20.0 } else { 4.0 };
    cam.lift += (need - cam.lift) * (1.0 - (-k * dt).exp());
    // (never more than a little under where it must be: never in the ground)
    desired.y += cam.lift.max(need - 0.4);
    tf.translation = desired;
    tf.look_at(focus, Vec3::Y);
    // dodge FOV kick
    if mv.dodge_t > 0.2 || mv.dash.is_some() {
        cam.fov_kick = 9f32.to_radians();
    }
    cam.fov_kick *= (1.0 - 4.0 * dt).max(0.0);
    if let Projection::Perspective(p) = proj {
        // (a narrow view, as each half of a shared screen: as much to either side as on a whole screen of 16:10)
        let narrow = (1.6 / p.aspect_ratio.max(0.3)).clamp(1.0, 2.2);
        let fov = 2.0 * ((ISO_FOV.to_radians() * 0.5).tan() * narrow.sqrt()).atan();
        p.fov = fov + cam.fov_kick * 0.5;
    }
}

// ---------------------------------------------------------------- mount

/// Where the rider's figure sits on a steed (its feet's origin, so that the seat of the pose is on the saddle).
pub fn rider_at(m: &crate::data::mounts::MountDef) -> Vec3 {
    Vec3::new(0.0, m.seat.y * m.scale - 0.54, m.seat.z * m.scale)
}

/// The steed's model is ready: its clips are given to its player, and its coat laid over it.
#[allow(clippy::too_many_arguments)]
fn on_steed_ready(
    ev: On<bevy::world_serialization::WorldInstanceReady>,
    mut commands: Commands,
    ga: Res<crate::assets::GameAssets>,
    kids: Query<&Children>,
    players: Query<(), With<AnimationPlayer>>,
    mut steeds: Query<&mut Steed>,
    mesh_mats: Query<&MeshMaterial3d<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut skins: ResMut<crate::paint::SkinOf>,
    mut coats: Local<bevy::platform::collections::HashMap<(AssetId<StandardMaterial>, &'static str), Handle<StandardMaterial>>>,
) {
    let Ok(kind) = steeds.get(ev.entity).map(|s| s.kind) else { return };
    let md = crate::data::mounts::def(kind);
    let Some(anims) = ga.anims.get(&md.model) else { return };
    for d in kids.iter_descendants(ev.entity) {
        if players.get(d).is_ok() {
            commands.entity(d).try_insert((AnimationGraphHandle(anims.graph.clone()), AnimationTransitions::new()));
            if let Ok(mut s) = steeds.get_mut(ev.entity) {
                s.player = Some(d);
                s.current = None;
            }
        }
        // (its coat: a colour over its own, a glow, a painted skin)
        if md.tint.is_some() || md.glow.is_some() || md.skin != 0 {
            let Ok(mm) = mesh_mats.get(d) else { continue };
            let key = (mm.0.id(), md.id);
            let h = if let Some(h) = coats.get(&key) {
                h.clone()
            } else if let Some(mut m) = materials.get(&mm.0).cloned() {
                if let Some([r, g, b]) = md.tint {
                    let tl = Color::srgb(r, g, b).to_linear();
                    m.base_color = Color::LinearRgba(LinearRgba::new(tl.red * 1.7, tl.green * 1.7, tl.blue * 1.7, 1.0));
                }
                if let Some([r, g, b]) = md.glow {
                    m.emissive = LinearRgba::rgb(r, g, b);
                }
                let h = materials.add(m);
                if md.skin != 0 {
                    skins.0.insert(h.id(), md.skin);
                }
                coats.insert(key, h.clone());
                h
            } else {
                continue;
            };
            commands.entity(d).try_insert(MeshMaterial3d(h));
        }
    }
}

/// The steed stands, walks or gallops as the rider goes.
fn drive_steed(ga: Res<crate::assets::GameAssets>, mut steeds: Query<(&mut Steed, &ChildOf)>, riders: Query<&AnimCtl>, mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>) {
    use crate::assets::Anim;
    for (mut st, parent) in &mut steeds {
        let md = crate::data::mounts::def(st.kind);
        let Some(anims) = ga.anims.get(&md.model) else { continue };
        let Some(pe) = st.player else { continue };
        let Ok(ctl) = riders.get(parent.parent()) else { continue };
        let Ok((mut player, mut tr)) = players.get_mut(pe) else { continue };
        let want = if ctl.speed > 6.0 { Anim::Run } else if ctl.speed > 0.4 { Anim::Walk } else { Anim::Idle };
        let Some(idx) = anims.nodes.get(&want) else { continue };
        if st.current != Some(want) {
            tr.play(&mut player, *idx, std::time::Duration::from_millis(220)).repeat();
            st.current = Some(want);
        }
        if let Some(active) = player.animation_mut(*idx) {
            active.set_speed(match want {
                Anim::Run => (ctl.speed / md.stride).clamp(0.8, 1.6),
                Anim::Walk => (ctl.speed / 2.2).clamp(0.7, 1.8),
                _ => 1.0,
            });
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn mount_control(
    mut commands: Commands,
    time: Res<Time>,
    mut controls: ResMut<Controls>,
    mut partner_controls: ResMut<crate::input::PartnerControls>,
    character: Res<Character>,
    partner: Option<Res<crate::save::Partner>>,
    mut q: Query<(Entity, &mut Mover, &Unit, &mut AnimCtl, &Caster, &Children, &Transform, Has<PlayerTwo>), Or<(With<Player>, With<PlayerTwo>)>>,
    mounts: Query<(Entity, &Steed), With<MountVisual>>,
    mut vis: Query<&mut Transform, (With<models::VisualRoot>, Without<Player>, Without<PlayerTwo>)>,
    server: Res<AssetServer>,
    vfxa: Res<crate::vfx::VfxAssets>,
    mut sfx: MessageWriter<crate::audio::Sfx>,
    mut toasts: MessageWriter<crate::ui::Toast>,
) {
    for (pe, mut mv, unit, mut anim, caster, children, ptf, second) in &mut q {
        let Some(character) = crate::combat::abilities::character_of(second, &character, partner.as_deref()) else { continue };
        let want_toggle = if second { partner_controls.c.take(Btn::L3) } else { controls.take(Btn::L3) };
        let (mv, anim) = (&mut *mv, &mut *anim);
        let rider = Rider { pe, unit, caster, children, at: ptf.translation, has_mount: character.has_mount, steed: crate::data::mounts::active(character), want_toggle };
        mount_step(&mut commands, time.delta_secs(), rider, mv, anim, &mounts, &mut vis, &server, &vfxa, &mut sfx, &mut toasts);
    }
}

/// The steed's model under its rider.
fn spawn_steed(commands: &mut Commands, server: &AssetServer, rider: Entity, md: &'static crate::data::mounts::MountDef) {
    let Some(path) = md.model.gltf_path() else { return };
    let scene: Handle<bevy::world_serialization::WorldAsset> = server.load(GltfAssetLabel::Scene(0).from_asset(path));
    let steed = commands
        .spawn((bevy::world_serialization::WorldAssetRoot(scene), Transform::from_scale(Vec3::splat(md.scale)), Visibility::default(), MountVisual, Steed { kind: md.id, ..default() }))
        .observe(on_steed_ready)
        .id();
    commands.entity(rider).add_child(steed);
}

/// A hero about to mount or to get down, for `mount_step`.
struct Rider<'a> {
    pe: Entity,
    unit: &'a Unit,
    caster: &'a Caster,
    children: &'a Children,
    at: Vec3,
    has_mount: bool,
    /// the steed under their saddle
    steed: &'static crate::data::mounts::MountDef,
    want_toggle: bool,
}

#[allow(clippy::too_many_arguments)]
fn mount_step(
    commands: &mut Commands,
    dt: f32,
    rider: Rider,
    mv: &mut Mover,
    anim: &mut AnimCtl,
    mounts: &Query<(Entity, &Steed), With<MountVisual>>,
    vis: &mut Query<&mut Transform, (With<models::VisualRoot>, Without<Player>, Without<PlayerTwo>)>,
    server: &AssetServer,
    vfxa: &crate::vfx::VfxAssets,
    sfx: &mut MessageWriter<crate::audio::Sfx>,
    toasts: &mut MessageWriter<crate::ui::Toast>,
) {
    let Rider { pe, unit, caster, children, at, has_mount, steed: md, want_toggle } = rider;
    let here = Some(at);
    let mut dismount = unit.dead || unit.combat_timer < 0.05 || caster.casting.is_some();
    if want_toggle {
        if mv.mounted {
            dismount = true;
        } else if !has_mount {
            toasts.write(crate::ui::Toast::error("Ihr besitzt noch kein Reittier (ab Stufe 10 bei Kutscherin Mira in Rußwacht)."));
        } else if unit.in_combat() {
            toasts.write(crate::ui::Toast::error("Im Kampf nicht möglich."));
        } else if mv.mount_cast <= 0.0 {
            mv.mount_cast = md.call;
            anim.hold = Some(Anim::Raise);
            sfx.write(crate::audio::Sfx::ui("mount"));
        }
    }
    if mv.mount_cast > 0.0 {
        mv.mount_cast -= dt;
        if mv.mount_cast <= 0.0 || mv.moving {
            anim.hold = None;
        }
        if mv.mount_cast <= 0.0 && !mv.moving {
            mv.mounted = true;
            mv.mount_mult = md.speed;
            spawn_steed(commands, server, pe, md);
            // (it comes out of the ember: a breath of fire where it stands)
            if let Some(at) = here {
                // (a breath of embers where it comes, not a wall of fire)
                for i in 0..14 {
                    let a = i as f32 / 14.0 * std::f32::consts::TAU;
                    crate::vfx::particle(commands, vfxa, at + Vec3::new(a.cos() * 0.9, 0.3, a.sin() * 1.4), Vec3::new(a.cos() * 0.6, 2.2 + (i % 3) as f32 * 0.5, a.sin() * 0.6), md.school, 0.9, 0.12, -0.4, i % 2 == 0);
                }
            }
        }
    }
    if mv.mounted && dismount && !want_toggle || (mv.mounted && want_toggle && dismount) {
        mv.mounted = false;
    }
    // (whatever set the hero down (a coach, a portal, a fall), the steed goes with it: theirs, not the other hero's)
    // (and a rider who has another beast saddled while they sit is on that one at once)
    let mut other = false;
    for c in children.iter() {
        if let Ok((m, st)) = mounts.get(c) {
            if !mv.mounted || st.kind != md.id {
                commands.entity(m).try_despawn();
                other = mv.mounted;
            }
        }
    }
    if other {
        mv.mount_mult = md.speed;
        spawn_steed(commands, server, pe, md);
    }
    for c in children.iter() {
        if let Ok(mut t) = vis.get_mut(c) {
            t.translation = if mv.mounted { rider_at(md) } else { Vec3::ZERO };
        }
    }
    if mv.mounted {
        anim.hold = Some(Anim::Ride);
    } else if anim.hold == Some(Anim::Ride) {
        anim.hold = None;
    }
}

/// Fall back into the world if somehow below ground or off-map.
fn safety_net(terrain: Res<Terrain>, mut q: Query<(&mut Transform, &Mover), Or<(With<Player>, With<PlayerTwo>)>>) {
    for (mut tf, mv) in &mut q {
        let g = ground_height(&terrain, tf.translation.x, tf.translation.z);
        if tf.translation.y < g - 4.0 || !tf.translation.is_finite() {
            tf.translation = mv.last_safe;
        }
    }
}

pub struct PlayerPlugin;

/// The glowing ring under a hero (Emberdawn: from high above the hero has to be found at a glance among the foes):
/// gold for the first, blue for the second.
#[derive(Component)]
pub struct HeroRing;

fn hero_ring(
    mut commands: Commands,
    heroes: Query<(Entity, Has<crate::combat::PlayerTwo>), Or<(Added<Player>, Added<crate::combat::PlayerTwo>)>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    for (e, second) in &heroes {
        let col = if second { Color::srgba(0.35, 0.7, 1.0, 0.75) } else { Color::srgba(1.0, 0.78, 0.3, 0.75) };
        let ring = commands
            .spawn((
                Mesh3d(meshes.add(Annulus::new(0.62, 0.78).mesh().resolution(40).build())),
                MeshMaterial3d(mats.add(StandardMaterial { base_color: col, emissive: LinearRgba::from(col) * 1.5, unlit: true, alpha_mode: AlphaMode::Blend, ..default() })),
                Transform::from_xyz(0.0, 0.06, 0.0).with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
                bevy::light::NotShadowCaster,
                HeroRing,
            ))
            .id();
        commands.entity(e).add_child(ring);
    }
}

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<RefreshPlayerLook>()
            .add_systems(OnEnter(AppState::Loading), spawn_player)
            .add_systems(
                Update,
                (update_player_stats, regen, mount_control, move_player, safety_net, refresh_look)
                    .chain()
                    .in_set(crate::combat::CombatSet::Act)
                    .run_if(in_state(AppState::Playing).and_then(crate::states::sim_running)),
            )
            // (with the menu open the world stands still, but a rune or a piece changed there shows in the numbers at once)
            .add_systems(Update, update_player_stats.run_if(in_state(AppState::Playing).and_then(not(crate::states::sim_running)).and_then(not(in_state(PlayState::Menu)))))
            .add_systems(Update, drive_steed.run_if(in_state(AppState::Playing)))
            .add_systems(Update, hero_ring)
            .add_systems(PostUpdate, update_camera.before(bevy::transform::TransformSystems::Propagate).run_if(in_state(AppState::Playing)));
        let _ = in_world;
    }
}

/// Glyph used for the hearthstone action.
pub const HEARTH_GLYPH: Glyph = Glyph::Hearth;
pub const HEARTH_SCHOOL: School = School::Holy;
