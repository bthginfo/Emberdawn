//! Dungeons: the four halls under the land (see [`crate::data::dungeons`]). A hall is built, peopled and its party
//! brought along when the hero comes through its gate, and taken down again when they leave it: each visit is its
//! own (an "instance"), and what was slain the last time stands again.
//!
//! Three ways to go in:
//! - Normal: the hall at its own levels.
//! - Heroisch (level 30): everything at 30 and harder, with better spoils.
//! - Glutpfad, level 1, 2, 3 … (after a heroic clear): harder with every level and without end, against a clock;
//!   from level 2 the hall has its moods (affixes), changing by the day. Cleared in time, the next levels open
//!   (more the faster); the spoils grow with the level, past what the world gives (item level above 30).
//!
//! The marks of ember (Glutmarken) earned in them buy gear upgrades from the guild's recruiters at the gates.

use crate::audio::Sfx;
use crate::combat::ai::{spawn_enemy, AiState, Enemy};
use crate::combat::projectile::{GroundEffect, Shape};
use crate::combat::{DamageMsg, DmgKind, Died, Faction, Player, Stats, Unit};
use crate::data::dungeons::{self, DungeonDef, DungeonId, EliteKind, RoomKind, Theme, DUNGEONS};
use crate::data::enemies::En;
use crate::data::items::{self, Item};
use crate::data::{Rank, Rarity, School};
use crate::loot::{Loot, LootSparkle};
use crate::models::ProcAssets;
use crate::party::{self, Comp, Companion};
use crate::progression::PendingTravel;
use crate::progression::SaveNow;
use crate::save::Character;
use crate::states::{sim_running, AppState};
use crate::ui::theme::*;
use crate::ui::Toast;
use crate::util::*;
use crate::vfx::{self, Shake, VfxAssets};
use crate::world::props::Colliders;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Difficulty {
    Normal,
    Heroic,
    /// the ember path, at a level
    Path(u32),
    /// (Emberdawn) harder from the start: more life and harder blows, more experience and finer spoils
    Hard,
    /// (Emberdawn) the torments, 1 to 4, from level 20: foes at the hero's level, much harder, much richer
    Torment(u32),
}

impl Difficulty {
    pub fn name(self) -> String {
        match self {
            Difficulty::Normal => "Normal".into(),
            Difficulty::Heroic => "Heroisch".into(),
            Difficulty::Path(n) => format!("Glutpfad {n}"),
            Difficulty::Hard => "Hart".into(),
            Difficulty::Torment(n) => format!("Qual {}", ["I", "II", "III", "IV"][(n.clamp(1, 4) - 1) as usize]),
        }
    }
    /// How much more experience and how much better a chance at fine spoils (Emberdawn).
    pub fn bonus(self) -> (f32, f32) {
        match self {
            Difficulty::Normal => (1.0, 1.0),
            Difficulty::Heroic => (1.2, 1.2),
            Difficulty::Path(n) => (1.3, 1.3 + 0.05 * n as f32),
            Difficulty::Hard => (1.3, 1.4),
            Difficulty::Torment(n) => (1.0 + 0.6 * n as f32, 1.0 + 0.6 * n as f32),
        }
    }
    /// how much more life and harder blows the foes have
    pub fn scale(self) -> (f32, f32) {
        match self {
            Difficulty::Normal => (1.0, 1.0),
            Difficulty::Heroic => (1.3, 1.1),
            Difficulty::Path(n) => (1.3 * 1.09f32.powi(n as i32), 1.1 * 1.07f32.powi(n as i32)),
            // (Emberdawn 1.5: harder means more dangerous rather than only longer: less life, harder blows; 2.0: a little
            // less hard, the second depth was a wall)
            Difficulty::Hard => (1.35, 1.5),
            Difficulty::Torment(n) => (2.0 * 1.4f32.powi(n as i32 - 1), 2.0 * 1.25f32.powi(n as i32 - 1)),
        }
    }
}

/// What the hero has done in a dungeon.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DungeonRecord {
    pub id: DungeonId,
    #[serde(default)]
    pub normal: u32,
    #[serde(default)]
    pub heroic: u32,
    /// the highest Glutpfad level open (0: none yet)
    #[serde(default)]
    pub key: u32,
    /// the highest level cleared in time, and in how long
    #[serde(default)]
    pub best: u32,
    #[serde(default)]
    pub best_time: f32,
    /// the deepest level of it reached (Emberdawn)
    #[serde(default)]
    pub deepest: u32,
}

pub fn record(c: &Character, id: DungeonId) -> DungeonRecord {
    c.dungeons.iter().find(|r| r.id == id).cloned().unwrap_or(DungeonRecord { id, normal: 0, heroic: 0, key: 0, best: 0, best_time: 0.0, deepest: 0 })
}

fn record_mut(c: &mut Character, id: DungeonId) -> &mut DungeonRecord {
    if let Some(i) = c.dungeons.iter().position(|r| r.id == id) {
        &mut c.dungeons[i]
    } else {
        c.dungeons.push(DungeonRecord { id, normal: 0, heroic: 0, key: 0, best: 0, best_time: 0.0, deepest: 0 });
        c.dungeons.last_mut().unwrap()
    }
}

/// Which ways in are open to the hero.
pub fn choices(c: &Character, d: &DungeonDef) -> Vec<Difficulty> {
    let mut v = vec![Difficulty::Normal, Difficulty::Hard];
    // (Emberdawn: a torment more with every ten levels from the twentieth)
    for n in 1..=4u32 {
        if c.level >= 10 + 10 * n {
            v.push(Difficulty::Torment(n));
        }
    }
    if c.level >= 30 {
        v.push(Difficulty::Heroic);
        let r = record(c, d.id);
        for n in 1..=r.key {
            v.push(Difficulty::Path(n));
        }
    }
    v
}

/// The moods of the Glutpfad: from level 2, 4 and 7 one more, which ones by the day.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Affix {
    /// the masters: more life, harder blows
    Tyrannical,
    /// the others: more life
    Fortified,
    /// the others rage when wounded
    Raging,
    /// the others burst when they die
    Bursting,
    /// the ground shakes now and then, striking everyone
    Quaking,
    /// fire breaks from the ground under the party
    Volcanic,
    /// shades of the veil come out of the dark
    Veiled,
}

impl Affix {
    pub fn name(self) -> &'static str {
        match self {
            Affix::Tyrannical => "Herrisch",
            Affix::Fortified => "Gepanzert",
            Affix::Raging => "Todeswut",
            Affix::Bursting => "Funkenflug",
            Affix::Quaking => "Erdstöße",
            Affix::Volcanic => "Glutboden",
            Affix::Veiled => "Verschleiert",
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Affix::Tyrannical => "Bossgegner haben 30 % mehr Leben und treffen 15 % härter.",
            Affix::Fortified => "Gewöhnliche Gegner haben 25 % mehr Leben.",
            Affix::Raging => "Gewöhnliche Gegner geraten unter 30 % Leben in Raserei.",
            Affix::Bursting => "Sterbende Gegner bersten: tretet aus dem Kreis!",
            Affix::Quaking => "Immer wieder bebt der Boden und trifft die ganze Gruppe.",
            Affix::Volcanic => "Im Kampf bricht Feuer unter Euch aus dem Boden.",
            Affix::Veiled => "Im Kampf treten Schemen des Rußes aus der Dunkelheit.",
        }
    }
}

/// The game's day: it turns at 03:00 UTC (early morning in Europe), not at midnight, so an evening's play stays one day.
pub fn today() -> u64 {
    crate::save::now_secs().saturating_sub(3 * 3600) / 86_400
}

pub fn affixes(diff: Difficulty, day: u64) -> Vec<Affix> {
    let Difficulty::Path(n) = diff else { return vec![] };
    let mut v = Vec::new();
    if n >= 2 {
        v.push(if day % 2 == 0 { Affix::Tyrannical } else { Affix::Fortified });
    }
    if n >= 4 {
        v.push([Affix::Raging, Affix::Bursting, Affix::Quaking][(day / 2 % 3) as usize]);
    }
    if n >= 7 {
        v.push([Affix::Volcanic, Affix::Veiled][(day / 3 % 2) as usize]);
    }
    v
}

/// The moods of the depths (6.2): below the first level a hall has moods of its own, drawn anew with every visit, so
/// that going deeper is not the same hall again with more life. One at depth 2 (of the milder ones), two at depth 3,
/// three from depth 4; none that the hall already has.
pub fn depth_moods(depth: u32, seed: u64, have: &[Affix]) -> Vec<Affix> {
    if depth < 2 {
        return vec![];
    }
    let mut rng = Rng::new(seed ^ (depth as u64).wrapping_mul(7919) ^ 0xA5C3);
    let mut mild: Vec<Affix> = [Affix::Fortified, Affix::Raging, Affix::Bursting].into_iter().filter(|a| !have.contains(a)).collect();
    let mut harsh: Vec<Affix> = [Affix::Quaking, Affix::Volcanic, Affix::Veiled].into_iter().filter(|a| !have.contains(a)).collect();
    let mut v = Vec::new();
    let mut draw = |pool: &mut Vec<Affix>, v: &mut Vec<Affix>| {
        if !pool.is_empty() {
            let i = (rng.next_u32() as usize) % pool.len();
            v.push(pool.remove(i));
        }
    };
    draw(&mut mild, &mut v);
    if depth >= 3 {
        draw(&mut harsh, &mut v);
    }
    if depth >= 4 {
        draw(&mut mild, &mut v);
    }
    v
}

/// The way in chosen at the gate (set by the recruiter's dialogue, taken up on arrival).
#[derive(Resource, Default, Clone)]
pub struct Plan(pub Option<(DungeonId, Difficulty)>);

/// The visit under way.
#[derive(Resource, Clone)]
pub struct Run {
    pub id: DungeonId,
    pub diff: Difficulty,
    pub affixes: Vec<Affix>,
    /// seconds since coming in (the Glutpfad's clock), with the time lost to deaths
    pub t: f32,
    pub deaths: u32,
    pub killed: [bool; 8],
    pub done: bool,
    /// the level of its foes
    pub level: u32,
    /// how deep down: 1 the hall as one comes in, each rift below it one more (Emberdawn)
    pub depth: u32,
    /// foes slain on this level (for the summary at the end)
    pub slain: u32,
    /// seconds for the moods' strikes
    quake: f32,
    volcano: f32,
    veil: f32,
}

/// The experience and magic find of the way the hero is on right now (1.0 both out in the world), for the spoils
/// and experience of each kill (Emberdawn).
pub static BONUS: std::sync::RwLock<(f32, f32)> = std::sync::RwLock::new((1.0, 1.0));

pub fn bonus() -> (f32, f32) {
    BONUS.read().map(|b| *b).unwrap_or((1.0, 1.0))
}

fn keep_bonus(run: Option<Res<Run>>) {
    // (deeper down a little more of both)
    let want = run.map(|r| {
        let (x, f) = r.diff.bonus();
        let k = 1.0 + 0.1 * r.depth.saturating_sub(1) as f32;
        (x * k, f * k)
    }).unwrap_or((1.0, 1.0));
    if bonus() != want {
        if let Ok(mut b) = BONUS.write() {
            *b = want;
        }
    }
}

/// The depth the next visit starts at (set by a rift to the level below; 0: the top).
#[derive(Resource, Default)]
pub struct NextDepth(pub u32);

/// The rift down to the next level of a hall, opened when its last master falls: walking into it lays the hall out
/// anew, a level deeper, with stronger foes and better spoils.
#[derive(Component)]
pub struct Descent;

/// How much stronger the foes are at a depth (life, blows) and how many levels higher.
/// (Emberdawn 3.0: the second depth at the hero's own level and blows +8 % a depth; with +1 level and +10 % the
/// second depth was a wall, on Normal as well as on Hart.)
pub fn depth_scale(depth: u32) -> (f32, f32, u32) {
    let k = depth.saturating_sub(1) as i32;
    (1.16f32.powi(k), 1.08f32.powi(k), (k - 1).max(0) as u32)
}

/// The foe level of a hall on Normal (Emberdawn): from the second depth down the hall grows with the hero, so that
/// a hero who has outgrown it still finds it hard below.
fn normal_levels(d: &DungeonDef, c: &Character, depth: u32) -> (u32, u32) {
    if depth > 1 {
        (c.level.max(d.levels.0), c.level.max(d.levels.1))
    } else {
        d.levels
    }
}

/// A foe from below the first depth: "… der Tiefe" by its name (Emberdawn).
#[derive(Component)]
pub struct Ashen;

/// Every piece of a hall (taken down when the hero leaves).
#[derive(Component)]
pub struct DungeonPiece;

/// The stone floor under a whole hall (taken down with it, never hidden for distance).
#[derive(Component)]
pub struct DungeonFloor;

/// A foe of a hall: its master's place among the three, if it is one.
#[derive(Component)]
pub struct DungeonMob {
    pub boss: Option<usize>,
}

/// More life and harder blows, laid on when it appears; and for an elite, its name, its rank and its size.
#[derive(Component)]
pub struct Scaled {
    pub hp: f32,
    pub dmg: f32,
    pub elite: Option<(&'static str, Rank, f32)>,
}

/// In a game for two the foes are harder: two heroes strike them, so they have twice the life, and their blows are a quarter harder.
pub const TWO_HP: f32 = 2.0;
pub const TWO_DMG: f32 = 1.25;

/// Every foe that appears in a game for two (out in the world and in the halls alike, laid on top of a hall's own scaling).
fn two_heroes_harder(partner: Option<Res<crate::save::Partner>>, mut q: Query<(&mut Unit, &mut Stats), (Added<Enemy>, Without<crate::combat::ai::PetAi>)>) {
    if partner.is_none() {
        return;
    }
    for (mut u, mut st) in &mut q {
        if u.faction != Faction::Hostile {
            continue;
        }
        u.max_hp *= TWO_HP;
        u.hp *= TWO_HP;
        st.weapon_min *= TWO_DMG;
        st.weapon_max *= TWO_DMG;
        st.spell_base *= TWO_DMG;
    }
}

fn apply_scaling(mut commands: Commands, mut q: Query<(Entity, &Scaled, &mut Unit, &mut Stats, &mut Transform, Has<Ashen>), Added<Scaled>>) {
    for (e, s, mut u, mut st, mut tf, ashen) in &mut q {
        u.max_hp *= s.hp;
        u.hp = u.max_hp;
        st.weapon_min *= s.dmg;
        st.weapon_max *= s.dmg;
        st.spell_base *= s.dmg;
        if let Some((name, rank, grow)) = s.elite {
            u.name = name.to_string();
            u.rank = rank;
            u.radius *= grow;
            u.height *= grow;
            tf.scale = Vec3::splat(grow);
        }
        if ashen && !u.name.contains(" der ") && !u.name.contains(" des ") && !u.name.contains(" die ") {
            u.name = format!("{} der Tiefe", u.name);
        }
        commands.entity(e).try_remove::<Scaled>();
    }
}

/// Make a foe one of a pack of champions (Emberdawn): tougher, worth more, and with a way of its kind. `hp` and `dmg`
/// are the pack's own scaling, which this multiplies.
pub fn make_champion(commands: &mut Commands, e: Entity, en: crate::data::enemies::En, kind: EliteKind, hp: f32, dmg: f32, rng: &mut Rng) {
    let name: &'static str = Box::leak(format!("{} {}", crate::data::enemies::def(en).name, kind.champion_title()).into_boxed_str());
    commands.entity(e).try_insert((Elite { kind, cd: rng.range(2.0, 5.0), cried: false }, Scaled { hp: hp * 2.4, dmg: dmg * 1.2, elite: Some((name, Rank::Elite, 1.12)) }));
}

/// A pack's leader, or a rare master: what it does, and when next.
#[derive(Component)]
pub struct Elite {
    pub kind: EliteKind,
    pub cd: f32,
    /// the war cry, once
    pub cried: bool,
}

/// One of Kor's glowlings: it makes for its master and, reaching him, feeds him. Kill it on the way!
#[derive(Component)]
pub struct Feeder {
    pub boss: Entity,
}

/// What the elites do, besides fighting as their kind does.
#[allow(clippy::too_many_arguments)]
fn elite_ai(
    mut commands: Commands,
    time: Res<Time>,
    vfxa: Res<VfxAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mobs: Query<(Entity, &mut Enemy, &Transform, &Unit, &Stats, Option<&mut Elite>, &mut crate::combat::Auras, &mut crate::models::AnimCtl)>,
    targets: Query<&Transform, (Or<(With<Player>, With<crate::combat::PlayerTwo>, With<Companion>)>, Without<Enemy>)>,
    mut toasts: MessageWriter<Toast>,
    mut sfx: MessageWriter<Sfx>,
) {
    let dt = time.delta_secs();
    let mut cries: Vec<Vec3> = Vec::new();
    let mut shields: Vec<(Vec3, Entity)> = Vec::new();
    for (e, mut en, tf, u, st, elite, _, mut anim) in &mut mobs {
        let Some(mut el) = elite else { continue };
        if u.dead || en.state != AiState::Chase {
            continue;
        }
        el.cd -= dt;
        let pos = tf.translation;
        let tp = en.target.and_then(|t| targets.get(t).ok()).map(|t| t.translation).unwrap_or(pos + Vec3::Z);
        let fdir = Vec2::new(tp.x - pos.x, tp.z - pos.z).normalize_or(Vec2::Y);
        let hit = st.weapon_max.max(st.spell_base);
        match el.kind {
            EliteKind::Cleave if el.cd <= 0.0 && tp.distance(pos) < 9.0 => {
                el.cd = 8.0;
                let mut g = GroundEffect::new(e, Faction::Hostile, pos, 7.0, hit * 2.0, School::Physical);
                g.shape = Shape::Cone(fdir, 0.6);
                g.delay = 1.3;
                g.telegraph = Some(vfx::telegraph(&mut commands, &vfxa, &mut meshes, pos, g.shape, 7.0, 1.3));
                commands.spawn((g, DespawnOnExit(AppState::Playing)));
                anim.trigger(crate::assets::Anim::Attack2H);
                sfx.write(Sfx::at("telegraph", pos));
            }
            EliteKind::Nova if el.cd <= 0.0 => {
                el.cd = 11.0;
                let school = crate::data::enemies::def(en.id).school;
                let mut g = GroundEffect::new(e, Faction::Hostile, pos, 6.5, hit * 2.2, if school == School::Physical { School::Nature } else { school });
                g.delay = 1.8;
                g.telegraph = Some(vfx::telegraph(&mut commands, &vfxa, &mut meshes, pos, Shape::Circle, 6.5, 1.8));
                commands.spawn((g, DespawnOnExit(AppState::Playing)));
                sfx.write(Sfx::at("telegraph", pos));
            }
            EliteKind::Warcry if !el.cried && u.hp_frac() < 0.5 => {
                el.cried = true;
                cries.push(pos);
                toasts.write(Toast::emote(&format!("{} stößt einen Kriegsschrei aus – die Gegner geraten in Raserei!", u.name)));
                anim.trigger(crate::assets::Anim::Taunt);
                vfx::aoe_burst(&mut commands, &vfxa, pos, 6.0, School::Fire, 1.2);
                sfx.write(Sfx::at("boss_roar", pos));
            }
            EliteKind::Mender if el.cd <= 0.0 && en.cast.is_none() => {
                el.cd = 12.0;
                en.cast = Some(crate::combat::ai::EnemyCast { name: "Heilung der Schar", elapsed: 0.0, time: 2.6, kind: crate::combat::ai::CastKind::GroupHeal });
                anim.hold = Some(crate::assets::Anim::CastLoop);
                vfx::hand_sigil_on(&mut commands, e, Vec3::new(0.0, u.height * 0.65, 0.75), School::Nature, 2.2, 2.8, 1.2);
            }
            EliteKind::Molten if el.cd <= 0.0 => {
                // (Emberdawn: fewer pools, so that a pack of them does not lay a carpet of fire over the hero)
                el.cd = 2.6;
                let mut g = GroundEffect::new(e, Faction::Hostile, pos, 2.1, hit * 0.4, School::Fire);
                g.delay = 0.7;
                g.ticks = 6;
                g.interval = 0.6;
                g.telegraph = Some(vfx::telegraph(&mut commands, &vfxa, &mut meshes, pos, Shape::Circle, 2.1, 0.7));
                commands.spawn((g, DespawnOnExit(AppState::Playing)));
                let sign = vfx::ground_sigil(&mut commands, &vfxa, pos, 2.1, School::Fire, 4.1);
                commands.entity(sign).try_insert(FoeSign);
            }
            EliteKind::Frozen if el.cd <= 0.0 && tp.distance(pos) < 22.0 => {
                el.cd = 7.0;
                for k in 0..3 {
                    let a = k as f32 * 2.1 + el.cd;
                    let at = tp + Vec3::new(a.cos(), 0.0, a.sin()) * if k == 0 { 0.0 } else { 3.2 };
                    let mut g = GroundEffect::new(e, Faction::Hostile, at, 2.6, hit * 1.5, School::Frost);
                    g.delay = 1.7;
                    g.telegraph = Some(vfx::telegraph(&mut commands, &vfxa, &mut meshes, at, Shape::Circle, 2.6, 1.7));
                    commands.spawn((g, DespawnOnExit(AppState::Playing)));
                    // (blue frost writing over the warning: one sees at once which champion it is)
                    let sign = vfx::ground_sigil(&mut commands, &vfxa, at, 2.6, School::Frost, 2.0);
                commands.entity(sign).try_insert(FoeSign);
                }
                sfx.write(Sfx::at("telegraph", tp));
            }
            EliteKind::Desecrator if el.cd <= 0.0 && tp.distance(pos) < 22.0 => {
                el.cd = 5.5;
                let mut g = GroundEffect::new(e, Faction::Hostile, tp, 2.6, hit * 0.4, School::Shadow);
                g.delay = 0.9;
                g.ticks = 7;
                g.interval = 0.5;
                g.telegraph = Some(vfx::telegraph(&mut commands, &vfxa, &mut meshes, tp, Shape::Circle, 2.6, 0.9));
                commands.spawn((g, DespawnOnExit(AppState::Playing)));
                let sign = vfx::ground_sigil(&mut commands, &vfxa, tp, 2.6, School::Shadow, 4.4);
                commands.entity(sign).try_insert(FoeSign);
            }
            EliteKind::Swift => {
                en.enraged = true;
            }
            EliteKind::Shielder if el.cd <= 0.0 => {
                el.cd = 13.0;
                shields.push((pos, e));
                // (Emberdawn: a small sign under the shielder, not a circle over half the screen)
                let sign = vfx::ground_sigil(&mut commands, &vfxa, pos, 2.4, School::Arcane, 1.2);
                commands.entity(sign).try_insert(FoeSign);
            }
            _ => {}
        }
    }
    if cries.is_empty() && shields.is_empty() {
        return;
    }
    for (_, mut en, tf, u, _, _, mut auras, _) in &mut mobs {
        if u.dead {
            continue;
        }
        if cries.iter().any(|c| c.distance(tf.translation) < 18.0) {
            en.enraged = true;
        }
        if let Some((_, by)) = shields.iter().find(|(c, _)| c.distance(tf.translation) < 15.0) {
            auras.apply(crate::combat::Aura::new("elite_shield", "Rußschild", crate::combat::AuraKind::Shield(u.max_hp * 0.15), 10.0, School::Arcane, crate::data::abilities::Glyph::Shield, true).from(*by));
        }
    }
}

/// The masters' own ways: Kor's glowlings make for him to feed him; Grauna is shielded while her curse spirits live;
/// Brak hunts one of the party at a time.
#[allow(clippy::too_many_arguments)]
fn boss_ways(
    mut commands: Commands,
    time: Res<Time>,
    vfxa: Res<VfxAssets>,
    terrain: Res<crate::world::terrain::Terrain>,
    mut mobs: Query<(Entity, &mut Enemy, &mut Transform, &Unit, &mut crate::combat::Auras, Has<crate::combat::ai::AddSpawn>, Option<&Feeder>, &mut crate::combat::Threat, &mut crate::models::AnimCtl), With<DungeonMob>>,
    adds: Query<(Entity, &Enemy, &Transform), (With<crate::combat::ai::AddSpawn>, Without<DungeonMob>, Without<Feeder>)>,
    party: Query<(Entity, &Transform, &Unit), (Or<(With<Player>, With<crate::combat::PlayerTwo>, With<Companion>)>, Without<Enemy>)>,
    mut dmg: MessageWriter<DamageMsg>,
    mut toasts: MessageWriter<Toast>,
    mut hunt: Local<f32>,
) {
    let dt = time.delta_secs();
    // (adds a master calls are not of the hall's own: they are marked as its foes here, and Kor's glowlings as his feeders)
    let kor = mobs.iter().find(|m| m.1.id == En::Kor && !m.3.dead).map(|m| (m.0, m.2.translation));
    for (a, en, tf) in &adds {
        let mut ec = commands.entity(a);
        ec.insert((DungeonMob { boss: None }, DungeonPiece));
        if let (En::Glutling, Some((k, kp))) = (en.id, kor) {
            if kp.distance(tf.translation) < 26.0 {
                ec.insert(Feeder { boss: k });
            }
        }
    }
    let kor_pos = kor.map(|k| k.1);
    let mut fed: Vec<Entity> = Vec::new();
    for (e, _, mut tf, u, _, _, feeder, _, mut anim) in &mut mobs {
        let (Some(f), Some(kp)) = (feeder, kor_pos) else { continue };
        if u.dead {
            continue;
        }
        let to = (kp - tf.translation).with_y(0.0);
        if to.length() < 3.0 {
            let _ = f.boss;
            fed.push(e);
            continue;
        }
        let step = to.normalize() * 2.2 * dt;
        tf.translation += step;
        tf.translation.y = crate::world::terrain::ground_height(&terrain, tf.translation.x, tf.translation.z);
        tf.rotation = Quat::from_rotation_y(to.x.atan2(to.z));
        anim.speed = 2.2;
    }
    if !fed.is_empty() {
        for f in &fed {
            commands.entity(*f).try_despawn();
        }
        if let Some((k, kp)) = kor {
            if let Ok((_, _, _, ku, ..)) = mobs.get(k) {
                let amount = ku.max_hp * 0.07 * fed.len() as f32;
                dmg.write(DamageMsg { src: Some(k), dst: k, amount, school: School::Fire, kind: DmgKind::Heal, crit: false, quiet: false });
            }
            vfx::aoe_burst(&mut commands, &vfxa, kp, 4.0, School::Fire, 1.3);
            toasts.write(Toast::emote("Ein Zunderling verschmilzt mit Zunn und nährt ihn! Fangt sie ab!"));
        }
    }
    // Grauna's ward
    let wisps: Vec<Vec3> = mobs.iter().filter(|m| m.1.id == En::MoorWisp && m.5 && !m.3.dead).map(|m| m.2.translation).collect();
    for (_, mut en, tf, u, mut auras, ..) in &mut mobs {
        if en.id != En::Grauna || u.dead || !(en.phase == 1 || en.phase == 3) {
            continue;
        }
        if wisps.iter().any(|w| w.distance(tf.translation) < 40.0) {
            auras.apply(crate::combat::Aura::new("ward", "Hexenschild", crate::combat::AuraKind::DamageTaken(0.0), 0.4, School::Shadow, crate::data::abilities::Glyph::Shield, true));
        } else {
            en.phase += 1;
            toasts.write(Toast::emote("Die Fluchgeister sind gebannt – Murgas Schild bricht!"));
        }
    }
    // Brak's hunt
    *hunt -= dt;
    if *hunt <= 0.0 {
        *hunt = 14.0;
        for (_, en, tf, u, _, _, _, mut threat, _) in &mut mobs {
            if en.id != En::Brak || u.dead || en.state != AiState::Chase {
                continue;
            }
            let far = party.iter().filter(|p| !p.2.dead && p.1.translation.distance(tf.translation) < 45.0).max_by(|a, b| a.1.translation.distance(tf.translation).partial_cmp(&b.1.translation.distance(tf.translation)).unwrap_or(std::cmp::Ordering::Equal));
            if let Some((t, _, tu)) = far {
                threat.taunt(t, 6.0);
                toasts.write(Toast::emote(&format!("Dorrak hat {} ins Visier genommen – weicht ihm aus!", tu.name)));
            }
        }
    }
}

// ---------------------------------------------------------------- building a hall

struct Kit {
    floor: &'static [&'static str],
    wall: &'static [&'static str],
    props: &'static [&'static str],
    light: Color,
    school: School,
}

