//! Enemy spawning, AI (idle → aggro → chase → attack/cast → flee/evade), boss scripts, pets.

use super::auras::{Aura, AuraKind, Auras};
use super::projectile::{spawn_projectile, GroundEffect, ProjStyle, Projectile, Shape};
use super::{CombatSet, DamageDone, DamageMsg, Died, DmgKind, Faction, Pet, Player, Stats, Unit};
use crate::assets::Anim;
use crate::audio::Sfx;
use crate::data::abilities::Glyph;
use crate::data::enemies::{self, def, En, Family, Special};
use crate::data::spawns::CAMPS;
use crate::data::talents::TalentFlag;
use crate::data::{CharModel, Rank, ResourceKind, School};
use crate::models::{self, AnimCtl, Look, ProcAssets, Punch};
use crate::save::Character;
use crate::states::{sim_running, AppState};
use crate::ui::Toast;
use crate::util::*;
use crate::vfx::{self, Shake, VfxAssets};
use crate::world::props::Colliders;
use crate::world::terrain::{ground_height, Terrain};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AiState {
    Idle,
    Chase,
    Flee(f32),
    Evade,
    Dead,
}

#[derive(Clone, Debug)]
pub struct EnemyCast {
    pub name: &'static str,
    pub elapsed: f32,
    pub time: f32,
    pub kind: CastKind,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CastKind {
    Ranged,
    Heal,
    Web,
    /// an elite's healing of its whole pack (interrupt it!)
    GroupHeal,
    /// a master's great spell, long in the casting: interrupt it (a stun), or bear what it does
    Big(BigCast),
}

/// The masters' great spells.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BigCast {
    /// a broadside: everyone in the party is struck hard
    Broadside,
    /// the song of the deep: heals the singer, and calls the drowned
    DeepSong,
    /// the call of the deep: the drowned rise
    CallOfTheDeep,
    /// stoking the forge: the smith rages from then on
    Stoke,
    /// the first fire: everyone burns
    FirstFire,
    /// a quake: everyone struck and stunned a moment
    Quake,
    /// chains of souls: two of the party frozen fast
    SoulChains,
    /// the call of the throne: heals, and calls warriors of ice
    ThroneCall,
    /// a wave of curses: everyone poisoned
    CurseWave,
    /// the veil's song: heals, and calls a knight
    VeilSong,
    /// a wave of venom: everyone poisoned (nature)
    Venom,
    /// a dreadful roar: everyone struck and stunned a moment
    Roar,
    /// mending: the master heals a fifth of its life
    Mend,
}

impl BigCast {
    pub fn name(self) -> &'static str {
        match self {
            BigCast::Broadside => "Breitseite",
            BigCast::DeepSong => "Gesang der Tiefe",
            BigCast::CallOfTheDeep => "Ruf der Tiefe",
            BigCast::Stoke => "Esse anheizen",
            BigCast::FirstFire => "Urbrand",
            BigCast::Quake => "Erdbeben",
            BigCast::SoulChains => "Seelenfessel",
            BigCast::ThroneCall => "Ruf des Throns",
            BigCast::CurseWave => "Fluchwelle",
            BigCast::VeilSong => "Lied des Schleiers",
            BigCast::Venom => "Giftwelle",
            BigCast::Roar => "Schreckensgebrüll",
            BigCast::Mend => "Heilende Kraft",
        }
    }
}

/// The foes casting a long spell (one to be interrupted), and the seconds until the hero can interrupt again.
#[derive(Resource, Default)]
pub struct Casting {
    pub foes: Vec<Entity>,
    pub ready: f32,
}

/// Who casts what now; the hero's interruption coming ready again; and no master is held in a stun for long (it
/// breaks a spell, but a master shakes it off within half a second, an elite within one and a half).
fn track_casts(time: Res<Time>, mut casting: ResMut<Casting>, mut q: Query<(Entity, &Enemy, &Unit, &mut super::Auras)>) {
    casting.ready -= time.delta_secs();
    casting.foes.clear();
    for (e, en, u, mut auras) in &mut q {
        if u.dead {
            continue;
        }
        if en.cast.as_ref().is_some_and(|c| c.time >= 1.9 || matches!(c.kind, CastKind::Big(_))) {
            casting.foes.push(e);
        }
        let cap = match u.rank {
            Rank::Boss => 0.5,
            Rank::Elite | Rank::Rare => 1.5,
            _ => continue,
        };
        // (a polymorph is no stun-lock, as any blow breaks it: an elite stays a sheep as long as the spell says; only a
        // master, were one ever turned, would shake it off)
        for a in auras.0.iter_mut() {
            let held = match a.kind {
                super::AuraKind::Stun => true,
                super::AuraKind::Polymorph => u.rank == Rank::Boss,
                _ => false,
            };
            if held && a.remaining > cap {
                a.remaining = cap;
            }
            // (nor is a master held in roots for long: rooted for five or eight seconds at a time, every one of
            // them that fights hand to hand could be shot down from afar without a scratch)
            if u.rank == Rank::Boss && matches!(a.kind, super::AuraKind::Root) && a.remaining > 1.5 {
                a.remaining = 1.5;
            }
        }
    }
}

#[derive(Component)]
pub struct Enemy {
    pub id: En,
    pub camp: usize,
    pub home: Vec3,
    pub state: AiState,
    pub target: Option<Entity>,
    pub attack_cd: f32,
    pub special_cd: f32,
    pub special2_cd: f32,
    /// the master's great spell
    pub special3_cd: f32,
    /// a master's third trick (the Splitterlande)
    pub special4_cd: f32,
    /// its wardens: 0 not yet called, 1 called and guarding it, 2 fallen
    pub ward: u8,
    /// how long its wardens have guarded it: past `WARD_MAX` the shield breaks on its own
    pub ward_t: f32,
    pub wander_t: f32,
    pub wander_to: Option<Vec3>,
    pub cast: Option<EnemyCast>,
    pub fled: bool,
    pub phase: u32,
    pub corpse_t: f32,
    pub yaw: f32,
    pub enraged: bool,
    pub sheep: Option<Entity>,
    pub tagged: bool,
    /// melee wind-up timer (attack lands when it reaches 0)
    pub windup: f32,
    /// how long it has been walking home (caught on a corner, it is set home after a while)
    pub evade_t: f32,
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct AiCtx<'w> {
    vfxa: Res<'w, VfxAssets>,
    meshes: ResMut<'w, Assets<Mesh>>,
    rng: ResMut<'w, Rng>,
    sfx: MessageWriter<'w, Sfx>,
    toasts: MessageWriter<'w, Toast>,
    character: Res<'w, Character>,
    server: Res<'w, AssetServer>,
    pa: Res<'w, ProcAssets>,
    shake: ResMut<'w, Shake>,
}

#[derive(Component)]
pub struct PetAi {
    pub owner: Entity,
    pub target: Option<Entity>,
    pub attack_cd: f32,
    pub yaw: f32,
}

/// Golden safe zones during Malvoren's final phase.
#[derive(Component)]
pub struct EmberLight {
    pub radius: f32,
    pub life: f32,
}

#[derive(Resource, Default)]
pub struct Respawns(pub Vec<(usize, f32)>);

/// Player's aggro radius adjustment by level difference.
fn aggro_radius(base: f32, enemy_level: u32, player_level: u32) -> f32 {
    (base + (enemy_level as f32 - player_level as f32) * 1.3).clamp(5.0, 28.0)
}

pub fn spawn_enemy(
    commands: &mut Commands,
    server: &AssetServer,
    pa: &ProcAssets,
    meshes: &mut Assets<Mesh>,
    id: En,
    level: u32,
    pos: Vec3,
    camp: usize,
) -> Entity {
    let d = def(id);
    let hp = enemies::base_hp(level) * d.hp * d.rank.hp_mult();
    let hit = enemies::base_hit(level) * d.dmg * d.rank.dmg_mult() * d.attack_speed / 2.0;
    let mut stats = Stats::default();
    stats.power = hit;
    stats.armor = level as f32 * 12.0 * d.armor;
    stats.weapon_min = hit * 0.85;
    stats.weapon_max = hit * 1.15;
    stats.weapon_speed = d.attack_speed;
    stats.power = 0.0;
    stats.spell_base = hit;
    stats.crit = 5.0;
    let (radius, height) = match d.model {
        CharModel::Spider => (1.2 * d.scale, 1.4 * d.scale),
        CharModel::Bear => (1.3 * d.scale, 2.0 * d.scale),
        CharModel::Worm => (1.4 * d.scale, 2.6 * d.scale),
        CharModel::Slime => (0.8 * d.scale, 1.2 * d.scale),
        CharModel::Boar | CharModel::Wolf => (0.8 * d.scale, 1.3 * d.scale),
        CharModel::Yeti | CharModel::Treant => (1.1 * d.scale, 3.0 * d.scale),
        CharModel::Elemental | CharModel::Wisp => (0.9 * d.scale, 2.6 * d.scale),
        CharModel::Troll | CharModel::Colossus => (1.2 * d.scale, 3.0 * d.scale),
        CharModel::Dragon => (2.2 * d.scale, 3.6 * d.scale),
        CharModel::Centipede | CharModel::Crab | CharModel::Toad => (0.9 * d.scale, 1.1 * d.scale),
        CharModel::Bat => (0.6 * d.scale, 1.9 * d.scale),
        CharModel::Raptor => (0.8 * d.scale, 1.5 * d.scale),
        CharModel::Triceratops | CharModel::Stegosaurus | CharModel::Ankylosaurus | CharModel::Parasaur => (1.6 * d.scale, 2.4 * d.scale),
        CharModel::Trex => (1.9 * d.scale, 3.4 * d.scale),
        CharModel::Beetle | CharModel::HiveBug | CharModel::Slug | CharModel::Crocodile => (1.3 * d.scale, 1.6 * d.scale),
        CharModel::CrystalDragon => (2.4 * d.scale, 3.6 * d.scale),
        CharModel::Octopus | CharModel::AntQueen | CharModel::Lion => (1.1 * d.scale, 1.8 * d.scale),
        CharModel::Mantis => (1.0 * d.scale, 2.0 * d.scale),
        CharModel::Ant | CharModel::Compy => (0.7 * d.scale, 1.0 * d.scale),
        CharModel::Pteranodon | CharModel::Crow | CharModel::Owl | CharModel::Wasp | CharModel::Stingray | CharModel::Jellyfish | CharModel::Eel
        | CharModel::GasDragonling | CharModel::CrystalDragonling | CharModel::VoidDragonling | CharModel::Shark | CharModel::Firefly => (0.7 * d.scale, 2.2 * d.scale),
        CharModel::SeaTurtle | CharModel::HermitCrab | CharModel::Fox | CharModel::Ibex => (0.9 * d.scale, 1.5 * d.scale),
        CharModel::Plesiosaur | CharModel::OrbWeaver | CharModel::Deer => (1.3 * d.scale, 2.2 * d.scale),
        CharModel::Mammoth => (1.7 * d.scale, 3.2 * d.scale),
        CharModel::Brachiosaur => (2.2 * d.scale, 4.4 * d.scale),
        _ => (0.6 * d.scale, 2.0 * d.scale),
    };
    let mut rng = Rng::new((pos.x * 13.0 + pos.z * 7.0) as u64 ^ camp as u64);
    let yaw = rng.range(0.0, 6.28);
    let e = commands
        .spawn((
            Enemy {
                id,
                camp,
                home: pos,
                state: AiState::Idle,
                target: None,
                attack_cd: 1.0,
                special_cd: rng.range(4.0, 8.0),
                special2_cd: rng.range(8.0, 12.0),
                special3_cd: rng.range(16.0, 22.0),
                special4_cd: rng.range(12.0, 16.0),
                ward: 0,
                ward_t: 0.0,
                wander_t: rng.range(1.0, 6.0),
                wander_to: None,
                cast: None,
                fled: false,
                phase: 0,
                corpse_t: 0.0,
                yaw,
                enraged: false,
                sheep: None,
                tagged: false,
                windup: 0.0,
                evade_t: 0.0,
            },
            Unit {
                name: d.name.to_string(),
                level,
                faction: Faction::Hostile,
                hp,
                max_hp: hp,
                res: 0.0,
                max_res: 0.0,
                res_kind: ResourceKind::None,
                rank: d.rank,
                family: d.family,
                dead: false,
                radius,
                height,
                combat_timer: 99.0,
                recent_damage: 0.0,
            },
            stats,
            Auras::default(),
            super::Threat::default(),
            // (thrown back by the shaman's thunderstorm)
            crate::player::Knockback::default(),
            AnimCtl { rate: 1.0, ..default() },
            Punch::default(),
            Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(yaw)),
            Visibility::default(),
            DespawnOnExit(AppState::Playing),
        ))
        .id();
    let look = Look {
        show: d.weapons.iter().map(|s| s.to_string()).collect(),
        tint: d.tint.map(srgb_hex),
        glow: d.glow.map(|g| lin_hex(g) * 1.5),
        ghost: matches!(id, En::Widow | En::IceWraith),
        skin: crate::data::enemies::skin(id),
        gear: None,
    };
    models::spawn_visual(commands, server, e, d.model, d.scale, look, pa, meshes);
    // (the shadow lord trails dark smoke and violet sparks)
    if id == En::Vael {
        commands.entity(e).try_insert(crate::magic::spells::Aura { school: School::Shadow, size: 1.0, lift: 1.5 });
    }
    e
}

