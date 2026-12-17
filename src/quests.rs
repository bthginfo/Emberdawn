//! Quest logic: availability, accepting, progress tracking, completion & rewards.

use crate::audio::Sfx;
use crate::combat::Player;
use crate::data::enemies::En;
use crate::data::items::{self, Item};
use crate::data::npcs::Npc;
use crate::data::quests::{self, def, Obj, Reward, RewardTier, Q, QUESTS};
use crate::data::spawns::NodeKind;
use crate::data::Rarity;
use crate::progression::GainXp;
use crate::save::{ActiveQuest, Character};
use crate::states::AppState;
use crate::ui::Toast;
use crate::util::*;
use bevy::prelude::*;

#[derive(Message, Clone, Copy, Debug)]
pub enum QuestEvent {
    Kill(En),
    Gather(NodeKind),
    Talk(Npc),
    /// a dungeon cleared, and how
    Dungeon(crate::data::dungeons::DungeonId, crate::dungeon::Difficulty),
    /// something done at a quest's place (quest, objective)
    Used(Q, usize),
    /// a wave of a defence beaten
    Wave(Q, usize),
    /// a hunted foe slain
    Hunted(Q, usize),
    /// a ride against the clock arrived in time
    Arrived(Q, usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QState {
    Locked,
    TooLow,
    Available,
    Active,
    Ready,
    Done,
}

pub fn objective_progress(c: &Character, q: Q, i: usize) -> u32 {
    let d = def(q);
    let o = &d.objs[i];
    match o {
        Obj::Collect { key, count, .. } => c.count_item(key).min(*count),
        _ => c.quest_active(q).and_then(|a| a.progress.get(i).copied()).unwrap_or(0).min(o.count()),
    }
}

/// Where the open objectives of a quest are to be done, as circles (centre, radius) round the camps, spots and places
/// that serve them: of several, those near the quest's own area (or its giver). Talking and dungeons have none: the
/// map shows their people and gates instead. Overlapping circles are joined.
pub fn objective_areas(c: &Character, q: Q) -> Vec<(Vec2, f32)> {
    use crate::data::spawns::{CAMPS, NODES};
    let d = def(q);
    let anchor = d.area.map(|a| a.0).unwrap_or(crate::data::npcs::pos(d.giver));
    let mut out: Vec<(Vec2, f32)> = Vec::new();
    // (of the places that serve an objective, the nearest to the anchor and those not much farther)
    let mut keep = |spots: Vec<(Vec2, f32)>, out: &mut Vec<(Vec2, f32)>| {
        let near = spots.iter().map(|s| s.0.distance(anchor)).fold(f32::MAX, f32::min);
        out.extend(spots.into_iter().filter(|s| s.0.distance(anchor) <= near + 110.0));
    };
    for (i, o) in d.objs.iter().enumerate() {
        if objective_progress(c, q, i) >= o.count() {
            continue;
        }
        match o {
            Obj::Kill { enemies, .. } | Obj::Collect { from: enemies, .. } => {
                // (out in the world only: the halls of the dungeons are shown by their gates)
                let spots = CAMPS.iter().filter(|k| enemies.contains(&k.enemy) && k.center.x < 1200.0).map(|k| (k.center, k.radius + 6.0)).collect();
                keep(spots, &mut out);
            }
            Obj::Gather { node, .. } => {
                let spots = NODES.iter().filter(|n| n.kind == *node).map(|n| (n.center, n.radius + 4.0)).collect();
                keep(spots, &mut out);
            }
            Obj::Explore { .. } | Obj::Use { .. } | Obj::Defend { .. } | Obj::Hunt { .. } | Obj::Courier { .. } => out.extend(o.place()),
            Obj::Talk { .. } | Obj::Clear { .. } => {}
        }
    }
    // (circles that mostly cover each other become one round both; others stay apart, or they would grow over half a
    // zone)
    loop {
        let mut joined = false;
        'outer: for a in 0..out.len() {
            for b in a + 1..out.len() {
                let (ca, ra) = out[a];
                let (cb, rb) = out[b];
                let dist = ca.distance(cb);
                let joined_r = if dist + rb <= ra { ra } else if dist + ra <= rb { rb } else { (dist + ra + rb) * 0.5 };
                if joined_r <= ra.max(rb) * 1.25 {
                    out[a] = if dist + rb <= ra {
                        (ca, ra)
                    } else if dist + ra <= rb {
                        (cb, rb)
                    } else {
                        let r = (dist + ra + rb) * 0.5;
                        (ca + (cb - ca) / dist * (r - ra), r)
                    };
                    out.swap_remove(b);
                    joined = true;
                    break 'outer;
                }
            }
        }
        if !joined {
            break;
        }
    }
    out
}

/// Has the hero taken a quest that this one excludes (or that excludes it)?
pub fn chosen_otherwise(c: &Character, q: Q) -> bool {
    let d = def(q);
    let taken = |x: Q| c.quest_done(x) || c.quest_active(x).is_some();
    d.excludes.iter().any(|x| taken(*x)) || crate::data::quests::excluded_by(q).iter().any(|o| taken(*o))
}

pub fn objectives_done(c: &Character, q: Q) -> bool {
    let d = def(q);
    (0..d.objs.len()).all(|i| objective_progress(c, q, i) >= d.objs[i].count())
}

pub fn state(c: &Character, q: Q) -> QState {
    if c.quest_done(q) {
        return QState::Done;
    }
    if c.quest_active(q).is_some() {
        return if objectives_done(c, q) { QState::Ready } else { QState::Active };
    }
    let d = def(q);
    if !d.prereq.iter().all(|p| c.quest_done(*p)) {
        return QState::Locked;
    }
    // (a choice made the other way)
    if chosen_otherwise(c, q) {
        return QState::Locked;
    }
    if c.level < d.min_level {
        return QState::TooLow;
    }
    QState::Available
}

/// Quests this NPC can offer right now.
pub fn offers(c: &Character, npc: Npc) -> Vec<Q> {
    QUESTS.iter().filter(|d| d.giver == npc && state(c, d.id) == QState::Available).map(|d| d.id).collect()
}

/// Quests that can be handed in at this NPC.
pub fn turnins(c: &Character, npc: Npc) -> Vec<Q> {
    QUESTS
        .iter()
        .filter(|d| d.turnin == npc && c.quest_active(d.id).is_some())
        .filter(|d| {
            // talk objectives complete themselves when speaking to the target
            let only_talk_left = d.objs.iter().enumerate().all(|(i, o)| match o {
                Obj::Talk { npc: n, .. } => *n == npc,
                _ => objective_progress(c, d.id, i) >= o.count(),
            });
            only_talk_left
        })
        .map(|d| d.id)
        .collect()
}

/// Active but unfinished quests whose turn-in is this NPC (grey "?").
pub fn in_progress_for(c: &Character, npc: Npc) -> Vec<Q> {
    QUESTS
        .iter()
        .filter(|d| d.turnin == npc && c.quest_active(d.id).is_some())
        .map(|d| d.id)
        .filter(|q| !turnins(c, npc).contains(q))
        .collect()
}

pub fn soon_available(c: &Character, npc: Npc) -> bool {
    QUESTS.iter().any(|d| d.giver == npc && state(c, d.id) == QState::TooLow)
}

pub fn accept(c: &mut Character, q: Q) {
    if c.quest_active(q).is_some() || c.quest_done(q) {
        return;
    }
    let d = def(q);
    c.quests.push(ActiveQuest { id: q, progress: vec![0; d.objs.len()] });
    sort_log(c);
    c.tracked = Some(q);
}

/// The quest log is kept in the order the world is travelled (zone by zone), and by level within a zone.
pub fn sort_log(c: &mut Character) {
    use crate::world::layout::ZoneId::*;
    let rank = |z| [Meadow, Forest, Coast, Ashen, Frost, Moor, Crypt, Lake, Steppe, Jungle, Desert, Dragon, Sky, Primal, Spore, Crystal, Astral].iter().position(|x| *x == z).unwrap_or(17);
    c.quests.sort_by_key(|a| {
        let d = def(a.id);
        (rank(d.zone), d.level)
    });
}

pub fn abandon(c: &mut Character, q: Q) {
    c.quests.retain(|a| a.id != q);
    let d = def(q);
    for o in d.objs {
        if let Obj::Collect { key, .. } = o {
            let n = c.count_item(key);
            c.remove_item_key(key, n);
        }
    }
    if c.tracked == Some(q) {
        c.tracked = c.quests.first().map(|a| a.id);
    }
}

fn tier_rarity(t: RewardTier) -> Rarity {
    match t {
        RewardTier::Uncommon => Rarity::Uncommon,
        RewardTier::Rare => Rarity::Rare,
        RewardTier::Epic => Rarity::Epic,
    }
}

/// Deterministic reward choices for a quest & class.
pub fn reward_items(q: Q, c: &Character) -> Vec<Item> {
    let d = def(q);
    match d.reward {
        Reward::Choice(slots) => {
            let mut rng = Rng::new(hash_u32(q as u32 * 7919 + c.class as u32 * 31) as u64);
            slots
                .iter()
                .map(|s| {
                    let mut it = items::generate_equipment(d.level, tier_rarity(d.tier), *s, c.class, &mut rng);
                    it.req_level = d.level.saturating_sub(1).max(1);
                    it
                })
                .collect()
        }
        Reward::Potions(n) => {
            let tier = if d.level >= 25 { 3 } else if d.level >= 15 { 2 } else if d.level >= 8 { 1 } else { 0 };
            let mut a = items::potion(items::Consumable::HealthPotion, tier);
            a.count = n;
            let mut b = items::potion(items::Consumable::ResourcePotion, tier);
            b.count = (n / 2).max(1);
            vec![a, b]
        }
        _ => vec![],
    }
}

/// Complete a quest. `choice` = index into reward_items for Choice rewards.
pub fn complete(
    c: &mut Character,
    q: Q,
    choice: Option<usize>,
    xp: &mut MessageWriter<GainXp>,
    toasts: &mut MessageWriter<Toast>,
    sfx: &mut MessageWriter<Sfx>,
) -> bool {
    let d = def(q);
    let rewards = reward_items(q, c);
    // (potions that go onto a stack already carried need no place of their own)
    let stacks = |it: &crate::data::items::Item| c.bag.iter().flatten().any(|b| b.key == it.key && b.count + it.count <= b.max_stack);
    let need_slots = match d.reward {
        Reward::Choice(_) => 1,
        Reward::Potions(_) => rewards.iter().filter(|it| !stacks(it)).count(),
        _ => 0,
    };
    // (what is handed in makes room: counted before asking whether the reward fits)
    let freed = d.objs.iter().filter(|o| matches!(o, Obj::Collect { key, .. } if c.count_item(key) > 0)).count();
    if c.free_bag_slots() + freed < need_slots {
        toasts.write(Toast::error("Eure Taschen sind voll."));
        return false;
    }
    // remove quest items: all of them (one more than asked for, from foes felled together, would lie in the bags
    // for good, as a quest's things can be neither sold nor thrown away)
    for o in d.objs {
        if let Obj::Collect { key, .. } = o {
            let n = c.count_item(key);
            c.remove_item_key(key, n);
        }
    }
    c.quests.retain(|a| a.id != q);
    if d.daily {
        // (a daily quest is done for today only: tomorrow it is offered again)
        let today = crate::dungeon::today();
        c.daily_quests.retain(|&(day, _)| day == today);
        c.daily_quests.push((today, q));
        c.dailies_done += 1;
    } else {
        c.done.push(q);
    }
    if c.tracked == Some(q) {
        c.tracked = c.quests.first().map(|a| a.id);
    }
    c.gold += d.gold as u64;
    match d.reward {
        Reward::Choice(_) => {
            if let Some(it) = choice.and_then(|i| rewards.get(i).cloned()) {
                toasts.write(Toast::loot_item(&it.name, it.rarity, 1, it.glyph));
                c.add_item(it);
            }
        }
        Reward::Potions(_) => {
            for it in rewards {
                toasts.write(Toast::loot_item(&it.name, it.rarity, it.count, it.glyph));
                c.add_item(it);
            }
        }
        Reward::Mount => {
            c.has_mount = true;
            toasts.write(Toast::banner("Reittier erhalten!", "Drückt L3, um Euer Glutross zu rufen."));
        }
        Reward::None => {}
    }
    let amount = quests::quest_xp(d);
    xp.write(GainXp { amount, at: None });
    toasts.write(Toast::quest_done(d.name, amount, d.gold as u64));
    if d.marks > 0 {
        c.marks += d.marks;
        toasts.write(Toast::progress(&format!("+{} Glutmarke{}", d.marks, if d.marks > 1 { "n" } else { "" })));
    }
    let rep = quests::rep_reward(d);
    if rep > 0 {
        let faction = quests::rep_faction(d);
        let standing = if d.zone.dusk_mark() { &mut c.rep_mark } else { &mut c.rep };
        let before = quests::rep_rank(*standing).0;
        *standing += rep;
        let after = quests::rep_rank(*standing).0;
        toasts.write(Toast::progress(&format!("+{rep} Ruf bei der {faction}")));
        if after != before {
            toasts.write(Toast::banner(&format!("{faction}: {after}"), &format!("Euer Ruf bei der {faction} ist gestiegen.")));
        }
    }
    sfx.write(Sfx::ui("quest_complete"));
    true
}

fn track_progress(
    mut ev: MessageReader<QuestEvent>,
    mut character: ResMut<Character>,
    mut toasts: MessageWriter<Toast>,
    mut sfx: MessageWriter<Sfx>,
) {
    let events: Vec<QuestEvent> = ev.read().copied().collect();
    if events.is_empty() {
        return;
    }
    let c = &mut *character;
    for e in events {
        let mut updates: Vec<(Q, usize, u32, u32, &'static str)> = Vec::new();
        for aq in c.quests.iter_mut() {
            let d = def(aq.id);
            for (i, o) in d.objs.iter().enumerate() {
                let hit = match (o, e) {
                    (Obj::Kill { enemies, .. }, QuestEvent::Kill(en)) => enemies.contains(&en),
                    (Obj::Gather { node, .. }, QuestEvent::Gather(n)) => *node == n,
                    (Obj::Talk { npc, .. }, QuestEvent::Talk(n)) => *npc == n,
                    (Obj::Clear { dungeon, heroic, .. }, QuestEvent::Dungeon(id, diff)) => {
                        dungeon.is_none_or(|d| d == id) && (!heroic || diff != crate::dungeon::Difficulty::Normal)
                    }
                    (Obj::Use { .. }, QuestEvent::Used(qq, ii))
                    | (Obj::Defend { .. }, QuestEvent::Wave(qq, ii))
                    | (Obj::Hunt { .. }, QuestEvent::Hunted(qq, ii))
                    | (Obj::Courier { .. }, QuestEvent::Arrived(qq, ii)) => aq.id == qq && i == ii,
                    _ => false,
                };
                // (a quest taken up before it was given more to do has a shorter list: lengthened, not a crash)
                if aq.progress.len() < d.objs.len() {
                    aq.progress.resize(d.objs.len(), 0);
                }
                if hit && aq.progress[i] < o.count() {
                    aq.progress[i] += 1;
                    updates.push((aq.id, i, aq.progress[i], o.count(), o.label()));
                }
            }
        }
        for (q, _, n, max, label) in updates {
            toasts.write(Toast::progress(&format!("{label}: {n}/{max}")));
            if objectives_done(c, q) {
                toasts.write(Toast::quest_ready(def(q).name));
                sfx.write(Sfx::ui("quest_progress"));
            }
        }
    }
}

/// Collect objectives count bag items – announce progress when the count changes.
fn collect_progress(character: Res<Character>, mut last: Local<Vec<(String, u32)>>, mut toasts: MessageWriter<Toast>, mut sfx: MessageWriter<Sfx>) {
    if !character.is_changed() {
        return;
    }
    for aq in &character.quests {
        let d = def(aq.id);
        for o in d.objs {
            if let Obj::Collect { key, name, count, .. } = o {
                let n = character.count_item(key).min(*count);
                let prev = last.iter().find(|(k, _)| k == key).map(|(_, v)| *v);
                if prev != Some(n) {
                    if let Some(p) = prev {
                        if n > p {
                            toasts.write(Toast::progress(&format!("{name}: {n}/{count}")));
                            if objectives_done(&character, aq.id) {
                                toasts.write(Toast::quest_ready(d.name));
                                sfx.write(Sfx::ui("quest_progress"));
                            }
                        }
                    }
                    last.retain(|(k, _)| k != key);
                    last.push((key.to_string(), n));
                }
            }
        }
    }
}

fn explore_progress(
    mut character: ResMut<Character>,
    player: Query<&Transform, With<Player>>,
    mut toasts: MessageWriter<Toast>,
    mut sfx: MessageWriter<Sfx>,
) {
    let Ok(tf) = player.single() else { return };
    let p = Vec2::new(tf.translation.x, tf.translation.z);
    let mut done_any: Vec<(Q, &'static str)> = Vec::new();
    for aq in character.bypass_change_detection().quests.iter_mut() {
        let d = def(aq.id);
        for (i, o) in d.objs.iter().enumerate() {
            if let Obj::Explore { x, z, radius, label } = o {
                if aq.progress.len() < d.objs.len() {
                    aq.progress.resize(d.objs.len(), 0);
                }
                if aq.progress[i] == 0 && p.distance(Vec2::new(*x, *z)) < *radius {
                    aq.progress[i] = 1;
                    done_any.push((aq.id, label));
                }
            }
        }
    }
    if !done_any.is_empty() {
        character.set_changed();
        for (q, label) in done_any {
            toasts.write(Toast::progress(label));
            if objectives_done(&character, q) {
                toasts.write(Toast::quest_ready(def(q).name));
                sfx.write(Sfx::ui("quest_progress"));
            }
        }
    }
}

pub struct QuestsPlugin;

impl Plugin for QuestsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<QuestEvent>().add_systems(
            Update,
            (track_progress, collect_progress, explore_progress).run_if(in_state(AppState::Playing)),
        );
    }
}

#[cfg(test)]
mod area_tests {
    use super::*;