/// A hall's kit: its theme's, in the light of its own land for the halls of the Splitterlande (storm-white in the
/// sky, the void's violet in the astral expanse, the spores' teal, the prisms' rose).
fn kit_of(d: &DungeonDef) -> Kit {
    use crate::data::dungeons::DungeonId as D;
    let mut k = kit(d.theme);
    let tint = match d.id {
        D::CloudTemple => Some((Color::srgb(0.82, 0.9, 1.0), School::Arcane)),
        D::StormEyrie => Some((Color::srgb(0.7, 0.8, 1.0), School::Arcane)),
        D::LizardNest => Some((Color::srgb(1.0, 0.7, 0.35), School::Nature)),
        D::MyceliumBrood => Some((Color::srgb(0.55, 1.0, 0.75), School::Nature)),
        D::RotGrottoes => Some((Color::srgb(0.45, 1.0, 0.6), School::Nature)),
        D::PrismMines => Some((Color::srgb(1.0, 0.75, 0.92), School::Holy)),
        D::SingingDome => Some((Color::srgb(0.95, 0.8, 1.0), School::Holy)),
        D::Observatory => Some((Color::srgb(0.65, 0.6, 1.0), School::Arcane)),
        D::SoulWell => Some((Color::srgb(0.55, 0.5, 1.0), School::Shadow)),
        D::VoidThrone => Some((Color::srgb(0.75, 0.42, 1.0), School::Shadow)),
        D::SighingWreck => Some((Color::srgb(0.45, 0.95, 0.9), School::Frost)),
        D::SunkenCity => Some((Color::srgb(0.5, 0.9, 1.0), School::Frost)),
        D::SkullHalls => Some((Color::srgb(0.75, 0.85, 1.0), School::Frost)),
        D::TitanHeart => Some((Color::srgb(1.0, 0.6, 0.3), School::Fire)),
        D::DuskTower => Some((Color::srgb(0.6, 0.55, 1.0), School::Shadow)),
        D::MoonGrave => Some((Color::srgb(0.85, 0.88, 1.0), School::Arcane)),
        D::DuskCrown => Some((Color::srgb(0.7, 0.5, 1.0), School::Shadow)),
        _ => None,
    };
    if let Some((light, school)) = tint {
        k.light = light;
        k.school = school;
    }
    k
}

fn kit(t: Theme) -> Kit {
    match t {
        Theme::Grotto => Kit {
            floor: &["models/dungeon/floor_dirt_large.glb", "models/dungeon/floor_dirt_large_rocky.glb", "models/dungeon/floor_dirt_large.glb"],
            wall: &["models/dungeon/wall_broken.glb", "models/dungeon/wall_cracked.glb", "models/dungeon/wall.glb"],
            props: &["models/dungeon/barrel_large.glb", "models/dungeon/crates_stacked.glb", "models/dungeon/keg.glb", "models/dungeon/box_stacked.glb", "models/dungeon/rubble_large.glb", "models/dungeon/barrel_small_stack.glb", "models/dungeon/rubble_half.glb"],
            light: Color::srgb(0.45, 0.85, 0.9),
            school: School::Frost,
        },
        Theme::Forge => Kit {
            floor: &["models/dungeon/floor_tile_large.glb", "models/dungeon/floor_tile_big_grate.glb", "models/dungeon/floor_tile_large.glb", "models/dungeon/floor_tile_large_rocks.glb"],
            wall: &["models/dungeon/wall.glb", "models/dungeon/wall_pillar.glb", "models/dungeon/wall.glb"],
            props: &["models/dungeon/keg_decorated.glb", "models/dungeon/sword_shield.glb", "models/dungeon/table_long_decorated_A.glb", "models/dungeon/barrel_large.glb", "models/dungeon/chest.glb", "models/dungeon/rubble_half.glb"],
            light: Color::srgb(1.0, 0.55, 0.25),
            school: School::Fire,
        },
        Theme::Frost => Kit {
            floor: &["models/dungeon/floor_dirt_large_rocky.glb", "models/dungeon/floor_tile_large_rocks.glb", "models/dungeon/floor_dirt_large.glb"],
            wall: &["models/dungeon/wall_arched.glb", "models/dungeon/wall_cracked.glb", "models/dungeon/wall.glb"],
            props: &["models/dungeon/pillar.glb", "models/dungeon/rubble_large.glb", "models/dungeon/column.glb", "models/dungeon/rubble_half.glb", "models/grave/coffin.gltf"],
            light: Color::srgb(0.6, 0.8, 1.0),
            school: School::Frost,
        },
        Theme::Castle => Kit {
            floor: &["models/dungeon/floor_tile_large.glb", "models/dungeon/floor_tile_large_rocks.glb", "models/dungeon/floor_tile_large.glb"],
            wall: &["models/dungeon/wall.glb", "models/dungeon/wall_arched.glb", "models/dungeon/wall.glb", "models/dungeon/wall_cracked.glb"],
            props: &["models/grave/coffin_decorated.gltf", "models/grave/skull_candle.gltf", "models/grave/candle_triple.gltf", "models/grave/coffin.gltf", "models/grave/ribcage.gltf", "models/dungeon/candle_triple.glb", "models/grave/grave_A_destroyed.gltf"],
            light: Color::srgb(1.0, 0.72, 0.5),
            school: School::Shadow,
        },
        Theme::Burrow => Kit {
            floor: &["models/dungeon/floor_dirt_large.glb", "models/dungeon/floor_dirt_large_rocky.glb", "models/dungeon/floor_dirt_large.glb"],
            wall: &["models/dungeon/wall_broken.glb"],
            props: &["models/dungeon/rubble_large.glb", "models/grave/bone_A.gltf", "models/dungeon/rubble_half.glb", "models/grave/ribcage.gltf", "models/dungeon/barrel_small_stack.glb", "models/dungeon/box_stacked.glb", "models/grave/skull.gltf"],
            light: Color::srgb(1.0, 0.68, 0.38),
            school: School::Nature,
        },
        Theme::Crypt => Kit {
            floor: &["models/dungeon/floor_tile_large_rocks.glb", "models/dungeon/floor_tile_large.glb", "models/dungeon/floor_tile_large_rocks.glb"],
            wall: &["models/dungeon/wall_cracked.glb", "models/dungeon/wall_arched.glb", "models/dungeon/wall.glb", "models/dungeon/wall_broken.glb"],
            props: &["models/grave/coffin.gltf", "models/grave/skull_candle.gltf", "models/grave/grave_A_destroyed.gltf", "models/grave/coffin_decorated.gltf", "models/grave/ribcage.gltf", "models/grave/candle_triple.gltf", "models/grave/bone_A.gltf"],
            light: Color::srgb(0.55, 0.95, 0.72),
            school: School::Shadow,
        },
        Theme::Lair => Kit {
            floor: &["models/dungeon/floor_dirt_large_rocky.glb", "models/dungeon/floor_tile_large_rocks.glb", "models/dungeon/floor_dirt_large_rocky.glb"],
            wall: &["models/dungeon/wall_broken.glb"],
            props: &["models/dungeon/rubble_large.glb", "models/dungeon/rubble_half.glb", "models/grave/ribcage.gltf", "models/grave/bone_A.gltf", "models/dungeon/chest_gold.glb"],
            light: Color::srgb(1.0, 0.42, 0.2),
            school: School::Fire,
        },
        Theme::Temple => Kit {
            floor: &["models/dungeon/floor_tile_large.glb", "models/dungeon/floor_tile_large.glb", "models/dungeon/floor_tile_large_rocks.glb"],
            wall: &["models/dungeon/wall_arched.glb", "models/dungeon/wall_pillar.glb", "models/dungeon/wall_arched.glb", "models/dungeon/wall.glb"],
            props: &["models/dungeon/column.glb", "models/dungeon/pillar.glb", "models/dungeon/chest_gold.glb", "models/dungeon/candle_triple.glb", "models/dungeon/rubble_half.glb", "models/grave/shrine.gltf"],
            light: Color::srgb(1.0, 0.86, 0.55),
            school: School::Holy,
        },
        Theme::IceHall => Kit {
            floor: &["models/dungeon/floor_tile_large.glb", "models/dungeon/floor_tile_large_rocks.glb", "models/dungeon/floor_tile_large.glb"],
            wall: &["models/dungeon/wall.glb", "models/dungeon/wall_arched.glb", "models/dungeon/wall_pillar.glb", "models/dungeon/wall_cracked.glb"],
            props: &["models/dungeon/sword_shield.glb", "models/dungeon/barrel_large.glb", "models/dungeon/pillar.glb", "models/dungeon/rubble_half.glb", "models/dungeon/trunk_large_A.glb"],
            light: Color::srgb(0.62, 0.82, 1.0),
            school: School::Frost,
        },
    }
}

/// A lump of rock, cheaper than the land's (fewer faces: a cave's walls are hundreds of them).
fn rock(mb: &mut crate::world::meshgen::MeshBuf, at: Vec3, s: Vec3, colour: Vec3, rng: &mut Rng) {
    rock_facing(mb, at, s, colour, rng.f() * std::f32::consts::TAU, rng);
}

/// A lump of rock turned to lie along a wall (its long side along `yaw`): slabs, so that the rocks read as a wall.
fn rock_facing(mb: &mut crate::world::meshgen::MeshBuf, at: Vec3, s: Vec3, colour: Vec3, yaw: f32, rng: &mut Rng) {
    let m = Sphere::new(1.0).mesh().ico(2).unwrap();
    let seed = rng.next_u32();
    let rot = Quat::from_rotation_y(yaw + rng.range(-0.3, 0.3)) * Quat::from_rotation_x(rng.range(-0.2, 0.2)) * Quat::from_rotation_z(rng.range(-0.15, 0.15));
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else { return };
    let base = mb.pos.len() as u32;
    for v in p {
        let d = Vec3::from(*v);
        let n = crate::util::value_noise(d.x * 1.9 + d.z * 0.7, d.y * 1.7 + d.z * 1.3, seed) * 0.45 + crate::util::value_noise(d.x * 4.1, d.z * 4.1 + d.y * 2.3, seed + 5) * 0.18;
        // (cut flat where it bulges: faces of broken rock)
        let k = (0.78 + n * 0.5).min(1.0);
        let q = d * s * k;
        mb.pos.push((at + rot * q).to_array());
        mb.nrm.push((rot * (d / s)).normalize().to_array());
        let shade = 0.8 + 0.35 * (d.y * 0.5 + 0.5);
        mb.col.push([colour.x * shade, colour.y * shade, colour.z * shade, 1.0]);
    }
    if let Some(bevy::mesh::Indices::U32(ix)) = m.indices() {
        mb.idx.extend(ix.iter().map(|i| i + base));
    } else if let Some(bevy::mesh::Indices::U16(ix)) = m.indices() {
        mb.idx.extend(ix.iter().map(|i| *i as u32 + base));
    }
}

/// What raising a hall needs.
struct Raise<'a> {
    server: &'a AssetServer,
    meshes: &'a mut Assets<Mesh>,
    solids: &'a mut Assets<crate::paint::SolidMat>,
    mats: &'a mut Assets<StandardMaterial>,
    pa: &'a ProcAssets,
}

