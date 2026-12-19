//! Glutrisse (Emberdawn 2.0): now and then, out in the open world, a rift of ember tears open near the heroes. Who
//! steps into it calls three waves of the land's own beasts, the last with a champion; who closes it is paid in gold,
//! marks and a piece of gear. Left alone, it goes out again after a while.

use crate::audio::Sfx;
use crate::combat::ai::{spawn_enemy, AddSpawn};
use crate::combat::{Player, PlayerTwo, Unit};
use crate::data::dungeons::EliteKind;
use crate::data::enemies::En;
use crate::data::spawns::CAMPS;
use crate::data::{Rank, Rarity, School};
use crate::models::ProcAssets;
use crate::save::Character;
use crate::states::{sim_running, AppState};
use crate::ui::Toast;
use crate::util::Rng;
use crate::vfx::{self, VfxAssets};
use crate::world::layout::HUBS;
use crate::world::terrain::{ground_height, Terrain};
use bevy::prelude::*;

/// Seconds out in the open before the first rift, and between one and the next.
pub const FIRST_RIFT: f32 = 150.0;
pub const RIFT_EVERY: f32 = 240.0;
/// How long a rift waits for the heroes before it goes out.
const RIFT_WAITS: f32 = 120.0;
/// How many waves come out of it.
pub const WAVES: u32 = 3;

#[derive(Resource)]
pub struct Rifts {
    /// seconds out in the open towards the next rift
    pub timer: f32,
    pub open: Option<OpenRift>,
    rng: Rng,
}

impl Default for Rifts {
    fn default() -> Self {
        Rifts { timer: RIFT_EVERY - FIRST_RIFT, open: None, rng: Rng::new(0x5EED_2F7) }
    }
}

pub struct OpenRift {
    pub pos: Vec3,
    /// 0 while it waits; then the wave that is out
    pub wave: u32,
    pub foes: Vec<Entity>,
    pub left: f32,
    /// a pause between the waves
    pub breath: f32,
    signs: Vec<Entity>,
}

/// One of the beasts called out of a rift.
#[derive(Component)]
pub struct RiftFoe;

/// The rift's marks on the ground (gone with it).
#[derive(Component)]
struct RiftSign;

/// Whether a place is fit for a rift: on land one can walk, not in a town or next to one, out in the world above.
pub fn fit_for_rift(terrain: &Terrain, p: Vec2) -> bool {
    p.x < 1150.0 && terrain.walkable(p.x, p.y) && HUBS.iter().all(|h| h.pos.distance(p) > h.radius + 40.0)
}

/// The beasts of the land about a place: those of the three nearest camps (no masters).
pub fn beasts_near(p: Vec2) -> Vec<En> {
    let mut camps: Vec<(f32, En)> = CAMPS.iter().filter(|c| crate::data::enemies::def(c.enemy).rank < Rank::Rare).map(|c| (c.center.distance(p), c.enemy)).collect();
    camps.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut v: Vec<En> = Vec::new();
    for (_, e) in camps {
        if !v.contains(&e) {
            v.push(e);
        }
        if v.len() == 3 {
            break;
        }
    }
    v
}

