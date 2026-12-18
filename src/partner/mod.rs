//! The second player's hero in a game for two (`save::Partner`): made as the first player's (class, looks, gear,
//! weapons), standing beside them, with a controller of their own (`input::PartnerControls`), a camera of their own on
//! the right half of the screen (`player::PartnerCamera`), their own action bar, menus, experience, spoils and saves.
//! Without a second controller the hero follows the first player and fights beside them by itself until one is
//! switched on.

pub mod hud;

use crate::audio::Sfx;
use crate::combat::abilities::{cost_of, current_bar, Caster};
use crate::combat::ai::{AiState, Enemy};
use crate::combat::classes::{self, Shape};
use crate::combat::{Auras, Died, Faction, Player, PlayerTwo, Stats, Target, ThreatMod, Unit};
use crate::coop::{Coop, CoopCam};
use crate::data::abilities::{class_abilities, def, Ab, Form, TargetMode, MELEE_RANGE};
use crate::data::items::{Consumable, ItemKind};
use crate::data::quests::{xp_to_next, Reward, MAX_LEVEL};
use crate::data::{CharModel, Class, School};
use crate::input::{Btn, PartnerControls};
use crate::models::{self, AnimCtl, ProcAssets};
use crate::player::{camera_basis, dress_hero, move_hero, rig_camera, spawn_hero, Body, GameCamera, Knockback, Mover, PartnerCamera};
use crate::progression::{GainXp, SaveNow};
use crate::save::{Character, Partner};
use crate::settings::Settings;
use crate::states::{in_world, sim_running, AppState, PlayState};
use crate::ui::menu::{MenuState, Tab};
use crate::ui::Toast;
use crate::vfx::{self, VfxAssets};
use crate::world::props::Colliders;
use crate::world::terrain::{ground_height, Terrain};
use bevy::prelude::*;

/// How far behind the first player the second may fall before they are set down beside them.
pub const CATCH_UP: f32 = 60.0;
/// How long the second player lies fallen (while the first stands) before they rise beside them.
pub const RISE_AFTER: f32 = 10.0;
/// A step of the first player's this long in one frame is a journey (a coach, a portal, a dungeon's door, the
/// hearthstone, the graveyard): the second player goes along.
const JOURNEY: f32 = 15.0;

/// A line for the second player's half of the screen (what they found, what went wrong).
#[derive(Message, Clone, Debug)]
pub struct P2Note {
    pub text: String,
    pub color: Color,
    /// a refusal ("not ready", "not while moving"): only for a player who pressed the button
    pub refusal: bool,
}

impl P2Note {
    pub fn new(text: String, color: Color) -> Self {
        Self { text, color, refusal: false }
    }
    pub fn error(text: &str) -> Self {
        Self { text: text.into(), color: Color::srgb(1.0, 0.45, 0.4), refusal: true }
    }
}

/// What is kept about the second player's hero while a game for two is played.
#[derive(Resource, Default)]
pub struct PartnerState {
    pub hero: Option<Entity>,
    /// fallen while the first player stands: seconds until they rise beside them
    pub rise: Option<f32>,
    /// no one plays the second hero now: it follows the first player and fights by itself
    pub ai: bool,
    /// a level reached: (title, what came with it, seconds left)
    pub banner: Option<(String, String, f32)>,
    /// experience gained in this game (the test bot reads it)
    pub xp_gained: u64,
    /// the first player's place last frame (a jump is a journey)
    last_p1: Option<Vec3>,
    /// the first player was fallen last frame
    p1_dead: bool,
    /// left to itself in a dungeon and far behind (caught on a wall): for how long (Emberdawn 3.0)
    lagging: f32,
    /// what the figure is drawn from (shape, gear, looks): a change dresses it anew
    look_key: String,
    shape: Shape,
    /// the first player's finished quests seen so far (a new one rewards the second player too)
    done_seen: Option<usize>,
    potion_cd: f32,
    /// seconds played without a second controller (the hint to switch one on comes after a moment, once)
    alone: f32,
    told: bool,
    /// seconds until the hero left to itself presses another button
    ai_t: f32,
}

impl PartnerState {
    /// Seconds left on the potions of the second player.
    pub fn potion_cd(&self) -> f32 {
        self.potion_cd
    }
    /// The hint to switch on a second controller has been shown.
    pub fn told(&self) -> bool {
        self.told
    }
}