/// Raise a hall: its floor; its walls wherever floor meets nothing (built walls with torches in a forge or a castle,
/// walls of piled rock in a cave); what each room holds (pools of sea water, channels of molten iron, crystals of ice;
/// the beds of the barracks, the racks of the armoury, the long tables of the knights' hall, the shelves of the
/// library, the coffins of the chapel, the banners and the gold of the throne room); lights of its colour; the way out.
fn build(commands: &mut Commands, ra: &mut Raise, colliders: &mut Colliders, d: &DungeonDef, built_colliders: bool) {
    let k = kit_of(d);
    let o = d.origin;
    let server = ra.server;
    let mut rng = Rng::new(d.id as u64 * 1_000_003 + 7 + d.seed);
    let put_scaled = |commands: &mut Commands, path: &'static str, x: f32, z: f32, yaw: f32, y: f32, scale: f32| {
        let scene: Handle<bevy::world_serialization::WorldAsset> = server.load(GltfAssetLabel::Scene(0).from_asset(path));
        commands.spawn((
            WorldAssetRoot(scene),
            Transform::from_xyz(o.x + x, o.y + y, o.z + z).with_rotation(Quat::from_rotation_y(yaw)).with_scale(Vec3::new(scale, 1.0, scale)),
            crate::world::towns::WorldModel,
            DungeonPiece,
            DespawnOnExit(AppState::Playing),
        ));
    };
    let put = |commands: &mut Commands, path: &'static str, x: f32, z: f32, yaw: f32, y: f32| put_scaled(commands, path, x, z, yaw, y, 1.0);
    let (mut x0, mut z0, mut x1, mut z1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for r in d.rooms {
        x0 = x0.min(r.x0);
        z0 = z0.min(r.z0);
        x1 = x1.max(r.x1);
        z1 = z1.max(r.z1);
    }
    let half = std::f32::consts::FRAC_PI_2;
    let cave = d.theme.cave();
    // ---------------------------------------------------------------- the floor (where four cells together are floor,
    // one tile twice as large: a quarter of the pieces to draw)
    let even = |v: i32| v.div_euclid(2) * 2;
    let mut laid = std::collections::HashSet::new();
    for cx in even(x0)..x1 {
        for cz in even(z0)..z1 {
            if cx.rem_euclid(2) != 0 || cz.rem_euclid(2) != 0 {
                continue;
            }
            if d.floor(cx, cz) && d.floor(cx + 1, cz) && d.floor(cx, cz + 1) && d.floor(cx + 1, cz + 1) {
                let f = k.floor[((cx * 7 + cz * 13).rem_euclid(97) as usize) % k.floor.len()];
                put_scaled(commands, f, cx as f32 * 4.0 + 4.0, cz as f32 * 4.0 + 4.0, 0.0, 0.0, 2.0);
                laid.extend([(cx, cz), (cx + 1, cz), (cx, cz + 1), (cx + 1, cz + 1)]);
            }
        }
    }
    // ---------------------------------------------------------------- a floor of stone under it all (between the tiles,
    // where they do not quite meet, stone and not the dark)
    {
        let (w, l) = ((x1 - x0) as f32 * 4.0 + 8.0, (z1 - z0) as f32 * 4.0 + 8.0);
        let cx = (x0 + x1) as f32 * 2.0;
        let cz = (z0 + z1) as f32 * 2.0;
        let base = match d.theme {
            Theme::Frost => Color::srgb(0.32, 0.36, 0.42),
            Theme::Forge => Color::srgb(0.22, 0.17, 0.14),
            Theme::Castle => Color::srgb(0.3, 0.28, 0.3),
            Theme::Grotto => Color::srgb(0.24, 0.22, 0.19),
            Theme::Burrow => Color::srgb(0.27, 0.2, 0.13),
            Theme::Crypt => Color::srgb(0.25, 0.27, 0.26),
            Theme::Lair => Color::srgb(0.17, 0.11, 0.09),
            Theme::Temple => Color::srgb(0.52, 0.45, 0.33),
            Theme::IceHall => Color::srgb(0.4, 0.46, 0.54),
        };
        let m = ra.mats.add(StandardMaterial { base_color: base, perceptual_roughness: 0.95, ..default() });
        commands.spawn((
            Mesh3d(ra.meshes.add(Plane3d::default().mesh().size(w, l))),
            MeshMaterial3d(m),
            Transform::from_xyz(o.x + cx, o.y - 0.03, o.z + cz),
            bevy::light::NotShadowCaster,
            DungeonFloor,
            DespawnOnExit(AppState::Playing),
        ));
    }
    // ---------------------------------------------------------------- the walls
    let rock_col = match d.theme {
        Theme::Frost => Vec3::new(0.5, 0.6, 0.74),
        Theme::Burrow => Vec3::new(0.42, 0.32, 0.22),
        Theme::Lair => Vec3::new(0.22, 0.16, 0.14),
        _ => Vec3::new(0.36, 0.34, 0.31),
    };
    let rock_mat = ra.solids.add(crate::paint::SolidMat {
        solid: crate::paint::SolidU {
            kind: Vec4::new(1.0, 0.85, 7.0, 0.55),
            moss: match d.theme {
                Theme::Frost => Vec4::new(0.88, 0.94, 1.0, 1.0),
                Theme::Burrow => Vec4::new(0.24, 0.36, 0.14, 1.0),
                Theme::Lair => Vec4::new(0.45, 0.16, 0.06, 1.0),
                _ => Vec4::new(0.16, 0.3, 0.2, 1.0),
            },
        },
    });
    let mut torch = 0u32;
    for (ri, room) in d.rooms.iter().enumerate() {
        let rc = room.centre();
        // (Emberdawn: the Aschentiefen: embers drift up in every great hall)
        let sz = room.size();
        if sz.x * sz.y >= 400.0 {
            commands.spawn((
                Transform::from_xyz(o.x + rc.x, o.y + 0.4, o.z + rc.y),
                Visibility::default(),
                vfx::AshDrift { half: sz * 0.45, rate: (sz.x * sz.y / 60.0).clamp(4.0, 20.0) },
                DungeonPiece,
                DespawnOnExit(AppState::Playing),
            ));
        }
        let mut rocks = crate::world::meshgen::MeshBuf::default();
        for cx in room.x0..room.x1 {
            for cz in room.z0..room.z1 {
                let (x, z) = (cx as f32 * 4.0 + 2.0, cz as f32 * 4.0 + 2.0);
                if !laid.contains(&(cx, cz)) && d.rooms.iter().position(|r| r.has(cx, cz)) == Some(ri) {
                    let f = k.floor[((cx * 7 + cz * 13).rem_euclid(97) as usize) % k.floor.len()];
                    put(commands, f, x, z, 0.0, 0.0);
                }
                if d.rooms.iter().position(|r| r.has(cx, cz)) != Some(ri) {
                    continue;
                }
                for (nx, nz, ex, ez, yaw) in [(cx + 1, cz, x + 2.0, z, -half), (cx - 1, cz, x - 2.0, z, half), (cx, cz + 1, x, z + 2.0, std::f32::consts::PI), (cx, cz - 1, x, z - 2.0, 0.0)] {
                    if d.floor(nx, nz) {
                        continue;
                    }
                    let out = Vec2::new(ex - x, ez - z).normalize();
                    // (Emberdawn: the camera looks down from the south-east, so the walls on those sides of a room
                    // stand between it and the hero: they are built as a low course only, as in the old games of the
                    // kind, and the room is seen as if cut open)
                    let toward_eye = out.x > 0.5 || out.y > 0.5;
                    if cave && toward_eye {
                        let along = Vec2::new(-out.y, out.x);
                        let yaw = along.x.atan2(along.y);
                        for t in [-1.0f32, 0.0, 1.0] {
                            let sz = rng.range(0.9, 1.3);
                            let at = Vec2::new(ex, ez) + along * (t * 1.5 + rng.range(-0.3, 0.3)) + out * (sz * 0.6 + 0.45);
                            rock_facing(&mut rocks, Vec3::new(at.x - rc.x, sz * 0.2, at.y - rc.y), Vec3::new(sz * 1.25, sz * 0.45, sz * 0.75), rock_col * rng.range(0.7, 0.9), yaw, &mut rng);
                        }
                    } else if toward_eye {
                        let w = k.wall[((cx * 3 + cz * 5 + nx).rem_euclid(31) as usize) % k.wall.len()];
                        let scene: Handle<bevy::world_serialization::WorldAsset> = server.load(GltfAssetLabel::Scene(0).from_asset(w));
                        commands.spawn((
                            WorldAssetRoot(scene),
                            Transform::from_xyz(o.x + ex, o.y, o.z + ez).with_rotation(Quat::from_rotation_y(yaw)).with_scale(Vec3::new(1.0, 0.22, 1.0)),
                            crate::world::towns::WorldModel,
                            DungeonPiece,
                            DespawnOnExit(AppState::Playing),
                        ));
                    } else if cave {
                        // (rock piled along the edge, a little outside it, two deep and two high)
                        let along = Vec2::new(-out.y, out.x);
                        let yaw = along.x.atan2(along.y);
                        // (slabs of rock along the edge, a little outside it: a low course, and above it a taller one set
                        // back, so that the wall leans away)
                        for t in [-1.0f32, 0.0, 1.0] {
                            let sz = rng.range(1.3, 1.9);
                            let at = Vec2::new(ex, ez) + along * (t * 1.5 + rng.range(-0.3, 0.3)) + out * (sz * 0.7 + 0.45);
                            rock_facing(&mut rocks, Vec3::new(at.x - rc.x, sz * 0.4, at.y - rc.y), Vec3::new(sz * 1.25, sz * 0.85, sz * 0.75), rock_col * rng.range(0.85, 1.1), yaw, &mut rng);
                        }
                        for t in [-0.5f32, 0.5] {
                            let sz = rng.range(1.5, 2.2);
                            let at = Vec2::new(ex, ez) + along * (t * 2.0 + rng.range(-0.4, 0.4)) + out * (sz * 0.8 + 1.1);
                            rock_facing(&mut rocks, Vec3::new(at.x - rc.x, 1.4 + sz * 0.35, at.y - rc.y), Vec3::new(sz * 1.2, sz * 0.8, sz * 0.8), rock_col * rng.range(0.78, 1.0), yaw, &mut rng);
                        }
                    } else {
                        let w = k.wall[((cx * 3 + cz * 5 + nx).rem_euclid(31) as usize) % k.wall.len()];
                        let scene: Handle<bevy::world_serialization::WorldAsset> = server.load(GltfAssetLabel::Scene(0).from_asset(w));
                        commands.spawn((
                            WorldAssetRoot(scene),
                            Transform::from_xyz(o.x + ex, o.y, o.z + ez).with_rotation(Quat::from_rotation_y(yaw)),
                            crate::world::towns::WorldModel,
                            DungeonPiece,
                            TallWall,
                            DespawnOnExit(AppState::Playing),
                        ));
                        torch += 1;
                        if torch % 3 == 0 {
                            let inward = -out * 0.4;
                            put(commands, "models/dungeon/torch_mounted.glb", ex + inward.x, ez + inward.y, yaw, 2.2);
                        }
                    }
                }
            }
        }
        if !rocks.is_empty() {
            commands.spawn((
                Mesh3d(ra.meshes.add(rocks.build())),
                MeshMaterial3d(rock_mat.clone()),
                Transform::from_xyz(o.x + rc.x, o.y, o.z + rc.y),
                bevy::light::NotShadowCaster,
                DungeonPiece,
                RoomRocks { x0: o.x + room.x0 as f32 * 4.0, z0: o.z + room.z0 as f32 * 4.0, x1: o.x + room.x1 as f32 * 4.0, z1: o.z + room.z1 as f32 * 4.0 },
                DespawnOnExit(AppState::Playing),
            ));
        }
    }
    // ---------------------------------------------------------------- what the rooms hold
    let glow = ra.pa.glow_mat.clone();
    // (Emberdawn: deep water, lit by the torches, so that a pool reads as a pool and neither as a bright teal sheet nor as a black pit)
    let water = ra.mats.add(StandardMaterial { base_color: Color::srgba(0.09, 0.24, 0.28, 0.82), alpha_mode: AlphaMode::Blend, perceptual_roughness: 0.18, reflectance: 0.6, ..default() });
    let lava = ra.mats.add(StandardMaterial { base_color: Color::srgb(1.0, 0.45, 0.1), emissive: LinearRgba::rgb(4.0, 1.2, 0.2), unlit: true, ..default() });
    for (i, r) in d.rooms.iter().enumerate() {
        let c = r.centre();
        let s = r.size();
        let great = s.x >= 24.0 && s.y >= 24.0;
        let along_wall = |rng: &mut Rng, j: usize| -> Option<(f32, f32, f32)> {
            // (a place against a wall of the room, not in a doorway; and which way it faces into the room)
            let along = rng.range(-0.42, 0.42);
            let (px, pz, yaw) = if j % 2 == 0 {
                let side = if j % 4 == 0 { -1.0 } else { 1.0 };
                (c.x + side * (s.x * 0.5 - 1.4), c.y + along * s.y, if side < 0.0 { half } else { -half })
            } else {
                let side = if j % 4 == 1 { -1.0 } else { 1.0 };
                (c.x + along * s.x, c.y + side * (s.y * 0.5 - 1.4), if side < 0.0 { 0.0 } else { std::f32::consts::PI })
            };
            let w = ((px / 4.0).floor() as i32, (pz / 4.0).floor() as i32);
            let edge = !d.floor(w.0 + 1, w.1) || !d.floor(w.0 - 1, w.1) || !d.floor(w.0, w.1 + 1) || !d.floor(w.0, w.1 - 1);
            edge.then_some((px, pz, yaw))
        };
        match r.kind {
            RoomKind::Pool => {
                // a pool of sea water in the middle, stones about it
                let pw = (s.x * 0.3).min(12.0);
                let pl = (s.y * 0.28).min(12.0);
                // (round, not a square whose corner cuts the picture from above)
                commands.spawn((
                    Mesh3d(ra.meshes.add(Circle::new(0.5).mesh().resolution(40))),
                    MeshMaterial3d(water.clone()),
                    Transform::from_xyz(o.x + c.x, o.y + 0.06, o.z + c.y).with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)).with_scale(Vec3::new(pw, pl, 1.0)),
                    crate::paint::KeepStandard,
                    bevy::light::NotShadowCaster,
                    DungeonPiece,
                    DespawnOnExit(AppState::Playing),
                ));
                let mut st = crate::world::meshgen::MeshBuf::default();
                for j in 0..10 {
                    let a = j as f32 / 10.0 * std::f32::consts::TAU;
                    let at = Vec3::new(a.cos() * pw * 0.52, 0.1, a.sin() * pl * 0.52);
                    let sz = rng.range(0.4, 0.9);
                    rock(&mut st, at, Vec3::new(sz, sz * 0.6, sz), rock_col * 1.1, &mut rng);
                }
                commands.spawn((Mesh3d(ra.meshes.add(st.build())), MeshMaterial3d(rock_mat.clone()), Transform::from_xyz(o.x + c.x, o.y, o.z + c.y), DungeonPiece, DespawnOnExit(AppState::Playing)));
            }
            RoomKind::Crystal | RoomKind::Hall | RoomKind::Corridor
                if i > 0
                    && (matches!(d.theme, Theme::Frost | Theme::IceHall) && r.kind != RoomKind::Corridor
                        || d.theme == Theme::Frost
                        || r.kind == RoomKind::Crystal
                        || matches!(d.id, crate::data::dungeons::DungeonId::Observatory | crate::data::dungeons::DungeonId::SoulWell | crate::data::dungeons::DungeonId::VoidThrone | crate::data::dungeons::DungeonId::MoonGrave | crate::data::dungeons::DungeonId::DuskCrown) && r.kind != RoomKind::Corridor) =>
            {
                // crystals growing from the walls (a few even in the passages): ice, or embers in a lair, or glass in a
                // temple
                let n = if r.kind == RoomKind::Crystal { 9 } else if r.kind == RoomKind::Hall { 4 } else { 1 };
                let tone = match (d.id, d.theme) {
                    (crate::data::dungeons::DungeonId::PrismMines | crate::data::dungeons::DungeonId::SingingDome, _) => LinearRgba::rgb(2.4, 1.4, 2.2),
                    (crate::data::dungeons::DungeonId::Observatory | crate::data::dungeons::DungeonId::SoulWell | crate::data::dungeons::DungeonId::VoidThrone | crate::data::dungeons::DungeonId::MoonGrave | crate::data::dungeons::DungeonId::DuskCrown, _) => LinearRgba::rgb(1.4, 0.8, 3.0),
                    (crate::data::dungeons::DungeonId::MyceliumBrood | crate::data::dungeons::DungeonId::RotGrottoes, _) => LinearRgba::rgb(0.5, 2.2, 1.6),
                    (_, Theme::Lair) => LinearRgba::rgb(2.6, 0.7, 0.2),
                    (_, Theme::Temple) => LinearRgba::rgb(1.6, 1.4, 0.8),
                    (_, Theme::Burrow) => LinearRgba::rgb(0.6, 1.8, 0.7),
                    (_, Theme::Crypt) => LinearRgba::rgb(0.6, 1.6, 1.0),
                    _ => LinearRgba::rgb(0.7, 1.4, 2.4),
                };
                let mut cr = crate::world::meshgen::MeshBuf::default();
                for j in 0..n {
                    let Some((px, pz, _)) = along_wall(&mut rng, j) else { continue };
                    for q in 0..4 {
                        let h = rng.range(0.8, 2.6);
                        let tilt = Quat::from_rotation_z(rng.range(-0.5, 0.5)) * Quat::from_rotation_x(rng.range(-0.5, 0.5));
                        let at = Vec3::new(px - c.x + rng.range(-0.6, 0.6), h * 0.4, pz - c.y + rng.range(-0.6, 0.6));
                        let col = tone * rng.range(0.7, 1.3);
                        cr.add_solid(&crate::world::meshgen::cone(0.22 + 0.05 * q as f32, h, 5), Transform::from_translation(at).with_rotation(tilt), col);
                    }
                }
                if !cr.is_empty() {
                    commands.spawn((Mesh3d(ra.meshes.add(cr.build())), MeshMaterial3d(glow.clone()), Transform::from_xyz(o.x + c.x, o.y, o.z + c.y), bevy::light::NotShadowCaster, DungeonPiece, DespawnOnExit(AppState::Playing)));
                }
            }
            RoomKind::Forge => {
                // channels of molten iron along the room, fire rising from them
                let long_x = s.x >= s.y;
                let len = if long_x { s.x } else { s.y } - 6.0;
                for side in [-1.0f32, 1.0] {
                    let off = (if long_x { s.y } else { s.x }) * 0.5 - 2.4;
                    let (px, pz) = if long_x { (c.x, c.y + side * off) } else { (c.x + side * off, c.y) };
                    let size = if long_x { Vec3::new(len, 0.08, 1.1) } else { Vec3::new(1.1, 0.08, len) };
                    commands.spawn((
                        Mesh3d(ra.meshes.add(Cuboid::new(size.x, size.y, size.z))),
                        MeshMaterial3d(lava.clone()),
                        Transform::from_xyz(o.x + px, o.y + 0.05, o.z + pz),
                        crate::paint::KeepStandard,
                        bevy::light::NotShadowCaster,
                        DungeonPiece,
                        DespawnOnExit(AppState::Playing),
                    ));
                    for q in 0..3 {
                        let t = (q as f32 - 1.0) * len * 0.33;
                        let (ex, ez) = if long_x { (px + t, pz) } else { (px, pz + t) };
                        commands.spawn((
                            Transform::from_xyz(o.x + ex, o.y + 0.2, o.z + ez),
                            Visibility::default(),
                            vfx::Emitter { school: School::Fire, rate: 6.0, acc: 0.0, size: 0.3, life: 1.0, speed: 1.2, smoke: true },
                            DungeonPiece,
                            DespawnOnExit(AppState::Playing),
                        ));
                    }
                }
                for j in 0..3 {
                    if let Some((px, pz, yaw)) = along_wall(&mut rng, j) {
                        let goods = if cave { ["models/dungeon/rubble_large.glb", "models/grave/ribcage.gltf", "models/dungeon/rubble_half.glb"] } else { ["models/dungeon/keg_decorated.glb", "models/dungeon/sword_shield.glb", "models/dungeon/barrel_large.glb"] };
                        put(commands, goods[j % 3], px, pz, yaw, 0.0);
                    }
                }
            }
            RoomKind::Barracks => {
                for j in 0..8 {
                    if let Some((px, pz, yaw)) = along_wall(&mut rng, j) {
                        put(commands, if j % 3 == 2 { "models/dungeon/trunk_large_A.glb" } else { "models/dungeon/bed_decorated.glb" }, px, pz, yaw, 0.0);
                    }
                }
            }
            RoomKind::Armory => {
                for j in 0..8 {
                    if let Some((px, pz, yaw)) = along_wall(&mut rng, j) {
                        put(commands, ["models/dungeon/sword_shield.glb", "models/dungeon/barrel_large.glb", "models/dungeon/crates_stacked.glb", "models/dungeon/sword_shield_gold.glb"][j % 4], px, pz, yaw, 0.0);
                    }
                }
                for side in [-1.0f32, 1.0] {
                    put(commands, "models/dungeon/banner_patternA_red.glb", c.x + side * (s.x * 0.5 - 0.5), c.y, if side < 0.0 { half } else { -half }, 0.0);
                }
            }
            RoomKind::Dining => {
                // two long tables down the hall, laid
                for side in [-1.0f32, 1.0] {
                    for q in [-1.0f32, 1.0] {
                        let (tx, tz) = (c.x + side * s.x * 0.2, c.y + q * s.y * 0.22);
                        put(commands, "models/dungeon/table_long_decorated_A.glb", tx, tz, half, 0.0);
                        put(commands, "models/dungeon/candle_triple.glb", tx, tz, 0.0, 1.0);
                        if !built_colliders {
                            colliders.add(Vec2::new(o.x + tx, o.z + tz), 1.2);
                        }
                    }
                }
                for j in 0..4 {
                    if let Some((px, pz, yaw)) = along_wall(&mut rng, j) {
                        put(commands, if j % 2 == 0 { "models/dungeon/keg_decorated.glb" } else { "models/dungeon/banner_triple_red.glb" }, px, pz, yaw, 0.0);
                    }
                }
            }
            RoomKind::Library => {
                for j in 0..10 {
                    if let Some((px, pz, yaw)) = along_wall(&mut rng, j) {
                        put(commands, if j % 3 == 0 { "models/dungeon/shelves.glb" } else { "models/dungeon/shelf_large.glb" }, px, pz, yaw, 0.0);
                    }
                }
                put(commands, "models/dungeon/table_medium_tablecloth_decorated_B.glb", c.x, c.y, 0.0, 0.0);
                put(commands, "models/dungeon/candle_lit.glb", c.x, c.y, 0.0, 1.0);
            }
            RoomKind::Chapel => {
                for j in 0..8 {
                    if let Some((px, pz, yaw)) = along_wall(&mut rng, j) {
                        put(commands, ["models/grave/coffin_decorated.gltf", "models/grave/candle_triple.gltf", "models/grave/coffin.gltf", "models/grave/skull_candle.gltf"][j % 4], px, pz, yaw, 0.0);
                    }
                }
                put(commands, "models/grave/shrine_candles.gltf", c.x, c.y - s.y * 0.35, 0.0, 0.0);
            }
            RoomKind::Cells => {
                for j in 0..8 {
                    if let Some((px, pz, yaw)) = along_wall(&mut rng, j) {
                        put(commands, ["models/grave/ribcage.gltf", "models/dungeon/rubble_half.glb", "models/grave/bone_A.gltf", "models/dungeon/box_large.glb", "models/grave/skull.gltf"][j % 5], px, pz, yaw, 0.0);
                    }
                }
            }
            RoomKind::Tower => {
                for j in 0..8 {
                    let a = j as f32 / 8.0 * std::f32::consts::TAU;
                    put(commands, "models/grave/candle_triple.gltf", c.x + a.cos() * 7.0, c.y + a.sin() * 7.0, a, 0.0);
                }
                put(commands, "models/grave/shrine.gltf", c.x, c.y + s.y * 0.36, std::f32::consts::PI, 0.0);
            }
            RoomKind::Throne => {
                put(commands, "models/dungeon/chest_gold.glb", c.x, c.y - s.y * 0.42, 0.0, 0.0);
                put(commands, "models/grave/shrine_candles.gltf", c.x, c.y - s.y * 0.38, 0.0, 0.0);
                for j in 0..10 {
                    if let Some((px, pz, yaw)) = along_wall(&mut rng, j) {
                        put(commands, if j % 2 == 0 { "models/dungeon/banner_triple_red.glb" } else { "models/dungeon/candle_triple.glb" }, px, pz, yaw, 0.0);
                    }
                }
            }
            _ => {
                // goods (the cave's smugglers, the forge's iron) or graves against the walls
                if s.x >= 12.0 && s.y >= 12.0 && i > 0 {
                    let n = ((s.x * s.y) / 220.0) as usize + 1;
                    for j in 0..n {
                        if let Some((px, pz, _)) = along_wall(&mut rng, j) {
                            put(commands, k.props[(rng.next_u32() as usize + j) % k.props.len()], px, pz, rng.range(0.0, 6.28), 0.0);
                        }
                    }
                }
            }
        }
        // pillars along the great built halls
        if great && i > 0 && !cave && matches!(r.kind, RoomKind::Hall | RoomKind::Throne | RoomKind::Dining | RoomKind::Armory) {
            for side in [-1.0f32, 1.0] {
                for kz in [-1.0f32, 1.0] {
                    let pp = Vec2::new(c.x + side * (s.x * 0.5 - 5.0), c.y + kz * (s.y * 0.5 - 6.0));
                    put(commands, "models/dungeon/pillar_decorated.glb", pp.x, pp.y, 0.0, 0.0);
                    if !built_colliders {
                        colliders.add(Vec2::new(o.x + pp.x, o.z + pp.y), 1.0);
                    }
                }
            }
        }
        // a cave's lanterns, where a built hall has torches
        if cave && s.x * s.y >= 120.0 && matches!(d.theme, Theme::Grotto | Theme::Burrow) {
            for j in 0..2 {
                if let Some((px, pz, yaw)) = along_wall(&mut rng, j + 1) {
                    put(commands, "models/grave/lantern_standing.gltf", px, pz, yaw, 0.0);
                }
            }
        }
        // the light of the room
        if s.x * s.y >= 120.0 {
            commands.spawn((
                PointLight { color: k.light, intensity: if cave { 200_000.0 } else { 160_000.0 }, range: (s.x.max(s.y) * 0.8).clamp(14.0, 34.0), shadow_maps_enabled: false, ..default() },
                Transform::from_xyz(o.x + c.x, o.y + 6.0, o.z + c.y),
                DungeonPiece,
                DespawnOnExit(AppState::Playing),
            ));
        }
        if great && r.kind != RoomKind::Forge {
            commands.spawn((
                Transform::from_xyz(o.x + c.x, o.y + 0.4, o.z + c.y),
                Visibility::default(),
                vfx::Emitter { school: k.school, rate: 4.0, acc: 0.0, size: 0.35, life: 2.2, speed: 0.5, smoke: false },
                DungeonPiece,
                DespawnOnExit(AppState::Playing),
            ));
        }
    }
    // the way out: a door of shadow at the back of the first room
    let out = d.world(d.start) + Vec3::new(0.0, 0.0, 5.0);
    let entrance = Vec3::new(d.entrance.x, 0.0, d.entrance.y);
    commands.spawn((Transform::from_translation(out), Visibility::default(), crate::npc::Portal { to: entrance + Vec3::new(0.0, 0.0, -5.0), label: "Den Dungeon verlassen", yaw: std::f32::consts::PI }, DungeonPiece, DespawnOnExit(AppState::Playing)));
    // (Emberdawn: flat on the floor; standing, from above it was only a streak)
    let seal = crate::magic::seal::Seal::new(School::Shadow, 1.4, 1.6, f32::INFINITY).spin(0.35).strength(0.95).on_ground();
    let s = crate::magic::seal::spawn(commands, seal, Transform::from_translation(out + Vec3::Y * 0.05), None);
    commands.entity(s).try_insert(DungeonPiece);
}

/// The level of a heroic hall or the Glutpfad: the hero's own (at least 30, and never below the hall's own).
pub fn hard_level(d: &DungeonDef, c: &Character) -> u32 {
    c.level.clamp(30, crate::data::quests::MAX_LEVEL).max(d.levels.1)
}

/// People a hall: its packs about their places, and its three masters.
#[allow(clippy::too_many_arguments)]
fn people(commands: &mut Commands, server: &AssetServer, pa: &ProcAssets, meshes: &mut Assets<Mesh>, d: &DungeonDef, diff: Difficulty, aff: &[Affix], c: &Character, depth: u32) {
    let mut rng = Rng::new(d.id as u64 * 31 + crate::save::now_secs() + d.seed);
    let (hp, dmg) = diff.scale();
    let (dh, dd, up) = depth_scale(depth);
    let (hp, dmg) = (hp * dh, dmg * dd);
    let top = crate::data::quests::MAX_LEVEL;
    let (lo, hi) = match diff {
        Difficulty::Normal => {
            let (a, b) = normal_levels(d, c, depth);
            ((a + up).min(top), (b + up).min(top))
        }
        // (Emberdawn: the harder ways grow with the hero)
        Difficulty::Hard | Difficulty::Torment(_) => ((c.level.max(d.levels.0) + up).min(top), (c.level.max(d.levels.1) + up).min(top)),
        _ => ((hard_level(d, c) + up).min(top), (hard_level(d, c) + up).min(top)),
    };
    // (a hall is made for a hero and one follower (Emberdawn); one who comes alone has it a little easier)
    let party = c.party.len().min(1) as f32;
    let group = 0.55 + 0.15 * party;
    for p in d.packs {
        let n: u32 = p.mobs.iter().map(|m| m.1).sum();
        let mut i = 0;
        // (Emberdawn: one pack in five, without a leader of its own, is a pack of champions)
        let champions = (p.elite.is_none() && rng.chance(0.2)).then(|| *rng.pick(&EliteKind::CHAMPION));
        for (en, count) in p.mobs {
            for _ in 0..*count {
                // (a pack of champions is fewer: three or four of it; the rest are never made, for a figure taken
                // away at once would still have its model laid into it as it loads)
                if champions.is_some() && i >= 4 {
                    i += 1;
                    continue;
                }
                let a = i as f32 / n as f32 * std::f32::consts::TAU + rng.range(-0.3, 0.3);
                let r = if n > 1 { rng.range(1.8, 3.2) } else { 0.0 };
                let mut at = p.at + Vec2::new(a.cos(), a.sin()) * r;
                if !d.walkable(Vec2::new(d.origin.x + at.x, d.origin.z + at.y)) {
                    at = p.at;
                }
                let level = if lo == hi { lo } else { rng.int(lo as i32, hi as i32 - 1) as u32 };
                let e = spawn_enemy(commands, server, pa, meshes, *en, level, d.world(at), usize::MAX);
                let fort = if aff.contains(&Affix::Fortified) { 1.25 } else { 1.0 };
                let (mh, md) = (hp * 0.7 * fort * group, dmg * (0.9 + 0.1 * party));
                commands.entity(e).try_insert((DungeonMob { boss: None }, DungeonPiece));
                if depth > 1 {
                    commands.entity(e).try_insert(Ashen);
                }
                if let Some(kind) = champions {
                    make_champion(commands, e, *en, kind, mh, md, &mut rng);
                } else {
                    commands.entity(e).try_insert(Scaled { hp: mh, dmg: md, elite: None });
                }
                i += 1;
            }
        }
        // the leader in the middle of its pack (or the rare master of a side room)
        if let Some(el) = p.elite {
            let level = if lo == hi { lo } else { hi };
            let e = spawn_enemy(commands, server, pa, meshes, el.en, level, d.world(p.at), usize::MAX);
            let fort = if aff.contains(&Affix::Fortified) { 1.25 } else { 1.0 };
            let (hk, dk, rank, grow) = if el.rare { (4.6, 1.35, Rank::Rare, 1.5) } else { (2.5, 1.25, Rank::Elite, 1.25) };
            commands.entity(e).try_insert((
                DungeonMob { boss: None },
                DungeonPiece,
                Elite { kind: el.kind, cd: rng.range(4.0, 7.0), cried: false },
                Scaled { hp: hp * 1.35 * fort * group * hk, dmg: dmg * dk, elite: Some((el.name, rank, grow)) },
            ));
            if depth > 1 {
                commands.entity(e).try_insert(Ashen);
            }
        }
    }
    for (i, (en, at)) in d.bosses.iter().enumerate() {
        let level = hi;
        let e = spawn_enemy(commands, server, pa, meshes, *en, level, d.world(*at), usize::MAX);
        let ty = if aff.contains(&Affix::Tyrannical) { (1.3, 1.15) } else { (1.0, 1.0) };
        // (the throne's masters are a raid's: tougher, and they hit harder)
        let raid = if d.id.is_raid() { (1.6, 1.15) } else { (1.0, 1.0) };
        commands.entity(e).try_insert((DungeonMob { boss: Some(i) }, DungeonPiece, Scaled { hp: hp * ty.0 * raid.0 * (0.4 + 0.2 * party), dmg: dmg * ty.1 * raid.1, elite: None }));
        if depth > 1 {
            // (Emberdawn: below the first depth a master brings a champion's power along)
            let kind = *rng.pick(&[EliteKind::Molten, EliteKind::Frozen, EliteKind::Desecrator]);
            commands.entity(e).try_insert((Ashen, Elite { kind, cd: rng.range(5.0, 9.0), cried: false }));
        }
    }
}

#[derive(SystemParam)]
struct Builders<'w> {
    server: Res<'w, AssetServer>,
    pa: Res<'w, ProcAssets>,
    meshes: ResMut<'w, Assets<Mesh>>,
    colliders: Option<ResMut<'w, Colliders>>,
    solids: ResMut<'w, Assets<crate::paint::SolidMat>>,
    mats: ResMut<'w, Assets<StandardMaterial>>,
}

use bevy::ecs::system::SystemParam;

/// What a hall left behind holds (its pieces, foes, floors and the party), taken down in `Last`.
#[derive(Resource, Default)]
pub struct Doomed(pub Vec<Entity>);

fn bury(mut doomed: ResMut<Doomed>, mut commands: Commands) {
    for e in doomed.0.drain(..) {
        // (try_: a piece may sit under another and go with it)
        commands.entity(e).try_despawn();
    }
}

/// Coming into a hall raises it; leaving takes it down.
#[allow(clippy::too_many_arguments)]
fn come_and_go(
    mut commands: Commands,
    mut b: Builders,
    mut plan: ResMut<Plan>,
    run: Option<Res<Run>>,
    character: Res<Character>,
    mut player: Query<(&mut Transform, &mut crate::player::Mover), With<Player>>,
    pieces: Query<Entity, With<DungeonPiece>>,
    floors: Query<Entity, With<DungeonFloor>>,
    comps: Query<Entity, With<Companion>>,
    mut toasts: MessageWriter<Toast>,
    mut built: ResMut<BuiltHalls>,
    mut fade: ResMut<crate::ui::ScreenFade>,
    coop: Option<Res<crate::coop::Coop>>,
    mut next_depth: ResMut<NextDepth>,
    mut doomed: ResMut<Doomed>,
) {
    let Ok((mut tf, mut mv)) = player.single_mut() else { return };
    let p = Vec2::new(tf.translation.x, tf.translation.z);
    let here = dungeons::at(p);
    match (here, run.as_deref()) {
        (Some(d), None) => {
            let Some((id, diff)) = plan.0.take().filter(|x| x.0 == d.id) else {
                // (back in a hall without having come through its gate, as after loading a game saved inside: out
                // to the gate)
                let e = Vec3::new(d.entrance.x, 0.0, d.entrance.y - 5.0);
                tf.translation = e;
                mv.last_safe = e;
                return;
            };
            let _ = id;
            // (Emberdawn: each visit has its own layout, so the furniture of the last one is cleared out first)
            if let Some(col) = b.colliders.as_mut() {
                let o = Vec2::new(d.origin.x, d.origin.z);
                col.clear_box(o + Vec2::new(-190.0, -340.0), o + Vec2::new(190.0, 200.0));
            }
            built.0.retain(|x| *x != d.id);
            let colliders_done = false;
            {
                let Builders { server, pa, meshes, colliders, solids, mats } = &mut b;
                let mut ra = Raise { server, meshes, solids, mats, pa };
                if let Some(col) = colliders.as_mut() {
                    build(&mut commands, &mut ra, col, d, colliders_done);
                }
            }
            if !colliders_done {
                built.0.push(d.id);
            }
            let mut aff = affixes(diff, today());
            let depth = next_depth.0.max(1);
            next_depth.0 = 0;
            let moods = depth_moods(depth, d.seed, &aff);
            if !moods.is_empty() {
                toasts.write(Toast::banner(&format!("Tiefe {depth}: {}", moods.iter().map(|a| a.name()).collect::<Vec<_>>().join(" · ")), moods[0].text()));
                for m in moods.iter().skip(1) {
                    toasts.write(Toast::info(&format!("{}: {}", m.name(), m.text())));
                }
            }
            aff.extend(moods);
            people(&mut commands, &b.server, &b.pa, &mut b.meshes, d, diff, &aff, &character, depth);
            let start = d.world(d.start);
            // (with a second player, their companion takes a place in the party, and no companion comes twice)
            let mut party_list = character.party.clone();
            if let Some(co) = coop.as_deref().filter(|c| c.active) {
                let theirs = co.companion();
                if let Some(i) = party_list.iter().position(|c| *c == theirs) {
                    party_list.remove(i);
                } else if !party_list.is_empty() {
                    // (two heroes go without a follower)
                    party_list.pop();
                }
            }
            party::spawn_party(&mut commands, &b.server, &b.pa, &mut b.meshes, &character, start, std::f32::consts::PI, &party_list);
            let deep = if depth > 1 { format!(" · Tiefe {depth}") } else { String::new() };
            toasts.write(Toast::zone(d.name, &format!("Dungeon · {}{deep}", diff.name())));
            // (the depths' own moods have had their banner above)
            if !aff.is_empty() && matches!(diff, Difficulty::Path(_)) {
                toasts.write(Toast::info(&format!("Launen des Glutpfads: {}", aff.iter().map(|a| a.name()).collect::<Vec<_>>().join(", "))));
            }
            let base = match diff {
                Difficulty::Normal => normal_levels(d, &character, depth).1,
                Difficulty::Hard | Difficulty::Torment(_) => character.level.max(d.levels.1),
                _ => hard_level(d, &character),
            };
            let level = (base + depth_scale(depth).2).min(crate::data::quests::MAX_LEVEL);
            commands.insert_resource(Run { id: d.id, diff, affixes: aff, t: 0.0, deaths: 0, killed: [false; 8], done: false, quake: 20.0, volcano: 8.0, veil: 35.0, level, depth, slain: 0 });
        }
        // (out of one hall and straight into another, or out into the world, or a new visit of the same hall begun
        // while the last was still under way, as from its gate's keeper without a step outside between (Emberdawn:
        // the hall is laid out anew): the hall, its foes and the party go)
        (Some(d), Some(r)) if r.id != d.id || plan.0.is_some_and(|x| x.0 == d.id) => {
            // (Emberdawn 3.0: taken down at the end of the frame, once every other system has had its say about the
            // foes and the party: leaving a hall not yet cleared, their commands fell on despawned ones)
            doomed.0.extend(pieces.iter().chain(floors.iter()).chain(comps.iter()));
            commands.remove_resource::<Run>();
        }
        (None, Some(_)) => {
            // (Emberdawn 3.0: taken down at the end of the frame, once every other system has had its say about the
            // foes and the party: leaving a hall not yet cleared, their commands fell on despawned ones)
            doomed.0.extend(pieces.iter().chain(floors.iter()).chain(comps.iter()));
            commands.remove_resource::<Run>();
            fade.start(0.6);
        }
        _ => {}
    }
}