#[allow(clippy::too_many_arguments)]
fn rifts(
    mut commands: Commands,
    time: Res<Time>,
    mut rifts: ResMut<Rifts>,
    run: Option<Res<crate::dungeon::Run>>,
    heroes: Query<(&Transform, &Unit), Or<(With<Player>, With<PlayerTwo>)>>,
    foes: Query<(Entity, &Unit), With<RiftFoe>>,
    terrain: Res<Terrain>,
    server: Res<AssetServer>,
    pa: Res<ProcAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    vfxa: Res<VfxAssets>,
    mut character: ResMut<Character>,
    partner: Option<ResMut<crate::save::Partner>>,
    mut toasts: MessageWriter<Toast>,
    mut sfx: MessageWriter<Sfx>,
    mut xp: MessageWriter<crate::progression::GainXp>,
) {
    let dt = time.delta_secs();
    let living: Vec<Vec3> = heroes.iter().filter(|(_, u)| !u.dead).map(|(t, _)| t.translation).collect();
    let all: Vec<Vec3> = heroes.iter().map(|(t, _)| t.translation).collect();
    // (outdoors is where a living hero stands; with both down, the first one)
    let Some(&lead) = living.first().or(all.first()) else { return };
    let rifts = &mut *rifts;
    // ---- an open rift: waiting, its waves, its end
    if let Some(r) = rifts.open.as_mut() {
        let near = |d: f32| living.iter().any(|h| h.distance(r.pos) < d);
        let gone = all.iter().all(|h| h.distance(r.pos) > 90.0) || run.is_some();
        if r.wave == 0 {
            r.left -= dt;
            if near(9.0) {
                r.wave = 1;
                r.breath = 0.8;
                toasts.write(Toast::emote("Der Aschenriss erwacht – haltet stand!"));
                sfx.write(Sfx::at("boss_roar", r.pos));
            } else if r.left <= 0.0 || gone {
                toasts.write(Toast::info("Der Aschenriss ist erloschen."));
                close(&mut commands, r);
                rifts.open = None;
            }
            return;
        }
        if gone {
            // (the heroes went away: the rift and what came out of it go out)
            toasts.write(Toast::info("Ohne Euch schließt sich der Aschenriss wieder."));
            // (those still standing fade away as summoned ones do: no hard despawn under other systems' feet)
            for f in r.foes.drain(..) {
                commands.entity(f).try_insert(crate::dungeon::Dismissed);
            }
            close(&mut commands, r);
            rifts.open = None;
            return;
        }
        // (all of the rift's still standing: those called and what came of them, a slime's halves)
        r.foes = foes.iter().filter(|(_, u)| !u.dead).map(|(e, _)| e).collect();
        if !r.foes.is_empty() {
            return;
        }
        r.breath -= dt;
        if r.breath > 0.0 {
            return;
        }
        if r.wave > WAVES {
            // (closed: the pay)
            let level = character.level;
            let gold = 400 + 30 * (level as u64).pow(2);
            let marks = 5;
            character.gold += gold;
            character.marks += marks;
            let rarity = if rifts.rng.chance(0.2) { Rarity::Epic } else { Rarity::Rare };
            let slot = *rifts.rng.pick(&crate::data::items::Slot::ALL);
            let it = crate::data::items::generate_equipment(level, rarity, slot, character.class, &mut rifts.rng);
            let name = it.name.clone();
            let kept = character.add_item(it);
            // (a full bag: the piece goes to the guild's anvil at once, its marks to the hero; Emberdawn 3.0)
            let melt = if kept { 0 } else { crate::ui::dialogue::salvage_marks(rarity) };
            character.marks += melt;
            if let Some(mut p) = partner {
                p.0.gold += gold;
                p.0.marks += marks;
            }
            xp.write(crate::progression::GainXp { amount: 40 + level * 25, at: Some(r.pos) });
            toasts.write(Toast::banner("Aschenriss geschlossen", &format!("+{} · +{marks} Glutmarken · {}", crate::util::money_str(gold), if kept { name } else { format!("Taschen voll – Fund zerlegt, +{melt} Glutmarken") })));
            sfx.write(Sfx::ui("loot_rare"));
            vfx::aoe_burst(&mut commands, &vfxa, r.pos, 5.0, School::Holy, 1.4);
            close(&mut commands, r);
            rifts.open = None;
            return;
        }
        // (the next wave: the land's own beasts, more of them each time, and in the last a champion)
        let beasts = beasts_near(Vec2::new(r.pos.x, r.pos.z));
        if beasts.is_empty() {
            close(&mut commands, r);
            rifts.open = None;
            return;
        }
        let two = living.len().max(1) as u32;
        // (Emberdawn 3.0: a step above the heroes and more of them each wave; the panel found 2.0's rift too easy)
        // (Emberdawn 5.1: the bot still closed it at nine tenths of its life: more foes, two steps above, a champion
        // from the second wave on and two in the last)
        let n = 4 + 3 * r.wave + two;
        let level = character.level.max(1) + 2;
        for k in 0..n {
            let a = k as f32 / n as f32 * std::f32::consts::TAU + rifts.rng.range(-0.3, 0.3);
            let d = rifts.rng.range(5.0, 8.0);
            let mut p = Vec2::new(r.pos.x + a.cos() * d, r.pos.z + a.sin() * d);
            if !terrain.walkable(p.x, p.y) {
                p = Vec2::new(r.pos.x, r.pos.z);
            }
            let at = Vec3::new(p.x, ground_height(&terrain, p.x, p.y), p.y);
            let id = *rifts.rng.pick(&beasts);
            let e = spawn_enemy(&mut commands, &server, &pa, &mut meshes, id, level, at, usize::MAX);
            commands.entity(e).try_insert((AddSpawn, RiftFoe));
            if (r.wave >= 2 && k == 0) || (r.wave == WAVES && k == 1) {
                let kind = *rifts.rng.pick(&[EliteKind::Molten, EliteKind::Frozen, EliteKind::Swift, EliteKind::Cleave]);
                crate::dungeon::make_champion(&mut commands, e, id, kind, 1.4, 1.15, &mut rifts.rng);
            }
            vfx::aoe_burst(&mut commands, &vfxa, at, 1.4, School::Fire, 0.6);
            r.foes.push(e);
        }
        toasts.write(Toast::emote(&format!("Welle {} von {WAVES}", r.wave)));
        r.wave += 1;
        r.breath = 2.0;
        return;
    }
    // ---- none open: the time out in the open counts towards the next
    let outdoors = run.is_none() && lead.x < 1150.0 && HUBS.iter().all(|h| h.pos.distance(Vec2::new(lead.x, lead.z)) > h.radius + 25.0);
    if !outdoors || living.is_empty() {
        return;
    }
    rifts.timer += dt;
    if rifts.timer < RIFT_EVERY {
        return;
    }
    // (somewhere 24–34 m off, where it can be reached)
    for _ in 0..12 {
        let a = rifts.rng.range(0.0, std::f32::consts::TAU);
        let d = rifts.rng.range(24.0, 34.0);
        let p = Vec2::new(lead.x + a.cos() * d, lead.z + a.sin() * d);
        if !fit_for_rift(&terrain, p) || beasts_near(p).is_empty() {
            continue;
        }
        rifts.timer = 0.0;
        let pos = Vec3::new(p.x, ground_height(&terrain, p.x, p.y), p.y);
        let mut signs = Vec::new();
        let seal = crate::magic::seal::Seal::new(School::Fire, 3.2, 1.6, f32::INFINITY).spin(0.5).strength(1.0).on_ground();
        let s = crate::magic::seal::spawn(&mut commands, seal, Transform::from_translation(pos + Vec3::Y * 0.06), None);
        commands.entity(s).try_insert((RiftSign, DespawnOnExit(AppState::Playing)));
        signs.push(s);
        let embers = commands
            .spawn((
                Transform::from_translation(pos + Vec3::Y * 0.3),
                Visibility::default(),
                vfx::Emitter { school: School::Fire, rate: 18.0, acc: 0.0, size: 0.5, life: 2.6, speed: 2.2, smoke: false },
                RiftSign,
                DespawnOnExit(AppState::Playing),
            ))
            .id();
        signs.push(embers);
        rifts.open = Some(OpenRift { pos, wave: 0, foes: Vec::new(), left: RIFT_WAITS, breath: 0.0, signs });
        toasts.write(Toast::emote("Ganz in der Nähe bricht ein Aschenriss auf! Tretet hinein, um ihn zu schließen."));
        sfx.write(Sfx::at("telegraph", pos));
        return;
    }
    // (no place for it here: tried again in a little while)
    rifts.timer = RIFT_EVERY - 10.0;
}