/// Where the second player's hero is set down beside the first (to their right, else their left, else behind them,
/// else where they stand): ground that can be walked on.
pub fn beside(terrain: &Terrain, colliders: Option<&Colliders>, blocks: Option<&crate::world::props::Crowns>, p1: Vec3, yaw: f32) -> Vec3 {
    let fwd = Vec3::new(yaw.sin(), 0.0, yaw.cos());
    let right = Vec3::new(-yaw.cos(), 0.0, yaw.sin());
    let back = Vec2::new(-fwd.x, -fwd.z);
    // (their camera stands some 8 m behind them: a place with a house or a town wall in that line would show them a
    // wall at first)
    let clear = |p: Vec2| {
        (1..=17).all(|k| {
            let q = p + back * (k as f32 * 0.5);
            let house = blocks.is_some_and(|b| {
                let key = ((q.x / 16.0).floor() as i32, (q.y / 16.0).floor() as i32);
                (-1..=1).any(|dx| (-1..=1).any(|dz| b.cells.get(&(key.0 + dx, key.1 + dz)).is_some_and(|v| v.iter().any(|(c, r, _, leaves)| !*leaves && q.distance(*c) < *r + 0.5))))
            });
            let wall = colliders.is_some_and(|c| c.resolve(q, 0.6).distance(q) > 1e-3);
            !house && !wall
        })
    };
    // (a step ahead of the first player, to one side, first: their camera then stands between the first player's
    // camera and the first player, where the first player's own view runs)
    let offs = [fwd * 2.0 - right * 1.6, fwd * 2.0 + right * 1.6, right * 2.2, -right * 2.2, -fwd * 2.2, right * 3.5, -right * 3.5, fwd * 2.2];
    for need_clear in [true, false] {
        for off in offs {
            let mut p = Vec2::new(p1.x + off.x, p1.z + off.z);
            if let Some(c) = colliders {
                p = c.resolve(p, 0.55);
            }
            if crate::world::walkable_at(terrain, p) && (!need_clear || clear(p)) {
                return Vec3::new(p.x, ground_height(terrain, p.x, p.y), p.y);
            }
        }
    }
    p1
}

/// The stick that runs a hero toward `dir` (world xz, its length the push) when their camera looks along `yaw`.
pub fn stick_for(dir: Vec3, yaw: f32) -> Vec2 {
    let (fwd, right) = camera_basis(yaw);
    let s = Vec2::new(dir.dot(right), dir.dot(fwd));
    if s.length() > 1.0 {
        s.normalize()
    } else {
        s
    }
}

/// Experience for a hero (the second player's alongside the first's): the levels it reaches, and the marks of ember
/// at the highest level (one for every 2 500).
pub fn add_xp(c: &mut Character, amount: u32) -> (Vec<u32>, u32) {
    if c.level >= MAX_LEVEL {
        c.xp += amount;
        let n = c.xp / 2500;
        c.xp %= 2500;
        c.marks += n;
        return (vec![], n);
    }
    c.xp += amount;
    let mut levels = vec![];
    while c.level < MAX_LEVEL && c.xp >= xp_to_next(c.level) {
        c.xp -= xp_to_next(c.level);
        c.level += 1;
        if c.level >= MAX_LEVEL {
            c.xp = 0;
        }
        levels.push(c.level);
    }
    (levels, 0)
}

/// What a level brings a hero, as the first player's banner says it.
fn level_lines(c: &Character, lvl: u32) -> Vec<String> {
    let mut lines = vec![];
    for a in class_abilities(c.class) {
        if a.level == lvl && crate::data::specs::spec_of_ability(a.id).is_none() && crate::data::ascents::ascent_of_ability(a.id).is_none() {
            lines.push(format!("Neue Fähigkeit: {}", a.name));
        }
    }
    if lvl >= 5 {
        lines.push("+1 Talentpunkt".into());
    }
    if lvl > crate::data::specs::UNLOCK_LEVEL && (lvl <= 40 || (lvl <= 50 && lvl % 2 == 0)) {
        lines.push("+1 Spezialisierungspunkt".into());
    } else if lvl == crate::data::specs::UNLOCK_LEVEL {
        lines.push("Spezialisierung wählbar".into());
    }
    if lvl == crate::data::ascents::UNLOCK_LEVEL {
        lines.push("Aufstieg wählbar".into());
    } else if lvl > crate::data::ascents::UNLOCK_LEVEL {
        lines.push("+1 Aufstiegspunkt".into());
    }
    lines
}

/// The place of the action bar the hero left to itself presses next: the first whose ability `usable` allows.
pub fn ai_slot(bar: &[Option<Ab>; crate::data::abilities::BAR_SLOTS], usable: impl Fn(Ab) -> bool) -> Option<usize> {
    (0..crate::data::abilities::BAR_SLOTS).find(|i| bar[*i].is_some_and(&usable))
}

fn look_key(c: &Character, shape: Shape) -> String {
    format!("{:?}|{:?}|{:?}", shape, c.equipment, c.look)
}

// ---------------------------------------------------------------- spawning