/// The run's clock, and what the hall's moods do while the party fights.
#[allow(clippy::too_many_arguments)]
fn run_clock(
    mut commands: Commands,
    time: Res<Time>,
    run: Option<ResMut<Run>>,
    vfxa: Res<VfxAssets>,
    party_q: Query<(Entity, &Transform, &Unit), Or<(With<Player>, With<crate::combat::PlayerTwo>, With<Companion>)>>,
    mut mobs: Query<(Entity, &Transform, &Unit, &mut Enemy), With<DungeonMob>>,
    mut dmg: MessageWriter<DamageMsg>,
    mut shake: ResMut<Shake>,
    mut toasts: MessageWriter<Toast>,
    mut b: Builders,
    mut rng: ResMut<Rng>,
) {
    let Some(mut run) = run else { return };
    let dt = time.delta_secs();
    if !run.done {
        run.t += dt;
    }
    let fighting = mobs.iter().any(|m| !m.2.dead && m.3.state == AiState::Chase);
    if !fighting {
        return;
    }
    let Some(d) = DUNGEONS.iter().find(|d| d.id == run.id) else { return };
    let level = run.level;
    // raging: the wounded rage
    if run.affixes.contains(&Affix::Raging) {
        for (_, _, u, mut en) in &mut mobs {
            if !u.dead && u.rank == Rank::Normal && u.hp_frac() < 0.3 && !en.enraged {
                en.enraged = true;
            }
        }
    }
    if run.affixes.contains(&Affix::Quaking) {
        run.quake -= dt;
        if run.quake <= 0.0 {
            run.quake = 20.0;
            toasts.write(Toast::emote("Der Boden bebt!"));
            shake.add(0.4);
            for (e, _, u) in &party_q {
                if !u.dead {
                    // (of nature, not a blow: armour, reckoned against a striker of level 1, took nearly all of it away)
                    dmg.write(DamageMsg { src: None, dst: e, amount: u.max_hp * 0.1, school: School::Nature, kind: DmgKind::Direct, crit: false, quiet: false });
                }
            }
        }
    }
    if run.affixes.contains(&Affix::Volcanic) {
        run.volcano -= dt;
        if run.volcano <= 0.0 {
            run.volcano = 7.0;
            let alive: Vec<Vec3> = party_q.iter().filter(|x| !x.2.dead).map(|x| x.1.translation).collect();
            if !alive.is_empty() {
                let at = alive[rng.next_u32() as usize % alive.len()];
                let src = mobs.iter().find(|m| !m.2.dead).map(|m| m.0);
                if let Some(src) = src {
                    let hit = crate::data::enemies::base_hit(level) * 2.2;
                    let mut g = GroundEffect::new(src, Faction::Hostile, at, 3.0, hit, School::Fire);
                    g.delay = 1.6;
                    g.telegraph = Some(vfx::telegraph(&mut commands, &vfxa, &mut b.meshes, at, Shape::Circle, 3.0, 1.6));
                    commands.spawn((g, DespawnOnExit(AppState::Playing)));
                }
            }
        }
    }
    if run.affixes.contains(&Affix::Veiled) {
        run.veil -= dt;
        if run.veil <= 0.0 {
            run.veil = 40.0;
            if let Some((_, ptf, ..)) = party_q.iter().next() {
                let a = rng.range(0.0, 6.28);
                let mut at = ptf.translation + Vec3::new(a.cos() * 8.0, 0.0, a.sin() * 8.0);
                if !d.walkable(Vec2::new(at.x, at.z)) {
                    at = ptf.translation;
                }
                let e = spawn_enemy(&mut commands, &b.server, &b.pa, &mut b.meshes, En::MalvorenEcho, level, at, usize::MAX);
                let (hp, dm) = run.diff.scale();
                commands.entity(e).try_insert((DungeonMob { boss: None }, DungeonPiece, Scaled { hp: hp * 0.8, dmg: dm, elite: None }, crate::combat::ai::AddSpawn));
                toasts.write(Toast::emote("Ein Schemen des Rußes tritt aus der Dunkelheit!"));
            }
        }
    }
}

/// When a master falls; and when the last one does, the hall is cleared.
#[allow(clippy::too_many_arguments)]
fn on_deaths(
    mut commands: Commands,
    mut died: MessageReader<Died>,
    run: Option<ResMut<Run>>,
    mobs: Query<(Entity, &DungeonMob, &Unit, &Transform)>,
    player: Query<Entity, With<Player>>,
    mut character: ResMut<Character>,
    mut toasts: MessageWriter<Toast>,
    mut sfx: MessageWriter<Sfx>,
    mut save: MessageWriter<SaveNow>,
    vfxa: Res<VfxAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    server: Res<AssetServer>,
    mut rng: ResMut<Rng>,
    mut quest_ev: MessageWriter<crate::quests::QuestEvent>,
    grounds: Query<(Entity, &GroundEffect)>,
    fading: Query<(Entity, &Transform, Has<FoeSign>), Or<(With<crate::combat::ai::BossAdd>, With<FoeSign>)>>,
) {
    let Some(mut run) = run else {
        died.clear();
        return;
    };
    let pe = player.single().ok();
    for d in died.read() {
        if Some(d.entity) == pe {
            run.deaths += 1;
            if matches!(run.diff, Difficulty::Path(_)) {
                run.t += 5.0;
                toasts.write(Toast::error("Tod: +5 Sekunden"));
            }
            continue;
        }
        let Ok((_, m, u, tf)) = mobs.get(d.entity) else { continue };
        run.slain += 1;
        // (Emberdawn 2.0: the day's bounty for elites, champions and masters)
        // (only one struck down counts: a summoned add sent away with its master does not)
        if u.rank > Rank::Normal && d.killer.is_some() {
            let lvl = character.level;
            for b in character.bounties.note(today(), lvl, |b| matches!(b, crate::data::bounties::Bounty::Elites(_)) as u32) {
                toasts.write(Toast::progress(&format!("Kopfgeld erfüllt: {} – in der Gilde einlösen", b.text())));
            }
        }
        // bursting: whoever falls of the others bursts (the blast is one of the living's: the dead strike no one)
        let living = mobs.iter().find(|x| !x.2.dead && x.0 != d.entity).map(|x| x.0);
        if let (None, true, Some(src)) = (m.boss, run.affixes.contains(&Affix::Bursting), living) {
            let mut g = GroundEffect::new(src, Faction::Hostile, tf.translation, 3.5, crate::data::enemies::base_hit(u.level) * 1.6, School::Shadow);
            g.delay = 1.4;
            g.telegraph = Some(vfx::telegraph(&mut commands, &vfxa, &mut meshes, tf.translation, Shape::Circle, 3.5, 1.4));
            commands.spawn((g, DespawnOnExit(AppState::Playing)));
        }
        // a rare master of a side room: an ember crystal
        if u.rank == Rank::Rare {
            character.add_mat(crate::data::crafting::Mat::EmberCrystal, 1);
            toasts.write(Toast::progress(&format!("{} besiegt · +1 Glutkristall", u.name)));
        }
        let Some(i) = m.boss else { continue };
        run.killed[i] = true;
        let n = run.killed.iter().filter(|k| **k).count();
        let of = dungeons::def(run.id).bosses.len();
        toasts.write(Toast::progress(&format!("{} besiegt ({n}/{of})", u.name)));
        if n == of && !run.done {
            run.done = true;
            let dd = dungeons::def(run.id);
            let p1_marks = cleared(&mut commands, &server, &mut character, &mut run, dd, tf.translation, &mut toasts, &mut rng);
            // (Emberdawn 2.0: the day's bounties for this hall and for this depth)
            let (lvl, id, depth) = (character.level, run.id, run.depth);
            for b in character.bounties.note(today(), lvl, |b| match b {
                crate::data::bounties::Bounty::Clear(h) => (h == id) as u32,
                crate::data::bounties::Bounty::Depth(n) => (depth >= n) as u32,
                _ => 0,
            }) {
                toasts.write(Toast::progress(&format!("Kopfgeld erfüllt: {} – in der Gilde einlösen", b.text())));
            }
            // (the master's servants go with it, and the champions' signs on the floor fade at once)
            // (they fall as any foe does, so that nothing that still has them in mind reaches into the void)
            for (fe, ft, sign) in &fading {
                if ft.translation.distance(tf.translation) < 60.0 {
                    if sign {
                        crate::magic::seal::release(&mut commands, fe);
                    } else {
                        vfx::aoe_burst(&mut commands, &vfxa, ft.translation, 1.2, School::Shadow, 0.6);
                        commands.entity(fe).try_insert(Dismissed);
                    }
                }
            }
            // (Emberdawn: with the last master the foes' fire and warnings go out, so the victory is to be seen)
            for (ge, g) in &grounds {
                if g.faction == Faction::Hostile {
                    if let Some(t) = g.telegraph {
                        commands.entity(t).try_despawn();
                    }
                    commands.entity(ge).try_despawn();
                }
            }
            // (the second player's hero has cleared it as well: the same record, and with it the same points for the
            // specialisation, marks, crystals and a piece of their own from the chest)
            let (rec, diff) = (record_mut(&mut character, dd.id).clone(), run.diff);
            commands.queue(move |w: &mut World| {
                if !w.contains_resource::<crate::save::Partner>() {
                    return;
                }
                w.resource_scope(|w, mut partner: Mut<crate::save::Partner>| {
                    let c = &mut partner.0;
                    // (6.0: the same marks as the first player, depth and the day's bonus with them)
                    let marks = p1_marks;
                    let crystals = match diff {
                        Difficulty::Normal | Difficulty::Hard => 1,
                        Difficulty::Heroic => 2,
                        Difficulty::Path(n) => 2 + n / 3,
                        Difficulty::Torment(n) => 1 + n,
                    };
                    let before = c.spec_points();
                    {
                        let r = record_mut(c, dd.id);
                        r.normal = r.normal.max(rec.normal);
                        r.heroic = r.heroic.max(rec.heroic);
                        r.key = r.key.max(rec.key);
                        if rec.best > r.best || (rec.best == r.best && rec.best_time > 0.0 && (r.best_time == 0.0 || rec.best_time < r.best_time)) {
                            r.best = rec.best;
                            r.best_time = rec.best_time;
                        }
                    }
                    c.marks += marks;
                    c.add_mat(crate::data::crafting::Mat::EmberCrystal, crystals);
                    let gain = c.spec_points().saturating_sub(before);
                    let item = {
                        let mut rng = w.resource_mut::<Rng>();
                        spoil(c, diff, dd, &mut rng)
                    };
                    let mut lines = vec![crate::partner::P2Note::new(format!("+{marks} Glutmarken · +{crystals} Glutkristall"), crate::ui::theme::GOLD_HI)];
                    if gain > 0 {
                        lines.push(crate::partner::P2Note::new(format!("+{gain} Spezialisierungspunkt{}", if gain > 1 { "e" } else { "" }), crate::ui::theme::GOLD_HI));
                    }
                    lines.extend(crate::loot::give_partner(c, Loot { gold: 0, items: vec![item] }));
                    for l in lines {
                        w.write_message(l);
                    }
                });
            });
            quest_ev.write(crate::quests::QuestEvent::Dungeon(run.id, run.diff));
            sfx.write(Sfx::ui("level_up"));
            save.write(SaveNow);
        }
    }
}

/// The spoils of a cleared hall: a chest, marks, the bond with the companions, and on the Glutpfad the next levels.
#[allow(clippy::too_many_arguments)]
fn cleared(commands: &mut Commands, server: &AssetServer, c: &mut Character, run: &mut Run, d: &DungeonDef, at: Vec3, toasts: &mut MessageWriter<Toast>, rng: &mut Rng) -> u32 {
    let spec_before = c.spec_points();
    let first_today = !c.daily.iter().any(|x| x.0 == today() && x.1 == d.id);
    if first_today {
        c.daily.retain(|x| x.0 == today());
        c.daily.push((today(), d.id));
    }
    let mut marks = match run.diff {
        Difficulty::Normal => 10,
        Difficulty::Hard => 14,
        Difficulty::Torment(n) => 16 + 4 * n,
        Difficulty::Heroic => 20,
        Difficulty::Path(n) => 20 + 5 * n,
    };
    // (Emberdawn 2.0: the deeper, the richer: +50 % for every depth below the first)
    marks += marks * run.depth.saturating_sub(1) / 2;
    if first_today {
        marks *= 2;
    }
    if d.id.is_raid() {
        marks *= 3;
    }
    // (Emberdawn: the summary of the run first: time, foes, falls)
    let secs = run.t.max(0.0) as u32;
    let mut lines = vec![
        format!("{}:{:02} min · {} Gegner · {}", secs / 60, secs % 60, run.slain, match run.deaths {
            0 => "ohne Tod".to_string(),
            1 => "1 Tod".to_string(),
            n => format!("{n} Tode"),
        }),
        format!("+{marks} Glutmarken{}", if first_today { " (Tagesbonus ×2)" } else { "" }),
    ];
    {
        let r = record_mut(c, d.id);
        r.deepest = r.deepest.max(run.depth);
        match run.diff {
            Difficulty::Normal => r.normal += 1,
            Difficulty::Heroic => {
                r.heroic += 1;
                if r.key == 0 {
                    r.key = 1;
                    lines.push("Der Glutpfad ist offen (Stufe 1)".into());
                }
            }
            Difficulty::Hard | Difficulty::Torment(_) => r.normal += 1,
            Difficulty::Path(n) => {
                let par = d.par;
                let up = if run.t <= par * 0.6 {
                    3
                } else if run.t <= par * 0.8 {
                    2
                } else if run.t <= par {
                    1
                } else {
                    0
                };
                if up > 0 {
                    if n + up > r.key {
                        r.key = n + up;
                    }
                    if n > r.best || (n == r.best && (r.best_time == 0.0 || run.t < r.best_time)) {
                        r.best = n;
                        r.best_time = run.t;
                    }
                    lines.push(format!("In der Zeit! Glutpfad bis Stufe {} offen", r.key));
                } else {
                    lines.push("Zu langsam: keine neue Stufe".into());
                }
            }
        }
    }
    c.marks += marks;
    // (a first heroic clear of this hall, or a new milestone of the Glutpfad, brings a specialisation point)
    let spec_gain = c.spec_points().saturating_sub(spec_before);
    if spec_gain > 0 {
        lines.push(format!("+{spec_gain} Spezialisierungspunkt{}", if spec_gain > 1 { "e" } else { "" }));
    }
    // ember crystals, for the finest crafting
    let crystals = match run.diff {
        Difficulty::Normal | Difficulty::Hard => 1,
        Difficulty::Torment(n) => 1 + n,
        Difficulty::Heroic => 2,
        Difficulty::Path(n) => 2 + n / 3,
    };
    c.add_mat(crate::data::crafting::Mat::EmberCrystal, crystals);
    lines.push(format!("+{crystals} Glutkristall"));
    for id in c.party.iter().take(1).copied().collect::<Vec<_>>() {
        let before = party::bond_level(c, id);
        party::add_bond(c, id);
        let after = party::bond_level(c, id);
        if after > before {
            lines.push(format!("Bund mit {}: Stufe {after}", party::def(id).name));
        }
    }
    // (Emberdawn 4.1: the banner says how the run went; what it brought stands in the log, not over the fight)
    toasts.write(Toast::banner(&format!("{} bezwungen", d.name), &lines[0]));
    toasts.write(Toast::info(&lines[1..].join(" · ")));
    // (the first time, what the two rewards are for)
    if !c.tutorial_done.iter().any(|x| x == "marks_told") {
        c.tutorial_done.push("marks_told".into());
        toasts.write(Toast::info("Glutmarken: in jeder Gilde Ausrüstung aufwerten. Glutkristalle: die besten Rezepte der Handwerke."));
    }
    // the chest
    let mut loot = Loot { gold: (c.level as f32 * 9.0 * rng.range(0.8, 1.2)) as u64, items: Vec::new() };
    loot.items.push(spoil(c, run.diff, d, rng));
    if !matches!(run.diff, Difficulty::Normal) && rng.chance(0.35) {
        loot.items.push(spoil(c, run.diff, d, rng));
    }
    // (Emberdawn: the deeper, the fuller the chest; from the third depth down one piece in it is epic)
    for k in 1..run.depth.min(5) {
        if rng.chance(0.6) {
            loot.items.push(spoil_at_least(c, run.diff, d, rng, if k >= 2 { Rarity::Epic } else { Rarity::Rare }));
        }
    }
    loot.gold += (loot.gold as f32 * 0.5 * run.depth.saturating_sub(1) as f32) as u64;
    let chest_at = at + Vec3::new(0.0, 0.0, 3.0);
    let scene: Handle<bevy::world_serialization::WorldAsset> = server.load(GltfAssetLabel::Scene(0).from_asset("models/dungeon/chest_gold.glb"));
    let chest = commands
        .spawn((Transform::from_translation(chest_at).with_scale(Vec3::splat(1.4)), Visibility::default(), loot, DungeonPiece, DespawnOnExit(AppState::Playing)))
        .id();
    let model = commands.spawn((WorldAssetRoot(scene), Transform::IDENTITY)).id();
    let glow = commands
        .spawn((Transform::from_xyz(0.0, 0.8, 0.0), Visibility::default(), LootSparkle, vfx::Emitter { school: School::Holy, rate: 10.0, acc: 0.0, size: 0.25, life: 1.2, speed: 1.2, smoke: false }))
        .id();
    commands.entity(chest).add_children(&[model, glow]);
    // and a way out beside it
    let out = at + Vec3::new(4.0, 0.0, 0.0);
    let entrance = Vec3::new(d.entrance.x, 0.0, d.entrance.y - 5.0);
    commands.spawn((Transform::from_translation(out), Visibility::default(), crate::npc::Portal { to: entrance, label: "Den Dungeon verlassen", yaw: std::f32::consts::PI }, DungeonPiece, DespawnOnExit(AppState::Playing)));
    let seal = crate::magic::seal::Seal::new(School::Holy, 1.4, 1.6, f32::INFINITY).spin(0.35).strength(0.95).on_ground();
    let s = crate::magic::seal::spawn(commands, seal, Transform::from_translation(out + Vec3::Y * 0.05), None);
    commands.entity(s).try_insert(DungeonPiece);
    // (Emberdawn: and on the other side a rift down, into the hall laid out anew one level deeper)
    if !d.id.is_raid() {
        let down = at + Vec3::new(-4.0, 0.0, 0.0);
        commands.spawn((Transform::from_translation(down), Visibility::default(), Descent, DungeonPiece, DespawnOnExit(AppState::Playing)));
        let rift = crate::magic::seal::Seal::new(School::Fire, 1.5, 1.6, f32::INFINITY).spin(-0.5).strength(1.0).on_ground();
        let s = crate::magic::seal::spawn(commands, rift, Transform::from_translation(down + Vec3::Y * 0.05), None);
        commands.entity(s).try_insert(DungeonPiece);
        toasts.write(Toast::info(&format!("Ein Glutriss öffnet sich: hinein geht es zur Tiefe {}", run.depth + 1)));
    }
    marks
}

/// Walking into the rift: down to the next level of the hall, laid out anew.
#[allow(clippy::too_many_arguments)]
fn descend(
    rifts: Query<&Transform, (With<Descent>, Without<Player>)>,
    player: Query<&Transform, With<Player>>,
    run: Option<Res<Run>>,
    mut plan: ResMut<Plan>,
    mut travel: ResMut<PendingTravel>,
    mut next_depth: ResMut<NextDepth>,
    mut fade: ResMut<crate::ui::ScreenFade>,
    mut sfx: MessageWriter<crate::audio::Sfx>,
) {
    let Some(run) = run else { return };
    let Ok(p) = player.single() else { return };
    if travel.0.is_some() || !rifts.iter().any(|r| r.translation.xz().distance(p.translation.xz()) < 1.6) {
        return;
    }
    // (the visit begun anew takes the old hall down: see `come_and_go`)
    next_depth.0 = run.depth + 1;
    enter(&mut plan, &mut travel, run.id, run.diff);
    fade.start(0.8);
    sfx.write(crate::audio::Sfx::ui("portal"));
}

/// A piece of gear from the chest: better the harder the way.
fn spoil(c: &Character, diff: Difficulty, d: &DungeonDef, rng: &mut Rng) -> Item {
    spoil_at_least(c, diff, d, rng, Rarity::Rare)
}

/// A piece of gear from the chest, at least this fine.
fn spoil_at_least(c: &Character, diff: Difficulty, d: &DungeonDef, rng: &mut Rng, floor: Rarity) -> Item {
    let slot = items::random_slot(rng);
    let (level, rarity) = match diff {
        Difficulty::Normal => (c.level.min(d.levels.1 + 1), Rarity::Rare),
        Difficulty::Hard => (c.level, if rng.chance(0.15) { Rarity::Epic } else { Rarity::Rare }),
        Difficulty::Torment(n) => {
            let r = if rng.chance(0.04 * n as f32) {
                Rarity::Legendary
            } else if rng.chance(0.25 * n as f32) {
                Rarity::Epic
            } else {
                Rarity::Rare
            };
            (c.level, r)
        }
        // (heroic and the Glutpfad give gear for the level fought at: 28 for a hero of 30, 48 for one of 50)
        Difficulty::Heroic => (hard_level(d, c).saturating_sub(2).max(28), Rarity::Epic),
        Difficulty::Path(n) => {
            let legendary = rng.chance((0.03 + 0.02 * n as f32).min(0.4));
            let base = hard_level(d, c).saturating_sub(4).max(26);
            (base + 2 * n.min(40) + if legendary { 0 } else { 2 }, if legendary { Rarity::Legendary } else { Rarity::Epic })
        }
    };
    // (the throne of the void is a raid: its spoils are finer, and now and then a legendary piece)
    let (level, rarity) = if d.id.is_raid() {
        let legendary = rarity == Rarity::Legendary || rng.chance(0.15);
        (level + 5, if legendary { Rarity::Legendary } else { Rarity::Epic })
    } else {
        (level, rarity)
    };
    let mut it = items::generate_equipment(level, rarity.max(floor), slot, c.class, rng);
    it.req_level = it.req_level.min(crate::data::quests::MAX_LEVEL);
    // (a piece of the dungeon's set: its look is the dungeon's, on every way through it)
    it.look = items::set_of(d.id);
    it.flavor = match items::set_line(it.look) {
        Some(set) => format!("Aus {} ({}). {set}", d.name, diff.name()),
        None => format!("Aus {} ({}).", d.name, diff.name()),
    };
    it
}

// ---------------------------------------------------------------- upgrading gear with marks

/// What raising a piece of gear by three item levels costs in marks.
pub fn upgrade_cost(it: &Item) -> u32 {
    // (cheap at first: a dungeon a step; dearer the higher it goes)
    6 + it.ilvl.saturating_sub(27)
}

/// The highest item level gear can be raised to.
pub const MAX_ILVL: u32 = 90;