    /// Every open objective out in the world has somewhere to be shown, and no circle swallows a whole town's land.
    #[test]
    fn objective_areas_are_where_and_not_too_big() {
        for d in QUESTS {
            let mut c = Character::default();
            c.quests.push(ActiveQuest { id: d.id, progress: vec![0; d.objs.len()] });
            let areas = objective_areas(&c, d.id);
            let in_world = d.objs.iter().any(|o| match o {
                Obj::Kill { enemies, .. } | Obj::Collect { from: enemies, .. } => crate::data::spawns::CAMPS.iter().any(|k| enemies.contains(&k.enemy) && k.center.x < 1200.0),
                Obj::Gather { .. } | Obj::Explore { .. } | Obj::Use { .. } | Obj::Defend { .. } | Obj::Hunt { .. } | Obj::Courier { .. } => true,
                _ => false,
            });
            if std::env::var("AREAS").is_ok() {
                println!("{:?}: {:?}", d.id, areas.iter().map(|(p, r)| (p.x as i32, p.y as i32, *r as i32)).collect::<Vec<_>>());
            }
            assert_eq!(!areas.is_empty(), in_world, "{:?}", d.id);
            for (_, r) in &areas {
                assert!(*r < 90.0, "{:?}: a circle of {r} m", d.id);
            }
        }
    }
}