/// The second player's hero and camera, beside the first player's, when a game for two begins.
#[allow(clippy::too_many_arguments)]
fn spawn_partner(
    mut commands: Commands,
    character: Res<Character>,
    partner: Option<Res<Partner>>,
    server: Res<AssetServer>,
    pa: Res<ProcAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    terrain: Res<Terrain>,
    colliders: Option<Res<Colliders>>,
    crowns: Option<Res<crate::world::props::Crowns>>,
    mut coop: ResMut<Coop>,
    mut st: ResMut<PartnerState>,
    mut pc: ResMut<PartnerControls>,
) {
    *st = PartnerState::default();
    pc.c = default();
    let Some(partner) = partner else { return };
    let c = &*character;
    let p1 = Vec3::new(c.pos[0], ground_height(&terrain, c.pos[0], c.pos[2]), c.pos[2]);
    let pos = beside(&terrain, colliders.as_deref(), crowns.as_deref(), p1, c.yaw);
    let e = spawn_hero(&mut commands, &partner.0, pos, Faction::Ally, &server, &pa, &mut meshes);
    commands.entity(e).try_insert((PlayerTwo, Name::new("Spieler 2")));
    // (their camera, as the first player's: behind them, on the right half of the screen; `CoopCam` tells the split
    // screen and the rest of the world that it is the second one)
    // (looking the way the first player looks, as they start side by side)
    let cam = GameCamera::behind(c.yaw);
    commands.spawn((
        Camera3d::default(),
        Camera { order: 1, clear_color: ClearColorConfig::None, ..default() },
        Projection::Perspective(PerspectiveProjection { fov: 62f32.to_radians(), far: 6000.0, ..default() }),
        bevy::core_pipeline::tonemapping::Tonemapping::None,
        Transform::from_translation(pos + Vec3::new(0.0, 5.0, 9.0)).looking_at(pos, Vec3::Y),
        DistanceFog { color: Color::srgb(0.56, 0.74, 0.96), falloff: FogFalloff::Exponential { density: 0.0036 }, ..default() },
        CoopCam { yaw: cam.yaw, pitch: cam.pitch },
        PartnerCamera(cam),
        DespawnOnExit(AppState::Playing),
    ));
    coop.duo = true;
    coop.active = false;
    st.hero = Some(e);
    st.look_key = look_key(&partner.0, Shape::default());
    st.done_seen = Some(c.done.len());
    st.last_p1 = Some(p1);
    info!("partner: {} ({:?}, level {}) beside {} at {:?}", partner.0.name, partner.0.class, partner.0.level, c.name, pos);
}

// ---------------------------------------------------------------- moving

/// The second player's run, dodge and jump, from their stick and their camera, as the first player's.
#[allow(clippy::type_complexity)]
fn partner_move(
    time: Res<Time>,
    mut pc: ResMut<PartnerControls>,
    terrain: Res<Terrain>,
    colliders: Option<Res<Colliders>>,
    partner: Option<Res<Partner>>,
    cam: Query<&PartnerCamera>,
    mut q: Query<(&mut Transform, &mut Mover, &mut Unit, &Stats, &Auras, &mut AnimCtl, &mut Knockback, &mut Caster), With<PlayerTwo>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let Some(partner) = partner else { return };
    let Ok(cam) = cam.single() else { return };
    let Ok((mut tf, mut mv, mut unit, stats, auras, mut anim, mut knock, mut caster)) = q.single_mut() else { return };
    let body = Body { tf: &mut tf, mv: &mut mv, unit: &mut unit, stats, auras, anim: &mut anim, knock: &mut knock, caster: &mut caster };
    move_hero(time.delta_secs(), &mut pc.c, cam.0.yaw, &terrain, colliders.as_deref(), body, None, &mut sfx);
    unit.level = partner.0.level;
}

/// The second player's camera: as the first player's, turned by their right stick.
#[allow(clippy::type_complexity)]
fn partner_camera(
    clock: Res<crate::pacing::FrameClock>,
    pc: Res<PartnerControls>,
    settings: Res<Settings>,
    mut cams: Query<(&mut PartnerCamera, &mut CoopCam, &mut Transform, &mut Projection), Without<PlayerTwo>>,
    hero: Query<(&Transform, &Mover), With<PlayerTwo>>,
    terrain: Res<Terrain>,
    state: Res<State<PlayState>>,
    crowns: Option<Res<crate::world::props::Crowns>>,
) {
    let dt = clock.dt.min(0.05);
    let Ok((htf, mv)) = hero.single() else { return };
    let Ok((mut cam, mut coop_cam, mut tf, mut proj)) = cams.single_mut() else { return };
    let interactive = matches!(state.get(), PlayState::World | PlayState::Dead);
    let look = if interactive { pc.c.look_axis } else { Vec2::ZERO };
    let recenter = interactive && pc.c.just_pressed(Btn::R3);
    rig_camera(dt, look, recenter, 0.0, interactive, &settings, &mut cam.0, &mut tf, &mut proj, htf, mv, &terrain, crowns.as_deref());
    coop_cam.yaw = cam.0.yaw;
    coop_cam.pitch = cam.0.pitch;
}