/// Raise a piece of gear by three item levels: its stats grow as a piece of that level would have them.
pub fn upgrade(it: &mut Item) {
    let budget = |l: u32| l as f32 * 1.45 + 2.0;
    let new = (it.ilvl + 3).min(MAX_ILVL);
    let k = budget(new) / budget(it.ilvl);
    let s = &mut it.stats;
    let m = |v: i32| ((v as f32) * k).round() as i32;
    s.str = m(s.str);
    s.agi = m(s.agi);
    s.int = m(s.int);
    s.sta = m(s.sta);
    s.armor = ((s.armor as f32) * new as f32 / it.ilvl as f32).round() as i32;
    s.crit = (s.crit * k * 10.0).round() / 10.0;
    s.haste = (s.haste * k * 10.0).round() / 10.0;
    if let Some(w) = it.weapon.as_mut() {
        let wk = items::weapon_dps(new) / items::weapon_dps(it.ilvl);
        w.min = (w.min * wk).round();
        w.max = (w.max * wk).round();
    }
    it.value = (it.value as f32 * k).round() as u32;
    // (the name keeps its look: the steps are counted at its end)
    let steps = it.name.rsplit_once(" +").and_then(|(_, n)| n.parse::<u32>().ok()).unwrap_or(0);
    let base = if steps > 0 { it.name.rsplit_once(" +").map(|x| x.0.to_string()).unwrap_or(it.name.clone()) } else { it.name.clone() };
    it.name = format!("{base} +{}", steps + 1);
    it.ilvl = new;
}

/// Only the near part of a hall is drawn: its pieces further than this from the hero are hidden (the walls between
/// hide them anyway, and the GPU of a tablet is spared drawing a thousand of them).
const DRAW_NEAR: f32 = 48.0;

/// A wall of a hall built at full height (on the sides away from the camera): hidden while it stands between the
/// camera and the hero (Emberdawn).
#[derive(Component)]
pub struct TallWall;

/// The rocks along the walls of one room of a cave (world box of the room): hidden while the room lies between the
/// camera and the hero.
#[derive(Component)]
pub struct RoomRocks {
    pub x0: f32,
    pub z0: f32,
    pub x1: f32,
    pub z1: f32,
}

/// Does something at `p` stand between the camera and a hero at `hero` (the camera looks from `ISO_YAW`)? `along` is
/// how far in front of the hero it may begin, `wide` how far to the side it may be.
fn in_picture(p: Vec2, hero: Vec2) -> bool {
    let y = crate::player::ISO_YAW;
    let toward_eye = Vec2::new(y.sin(), y.cos());
    let d = p - hero;
    let along = d.dot(toward_eye);
    let side = (d - toward_eye * along).length();
    along > -34.0 && along < 18.0 && side < 36.0 && d.length() < DRAW_NEAR
}

fn before_hero(p: Vec2, hero: Vec2, along_min: f32, wide: f32) -> bool {
    let y = crate::player::ISO_YAW;
    let toward_eye = Vec2::new(y.sin(), y.cos());
    let d = p - hero;
    let along = d.dot(toward_eye);
    let side = (d - toward_eye * along).length();
    along > along_min && along < 16.0 && side < wide
}

/// The open land put to sleep while every hero is below (Emberdawn): its land, towns and props are hidden as a whole
/// (their roots), so that nothing of them is checked, prepared or drawn under the halls; woken as one comes up.
#[derive(Component)]
pub struct Asleep;

#[allow(clippy::type_complexity)]
/// A champion's sign on the floor (gone with the hall's last master).
#[derive(Component)]
pub struct FoeSign;

/// A master's servant whose master has fallen: it falls too.
#[derive(Component)]
pub struct Dismissed;

fn dismiss(mut q: Query<(Entity, &mut Unit), With<Dismissed>>, mut died: MessageWriter<Died>, mut commands: Commands) {
    for (e, mut u) in &mut q {
        commands.entity(e).try_remove::<Dismissed>();
        if !u.dead {
            u.hp = 0.0;
            u.dead = true;
            died.write(Died { entity: e, killer: None });
        }
    }
}

fn overworld_sleep(
    mut commands: Commands,
    mut last: Local<bool>,
    heroes: Query<&Transform, Or<(With<Player>, With<crate::combat::PlayerTwo>)>>,
    mut roots: Query<
        (Entity, &GlobalTransform, &mut Visibility, Has<Asleep>),
        (Or<(With<Mesh3d>, With<crate::world::towns::WorldModel>, With<Asleep>)>, Without<ChildOf>, Without<crate::models::AnimCtl>, Without<DungeonPiece>, Without<DungeonFloor>, Without<Unit>),
    >,
) {
    let below = !heroes.is_empty() && heroes.iter().all(|t| t.translation.x > 1200.0);
    if below == *last {
        return;
    }
    *last = below;
    // (try_: a spark or a falling leaf may be gone by the time the commands run)
    for (e, gt, mut v, asleep) in &mut roots {
        if below {
            if gt.translation().x < 1200.0 && *v != Visibility::Hidden {
                *v = Visibility::Hidden;
                commands.entity(e).try_insert(Asleep);
            }
        } else if asleep {
            *v = Visibility::Inherited;
            commands.entity(e).try_remove::<Asleep>();
        }
    }
}

/// The glow a hero carries below (6.0): the halls are dim, and what is near the hero stands in warm light.
#[derive(Component)]
struct HeroGlow(Entity);

fn hero_glow(mut commands: Commands, heroes: Query<(Entity, &Transform), Or<(With<Player>, With<crate::combat::PlayerTwo>)>>, mut glows: Query<(Entity, &HeroGlow, &mut Transform), (Without<Player>, Without<crate::combat::PlayerTwo>)>) {
    for (e, g, mut tf) in &mut glows {
        match heroes.get(g.0) {
            Ok((_, h)) if h.translation.x > 1200.0 => tf.translation = h.translation + Vec3::Y * 2.6,
            _ => commands.entity(e).try_despawn(),
        }
    }
    for (e, h) in &heroes {
        if h.translation.x > 1200.0 && !glows.iter().any(|(_, g, _)| g.0 == e) {
            commands.spawn((
                PointLight { color: Color::srgb(1.0, 0.74, 0.5), intensity: 300_000.0, range: 16.0, shadow_maps_enabled: false, ..default() },
                Transform::from_translation(h.translation + Vec3::Y * 2.6),
                HeroGlow(e),
                DespawnOnExit(AppState::Playing),
            ));
        }
    }
}

