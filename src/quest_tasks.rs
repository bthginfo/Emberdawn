//! What some quests make happen in the world: places where something is to be done (a seal broken, a spring cleansed),
//! places to be held against waves of foes, named foes waiting to be hunted, and rides against the clock. (What stands
//! at those places is `crate::quest_sites`.)

use crate::audio::Sfx;
use crate::combat::ai::{spawn_enemy, AddSpawn};
use crate::combat::{Died, Player, Unit};
use crate::data::quests::{def, Obj, Q};
use crate::data::{Rank, School};
use crate::models::ProcAssets;
use crate::quests::QuestEvent;
use crate::save::Character;
use crate::states::AppState;
use crate::ui::Toast;
use crate::util::*;
use crate::vfx::{self, VfxAssets};
use crate::world::terrain::{ground_height, Terrain};
use bevy::prelude::*;
use std::collections::HashMap;

/// A place where a quest wants something done: the action button there does it.
#[derive(Component)]
pub struct QuestSpot {
    pub q: Q,
    pub i: usize,
    pub verb: &'static str,
}

/// A named foe waiting for a hunt.
#[derive(Component)]
pub struct HuntTarget {
    pub q: Q,
    pub i: usize,
}

/// A foe of a defence's wave.
#[derive(Component)]
pub struct WaveFoe;

/// The rides against the clock under way: seconds left, by quest.
#[derive(Resource, Default)]
pub struct CourierClocks(pub HashMap<Q, f32>);

/// The defence under way.
#[derive(Resource, Default)]
pub struct Defence(Option<Hold>);

struct Hold {
    q: Q,
    i: usize,
    at: Vec2,
    radius: f32,
    /// waves already beaten
    wave: u32,
    waves: u32,
    /// seconds to the next wave
    rest: f32,
    foes: Vec<Entity>,
}