/// The second player keeps up: set down beside the first when they journey (a coach, a portal, a dungeon's door, the
/// hearthstone, the graveyard) or fall more than `CATCH_UP` behind.
#[allow(clippy::type_complexity)]
fn partner_follow(
    time: Res<Time>,
    mut st: ResMut<PartnerState>,
    terrain: Res<Terrain>,
    colliders: Option<Res<Colliders>>,
    player: Query<(&Transform, &Mover, &Unit), (With<Player>, Without<PlayerTwo>)>,
    mut hero: Query<(&mut Transform, &mut Mover, &Unit), (With<PlayerTwo>, Without<Player>)>,
    mut cams: Query<(&mut PartnerCamera, &mut Transform), (Without<Player>, Without<PlayerTwo>)>,
) {
    let (Ok((ptf, pmv, pu)), Ok((mut tf, mut mv, u))) = (player.single(), hero.single_mut()) else { return };
    let p1 = ptf.translation;
    let jumped = st.last_p1.is_some_and(|l| l.distance(p1) > JOURNEY);
    st.last_p1 = Some(p1);
    // (Emberdawn 3.0: the hero left to itself walks straight and can hang on a wall of the halls; down there it is
    // set beside the first player once it has stayed far behind for a few seconds)
    let far = tf.translation.distance(p1);
    st.lagging = if st.ai && !u.dead && p1.x > 2200.0 && far > 22.0 { st.lagging + time.delta_secs() } else { 0.0 };
    let lagged = st.lagging > 4.0;
    if pu.dead || !(jumped || far > CATCH_UP || lagged) {
        return;
    }
    st.lagging = 0.0;
    let to = beside(&terrain, colliders.as_deref(), None, p1, pmv.yaw);
    tf.translation = to;
    mv.last_safe = to;
    mv.dash = None;
    mv.vel_y = 0.0;
    mv.mounted = false;
    if !u.dead {
        mv.yaw = pmv.yaw;
        tf.rotation = Quat::from_rotation_y(pmv.yaw);
    }
    for (mut cam, mut ctf) in &mut cams {
        cam.0.yaw = pmv.yaw + std::f32::consts::PI;
        cam.0.focus_y = None;
        ctf.translation = to + Vec3::new(0.0, 6.0, 9.0);
    }
    debug!("partner: set down beside the first player at {to:?}");
}

// ---------------------------------------------------------------- falling and rising

/// The second player falls: alone, they rise beside the first player after `RISE_AFTER` seconds; when both have
/// fallen, they rise with the first (whose own way back is the usual one).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn partner_death(
    mut commands: Commands,
    time: Res<Time>,
    mut died: MessageReader<Died>,
    mut st: ResMut<PartnerState>,
    partner: Option<ResMut<Partner>>,
    terrain: Res<Terrain>,
    colliders: Option<Res<Colliders>>,
    player: Query<(&Transform, &Mover, &Unit), (With<Player>, Without<PlayerTwo>)>,
    mut hero: Query<(Entity, &mut Transform, &mut Unit, &mut Auras, &mut Mover, &mut AnimCtl, &mut Caster), (With<PlayerTwo>, Without<Player>)>,
    vfxa: Res<VfxAssets>,
    mut notes: MessageWriter<P2Note>,
    mut sfx: MessageWriter<Sfx>,
) {
    let Some(mut partner) = partner else { return };
    let Ok((pe, mut tf, mut u, mut auras, mut mv, mut anim, mut caster)) = hero.single_mut() else { return };
    for d in died.read() {
        if d.entity == pe {
            partner.0.deaths += 1;
            st.rise = Some(RISE_AFTER);
            anim.dead = true;
            sfx.write(Sfx::ui("death"));
            notes.write(P2Note::error("Ihr seid gefallen."));
        }
    }
    let Ok((ptf, pmv, pu)) = player.single() else { return };
    let p1_back = st.p1_dead && !pu.dead;
    st.p1_dead = pu.dead;
    if !u.dead {
        st.rise = None;
        return;
    }
    anim.dead = true;
    anim.speed = 0.0;
    if pu.dead {
        // (both fallen: the second rises when the first does)
        return;
    }
    let left = st.rise.unwrap_or(RISE_AFTER) - time.delta_secs();
    st.rise = Some(left);
    if left > 0.0 && !p1_back {
        return;
    }
    let to = beside(&terrain, colliders.as_deref(), None, ptf.translation, pmv.yaw);
    tf.translation = to;
    tf.rotation = Quat::from_rotation_y(pmv.yaw);
    mv.yaw = pmv.yaw;
    mv.last_safe = to;
    mv.dash = None;
    mv.mounted = false;
    u.dead = false;
    u.hp = u.max_hp * 0.6;
    if u.res_kind == crate::data::ResourceKind::Mana {
        u.res = u.max_res * 0.6;
    }
    u.combat_timer = 99.0;
    auras.0.clear();
    anim.dead = false;
    caster.casting = None;
    caster.engaged = None;
    st.rise = None;
    vfx::aoe_burst(&mut commands, &vfxa, to, 1.6, School::Holy, 0.9);
    notes.write(P2Note::new("Ihr erhebt Euch wieder.".into(), crate::ui::theme::GOLD_HI));
    info!("partner: rose beside the first player");
}