/// Which camps have their foes out in the world (only those near the hero: a camp far away costs nothing).
#[derive(Resource, Default)]
pub struct CampStream {
    pub loaded: Vec<bool>,
    tick: f32,
}

/// Closer than this, a camp's foes are out; farther than the other, they go home (unless they are fighting).
const CAMP_LOAD: f32 = 175.0;
const CAMP_UNLOAD: f32 = 235.0;

fn spawn_all_enemies(mut commands: Commands) {
    commands.insert_resource(CampStream { loaded: vec![false; CAMPS.len()], tick: 0.0 });
    commands.insert_resource(Respawns::default());
}

/// Bring out the foes of the camps the hero comes near, and send home those of the camps left far behind.
#[allow(clippy::too_many_arguments)]
fn stream_camps(
    mut commands: Commands,
    time: Res<Time>,
    mut stream: ResMut<CampStream>,
    mut respawns: ResMut<Respawns>,
    server: Res<AssetServer>,
    pa: Res<ProcAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    terrain: Res<Terrain>,
    mut rng: ResMut<Rng>,
    player: Query<&Transform, With<Player>>,
    foes: Query<(Entity, &Enemy, &Unit)>,
) {
    stream.tick -= time.delta_secs();
    if stream.tick > 0.0 {
        return;
    }
    stream.tick = 0.4;
    let Ok(ptf) = player.single() else { return };
    let p = Vec2::new(ptf.translation.x, ptf.translation.z);
    if stream.loaded.len() != CAMPS.len() {
        stream.loaded = vec![false; CAMPS.len()];
    }
    // (a few camps at a time, the nearest first, so that coming over a hill does not stall a frame)
    let mut want: Vec<(f32, usize)> = CAMPS.iter().enumerate().filter(|(ci, _)| !stream.loaded[*ci]).map(|(ci, c)| (c.center.distance(p) - c.radius, ci)).filter(|x| x.0 < CAMP_LOAD).collect();
    want.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    for (_, ci) in want.into_iter().take(3) {
        let camp = &CAMPS[ci];
        let alive = foes.iter().filter(|f| f.1.camp == ci && !f.2.dead).count() as u32;
        // (Emberdawn: the open land fuller, and now and then a camp of champions)
        let count = camp_count(camp);
        let champions = (camp.count > 1 && alive == 0 && rng.chance(0.08)).then(|| *rng.pick(&crate::data::dungeons::EliteKind::CHAMPION));
        for k in alive..count {
            let pos = camp_position(camp, &terrain, &mut rng);
            let level = rng.int(camp.level.0 as i32, camp.level.1 as i32) as u32;
            let e = spawn_enemy(&mut commands, &server, &pa, &mut meshes, camp.enemy, level, pos, ci);
            if let Some(kind) = champions {
                if k < 3 {
                    crate::dungeon::make_champion(&mut commands, e, camp.enemy, kind, 1.0, 1.0, &mut rng);
                }
            }
        }
        respawns.0.retain(|r| r.0 != ci);
        stream.loaded[ci] = true;
    }
    for (ci, camp) in CAMPS.iter().enumerate() {
        if !stream.loaded[ci] || camp.center.distance(p) - camp.radius < CAMP_UNLOAD {
            continue;
        }
        let members: Vec<(Entity, bool)> = foes.iter().filter(|f| f.1.camp == ci).map(|f| (f.0, !f.2.dead && f.1.state != AiState::Idle)).collect();
        if members.iter().any(|m| m.1) {
            continue;
        }
        for (e, _) in members {
            commands.entity(e).try_despawn();
        }
        respawns.0.retain(|r| r.0 != ci);
        stream.loaded[ci] = false;
    }
}

fn camp_position(camp: &crate::data::spawns::Camp, terrain: &Terrain, rng: &mut Rng) -> Vec3 {
    for _ in 0..20 {
        let off = rng.in_circle(camp.radius);
        let p = camp.center + off;
        let ok = crate::world::walkable_at(&terrain, p);
        if ok {
            return Vec3::new(p.x, ground_height(terrain, p.x, p.y), p.y);
        }
    }
    Vec3::new(camp.center.x, ground_height(terrain, camp.center.x, camp.center.y), camp.center.y)
}

fn respawn_system(
    mut commands: Commands,
    time: Res<Time>,
    mut respawns: ResMut<Respawns>,
    server: Res<AssetServer>,
    pa: Res<ProcAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    terrain: Res<Terrain>,
    mut rng: ResMut<Rng>,
    player: Query<&Transform, With<Player>>,
    stream: Res<CampStream>,
) {
    let dt = time.delta_secs();
    let ppos = player.single().map(|t| t.translation).unwrap_or(Vec3::ZERO);
    let mut ready = Vec::new();
    for r in respawns.0.iter_mut() {
        r.1 -= dt;
        if r.1 <= 0.0 {
            ready.push(r.0);
        }
    }
    respawns.0.retain(|r| r.1 > 0.0);
    for ci in ready {
        if !stream.loaded.get(ci).copied().unwrap_or(false) {
            continue;
        }
        let camp = &CAMPS[ci];
        let pos = camp_position(camp, &terrain, &mut rng);
        if pos.distance(ppos) < 22.0 {
            // don't pop in next to the player – try again soon
            respawns.0.push((ci, 8.0));
            continue;
        }
        let level = rng.int(camp.level.0 as i32, camp.level.1 as i32) as u32;
        spawn_enemy(&mut commands, &server, &pa, &mut meshes, camp.enemy, level, pos, ci);
    }
}

/// How many foes a camp holds (Emberdawn 3.1: two thirds more than in Emberwake, so that the land is full of packs; a
/// lone one stays alone).
pub fn camp_count(camp: &crate::data::spawns::Camp) -> u32 {
    if camp.count <= 1 { camp.count } else { camp.count + (camp.count * 2).div_ceil(3) }
}