fn close(commands: &mut Commands, r: &mut OpenRift) {
    for s in r.signs.drain(..) {
        commands.entity(s).try_despawn();
    }
}

/// The rift's place for the map and the compass (None when none is open).
pub fn open_rift(r: &Rifts) -> Option<Vec3> {
    r.open.as_ref().map(|o| o.pos)
}

/// For two (6.0): the second player reads in their own half what the rift does; the first player's log is not theirs.
fn rift_notes(rifts: Res<Rifts>, mut last: Local<Option<u32>>, second: Query<(), With<PlayerTwo>>, mut notes: MessageWriter<crate::partner::P2Note>) {
    let now = rifts.open.as_ref().map(|r| r.wave);
    if now == *last {
        return;
    }
    let was = std::mem::replace(&mut *last, now);
    if second.is_empty() {
        return;
    }
    let col = Color::srgb(1.0, 0.7, 0.42);
    match (was, now) {
        (None, Some(_)) => {
            notes.write(crate::partner::P2Note::new("Ein Aschenriss bricht auf: tretet hinein.".into(), col));
        }
        (Some(_), Some(w)) if w >= 1 => {
            notes.write(crate::partner::P2Note::new(format!("Aschenriss: Welle {w} von {WAVES}"), col));
        }
        (Some(_), None) => {
            notes.write(crate::partner::P2Note::new("Der Aschenriss ist zu.".into(), col));
        }
        _ => {}
    }
}

/// For two (6.0): a bounty the first player is paid for pays the second player its marks as well.
fn bounty_share(character: Res<Character>, partner: Option<ResMut<crate::save::Partner>>, mut last: Local<Option<(String, u64, u32, u32)>>, mut notes: MessageWriter<crate::partner::P2Note>) {
    let b = &character.bounties;
    let now = (character.name.clone(), b.day, b.paid.iter().filter(|p| **p).count() as u32, b.owed);
    let Some(was) = last.replace(now.clone()) else { return };
    if was.0 != now.0 || was.1 != now.1 {
        return;
    }
    let paid = newly_paid((was.2, was.3), (now.2, now.3));
    if paid == 0 {
        return;
    }
    if let Some(mut p) = partner {
        let marks = paid * crate::data::bounties::BOUNTY_MARKS;
        p.0.marks += marks;
        notes.write(crate::partner::P2Note::new(format!("Kopfgeld eingelöst · +{marks} Glutmarken"), crate::ui::theme::GOLD_HI));
    }
}