// ---------------------------------------------------------------- experience, rewards, looks

/// The second player gains what the first gains (the kills of either, quests, places found): their own levels, with
/// a banner in their half, talent points as the levels give them, and full health and mana.
#[allow(clippy::too_many_arguments)]
fn partner_xp(
    mut commands: Commands,
    mut ev: MessageReader<GainXp>,
    partner: Option<ResMut<Partner>>,
    mut st: ResMut<PartnerState>,
    mut hero: Query<(&mut Unit, &Transform), With<PlayerTwo>>,
    vfxa: Res<VfxAssets>,
    mut sfx: MessageWriter<Sfx>,
    mut save: MessageWriter<SaveNow>,
    mut notes: MessageWriter<P2Note>,
) {
    let Some(mut partner) = partner else {
        for _ in ev.read() {}
        return;
    };
    for e in ev.read() {
        if e.amount == 0 {
            continue;
        }
        st.xp_gained += e.amount as u64;
        let c = &mut partner.0;
        let (levels, marks) = add_xp(c, e.amount);
        if marks > 0 {
            notes.write(P2Note::new(format!("+{marks} Glutmarke{}", if marks > 1 { "n" } else { "" }), crate::ui::theme::GOLD_HI));
        } else if c.level < MAX_LEVEL || !levels.is_empty() {
            notes.write(P2Note::new(format!("+{} EP", e.amount), Color::srgb(0.75, 0.55, 1.0)));
        }
        for lvl in levels {
            let lines = level_lines(c, lvl);
            st.banner = Some((format!("{} – Stufe {lvl}", c.name), lines.join(" · "), 4.5));
            sfx.write(Sfx::ui("level_up"));
            if let Ok((mut u, tf)) = hero.single_mut() {
                if !u.dead {
                    u.hp = u.max_hp;
                    if u.res_kind == crate::data::ResourceKind::Mana {
                        u.res = u.max_res;
                    }
                }
                vfx::aoe_burst(&mut commands, &vfxa, tf.translation, 3.0, School::Holy, 1.4);
                vfx::ground_sigil(&mut commands, &vfxa, tf.translation, 3.0, School::Holy, 2.0);
            }
            info!("partner: {} reached level {lvl}", c.name);
            save.write(SaveNow);
        }
    }
}

/// A quest the first player finishes rewards the second as well: its gold (and the steed, where that is the reward);
/// the experience comes with the first player's (`partner_xp`).
/// The stable is the pair's: what the first player buys and saddles at a coachman's, the second rides too.
fn partner_stable(character: Res<Character>, partner: Option<ResMut<Partner>>, mut notes: MessageWriter<P2Note>) {
    let Some(mut partner) = partner else { return };
    if !partner.0.has_mount || (partner.0.mount == character.mount && partner.0.mounts.len() == character.mounts.len()) {
        return;
    }
    let new = partner.0.mount != character.mount;
    partner.0.mounts = character.mounts.clone();
    partner.0.mount = character.mount.clone();
    if new {
        notes.write(P2Note::new(format!("Euer Reittier: {}", crate::data::mounts::active(&partner.0).name), crate::ui::theme::GOLD_HI));
    }
}

fn partner_quests(character: Res<Character>, partner: Option<ResMut<Partner>>, mut st: ResMut<PartnerState>, mut notes: MessageWriter<P2Note>) {
    let Some(mut partner) = partner else { return };
    let seen = *st.done_seen.get_or_insert(character.done.len());
    if character.done.len() <= seen {
        st.done_seen = Some(character.done.len());
        return;
    }
    for q in character.done[seen..].iter() {
        let d = crate::data::quests::def(*q);
        let c = &mut partner.0;
        if d.gold > 0 {
            c.gold += d.gold as u64;
            notes.write(P2Note::new(format!("Questbelohnung: +{}", crate::util::money_str(d.gold as u64)), crate::ui::theme::GOLD_HI));
        }
        if matches!(d.reward, Reward::Mount) && !c.has_mount {
            c.has_mount = true;
            notes.write(P2Note::new("Ihr habt nun ein Reittier (L3).".into(), crate::ui::theme::GOLD_HI));
        }
        // (the reward itself: potions all of them; of the pieces to choose from, made for this hero's class, the one
        // for the place where they wear the least, as the choice is the first player's to make at the giver)
        let mut items = crate::quests::reward_items(*q, c);
        if matches!(d.reward, Reward::Choice(_)) {
            let worn = |it: &crate::data::items::Item| it.slot().and_then(|s| c.equipment.get(s.index()).cloned().flatten()).map(|w| w.ilvl as i64).unwrap_or(-1);
            let best = items.iter().enumerate().max_by_key(|(_, it)| it.ilvl as i64 - worn(it)).map(|(i, _)| i);
            items = best.map(|i| vec![items.swap_remove(i)]).unwrap_or_default();
        }
        for it in items {
            let (line, colour) = (if it.count > 1 { format!("Questbelohnung: {} ×{}", it.name, it.count) } else { format!("Questbelohnung: {}", it.name) }, it.rarity.color());
            if c.add_item(it) {
                notes.write(P2Note::new(line, colour));
            } else {
                notes.write(P2Note::error("Taschen voll: Questbelohnung verloren."));
            }
        }
    }
    st.done_seen = Some(character.done.len());
}