/// Pick the unit an enemy should attack: player or the player's pet.
/// Whom an enemy notices first: the wolf with the alpha talent, else the nearest of the hero and their companions.
fn pick_target(e_pos: Vec3, player: (Entity, Vec3, bool), pets: &[(Entity, Vec3, bool)], party: &[(Entity, Vec3, bool)], alpha: bool) -> Option<(Entity, Vec3)> {
    if alpha {
        if let Some(p) = pets.iter().find(|p| p.2 && p.1.distance(e_pos) < 25.0) {
            return Some((p.0, p.1));
        }
    }
    let near = std::iter::once(player)
        .chain(party.iter().copied())
        .filter(|p| p.2)
        .min_by(|a, b| a.1.distance_squared(e_pos).partial_cmp(&b.1.distance_squared(e_pos)).unwrap_or(std::cmp::Ordering::Equal));
    if let Some(p) = near {
        return Some((p.0, p.1));
    }
    pets.iter().find(|p| p.2).map(|p| (p.0, p.1))
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn enemy_ai(
    mut commands: Commands,
    time: Res<Time>,
    terrain: Res<Terrain>,
    colliders: Option<Res<Colliders>>,
    mut enemies: Query<(Entity, &mut Enemy, &mut Transform, &mut Unit, &Stats, &mut AnimCtl, &Auras, Option<&crate::models::Far>, &mut super::Threat, Option<&mut crate::player::Knockback>), (Without<Player>, Without<Pet>, Without<crate::party::Companion>, Without<crate::dungeon::Feeder>)>,
    player: Query<(Entity, &Transform, &Unit), (With<Player>, Without<Enemy>)>,
    pets: Query<(Entity, &Transform, &Unit, Has<crate::party::Companion>), (Or<(With<Pet>, With<crate::party::Companion>)>, Without<Enemy>, Without<Player>)>,
    second: Query<(Entity, &Transform, &Unit), (With<crate::combat::PlayerTwo>, Without<Enemy>, Without<Player>)>,
    mut dmg: MessageWriter<DamageMsg>,
    mut aura_q: Query<&mut Auras, Without<Enemy>>,
    mut ctx: AiCtx,
    mut boss_adds: Local<Vec<(En, u32, Vec3)>>,
    trail: Res<crate::party::Trail>,
) {
    let dt = time.delta_secs();
    let vfxa: &VfxAssets = &ctx.vfxa;
    let character: &Character = &ctx.character;
    let server: &AssetServer = &ctx.server;
    let pa: &ProcAssets = &ctx.pa;
    let mut meshes: &mut Assets<Mesh> = &mut ctx.meshes;
    let mut rng: &mut Rng = &mut ctx.rng;
    let mut sfx = &mut ctx.sfx;
    let mut toasts = &mut ctx.toasts;
    let mut shake: &mut Shake = &mut ctx.shake;
    let Ok((pe, ptf, pu)) = player.single() else { return };
    let ppos = ptf.translation;
    // (the hero's allies: pets, and the companions in their party)
    let pets_v: Vec<(Entity, Vec3, bool)> = pets.iter().filter(|x| !x.3).map(|(e, t, u, _)| (e, t.translation, !u.dead)).collect();
    // (and, in a game for two, the second player's hero: a foe goes for them as for the first)
    let party_v: Vec<(Entity, Vec3, bool)> = pets.iter().filter(|x| x.3).map(|(e, t, u, _)| (e, t.translation, !u.dead)).chain(second.iter().map(|(e, t, u)| (e, t.translation, !u.dead))).collect();
    let allies_v: Vec<(Entity, Vec3, bool)> = pets_v.iter().chain(party_v.iter()).copied().collect();
    let alpha = crate::combat::abilities::talent_flag(&character, TalentFlag::AlphaWolf);
    // positions of all enemies for social pulls / separation
    let snapshot: Vec<(Entity, Vec3, usize, Family, bool)> = enemies.iter().filter(|x| x.2.translation.distance(ppos) < 120.0).map(|(e, en, t, u, ..)| (e, t.translation, en.camp, u.family, u.dead || en.state != AiState::Idle)).collect();
    let mut pulls: Vec<Entity> = Vec::new();

    for (e, mut en, mut tf, mut unit, stats, mut anim, auras, far, mut threat, mut knock) in &mut enemies {
        let d = def(en.id);
        if far.is_some_and(|f| f.0) && en.state == AiState::Idle {
            continue;
        }
        if unit.dead {
            en.state = AiState::Dead;
            anim.dead = true;
            anim.speed = 0.0;
            continue;
        }
        let pos = tf.translation;
        let stunned = auras.stunned();
        let rooted = auras.rooted();
        let poly = auras.polymorphed();
        anim.in_combat = en.state != AiState::Idle;
        en.attack_cd -= dt;
        en.special_cd -= dt;
        en.special2_cd -= dt;
        en.special3_cd -= dt;
        en.special4_cd -= dt;
        if stunned && en.cast.is_some() {
            en.cast = None;
            anim.hold = None;
        }
        // polymorph visuals
        if poly && en.sheep.is_none() {
            let sheep = models::build_creature(&mut commands, &pa, &mut meshes, CharModel::Sheep, 1.0, &Look { show: vec![], tint: None, glow: None, ghost: false, skin: 0, gear: None });
            commands.entity(e).add_child(sheep);
            en.sheep = Some(sheep);
            commands.entity(e).try_insert(crate::ui::HideVisual(true));
        } else if !poly && en.sheep.is_some() {
            if let Some(s) = en.sheep.take() {
                commands.entity(s).try_despawn();
            }
            commands.entity(e).try_insert(crate::ui::HideVisual(false));
        }
        let speed_mult = auras.speed_mult();
        let mut desired_vel = Vec3::ZERO;
        let mut face: Option<Vec3> = None;

        // ------------------------------------------------ choose behaviour
        let tgt = pick_target(pos, (pe, ppos, !pu.dead), &pets_v, &party_v, alpha);
        match en.state {
            AiState::Idle => {
                unit.hp = (unit.hp + unit.max_hp * 0.2 * dt).min(unit.max_hp);
                // aggro check
                if let Some((te, tp)) = tgt {
                    let r = aggro_radius(d.aggro, unit.level, character.level);
                    // (and not through a dungeon's walls)
                    let near = tp.distance(pos) < r && (pos.y - tp.y).abs() < 12.0 && crate::world::in_sight(pos, tp);
                    if (near || unit.combat_timer < 0.5) && !poly {
                        en.state = AiState::Chase;
                        en.target = Some(te);
                        threat.add(te, 1.0);
                        en.attack_cd = en.attack_cd.max(0.4);
                        if d.social {
                            pulls.push(e);
                        }
                        sfx.write(Sfx::at(match unit.family {
                            Family::Beast => "aggro_beast",
                            Family::Slime => "slime",
                            Family::Undead => "death_skeleton",
                            _ => "aggro_humanoid",
                        }, pos));
                        if unit.rank == Rank::Boss {
                            sfx.write(Sfx::at("boss_roar", pos));
                            toasts.write(Toast::boss(&unit.name));
                        }
                    }
                }
                if en.state == AiState::Idle {
                    en.wander_t -= dt;
                    if en.wander_t <= 0.0 && unit.rank != Rank::Boss {
                        en.wander_t = rng.range(4.0, 9.0);
                        let off = rng.in_circle(7.0);
                        en.wander_to = Some(en.home + Vec3::new(off.x, 0.0, off.y));
                    }
                    if let Some(w) = en.wander_to {
                        let to = (w - pos).with_y(0.0);
                        if to.length() < 0.5 {
                            en.wander_to = None;
                        } else {
                            desired_vel = to.normalize() * d.move_speed * 0.3;
                        }
                    }
                }
            }
            AiState::Chase => {
                // target validity
                // (whoever has made the most threat, among those still standing and not run far off)
                let valid = |t: Entity| -> Option<Vec3> {
                    let p = if t == pe {
                        (!pu.dead).then_some(ppos)
                    } else {
                        allies_v.iter().find(|a| a.0 == t && a.2).map(|a| a.1)
                    }?;
                    (p.distance(pos) < 70.0).then_some(p)
                };
                let t_info = threat.pick(en.target, valid).or_else(|| en.target.and_then(|t| valid(t).map(|p| (t, p))));
                let t_info = t_info.or(tgt);
                let leash = if unit.rank == Rank::Boss { 70.0 } else { 48.0 };
                if t_info.is_none() || pos.distance(en.home) > leash {
                    en.state = AiState::Evade;
                    en.cast = None;
                    anim.hold = None;
                } else if let Some((te, tp)) = t_info {
                    en.target = Some(te);
                    // flee at low health
                    if d.flees && !en.fled && unit.hp_frac() < 0.2 {
                        en.fled = true;
                        en.state = AiState::Flee(4.0);
                        toasts.write(Toast::emote(&format!("{} versucht zu fliehen!", unit.name)));
                        continue_flee(&mut desired_vel, pos, tp, d.move_speed);
                    }
                    let to = (tp - pos).with_y(0.0);
                    let dist = to.length();
                    let dir = to.normalize_or_zero();
                    face = Some(dir);
                    let reach = d.attack_range + unit.radius + 0.6;
                    let ranged = d.ranged.as_ref();
                    let want_range = if let Some(r) = ranged { r.range * 0.75 } else { reach * 0.85 };
                    // boss & special scripts
                    if en.cast.is_none() && !stunned && !poly {
                        boss_script(&mut commands, e, &mut en, &unit, stats, pos, tp, te, &vfxa, &mut meshes, &mut rng, &mut sfx, &mut toasts, &mut boss_adds, &mut anim, &mut shake);
                    }
                    if let Some(c) = en.cast.as_mut() {
                        c.elapsed += dt;
                        if c.elapsed >= c.time {
                            let kind = c.kind;
                            en.cast = None;
                            anim.hold = None;
                            anim.trigger(Anim::CastRelease);
                            if let Some(r) = ranged {
                                match kind {
                                    CastKind::Ranged => {
                                        let amount = stats.spell_base * r.coef * rng.range(0.9, 1.1);
                                        let style = if r.school == School::Physical { ProjStyle::Arrow } else { ProjStyle::Bolt };
                                        spawn_projectile(&mut commands, &vfxa, Projectile {
                                            src: e, target: te, speed: 26.0, school: r.school, amount, crit: false, kind: DmgKind::Direct,
                                            aura: None, splash: 0.0, age: 0.0, arc: 0.6, start: pos + Vec3::Y * unit.height * 0.7 + dir * 0.6, style,
                                        });
                                        sfx.write(Sfx::at(if r.school == School::Physical { "crossbow" } else { "launch_shadow" }, pos));
                                    }
                                    CastKind::Heal => {
                                        dmg.write(DamageMsg { src: Some(e), dst: e, amount: unit.max_hp * 0.25, school: School::Nature, kind: DmgKind::Heal, crit: false, quiet: false });
                                        vfx::aoe_burst(&mut commands, &vfxa, pos, 2.0, School::Nature, 0.6);
                                    }
                                    _ => {}
                                }
                            }
                            if kind == CastKind::Web {
                                if let Ok(mut a) = aura_q.get_mut(te) {
                                    a.apply(Aura::new("web", "Netz", AuraKind::Root, 2.5, School::Nature, Glyph::Web, false).from(e));
                                }
                                vfx::impact(&mut commands, &vfxa, tp + Vec3::Y, School::Physical, 0.7);
                                sfx.write(Sfx::at("spider", tp));
                            }
                            if kind == CastKind::GroupHeal {
                                // (the whole pack about the healer)
                                for (oe, op, ..) in &snapshot {
                                    if op.distance(pos) < 18.0 {
                                        dmg.write(DamageMsg { src: Some(e), dst: *oe, amount: unit.max_hp * 0.22, school: School::Nature, kind: DmgKind::Heal, crit: false, quiet: false });
                                    }
                                }
                                vfx::aoe_burst(&mut commands, &vfxa, pos, 8.0, School::Nature, 1.0);
                            }
                            if let CastKind::Big(b) = kind {
                                let hit = stats.weapon_max.max(stats.spell_base);
                                big_cast(b, &mut commands, e, &unit, pos, hit, &allies_v, (pe, ppos, !pu.dead), &mut dmg, &mut aura_q, &mut boss_adds, &mut rng, &vfxa, &mut toasts, &mut shake);
                            }
                            en.attack_cd = d.attack_speed;
                        }
                    } else if !stunned && !poly {
                        let blind = pos.x > 2200.0 && !crate::world::in_sight(pos, tp);
                        if dist > want_range || blind {
                            // (round a corner of a dungeon: by the hero's trail)
                            let way = if pos.x > 2200.0 { trail.waypoint(pos, tp) } else { None };
                            desired_vel = way.map(|w| (w - pos).with_y(0.0).normalize_or_zero()).unwrap_or(dir) * d.move_speed;
                        } else if let Some(r) = ranged {
                            if en.attack_cd <= 0.0 {
                                // occasionally heal / web
                                let kind = if d.special == Special::Heal && unit.hp_frac() < 0.6 && rng.chance(0.4) {
                                    CastKind::Heal
                                } else {
                                    CastKind::Ranged
                                };
                                en.cast = Some(EnemyCast { name: if kind == CastKind::Heal { "Heilung" } else { r.name }, elapsed: 0.0, time: r.cast, kind });
                                // (a caster writes its circle before its hands, as the player does)
                                if r.school != School::Physical || kind == CastKind::Heal {
                                    let school = if kind == CastKind::Heal { School::Nature } else { r.school };
                                    vfx::hand_sigil_on(&mut commands, e, Vec3::new(0.0, unit.height * 0.65, 0.75), school, r.cast * 0.9, r.cast + 0.2, 1.2 + unit.radius * 0.4);
                                }
                                anim.hold = Some(if r.school == School::Physical { Anim::Aim } else { Anim::CastLoop });
                            }
                        } else if en.windup > 0.0 {
                            en.windup -= dt;
                            if en.windup <= 0.0 {
                                en.windup = 0.0;
                                if dist <= reach + 1.2 {
                                    let crit = rng.chance(0.05);
                                    let mut amount = rng.range(stats.weapon_min, stats.weapon_max) * if crit { 1.6 } else { 1.0 };
                                    if en.enraged {
                                        amount *= 1.4;
                                    }
                                    dmg.write(DamageMsg::new(e, te, amount, d.school, DmgKind::Melee, crit));
                                    // (the blow is seen: a sweep of dark red where it lands)
                                    let (at, f, r, tilt) = (pos + Vec3::Y * (unit.height * 0.55), dir, unit.radius + 0.9, rng.range(-0.8, 0.8));
                                    crate::magic::with(&mut commands, move |m| m.slash(at, f, r, tilt, 0.85, 0.24, crate::magic::spells::BLOOD, 0.1));
                                    sfx.write(Sfx::at(if rng.chance(0.5) { "hit_1" } else { "hit_2" }, tp));
                                    match d.special {
                                        Special::Bite if rng.chance(0.25) => {
                                            if let Ok(mut a) = aura_q.get_mut(te) {
                                                a.apply(Aura::new("bleed", "Blutung", AuraKind::Dot(amount * 0.2), 6.0, School::Physical, Glyph::Drop, false).from(e));
                                            }
                                        }
                                        Special::Poison if rng.chance(0.3) => {
                                            if let Ok(mut a) = aura_q.get_mut(te) {
                                                a.apply(Aura::new("poison", "Skorpiongift", AuraKind::Dot(amount * 0.25), 8.0, School::Nature, Glyph::Drop, false).from(e));
                                            }
                                        }
                                        _ => {}
                                    }
                                }
                            }
                        } else if en.attack_cd <= 0.0 && dist <= reach + 0.5 {
                            // telegraphed swing: animation first, damage after a short wind-up
                            en.attack_cd = d.attack_speed * if en.enraged { 0.7 } else { 1.0 };
                            en.windup = if unit.rank == Rank::Normal { 0.38 } else { 0.5 };
                            anim.trigger(*rng.pick(&[Anim::AttackA, Anim::AttackB, Anim::Attack2H]));
                            if matches!(unit.family, Family::Beast) {
                                sfx.write(Sfx::at("swing_1", pos));
                            }
                        }
                        // specials for normal enemies
                        if en.special_cd <= 0.0 {
                            match d.special {
                                Special::Web if dist < 22.0 => {
                                    en.special_cd = rng.range(9.0, 13.0);
                                    en.cast = Some(EnemyCast { name: "Netz", elapsed: 0.0, time: 1.0, kind: CastKind::Web });
                                    anim.hold = Some(Anim::CastLoop);
                                }
                                Special::FireNova => {
                                    en.special_cd = rng.range(8.0, 11.0);
                                    let mut g = GroundEffect::new(e, Faction::Hostile, pos, 5.5, stats.spell_base * 1.4, School::Fire);
                                    g.delay = 1.6;
                                    g.telegraph = Some(vfx::telegraph(&mut commands, &vfxa, &mut meshes, pos, Shape::Circle, 5.5, 1.6));
                                    commands.spawn((g, DespawnOnExit(AppState::Playing)));
                                    sfx.write(Sfx::at("telegraph", pos));
                                }
                                Special::Slam if dist < 6.0 => {
                                    en.special_cd = rng.range(9.0, 12.0);
                                    let fdir = Vec2::new(dir.x, dir.z);
                                    let mut g = GroundEffect::new(e, Faction::Hostile, pos, 7.0, stats.weapon_max * 1.8, School::Physical);
                                    g.shape = Shape::Cone(fdir, 0.6);
                                    g.delay = 1.3;
                                    g.knockback = 9.0;
                                    g.telegraph = Some(vfx::telegraph(&mut commands, &vfxa, &mut meshes, pos, g.shape, 7.0, 1.3));
                                    commands.spawn((g, DespawnOnExit(AppState::Playing)));
                                    anim.trigger(Anim::Attack2H);
                                    sfx.write(Sfx::at("telegraph", pos));
                                }
                                Special::Pounce if dist > 6.0 && dist < 16.0 => {
                                    en.special_cd = rng.range(10.0, 14.0);
                                    // (a push that carries it for a moment; set as this frame's speed alone, the
                                    // leap was over before it could be seen)
                                    match knock.as_mut() {
                                        Some(k) => k.0 = dir * d.move_speed * 3.0,
                                        None => desired_vel = dir * d.move_speed * 3.0,
                                    }
                                }
                                _ => {
                                    en.special_cd = 3.0;
                                }
                            }
                        }
                    }
                }
            }
            AiState::Flee(t) => {
                let left = t - dt;
                en.state = if left <= 0.0 { AiState::Chase } else { AiState::Flee(left) };
                continue_flee(&mut desired_vel, pos, ppos, d.move_speed * 0.85);
            }
            AiState::Evade => {
                threat.clear();
                let to = (en.home - pos).with_y(0.0);
                unit.hp = (unit.hp + unit.max_hp * 0.5 * dt).min(unit.max_hp);
                en.target = None;
                en.phase = 0;
                en.enraged = false;
                en.ward = 0;
                en.ward_t = 0.0;
                en.fled = false;
                en.evade_t += dt;
                // (it walks home in a straight line: caught on a wall's corner it would stay there for good, healing
                // and out of reach of every blow, and a master so caught would close its dungeon. After a while it
                // is simply home.)
                if to.length() >= 1.0 && en.evade_t > 8.0 {
                    tf.translation = en.home;
                }
                if to.length() < 1.0 || en.evade_t > 8.0 {
                    en.evade_t = 0.0;
                    en.state = AiState::Idle;
                    unit.hp = unit.max_hp;
                    unit.combat_timer = 99.0;
                } else {
                    desired_vel = to.normalize() * d.move_speed * 1.6;
                }
            }
            AiState::Dead => {}
        }

        // ------------------------------------------------ movement
        if rooted || stunned {
            desired_vel = Vec3::ZERO;
        }
        if poly {
            // sheep wander
            desired_vel = Vec3::new((time.elapsed_secs() * 0.7 + e.index().index() as f32).sin(), 0.0, (time.elapsed_secs() * 0.5).cos()) * 1.2;
            face = Some(desired_vel.normalize_or_zero());
        }
        desired_vel *= speed_mult;
        // (thrown back: carried along, stunned or not, and the push dies away; a master stands firm)
        if let Some(k) = knock.as_mut() {
            if unit.rank == Rank::Boss {
                k.0 = Vec3::ZERO;
            } else if k.0.length_squared() > 0.01 {
                desired_vel += k.0;
                k.0 *= (1.0 - 6.0 * dt).max(0.0);
            }
        }
        // separation from other enemies
        for (oe, op, ..) in &snapshot {
            if *oe == e {
                continue;
            }
            let dd = (pos - *op).with_y(0.0);
            let l = dd.length();
            if l < unit.radius * 1.6 && l > 0.01 {
                desired_vel += dd / l * 2.0;
            }
        }
        let mut np = Vec2::new(pos.x + desired_vel.x * dt, pos.z + desired_vel.z * dt);
        if let Some(col) = &colliders {
            np = col.resolve(np, unit.radius * 0.6);
        }
        // (blocked: slide along the wall instead, as far as one of the two ways lets it)
        if crate::world::walkable_at(&terrain, np) {
            tf.translation.x = np.x;
            tf.translation.z = np.y;
        } else if crate::world::walkable_at(&terrain, Vec2::new(np.x, pos.z)) {
            tf.translation.x = np.x;
        } else if crate::world::walkable_at(&terrain, Vec2::new(pos.x, np.y)) {
            tf.translation.z = np.y;
        }
        tf.translation.y = ground_height(&terrain, tf.translation.x, tf.translation.z);
        let fd = face.unwrap_or(desired_vel);
        if fd.length() > 0.1 {
            let ty = fd.x.atan2(fd.z);
            en.yaw += wrap_angle(ty - en.yaw) * (8.0 * dt).min(1.0);
        }
        tf.rotation = Quat::from_rotation_y(en.yaw);
        anim.speed = Vec2::new(desired_vel.x, desired_vel.z).length();
    }

    // social aggro: pull idle allies of the same camp nearby
    if !pulls.is_empty() {
        let pulled: Vec<Entity> = snapshot
            .iter()
            .filter(|(oe, op, oc, of, busy)| {
                !busy && pulls.iter().any(|p| {
                    snapshot.iter().find(|s| s.0 == *p).is_some_and(|s| s.2 == *oc && s.3 == *of && s.1.distance(*op) < 12.0 && s.0 != *oe)
                })
            })
            .map(|s| s.0)
            .collect();
        for oe in pulled {
            if let Ok((_, mut oen, _, mut ou, ..)) = enemies.get_mut(oe) {
                if oen.state == AiState::Idle {
                    oen.state = AiState::Chase;
                    oen.target = Some(pe);
                    ou.combat_timer = 0.0;
                }
            }
        }
    }
    // spawn boss adds requested by scripts
    for (id, lvl, p) in boss_adds.drain(..) {
        let add = spawn_enemy(&mut commands, &server, &pa, &mut meshes, id, lvl, p, usize::MAX);
        commands.entity(add).try_insert((AddSpawn, BossAdd));
    }
}

/// Called by a master in its fight: gone again when the fight is given up (it would otherwise wait at the master's
/// side, and the next try would add its own on top).
#[derive(Component)]
pub struct BossAdd;

fn boss_adds_leave(mut commands: Commands, q: Query<(Entity, &Enemy, &Unit), With<BossAdd>>) {
    for (e, en, u) in &q {
        if en.state == AiState::Evade && !u.dead {
            // (they fade as their master's other summons do: a hard despawn left other systems' commands dangling)
            commands.entity(e).try_insert(crate::dungeon::Dismissed);
        }
    }
}

/// Boss/elite adds: no respawn, aggro immediately.
#[derive(Component)]
pub struct AddSpawn;

fn adds_aggro(mut q: Query<(&mut Enemy, &mut Unit, &mut AnimCtl), Added<AddSpawn>>, player: Query<Entity, With<Player>>) {
    let Ok(pe) = player.single() else { return };
    for (mut en, mut u, mut anim) in &mut q {
        en.state = AiState::Chase;
        en.target = Some(pe);
        u.combat_timer = 0.0;
        anim.trigger(Anim::Awaken);
    }
}

fn continue_flee(vel: &mut Vec3, pos: Vec3, from: Vec3, speed: f32) {
    let away = (pos - from).with_y(0.0).normalize_or_zero();
    *vel = away * speed;
}

#[allow(clippy::too_many_arguments)]
fn boss_script(
    commands: &mut Commands,
    e: Entity,
    en: &mut Enemy,
    unit: &Unit,
    stats: &Stats,
    pos: Vec3,
    tp: Vec3,
    _te: Entity,
    vfxa: &VfxAssets,
    meshes: &mut Assets<Mesh>,
    rng: &mut Rng,
    sfx: &mut MessageWriter<Sfx>,
    toasts: &mut MessageWriter<Toast>,
    adds: &mut Vec<(En, u32, Vec3)>,
    anim: &mut AnimCtl,
    shake: &mut Shake,
) {
    let hp = unit.hp_frac();
    let lvl = unit.level;
    let hit = stats.weapon_max;
    let mut tele = |commands: &mut Commands, center: Vec3, shape: Shape, radius: f32, delay: f32, amount: f32, school: School, ticks: u32| {
        let mut g = GroundEffect::new(e, Faction::Hostile, center, radius, amount, school);
        g.shape = shape;
        g.delay = delay;
        g.ticks = ticks;
        g.interval = 1.0;
        g.telegraph = Some(vfx::telegraph(commands, vfxa, meshes, center, shape, radius, delay));
        commands.spawn((g, DespawnOnExit(AppState::Playing)));
    };
    let fdir = Vec2::new(tp.x - pos.x, tp.z - pos.z).normalize_or_zero();
    let say = |toasts: &mut MessageWriter<Toast>, text: &str| {
        toasts.write(Toast::yell(&unit.name, text));
    };
    match en.id {
        En::Grubbel => {
            if en.special_cd <= 0.0 {
                en.special_cd = 8.0;
                tele(commands, tp, Shape::Circle, 4.0, 1.6, hit * 2.0, School::Nature, 1);
                anim.trigger(Anim::Attack2H);
                sfx.write(Sfx::at("telegraph", pos));
            }
            if en.phase == 0 && hp < 0.5 {
                en.phase = 1;
                say(toasts, "Schlamm, steh auf! Verschling sie!");
                for i in 0..2 {
                    adds.push((En::Slime, lvl.saturating_sub(1).max(1), pos + Vec3::new(if i == 0 { 3.0 } else { -3.0 }, 0.0, 2.0)));
                }
            }
        }
        En::Altgrimm => {
            if en.special_cd <= 0.0 {
                en.special_cd = 9.0;
                tele(commands, pos, Shape::Cone(fdir, 0.55), 8.0, 1.3, hit * 2.4, School::Physical, 1);
                anim.trigger(Anim::Attack2H);
                sfx.write(Sfx::at("boss_roar", pos));
            }
            if !en.enraged && hp < 0.3 {
                en.enraged = true;
                toasts.write(Toast::emote("Altgrimm richtet sich brüllend auf und gerät in Raserei!"));
                shake.add(0.5);
            }
        }
        En::WebQueen => {
            if en.special_cd <= 0.0 {
                en.special_cd = 11.0;
                en.cast = Some(EnemyCast { name: "Seidengespinst", elapsed: 0.0, time: 1.2, kind: CastKind::Web });
            }
            if (en.phase == 0 && hp < 0.6) || (en.phase == 1 && hp < 0.3) {
                en.phase += 1;
                toasts.write(Toast::emote("Seidenmutter Ixra ruft ihre Brut!"));
                for i in 0..2 {
                    adds.push((En::Spider, lvl.saturating_sub(2), pos + Vec3::new(i as f32 * 4.0 - 2.0, 0.0, 3.0)));
                }
            }
        }
        En::Morthos => {
            if en.special_cd <= 0.0 {
                en.special_cd = 11.0;
                say(toasts, "Der Schleier verschlingt euch!");
                for _ in 0..3 {
                    let off = rng.in_circle(7.0);
                    tele(commands, tp + Vec3::new(off.x, 0.0, off.y), Shape::Circle, 3.5, 2.0, hit * 0.9, School::Shadow, 3);
                }
                anim.trigger(Anim::Raise);
            }
            if en.phase == 0 && hp < 0.5 {
                en.phase = 1;
                say(toasts, "Jünger! Zu mir!");
                for i in 0..2 {
                    adds.push((En::Acolyte, lvl.saturating_sub(1), pos + Vec3::new(i as f32 * 6.0 - 3.0, 0.0, -3.0)));
                }
            }
        }
        En::Vardok => {
            if en.special_cd <= 0.0 {
                en.special_cd = 12.0;
                say(toasts, "Knochen zu Staub!");
                tele(commands, pos, Shape::Circle, 7.5, 2.0, hit * 1.2, School::Physical, 3);
                anim.hold = None;
                anim.trigger(Anim::Spin);
            }
            if en.special2_cd <= 0.0 {
                en.special2_cd = 9.0;
                let mut g = GroundEffect::new(e, Faction::Hostile, pos, 5.0, hit * 1.2, School::Physical);
                g.shape = Shape::Cone(fdir, 0.7);
                g.delay = 0.9;
                g.knockback = 14.0;
                g.telegraph = Some(vfx::telegraph(commands, vfxa, meshes, pos, g.shape, 5.0, 0.9));
                commands.spawn((g, DespawnOnExit(AppState::Playing)));
                anim.trigger(Anim::Block);
            }
        }
        En::Widow => {
            if en.special_cd <= 0.0 {
                en.special_cd = 14.0;
                say(toasts, "Hört mein Klagen …");
                tele(commands, pos, Shape::Ring(4.5), 18.0, 2.6, hit * 2.2, School::Frost, 1);
                anim.trigger(Anim::Raise);
                sfx.write(Sfx::at("telegraph", pos));
            }
            if en.phase == 0 && hp < 0.5 {
                en.phase = 1;
                for i in 0..3 {
                    adds.push((En::SkelMinion, lvl, pos + Vec3::new(i as f32 * 4.0 - 4.0, 0.0, -4.0)));
                }
            }
        }
        En::Azrhan => {
            if en.special_cd <= 0.0 {
                en.special_cd = 9.0;
                tele(commands, tp, Shape::Circle, 4.0, 1.5, hit * 1.8, School::Shadow, 1);
                anim.trigger(Anim::Raise);
            }
            if en.phase == 0 && hp < 0.6 {
                en.phase = 1;
                say(toasts, "Erhebt euch, meine Diener!");
                for i in 0..4 {
                    let a = i as f32 / 4.0 * std::f32::consts::TAU;
                    adds.push((En::SkelMinion, lvl.saturating_sub(1), pos + Vec3::new(a.cos() * 6.0, 0.0, a.sin() * 6.0)));
                }
            }
            if en.phase == 1 && hp < 0.3 {
                en.phase = 2;
                en.enraged = true;
                say(toasts, "Die Glut gehört dem Schleier!");
            }
            if en.phase == 2 && en.special2_cd <= 0.0 {
                en.special2_cd = 10.0;
                tele(commands, pos, Shape::Circle, 10.0, 2.5, hit * 2.0, School::Shadow, 1);
            }
        }
        En::Magmar => {
            if en.special_cd <= 0.0 {
                en.special_cd = 7.0;
                for _ in 0..3 {
                    let off = rng.in_circle(6.0);
                    tele(commands, tp + Vec3::new(off.x, 0.0, off.y), Shape::Circle, 3.2, 1.6, hit * 1.4, School::Fire, 1);
                }
                anim.trigger(Anim::Attack2H);
                sfx.write(Sfx::at("telegraph", pos));
            }
        }
        En::Ignarok => {
            if en.special_cd <= 0.0 {
                en.special_cd = 10.0;
                say(toasts, "Brennt! Brennt alle!");
                for _ in 0..4 {
                    let off = rng.in_circle(8.0);
                    let c = tp + Vec3::new(off.x, 0.0, off.y);
                    tele(commands, c, Shape::Circle, 4.0, 1.8, hit * 1.6, School::Fire, 1);
                    crate::combat::abilities::spawn_meteor(commands, vfxa, c, 1.8);
                }
            }
            if en.special2_cd <= 0.0 {
                en.special2_cd = 13.0;
                tele(commands, pos, Shape::Cone(fdir, 0.45), 14.0, 1.6, hit * 2.6, School::Fire, 1);
                anim.trigger(Anim::Attack2H);
            }
            if en.phase == 0 && hp < 0.5 {
                en.phase = 1;
                say(toasts, "Die Erde selbst blutet Feuer!");
                for i in 0..4 {
                    let a = i as f32 / 4.0 * std::f32::consts::TAU + 0.4;
                    tele(commands, pos + Vec3::new(a.cos() * 9.0, 0.0, a.sin() * 9.0), Shape::Circle, 3.5, 1.5, hit * 0.6, School::Fire, 20);
                }
            }
        }
        En::Ysolde => {
            if en.special_cd <= 0.0 {
                en.special_cd = 9.0;
                for _ in 0..3 {
                    let off = rng.in_circle(6.0);
                    tele(commands, tp + Vec3::new(off.x, 0.0, off.y), Shape::Circle, 3.8, 1.8, hit * 1.5, School::Frost, 1);
                }
            }
            if en.special2_cd <= 0.0 {
                en.special2_cd = 16.0;
                say(toasts, "Erstarrt in ewigem Winter!");
                tele(commands, pos, Shape::Circle, 14.0, 3.0, hit * 2.4, School::Frost, 1);
                anim.trigger(Anim::Raise);
            }
            if en.phase == 0 && hp < 0.5 {
                en.phase = 1;
                for i in 0..2 {
                    adds.push((En::IceWraith, lvl, pos + Vec3::new(i as f32 * 8.0 - 4.0, 0.0, 3.0)));
                }
            }
        }
        En::Malvoren => {
            if en.phase == 0 && en.special_cd <= 0.0 {
                en.special_cd = 10.0;
                for _ in 0..4 {
                    let off = rng.in_circle(9.0);
                    tele(commands, tp + Vec3::new(off.x, 0.0, off.y), Shape::Circle, 4.0, 2.0, hit * 1.3, School::Shadow, 3);
                }
            }
            if en.phase == 0 && hp < 0.6 {
                en.phase = 1;
                say(toasts, "Ihr kämpft gegen Schatten. Gegen Echos. Gegen MICH!");
                for i in 0..3 {
                    let a = i as f32 / 3.0 * std::f32::consts::TAU;
                    adds.push((En::MalvorenEcho, lvl, pos + Vec3::new(a.cos() * 8.0, 0.0, a.sin() * 8.0)));
                }
            }
            if en.phase == 1 && en.special2_cd <= 0.0 {
                en.special2_cd = 11.0;
                tele(commands, pos, Shape::Cone(fdir, 0.5), 16.0, 1.8, hit * 2.2, School::Shadow, 1);
            }
            if en.phase == 1 && hp < 0.25 {
                en.phase = 2;
                en.special_cd = 3.0;
                say(toasts, "Die Glut erlischt. Für immer.");
            }
            if en.phase == 2 && en.special_cd <= 0.0 {
                en.special_cd = 15.0;
                say(toasts, "ENDE DER GLUT!");
                toasts.write(Toast::emote("Sucht Schutz in den Glutlichtern!"));
                // giant nova + 4 ember lights
                tele(commands, pos, Shape::Circle, 45.0, 4.0, unit.max_hp * 0.0 + hit * 6.0, School::Shadow, 1);
                for i in 0..4 {
                    let a = i as f32 / 4.0 * std::f32::consts::TAU + rng.f();
                    let c = pos + Vec3::new(a.cos() * 13.0, 0.0, a.sin() * 13.0);
                    commands.spawn((Transform::from_translation(c), EmberLight { radius: 3.2, life: 5.0 }, DespawnOnExit(AppState::Playing)));
                    vfx::ground_sigil(commands, vfxa, c, 3.2, School::Holy, 5.0);
                }
            }
        }
        // ---------------------------------------------------------------- the storm coast
        En::Ravenheart => {
            // a broadside of the cutlass before him, and powder kegs thrown about whoever he fights
            if en.special_cd <= 0.0 {
                en.special_cd = 9.0;
                tele(commands, pos, Shape::Cone(fdir, 0.6), 8.0, 1.4, hit * 2.2, School::Physical, 1);
                anim.trigger(Anim::Attack2H);
                sfx.write(Sfx::at("telegraph", pos));
            }
            if en.special2_cd <= 0.0 {
                en.special2_cd = 14.0;
                say(toasts, "Pulver her! Lasst sie tanzen!");
                for _ in 0..3 {
                    let off = rng.in_circle(6.0);
                    tele(commands, tp + Vec3::new(off.x, 0.0, off.y), Shape::Circle, 3.2, 2.0, hit * 1.6, School::Fire, 1);
                }
            }
            if en.phase == 0 && hp < 0.5 {
                en.phase = 1;
                say(toasts, "Männer! Zu mir! Entert sie!");
                for i in 0..2 {
                    adds.push((En::Smuggler, lvl.saturating_sub(1).max(1), pos + Vec3::new(if i == 0 { 4.0 } else { -4.0 }, 0.0, -2.0)));
                }
            }
        }
        En::SurfMother => {
            // the claw before her; the spring tide, which only spares who stands right at her shell; her brood
            if en.special_cd <= 0.0 {
                en.special_cd = 8.0;
                tele(commands, pos, Shape::Cone(fdir, 0.5), 9.0, 1.3, hit * 2.3, School::Physical, 1);
                anim.trigger(Anim::Attack2H);
                sfx.write(Sfx::at("telegraph", pos));
            }
            if en.special2_cd <= 0.0 {
                en.special2_cd = 17.0;
                toasts.write(Toast::emote("Die Flut steigt! Nur dicht an ihrem Panzer ist man sicher!"));
                tele(commands, pos, Shape::Ring(5.5), 20.0, 2.8, hit * 2.4, School::Frost, 1);
                sfx.write(Sfx::at("boss_roar", pos));
                shake.trauma = (shake.trauma + 0.3).min(1.0);
            }
            if (en.phase == 0 && hp < 0.6) || (en.phase == 1 && hp < 0.3) {
                en.phase += 1;
                say(toasts, if en.phase == 1 { "Kinder der Tiefe! Kommt herauf!" } else { "Die See selbst erhebt sich!" });
                for i in 0..3 {
                    let a = i as f32 / 3.0 * std::f32::consts::TAU + rng.f();
                    adds.push((En::Crab, lvl.saturating_sub(2).max(1), pos + Vec3::new(a.cos() * 7.0, 0.0, a.sin() * 7.0)));
                }
            }
        }
        // ---------------------------------------------------------------- the shadow moor
        En::BogMother => {
            // roots that grip and poison where one stands; the ground broken all about her; her mud children
            if en.special_cd <= 0.0 {
                en.special_cd = 9.0;
                for _ in 0..3 {
                    let off = rng.in_circle(5.0);
                    tele(commands, tp + Vec3::new(off.x, 0.0, off.y), Shape::Circle, 3.4, 1.6, hit * 0.55, School::Nature, 5);
                }
                anim.trigger(Anim::Raise);
            }
            if en.special2_cd <= 0.0 {
                en.special2_cd = 16.0;
                say(toasts, "Das Moor bricht auf!");
                tele(commands, pos, Shape::Circle, 10.0, 2.4, hit * 2.5, School::Physical, 1);
                anim.trigger(Anim::Attack2H);
                sfx.write(Sfx::at("boss_roar", pos));
            }
            if (en.phase == 0 && hp < 0.66) || (en.phase == 1 && hp < 0.33) {
                en.phase += 1;
                say(toasts, "Kinder des Schlicks, erhebt euch!");
                for i in 0..2 {
                    adds.push((En::BogLurker, lvl.saturating_sub(2).max(1), pos + Vec3::new(i as f32 * 8.0 - 4.0, 0.0, 4.0)));
                }
            }
        }
        En::Vael => {
            // shards of shadow about whoever he fights, a rift torn through the ground toward them, his guard, and at
            // the end a nova to run from
            if en.special_cd <= 0.0 {
                en.special_cd = 8.0;
                for _ in 0..4 {
                    let off = rng.in_circle(7.0);
                    tele(commands, tp + Vec3::new(off.x, 0.0, off.y), Shape::Circle, 3.5, 1.8, hit * 1.4, School::Shadow, 1);
                }
            }
            if en.special2_cd <= 0.0 {
                en.special2_cd = 13.0;
                say(toasts, "Der Boden gehört dem Schleier!");
                tele(commands, pos, Shape::Cone(fdir, 0.22), 20.0, 1.5, hit * 2.6, School::Shadow, 1);
                anim.trigger(Anim::Attack2H);
                sfx.write(Sfx::at("telegraph", pos));
            }
            if en.phase == 0 && hp < 0.5 {
                en.phase = 1;
                say(toasts, "Schleier, schütze deinen Fürsten!");
                adds.push((En::VeilKnight, lvl.saturating_sub(1), pos + Vec3::new(5.0, 0.0, 0.0)));
                adds.push((En::VeilCaster, lvl.saturating_sub(1), pos + Vec3::new(-5.0, 0.0, 0.0)));
            }
            if en.phase == 1 && hp < 0.25 {
                en.phase = 2;
                say(toasts, "Ihr werdet im Schatten vergehen!");
                toasts.write(Toast::emote("Vael sammelt die Schatten um sich – lauft!"));
                tele(commands, pos, Shape::Circle, 13.0, 3.2, hit * 3.0, School::Shadow, 1);
                shake.trauma = (shake.trauma + 0.35).min(1.0);
            }
        }
        // ---------------------------------------------------------------- Die Salzgrotte
        En::Grollo => {
            begin_big(en, anim, toasts, unit, BigCast::Broadside, 24.0);
            // a sweep of the axe before him; powder kegs thrown about; his crew called when it goes badly
            if en.special_cd <= 0.0 {
                en.special_cd = 9.0;
                tele(commands, pos, Shape::Cone(fdir, 0.6), 8.0, 1.3, hit * 2.0, School::Physical, 1);
                anim.trigger(Anim::Attack2H);
                sfx.write(Sfx::at("telegraph", pos));
            }
            if en.special2_cd <= 0.0 {
                en.special2_cd = 13.0;
                say(toasts, "Pulver! Mehr Pulver!");
                for _ in 0..3 {
                    let off = rng.in_circle(6.0);
                    tele(commands, tp + Vec3::new(off.x, 0.0, off.y), Shape::Circle, 3.0, 2.0, hit * 1.5, School::Fire, 1);
                }
            }
            if en.phase == 0 && hp < 0.5 {
                en.phase = 1;
                say(toasts, "Jungs! An Deck! Alle Mann!");
                for i in 0..2 {
                    adds.push((En::Smuggler, lvl.saturating_sub(1).max(1), pos + Vec3::new(if i == 0 { 5.0 } else { -5.0 }, 0.0, 2.0)));
                }
            }
        }
        En::Nerissa => {
            begin_big(en, anim, toasts, unit, BigCast::DeepSong, 22.0);
            // frost pooling where one stands; the pull of the deep, which spares only who is close to her
            if en.special_cd <= 0.0 {
                en.special_cd = 8.0;
                for _ in 0..3 {
                    let off = rng.in_circle(6.0);
                    tele(commands, tp + Vec3::new(off.x, 0.0, off.y), Shape::Circle, 3.2, 1.6, hit * 0.5, School::Frost, 4);
                }
                anim.trigger(Anim::Raise);
            }
            if en.special2_cd <= 0.0 {
                en.special2_cd = 15.0;
                toasts.write(Toast::emote("Nerissa ruft die Tiefe herbei – nur dicht bei ihr ist man sicher!"));
                tele(commands, pos, Shape::Ring(4.0), 17.0, 2.6, hit * 2.0, School::Frost, 1);
            }
            if en.phase == 0 && hp < 0.5 {
                en.phase = 1;
                say(toasts, "Kommt herauf, meine Lieben! Kommt aus dem Wasser!");
                for i in 0..3 {
                    let a = i as f32 / 3.0 * std::f32::consts::TAU;
                    adds.push((En::Drowned, lvl.saturating_sub(1).max(1), pos + Vec3::new(a.cos() * 7.0, 0.0, a.sin() * 7.0)));
                }
            }
        }
        En::Morvath => {
            begin_big(en, anim, toasts, unit, BigCast::CallOfTheDeep, 26.0);
            // the anchor hurled in a line; the flood about him, to run from; the drowned rising
            if en.special_cd <= 0.0 {
                en.special_cd = 9.0;
                tele(commands, pos, Shape::Cone(fdir, 0.18), 18.0, 1.4, hit * 2.4, School::Physical, 1);
                anim.trigger(Anim::Attack2H);
                sfx.write(Sfx::at("telegraph", pos));
            }
            if en.special2_cd <= 0.0 {
                en.special2_cd = 16.0;
                say(toasts, "Die Flut kommt. Sie kommt immer.");
                tele(commands, pos, Shape::Circle, 9.0, 2.4, hit * 2.0, School::Frost, 1);
                shake.trauma = (shake.trauma + 0.25).min(1.0);
            }
            if (en.phase == 0 && hp < 0.66) || (en.phase == 1 && hp < 0.33) {
                en.phase += 1;
                for i in 0..2 {
                    adds.push((En::Drowned, lvl.saturating_sub(1).max(1), pos + Vec3::new(i as f32 * 8.0 - 4.0, 0.0, 4.0)));
                }
            }
            if !en.enraged && hp < 0.2 {
                en.enraged = true;
                toasts.write(Toast::emote("Morvath tobt wie die Brandung!"));
            }
        }
        // ---------------------------------------------------------------- Die Glutschmiede
        En::Ferrox => {
            if !en.enraged {
                begin_big(en, anim, toasts, unit, BigCast::Stoke, 26.0);
            }
            // the hammer: a wave through the ground before him that throws back; the forge's coals spilled about him
            if en.special2_cd <= 0.0 {
                en.special2_cd = 15.0;
                say(toasts, "Die Esse hungert!");
                for i in 0..4 {
                    let a = i as f32 / 4.0 * std::f32::consts::TAU + rng.f();
                    let r = rng.range(5.0, 9.0);
                    tele(commands, pos + Vec3::new(a.cos() * r, 0.0, a.sin() * r), Shape::Circle, 3.5, 1.5, hit * 0.4, School::Fire, 8);
                }
            }
            if en.special_cd <= 0.0 {
                en.special_cd = 9.0;
                let mut g = GroundEffect::new(e, Faction::Hostile, pos, 7.0, hit * 2.2, School::Physical);
                g.shape = Shape::Cone(fdir, 0.7);
                g.delay = 1.2;
                g.knockback = 12.0;
                g.telegraph = Some(vfx::telegraph(commands, vfxa, meshes, pos, g.shape, 7.0, 1.2));
                commands.spawn((g, DespawnOnExit(AppState::Playing)));
                anim.trigger(Anim::Attack2H);
            }
            if !en.enraged && hp < 0.3 {
                en.enraged = true;
                say(toasts, "Ich schmiede euch in die nächste Klinge!");
            }
        }
        En::Kor => {
            // a nova of fire to run from; meteors; the glowlings it calls back to itself
            if en.special_cd <= 0.0 {
                en.special_cd = 12.0;
                toasts.write(Toast::emote("Kor sammelt Glut um sich – weg von ihm!"));
                tele(commands, pos, Shape::Circle, 10.0, 2.6, hit * 2.6, School::Fire, 1);
                shake.trauma = (shake.trauma + 0.2).min(1.0);
            }
            if en.special2_cd <= 0.0 {
                en.special2_cd = 9.0;
                for _ in 0..3 {
                    let off = rng.in_circle(6.0);
                    let c = tp + Vec3::new(off.x, 0.0, off.y);
                    tele(commands, c, Shape::Circle, 3.5, 1.8, hit * 1.5, School::Fire, 1);
                    crate::combat::abilities::spawn_meteor(commands, vfxa, c, 1.8);
                }
            }
            if (en.phase == 0 && hp < 0.7) || (en.phase == 1 && hp < 0.4) || (en.phase == 2 && hp < 0.15) {
                en.phase += 1;
                // (glowlings out of the walls, making for Kor to feed him: they must be caught on the way)
                toasts.write(Toast::emote("Glutlinge strömen zu Kor – haltet sie auf, bevor sie ihn erreichen!"));
                for i in 0..4 {
                    let a = i as f32 / 4.0 * std::f32::consts::TAU + rng.f();
                    adds.push((En::Glutling, lvl.saturating_sub(2).max(1), pos + Vec3::new(a.cos() * 19.0, 0.0, a.sin() * 19.0)));
                }
            }
        }
        En::Ignivar => {
            begin_big(en, anim, toasts, unit, BigCast::FirstFire, 24.0);
            // meteors, a breath of fire before him, and at the end the firestorm, which spares only who is near
            if en.special_cd <= 0.0 {
                en.special_cd = 8.0;
                for _ in 0..4 {
                    let off = rng.in_circle(8.0);
                    let c = tp + Vec3::new(off.x, 0.0, off.y);
                    tele(commands, c, Shape::Circle, 3.6, 1.8, hit * 1.5, School::Fire, 1);
                    crate::combat::abilities::spawn_meteor(commands, vfxa, c, 1.8);
                }
                anim.trigger(Anim::Raise);
            }
            if en.special2_cd <= 0.0 {
                en.special2_cd = if en.phase >= 1 { 18.0 } else { 12.0 };
                if en.phase >= 1 {
                    say(toasts, "BRENNT, IHR FUNKEN!");
                    toasts.write(Toast::emote("Feuersturm! Nur in Ignivars Nähe ist es sicher!"));
                    tele(commands, pos, Shape::Ring(5.0), 24.0, 3.0, hit * 3.0, School::Fire, 1);
                    shake.trauma = (shake.trauma + 0.35).min(1.0);
                } else {
                    tele(commands, pos, Shape::Cone(fdir, 0.4), 16.0, 1.6, hit * 2.4, School::Fire, 1);
                    anim.trigger(Anim::CastRelease);
                }
            }
            if en.phase == 0 && hp < 0.35 {
                en.phase = 1;
                en.special2_cd = 2.0;
                say(toasts, "Ich war, bevor die Welt brannte!");
            }
        }
        // ---------------------------------------------------------------- Die Eisherzkaverne
        En::Hrimgar => {
            begin_big(en, anim, toasts, unit, BigCast::Quake, 22.0);
            if en.special2_cd <= 0.0 {
                en.special2_cd = 12.0;
                say(toasts, "Hrimgar wirft! Hrimgar trifft!");
                for _ in 0..3 {
                    let off = rng.in_circle(5.0);
                    tele(commands, tp + Vec3::new(off.x, 0.0, off.y), Shape::Circle, 3.5, 1.8, hit * 1.7, School::Frost, 1);
                }
            }
            if en.special_cd <= 0.0 {
                en.special_cd = 9.0;
                let mut g = GroundEffect::new(e, Faction::Hostile, pos, 8.0, hit * 2.2, School::Physical);
                g.shape = Shape::Cone(fdir, 0.6);
                g.delay = 1.3;
                g.knockback = 10.0;
                g.telegraph = Some(vfx::telegraph(commands, vfxa, meshes, pos, g.shape, 8.0, 1.3));
                commands.spawn((g, DespawnOnExit(AppState::Playing)));
                anim.trigger(Anim::Attack2H);
            }
            if !en.enraged && hp < 0.3 {
                en.enraged = true;
                toasts.write(Toast::emote("Hrimgar gerät in Raserei!"));
                shake.add(0.4);
            }
        }
        En::Ylva => {
            begin_big(en, anim, toasts, unit, BigCast::SoulChains, 20.0);
            if en.special_cd <= 0.0 {
                en.special_cd = 9.0;
                for _ in 0..3 {
                    let off = rng.in_circle(6.0);
                    tele(commands, tp + Vec3::new(off.x, 0.0, off.y), Shape::Circle, 3.6, 1.6, hit * 0.5, School::Frost, 5);
                }
            }
            if en.special2_cd <= 0.0 {
                en.special2_cd = 15.0;
                toasts.write(Toast::emote("Ylva webt einen Seelensturm – lauft von ihr weg!"));
                tele(commands, pos, Shape::Circle, 12.0, 2.6, hit * 2.2, School::Frost, 1);
            }
            if (en.phase == 0 && hp < 0.66) || (en.phase == 1 && hp < 0.33) {
                en.phase += 1;
                say(toasts, "Kommt, meine Seelen. Kommt zu mir.");
                for i in 0..2 {
                    adds.push((En::IceWraith, lvl.saturating_sub(1).max(1), pos + Vec3::new(i as f32 * 10.0 - 5.0, 0.0, 3.0)));
                }
            }
        }
        En::Skarn => {
            begin_big(en, anim, toasts, unit, BigCast::ThroneCall, 26.0);
            if en.special_cd <= 0.0 {
                en.special_cd = 11.0;
                say(toasts, "Ewiger Winter!");
                toasts.write(Toast::emote("Der Winter bricht herein – nur nahe beim König ist es warm!"));
                tele(commands, pos, Shape::Ring(4.5), 18.0, 2.6, hit * 2.4, School::Frost, 1);
            }
            if en.special2_cd <= 0.0 {
                en.special2_cd = 8.0;
                tele(commands, pos, Shape::Cone(fdir, 0.5), 9.0, 1.3, hit * 2.0, School::Physical, 1);
                anim.trigger(Anim::Attack2H);
            }
            if en.phase == 0 && hp < 0.5 {
                en.phase = 1;
                say(toasts, "Mein Heer! Erhebt euch aus dem Eis!");
                for i in 0..3 {
                    let a = i as f32 / 3.0 * std::f32::consts::TAU;
                    adds.push((En::SkelWarrior, lvl.saturating_sub(1).max(1), pos + Vec3::new(a.cos() * 7.0, 0.0, a.sin() * 7.0)));
                }
            }
        }
        // ---------------------------------------------------------------- Die Schleierfeste
        En::Grauna => {
            begin_big(en, anim, toasts, unit, BigCast::CurseWave, 20.0);
            if en.special_cd <= 0.0 {
                en.special_cd = 8.0;
                for _ in 0..3 {
                    let off = rng.in_circle(6.0);
                    tele(commands, tp + Vec3::new(off.x, 0.0, off.y), Shape::Circle, 3.4, 1.5, hit * 0.55, School::Nature, 5);
                }
                anim.trigger(Anim::Raise);
            }
            if en.special2_cd <= 0.0 {
                en.special2_cd = 16.0;
                say(toasts, "Fresst, meine Kleinen!");
                for i in 0..2 {
                    adds.push((En::BogToad, lvl.saturating_sub(2).max(1), pos + Vec3::new(i as f32 * 6.0 - 3.0, 0.0, -4.0)));
                }
            }
            // her ward: while her curse spirits live she cannot be harmed (they must be destroyed first)
            if (en.phase == 0 && hp < 0.7) || (en.phase == 2 && hp < 0.35) {
                let n = if en.phase == 0 { 2 } else { 3 };
                en.phase += 1;
                say(toasts, "Geister des Moors, schützt eure Herrin!");
                toasts.write(Toast::emote("Grauna ist unverwundbar, solange ihre Fluchgeister leben – zerstört sie!"));
                for i in 0..n {
                    let a = i as f32 / n as f32 * std::f32::consts::TAU + 0.5;
                    adds.push((En::MoorWisp, lvl.saturating_sub(1).max(1), pos + Vec3::new(a.cos() * 10.0, 0.0, a.sin() * 10.0)));
                }
                tele(commands, pos, Shape::Circle, 8.0, 2.2, hit * 1.8, School::Shadow, 1);
            }
        }
        En::Brak => {
            if en.special_cd <= 0.0 {
                en.special_cd = 10.0;
                // the hook thrown along the ground toward whoever he hunts
                tele(commands, pos, Shape::Cone(fdir, 0.2), 15.0, 1.3, hit * 2.0, School::Physical, 1);
                anim.trigger(Anim::Attack2H);
            }
            if en.special2_cd <= 0.0 {
                en.special2_cd = 8.0;
                let mut g = GroundEffect::new(e, Faction::Hostile, pos, 6.0, hit * 2.0, School::Physical);
                g.shape = Shape::Cone(fdir, 0.75);
                g.delay = 1.0;
                g.aura = Some(Aura::new("brak_bleed", "Fleischwunde", AuraKind::Dot(hit * 0.35), 6.0, School::Physical, Glyph::Drop, false).from(e));
                g.telegraph = Some(vfx::telegraph(commands, vfxa, meshes, pos, g.shape, 6.0, 1.0));
                commands.spawn((g, DespawnOnExit(AppState::Playing)));
            }
            if !en.enraged && hp < 0.3 {
                en.enraged = true;
                say(toasts, "BLUT! MEHR BLUT!");
                shake.add(0.4);
            }
        }
        En::Morwen => {
            if en.phase < 2 {
                begin_big(en, anim, toasts, unit, BigCast::VeilSong, 24.0);
            }
            if en.phase < 2 && en.special_cd <= 0.0 {
                en.special_cd = 8.0;
                for _ in 0..4 {
                    let off = rng.in_circle(7.0);
                    tele(commands, tp + Vec3::new(off.x, 0.0, off.y), Shape::Circle, 3.5, 1.8, hit * 1.4, School::Shadow, 1);
                }
            }
            if en.special2_cd <= 0.0 {
                en.special2_cd = 13.0;
                say(toasts, "Der Schleier zerreißt euch!");
                tele(commands, pos, Shape::Cone(fdir, 0.22), 20.0, 1.5, hit * 2.6, School::Shadow, 1);
                anim.trigger(Anim::Attack2H);
            }
            if en.phase == 0 && hp < 0.6 {
                en.phase = 1;
                say(toasts, "Ritter! Weber! Schützt eure Fürstin!");
                adds.push((En::VeilKnight, lvl.saturating_sub(1), pos + Vec3::new(5.0, 0.0, 0.0)));
                adds.push((En::VeilCaster, lvl.saturating_sub(1), pos + Vec3::new(-5.0, 0.0, 0.0)));
                adds.push((En::VeilCaster, lvl.saturating_sub(1), pos + Vec3::new(0.0, 0.0, 5.0)));
            }
            if en.phase == 1 && hp < 0.25 {
                en.phase = 2;
                en.special_cd = 2.0;
                say(toasts, "Dann vergeht in der Finsternis!");
            }
            if en.phase == 2 && en.special_cd <= 0.0 {
                en.special_cd = 16.0;
                toasts.write(Toast::emote("Finsternis! Sucht Schutz in den Glutlichtern!"));
                tele(commands, pos, Shape::Circle, 45.0, 4.0, hit * 6.0, School::Shadow, 1);
                for i in 0..4 {
                    let a = i as f32 / 4.0 * std::f32::consts::TAU + rng.f();
                    let c = pos + Vec3::new(a.cos() * 11.0, 0.0, a.sin() * 11.0);
                    commands.spawn((Transform::from_translation(c), EmberLight { radius: 3.4, life: 5.0 }, DespawnOnExit(AppState::Playing)));
                    vfx::ground_sigil(commands, vfxa, c, 3.4, School::Holy, 5.0);
                }
            }
        }
        other => {
            if let Some(k) = crate::combat::bosskit::kit(other) {
                kit_script(commands, e, en, unit, hit, pos, tp, fdir, vfxa, meshes, rng, sfx, toasts, adds, anim, shake, k);
            }
        }
    }
}

/// A master made from the kit: its two tricks on their own clocks, its great spell, its helpers, its rage.
#[allow(clippy::too_many_arguments)]
fn kit_script(
    commands: &mut Commands,
    e: Entity,
    en: &mut Enemy,
    unit: &Unit,
    hit: f32,
    pos: Vec3,
    tp: Vec3,
    fdir: Vec2,
    vfxa: &VfxAssets,
    meshes: &mut Assets<Mesh>,
    rng: &mut Rng,
    sfx: &mut MessageWriter<Sfx>,
    toasts: &mut MessageWriter<Toast>,
    adds: &mut Vec<(En, u32, Vec3)>,
    anim: &mut AnimCtl,
    shake: &mut Shake,
    k: crate::combat::bosskit::BossKit,
) {
    use crate::combat::bosskit::Mech;
    // (Emberdawn: a master struck down from high life in one blow calls no more for help, nor lays anything)
    if unit.dead || unit.hp <= 0.0 {
        return;
    }
    let hp = unit.hp_frac();
    let lvl = unit.level;
    if let Some(b) = k.big {
        begin_big(en, anim, toasts, unit, b, 26.0);
        if en.cast.is_some() {
            return;
        }
    }
    let mut fire = |m: Mech, commands: &mut Commands, rng: &mut Rng| {
        let mut tele = |center: Vec3, shape: Shape, radius: f32, delay: f32, amount: f32, school: School, ticks: u32| {
            let mut g = GroundEffect::new(e, Faction::Hostile, center, radius, amount, school);
            g.shape = shape;
            g.delay = delay;
            g.ticks = ticks;
            g.interval = 1.0;
            g.telegraph = Some(vfx::telegraph(commands, vfxa, meshes, center, shape, radius, delay));
            commands.spawn((g, DespawnOnExit(AppState::Playing)));
        };
        match m {
            Mech::Cleave => {
                tele(pos, Shape::Cone(fdir, 0.6), 8.0, 1.3, hit * 2.1, School::Physical, 1);
                anim.trigger(Anim::Attack2H);
            }
            Mech::Barrage(s) => {
                for _ in 0..3 {
                    let off = rng.in_circle(6.0);
                    tele(tp + Vec3::new(off.x, 0.0, off.y), Shape::Circle, 3.4, 1.7, hit * 1.4, s, 1);
                }
                anim.trigger(Anim::Raise);
            }
            Mech::Pools(s) => {
                for _ in 0..3 {
                    let off = rng.in_circle(5.0);
                    tele(tp + Vec3::new(off.x, 0.0, off.y), Shape::Circle, 3.2, 1.5, hit * 0.5, s, 5);
                }
                anim.trigger(Anim::Raise);
            }
            Mech::Nova(s) => {
                toasts.write(Toast::emote(&format!("{} sammelt Kraft um sich – lauft!", unit.name)));
                tele(pos, Shape::Circle, 8.5, 2.2, hit * 2.3, s, 1);
                anim.trigger(Anim::Raise);
            }
            Mech::Ring(s) => {
                toasts.write(Toast::emote(&format!("{}: Nur dicht bei ihm ist man sicher!", unit.name)));
                tele(pos, Shape::Ring(5.0), 18.0, 2.8, hit * 2.3, s, 1);
                shake.add(0.3);
            }
            Mech::Line(s) => {
                tele(pos, Shape::Cone(fdir, 0.22), 20.0, 1.5, hit * 2.4, s, 1);
                anim.trigger(Anim::Attack2H);
            }
            Mech::Cross(s) => {
                // (four lines, turned a little off its foe so that standing still between them is not enough)
                let turn = rng.range(0.3, 0.6);
                for i in 0..4 {
                    let d = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_2 + turn).rotate(fdir);
                    tele(pos, Shape::Cone(d, 0.17), 22.0, 1.9, hit * 2.2, s, 1);
                }
                toasts.write(Toast::emote(&format!("{} reißt den Boden kreuzweise auf!", unit.name)));
                anim.trigger(Anim::Raise);
            }
            Mech::Spiral(s) => {
                // (one circle after another, out from it in a turning line)
                let a0 = rng.range(0.0, std::f32::consts::TAU);
                let dir = if rng.chance(0.5) { 1.0 } else { -1.0 };
                for i in 0..10 {
                    let t = i as f32;
                    let a = a0 + dir * t * 0.7;
                    let r = 3.0 + t * 1.6;
                    tele(pos + Vec3::new(a.cos() * r, 0.0, a.sin() * r), Shape::Circle, 2.8, 1.2 + t * 0.32, hit * 1.6, s, 1);
                }
                anim.trigger(Anim::Raise);
            }
            Mech::Meteor(s) => {
                toasts.write(Toast::emote(&format!("{} ruft etwas Großes vom Himmel – lauft aus dem Kreis!", unit.name)));
                tele(tp, Shape::Circle, 9.0, 4.0, hit * 4.0, s, 1);
                shake.add(0.2);
                anim.trigger(Anim::Raise);
            }
            Mech::Rain(s) => {
                for i in 0..9 {
                    let off = rng.in_circle(15.0);
                    tele(pos + Vec3::new(off.x, 0.0, off.y), Shape::Circle, 3.0, 1.6 + (i % 3) as f32 * 0.6, hit * 1.5, s, 1);
                }
                tele(tp, Shape::Circle, 3.0, 2.0, hit * 1.5, s, 1);
                anim.trigger(Anim::Raise);
            }
            Mech::Orbit(s) => {
                toasts.write(Toast::emote(&format!("{}: Kreise um ihn – erst hinein, dann hinaus!", unit.name)));
                for i in 0..8 {
                    let a = i as f32 / 8.0 * std::f32::consts::TAU;
                    tele(pos + Vec3::new(a.cos() * 7.0, 0.0, a.sin() * 7.0), Shape::Circle, 3.2, 1.6, hit * 1.8, s, 1);
                }
                tele(pos, Shape::Circle, 4.5, 3.6, hit * 1.8, s, 1);
                anim.trigger(Anim::Raise);
            }
        }
        sfx.write(Sfx::at("telegraph", pos));
    };
    if en.special_cd <= 0.0 {
        en.special_cd = k.a.every();
        fire(k.a, commands, rng);
    } else if let Some(b) = k.b.filter(|_| en.special2_cd <= 0.0) {
        en.special2_cd = b.every();
        fire(b, commands, rng);
    } else if let Some(c) = k.c.filter(|_| en.special4_cd <= 0.0) {
        en.special4_cd = c.every();
        fire(c, commands, rng);
    }
    // its wardens: called at half its life; while they live it cannot be harmed (see `kit_wards`)
    if let Some((w, n)) = k.ward {
        if en.ward == 0 && hp < 0.5 {
            en.ward = 1;
            en.ward_t = 0.0;
            toasts.write(Toast::yell(&unit.name, "Wächter! Zu mir!"));
            toasts.write(Toast::emote(&format!("{} ist unverwundbar, solange die {} leben – erledigt sie!", unit.name, crate::data::enemies::def(w).name)));
            for i in 0..n {
                let a = i as f32 / n as f32 * std::f32::consts::TAU + 0.4;
                adds.push((w, lvl.max(1), pos + Vec3::new(a.cos() * 9.0, 0.0, a.sin() * 9.0)));
            }
        }
    }
    if let Some((add, n)) = k.adds {
        if (en.phase == 0 && hp < 0.6) || (en.phase == 1 && hp < 0.3) {
            en.phase += 1;
            if !k.call.is_empty() {
                toasts.write(Toast::yell(&unit.name, k.call));
            }
            for i in 0..n {
                let a = i as f32 / n as f32 * std::f32::consts::TAU + rng.f();
                adds.push((add, lvl.saturating_sub(1).max(1), pos + Vec3::new(a.cos() * 6.0, 0.0, a.sin() * 6.0)));
            }
        }
    }
    if k.enrage && !en.enraged && hp < 0.25 {
        en.enraged = true;
        toasts.write(Toast::emote(&format!("{} gerät in Raserei!", unit.name)));
        shake.add(0.4);
    }
}