fn cull_pieces(
    time: Res<Time>,
    mut acc: Local<f32>,
    run: Option<Res<Run>>,
    player: Query<&Transform, With<Player>>,
    mut pieces: Query<(&Transform, &mut Visibility, Has<TallWall>, Option<&RoomRocks>), (With<DungeonPiece>, Without<Player>, Without<Unit>)>,
    second: Query<&Transform, (With<crate::combat::PlayerTwo>, Without<DungeonPiece>)>,
) {
    if run.is_none() {
        return;
    }
    *acc -= time.delta_secs();
    if *acc > 0.0 {
        return;
    }
    *acc = 0.15;
    let Ok(p) = player.single() else { return };
    let here = Vec2::new(p.translation.x, p.translation.z);
    let heroes: Vec<Vec2> = std::iter::once(here).chain(second.iter().map(|t| Vec2::new(t.translation.x, t.translation.z))).collect();
    for (tf, mut v, tall, rocks) in &mut pieces {
        let at = Vec2::new(tf.translation.x, tf.translation.z);
        // (Emberdawn: the picture from above reaches farther up the screen than down it: a box about the hero, turned
        // to the camera, rather than a ring, and only half as many pieces drawn)
        let near = heroes.iter().any(|h| in_picture(at, *h));
        // (Emberdawn: what stands between the camera and a hero is taken away while it does)
        let hides = (tall && heroes.iter().any(|h| before_hero(at, *h, 1.5, 7.0)))
            || rocks.is_some_and(|r| {
                heroes.iter().any(|h| {
                    let inside = h.x >= r.x0 - 1.0 && h.x <= r.x1 + 1.0 && h.y >= r.z0 - 1.0 && h.y <= r.z1 + 1.0;
                    let c = Vec2::new((r.x0 + r.x1) * 0.5, (r.z0 + r.z1) * 0.5);
                    // (the room's nearest corner toward the hero lies in front of them)
                    let nearest = Vec2::new(h.x.clamp(r.x0, r.x1), h.y.clamp(r.z0, r.z1));
                    !inside && before_hero(nearest, *h, 0.5, 9.0) && before_hero(c, *h, -6.0, 30.0)
                })
            });
        let want = if near && !hides { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
}

// ---------------------------------------------------------------- the run's panel

#[derive(Component)]
struct RunPanel;

#[derive(Component)]
struct RunText;

fn run_panel(
    mut commands: Commands,
    ga: Res<crate::assets::GameAssets>,
    run: Option<Res<Run>>,
    panels: Query<Entity, With<RunPanel>>,
    mut texts: Query<&mut Text, With<RunText>>,
    tracker: Query<(Entity, &ChildOf), With<crate::ui::hud::Tracker>>,
    kids: Query<&Children>,
    mobs: Query<&Unit, With<DungeonMob>>,
) {
    let Some(run) = run else {
        for p in &panels {
            commands.entity(p).try_despawn();
        }
        return;
    };
    let d = dungeons::def(run.id);
    let mut lines = vec![if run.depth > 1 { format!("{} · {} · Tiefe {}", d.name, run.diff.name(), run.depth) } else { format!("{} · {}", d.name, run.diff.name()) }];
    if let Difficulty::Path(_) = run.diff {
        let left = d.par - run.t;
        let (m, s) = ((left.abs() / 60.0) as u32, (left.abs() % 60.0) as u32);
        lines.push(if left >= 0.0 { format!("Zeit: {m}:{s:02}") } else { format!("Zeit überschritten: −{m}:{s:02}") });
    } else {
        // (Emberdawn: the clock of the level and how many foes are left in it)
        let left = mobs.iter().filter(|u| !u.dead).count();
        let secs = run.t.max(0.0) as u32;
        // (6.1: with every master down the hall is won; who is left are stragglers)
        let won = run.killed.iter().take(d.bosses.len()).all(|k| *k);
        lines.push(if won { format!("{}:{:02} · bezwungen · {} Nachzügler", secs / 60, secs % 60, left) } else { format!("{}:{:02} · {} Gegner übrig", secs / 60, secs % 60, left) });
    }
    for (i, (en, _)) in d.bosses.iter().enumerate() {
        lines.push(format!("{} {}", if run.killed[i] { "◆" } else { "◇" }, crate::data::enemies::def(*en).name));
    }
    if run.deaths > 0 {
        lines.push(format!("Tode: {}", run.deaths));
    }
    if !run.affixes.is_empty() {
        lines.push(run.affixes.iter().map(|a| a.name()).collect::<Vec<_>>().join(" · "));
    }
    let text_now = lines.join("\n");
    if panels.is_empty() {
        // (in the column under the minimap, above the quests: the two stack instead of lying over each other)
        let Ok((tr, col)) = tracker.single() else { return };
        let at = kids.get(col.parent()).ok().and_then(|k| k.iter().position(|c| c == tr)).unwrap_or(0);
        let panel = commands
            .spawn((
                Node { padding: UiRect::axes(px(10), px(8)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(8)), max_width: px(260), ..default() },
                BackgroundColor(INDIGO.with_alpha(0.75)),
                BorderColor::all(GOLD.with_alpha(0.5)),
                RunPanel,
                Pickable::IGNORE,
            ))
            .with_children(|p| {
                p.spawn((text(&ga, text_now, FontKind::Ui, 14.0, PARCH), RunText));
            })
            .id();
        commands.entity(col.parent()).insert_children(at, &[panel]);
        return;
    }
    for mut t in &mut texts {
        if t.0 != text_now {
            t.0 = text_now.clone();
        }
    }
}

// ---------------------------------------------------------------- the gates in the world
//
// Every hall has a gate in its land that tells from afar what waits below it: a mouth of rock in a hill for the
// burrows and caves, a mausoleum or a barrow for the graves, a gatehouse for the castles, a portal of pale pillars for
// the temples, a door of the dwarves for the forge, a maw of black rock with lava in its throat for the lairs. In each
// opening a dark way runs into the hill, lit at its end by whatever glows below, and the air is drawn into it.
//
// The pieces stand only while the hero is near (see `stream_gates`); their solid parts are walls to the hero from the
// start (see `gate_colliders`). They leave clear the threshold, the place before it where the hero is set down on
// leaving a hall, and the way from there to the guild's recruiter, who stands a few steps before the gate on its
// right (+x): the way down is through them, not through the dark.

/// A gate's set piece is raised when the hero comes this near, and taken down again beyond the farther distance
/// (twenty of them, each a few dozen pieces with its fires and lights, are too many to keep about at once on a phone).
const GATE_RAISE: f32 = 250.0;
const GATE_LOWER: f32 = 320.0;

/// Where a piece of a set piece stands.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Foot {
    /// on the land under its middle
    Here,
    /// at the height of the gate's own threshold (a building whose door must meet it)
    Sill,
    /// on the lowest land under it, within this radius (a tower on a slope does not stand on stilts)
    Low(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum BitShape {
    Ball,
    Cone,
    Post,
    Block,
}

/// How a made piece is painted.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Paint {
    /// in its own colour, in the sun's light
    Plain,
    /// as dressed stone: broad faces with their joints drawn, moss where it faces the sky
    Stone,
    /// glowing by itself (and the dark of a way in, which no light reaches, is drawn the same way)
    Glow,
}

/// A small made piece: a shape (of unit size) turned and stretched, of one colour.
#[derive(Clone, Copy, Debug)]
struct Bit {
    shape: BitShape,
    at: Vec3,
    rot: Quat,
    scale: Vec3,
    col: LinearRgba,
    paint: Paint,
    foot: Foot,
}

/// The dark way in: an arch of darkness running into the hill, narrowing and falling away as it goes.
#[derive(Clone, Copy, Debug)]
struct Maw {
    /// how wide and how high its mouth is, and how much of that height is the curve of its arch (0: a square door)
    w: f32,
    h: f32,
    arch: f32,
    /// where its mouth is (z), how far it runs in (0: a door of darkness only), and how far it falls on the way
    z: f32,
    depth: f32,
    fall: f32,
    /// how far its floor is above the threshold
    y: f32,
    /// its colour at the mouth, and at its end (brighter where something glows below)
    rim: LinearRgba,
    core: LinearRgba,
}

/// What drifts in the air before a gate.
#[derive(Clone, Copy, Debug, Default)]
struct Air {
    /// motes of this colour, drawn in at the mouth and swallowed by the dark
    drawn: Option<[f32; 3]>,
    /// mist of this colour creeping out along the ground
    mist: Option<[f32; 3]>,
    snow: bool,
    /// sparks rising from a throat of fire
    embers: bool,
    /// bats flying out and about (models, see `GateBat`)
    bats: bool,
}

/// The set piece of one gate, in the gate's own frame: x across, z into the hill (the way in faces -z, the side the
/// hero comes from and is set down on when they leave), y above the land each piece stands on.
#[derive(Default)]
struct GatePlan {
    /// models: path, where, turn, size, foot
    models: Vec<(&'static str, Vec3, f32, f32, Foot)>,
    /// lumps of rock: where (their middle), half their size, turn, how light
    rocks: Vec<(Vec3, Vec3, f32, f32)>,
    bits: Vec<Bit>,
    /// eyes in the dark, a pair at each (middle, colour, how far apart)
    eyes: Vec<(Vec3, LinearRgba, f32)>,
    maw: Option<Maw>,
    /// fires: where, how big
    fires: Vec<(Vec3, f32)>,
    /// point lights: where, colour, brightness, reach, whether they flicker as fire does
    lights: Vec<(Vec3, Color, f32, f32, bool)>,
    /// a seal standing in the opening: where, how large, of what school
    seal: Option<(Vec3, f32, School)>,
    air: Air,
    /// what the hero cannot walk through: middle, radius
    blocks: Vec<(Vec2, f32)>,
    /// the colour of the rock, and of the moss (or the snow, the ash, the sand) on it with how much of it there is
    rock: Vec3,
    moss: Vec4,
}

const PI: f32 = std::f32::consts::PI;

fn rgb(r: f32, g: f32, b: f32) -> LinearRgba {
    LinearRgba::rgb(r, g, b)
}

impl GatePlan {
    fn model(&mut self, path: &'static str, x: f32, y: f32, z: f32, yaw: f32, scale: f32) {
        self.models.push((path, Vec3::new(x, y, z), yaw, scale, Foot::Here));
    }
    fn model_sill(&mut self, path: &'static str, x: f32, y: f32, z: f32, yaw: f32, scale: f32) {
        self.models.push((path, Vec3::new(x, y, z), yaw, scale, Foot::Sill));
    }
    #[allow(clippy::too_many_arguments)]
    fn model_low(&mut self, path: &'static str, x: f32, y: f32, z: f32, yaw: f32, scale: f32, r: f32) {
        self.models.push((path, Vec3::new(x, y, z), yaw, scale, Foot::Low(r)));
    }
    /// A model whose own middle is off its origin by `off` (in its own units): put so that its middle is at x, z.
    fn model_off(&mut self, path: &'static str, x: f32, z: f32, yaw: f32, scale: f32, off: Vec3) {
        let o = Vec3::new(x, 0.0, z) - Quat::from_rotation_y(yaw) * off * scale;
        self.models.push((path, Vec3::new(o.x, 0.0, o.z), yaw, scale, Foot::Here));
    }
    fn rock(&mut self, x: f32, y: f32, z: f32, size: Vec3, rng: &mut Rng) {
        self.rocks.push((Vec3::new(x, y, z), size, rng.f() * std::f32::consts::TAU, rng.range(0.85, 1.1)));
    }
    fn block(&mut self, x: f32, z: f32, r: f32) {
        self.blocks.push((Vec2::new(x, z), r));
    }
    #[allow(clippy::too_many_arguments)]
    fn put(&mut self, shape: BitShape, at: Vec3, rot: Quat, scale: Vec3, col: LinearRgba, paint: Paint, foot: Foot) {
        self.bits.push(Bit { shape, at, rot, scale, col, paint, foot });
    }
    fn bit(&mut self, shape: BitShape, at: Vec3, rot: Quat, scale: Vec3, col: LinearRgba) {
        self.bits.push(Bit { shape, at, rot, scale, col, paint: Paint::Plain, foot: Foot::Here });
    }
    fn glow(&mut self, shape: BitShape, at: Vec3, rot: Quat, scale: Vec3, col: LinearRgba) {
        self.bits.push(Bit { shape, at, rot, scale, col, paint: Paint::Glow, foot: Foot::Here });
    }
    /// A block of dressed stone, standing on the threshold's level (steps, lintels, the tiers of a temple).
    fn stone(&mut self, at: Vec3, size: Vec3, col: LinearRgba) {
        self.bits.push(Bit { shape: BitShape::Block, at, rot: Quat::IDENTITY, scale: size, col, paint: Paint::Stone, foot: Foot::Sill });
    }
    fn light(&mut self, at: Vec3, col: Color, intensity: f32, range: f32, flicker: bool) {
        self.lights.push((at, col, intensity, range, flicker));
    }
    fn maw_mut(&mut self) -> &mut Maw {
        self.maw.as_mut().expect("a way in")
    }

    /// A mouth of rock: jambs either side of an opening `w` wide and `h` high, a lintel over it, the shoulders of a
    /// hill to either side and its crown behind, and the dark way running into it.
    fn cave_mouth(&mut self, w: f32, h: f32, rng: &mut Rng) {
        let hw = w * 0.5;
        for s in [-1.0f32, 1.0] {
            // (the jambs: three courses, leaning in toward the top)
            self.rock(s * (hw + 1.25), 0.8, 0.1, Vec3::new(1.5, 1.4, 1.6), rng);
            self.rock(s * (hw + 1.05), 2.4, 0.45, Vec3::new(1.35, 1.25, 1.5), rng);
            self.rock(s * (hw + 0.55), h - 0.1, 0.6, Vec3::new(1.35, 1.0, 1.5), rng);
            // (the hill's shoulders, stepping down and back to either side)
            self.rock(s * (hw + 3.7), 1.2, 1.3, Vec3::new(2.2, 1.9, 2.3), rng);
            self.rock(s * (hw + 6.1), 0.6, 2.8, Vec3::new(2.0, 1.3, 2.1), rng);
            self.rock(s * (hw + 2.4), h + 0.1, 3.0, Vec3::new(2.5, 2.2, 2.6), rng);
            self.rock(s * (hw + 4.2), 2.4, 5.6, Vec3::new(2.8, 2.5, 2.8), rng);
            self.rock(s * (hw + 1.6), h - 0.6, 7.6, Vec3::new(3.0, 2.5, 2.8), rng);
            // (the walls of the way itself, so that its dark is nowhere seen from the side)
            self.rock(s * (hw + 1.6), 1.0, 2.9, Vec3::new(1.4, 1.6, 1.7), rng);
            self.block(s * (hw + 1.2), 0.4, 1.45);
            self.block(s * (hw + 3.7), 1.5, 2.1);
            self.block(s * (hw + 6.1), 2.9, 1.7);
            self.block(s * (hw + 3.6), 5.8, 2.8);
        }
        // (the lintel, and the crown of the hill over it and behind)
        self.rock(0.0, h + 0.5, 0.75, Vec3::new(1.9, 1.0, 1.6), rng);
        self.rock(0.0, h + 1.9, 2.8, Vec3::new(3.2, 2.0, 2.8), rng);
        self.rock(0.0, h + 1.6, 6.2, Vec3::new(3.6, 2.4, 3.0), rng);
        self.rock(0.0, 2.2, 10.0, Vec3::new(4.2, 2.2, 3.0), rng);
        self.rock(0.0, 1.2, 7.3, Vec3::new(2.6, 1.6, 2.0), rng);
        self.block(0.0, 5.0, 3.4);
        self.block(0.0, 9.6, 3.4);
        // (the threshold: the hero comes up to the dark, not into it)
        self.block(0.0, 1.9, hw - 0.2);
        self.maw = Some(Maw { w, h, arch: 0.75, z: 0.15, depth: 5.0, fall: 1.4, y: 0.0, rim: rgb(0.016, 0.014, 0.012), core: rgb(0.0, 0.0, 0.0) });
    }

    /// A torch stuck in the ground, burning.
    fn torch(&mut self, x: f32, z: f32) {
        self.model("models/dungeon/torch_lit.glb", x, 0.75, z, 0.0, 1.9);
        self.fires.push((Vec3::new(x, 2.1, z), 0.2));
    }

    /// A brazier on a short column of stone, burning.
    fn brazier(&mut self, x: f32, z: f32) {
        self.model("models/dungeon/column.glb", x, 0.0, z, 0.0, 1.1);
        self.bit(BitShape::Ball, Vec3::new(x, 1.62, z), Quat::IDENTITY, Vec3::new(0.62, 0.26, 0.62), rgb(0.06, 0.055, 0.05));
        self.glow(BitShape::Ball, Vec3::new(x, 1.76, z), Quat::IDENTITY, Vec3::new(0.46, 0.1, 0.46), rgb(2.6, 0.9, 0.2));
        self.fires.push((Vec3::new(x, 1.85, z), 0.3));
        self.block(x, z, 0.55);
    }

    /// Bones strewn over the ground about a place.
    fn bones(&mut self, around: Vec2, spread: f32, n: usize, rng: &mut Rng) {
        for i in 0..n {
            let p = around + Vec2::new(rng.range(-spread, spread), rng.range(-spread * 0.6, spread * 0.6));
            let path = ["models/grave/bone_A.gltf", "models/grave/bone_B.gltf", "models/grave/bone_A.gltf"][i % 3];
            self.model(path, p.x, 0.08, p.y, rng.f() * std::f32::consts::TAU, rng.range(0.8, 1.1));
        }
    }

    /// A cluster of crystals growing from the ground (or from the rock, raised), leaning out from their middle.
    fn crystals(&mut self, at: Vec3, n: usize, tall: f32, col: LinearRgba, foot: Foot, rng: &mut Rng) {
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU + rng.range(-0.4, 0.4);
            let lean = rng.range(0.15, 0.55);
            let h = tall * rng.range(0.55, 1.0) * if i == 0 { 1.25 } else { 1.0 };
            let rot = Quat::from_rotation_z(a.cos() * lean) * Quat::from_rotation_x(a.sin() * lean);
            let off = Vec3::new(a.cos() * 0.35, h * 0.42, a.sin() * 0.35);
            self.put(BitShape::Cone, at + off, rot, Vec3::new(h * 0.17, h, h * 0.17), col * rng.range(0.75, 1.2), Paint::Glow, foot);
        }
    }

    /// A root (or a creeper) hung over stone: a few lengths, bending as it goes and thinning toward its end.
    #[allow(clippy::too_many_arguments)]
    fn root(&mut self, from: Vec3, dir: Vec3, len: f32, bend: Vec3, thick: f32, col: LinearRgba) {
        let (mut at, mut d) = (from, dir.normalize());
        for i in 0..4 {
            let l = len / 4.0;
            let end = at + d * l;
            let t = thick * (1.0 - i as f32 * 0.18);
            self.put(BitShape::Post, (at + end) * 0.5, Quat::from_rotation_arc(Vec3::Y, d), Vec3::new(t, l * 1.1, t), col, Paint::Plain, Foot::Sill);
            at = end;
            d = (d + bend).normalize();
        }
    }

    /// A web: threads from a middle out to its rim, and three rounds of thread across them, hung in the plane of the
    /// opening.
    fn web(&mut self, mid: Vec3, r: f32, rng: &mut Rng) {
        let silk = rgb(0.78, 0.8, 0.76);
        let spokes = 8;
        let ends: Vec<Vec3> = (0..spokes).map(|i| {
            let a = i as f32 / spokes as f32 * std::f32::consts::TAU + rng.range(-0.2, 0.2);
            mid + Vec3::new(a.cos(), a.sin(), 0.0) * r * rng.range(0.8, 1.1)
        }).collect();
        let thread = |a: Vec3, b: Vec3, p: &mut GatePlan| {
            let d = b - a;
            let rot = Quat::from_rotation_arc(Vec3::Y, d.normalize_or(Vec3::Y));
            p.put(BitShape::Post, (a + b) * 0.5, rot, Vec3::new(0.03, d.length(), 0.03), silk, Paint::Plain, Foot::Sill);
        };
        for e in &ends {
            thread(mid, *e, self);
        }
        for k in [0.35f32, 0.62, 0.88] {
            for i in 0..spokes {
                let a = mid + (ends[i] - mid) * k;
                let b = mid + (ends[(i + 1) % spokes] - mid) * k;
                thread(a, b, self);
            }
        }
    }
}

/// The plan of a hall's gate: its kind of place, and what of that hall's own story stands about it.
fn gate_plan(d: &DungeonDef) -> GatePlan {
    let mut rng = Rng::new(d.id as u64 * 7_919 + 13);
    let mut p = GatePlan::default();
    let r = &mut rng;
    let k = kit_of(d);
    let warm = Color::srgb(1.0, 0.62, 0.3);
    use DungeonId as D;
    match d.theme {
        // ------------------------------------------------ a sea cave, the smugglers' goods before it
        Theme::Grotto => {
            p.rock = Vec3::new(0.15, 0.17, 0.19);
            p.moss = Vec4::new(0.12, 0.28, 0.24, 0.55);
            p.cave_mouth(4.6, 4.4, r);
            p.maw_mut().core = rgb(0.03, 0.16, 0.18);
            // (the smugglers' goods on the gate's left, -x: the guild's scout stands on its right)
            p.model("models/dungeon/crates_stacked.glb", -5.4, 0.0, -1.7, 0.4, 0.9);
            p.model("models/town/barrel.gltf", -3.7, 0.0, -2.5, 0.0, 4.5);
            p.model("models/town/barrel.gltf", -4.5, 0.0, -3.3, 0.7, 4.5);
            p.model("models/town/crate_long_A.gltf", -7.0, 0.0, -3.0, 1.1, 4.0);
            p.model("models/town/crate_A_big.gltf", 3.6, 0.0, -1.6, 0.3, 4.2);
            // (their lantern on a post, hung out over the mouth)
            p.model("models/grave/post_lantern.gltf", 3.4, 0.0, -1.3, -PI * 0.5, 1.25);
            p.block(-5.4, -1.7, 1.1);
            p.block(3.6, -1.6, 0.5);
            p.light(Vec3::new(1.9, 2.6, -1.6), warm, 55_000.0, 9.0, true);
            p.light(Vec3::new(0.0, 2.0, -0.6), k.light, 60_000.0, 10.0, false);
            p.air = Air { drawn: Some([0.55, 0.95, 0.95]), mist: Some([0.62, 0.8, 0.82]), ..default() };
        }
        // ------------------------------------------------ the dwarves' door, set in the mountain's rock
        Theme::Forge => {
            p.rock = Vec3::new(0.11, 0.095, 0.09);
            p.moss = Vec4::new(0.3, 0.27, 0.25, 0.4);
            p.cave_mouth(6.0, 5.6, r);
            let stone = rgb(0.3, 0.28, 0.27);
            // (two great square pillars and a lintel of dressed stone, runes of fire cut in it)
            for s in [-1.0f32, 1.0] {
                p.model_sill("models/grave/pillar.gltf", s * 2.55, -0.1, -0.35, 0.0, 1.15);
                p.block(s * 2.55, -0.35, 1.0);
            }
            p.stone(Vec3::new(0.0, 5.3, -0.35), Vec3::new(7.6, 0.95, 2.0), stone);
            p.stone(Vec3::new(0.0, 6.1, -0.15), Vec3::new(5.4, 0.65, 1.7), stone * 0.9);
            for i in 0..5 {
                let x = (i as f32 - 2.0) * 1.15;
                p.bits.push(Bit { shape: BitShape::Block, at: Vec3::new(x, 5.3, -1.37), rot: Quat::from_rotation_z(PI * 0.25), scale: Vec3::new(0.34, 0.34, 0.06), col: rgb(3.0, 1.1, 0.25), paint: Paint::Glow, foot: Foot::Sill });
            }
            p.model_sill("models/dungeon/sword_shield.glb", 0.0, 6.35, -1.05, PI, 1.0);
            let m = p.maw_mut();
            *m = Maw { w: 4.0, h: 4.7, arch: 0.12, z: -0.25, depth: 5.5, fall: 1.0, y: 0.0, rim: rgb(0.03, 0.016, 0.01), core: rgb(1.6, 0.5, 0.08) };
            p.brazier(-4.4, -1.8);
            p.brazier(4.4, -1.8);
            p.model("models/dungeon/keg_decorated.glb", -6.9, 0.0, -1.0, 0.35, 0.85);
            p.model("models/dungeon/barrel_large.glb", -5.6, 0.0, -3.4, 0.0, 0.6);
            p.block(-6.9, -1.0, 1.4);
            p.light(Vec3::new(0.0, 2.4, -2.0), warm, 70_000.0, 12.0, true);
            p.light(Vec3::new(0.0, 1.8, -0.9), Color::srgb(1.0, 0.45, 0.15), 70_000.0, 9.0, true);
            p.air = Air { drawn: Some([1.0, 0.6, 0.25]), embers: true, ..default() };
        }
        // ------------------------------------------------ an ice cave: blue rock under snow, crystals of ice
        Theme::Frost => {
            p.rock = Vec3::new(0.2, 0.28, 0.45);
            p.moss = Vec4::new(0.93, 0.96, 1.0, 0.55);
            p.cave_mouth(4.6, 4.6, r);
            p.maw_mut().core = rgb(0.1, 0.3, 0.75);
            p.maw_mut().rim = rgb(0.012, 0.018, 0.03);
            let ice = rgb(0.35, 0.85, 2.0);
            p.crystals(Vec3::new(-4.4, 0.0, -1.7), 5, 3.2, ice, Foot::Here, r);
            p.crystals(Vec3::new(3.5, 0.0, -1.5), 4, 2.2, ice, Foot::Here, r);
            p.crystals(Vec3::new(-7.8, 0.2, -0.2), 4, 2.6, ice, Foot::Here, r);
            p.crystals(Vec3::new(4.4, 5.0, 2.0), 4, 2.4, ice, Foot::Here, r);
            p.crystals(Vec3::new(-2.6, 6.2, 2.6), 3, 2.2, ice, Foot::Here, r);
            // (icicles along the lintel)
            for i in 0..6 {
                let x = -1.7 + i as f32 * 0.68 + r.range(-0.15, 0.15);
                let l = r.range(0.5, 1.2);
                p.bits.push(Bit { shape: BitShape::Cone, at: Vec3::new(x, 4.25 - l * 0.5, -0.75), rot: Quat::from_rotation_x(PI), scale: Vec3::new(0.12, l, 0.12), col: rgb(0.8, 0.9, 1.0), paint: Paint::Plain, foot: Foot::Sill });
            }
            p.block(-4.4, -1.7, 0.9);
            p.block(3.5, -1.5, 0.6);
            p.light(Vec3::new(0.0, 2.2, -0.8), k.light, 70_000.0, 12.0, false);
            p.light(Vec3::new(-4.4, 1.6, -2.6), Color::srgb(0.55, 0.8, 1.0), 40_000.0, 7.0, false);
            p.air = Air { drawn: Some([0.75, 0.92, 1.0]), snow: true, ..default() };
        }
        // ------------------------------------------------ a hall of the frost jarls, half under the glacier
        Theme::IceHall => {
            p.rock = Vec3::new(0.22, 0.3, 0.46);
            p.moss = Vec4::new(0.95, 0.97, 1.0, 0.6);
            p.cave_mouth(6.2, 6.4, r);
            // (the hall's own door: an arch of old stone, the jarls' arms over it)
            p.model_sill("models/grave/arch.gltf", 0.0, -0.1, -0.5, 0.0, 1.5);
            p.model_sill("models/dungeon/sword_shield.glb", 0.0, 6.15, -1.05, PI, 0.9);
            for s in [-1.0f32, 1.0] {
                p.block(s * 2.7, -0.5, 0.8);
            }
            *p.maw_mut() = Maw { w: 4.6, h: 5.2, arch: 0.55, z: -0.35, depth: 5.0, fall: 1.2, y: 0.0, rim: rgb(0.012, 0.018, 0.03), core: rgb(0.12, 0.32, 0.8) };
            let ice = rgb(0.35, 0.85, 2.0);
            // (the glacier's ice heaped against its left (-x), and spilling over its top)
            p.crystals(Vec3::new(-5.8, 0.0, -1.8), 6, 4.0, ice, Foot::Here, r);
            p.crystals(Vec3::new(-8.4, 0.0, 0.4), 5, 3.4, ice, Foot::Here, r);
            p.crystals(Vec3::new(4.2, 6.6, 2.0), 4, 2.6, ice, Foot::Here, r);
            p.crystals(Vec3::new(7.4, 0.0, 0.6), 3, 2.4, ice, Foot::Here, r);
            p.block(-5.8, -1.8, 1.3);
            p.block(7.4, 0.6, 0.8);
            p.brazier(-3.4, -2.4);
            p.brazier(3.4, -2.4);
            p.seal = Some((Vec3::new(0.0, 2.7, -0.2), 1.7, School::Frost));
            p.light(Vec3::new(0.0, 2.6, -2.2), warm, 60_000.0, 10.0, true);
            p.light(Vec3::new(0.0, 3.0, -0.6), k.light, 60_000.0, 11.0, false);
            p.air = Air { snow: true, drawn: Some([0.75, 0.92, 1.0]), ..default() };
        }
        // ------------------------------------------------ a gatehouse and the keep behind it
        Theme::Castle => {
            let (tower, keep) = match d.id {
                D::CultKeep => ("models/town/building_tower_B_red.gltf", "models/town/building_castle_red.gltf"),
                D::RobberKeep => ("models/town/building_tower_A_green.gltf", "models/town/building_castle_green.gltf"),
                _ => ("models/town/building_tower_B_blue.gltf", "models/town/building_castle_blue.gltf"),
            };
            p.rock = Vec3::new(0.19, 0.18, 0.17);
            p.moss = Vec4::new(0.2, 0.3, 0.15, 0.5);
            // (its gate's leaves swing open as the hero walks up, as a town's do: see `towns::swing_gates`)
            p.model_sill("models/town/wall_straight_gate.gltf", 0.0, -0.25, 0.3, 0.0, 5.0);
            for s in [-1.0f32, 1.0] {
                p.model_low(tower, s * 7.6, -0.4, 0.5, if s < 0.0 { 0.4 } else { -0.4 }, 4.0, 2.4);
                p.block(s * 7.6, 0.5, 2.5);
                for x in [2.9f32, 4.4] {
                    p.block(s * x, 0.3, 1.2);
                }
            }
            p.model_low(keep, 0.0, -0.5, 14.5, PI, 3.8, 4.0);
            p.block(0.0, 14.5, 4.6);
            p.rock(-10.2, 0.6, 1.6, Vec3::new(1.9, 1.4, 2.0), r);
            p.rock(10.4, 0.5, 2.0, Vec3::new(1.8, 1.3, 1.9), r);
            p.block(0.0, 2.1, 1.7);
            // (the gate's passage, dark behind its leaves)
            p.maw = Some(Maw { w: 4.4, h: 2.75, arch: 0.25, z: 0.05, depth: 2.4, fall: 0.0, y: -0.1, rim: rgb(0.016, 0.014, 0.014), core: rgb(0.0, 0.0, 0.0) });
            match d.id {
                D::CultKeep => {
                    // (the dragon cult: red banners, braziers, a dragon's skull over the gate, a seal of fire in it)
                    p.model_sill("models/dungeon/banner_triple_red.glb", 0.0, 3.0, -1.55, PI, 1.0);
                    p.model_sill("models/grave/skull.gltf", 0.0, 6.5, -1.0, PI, 1.9);
                    p.brazier(-4.3, -2.6);
                    p.brazier(4.3, -2.6);
                    p.seal = Some((Vec3::new(0.0, 1.45, -0.2), 1.2, School::Fire));
                    p.maw_mut().core = rgb(0.6, 0.12, 0.03);
                    p.light(Vec3::new(0.0, 2.6, -3.0), warm, 70_000.0, 12.0, true);
                    p.light(Vec3::new(0.0, 1.6, -0.4), Color::srgb(1.0, 0.4, 0.2), 50_000.0, 8.0, false);
                    p.air = Air { embers: true, ..default() };
                }
                D::RobberKeep => {
                    // (the robbers: a barricade of stakes and crates, a rack of their blades, torches at the gate)
                    p.model_off("models/town/fence_wood_straight.gltf", -5.2, -2.7, PI * 0.5 + 0.2, 3.4, Vec3::new(-1.0, 0.0, 0.0));
                    p.model("models/town/crate_A_big.gltf", -7.0, 0.0, -2.4, 0.5, 4.5);
                    p.model("models/town/crate_B_big.gltf", -6.6, 0.0, -3.5, 0.1, 4.0);
                    p.model("models/town/barrel.gltf", -8.2, 0.0, -2.0, 0.0, 4.5);
                    p.model("models/town/weaponrack.gltf", 3.6, 0.0, -2.0, PI, 4.5);
                    p.torch(-2.9, -1.7);
                    p.torch(2.9, -1.7);
                    p.block(-6.9, -2.9, 1.1);
                    p.light(Vec3::new(0.0, 2.6, -2.0), warm, 70_000.0, 11.0, true);
                    p.air = Air::default();
                }
                _ => {
                    // (the Veil: dead trees, skulls on stakes, a seal of shadow in the gate, mist creeping out)
                    p.model("models/grave/tree_dead_large.gltf", -11.0, 0.0, -1.0, 0.6, 1.7);
                    p.model("models/grave/tree_dead_medium.gltf", 11.5, 0.0, -0.6, 2.2, 1.6);
                    p.model("models/grave/post_skull.gltf", -3.8, 0.0, -2.6, PI * 0.5, 1.15);
                    p.model("models/grave/post_skull.gltf", 3.2, 0.0, -2.4, -PI * 0.5, 1.15);
                    p.seal = Some((Vec3::new(0.0, 1.45, -0.2), 1.2, School::Shadow));
                    p.maw_mut().core = rgb(0.18, 0.04, 0.3);
                    p.light(Vec3::new(0.0, 2.2, -1.2), k.light, 70_000.0, 12.0, false);
                    p.light(Vec3::new(0.0, 1.4, 0.6), Color::srgb(0.7, 0.35, 1.0), 50_000.0, 7.0, false);
                    p.air = Air { mist: Some([0.55, 0.45, 0.7]), drawn: Some([0.8, 0.5, 1.0]), ..default() };
                }
            }
        }
        // ------------------------------------------------ the graves: a mausoleum, or the troll kings' barrow
        Theme::Crypt if d.id == D::TrollBarrow => {
            p.rock = Vec3::new(0.17, 0.13, 0.09);
            p.moss = Vec4::new(0.36, 0.46, 0.16, 0.72);
            // (the barrow: a long mound of earth grown over with grass, behind and about the door)
            for s in [-1.0f32, 1.0] {
                p.rock(s * 4.4, 1.0, 1.2, Vec3::new(2.4, 1.8, 2.4), r);
                p.rock(s * 7.4, 0.5, 2.6, Vec3::new(2.4, 1.3, 2.4), r);
                p.rock(s * 3.2, 2.8, 4.2, Vec3::new(3.0, 2.0, 3.0), r);
                p.rock(s * 6.0, 1.6, 6.4, Vec3::new(3.0, 1.8, 3.0), r);
                p.rock(s * 2.4, 2.2, 9.6, Vec3::new(3.2, 1.9, 3.0), r);
                p.block(s * 4.4, 1.2, 2.2);
                p.block(s * 7.4, 2.6, 2.0);
                p.block(s * 4.4, 6.0, 3.0);
            }
            p.rock(0.0, 4.4, 2.6, Vec3::new(2.8, 1.6, 2.6), r);
            p.rock(0.0, 3.4, 6.6, Vec3::new(3.4, 2.2, 3.2), r);
            // (a crown of old stones on its top, seen from far over the steppe)
            for (x, z, h, lean) in [(-2.4f32, 5.6f32, 2.6f32, 0.08f32), (1.9, 7.4, 3.0, -0.1), (-0.4, 9.6, 2.4, 0.15)] {
                p.put(BitShape::Block, Vec3::new(x, 4.4 + h * 0.3, z), Quat::from_rotation_z(lean) * Quat::from_rotation_y(x * 0.3), Vec3::new(0.8, h, 0.7), rgb(0.36, 0.36, 0.34), Paint::Stone, Foot::Here);
            }
            p.block(0.0, 5.0, 3.2);
            p.block(0.0, 9.6, 3.0);
            // (its door: two standing stones and a lintel stone, as the old peoples set them; the bits are grey)
            let grey = rgb(0.24, 0.24, 0.23);
            for s in [-1.0f32, 1.0] {
                p.put(BitShape::Block, Vec3::new(s * 1.95, 1.55, -0.3), Quat::from_rotation_z(s * -0.05) * Quat::from_rotation_y(s * 0.1), Vec3::new(0.95, 3.6, 1.1), grey, Paint::Stone, Foot::Here);
                p.block(s * 1.95, -0.3, 0.8);
            }
            p.bits.push(Bit { shape: BitShape::Block, at: Vec3::new(0.0, 3.6, -0.3), rot: Quat::from_rotation_z(0.03), scale: Vec3::new(5.2, 0.85, 1.3), col: grey * 0.95, paint: Paint::Stone, foot: Foot::Sill });
            p.block(0.0, 1.6, 1.4);
            p.maw = Some(Maw { w: 3.0, h: 3.25, arch: 0.12, z: -0.1, depth: 4.5, fall: 1.4, y: 0.0, rim: rgb(0.014, 0.014, 0.01), core: rgb(0.05, 0.16, 0.08) });
            // (the grave robbers who opened it: their barrow, their sacks, their lantern, the stones they broke out)
            p.model("models/town/wheelbarrow.gltf", -4.0, 0.0, -2.6, 0.9, 4.2);
            p.model("models/town/sack.gltf", -5.2, 0.0, -1.6, 0.4, 9.0);
            p.model("models/town/sack.gltf", -5.9, 0.0, -2.4, 1.9, 8.0);
            p.model("models/grave/post_lantern.gltf", -2.9, 0.0, -1.5, PI * 0.5, 1.2);
            p.model("models/dungeon/rubble_half.glb", 2.4, 0.0, -1.0, PI * 1.1, 0.42);
            p.model("models/grave/skull.gltf", 3.2, 0.0, -2.6, PI - 0.5, 1.5);
            p.bones(Vec2::new(-1.0, -2.4), 1.6, 3, r);
            p.light(Vec3::new(-1.6, 2.6, -1.6), warm, 45_000.0, 8.0, true);
            p.light(Vec3::new(0.0, 1.6, -0.6), k.light, 45_000.0, 8.0, false);
            p.air = Air { mist: Some([0.6, 0.75, 0.62]), drawn: Some([0.6, 1.0, 0.75]), ..default() };
        }
        Theme::Crypt => {
            p.rock = Vec3::new(0.18, 0.18, 0.17);
            p.moss = Vec4::new(0.2, 0.32, 0.15, 0.6);
            // (the mausoleum, its door at the threshold: the model's door is at +2.15 along its z, the model turned
            // round to face the way in)
            let s = 1.5;
            let cz = 2.15 * s + 0.2;
            p.model_sill("models/grave/crypt.gltf", 0.0, -0.25, cz, PI, s);
            p.block(0.0, cz + 0.9, 4.3);
            p.block(-2.4, cz - 2.4, 2.0);
            p.block(2.4, cz - 2.4, 2.0);
            p.block(0.0, -0.9, 1.4);
            // (rock under its back corners, where the land falls away)
            for x in [-4.0f32, 4.0] {
                p.rock(x, 0.2, cz + 4.9, Vec3::new(1.9, 1.2, 1.9), r);
            }
            // (its door stands open on darkness, a pale glow far down)
            p.maw = Some(Maw { w: 1.6 * s, h: 2.7 * s, arch: 0.0, z: 0.16, depth: 0.0, fall: 0.0, y: 0.4 * s - 0.25, rim: rgb(0.008, 0.01, 0.01), core: rgb(0.06, 0.22, 0.13) });
            p.model("models/grave/lantern_standing.gltf", -1.9, 0.0, -2.9, 0.2, 1.35);
            p.model("models/grave/lantern_standing.gltf", 1.9, 0.0, -2.9, -0.2, 1.35);
            p.light(Vec3::new(0.0, 1.6, -1.2), k.light, 55_000.0, 9.0, false);
            match d.id {
                D::MillCrypt => {
                    // (the miller's family: their sacks, their barrow, the graves of the village; the Sackmann's sacks)
                    p.model("models/town/sack.gltf", -3.4, 0.0, -2.4, 0.5, 9.0);
                    p.model("models/town/sack.gltf", -4.1, 0.0, -1.6, 2.0, 8.5);
                    p.model("models/town/wheelbarrow.gltf", -4.4, 0.0, -3.4, 1.2, 4.2);
                    p.model("models/grave/grave_A.gltf", -6.4, 0.0, 0.6, 0.15, 0.8);
                    p.model("models/grave/gravestone.gltf", -7.8, 0.0, -1.0, -0.2, 0.8);
                    p.model("models/grave/gravemarker_A.gltf", 6.4, 0.0, 1.2, 0.3, 1.0);
                    p.model("models/grave/fence_broken.gltf", -6.2, 0.0, -4.0, 0.08, 0.7);
                    p.model("models/grave/candle_triple.gltf", 1.1, 0.0, -2.4, 0.4, 1.0);
                    // (the mill's old stones: one leant against the crypt, one lying in the grass)
                    let grit = rgb(0.3, 0.29, 0.27);
                    let lean = Quat::from_rotation_z(PI * 0.5 - 0.3);
                    p.put(BitShape::Post, Vec3::new(-5.15, 1.05, 1.4), lean, Vec3::new(2.2, 0.42, 2.2), grit, Paint::Stone, Foot::Here);
                    p.put(BitShape::Post, Vec3::new(-5.15, 1.05, 1.4), lean, Vec3::new(0.4, 0.46, 0.4), rgb(0.03, 0.03, 0.03), Paint::Plain, Foot::Here);
                    p.put(BitShape::Post, Vec3::new(-6.6, 0.12, -2.0), Quat::from_rotation_x(0.06), Vec3::new(2.0, 0.36, 2.0), grit, Paint::Stone, Foot::Here);
                    p.put(BitShape::Post, Vec3::new(-6.6, 0.14, -2.0), Quat::from_rotation_x(0.06), Vec3::new(0.38, 0.4, 0.38), rgb(0.03, 0.03, 0.03), Paint::Plain, Foot::Here);
                    p.block(-6.6, -2.0, 1.0);
                    p.light(Vec3::new(1.4, 1.4, -2.8), warm, 30_000.0, 6.0, true);
                    p.air = Air { mist: Some([0.72, 0.85, 0.78]), drawn: Some([0.6, 1.0, 0.75]), ..default() };
                }
                D::TideCatacombs => {
                    // (the seafarers' graves by the shore: a coffin the tide brought up, barrels, a lantern on a post)
                    p.model("models/grave/coffin.gltf", -5.4, 0.0, -1.6, 1.25, 0.7);
                    p.model("models/town/barrel.gltf", -3.7, 0.0, -2.6, 0.0, 4.5);
                    p.model("models/town/barrel.gltf", 5.6, 0.0, 0.8, 0.4, 4.5);
                    p.model("models/grave/gravestone.gltf", -7.4, 0.0, 0.2, 0.3, 0.8);
                    p.model("models/grave/post_lantern.gltf", 3.2, 0.0, -2.2, -PI * 0.5, 1.2);
                    p.model("models/grave/ribcage.gltf", -6.6, 0.25, -3.0, 0.7, 1.1);
                    p.block(-5.4, -1.6, 1.3);
                    // (rocks of the shore about it, weed on them)
                    p.moss = Vec4::new(0.16, 0.24, 0.12, 0.7);
                    for (x, z, sz) in [(-6.8f32, 2.2f32, 1.9f32), (7.0, 3.4, 1.7), (-5.8, 7.0, 2.2), (6.0, 7.8, 2.0), (-8.6, -0.6, 1.3)] {
                        p.rock(x, sz * 0.35, z, Vec3::new(sz * 1.1, sz * 0.8, sz), r);
                        p.block(x, z, sz * 0.9);
                    }
                    p.light(Vec3::new(1.8, 2.6, -2.2), warm, 40_000.0, 8.0, true);
                    p.air = Air { mist: Some([0.55, 0.78, 0.75]), drawn: Some([0.55, 0.95, 0.85]), ..default() };
                }
                _ => {
                    // (the sunken abbey: its broken pillars, a dead tree, the sisters' coffins and candles)
                    p.model("models/grave/pillar.gltf", -6.2, -0.3, 0.8, 0.0, 1.2);
                    p.model("models/grave/pillar.gltf", 6.6, -1.6, 1.8, 0.0, 1.2);
                    p.model("models/grave/tree_dead_large_decorated.gltf", -9.0, 0.0, -1.2, 0.8, 1.6);
                    p.model("models/grave/coffin_decorated.gltf", -4.4, 0.0, -2.2, 1.4, 0.7);
                    p.model("models/grave/plaque_candles.gltf", 2.9, 0.0, -2.1, -0.4, 1.0);
                    p.block(-6.2, 0.8, 0.7);
                    p.block(6.6, 1.8, 0.7);
                    p.block(-4.4, -2.2, 1.2);
                    p.seal = Some((Vec3::new(0.0, 2.3, -0.4), 1.0, School::Shadow));
                    p.light(Vec3::new(2.8, 1.5, -2.6), warm, 30_000.0, 6.0, true);
                    p.air = Air { mist: Some([0.6, 0.62, 0.72]), ..default() };
                }
            }
        }
        // ------------------------------------------------ a mouth of black rock with fire in its throat
        Theme::Lair => {
            p.rock = Vec3::new(0.045, 0.036, 0.034);
            p.moss = Vec4::new(0.3, 0.09, 0.03, 0.3);
            p.cave_mouth(4.8, 4.6, r);
            *p.maw_mut() = Maw { w: 4.8, h: 4.6, arch: 0.75, z: 0.15, depth: 5.0, fall: 1.4, y: 0.0, rim: rgb(0.06, 0.016, 0.006), core: rgb(2.2, 0.62, 0.1) };
            // (lava running out of it, crusted at its edges; fire on it)
            let lava = rgb(2.8, 0.85, 0.15);
            for (i, z) in [0.9f32, -0.1, -1.1, -2.0].into_iter().enumerate() {
                let x = [0.2f32, -0.35, 0.3, -0.2][i];
                let w = [1.3f32, 1.15, 0.95, 0.7][i];
                p.glow(BitShape::Ball, Vec3::new(x, 0.04, z), Quat::from_rotation_y(r.range(-0.5, 0.5)), Vec3::new(w, 0.08, 0.75), lava);
                p.bit(BitShape::Ball, Vec3::new(x + w * 0.95, 0.0, z), Quat::IDENTITY, Vec3::new(0.35, 0.16, 0.45), rgb(0.07, 0.05, 0.05));
                p.bit(BitShape::Ball, Vec3::new(x - w * 0.95, 0.0, z), Quat::IDENTITY, Vec3::new(0.35, 0.16, 0.45), rgb(0.07, 0.05, 0.05));
            }
            p.fires.push((Vec3::new(0.15, 0.15, 0.2), 0.42));
            p.fires.push((Vec3::new(-0.3, 0.1, -1.4), 0.3));
            p.light(Vec3::new(0.0, 1.4, -0.9), Color::srgb(1.0, 0.45, 0.15), 80_000.0, 13.0, true);
            p.air = Air { embers: true, ..default() };
            if d.id == D::BroodCaves {
                // (the dragons' brood: the skull and ribs of a great one, and eggs warm by the lava)
                p.model("models/grave/skull.gltf", -5.2, 0.0, -2.4, PI + 0.6, 2.6);
                p.model("models/grave/ribcage.gltf", -7.6, 1.2, 1.4, 1.2, 4.6);
                let egg = rgb(0.32, 0.1, 0.08);
                for (x, z, s) in [(4.4f32, 1.9f32, 1.0f32), (5.7, 2.8, 0.85), (3.6, 3.0, 0.8), (6.4, 1.4, 0.7)] {
                    p.bit(BitShape::Ball, Vec3::new(x, 0.75 * s, z), Quat::from_rotation_z(r.range(-0.2, 0.2)), Vec3::new(0.62 * s, 0.9 * s, 0.62 * s), egg * r.range(0.8, 1.2));
                }
                p.glow(BitShape::Block, Vec3::new(4.4, 1.0, 1.36), Quat::from_rotation_z(0.6), Vec3::new(0.05, 0.6, 0.05), rgb(3.0, 1.0, 0.2));
                p.block(-5.2, -2.4, 1.4);
                p.block(5.0, 2.3, 1.6);
                p.light(Vec3::new(-4.6, 2.2, -2.6), Color::srgb(1.0, 0.5, 0.2), 35_000.0, 7.0, true);
            } else {
                // (the ash cult's offerings at the mouth of the world: candles, a shrine, skulls)
                p.model("models/grave/shrine_candles.gltf", -4.6, 0.0, -1.9, 0.35, 1.1);
                p.model("models/grave/skull_candle.gltf", -3.5, 0.0, -2.7, PI + 0.3, 0.6);
                p.model("models/grave/candle_triple.gltf", -5.6, 0.0, -2.9, 0.0, 1.0);
                p.model("models/grave/skull_candle.gltf", 3.4, 0.0, -2.3, PI - 0.4, 0.55);
                p.bones(Vec2::new(1.8, -2.6), 1.2, 3, r);
                p.block(-4.6, -1.9, 0.8);
            }
        }
        // ------------------------------------------------ a temple's portal of pale stone, the temple behind
        Theme::Temple => {
            let jungle = d.id == D::RootTemple;
            let stone = if jungle { rgb(0.34, 0.33, 0.27) } else { rgb(0.62, 0.48, 0.3) };
            p.rock = if jungle { Vec3::new(0.3, 0.3, 0.25) } else { Vec3::new(0.55, 0.42, 0.28) };
            p.moss = if jungle { Vec4::new(0.24, 0.44, 0.14, 0.85) } else { Vec4::new(0.92, 0.8, 0.56, 0.4) };
            // (a dais of two steps, the portal on it: two great pillars, a lintel, a gable)
            p.stone(Vec3::new(0.0, 0.0, -0.2), Vec3::new(9.4, 0.7, 4.2), stone * 0.92);
            p.stone(Vec3::new(0.0, 0.3, 0.9), Vec3::new(7.8, 0.7, 2.6), stone * 0.96);
            for s in [-1.0f32, 1.0] {
                // (each pillar: a plinth, a round shaft, a capital, all of the temple's own stone)
                p.stone(Vec3::new(s * 2.9, 0.95, 0.9), Vec3::new(2.0, 0.6, 2.0), stone * 0.9);
                p.put(BitShape::Post, Vec3::new(s * 2.9, 3.6, 0.9), Quat::IDENTITY, Vec3::new(1.45, 4.8, 1.45), stone * 0.97, Paint::Stone, Foot::Sill);
                p.stone(Vec3::new(s * 2.9, 6.15, 0.9), Vec3::new(2.1, 0.5, 2.1), stone * 0.9);
                p.block(s * 2.9, 0.9, 1.2);
            }
            p.stone(Vec3::new(0.0, 6.95, 0.9), Vec3::new(8.8, 1.1, 2.4), stone);
            p.stone(Vec3::new(0.0, 7.8, 0.9), Vec3::new(6.4, 0.7, 2.0), stone * 0.95);
            p.stone(Vec3::new(0.0, 8.45, 0.9), Vec3::new(3.6, 0.6, 1.6), stone * 0.9);
            // (the temple itself, stepped back in tiers; the way runs into its lowest through a passage left open)
            for s in [-1.0f32, 1.0] {
                p.stone(Vec3::new(s * 4.65, 2.3, 6.4), Vec3::new(5.7, 5.4, 8.4), stone * 0.88);
            }
            p.stone(Vec3::new(0.0, 4.85, 6.4), Vec3::new(3.7, 0.3, 8.4), stone * 0.88);
            p.stone(Vec3::new(0.0, 6.2, 7.2), Vec3::new(10.6, 2.4, 6.4), stone * 0.92);
            p.stone(Vec3::new(0.0, 8.4, 7.8), Vec3::new(6.2, 2.0, 4.2), stone * 0.96);
            p.block(0.0, 6.6, 5.0);
            for x in [-5.0f32, 5.0] {
                p.block(x, 6.4, 3.6);
            }
            // (the dais is the threshold: the hero stands at its foot)
            p.block(0.0, 0.2, 2.6);
            p.block(-3.4, 0.0, 1.6);
            p.block(3.4, 0.0, 1.6);
            p.maw = Some(Maw { w: 3.9, h: 5.0, arch: 0.3, z: 0.75, depth: 4.4, fall: 1.4, y: 0.62, rim: rgb(0.02, 0.018, 0.012), core: if jungle { rgb(0.35, 0.6, 0.15) } else { rgb(0.9, 0.62, 0.2) } });
            p.brazier(-3.8, -2.75);
            p.brazier(3.8, -2.75);
            p.light(Vec3::new(0.0, 2.6, -3.2), warm, 60_000.0, 11.0, true);
            p.light(Vec3::new(0.0, 3.0, -0.4), k.light, 55_000.0, 10.0, false);
            // (fallen blocks of it about)
            p.rock(-7.6, 0.4, -0.6, Vec3::new(1.2, 0.8, 1.1), r);
            p.rock(8.2, 0.5, 2.2, Vec3::new(1.4, 0.9, 1.2), r);
            p.block(-7.6, -0.6, 1.1);
            if jungle {
                // (the wildness's roots over it, the tribes' totems before it, a seal of the wild in its door)
                p.model("models/props/totem_pole.glb", -6.4, 0.0, -1.6, 0.3, 4.2);
                p.model("models/props/totem_pole.glb", 6.6, 0.0, -0.4, -0.3, 4.2);
                p.block(-6.4, -1.6, 0.5);
                p.block(6.6, -0.4, 0.5);
                let bark = rgb(0.2, 0.13, 0.08);
                for (from, dir, len, bend, thick) in [
                    (Vec3::new(-2.4, 7.6, -0.6), Vec3::new(-0.3, -1.0, -0.1), 6.6, Vec3::new(-0.06, 0.0, 0.05), 0.32),
                    (Vec3::new(3.2, 7.5, -0.5), Vec3::new(0.25, -1.0, -0.15), 5.4, Vec3::new(0.07, 0.0, 0.05), 0.28),
                    (Vec3::new(-3.2, 8.9, 1.0), Vec3::new(1.0, 0.1, -0.25), 5.6, Vec3::new(0.0, -0.16, 0.0), 0.3),
                    (Vec3::new(-6.6, 5.2, 2.4), Vec3::new(-0.2, -1.0, -0.45), 5.2, Vec3::new(0.0, 0.0, 0.1), 0.4),
                    (Vec3::new(6.0, 7.5, 4.2), Vec3::new(0.3, -1.0, -0.3), 7.0, Vec3::new(0.05, 0.0, 0.08), 0.42),
                    (Vec3::new(-1.6, 9.5, 6.0), Vec3::new(-1.0, -0.3, -0.2), 6.4, Vec3::new(0.0, -0.22, 0.0), 0.36),
                ] {
                    p.root(from, dir, len, bend, thick, bark);
                }
                p.seal = Some((Vec3::new(0.0, 3.1, 0.7), 1.6, School::Nature));
                p.air = Air { drawn: Some([0.75, 1.0, 0.45]), ..default() };
            } else {
                // (the glass the storm burned it to: shards of it standing out of the sand and the stone)
                let glass = rgb(0.6, 1.35, 1.7);
                let amber = rgb(1.8, 1.1, 0.4);
                p.crystals(Vec3::new(-6.6, 0.0, -0.8), 4, 2.4, glass, Foot::Here, r);
                p.crystals(Vec3::new(6.4, 0.0, 0.6), 4, 2.0, amber, Foot::Here, r);
                p.crystals(Vec3::new(-4.4, 7.4, 6.6), 3, 2.6, glass, Foot::Sill, r);
                p.crystals(Vec3::new(3.4, 9.4, 7.4), 3, 2.0, amber, Foot::Sill, r);
                p.block(-6.6, -0.8, 0.9);
                p.block(6.4, 0.6, 0.9);
                p.seal = Some((Vec3::new(0.0, 3.1, 0.7), 1.6, School::Holy));
                p.air = Air { drawn: Some([1.0, 0.9, 0.55]), ..default() };
            }
        }
        // ------------------------------------------------ burrows dug into the earth
        Theme::Burrow => {
            let (rock, moss, w, h) = match d.id {
                D::WolfDen => (Vec3::new(0.2, 0.15, 0.1), Vec4::new(0.3, 0.46, 0.15, 0.85), 6.0, 4.8),
                D::WebMaw => (Vec3::new(0.1, 0.1, 0.09), Vec4::new(0.12, 0.2, 0.1, 0.6), 5.0, 4.4),
                D::GoblinWarrens => (Vec3::new(0.3, 0.23, 0.15), Vec4::new(0.5, 0.44, 0.2, 0.6), 4.6, 4.0),
                D::BatGrotto => (Vec3::new(0.15, 0.15, 0.12), Vec4::new(0.14, 0.36, 0.1, 0.85), 4.8, 4.8),
                _ => (Vec3::new(0.5, 0.38, 0.24), Vec4::new(0.8, 0.66, 0.42, 0.55), 5.0, 4.6),
            };
            p.rock = rock;
            p.moss = moss;
            p.cave_mouth(w, h, r);
            p.maw_mut().core = rgb(0.0, 0.0, 0.0);
            match d.id {
                D::WolfDen => {
                    // (a den: bones about its mouth, roots hanging into it, eyes in the dark; the scout's torch)
                    p.bones(Vec2::new(-2.2, -2.0), 1.8, 4, r);
                    p.model("models/grave/ribcage.gltf", -4.1, 0.25, -2.2, 0.8, 1.0);
                    p.model("models/grave/skull.gltf", 1.7, 0.0, -2.2, PI - 0.6, 0.42);
                    for i in 0..5 {
                        let x = -1.8 + i as f32 * 0.9 + r.range(-0.2, 0.2);
                        let l = r.range(0.7, 1.5);
                        p.bits.push(Bit { shape: BitShape::Post, at: Vec3::new(x, h - l * 0.5 + 0.1, -0.2), rot: Quat::from_rotation_z(r.range(-0.25, 0.25)), scale: Vec3::new(0.06, l, 0.06), col: rgb(0.24, 0.16, 0.1), paint: Paint::Plain, foot: Foot::Sill });
                    }
                    p.eyes.push((Vec3::new(-0.7, 0.85, 2.4), rgb(3.0, 1.6, 0.3), 0.22));
                    p.eyes.push((Vec3::new(0.9, 1.05, 3.4), rgb(3.0, 1.6, 0.3), 0.2));
                    p.torch(3.3, -1.7);
                    p.light(Vec3::new(3.0, 2.4, -2.0), warm, 50_000.0, 9.0, true);
                    // (the den lies low in its hollow: a second torch on the other side of the way marks it from the road)
                    p.torch(-3.4, -2.4);
                    p.air = Air { drawn: Some([0.85, 0.75, 0.55]), ..default() };
                }
                D::WebMaw => {
                    // (the spiders' maw: webs across it and between its rocks, cocoons stuck to it and hung from its
                    // lintel, a cluster of eyes in the dark)
                    p.web(Vec3::new(0.0, 2.9, -0.55), 2.3, r);
                    p.web(Vec3::new(4.7, 2.0, -1.3), 1.4, r);
                    p.web(Vec3::new(-4.6, 2.5, -1.1), 1.3, r);
                    let silk = rgb(0.74, 0.74, 0.68);
                    for (x, y, z, l) in [(-3.3f32, 3.2f32, -1.1f32, 1.0f32), (3.0, 3.6, -0.9, 0.85), (-5.6, 0.6, -0.6, 0.9), (4.9, 2.2, 0.4, 0.8)] {
                        p.bit(BitShape::Ball, Vec3::new(x, y, z), Quat::from_rotation_z(r.range(-0.3, 0.3)), Vec3::new(0.34, l, 0.34), silk);
                    }
                    for (x, drop) in [(-1.5f32, 1.2f32), (1.3, 1.6)] {
                        p.put(BitShape::Post, Vec3::new(x, h - 0.1 - drop * 0.25, -0.7), Quat::IDENTITY, Vec3::new(0.03, drop * 0.5, 0.03), silk, Paint::Plain, Foot::Sill);
                        p.put(BitShape::Ball, Vec3::new(x, h - 0.1 - drop * 0.5 - 0.45, -0.7), Quat::from_rotation_z(0.1), Vec3::new(0.3, 0.55, 0.3), silk, Paint::Plain, Foot::Sill);
                    }
                    for (dx, dy) in [(-0.12f32, 0.0f32), (0.12, 0.0), (-0.26, 0.12), (0.26, 0.12), (-0.06, 0.18), (0.06, 0.18), (-0.18, -0.12), (0.18, -0.12)] {
                        p.put(BitShape::Ball, Vec3::new(0.3 + dx * 1.3, 1.2 + dy * 1.3, 2.6), Quat::IDENTITY, Vec3::splat(0.065), rgb(3.0, 0.2, 0.15), Paint::Glow, Foot::Sill);
                    }
                    p.bones(Vec2::new(-2.0, -2.2), 1.6, 3, r);
                    p.model("models/grave/skull.gltf", -3.6, 0.0, -2.6, PI + 0.4, 0.42);
                    p.light(Vec3::new(0.0, 2.0, -0.8), Color::srgb(0.55, 0.9, 0.4), 50_000.0, 10.0, false);
                    p.air = Air { drawn: Some([0.7, 1.0, 0.5]), ..default() };
                }
                D::GoblinWarrens => {
                    // (the goblins: a palisade of stakes, their totems and torches, powder kegs, the skull of a raptor
                    // on a post, their loot)
                    p.model_off("models/town/fence_wood_straight.gltf", -6.9, -2.4, PI * 0.5 - 0.25, 3.6, Vec3::new(-1.0, 0.0, 0.0));
                    p.model_off("models/town/fence_wood_straight.gltf", 9.2, 0.6, 0.35, 3.6, Vec3::new(-1.0, 0.0, 0.0));
                    p.model("models/props/totem_pole.glb", -3.7, 0.0, -1.7, 0.2, 3.6);
                    p.model("models/grave/post_skull.gltf", 3.0, 0.0, -1.6, -PI * 0.5, 1.0);
                    p.model("models/dungeon/barrel_small.glb", -5.0, 0.0, -2.8, 0.0, 0.9);
                    p.model("models/dungeon/barrel_small.glb", -5.8, 0.0, -2.2, 0.6, 0.9);
                    p.model("models/dungeon/coin_stack_large.glb", -2.3, 0.0, -2.6, 0.4, 0.55);
                    p.model("models/town/sack.gltf", -1.7, 0.0, -3.2, 1.0, 7.0);
                    p.torch(-2.6, -1.0);
                    p.torch(2.4, -1.0);
                    p.eyes.push((Vec3::new(-0.5, 1.1, 2.2), rgb(2.6, 2.4, 0.3), 0.16));
                    p.eyes.push((Vec3::new(0.8, 0.9, 3.0), rgb(2.6, 2.4, 0.3), 0.15));
                    p.block(-3.7, -1.7, 0.45);
                    p.block(-5.4, -2.5, 0.8);
                    p.light(Vec3::new(0.0, 2.6, -1.6), warm, 70_000.0, 11.0, true);
                    p.air = Air::default();
                }
                D::BatGrotto => {
                    // (the bats' grotto: dripstone hanging in its mouth, silk, bats pouring out; the torchbearer's
                    // torches)
                    for i in 0..7 {
                        let x = -1.9 + i as f32 * 0.63 + r.range(-0.15, 0.15);
                        let l = r.range(0.6, 1.5);
                        p.bits.push(Bit { shape: BitShape::Cone, at: Vec3::new(x, h - 0.05 - l * 0.5, -0.6), rot: Quat::from_rotation_x(PI), scale: Vec3::new(0.2, l, 0.2), col: rgb(0.46, 0.44, 0.38), paint: Paint::Plain, foot: Foot::Sill });
                    }
                    p.web(Vec3::new(1.6, 3.4, -0.4), 1.1, r);
                    p.eyes.push((Vec3::new(-0.8, 3.6, 2.0), rgb(3.0, 0.4, 0.2), 0.1));
                    p.eyes.push((Vec3::new(0.6, 3.3, 2.6), rgb(3.0, 0.4, 0.2), 0.1));
                    p.eyes.push((Vec3::new(1.2, 3.8, 1.8), rgb(3.0, 0.4, 0.2), 0.1));
                    p.torch(-3.0, -1.6);
                    p.torch(3.0, -1.6);
                    p.light(Vec3::new(0.0, 2.6, -2.0), warm, 70_000.0, 11.0, true);
                    p.air = Air { bats: true, ..default() };
                }
                _ => {
                    // (the worms' nest: a maw ringed with teeth; what is left of a caravan before it)
                    let n = 13;
                    for i in 0..n {
                        let a = PI * (i as f32 + 0.5) / n as f32;
                        let rim = Vec3::new(-(w * 0.5 + 0.05) * a.cos(), (h + 0.05) * a.sin().powf(0.8), -0.5);
                        let inward = (Vec3::new(0.0, h * 0.42, -0.5) - rim).normalize();
                        let l = r.range(0.7, 1.1);
                        p.bits.push(Bit { shape: BitShape::Cone, at: rim + inward * l * 0.45, rot: Quat::from_rotation_arc(Vec3::Y, inward), scale: Vec3::new(0.24, l, 0.24), col: rgb(0.86, 0.8, 0.66), paint: Paint::Plain, foot: Foot::Sill });
                    }
                    p.model("models/town/crate_A_big.gltf", -4.2, 0.0, -2.2, 0.6, 4.5);
                    p.model("models/town/crate_B_big.gltf", -5.4, 0.0, -1.4, 1.3, 4.2);
                    p.model("models/town/wheelbarrow.gltf", -6.3, 0.0, -3.0, 2.2, 4.2);
                    p.model("models/town/sack.gltf", -3.3, 0.0, -3.1, 0.3, 8.0);
                    p.model("models/grave/ribcage.gltf", 3.4, 0.6, -1.5, 0.4, 2.0);
                    p.model("models/grave/skull.gltf", 2.2, 0.0, -2.6, PI - 0.8, 0.45);
                    p.block(-4.8, -1.8, 1.2);
                    p.block(3.4, -1.5, 0.7);
                    p.torch(3.9, -2.9);
                    p.light(Vec3::new(3.6, 2.4, -3.0), warm, 45_000.0, 8.0, true);
                    p.light(Vec3::new(0.0, 1.8, -0.8), Color::srgb(1.0, 0.75, 0.45), 35_000.0, 8.0, false);
                    p.air = Air { drawn: Some([0.95, 0.8, 0.55]), ..default() };
                }
            }
        }
    }
    p
}

/// The dark of a way in, as triangles: rings of its outline running into the hill, narrowing and falling away, dark
/// at its mouth and lit toward its end by what glows below, closed at its end. Each face is made both ways round (it
/// is seen from inside, and its rim from the side).
fn maw_mesh(mb: &mut crate::world::meshgen::MeshBuf, m: &Maw, base: f32) {
    const RINGS: usize = 4;
    const SEGS: usize = 10;
    let outline = |t: f32| -> Vec<Vec3> {
        let k = 1.0 - 0.3 * t;
        let (hw, h) = (m.w * 0.5 * k, m.h * k);
        let shoulder = h * (1.0 - m.arch);
        let (y0, z) = (base + m.y - m.fall * t, m.z + m.depth * t);
        let mut v = vec![Vec3::new(-hw, y0, z)];
        for i in 0..=SEGS {
            let a = PI * (1.0 - i as f32 / SEGS as f32);
            v.push(Vec3::new(hw * a.cos(), y0 + shoulder + (h - shoulder) * a.sin(), z));
        }
        v.push(Vec3::new(hw, y0, z));
        v
    };
    let shade = |t: f32| -> [f32; 4] {
        let c = m.rim * (1.0 - t) + m.core * (t * t * 0.55);
        [c.red, c.green, c.blue, 1.0]
    };
    let mut put = |p: [Vec3; 3], c: [[f32; 4]; 3]| {
        for order in [[0usize, 1, 2], [0, 2, 1]] {
            let base = mb.pos.len() as u32;
            for i in order {
                mb.pos.push(p[i].to_array());
                mb.nrm.push([0.0, 0.0, -1.0]);
                mb.col.push(c[i]);
            }
            mb.idx.extend_from_slice(&[base, base + 1, base + 2]);
        }
    };
    if m.depth > 0.01 {
        let rings: Vec<Vec<Vec3>> = (0..=RINGS).map(|i| outline(i as f32 / RINGS as f32)).collect();
        for i in 0..RINGS {
            let (ca, cb) = (shade(i as f32 / RINGS as f32), shade((i + 1) as f32 / RINGS as f32));
            let (a, b) = (&rings[i], &rings[i + 1]);
            for j in 0..a.len() {
                let j2 = (j + 1) % a.len();
                put([a[j], a[j2], b[j2]], [ca, ca, cb]);
                put([a[j], b[j2], b[j]], [ca, cb, cb]);
            }
        }
    }
    // (its end, or the whole of a door of darkness: a fan from a point low in its middle, where the glow is)
    let last = outline(1.0);
    let lo = last[0].y;
    let hi = last.iter().map(|p| p.y).fold(lo, f32::max);
    let mid = Vec3::new(0.0, lo + (hi - lo) * 0.3, last[0].z);
    let edge = shade(if m.depth > 0.01 { 1.0 } else { 0.0 });
    let core = [m.core.red, m.core.green, m.core.blue, 1.0];
    for j in 0..last.len() {
        let j2 = (j + 1) % last.len();
        put([mid, last[j], last[j2]], [core, edge, edge]);
    }
}

/// A crag: a lump of rock of few broad faces, broken unevenly (a rounder lump, of many small faces, reads as a pile
/// of boulders out in the daylight, not as the rock of a hill).
fn crag(mb: &mut crate::world::meshgen::MeshBuf, at: Vec3, s: Vec3, colour: Vec3, yaw: f32, rng: &mut Rng) {
    let m = Sphere::new(1.0).mesh().ico(1).unwrap();
    let seed = rng.next_u32();
    let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(rng.range(-0.25, 0.25)) * Quat::from_rotation_z(rng.range(-0.2, 0.2));
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else { return };
    let base = mb.pos.len() as u32;
    for v in p {
        let d = Vec3::from(*v);
        let n = crate::util::value_noise(d.x * 1.3 + d.z * 0.9 + 3.0, d.y * 1.4 + d.z * 0.6, seed);
        // (pushed out or in a good deal, and cut flat where it bulges most)
        let k = (0.68 + n * 0.62).min(1.04);
        let q = d * s * k;
        mb.pos.push((at + rot * q).to_array());
        mb.nrm.push((rot * (d / s)).normalize().to_array());
        let shade = 0.78 + 0.32 * (d.y * 0.5 + 0.5);
        mb.col.push([colour.x * shade, colour.y * shade, colour.z * shade, 1.0]);
    }
    if let Some(bevy::mesh::Indices::U32(ix)) = m.indices() {
        mb.idx.extend(ix.iter().map(|i| i + base));
    } else if let Some(bevy::mesh::Indices::U16(ix)) = m.indices() {
        mb.idx.extend(ix.iter().map(|i| *i as u32 + base));
    }
}

/// The streamed set pieces: which gate is standing (its root), and when next to look.
#[derive(Resource, Default)]
struct GateStream {
    up: Vec<Option<Entity>>,
    tick: f32,
}

/// The root of a standing set piece, and what drifts in its air (the width, height and place of its mouth).
#[derive(Component)]
struct GateAir {
    air: Air,
    w: f32,
    h: f32,
    z: f32,
    y: f32,
}

/// A bat of a grotto's mouth: it flies a loop out of the dark, over the rocks and back, flapping as it goes.
#[derive(Component)]
struct GateBat {
    phase: f32,
    speed: f32,
    reach: f32,
    /// the middle of the mouth it keeps to, in the gate's frame
    mouth: Vec3,
    up: f32,
}

/// The bats' loops: out of the mouth in a wide swing before it, up over the rocks, and in again; each turned along
/// its way and banked into its turns.
fn fly_gate_bats(time: Res<Time>, mut bats: Query<(&GateBat, &mut Transform)>) {
    let t = time.elapsed_secs();
    let at = |b: &GateBat, t: f32| -> Vec3 {
        let a = t * b.speed + b.phase;
        // (a figure of eight before the mouth, its far loop out over the approach, its near one into the dark)
        let x = (a).sin() * b.reach;
        let z = -(a * 2.0).sin().abs() * b.reach * 1.1 + 0.8;
        let y = b.up + (a * 3.0).sin() * 0.5 + (a * 2.0).cos() * 0.6;
        b.mouth + Vec3::new(x, y, z)
    };
    for (b, mut tf) in &mut bats {
        let (p, q) = (at(b, t), at(b, t + 0.05));
        let v = q - p;
        tf.translation = p;
        if v.length_squared() > 1e-6 {
            let yaw = v.x.atan2(v.z);
            let bank = (v.x * 6.0).clamp(-0.6, 0.6);
            tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(-bank);
        }
    }
}

/// A light of a gate that flickers about its own brightness, as fire does.
#[derive(Component)]
struct GateFlame {
    base: f32,
    seed: f32,
}

/// Eyes in the dark of a way in: they shut now and then, and open again.
#[derive(Component)]
struct GateEyes(f32);

/// What raising a set piece needs.
struct GateCtx<'a> {
    server: &'a AssetServer,
    pa: &'a ProcAssets,
    meshes: &'a mut Assets<Mesh>,
    solids: &'a mut Assets<crate::paint::SolidMat>,
    glow: Handle<StandardMaterial>,
    terrain: &'a crate::world::terrain::Terrain,
}

/// Raise a gate's set piece, under one root at its threshold (taken down by despawning that).
fn raise_gate(commands: &mut Commands, cx: &mut GateCtx, d: &DungeonDef) -> Entity {
    use crate::world::meshgen::{cone, cuboid, cyl, ico, MeshBuf};
    let p = gate_plan(d);
    let e = d.entrance;
    let sill = cx.terrain.height(e.x, e.y);
    let t = cx.terrain;
    let ground = |x: f32, z: f32, foot: Foot| -> f32 {
        match foot {
            Foot::Here => t.height(e.x + x, e.y + z) - sill,
            Foot::Sill => 0.0,
            Foot::Low(r) => (0..9)
                .map(|i| {
                    let (dx, dz) = if i == 0 { (0.0, 0.0) } else { let a = i as f32 * std::f32::consts::FRAC_PI_4; (a.cos() * r, a.sin() * r) };
                    t.height(e.x + x + dx, e.y + z + dz)
                })
                .fold(f32::INFINITY, f32::min)
                - sill,
        }
    };
    let (mw, mh, mz, my) = p.maw.map(|m| (m.w, m.h, m.z, m.y)).unwrap_or((4.0, 4.0, 0.0, 0.0));
    let root = commands.spawn((Transform::from_xyz(e.x, sill, e.y), Visibility::default(), GateAir { air: p.air, w: mw, h: mh, z: mz, y: my }, DespawnOnExit(AppState::Playing))).id();
    let mut kids = Vec::new();
    // (bats: a few of the grotto's own, flapping in loops out of its mouth and over it, and back)
    if p.air.bats {
        for i in 0..4 {
            let bat = commands
                .spawn((
                    Transform::from_xyz(0.0, my + mh * 0.6, mz - 2.0),
                    Visibility::default(),
                    crate::models::AnimCtl { rate: 1.6, ..default() },
                    GateBat { phase: i as f32 * 1.7, speed: 0.55 + i as f32 * 0.09, reach: 3.2 + i as f32 * 0.8, mouth: Vec3::new(0.0, my + mh * 0.55, mz), up: 1.4 + (i % 2) as f32 * 1.1 },
                ))
                .id();
            let look = crate::models::Look { show: vec![], tint: Some(Color::srgb(0.22, 0.17, 0.26)), glow: None, ghost: false, gear: None, skin: 0 };
            crate::models::spawn_visual(commands, cx.server, bat, crate::data::CharModel::Bat, 0.42, look, cx.pa, cx.meshes);
            kids.push(bat);
        }
    }
    for (path, at, yaw, scale, foot) in &p.models {
        let scene: Handle<bevy::world_serialization::WorldAsset> = cx.server.load(GltfAssetLabel::Scene(0).from_asset(*path));
        let tf = Transform::from_xyz(at.x, ground(at.x, at.z, *foot) + at.y, at.z).with_rotation(Quat::from_rotation_y(*yaw)).with_scale(Vec3::splat(*scale));
        kids.push(commands.spawn((WorldAssetRoot(scene), tf, crate::world::towns::WorldModel)).id());
    }
    // (the rock: one mesh, painted as the land's own rock is)
    let mut rocks = MeshBuf::default();
    let mut rng = Rng::new(d.id as u64 * 31 + 5);
    for (at, size, yaw, shade) in &p.rocks {
        let c = Vec3::new(at.x, ground(at.x, at.z, Foot::Here) + at.y, at.z);
        crag(&mut rocks, c, *size, p.rock * *shade, *yaw, &mut rng);
    }
    if !rocks.is_empty() {
        let mat = cx.solids.add(crate::paint::SolidMat { solid: crate::paint::SolidU { kind: Vec4::new(1.0, 0.7, d.id as u32 as f32 * 3.7, p.moss.w), moss: p.moss.truncate().extend(1.0) } });
        kids.push(commands.spawn((Mesh3d(cx.meshes.add(rocks.build())), MeshMaterial3d(mat), Transform::IDENTITY, bevy::light::NotShadowCaster)).id());
    }
    // (the made pieces: those in the sun's light painted, those glowing (and the dark of the way in) unlit)
    let shapes = [ico(1.0, 1), cone(0.5, 1.0, 6), cyl(0.5, 1.0, 6), cuboid(1.0, 1.0, 1.0)];
    let mut plain = MeshBuf::default();
    let mut stone = MeshBuf::default();
    let mut glow = MeshBuf::default();
    for b in &p.bits {
        let m = &shapes[b.shape as usize];
        let tf = Transform::from_xyz(b.at.x, ground(b.at.x, b.at.z, b.foot) + b.at.y, b.at.z).with_rotation(b.rot).with_scale(b.scale);
        match b.paint {
            Paint::Plain => plain.add_solid(m, tf, b.col),
            Paint::Stone => stone.add_solid(m, tf, b.col),
            Paint::Glow => glow.add_solid(m, tf, b.col),
        }
    }
    if let Some(m) = &p.maw {
        maw_mesh(&mut glow, m, 0.0);
    }
    if !plain.is_empty() {
        let mat = cx.solids.add(crate::paint::SolidMat { solid: crate::paint::SolidU { kind: Vec4::new(2.0, 1.0, 0.0, 0.0), moss: Vec4::new(0.0, 0.0, 0.0, 1.0) } });
        kids.push(commands.spawn((Mesh3d(cx.meshes.add(plain.build())), MeshMaterial3d(mat), Transform::IDENTITY, bevy::light::NotShadowCaster)).id());
    }
    if !stone.is_empty() {
        let mat = cx.solids.add(crate::paint::SolidMat { solid: crate::paint::SolidU { kind: Vec4::new(1.0, 1.1, 11.0, p.moss.w * 0.6), moss: p.moss.truncate().extend(1.0) } });
        kids.push(commands.spawn((Mesh3d(cx.meshes.add(stone.build())), MeshMaterial3d(mat), Transform::IDENTITY, bevy::light::NotShadowCaster)).id());
    }
    if !glow.is_empty() {
        kids.push(commands.spawn((Mesh3d(cx.meshes.add(glow.build())), MeshMaterial3d(cx.glow.clone()), Transform::IDENTITY, bevy::light::NotShadowCaster)).id());
    }
    for (i, (at, col, spread)) in p.eyes.iter().enumerate() {
        let mut mb = MeshBuf::default();
        for s in [-0.5f32, 0.5] {
            mb.add_solid(&shapes[0], Transform::from_xyz(s * spread, 0.0, 0.0).with_scale(Vec3::new(0.05, 0.035, 0.05)), *col);
        }
        let tf = Transform::from_xyz(at.x, at.y + p.maw.map(|m| m.y).unwrap_or(0.0), at.z);
        kids.push(commands.spawn((Mesh3d(cx.meshes.add(mb.build())), MeshMaterial3d(cx.glow.clone()), tf, GateEyes(1.0 + i as f32 * 1.3), bevy::light::NotShadowCaster)).id());
    }
    for (at, size) in &p.fires {
        let tf = Transform::from_xyz(at.x, ground(at.x, at.z, Foot::Here) + at.y, at.z);
        kids.push(commands.spawn((tf, Visibility::default(), vfx::Emitter { school: School::Fire, rate: 12.0 + 30.0 * size, acc: 0.0, size: *size, life: 0.8, speed: 0.9, smoke: *size > 0.25 })).id());
    }
    for (i, (at, col, intensity, range, flicker)) in p.lights.iter().enumerate() {
        let tf = Transform::from_xyz(at.x, ground(at.x, at.z, Foot::Here).max(ground(at.x, at.z, Foot::Sill)) + at.y, at.z);
        let mut ec = commands.spawn((PointLight { color: *col, intensity: *intensity, range: *range, shadow_maps_enabled: false, ..default() }, tf));
        if *flicker {
            ec.insert(GateFlame { base: *intensity, seed: i as f32 * 2.3 + d.id as u32 as f32 });
        }
        kids.push(ec.id());
    }
    commands.entity(root).add_children(&kids);
    if let Some((at, radius, school)) = p.seal {
        let seal = crate::magic::seal::Seal::new(school, radius, 2.0, f32::INFINITY).spin(0.22).strength(0.75);
        crate::magic::seal::spawn(commands, seal, Transform::from_translation(at), Some(root));
    }
    root
}

/// Raise the set pieces of the gates the hero comes near, and take down those left far behind (and all of them
/// while the hero is down in a hall, far east of the land).
#[allow(clippy::too_many_arguments)]
fn stream_gates(
    mut commands: Commands,
    time: Res<Time>,
    mut stream: ResMut<GateStream>,
    heroes: Query<&Transform, With<Player>>,
    terrain: Option<Res<crate::world::terrain::Terrain>>,
    server: Res<AssetServer>,
    pa: Res<ProcAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut solids: ResMut<Assets<crate::paint::SolidMat>>,
) {
    let Some(terrain) = terrain else { return };
    stream.tick -= time.delta_secs();
    if stream.tick > 0.0 {
        return;
    }
    stream.tick = 0.5;
    let here: Vec<Vec2> = heroes.iter().map(|t| t.translation.xz()).collect();
    if here.is_empty() {
        return;
    }
    if stream.up.len() != DUNGEONS.len() {
        stream.up = vec![None; DUNGEONS.len()];
    }
    let mut cx = GateCtx { server: &server, pa: &pa, meshes: &mut meshes, solids: &mut solids, glow: pa.glow_mat.clone(), terrain: &terrain };
    for (i, d) in DUNGEONS.iter().enumerate() {
        let near = here.iter().map(|h| h.distance(d.entrance)).fold(f32::INFINITY, f32::min);
        match stream.up[i] {
            None if near < GATE_RAISE => stream.up[i] = Some(raise_gate(&mut commands, &mut cx, d)),
            Some(e) if near > GATE_LOWER => {
                commands.entity(e).try_despawn();
                stream.up[i] = None;
            }
            _ => {}
        }
    }
}

/// The ground a gate's set piece takes up, in its own frame (x across, z into the hill): its rock and walls, the
/// keep behind a gatehouse, and the yard before its threshold, from which it is seen.
const GATE_GROUND: (Vec2, Vec2) = (Vec2::new(-14.0, -24.0), Vec2::new(14.0, 20.0));

fn on_gate_ground(d: &DungeonDef, p: Vec2) -> bool {
    let l = p - d.entrance;
    l.x > GATE_GROUND.0.x && l.x < GATE_GROUND.1.x && l.y > GATE_GROUND.0.y && l.y < GATE_GROUND.1.y
}

/// The gates' solid parts, walls to the hero whether their pieces stand yet or not. The trees that grew where a set
/// piece stands are cleared away (sunk out of sight, their trunks and crowns no longer in the way): the woods were
/// sown before the gates were built up, and a pine through a cave's mouth spoils it.
fn gate_colliders(mut commands: Commands, colliders: Option<ResMut<Colliders>>, flora: Option<ResMut<crate::world::build::Flora>>, crowns: Option<ResMut<crate::world::props::Crowns>>) {
    commands.insert_resource(GateStream::default());
    let Some(mut colliders) = colliders else { return };
    let mut cleared = Vec::new();
    if let Some(mut flora) = flora {
        for t in flora.trees.iter_mut() {
            let at = Vec2::new(t.pos.x, t.pos.z);
            if DUNGEONS.iter().any(|d| on_gate_ground(d, at)) {
                // (once: the land's trees are kept from one visit to the world to the next)
                if t.pos.y > -100.0 {
                    t.pos.y -= 400.0;
                }
                cleared.push(at);
            }
        }
    }
    if !cleared.is_empty() {
        for list in colliders.cells.values_mut() {
            list.retain(|c| !cleared.contains(&c.center));
        }
        if let Some(mut crowns) = crowns {
            for list in crowns.cells.values_mut() {
                list.retain(|c| !cleared.contains(&c.0));
            }
        }
    }
    for d in DUNGEONS.iter() {
        for (c, r) in gate_plan(d).blocks {
            colliders.add(d.entrance + c, r);
        }
    }
}

fn gate_flames(time: Res<Time>, mut q: Query<(&GateFlame, &mut PointLight)>) {
    let t = time.elapsed_secs();
    for (f, mut l) in &mut q {
        let k = 0.84 + 0.09 * (t * 9.0 + f.seed).sin() + 0.07 * (t * 23.0 + f.seed * 2.0).sin();
        l.intensity = f.base * k;
    }
}

fn gate_eyes(time: Res<Time>, mut q: Query<(&mut GateEyes, &mut Visibility)>) {
    let dt = time.delta_secs();
    for (mut e, mut v) in &mut q {
        e.0 -= dt;
        if e.0 <= 0.0 {
            let shut = *v != Visibility::Hidden;
            *v = if shut { Visibility::Hidden } else { Visibility::Inherited };
            // (shut for a blink, or now and then for a while; open for a few seconds)
            let r = (time.elapsed_secs() * 12.9898).sin().abs();
            e.0 = if shut { if r > 0.8 { 2.5 } else { 0.16 } } else { 2.0 + r * 4.0 };
        }
    }
}

/// What the gates near the eye breathe: motes drawn into their mouths, mist creeping out of them, snow, sparks,
/// bats; drawn with the magic's own marks.
fn gate_air(
    time: Res<Time>,
    cam: Query<&GlobalTransform, (With<Camera3d>, Without<crate::coop::CoopCam>)>,
    gates: Query<(&GlobalTransform, &GateAir)>,
    mut fx: ResMut<crate::magic::MagicFx>,
) {
    use crate::magic::{kind, Mark};
    let dt = time.delta_secs();
    let Some(eye) = cam.iter().next().map(|c| c.translation()) else { return };
    let mut g = fx.g();
    for (gt, a) in &gates {
        let o = gt.translation();
        if o.distance(eye) > 70.0 {
            continue;
        }
        let mouth = o + Vec3::new(0.0, a.y, a.z);
        if let Some(c) = a.air.drawn {
            for _ in 0..g.per(9.0, dt) {
                // (born before the mouth, drawn toward the middle of the dark and swallowed by it)
                let start = mouth + Vec3::new(g.r(a.w * 0.8), g.range(0.3, a.h * 0.9), -g.range(1.0, 3.6));
                let into = mouth + Vec3::new(0.0, a.h * 0.4, 3.5);
                let v = (into - start).normalize() * g.range(0.9, 1.5);
                fx.spawn(Mark::new(kind::MOTE, start).vel(v).life(g.range(2.4, 3.4)).size(0.18, 0.04).col(c));
            }
        }
        if let Some(c) = a.air.mist {
            for _ in 0..g.per(3.6, dt) {
                let start = mouth + Vec3::new(g.r(a.w * 0.35), 0.3, -0.2);
                fx.spawn(Mark::new(kind::PUFF, start).vel(Vec3::new(g.r(0.5), 0.03, -g.range(0.4, 0.8))).life(g.range(4.5, 6.5)).size(1.0, 3.2).col(c).alpha(0.3).drag(0.2));
            }
        }
        if a.air.snow {
            for _ in 0..g.per(16.0, dt) {
                let start = o + Vec3::new(g.r(13.0), g.range(6.0, 10.0), g.range(-13.0, 6.0));
                fx.spawn(Mark::new(kind::MOTE, start).vel(Vec3::new(g.r(0.3), -g.range(0.6, 1.0), g.r(0.3))).life(g.range(6.0, 9.0)).size(0.08, 0.06).col([0.95, 0.97, 1.0]).wind(0.6));
            }
        }
        if a.air.embers {
            for _ in 0..g.per(10.0, dt) {
                let start = mouth + Vec3::new(g.r(a.w * 0.45), g.range(0.2, 1.2), g.range(-1.2, 0.6));
                fx.spawn(Mark::new(kind::SPARK, start).vel(Vec3::new(g.r(0.5), g.range(1.2, 2.6), -g.range(0.2, 0.8))).life(g.range(1.4, 2.6)).size(0.05, 0.015).col([1.0, 0.55, 0.15]).wind(0.5).drag(0.3));
            }
        }
    }
    fx.put(g);
}

/// Go in: the plan is laid, and the hero is taken through the gate.
pub fn enter(plan: &mut Plan, travel: &mut PendingTravel, id: DungeonId, diff: Difficulty) {
    // (Emberdawn: no two visits alike — the hall is laid out anew with a seed of its own)
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|t| t.as_nanos() as u64).unwrap_or(1);
    let d = dungeons::reroll(id, seed);
    plan.0 = Some((id, diff));
    let s = d.world(d.start);
    travel.0 = Some((s, std::f32::consts::PI, "portal"));
}