/// The second player's figure follows their gear and looks, and a druid's or shaman's shape (the bear's blows make
/// more threat, as the first player's).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn partner_look(
    mut commands: Commands,
    partner: Option<Res<Partner>>,
    mut st: ResMut<PartnerState>,
    hero: Query<(Entity, Option<&Children>, &Auras, Has<ThreatMod>), With<PlayerTwo>>,
    visuals: Query<Entity, With<models::VisualRoot>>,
    shadows: Query<Entity, With<models::BlobShadow>>,
    server: Res<AssetServer>,
    pa: Res<ProcAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(partner) = partner else { return };
    let Ok((pe, children, auras, held)) = hero.single() else { return };
    let shape = classes::shape_of(auras);
    let bear = shape.0 == Some(CharModel::Bear) && !shape.1;
    if bear && !held {
        commands.entity(pe).try_insert(ThreatMod(classes::bear_threat()));
    } else if !bear && held {
        commands.entity(pe).try_remove::<ThreatMod>();
    }
    if !partner.is_changed() && shape == st.shape {
        return;
    }
    st.shape = shape;
    let key = look_key(&partner.0, shape);
    if key == st.look_key {
        return;
    }
    st.look_key = key;
    dress_hero(&mut commands, pe, children, &partner.0, shape.0.map(|m| (m, shape.1)), &visuals, &shadows, &server, &pa, &mut meshes);
}

// ---------------------------------------------------------------- the menus, potions

/// Start (or Select, for the map) on the second player's controller opens the game's menus for their hero, worked
/// with their controller alone (`coop::Coop::p2_menu`). Opened as the button is let go, so that the press does not
/// close them again.
#[allow(clippy::too_many_arguments)]
fn partner_menu(
    pc: Res<PartnerControls>,
    mut coop: ResMut<Coop>,
    partner: Option<Res<Partner>>,
    state: Res<State<PlayState>>,
    mut next: ResMut<NextState<PlayState>>,
    mut ms: ResMut<MenuState>,
    mut sfx: MessageWriter<Sfx>,
    hero: Query<&Unit, With<PlayerTwo>>,
) {
    if partner.is_none() || *state.get() != PlayState::World || !pc.driven(&coop) || hero.single().is_err() {
        return;
    }
    let tab = if pc.c.just_released(Btn::Start) {
        Tab::Character
    } else if pc.c.just_released(Btn::Select) {
        Tab::Map
    } else {
        return;
    };
    coop.p2_menu = true;
    ms.open(tab);
    next.set(PlayState::Menu);
    sfx.write(Sfx::ui("ui_open"));
}

fn partner_menu_closed(mut coop: ResMut<Coop>) {
    coop.p2_menu = false;
}

/// The d-pad's potions for the second player (up: health, down: mana or the class's own), from their own bags.
#[allow(clippy::too_many_arguments)]
fn partner_potions(
    mut commands: Commands,
    time: Res<Time>,
    mut pc: ResMut<PartnerControls>,
    partner: Option<ResMut<Partner>>,
    mut st: ResMut<PartnerState>,
    mut hero: Query<(&mut Unit, &mut Auras, &Transform), With<PlayerTwo>>,
    vfxa: Res<VfxAssets>,
    mut sfx: MessageWriter<Sfx>,
    mut notes: MessageWriter<P2Note>,
) {
    st.potion_cd = (st.potion_cd - time.delta_secs()).max(0.0);
    let Some(mut partner) = partner else { return };
    let kind = if pc.c.take(Btn::Up) {
        Consumable::HealthPotion
    } else if pc.c.take(Btn::Down) {
        Consumable::ResourcePotion
    } else {
        return;
    };
    let Ok((mut unit, mut auras, tf)) = hero.single_mut() else { return };
    let c = &mut partner.0;
    let idx = c
        .bag
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.as_ref().map(|it| (i, it)))
        .filter(|(_, it)| it.kind == ItemKind::Use(kind) && it.req_level <= c.level)
        .max_by(|a, b| a.1.power.total_cmp(&b.1.power))
        .map(|(i, _)| i);
    let Some(i) = idx else {
        notes.write(P2Note::error(if kind == Consumable::HealthPotion { "Keine Heiltränke mehr." } else { "Keine Erfrischungstränke mehr." }));
        sfx.write(Sfx::ui("ui_error"));
        return;
    };
    let mut cd = st.potion_cd;
    match crate::loot::use_item(c, i, &mut unit, &mut auras, &mut cd) {
        Ok(_) => {
            sfx.write(Sfx::ui("potion"));
            vfx::aoe_burst(&mut commands, &vfxa, tf.translation, 1.2, if kind == Consumable::HealthPotion { School::Nature } else { School::Arcane }, 0.5);
        }
        Err(e) => {
            notes.write(P2Note::error(&e));
            sfx.write(Sfx::ui("ui_error"));
        }
    }
    st.potion_cd = cd;
}