/// The open objectives of the active quests (quest, index, objective).
fn open_objectives(c: &Character) -> impl Iterator<Item = (Q, usize, &'static Obj)> + '_ {
    c.quests.iter().flat_map(move |aq| {
        let d = def(aq.id);
        d.objs.iter().enumerate().filter(move |(i, o)| crate::quests::objective_progress(c, aq.id, *i) < o.count()).map(move |(i, o)| (aq.id, i, o))
    })
}

/// Keep a quest's place ready for its deed wherever an open quest wants something done (near the hero), and nowhere
/// else. What is to be acted on stands there already (see `crate::quest_sites`: the spring, the cage, the drum): this
/// only marks it, with a soft glint and a few motes, where the action button does the deed.
#[allow(clippy::too_many_arguments)]
fn quest_spots(
    mut commands: Commands,
    character: Res<Character>,
    terrain: Res<Terrain>,
    vfxa: Res<VfxAssets>,
    player: Query<&Transform, With<Player>>,
    spots: Query<(Entity, &QuestSpot, &Transform)>,
    mut tick: Local<f32>,
    time: Res<Time>,
) {
    *tick -= time.delta_secs();
    if *tick > 0.0 && !character.is_changed() {
        return;
    }
    *tick = 0.5;
    let Ok(ptf) = player.single() else { return };
    let p = Vec2::new(ptf.translation.x, ptf.translation.z);
    let want: Vec<(Q, usize, Vec2, &'static str)> = open_objectives(&character)
        .filter_map(|(q, i, o)| match o {
            Obj::Use { x, z, verb, .. } => Some((q, i, Vec2::new(*x, *z), *verb)),
            _ => None,
        })
        .filter(|w| w.2.distance(p) < 160.0)
        .collect();
    for (e, s, _) in &spots {
        if !want.iter().any(|w| w.0 == s.q && w.1 == s.i) {
            commands.entity(e).try_despawn();
        }
    }
    for (q, i, at, verb) in want {
        if spots.iter().any(|s| s.1.q == q && s.1.i == i) {
            continue;
        }
        let pos = Vec3::new(at.x, ground_height(&terrain, at.x, at.y), at.y);
        let glint = crate::quest_sites::glint_at(&terrain, q, i);
        let e = commands
            .spawn((Transform::from_translation(pos), Visibility::default(), QuestSpot { q, i, verb }, DespawnOnExit(AppState::Playing)))
            .with_children(|c| {
                // (a few motes rising, as from something that waits for a hand)
                c.spawn((
                    Transform::from_translation(glint - Vec3::Y * 0.9),
                    Visibility::default(),
                    vfx::Emitter { school: School::Holy, rate: 1.6, acc: 0.0, size: 0.16, life: 1.6, speed: 0.45, smoke: false },
                ));
            })
            .id();
        // (and the glint a gatherer's herb has, a little smaller, bobbing at a hand's height before it)
        let sparkle = vfx::fx_quad(&mut commands, &vfxa, vfxa.sparkle.clone(), pos + glint, Quat::IDENTITY, 1e9, 0.75, 0.75, 1.2, true);
        commands.entity(sparkle).try_insert((Transform::from_translation(glint).with_scale(Vec3::splat(0.75)), vfx::Bob { base: glint.y, amp: 0.15, speed: 2.2 }));
        commands.entity(e).add_child(sparkle);
    }
}

/// Hold a place: when the hero comes to it, the foes come in waves; each wave beaten counts; leaving or falling ends it
/// (what was beaten stays beaten).
#[allow(clippy::too_many_arguments)]
fn defences(
    mut commands: Commands,
    time: Res<Time>,
    mut hold: ResMut<Defence>,
    character: Res<Character>,
    terrain: Res<Terrain>,
    server: Res<AssetServer>,
    pa: Res<ProcAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    vfxa: Res<VfxAssets>,
    player: Query<(&Transform, &Unit), With<Player>>,
    foes: Query<&Unit, (With<WaveFoe>, Without<Player>)>,
    mut quest_ev: MessageWriter<QuestEvent>,
    mut toasts: MessageWriter<Toast>,
    mut sfx: MessageWriter<Sfx>,
    mut rng: ResMut<Rng>,
) {
    let Ok((ptf, pu)) = player.single() else { return };
    let p = Vec2::new(ptf.translation.x, ptf.translation.z);
    let dt = time.delta_secs();
    let Some(h) = hold.0.as_mut() else {
        // a defence begins when the hero comes to its place
        for (q, i, o) in open_objectives(&character) {
            if let Obj::Defend { x, z, radius, waves, label, .. } = o {
                let at = Vec2::new(*x, *z);
                if p.distance(at) < *radius && !pu.dead {
                    let done = crate::quests::objective_progress(&character, q, i);
                    toasts.write(Toast::banner(label, &format!("Haltet die Stellung! Welle {} von {}", done + 1, waves)));
                    sfx.write(Sfx::ui("quest_progress"));
                    vfx::ground_sigil(&mut commands, &vfxa, Vec3::new(at.x, ground_height(&terrain, at.x, at.y), at.y), *radius, School::Holy, 3.0);
                    hold.0 = Some(Hold { q, i, at, radius: *radius, wave: done, waves: *waves, rest: 2.5, foes: Vec::new() });
                    return;
                }
            }
        }
        return;
    };
    let still_open = character.quest_active(h.q).is_some() && h.wave < h.waves;
    let left = p.distance(h.at) > h.radius + 45.0 || pu.dead;
    if !still_open || left {
        if left && still_open {
            toasts.write(Toast::error("Die Stellung ist verloren – kehrt zurück, um sie erneut zu halten."));
        }
        // (the foes of an unfinished wave fade back into the land)
        for e in h.foes.drain(..) {
            if foes.get(e).is_ok_and(|u| !u.dead) {
                commands.entity(e).try_despawn();
            }
        }
        hold.0 = None;
        return;
    }
    if h.foes.is_empty() {
        h.rest -= dt;
        if h.rest > 0.0 {
            return;
        }
        // the next wave: more each time, from all sides
        let Obj::Defend { foes: kinds, .. } = def(h.q).objs[h.i] else { return };
        let level = def(h.q).level;
        let n = (2 + h.wave).min(5);
        let from = rng.range(0.0, std::f32::consts::TAU);
        for k in 0..n {
            let a = from + k as f32 / n as f32 * 1.6 + rng.range(-0.2, 0.2);
            let mut at = h.at + Vec2::new(a.cos(), a.sin()) * (h.radius + rng.range(10.0, 15.0));
            if !terrain.walkable(at.x, at.y) {
                at = h.at + Vec2::new(a.cos(), a.sin()) * h.radius;
            }
            let en = kinds[(k as usize + h.wave as usize) % kinds.len()];
            let pos = Vec3::new(at.x, ground_height(&terrain, at.x, at.y), at.y);
            let e = spawn_enemy(&mut commands, &server, &pa, &mut meshes, en, level, pos, usize::MAX);
            commands.entity(e).try_insert((WaveFoe, AddSpawn));
            h.foes.push(e);
        }
        if h.wave > 0 {
            toasts.write(Toast::emote(&format!("Welle {} von {} rückt an!", h.wave + 1, h.waves)));
        }
        sfx.write(Sfx::at("boss_roar", ptf.translation));
        return;
    }
    // the wave beaten
    if h.foes.iter().all(|e| foes.get(*e).map_or(true, |u| u.dead)) {
        h.foes.clear();
        h.wave += 1;
        h.rest = 4.0;
        quest_ev.write(QuestEvent::Wave(h.q, h.i));
        if h.wave >= h.waves {
            toasts.write(Toast::banner("Die Stellung hält!", def(h.q).name));
            hold.0 = None;
        }
    }
}

/// Named foes wait where they are hunted, while their quest is open; they come back if the hero falls to them.
#[allow(clippy::too_many_arguments)]
fn hunts(
    mut commands: Commands,
    time: Res<Time>,
    character: Res<Character>,
    terrain: Res<Terrain>,
    server: Res<AssetServer>,
    pa: Res<ProcAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    player: Query<&Transform, With<Player>>,
    targets: Query<(Entity, &HuntTarget, &Unit)>,
    mut died: MessageReader<Died>,
    mut quest_ev: MessageWriter<QuestEvent>,
    mut wait: Local<HashMap<(Q, usize), f32>>,
    mut tick: Local<f32>,
) {
    for d in died.read() {
        if let Ok((_, t, _)) = targets.get(d.entity) {
            quest_ev.write(QuestEvent::Hunted(t.q, t.i));
            wait.insert((t.q, t.i), 90.0);
        }
    }
    let dt = time.delta_secs();
    for w in wait.values_mut() {
        *w -= dt;
    }
    *tick -= dt;
    if *tick > 0.0 {
        return;
    }
    *tick = 1.0;
    let Ok(ptf) = player.single() else { return };
    let p = Vec2::new(ptf.translation.x, ptf.translation.z);
    let open: Vec<(Q, usize, &'static Obj)> = open_objectives(&character).filter(|o| matches!(o.2, Obj::Hunt { .. })).collect();
    // (the hunted of a quest given up, or done, go)
    for (e, t, u) in &targets {
        if !u.dead && !open.iter().any(|o| o.0 == t.q && o.1 == t.i) {
            commands.entity(e).try_despawn();
        }
    }
    for (q, i, o) in open {
        let Obj::Hunt { en, name, x, z, .. } = *o else { continue };
        let at = Vec2::new(x, z);
        if at.distance(p) > 170.0 || targets.iter().any(|t| t.1.q == q && t.1.i == i && !t.2.dead) || wait.get(&(q, i)).is_some_and(|w| *w > 0.0) {
            continue;
        }
        let level = def(q).level + 1;
        let pos = Vec3::new(at.x, ground_height(&terrain, at.x, at.y), at.y);
        let e = spawn_enemy(&mut commands, &server, &pa, &mut meshes, en, level, pos, usize::MAX);
        let kind = if crate::data::enemies::def(en).ranged.is_some() { crate::data::dungeons::EliteKind::Nova } else { crate::data::dungeons::EliteKind::Cleave };
        commands.entity(e).try_insert((
            HuntTarget { q, i },
            crate::dungeon::Scaled { hp: 3.4, dmg: 1.25, elite: Some((name, Rank::Rare, 1.35)) },
            crate::dungeon::Elite { kind, cd: 5.0, cried: false },
        ));
    }
}

/// Rides against the clock: arriving in time counts; too late, and the quest is to be taken again.
#[allow(clippy::too_many_arguments)]
fn couriers(
    time: Res<Time>,
    mut clocks: ResMut<CourierClocks>,
    mut character: ResMut<Character>,
    player: Query<&Transform, With<Player>>,
    mut quest_ev: MessageWriter<QuestEvent>,
    mut toasts: MessageWriter<Toast>,
    mut started: Local<Vec<Q>>,
) {
    let Ok(ptf) = player.single() else { return };
    let p = Vec2::new(ptf.translation.x, ptf.translation.z);
    let dt = time.delta_secs();
    let open: Vec<(Q, usize, &'static Obj)> = open_objectives(&character).filter(|o| matches!(o.2, Obj::Courier { .. })).collect();
    clocks.0.retain(|q, _| open.iter().any(|o| o.0 == *q));
    started.retain(|q| open.iter().any(|o| o.0 == *q));
    let mut late = Vec::new();
    for (q, i, o) in open {
        let Obj::Courier { x, z, radius, secs, .. } = *o else { continue };
        let left = clocks.0.entry(q).or_insert(secs);
        // (the clock runs from the moment the hero sets out from whoever gave the errand)
        if !started.contains(&q) {
            if p.distance(crate::data::npcs::pos(def(q).giver)) > 15.0 {
                started.push(q);
            } else {
                continue;
            }
        }
        *left -= dt;
        if p.distance(Vec2::new(x, z)) < radius {
            quest_ev.write(QuestEvent::Arrived(q, i));
            clocks.0.remove(&q);
        } else if *left <= 0.0 {
            late.push(q);
        }
    }
    for q in late {
        clocks.0.remove(&q);
        crate::quests::abandon(&mut character, q);
        let giver = crate::data::npcs::def(def(q).giver).name;
        toasts.write(Toast::error(&format!("Zu spät! {giver} gibt Euch den Auftrag gern noch einmal.")));
    }
}

pub struct QuestTasksPlugin;

impl Plugin for QuestTasksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CourierClocks>()
            .init_resource::<Defence>()
            .add_systems(Update, (quest_spots, defences, hunts, couriers).run_if(in_state(AppState::Playing)))
            .add_systems(OnExit(AppState::Playing), |mut d: ResMut<Defence>, mut c: ResMut<CourierClocks>| {
                d.0 = None;
                c.0.clear();
            });
    }
}