/// The companions a hero takes along by default: a shield (unless they are one), the healer, and someone to strike.
pub fn default_party(c: &Character) -> Vec<Comp> {
    match c.class {
        crate::data::Class::Warrior => vec![Comp::Ilvy, Comp::Fenn, Comp::Liora],
        crate::data::Class::Mage => vec![Comp::Hagen, Comp::Ilvy, Comp::Garrek],
        crate::data::Class::Ranger => vec![Comp::Hagen, Comp::Ilvy, Comp::Liora],
        // (the shaman and the druid heal well enough themselves: a shield and two who strike)
        crate::data::Class::Shaman | crate::data::Class::Druid => vec![Comp::Hagen, Comp::Garrek, Comp::Liora],
        crate::data::Class::Necromancer => vec![Comp::Hagen, Comp::Ilvy, Comp::Garrek],
    }
}

fn fill_party(mut character: ResMut<Character>) {
    if character.party.is_empty() && !character.party_set {
        character.party = default_party(&character);
        character.party_set = true;
    }
    // (Emberdawn: one follower; a party of three from an older save keeps its first)
    character.party.truncate(1);
}

pub struct DungeonPlugin;

/// The halls whose walls already stand in the world's colliders (those are made anew with each world).
#[derive(Resource, Default)]
struct BuiltHalls(Vec<DungeonId>);