// ---------------------------------------------------------------- left to itself

/// Without a second controller the hero follows the first player and fights beside them: the first player's foe (or
/// whoever fights the two of them), from close by or from a little off as their class fights, with the buttons of its
/// bar that are ready. A controller switched on takes over at once.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn partner_ai(
    time: Res<Time>,
    mut pc: ResMut<PartnerControls>,
    coop: Res<Coop>,
    partner: Option<Res<Partner>>,
    mut st: ResMut<PartnerState>,
    player: Query<(Entity, &Transform, &Unit, &Mover, &Target), (With<Player>, Without<PlayerTwo>)>,
    mut hero: Query<(Entity, &Transform, &Unit, &Caster, &mut Target, &Auras, &Mover), (With<PlayerTwo>, Without<Player>)>,
    foes: Query<(Entity, &Transform, &Unit, &Enemy), (Without<Player>, Without<PlayerTwo>)>,
    cam: Query<&PartnerCamera>,
    mut toasts: MessageWriter<Toast>,
) {
    let Some(partner) = partner else { return };
    if pc.driven(&coop) {
        st.ai = false;
        st.alone = 0.0;
        return;
    }
    st.ai = true;
    let dt = time.delta_secs();
    st.alone += dt;
    if st.alone > 2.5 && !st.told {
        st.told = true;
        toasts.write(Toast::info("Kein zweiter Controller: Spieler 2 folgt Euch und kämpft mit. Schaltet einen zweiten Controller ein, um selbst zu spielen."));
    }
    let (Ok((p1e, ptf, pu, pmv, ptarget)), Ok((pe, tf, u, caster, mut target, auras, mv)), Ok(cam)) = (player.single(), hero.single_mut(), cam.single()) else { return };
    pc.c.move_axis = Vec2::ZERO;
    if u.dead {
        return;
    }
    let c = &partner.0;
    // (life running low in a fight: a healing potion from its bags, as the d-pad would)
    let potion = |it: &crate::data::items::Item| it.kind == ItemKind::Use(Consumable::HealthPotion) && it.req_level <= c.level;
    if u.hp_frac() < 0.35 && u.in_combat() && st.potion_cd <= 0.0 && c.bag.iter().flatten().any(potion) {
        pc.c.tap(Btn::Up);
    }
    let here = tf.translation;
    let p1 = ptf.translation;
    // the foe: the first player's, once it fights; else whoever fights either of them near by
    let fighting = |e: Entity| foes.get(e).is_ok_and(|f| !f.2.dead && f.2.faction == Faction::Hostile && f.3.state == AiState::Chase);
    let foe = ptarget
        .0
        .filter(|t| fighting(*t) && foes.get(*t).is_ok_and(|f| f.1.translation.distance(p1) < 35.0))
        .or(target.0.filter(|t| fighting(*t) && foes.get(*t).is_ok_and(|f| f.1.translation.distance(here) < 35.0)))
        .or_else(|| {
            foes.iter()
                .filter(|f| !f.2.dead && f.3.state == AiState::Chase && f.3.target.is_some_and(|t| t == p1e || t == pe) && f.1.translation.distance(p1) < 30.0)
                .min_by(|a, b| a.1.translation.distance(here).total_cmp(&b.1.translation.distance(here)))
                .map(|f| f.0)
        });
    let mut want = Vec3::ZERO;
    if let Some((fe, ftf, fu, _)) = foe.and_then(|f| foes.get(f).ok()) {
        target.0 = Some(fe);
        let to = (ftf.translation - here).with_y(0.0);
        let dist = to.length() - fu.radius;
        // (close for blades and claws, a little off for the bow and the staff)
        let melee = c.class == Class::Warrior || classes::form_of(auras) != Form::Own;
        let reach = if melee { MELEE_RANGE - 0.6 } else { 11.0 };
        if dist > reach {
            want = to.normalize_or_zero() * ((dist - reach) / 2.0).clamp(0.4, 1.0);
        }
        // a button of the bar, now and then: ready, paid for, and the foe in its reach
        st.ai_t -= dt;
        if st.ai_t <= 0.0 && caster.casting.is_none() && caster.gcd <= 0.0 && !mv.mounted {
            let bar = current_bar(c, Some(auras));
            let usable = |a: Ab| {
                let d = def(a);
                let ready = c.knows(a) && d.level <= c.level && caster.cd(a) <= 0.0 && u.res + 0.01 >= cost_of(a, u);
                let reach = match d.target {
                    TargetMode::Enemy | TargetMode::Ground => dist <= d.range.max(MELEE_RANGE),
                    TargetMode::AroundSelf => dist <= 5.0,
                    TargetMode::Caster => false,
                };
                ready && reach
            };
            if let Some(i) = ai_slot(&bar, usable) {
                if i >= 8 {
                    pc.c.force(Btn::RB);
                } else if i >= 4 {
                    pc.c.force(Btn::LT);
                }
                pc.c.tap([Btn::RT, Btn::X, Btn::Y, Btn::B][i % 4]);
                st.ai_t = 0.45;
            }
        }
    } else {
        // follow: a little behind the first player, to their right
        let fwd = Vec3::new(pmv.yaw.sin(), 0.0, pmv.yaw.cos());
        let right = Vec3::new(-pmv.yaw.cos(), 0.0, pmv.yaw.sin());
        let spot = p1 + right * 2.4 - fwd * 1.6;
        let to = (spot - here).with_y(0.0);
        let d = to.length();
        if d > 1.2 && !pu.dead {
            want = to / d * (d / 3.0).clamp(0.35, 1.0);
        }
        if target.0.is_some_and(|t| !fighting(t)) {
            target.0 = None;
        }
    }
    pc.c.move_axis = stick_for(want, cam.0.yaw);
}