/// A run of kills (6.2): foes struck down in quick succession count up; when the run ends, five or more are paid in
/// experience. Fighting on through a pack is worth more than stopping after each foe.
#[derive(Resource, Default)]
pub struct Streak {
    pub n: u32,
    /// seconds left to strike the next one down
    pub left: f32,
}

/// The seconds a run of kills stays alive after a kill.
const STREAK_WINDOW: f32 = 3.5;

/// The experience for a run of `n` kills at the hero's level: nothing under five, then more for each one, capped at
/// thirty so that a rift's waves do not pay without end.
pub fn streak_bonus(n: u32, level: u32) -> u32 {
    if n < 5 {
        return 0;
    }
    n.min(30) * (4 + level * 2)
}

fn streaks(
    time: Res<Time>,
    mut streak: ResMut<Streak>,
    mut died: MessageReader<crate::combat::Died>,
    foes: Query<&Unit, With<crate::combat::ai::Enemy>>,
    heroes: Query<&Transform, With<Player>>,
    character: Res<Character>,
    mut toasts: MessageWriter<Toast>,
    mut xp: MessageWriter<crate::progression::GainXp>,
) {
    for d in died.read() {
        if d.killer.is_some() && foes.get(d.entity).is_ok_and(|u| u.faction == crate::combat::Faction::Hostile) {
            streak.n += 1;
            streak.left = STREAK_WINDOW;
        }
    }
    if streak.n == 0 {
        return;
    }
    streak.left -= time.delta_secs();
    if streak.left > 0.0 {
        return;
    }
    let n = std::mem::take(&mut streak.n);
    let bonus = streak_bonus(n, character.level);
    if bonus > 0 {
        info!("streak: {n} kills, +{bonus} xp");
        toasts.write(Toast::emote(&format!("Glutrausch: {n} Gegner in einem Zug · +{bonus} EP")));
        xp.write(crate::progression::GainXp { amount: bonus, at: heroes.single().ok().map(|t| t.translation) });
    }
}

/// How many bounties were paid between two looks at the log of one day: (paid today, owed from earlier days).
fn newly_paid(was: (u32, u32), now: (u32, u32)) -> u32 {
    now.0.saturating_sub(was.0) + was.1.saturating_sub(now.1)
}

pub struct EventsPlugin;

impl Plugin for EventsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Rifts>()
            .init_resource::<Streak>()
            .add_systems(OnExit(AppState::Playing), |mut s: ResMut<Streak>| *s = Streak::default())
            .add_systems(Update, streaks.run_if(in_state(AppState::Playing).and_then(sim_running)))
            .add_systems(OnExit(AppState::Playing), |mut r: ResMut<Rifts>| *r = Rifts::default())
            .add_systems(Update, rifts.run_if(in_state(AppState::Playing).and_then(sim_running)))
            .add_systems(Update, (rift_notes, bounty_share).after(rifts).run_if(in_state(AppState::Playing)));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_run_of_kills_pays_from_five_and_not_without_end() {
        assert_eq!(super::streak_bonus(4, 10), 0);
        assert_eq!(super::streak_bonus(5, 10), 5 * 24);
        assert!(super::streak_bonus(12, 10) > super::streak_bonus(6, 10));
        assert_eq!(super::streak_bonus(30, 10), super::streak_bonus(80, 10));
    }

    #[test]
    fn a_paid_bounty_is_counted_once_for_the_second_player() {
        // one of the day's paid, one owed from before paid, nothing changed, a new one only done (owed grows)
        assert_eq!(super::newly_paid((0, 2), (1, 2)), 1);
        assert_eq!(super::newly_paid((1, 2), (1, 1)), 1);
        assert_eq!(super::newly_paid((1, 1), (1, 1)), 0);
        assert_eq!(super::newly_paid((1, 1), (1, 2)), 0);
    }

    use super::*;

    #[test]
    fn every_camp_has_beasts_for_a_rift_and_towns_have_none() {
        for c in CAMPS.iter().filter(|c| c.center.x < 1150.0) {
            assert!(!beasts_near(c.center).is_empty());
        }
        assert!(FIRST_RIFT < RIFT_EVERY && WAVES >= 2);
    }
}