/// The longest a master's wardens can keep it from harm: then its shield breaks even if they still live (they may
/// have been called where no one can reach them).
pub const WARD_MAX: f32 = 40.0;

/// The wardens of a master of the kit: while any it called itself lives near it, it takes no harm; when the last
/// falls (or after `WARD_MAX`), its shield breaks. Creatures of the same kind that merely live nearby do not count.
pub fn kit_wards(
    mut q: Query<(Entity, &mut Enemy, &Transform, &Unit, &mut Auras, Has<BossAdd>)>,
    mut toasts: MessageWriter<Toast>,
    time: Res<Time>,
) {
    let guarded: Vec<(Entity, En, Vec3)> = q.iter().filter(|m| m.1.ward == 1 && !m.3.dead).map(|m| (m.0, m.1.id, m.2.translation)).collect();
    if guarded.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    for (e, id, at) in guarded {
        let Some((w, _)) = crate::combat::bosskit::kit(id).and_then(|k| k.ward) else { continue };
        let alive = q.iter().any(|m| m.0 != e && m.5 && m.1.id == w && !m.3.dead && m.2.translation.distance(at) < 45.0);
        if let Ok((_, mut en, _, u, mut auras, _)) = q.get_mut(e) {
            en.ward_t += dt;
            if alive && en.ward_t < WARD_MAX {
                auras.apply(Aura::new("kit_ward", "Wächterschild", AuraKind::DamageTaken(0.0), 0.4, School::Arcane, Glyph::Shield, true));
            } else {
                en.ward = 2;
                let msg = if alive { "Der Schild von {} flackert und bricht!" } else { "Die Wächter sind gefallen – der Schild von {} bricht!" };
                toasts.write(Toast::emote(&msg.replace("{}", &u.name)));
            }
        }
    }
}