/// Leaving for the title: no visit is under way any more. Kept, a hero loaded inside a hall found it empty (its
/// pieces gone with the world, yet the visit still counted as running), with no foes and no way out.
fn forget_run(mut commands: Commands, mut plan: ResMut<Plan>, mut built: ResMut<BuiltHalls>) {
    commands.remove_resource::<Run>();
    plan.0 = None;
    built.0.clear();
}

impl Plugin for DungeonPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Plan>()
            .init_resource::<NextDepth>()
            .init_resource::<BuiltHalls>()
            .init_resource::<Doomed>()
            .add_systems(Last, bury)
            .add_systems(OnExit(AppState::Playing), forget_run)
            .init_resource::<GateStream>()
            .add_systems(OnEnter(AppState::Playing), (gate_colliders, fill_party))
            .add_systems(Update, (stream_gates, gate_flames, gate_eyes, gate_air, fly_gate_bats).run_if(in_state(AppState::Playing)))
            .add_systems(
                Update,
                (come_and_go, two_heroes_harder, apply_scaling, run_clock, elite_ai, boss_ways)
                    .chain()
                    .run_if(in_state(AppState::Playing).and_then(sim_running)),
            )
            .add_systems(Update, on_deaths.in_set(crate::combat::CombatSet::React).run_if(in_state(AppState::Playing)))
            .add_systems(Update, dismiss.before(crate::combat::CombatSet::React).run_if(in_state(AppState::Playing)))
            .add_systems(Update, (run_panel, cull_pieces, descend, keep_bonus, overworld_sleep, hero_glow).run_if(in_state(AppState::Playing)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depths_grow_gently_and_the_first_is_the_hall_itself() {
        assert_eq!(depth_scale(0), (1.0, 1.0, 0));
        assert_eq!(depth_scale(1), (1.0, 1.0, 0));
        let (h2, d2, up2) = depth_scale(2);
        assert!(h2 > 1.0 && d2 > 1.0 && up2 == 0);
        assert_eq!(depth_scale(3).2, 1);
        for depth in 1..30 {
            let (h, d, up) = depth_scale(depth);
            let (h1, d1, up1) = depth_scale(depth + 1);
            assert!(h1 > h && d1 > d && up1 >= up && up1 <= up + 1 && up < 30, "depth {depth}");
        }
    }

    #[test]
    fn upgrades_grow_and_are_counted() {
        let mut rng = Rng::new(3);
        let mut it = items::generate_equipment(30, Rarity::Epic, crate::data::items::Slot::Chest, crate::data::Class::Warrior, &mut rng);
        let before = (it.stats.str, it.ilvl, it.name.clone());
        upgrade(&mut it);
        upgrade(&mut it);
        assert_eq!(it.ilvl, before.1 + 6);
        assert!(it.stats.str > before.0);
        assert_eq!(it.name, format!("{} +2", before.2));
    }

    /// Every gate's set piece leaves its ways clear: the place before the threshold where the hero is set down on
    /// leaving a hall, the way from there to the guild's recruiter, and the road up to it from before the gate; and it
    /// stays within what a phone draws easily.
    #[test]
    fn gates_leave_the_way_clear() {
        for d in DUNGEONS.iter() {
            let p = gate_plan(d);
            let npc = crate::data::npcs::NPCS.iter().find(|n| n.dungeon == Some(d.id)).expect("a recruiter at every gate");
            let rec = crate::data::npcs::pos(npc.id) - d.entrance;
            let out = Vec2::new(0.0, -5.0);
            let mut spots = Vec::new();
            for i in 0..=10 {
                spots.push(out + (rec - out) * i as f32 / 10.0);
                spots.push(out - Vec2::new(0.0, i as f32));
            }
            for s in spots {
                for (c, r) in &p.blocks {
                    assert!(s.distance(*c) > r + 0.6, "{}: ({:.1}, {:.1}) blocked by the piece at {:?} r{}", d.name, s.x, s.y, c, r);
                }
            }
            assert!(p.maw.is_some(), "{}: no way in", d.name);
            assert!(p.models.len() <= 16, "{}: {} models", d.name, p.models.len());
            assert!(p.fires.len() <= 2 && p.lights.len() <= 2, "{}: {} fires, {} lights", d.name, p.fires.len(), p.lights.len());
            assert!(p.rocks.len() <= 32, "{}: {} rocks", d.name, p.rocks.len());
        }
    }

    #[test]
    fn the_path_grows_harder_and_moody() {
        assert!(Difficulty::Path(5).scale().0 > Difficulty::Path(4).scale().0);
        // (6.2: the moods of the depths: none on the first level, more the deeper, never one twice, the same for a seed)
        assert!(depth_moods(1, 42, &[]).is_empty());
        for seed in 0..200u64 {
            for depth in 2..7 {
                let have = if seed % 2 == 0 { vec![Affix::Fortified] } else { vec![] };
                let m = depth_moods(depth, seed, &have);
                assert_eq!(m.len(), (depth as usize - 1).min(3));
                assert!(m.iter().all(|a| !have.contains(a) && *a != Affix::Tyrannical));
                assert!(m.iter().enumerate().all(|(i, a)| !m[..i].contains(a)));
                assert_eq!(m, depth_moods(depth, seed, &have));
            }
        }
        assert!((0..40u64).map(|s| depth_moods(2, s, &[])[0].name()).collect::<std::collections::HashSet<_>>().len() >= 3);
        assert!(affixes(Difficulty::Path(1), 0).is_empty());
        assert_eq!(affixes(Difficulty::Path(4), 3).len(), 2);
        assert_eq!(affixes(Difficulty::Path(9), 5).len(), 3);
    }
}