pub struct PartnerPlugin;

impl Plugin for PartnerPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<P2Note>()
            .init_resource::<PartnerState>()
            .add_systems(OnEnter(AppState::Loading), spawn_partner.after(crate::player::spawn_player).after(crate::world::spawn_world))
            .add_systems(
                Update,
                (partner_ai, partner_potions, partner_menu)
                    .chain()
                    .before(crate::combat::CombatSet::Act)
                    .run_if(in_state(AppState::Playing).and_then(in_world)),
            )
            .add_systems(Update, partner_move.in_set(crate::combat::CombatSet::Act).run_if(in_state(AppState::Playing).and_then(sim_running)))
            .add_systems(
                Update,
                (partner_death, partner_xp, partner_quests, partner_stable, partner_look)
                    .chain()
                    .after(crate::combat::CombatSet::React)
                    .run_if(in_state(AppState::Playing).and_then(sim_running)),
            )
            .add_systems(Update, partner_follow.after(crate::combat::CombatSet::React).run_if(in_state(AppState::Playing)))
            .add_systems(OnExit(PlayState::Menu), partner_menu_closed)
            .add_systems(PostUpdate, partner_camera.before(bevy::transform::TransformSystems::Propagate).run_if(in_state(AppState::Playing)))
            .add_plugins(hud::PartnerHudPlugin);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partner_levels_with_the_experience() {
        let mut c = Character::new(crate::save::COOP_B, "Zweite".into(), Class::Mage);
        let need = xp_to_next(1);
        let (levels, marks) = add_xp(&mut c, need - 1);
        assert!(levels.is_empty() && marks == 0 && c.level == 1);
        let (levels, _) = add_xp(&mut c, 1 + xp_to_next(2));
        assert_eq!(levels, vec![2, 3]);
        assert_eq!(c.level, 3);
        assert_eq!(c.xp, 0);
        // (at the highest level the experience turns into marks of ember)
        c.level = MAX_LEVEL;
        c.xp = 0;
        let (levels, marks) = add_xp(&mut c, 5100);
        assert!(levels.is_empty());
        assert_eq!((marks, c.xp), (2, 100));
    }

    #[test]
    fn stick_runs_where_asked_whichever_way_the_camera_looks() {
        for yaw in [0.0f32, 0.7, 2.0, -2.5] {
            let (fwd, right) = camera_basis(yaw);
            for dir in [Vec3::X, Vec3::Z, Vec3::new(-0.6, 0.0, 0.8)] {
                let s = stick_for(dir, yaw);
                let back = fwd * s.y + right * s.x;
                assert!(back.distance(dir) < 1e-4, "yaw {yaw} dir {dir:?} back {back:?}");
            }
        }
        assert!(stick_for(Vec3::X * 3.0, 0.4).length() <= 1.0 + 1e-5);
    }

    #[test]
    fn the_hero_alone_presses_the_first_ready_button() {
        let mut bar = [None; crate::data::abilities::BAR_SLOTS];
        bar[0] = Some(Ab::Fireball);
        bar[2] = Some(Ab::FireBlast);
        bar[4] = Some(Ab::Frostbolt);
        bar[9] = Some(Ab::Blink);
        assert_eq!(ai_slot(&bar, |_| true), Some(0));
        assert_eq!(ai_slot(&bar, |a| a != Ab::Fireball), Some(2));
        assert_eq!(ai_slot(&bar, |a| a == Ab::Frostbolt), Some(4));
        assert_eq!(ai_slot(&bar, |a| a == Ab::Blink), Some(9), "the third cluster's too");
        assert_eq!(ai_slot(&bar, |_| false), None);
    }
}