/// What a master's great spell does when it is not interrupted.
#[allow(clippy::too_many_arguments)]
fn big_cast(
    b: BigCast,
    commands: &mut Commands,
    e: Entity,
    unit: &Unit,
    pos: Vec3,
    hit: f32,
    allies: &[(Entity, Vec3, bool)],
    hero: (Entity, Vec3, bool),
    dmg: &mut MessageWriter<DamageMsg>,
    aura_q: &mut Query<&mut Auras, Without<Enemy>>,
    adds: &mut Vec<(En, u32, Vec3)>,
    rng: &mut Rng,
    vfxa: &VfxAssets,
    toasts: &mut MessageWriter<Toast>,
    shake: &mut Shake,
) {
    let party: Vec<(Entity, Vec3)> = std::iter::once(hero).chain(allies.iter().copied()).filter(|a| a.2 && a.1.distance(pos) < 50.0).map(|a| (a.0, a.1)).collect();
    let lvl = unit.level;
    let around = |rng: &mut Rng, r: f32| {
        let a = rng.range(0.0, std::f32::consts::TAU);
        pos + Vec3::new(a.cos() * r, 0.0, a.sin() * r)
    };
    toasts.write(Toast::emote(&format!("{}: {}!", unit.name, b.name())));
    match b {
        BigCast::Broadside | BigCast::FirstFire => {
            let (k, school) = if b == BigCast::Broadside { (2.6, School::Fire) } else { (3.2, School::Fire) };
            for (t, at) in &party {
                dmg.write(DamageMsg::new(e, *t, hit * k, school, DmgKind::Direct, false));
                vfx::impact(commands, vfxa, *at + Vec3::Y, school, 1.2);
            }
            shake.add(0.5);
        }
        BigCast::Quake => {
            for (t, at) in &party {
                dmg.write(DamageMsg::new(e, *t, hit * 1.8, School::Physical, DmgKind::Direct, false));
                if let Ok(mut a) = aura_q.get_mut(*t) {
                    a.apply(Aura::new("quake", "Betäubt", AuraKind::Stun, 1.5, School::Physical, Glyph::Star, false).from(e));
                }
                vfx::impact(commands, vfxa, *at, School::Physical, 1.0);
            }
            shake.add(0.7);
        }
        BigCast::SoulChains => {
            for (t, at) in party.iter().take(2) {
                if let Ok(mut a) = aura_q.get_mut(*t) {
                    a.apply(Aura::new("soul_chains", "Seelenfessel", AuraKind::Stun, 4.0, School::Frost, Glyph::Snowflake, false).from(e));
                }
                vfx::aoe_burst(commands, vfxa, *at, 1.5, School::Frost, 1.0);
            }
        }
        BigCast::Venom => {
            for (t, _) in &party {
                if let Ok(mut a) = aura_q.get_mut(*t) {
                    a.apply(Aura::new("venom_wave", "Giftwelle", AuraKind::Dot(hit * 0.45), 8.0, School::Nature, Glyph::Drop, false).from(e));
                }
            }
            vfx::aoe_burst(commands, vfxa, pos, 14.0, School::Nature, 1.4);
        }
        BigCast::Roar => {
            for (t, at) in &party {
                dmg.write(DamageMsg::new(e, *t, hit * 1.4, School::Physical, DmgKind::Direct, false));
                if let Ok(mut a) = aura_q.get_mut(*t) {
                    a.apply(Aura::new("dread_roar", "Erstarrt vor Schreck", AuraKind::Stun, 2.0, School::Physical, Glyph::Star, false).from(e));
                }
                vfx::impact(commands, vfxa, *at + Vec3::Y, School::Physical, 1.0);
            }
            shake.add(0.6);
        }
        BigCast::Mend => {
            dmg.write(DamageMsg { src: Some(e), dst: e, amount: unit.max_hp * 0.2, school: School::Holy, kind: DmgKind::Heal, crit: false, quiet: false });
            vfx::aoe_burst(commands, vfxa, pos, 4.0, School::Nature, 1.2);
        }
        BigCast::CurseWave => {
            for (t, _) in &party {
                if let Ok(mut a) = aura_q.get_mut(*t) {
                    a.apply(Aura::new("curse_wave", "Fluchwelle", AuraKind::Dot(hit * 0.4), 8.0, School::Shadow, Glyph::Skull, false).from(e));
                }
            }
            vfx::aoe_burst(commands, vfxa, pos, 14.0, School::Shadow, 1.4);
        }
        BigCast::DeepSong | BigCast::ThroneCall | BigCast::VeilSong => {
            dmg.write(DamageMsg { src: Some(e), dst: e, amount: unit.max_hp * if b == BigCast::DeepSong { 0.2 } else { 0.15 }, school: School::Holy, kind: DmgKind::Heal, crit: false, quiet: false });
            vfx::aoe_burst(commands, vfxa, pos, 4.0, School::Holy, 1.2);
            let (add, n) = match b {
                BigCast::DeepSong => (En::Drowned, 2),
                BigCast::ThroneCall => (En::SkelWarrior, 2),
                _ => (En::VeilKnight, 1),
            };
            for _ in 0..n {
                adds.push((add, lvl.saturating_sub(1).max(1), around(rng, 7.0)));
            }
        }
        BigCast::CallOfTheDeep => {
            for _ in 0..3 {
                adds.push((En::Drowned, lvl.saturating_sub(1).max(1), around(rng, 9.0)));
            }
        }
        BigCast::Stoke => {
            // (the smith rages from now on: handled by the caller's state)
            vfx::aoe_burst(commands, vfxa, pos, 6.0, School::Fire, 1.4);
            commands.entity(e).queue(|mut w: EntityWorldMut| {
                if let Some(mut en) = w.get_mut::<Enemy>() {
                    en.enraged = true;
                }
            });
        }
    }
}

/// Begin a master's great spell (if it is ready and nothing else is being cast).
fn begin_big(en: &mut Enemy, anim: &mut AnimCtl, toasts: &mut MessageWriter<Toast>, unit: &Unit, b: BigCast, every: f32) {
    if en.special3_cd > 0.0 || en.cast.is_some() {
        return;
    }
    en.special3_cd = every;
    en.cast = Some(EnemyCast { name: b.name(), elapsed: 0.0, time: 3.2, kind: CastKind::Big(b) });
    anim.hold = Some(Anim::CastLoop);
    toasts.write(Toast::emote(&format!("{} wirkt {} – unterbrecht es mit einer Betäubung!", unit.name, b.name())));
}

/// While standing inside an ember light, the player is shielded from the nova.
fn ember_lights(
    mut commands: Commands,
    time: Res<Time>,
    mut lights: Query<(Entity, &Transform, &mut EmberLight)>,
    mut party: Query<(&Transform, &mut Auras), Or<(With<Player>, With<crate::combat::PlayerTwo>, With<crate::party::Companion>)>>,
    vfxa: Res<VfxAssets>,
) {
    let mut alive: Vec<(Vec3, f32)> = Vec::new();
    for (e, tf, mut l) in &mut lights {
        l.life -= time.delta_secs();
        if l.life <= 0.0 {
            commands.entity(e).try_despawn();
            continue;
        }
        alive.push((tf.translation, l.radius));
        if (l.life * 10.0) as i32 % 3 == 0 {
            vfx::particle(&mut commands, &vfxa, tf.translation + Vec3::Y * 0.2, Vec3::Y * 3.0, School::Holy, 0.8, 0.3, -1.0, true);
        }
    }
    // (the hero, and their companions, are shielded in the light)
    for (tf, mut auras) in &mut party {
        if alive.iter().any(|(c, r)| flat(*c).distance(flat(tf.translation)) < *r) {
            auras.apply(Aura::new("ember_light", "Glutlicht", AuraKind::DamageTaken(0.0), 0.3, School::Holy, Glyph::Flame, true));
        }
    }
}

// ---------------------------------------------------------------- pets

pub fn spawn_spirit_wolf(
    commands: &mut Commands,
    owner: Entity,
    pos: Vec3,
    c: &Character,
    stats: &Stats,
    pa: &ProcAssets,
    meshes: &mut Assets<Mesh>,
    server: &AssetServer,
) {
    let mut s = Stats::default();
    let alpha = crate::combat::abilities::talent_flag(c, TalentFlag::AlphaWolf);
    let hit = stats.weapon_avg() * crate::data::abilities::def(crate::data::abilities::Ab::SpiritWolf).coef * if alpha { 1.5 } else { 1.0 };
    s.weapon_min = hit * 0.9;
    s.weapon_max = hit * 1.1;
    s.weapon_speed = 1.6;
    s.armor = stats.armor;
    let max_hp = 60.0 + c.level as f32 * 40.0;
    let e = commands
        .spawn((
            Pet { owner },
            PetAi { owner, target: None, attack_cd: 0.0, yaw: 0.0 },
            // (the wolf draws little of the foes' anger, unless it is the alpha, made to hold them)
            super::ThreatMod(if alpha { 3.0 } else { 0.15 }),
            Unit {
                name: "Geisterwolf".into(),
                level: c.level,
                faction: Faction::Ally,
                hp: max_hp,
                max_hp,
                res: 0.0,
                max_res: 0.0,
                res_kind: ResourceKind::None,
                rank: Rank::Normal,
                family: Family::Beast,
                dead: false,
                radius: 0.7,
                height: 1.3,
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
    models::spawn_visual(
        commands,
        server,
        e,
        CharModel::Wolf,
        1.1,
        Look { show: vec![], tint: Some(Color::srgb(0.6, 1.0, 0.7)), glow: Some(LinearRgba::rgb(0.2, 1.2, 0.5)), ghost: true, skin: 0, gear: None },
        pa,
        meshes,
    );
}

#[allow(clippy::type_complexity)]
fn pet_ai(
    mut commands: Commands,
    time: Res<Time>,
    terrain: Res<Terrain>,
    mut pets: Query<(Entity, &mut PetAi, &mut Transform, &Unit, &Stats, &mut AnimCtl, &Auras), (Without<Player>, Without<crate::combat::abilities::Caster>)>,
    // (either hero's: in a game for two the second player has pets of their own)
    owners: Query<(&Transform, &crate::combat::abilities::Caster, &crate::combat::Target, &Unit)>,
    enemies: Query<(Entity, &Transform, &Unit, &Enemy), (Without<Player>, Without<PetAi>)>,
    foe_auras: Query<&Auras, (With<Enemy>, Without<PetAi>)>,
    mut dmg: MessageWriter<DamageMsg>,
    mut rng: ResMut<Rng>,
) {
    let dt = time.delta_secs();
    // (a foe charmed asleep is left alone: a bite would wake it)
    let asleep = |t: Entity| foe_auras.get(t).is_ok_and(|a| a.polymorphed());
    for (e, mut ai, mut tf, unit, stats, mut anim, auras) in &mut pets {
        if unit.dead {
            anim.dead = true;
            commands.entity(e).try_despawn();
            continue;
        }
        let Ok((otf, caster, otarget, ounit)) = owners.get(ai.owner) else {
            commands.entity(e).try_despawn();
            continue;
        };
        if ounit.dead {
            commands.entity(e).try_despawn();
            continue;
        }
        ai.attack_cd -= dt;
        // choose target: owner's engaged/target or anything attacking the owner
        let want = caster
            .engaged
            .or(otarget.0)
            .filter(|t| enemies.get(*t).map(|x| !x.2.dead && x.2.in_combat()).unwrap_or(false) && !asleep(*t))
            .or_else(|| enemies.iter().filter(|x| !x.2.dead && x.3.target == Some(ai.owner) && x.1.translation.distance(otf.translation) < 20.0 && !asleep(x.0)).map(|x| x.0).next());
        ai.target = want;
        let pos = tf.translation;
        let mut vel = Vec3::ZERO;
        if let Some((_, ttf, tu, _)) = ai.target.and_then(|t| enemies.get(t).ok()) {
            let to = (ttf.translation - pos).with_y(0.0);
            let reach = tu.radius + 1.6;
            if to.length() > reach {
                vel = to.normalize() * 8.0;
            } else if ai.attack_cd <= 0.0 {
                ai.attack_cd = stats.weapon_speed;
                let amount = rng.range(stats.weapon_min, stats.weapon_max);
                dmg.write(DamageMsg::new(e, ai.target.unwrap(), amount, School::Nature, DmgKind::Melee, false));
                anim.trigger(Anim::AttackA);
            }
            if to.length() > 0.1 {
                ai.yaw = to.x.atan2(to.z);
            }
        } else {
            let follow = otf.translation + otf.right() * 1.8 - otf.forward() * 1.5;
            let to = (follow - pos).with_y(0.0);
            if to.length() > 1.0 {
                vel = to.normalize() * (to.length() * 2.5).min(11.0);
                ai.yaw = to.x.atan2(to.z);
            }
            if to.length() > 40.0 {
                tf.translation = follow;
            }
        }
        if auras.rooted() {
            vel = Vec3::ZERO;
        }
        tf.translation += vel * dt;
        tf.translation.y = ground_height(&terrain, tf.translation.x, tf.translation.z);
        tf.rotation = Quat::from_rotation_y(ai.yaw);
        anim.speed = vel.length();
    }
}

// ---------------------------------------------------------------- reactions

/// Damage pulls enemies into combat and triggers hit reactions.
fn on_damage(
    mut done: MessageReader<DamageDone>,
    mut enemies: Query<(&mut Enemy, &Unit)>,
    mut anims: Query<(&mut AnimCtl, &mut Punch)>,
    player: Query<Entity, With<Player>>,
    second: Query<(), Or<(With<crate::coop::CoopHero>, With<crate::combat::PlayerTwo>)>>,
) {
    let pe = player.single().ok();
    for d in done.read() {
        if d.kind == DmgKind::Heal {
            continue;
        }
        if let Ok((mut en, u)) = enemies.get_mut(d.dst) {
            if !u.dead && matches!(en.state, AiState::Idle) {
                en.state = AiState::Chase;
                en.target = d.src.or(pe);
            }
            // (struck by the hero, or by the second player (their companion, or their own hero in a game for two):
            // its spoils and its count are theirs)
            if d.src == pe || d.src.is_some_and(|s| second.contains(s)) {
                en.tagged = true;
            }
        }
        if let Ok((mut a, mut p)) = anims.get_mut(d.dst) {
            if d.amount > 0.0 && d.kind != DmgKind::Periodic {
                p.0 = 1.0;
                if d.crit {
                    a.trigger(Anim::Hit);
                }
            }
        }
    }
}

fn on_death(
    mut died: MessageReader<Died>,
    mut enemies: Query<(&mut Enemy, &Unit, &Transform, Has<crate::events::RiftFoe>)>,
    mut respawns: ResMut<Respawns>,
    mut sfx: MessageWriter<Sfx>,
    mut commands: Commands,
    server: Res<AssetServer>,
    pa: Res<ProcAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    vfxa: Res<VfxAssets>,
) {
    for d in died.read() {
        if let Ok((en, u, tf, rift)) = enemies.get_mut(d.entity) {
            if en.camp != usize::MAX {
                respawns.0.push((en.camp, CAMPS[en.camp].respawn * if u.rank == Rank::Normal { 1.0 } else { 1.0 }));
            }
            sfx.write(Sfx::at(match u.family {
                Family::Beast => "death_beast",
                Family::Undead => "death_skeleton",
                Family::Slime => "slime",
                _ => "death_humanoid",
            }, tf.translation));
            // slimes split (when struck down: one sent away with its master, or out of a rift left behind, does not;
            // Emberdawn 3.0)
            if def(en.id).special == Special::Split && d.killer.is_some() {
                for i in 0..2 {
                    let p = tf.translation + Vec3::new(if i == 0 { 1.2 } else { -1.2 }, 0.0, 0.8);
                    let add = spawn_enemy(&mut commands, &server, &pa, &mut meshes, En::SlimeSmall, u.level.saturating_sub(1).max(1), p, usize::MAX);
                    commands.entity(add).try_insert(AddSpawn);
                    // (the halves of a rift's slime are the rift's too: it is not closed while they live)
                    if rift {
                        commands.entity(add).try_insert(crate::events::RiftFoe);
                    }
                }
            }
            if matches!(u.family, Family::Elemental) {
                vfx::impact(&mut commands, &vfxa, tf.translation + Vec3::Y, def(en.id).school, 1.2);
            }
        }
    }
}

fn corpse_cleanup(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Enemy, &Unit, Option<&crate::loot::Loot>)>) {
    for (e, mut en, u, loot) in &mut q {
        if !u.dead {
            continue;
        }
        en.corpse_t += time.delta_secs();
        let keep = if loot.is_some_and(|l| !l.is_empty()) { 90.0 } else { 12.0 };
        if en.corpse_t > keep {
            commands.entity(e).try_despawn();
        }
    }
}

pub struct AiPlugin;

/// While an enemy casts, the spell gathers at its hands.
fn enemy_cast_fx(time: Res<Time>, q: Query<(&Transform, &Enemy, &Unit)>, mut m: ResMut<crate::magic::MagicFx>) {
    let dt = time.delta_secs();
    for (tf, en, unit) in &q {
        let Some(c) = &en.cast else { continue };
        let school = match c.kind {
            CastKind::Heal => School::Nature,
            _ => def(en.id).ranged.as_ref().map(|r| r.school).unwrap_or(School::Physical),
        };
        if school == School::Physical {
            continue;
        }
        let hand = tf.translation + Vec3::Y * unit.height * 0.65 + tf.rotation * Vec3::Z * 0.75;
        m.gather(hand, school, c.elapsed / c.time.max(0.01), dt);
    }
}

impl Plugin for AiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Respawns>()
            .init_resource::<CampStream>()
            .init_resource::<Casting>()
            .add_systems(Update, track_casts.before(CombatSet::Act).run_if(in_state(AppState::Playing)))
            .add_systems(OnEnter(AppState::Loading), spawn_all_enemies)
            .add_systems(Update, stream_camps.run_if(in_state(AppState::Playing)))
            .add_systems(
                Update,
                (enemy_ai, adds_aggro, boss_adds_leave, pet_ai, ember_lights, respawn_system, enemy_cast_fx, kit_wards.after(enemy_ai))
                    .in_set(CombatSet::Act)
                    .run_if(in_state(AppState::Playing).and_then(sim_running)),
            )
            .add_systems(
                Update,
                (on_damage, on_death, corpse_cleanup)
                    .in_set(CombatSet::React)
                    .run_if(in_state(AppState::Playing).and_then(sim_running)),
            );
    }
}
