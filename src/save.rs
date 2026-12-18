//! Persistent character data and save slots.

use crate::data::abilities::{default_bar, widen, Ab, BAR_SETS, BAR_SLOTS};
use crate::data::items::{self, Item, Slot};
use crate::data::quests::Q;
use crate::data::Class;
use crate::world::layout::{HubId, START_POS};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub const BAG_SIZE: usize = 30;
pub const SAVE_SLOTS: usize = 3;
/// Saves for two at one screen (tablet, TV, desktop): each holds both players' heroes, made together.
pub const COOP_SLOTS: usize = 3;
/// The `slot` of the first player's hero in a game for two is `COOP_A + i`, the second player's `COOP_B + i`.
pub const COOP_A: usize = 10;
pub const COOP_B: usize = 20;

/// The second player's hero in a game for two: a whole character of their own (class, looks, level, gear, talents,
/// gold), beside the first player's [`Character`]. Present only while such a game is played.
#[derive(Resource, Clone)]
pub struct Partner(pub Character);

/// The game for two this slot belongs to, and whether it is the second player's hero.
pub fn coop_of(slot: usize) -> Option<(usize, bool)> {
    match slot {
        s if (COOP_B..COOP_B + COOP_SLOTS).contains(&s) => Some((s - COOP_B, true)),
        s if (COOP_A..COOP_A + COOP_SLOTS).contains(&s) => Some((s - COOP_A, false)),
        _ => None,
    }
}
pub const SAVE_VERSION: u32 = 7;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActiveQuest {
    pub id: Q,
    pub progress: Vec<u32>,
}

/// Everything that persists about a character. Lives as a resource while playing.
#[derive(Resource, Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Character {
    pub version: u32,
    pub slot: usize,
    pub name: String,
    pub class: Class,
    pub level: u32,
    pub xp: u32,
    pub gold: u64,
    pub pos: [f32; 3],
    pub yaw: f32,
    pub hp_frac: f32,
    pub bag: Vec<Option<Item>>,
    pub equipment: Vec<Option<Item>>,
    /// the first eight places of the bar in use (as saves before the twelve places and the three bars kept it; read
    /// and written through `slots`, `set_slot` and the like, which keep it in step)
    pub bar: [Option<Ab>; 8],
    /// the three bars (Leisten) of twelve places each; a save from before has none, and is given them from `bar`
    #[serde(default)]
    pub bar_sets: Vec<[Option<Ab>; BAR_SLOTS]>,
    /// which of the three bars is in use
    #[serde(default)]
    pub bar_set: usize,
    pub talents: HashMap<String, u32>,
    pub quests: Vec<ActiveQuest>,
    pub done: Vec<Q>,
    pub tracked: Option<Q>,
    pub hubs: Vec<HubId>,
    pub hearth: HubId,
    pub landmarks: Vec<String>,
    pub has_mount: bool,
    /// the steeds bought at the stables (their ids; the Glutross is `has_mount`)
    pub mounts: Vec<String>,
    /// the steed under the saddle ("" the Glutross)
    pub mount: String,
    pub playtime: f32,
    pub kills: u32,
    pub deaths: u32,
    pub tutorial_done: Vec<String>,
    pub victory: bool,
    /// the scattered sparks brought home (Glutschwinge fallen), and the tale's end seen
    #[serde(default)]
    pub ending: bool,
    /// (Emberdawn 5.1) the morning brought back (the last quest of act V handed in), and the tale's true end seen
    #[serde(default)]
    pub finale: bool,
    pub last_saved: u64,
    pub achievements: Vec<String>,
    /// the bonds with the guild's companions: (who, dungeons cleared together)
    pub bonds: Vec<(crate::party::Comp, u32)>,
    /// whom the hero takes into the dungeons
    pub party: Vec<crate::party::Comp>,
    /// how the hero looks (chosen when made; a hero from before has none, and is given one from their name)
    pub look: Option<crate::appearance::Appearance>,
    /// whether they have chosen (an empty party is then a choice, not a new hero's)
    pub party_set: bool,
    /// what they have done in the dungeons
    pub dungeons: Vec<crate::dungeon::DungeonRecord>,
    /// the chest at the inns (Emberdawn): gear laid by, the same at every inn
    pub stash: Vec<Item>,
    /// the runes laid on skills (Emberdawn 2.0): one per skill
    pub runes: Vec<(crate::data::abilities::Ab, crate::data::runes::Rune)>,
    /// the day's bounties and how far they have come (Emberdawn 2.0)
    pub bounties: crate::data::bounties::BountyLog,
    /// marks of ember, from the dungeons
    pub marks: u32,
    /// the dungeons cleared on a day (for the first clear's double marks): (day, which)
    pub daily: Vec<(u64, crate::data::dungeons::DungeonId)>,
    /// gathered materials (in their own pouch, not the bags)
    pub mats: Vec<(crate::data::crafting::Mat, u32)>,
    /// the craft (Handwerk), 0..150
    pub craft: u32,
    /// the way of mastery chosen from level 30 (its talents are kept with the others, in `talents`)
    pub spec: Option<crate::data::specs::Spec>,
    /// the talents of the ways left, as they were learned: going back to a way gives them back
    pub spec_kept: Vec<(crate::data::specs::Spec, Vec<(String, u32)>)>,
    /// the ascent taken from level 40 (Aufstieg; its talents are kept with the others, in `talents`)
    #[serde(default)]
    pub ascent: Option<crate::data::specs::Spec>,
    /// the talents of the ascent left, as they were learned
    #[serde(default)]
    pub ascent_kept: Vec<(crate::data::specs::Spec, Vec<(String, u32)>)>,
    /// the daily quests (Tagesquests) handed in on a day: (day, which); only today's are kept
    #[serde(default)]
    pub daily_quests: Vec<(u64, Q)>,
    /// standing with the Splitterwacht (Ruf)
    #[serde(default)]
    pub rep: u32,
    /// standing with the Dämmerwacht, the three towns of the Dämmermark (Ruf)
    #[serde(default)]
    pub rep_mark: u32,
    /// daily quests handed in, all told
    #[serde(default)]
    pub dailies_done: u32,
    /// Glutstufen: the levels beyond the highest, earned with experience once there (each a little more strength)
    #[serde(default)]
    pub paragon: u32,
}

impl Default for Character {
    fn default() -> Self {
        Self::new(0, "Held".into(), Class::Warrior)
    }
}

impl Character {
    /// How the hero looks: as chosen, or (a hero from before the choice) one of their own from their name.
    pub fn appearance(&self) -> crate::appearance::Appearance {
        self.look.unwrap_or_else(|| crate::appearance::Appearance::of_name(&self.name, self.class))
    }
    pub fn new(slot: usize, name: String, class: Class) -> Self {
        let mut equipment = vec![None; Slot::ALL.len()];
        equipment[Slot::MainHand.index()] = Some(items::starter_weapon(class));
        equipment[Slot::OffHand.index()] = Some(items::starter_offhand(class));
        equipment[Slot::Chest.index()] = Some(items::starter_chest(class));
        let mut bag = vec![None; BAG_SIZE];
        let mut hp = items::potion(items::Consumable::HealthPotion, 0);
        hp.count = 3;
        bag[0] = Some(hp);
        let mut rp = items::potion(items::Consumable::ResourcePotion, 0);
        rp.count = 2;
        bag[1] = Some(rp);
        Self {
            version: SAVE_VERSION,
            slot,
            name,
            class,
            level: 1,
            xp: 0,
            gold: 0,
            pos: [START_POS.x, 6.0, START_POS.y],
            yaw: (-3.0f32).atan2(5.0),
            hp_frac: 1.0,
            bag,
            equipment,
            bar: default_bar(class),
            bar_sets: vec![widen(default_bar(class)), [None; BAR_SLOTS], [None; BAR_SLOTS]],
            bar_set: 0,
            // (Emberdawn 3.2: the first basic skill comes learned)
            talents: HashMap::from_iter([(format!("ed:{:?}", crate::data::skilltree::first_skill(class)), 1)]),
            quests: Vec::new(),
            done: Vec::new(),
            tracked: None,
            hubs: vec![HubId::Herdmoor],
            hearth: HubId::Herdmoor,
            landmarks: Vec::new(),
            has_mount: false,
            mounts: Vec::new(),
            mount: String::new(),
            playtime: 0.0,
            kills: 0,
            deaths: 0,
            tutorial_done: Vec::new(),
            victory: false,
            ending: false,
            finale: false,
            last_saved: 0,
            achievements: Vec::new(),
            bonds: Vec::new(),
            party: Vec::new(),
            party_set: false,
            dungeons: Vec::new(),
            stash: Vec::new(),
            runes: Vec::new(),
            bounties: Default::default(),
            marks: 0,
            daily: Vec::new(),
            mats: Vec::new(),
            craft: 0,
            look: None,
            spec: None,
            spec_kept: Vec::new(),
            ascent: None,
            ascent_kept: Vec::new(),
            daily_quests: Vec::new(),
            rep: 0,
            rep_mark: 0,
            dailies_done: 0,
            paragon: 0,
        }
    }

    pub fn mat(&self, m: crate::data::crafting::Mat) -> u32 {
        self.mats.iter().find(|x| x.0 == m).map(|x| x.1).unwrap_or(0)
    }
    pub fn add_mat(&mut self, m: crate::data::crafting::Mat, n: u32) {
        if let Some(x) = self.mats.iter_mut().find(|x| x.0 == m) {
            x.1 += n;
        } else {
            self.mats.push((m, n));
        }
    }
    pub fn take_mat(&mut self, m: crate::data::crafting::Mat, n: u32) {
        if let Some(x) = self.mats.iter_mut().find(|x| x.0 == m) {
            x.1 = x.1.saturating_sub(n);
        }
    }
    pub fn equipped(&self, slot: Slot) -> Option<&Item> {
        self.equipment.get(slot.index()).and_then(|s| s.as_ref())
    }

    /// Give a hero their three bars (a save from before them: the first is the bar they had, its eight places and
    /// four empty ones after them; the other two are empty), and keep the chosen one and `bar` in step.
    pub fn ensure_bars(&mut self) {
        if self.bar_sets.is_empty() {
            self.bar_sets.push(widen(self.bar));
        }
        self.bar_sets.resize(BAR_SETS, [None; BAR_SLOTS]);
        self.bar_set = self.bar_set.min(BAR_SETS - 1);
        self.sync_bar();
    }

    /// `bar` as the first eight places of the bar in use.
    fn sync_bar(&mut self) {
        if let Some(set) = self.bar_sets.get(self.bar_set) {
            self.bar.copy_from_slice(&set[..8]);
        }
    }

    /// The twelve places of the bar in use.
    pub fn slots(&self) -> [Option<Ab>; BAR_SLOTS] {
        self.bar_sets.get(self.bar_set).copied().unwrap_or_else(|| widen(self.bar))
    }

    /// The twelve places of one of the three bars.
    pub fn slots_of(&self, set: usize) -> [Option<Ab>; BAR_SLOTS] {
        self.bar_sets.get(set).copied().unwrap_or(if set == self.bar_set { widen(self.bar) } else { [None; BAR_SLOTS] })
    }

    /// What is in a place of the bar in use.
    pub fn slot(&self, i: usize) -> Option<Ab> {
        self.slots().get(i).copied().flatten()
    }

    /// Put an ability in a place of the bar in use (None: empty it).
    pub fn set_slot(&mut self, i: usize, ab: Option<Ab>) {
        let set = self.bar_set;
        self.set_slot_of(set, i, ab);
    }

    /// Put an ability in a place of one of the three bars.
    pub fn set_slot_of(&mut self, set: usize, i: usize, ab: Option<Ab>) {
        self.ensure_bars();
        if let Some(p) = self.bar_sets.get_mut(set).and_then(|s| s.get_mut(i)) {
            *p = ab;
        }
        self.sync_bar();
    }

    /// Whether an ability is on the bar in use.
    pub fn on_bar(&self, ab: Ab) -> bool {
        self.slots().contains(&Some(ab))
    }

    /// Put an ability in the first empty place of the bar in use (unless it is on it already). False: no place left.
    pub fn place_on_bar(&mut self, ab: Ab) -> bool {
        if self.on_bar(ab) {
            return true;
        }
        match self.slots().iter().position(|s| s.is_none()) {
            Some(i) => {
                self.set_slot(i, Some(ab));
                true
            }
            None => false,
        }
    }

    /// Take an ability off all three bars.
    pub fn remove_from_bars(&mut self, ab: Ab) {
        self.ensure_bars();
        for set in self.bar_sets.iter_mut() {
            for place in set.iter_mut() {
                if *place == Some(ab) {
                    *place = None;
                }
            }
        }
        self.sync_bar();
    }

    /// Change to another of the three bars.
    pub fn switch_bar(&mut self, set: usize) {
        self.ensure_bars();
        self.bar_set = set.min(BAR_SETS - 1);
        self.sync_bar();
    }

    /// Change to the next of the three bars (after the third, the first again).
    pub fn next_bar(&mut self) {
        let next = (self.bar_set + 1) % BAR_SETS;
        self.switch_bar(next);
    }

    /// The rune laid on a skill, if any.
    pub fn rune(&self, ab: crate::data::abilities::Ab) -> Option<crate::data::runes::Rune> {
        self.runes.iter().find(|(a, _)| *a == ab).map(|(_, r)| *r)
    }
    /// Lay a rune on a skill (or take it off with None).
    pub fn set_rune(&mut self, ab: crate::data::abilities::Ab, r: Option<crate::data::runes::Rune>) {
        self.runes.retain(|(a, _)| *a != ab);
        if let Some(r) = r {
            self.runes.push((ab, r));
        }
    }

    pub fn talent_rank(&self, id: &str) -> u32 {
        self.talents.get(id).copied().unwrap_or(0)
    }

    /// Points spent in the class's three trees (those of the specialisation are counted apart).
    pub fn talent_points_spent(&self) -> u32 {
        self.talents.iter().filter(|(id, _)| crate::data::skilltree::node(id).is_some()).map(|(_, r)| *r).sum()
    }

    /// Skill points not yet spent (Emberdawn 3.2: one with every level).
    pub fn skill_points_left(&self) -> u32 {
        crate::data::skilltree::points_for_level(self.level).saturating_sub(self.talent_points_spent())
    }

    /// Points spent in one of the class's three trees.
    pub fn points_in_tree(&self, tree: u32) -> u32 {
        crate::data::talents::class_talents(self.class).filter(|t| t.tree == tree).map(|t| self.talent_rank(t.id)).sum()
    }

    /// Specialisation points earned so far (see `data::specs::points_earned`): from the level, the first heroic clears
    /// and the Glutpfad.
    pub fn spec_points(&self) -> u32 {
        let heroic = self.dungeons.iter().filter(|r| r.heroic > 0).count() as u32;
        let best = self.dungeons.iter().map(|r| r.best).max().unwrap_or(0);
        crate::data::specs::points_earned(self.level, heroic, best)
    }

    /// Specialisation points spent in the tree of the chosen way.
    pub fn spec_points_spent(&self) -> u32 {
        self.talents.iter().filter(|(id, _)| crate::data::talents::is_spec_talent(id)).map(|(_, r)| *r).sum()
    }

    /// Specialisation points left to spend.
    pub fn spec_points_left(&self) -> u32 {
        if self.spec.is_none() {
            return 0;
        }
        self.spec_points().saturating_sub(self.spec_points_spent())
    }

    /// Whether a way of mastery can be chosen now (the level reached, none taken yet).
    pub fn spec_ready(&self) -> bool {
        self.spec.is_none() && self.level >= crate::data::specs::UNLOCK_LEVEL
    }

    /// Take a way (or change to another): the talents of the old one are given back, the class's trees stay as they
    /// are, and the old way's abilities leave the bar.
    pub fn choose_spec(&mut self, spec: crate::data::specs::Spec) {
        if self.spec == Some(spec) {
            return;
        }
        if let Some(old) = self.spec {
            for ab in old.def().skills {
                self.remove_from_bars(ab);
            }
            // (the way left keeps what was learned in it, for coming back)
            let mut kept: Vec<(String, u32)> = self.talents.iter().filter(|(id, r)| crate::data::talents::is_spec_talent(id) && **r > 0).map(|(id, r)| (id.clone(), *r)).collect();
            kept.sort();
            self.spec_kept.retain(|(w, _)| *w != old);
            self.spec_kept.push((old, kept));
        }
        self.talents.retain(|id, _| !crate::data::talents::is_spec_talent(id));
        self.spec = Some(spec);
        // (a way gone back to: its talents as they were, so far as its points still reach)
        if let Some(i) = self.spec_kept.iter().position(|(w, _)| *w == spec) {
            let (_, kept) = self.spec_kept.remove(i);
            let tree: Vec<&str> = crate::data::specs::spec_talents(spec).map(|t| t.id).collect();
            let mut left = self.spec_points();
            for (id, r) in kept {
                if !tree.contains(&id.as_str()) || left == 0 {
                    continue;
                }
                let r = r.min(left);
                left -= r;
                self.talents.insert(id, r);
            }
        }
    }

    /// Ascent points earned so far (see `data::ascents::points_earned`): from the level and the Glutstufen.
    pub fn ascent_points(&self) -> u32 {
        crate::data::ascents::points_earned(self.level, self.paragon)
    }

    /// Ascent points spent in the tree of the ascent taken.
    pub fn ascent_points_spent(&self) -> u32 {
        self.talents.iter().filter(|(id, _)| crate::data::talents::is_ascent_talent(id)).map(|(_, r)| *r).sum()
    }

    /// Ascent points left to spend.
    pub fn ascent_points_left(&self) -> u32 {
        if self.ascent.is_none() {
            return 0;
        }
        self.ascent_points().saturating_sub(self.ascent_points_spent())
    }

    /// Whether an ascent can be taken now (the level reached, none taken yet).
    pub fn ascent_ready(&self) -> bool {
        self.ascent.is_none() && self.level >= crate::data::ascents::UNLOCK_LEVEL
    }

    /// Take an ascent (or change to the other): as `choose_spec`, for the fifth tree.
    pub fn choose_ascent(&mut self, way: crate::data::specs::Spec) {
        if self.ascent == Some(way) {
            return;
        }
        if let Some(old) = self.ascent {
            for ab in old.def().skills {
                self.remove_from_bars(ab);
            }
            let mut kept: Vec<(String, u32)> = self.talents.iter().filter(|(id, r)| crate::data::talents::is_ascent_talent(id) && **r > 0).map(|(id, r)| (id.clone(), *r)).collect();
            kept.sort();
            self.ascent_kept.retain(|(w, _)| *w != old);
            self.ascent_kept.push((old, kept));
        }
        self.talents.retain(|id, _| !crate::data::talents::is_ascent_talent(id));
        self.ascent = Some(way);
        if let Some(i) = self.ascent_kept.iter().position(|(w, _)| *w == way) {
            let (_, kept) = self.ascent_kept.remove(i);
            let tree: Vec<&str> = crate::data::ascents::asc_talents(way).map(|t| t.id).collect();
            let mut left = self.ascent_points();
            for (id, r) in kept {
                if !tree.contains(&id.as_str()) || left == 0 {
                    continue;
                }
                let r = r.min(left);
                left -= r;
                self.talents.insert(id, r);
            }
        }
    }

    /// Whether the character knows an ability: their class's, of their level, and (for one a talent teaches) with
    /// that talent learned.
    ///
    /// Emberdawn 3.2: a skill is known once its first point is spent in the skill tree; the druid's ways in and out of
    /// the animals' shapes come with the shapes.
    pub fn knows(&self, ab: Ab) -> bool {
        let d = crate::data::abilities::def(ab);
        if d.class != self.class {
            return false;
        }
        match crate::data::skilltree::teaches(ab) {
            Some(t) => self.talent_rank(t.id) > 0,
            None => matches!(ab, Ab::LeaveForm | Ab::Growl) && self.class == Class::Druid,
        }
    }

    /// Handed in: for good, or (a daily quest) today.
    pub fn quest_done(&self, q: Q) -> bool {
        self.done.contains(&q) || self.daily_quests.iter().any(|&(day, x)| x == q && day == crate::dungeon::today())
    }

    pub fn quest_active(&self, q: Q) -> Option<&ActiveQuest> {
        self.quests.iter().find(|a| a.id == q)
    }

    pub fn count_item(&self, key: &str) -> u32 {
        self.bag.iter().flatten().filter(|i| i.key == key).map(|i| i.count).sum()
    }

    /// Add an item to the bag (stacking). Returns false if the bag is full.
    pub fn add_item(&mut self, item: Item) -> bool {
        let mut item = item;
        if item.max_stack > 1 {
            for it in self.bag.iter_mut().flatten() {
                if it.stackable_with(&item) && it.count < it.max_stack {
                    let space = it.max_stack - it.count;
                    let mv = space.min(item.count);
                    it.count += mv;
                    item.count -= mv;
                    if item.count == 0 {
                        return true;
                    }
                }
            }
        }
        if let Some(slot) = self.bag.iter_mut().find(|s| s.is_none()) {
            *slot = Some(item);
            true
        } else {
            false
        }
    }

    pub fn remove_item_key(&mut self, key: &str, mut count: u32) {
        for slot in self.bag.iter_mut() {
            if count == 0 {
                break;
            }
            if let Some(it) = slot {
                if it.key == key {
                    let take = it.count.min(count);
                    it.count -= take;
                    count -= take;
                    if it.count == 0 {
                        *slot = None;
                    }
                }
            }
        }
    }

    pub fn free_bag_slots(&self) -> usize {
        self.bag.iter().filter(|s| s.is_none()).count()
    }

    pub fn shards(&self) -> u32 {
        [Q::HollowCrypt, Q::Ignarok, Q::Ysolde].iter().filter(|q| self.done.contains(q)).count() as u32
    }
}

/// Summary shown in the character select screen.
#[derive(Clone, Debug)]
pub struct SlotSummary {
    pub slot: usize,
    pub name: String,
    pub class: Class,
    pub level: u32,
    pub zone: String,
    pub playtime: f32,
}

fn slot_path(slot: usize) -> std::path::PathBuf {
    match coop_of(slot) {
        Some((i, false)) => crate::platform::data_dir().join(format!("coop_{i}_a.json")),
        Some((i, true)) => crate::platform::data_dir().join(format!("coop_{i}_b.json")),
        None => crate::platform::data_dir().join(format!("save_{slot}.json")),
    }
}

pub fn save_character(c: &Character) -> Result<(), String> {
    let p = slot_path(c.slot);
    let json = serde_json::to_string(c).map_err(|e| e.to_string())?;
    write_save(&p, &json)
}

fn write_save(p: &std::path::Path, json: &str) -> Result<(), String> {
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    // (one writer at a time: a save on leaving the app, while one from the game is still being written on its own
    // thread, would share the temporary file with it)
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _g = LOCK.lock();
    let tmp = p.with_extension("tmp");
    {
        use std::io::Write;
        let mut f = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
        f.write_all(json.as_bytes()).map_err(|e| e.to_string())?;
        // (on the storage before it takes the save's place: a tablet whose battery dies must not keep an empty file)
        f.sync_all().map_err(|e| e.to_string())?;
    }
    // (the save before this one is kept beside it, and read if this one ever cannot be)
    if p.exists() {
        let _ = std::fs::rename(p, p.with_extension("bak"));
    }
    std::fs::rename(&tmp, p).map_err(|e| e.to_string())?;
    Ok(())
}

/// Save without holding up the frame: the character is written out on another thread (flash storage on a tablet
/// can take tens of milliseconds, which would be a hitch every autosave). One save at a time, in order.
pub fn save_character_async(c: &Character) -> Result<(), String> {
    let p = slot_path(c.slot);
    let json = serde_json::to_string(c).map_err(|e| e.to_string())?;
    std::thread::Builder::new()
        .name("save".into())
        .spawn(move || {
            if let Err(e) = write_save(&p, &json) {
                bevy::log::warn!("save failed: {e}");
            }
        })
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Version 4 (Emberdawn 3.2): the own skill tree in place of Emberwake's talents, specialisations and ascents; the
/// points are given back and spent as a player starting out might, to be spent anew in the tree at no cost.
pub fn upgrade_to_skill_tree(c: &mut Character) {
    if c.version >= 4 {
        return;
    }
    c.talents.clear();
    c.spec = None;
    c.ascent = None;
    c.ascent_kept.clear();
    crate::data::skilltree::auto_spend(c);
    if !c.tutorial_done.iter().any(|x| x == "skilltree_told") {
        c.tutorial_done.push("skilltree_regiven".into());
    }
    c.version = 4;
}

/// Version 5 (Emberdawn 3.3): the world has its own names; the places found keep being found under them.
pub fn upgrade_world_names(c: &mut Character) {
    if c.version >= 5 {
        return;
    }
    for l in c.landmarks.iter_mut() {
        *l = crate::world::layout::renamed(l);
    }
    c.version = 5;
}

/// Version 6 (Emberdawn 5.0): the halls and their masters have their own names, and with them some places.
pub fn upgrade_hall_names(c: &mut Character) {
    if c.version >= 6 {
        return;
    }
    for l in c.landmarks.iter_mut() {
        *l = crate::world::layout::renamed(l);
    }
    c.version = 6;
}

/// Version 7 (Emberdawn 5.1): the common foes have their own names, and with them two places.
pub fn upgrade_foe_names(c: &mut Character) {
    if c.version >= 7 {
        return;
    }
    for l in c.landmarks.iter_mut() {
        *l = crate::world::layout::renamed(l);
    }
    c.version = 7;
}

pub fn load_character(slot: usize) -> Option<Character> {
    let p = slot_path(slot);
    let read = |p: &std::path::Path| std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str::<Character>(&s).ok());
    let mut c = match read(&p) {
        Some(c) => c,
        None => {
            // (a save that is there but cannot be read is put aside, never written over; the one before it is used)
            if p.exists() {
                bevy::log::warn!("save {} cannot be read; kept as .unlesbar", p.display());
                let _ = std::fs::copy(&p, p.with_extension("unlesbar"));
            }
            read(&p.with_extension("bak"))?
        }
    };
    c.slot = slot;
    restore_stable(&mut c, &p);
    // (version 2 has three talent trees: what was learned before is given back, to be spent again)
    if c.version < 2 {
        c.talents.clear();
        c.version = 2;
    }
    // (version 3 sends the hero to the Sturmküste before Glutfeste: who already met Thane Brakk keeps that)
    if c.version < 3 {
        if c.quest_done(Q::ToCinderhold) && !c.quest_done(Q::ToGlutfeste) {
            c.done.push(Q::ToGlutfeste);
        }
        c.version = 3;
    }
    // (version 4, Emberdawn 3.2: the own skill tree in place of Emberwake's talents, specialisations and ascents; the
    // points are given back and spent as a player starting out might, to be spent anew in the tree at no cost)
    upgrade_to_skill_tree(&mut c);
    upgrade_world_names(&mut c);
    upgrade_hall_names(&mut c);
    upgrade_foe_names(&mut c);
    c.talents.retain(|id, r| crate::data::talents::talent(id).is_some_and(|t| *r <= t.max_rank));
    // (a specialisation's talents only of the way taken, and that way only of the hero's class)
    if c.spec.is_some_and(|s| s.class() != c.class) {
        c.spec = None;
    }
    if c.ascent.is_some_and(|s| s.class() != c.class || !s.is_ascent()) {
        c.ascent = None;
    }
    let way = c.spec;
    let ascent = c.ascent;
    c.talents.retain(|id, _| crate::data::talents::talent(id).is_some_and(|t| t.spec.is_none() || t.spec == way || (ascent.is_some() && t.spec == ascent)));
    // (Emberdawn 2.0: legendary pieces from before the Glutkräfte are given one, the same each time it loads)
    give_powers(&mut c);
    // (runes only on skills of the hero's own)
    c.runes.retain(|(ab, _)| crate::data::abilities::def(*ab).cooldown > 0.0);
    // (quests given more to do since they were taken up: their progress as long as their tasks)
    for a in &mut c.quests {
        a.progress.resize(crate::data::quests::def(a.id).objs.len(), 0);
    }
    // (things of quests long handed in, left over in the bags, where they could never be got rid of)
    let wanted: Vec<&str> = c.quests.iter().flat_map(|a| crate::data::quests::def(a.id).objs.iter()).filter_map(|o| if let crate::data::quests::Obj::Collect { key, .. } = o { Some(*key) } else { None }).collect();
    let collect_keys: Vec<&str> = crate::data::quests::QUESTS.iter().flat_map(|d| d.objs.iter()).filter_map(|o| if let crate::data::quests::Obj::Collect { key, .. } = o { Some(*key) } else { None }).collect();
    for slot in c.bag.iter_mut() {
        if slot.as_ref().is_some_and(|it| collect_keys.contains(&it.key.as_str()) && !wanted.contains(&it.key.as_str())) {
            *slot = None;
        }
    }
    crate::quests::sort_log(&mut c);
    c.bag.resize(BAG_SIZE, None);
    c.equipment.resize(Slot::ALL.len(), None);
    // (the twelve places and three bars: a save from before them keeps its bar as the first)
    c.ensure_bars();
    Some(c)
}

/// Version 10.0.0 was built without the stables of 9.10 and wrote its saves without the steeds bought there (`mounts`,
/// `mount`). A save it wrote has `paragon` but no `mounts`: the steeds are taken from the save before it, if that one
/// still has them, and otherwise the Jungdrache comes back to a hero of its level (the steed that was missed).
fn restore_stable(c: &mut Character, p: &std::path::Path) {
    let keys = |p: &std::path::Path| -> Option<serde_json::Map<String, serde_json::Value>> {
        match serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(p).ok()?).ok()? {
            serde_json::Value::Object(m) => Some(m),
            _ => None,
        }
    };
    let Some(now) = keys(p) else { return };
    if now.contains_key("mounts") || !now.contains_key("paragon") || !c.has_mount {
        return;
    }
    if let Some(before) = keys(&p.with_extension("bak")) {
        if let Some(serde_json::Value::Array(v)) = before.get("mounts") {
            c.mounts = v.iter().filter_map(|x| x.as_str().map(String::from)).collect();
            if let Some(serde_json::Value::String(m)) = before.get("mount") {
                c.mount = m.clone();
            }
        }
    }
    if c.mounts.is_empty() && c.level >= crate::data::mounts::def("glutdrache").level {
        c.mounts.push("glutdrache".into());
        c.mount = "glutdrache".into();
    }
    if !c.mounts.is_empty() {
        bevy::log::info!("stable restored for {}: {:?}", c.name, c.mounts);
    }
}

#[cfg(test)]
mod stable_tests {
    use super::*;

    #[test]
    fn stable_lost_by_10_0_0_comes_back() {
        let dir = std::env::temp_dir().join(format!("ew_stable_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("slot.json");
        let mut c = Character::default();
        c.has_mount = true;
        c.level = 50;
        // (as 10.0.0 wrote it: no steeds)
        let mut v = serde_json::to_value(&c).unwrap();
        v.as_object_mut().unwrap().remove("mounts");
        v.as_object_mut().unwrap().remove("mount");
        std::fs::write(&p, v.to_string()).unwrap();
        let mut back = c.clone();
        restore_stable(&mut back, &p);
        assert_eq!(back.mount, "glutdrache");
        // (the save before it still had them: those)
        let mut old = c.clone();
        old.mounts = vec!["reifwolf".into(), "glutdrache".into()];
        old.mount = "reifwolf".into();
        std::fs::write(p.with_extension("bak"), serde_json::to_string(&old).unwrap()).unwrap();
        let mut back = c.clone();
        restore_stable(&mut back, &p);
        assert_eq!(back.mounts.len(), 2);
        assert_eq!(back.mount, "reifwolf");
        // (a save that knows its steeds is left as it is)
        std::fs::write(&p, serde_json::to_string(&c).unwrap()).unwrap();
        let mut same = c.clone();
        restore_stable(&mut same, &p);
        assert!(same.mounts.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Delete a hero: the save is kept aside as `<slot>.deleted` (the last one deleted from each slot), not destroyed.
pub fn delete_character(slot: usize) {
    let p = slot_path(slot);
    let _ = std::fs::rename(&p, p.with_extension("deleted"));
    let _ = std::fs::remove_file(p.with_extension("bak"));
}

fn summary(c: &Character) -> SlotSummary {
    SlotSummary { slot: c.slot, name: c.name.clone(), class: c.class, level: c.level, zone: crate::world::zone_name_at(c.pos[0], c.pos[2]).to_string(), playtime: c.playtime }
}

pub fn list_slots() -> Vec<Option<SlotSummary>> {
    (0..SAVE_SLOTS).map(|i| load_character(i).map(|c| summary(&c))).collect()
}

/// Both heroes of a game for two (the first player's, the second's); none unless both are there.
/// A power for each legendary piece without one, drawn from its name and level (so it is the same every time).
pub fn give_powers(c: &mut Character) {
    use crate::data::powers::Power;
    let mut fix = |it: &mut crate::data::items::Item| {
        if it.rarity == crate::data::Rarity::Legendary && it.glut.is_none() && matches!(it.kind, crate::data::items::ItemKind::Equip(_)) {
            let h = it.name.bytes().fold(it.ilvl as u64 ^ 0x9E37, |h, b| h.wrapping_mul(31).wrapping_add(b as u64));
            it.glut = Some(Power::ALL[(h % Power::ALL.len() as u64) as usize]);
        }
    };
    c.equipment.iter_mut().flatten().for_each(&mut fix);
    c.bag.iter_mut().flatten().for_each(&mut fix);
    c.stash.iter_mut().for_each(&mut fix);
}

pub fn load_coop(i: usize) -> Option<(Character, Character)> {
    Some((load_character(COOP_A + i)?, load_character(COOP_B + i)?))
}

/// The games for two: the first player's hero and the second's.
pub fn list_coop_slots() -> Vec<Option<(SlotSummary, SlotSummary)>> {
    (0..COOP_SLOTS).map(|i| load_coop(i).map(|(a, b)| (summary(&a), summary(&b)))).collect()
}

/// Delete a game for two (both heroes, each kept aside as with one alone).
pub fn delete_coop(i: usize) {
    delete_character(COOP_A + i);
    delete_character(COOP_B + i);
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Legendary pieces from before the Glutkräfte get one on loading, always the same; a save of 1.5 without runes or
    /// bounties still reads.
    #[test]
    fn old_legendaries_are_given_a_power_and_old_saves_read() {
        let mut rng = crate::util::Rng::new(7);
        let mut it = crate::data::items::generate_equipment(30, crate::data::Rarity::Legendary, crate::data::items::Slot::Chest, crate::data::Class::Warrior, &mut rng);
        it.glut = None;
        let mut c = Character::default();
        c.bag[0] = Some(it.clone());
        c.stash.push(it);
        give_powers(&mut c);
        let a = c.bag[0].as_ref().and_then(|i| i.glut);
        assert!(a.is_some());
        assert_eq!(a, c.stash[0].glut);
        let mut json: serde_json::Value = serde_json::to_value(&c).unwrap();
        json.as_object_mut().unwrap().remove("runes");
        json.as_object_mut().unwrap().remove("bounties");
        let back: Character = serde_json::from_value(json).unwrap();
        assert!(back.runes.is_empty() && back.bounties.day == 0);
    }

    /// The heroes of a game for two have their own files, apart from the single slots and from each other.
    #[test]
    fn coop_slots_are_their_own_files() {
        assert_eq!(coop_of(1), None);
        assert_eq!(coop_of(COOP_A), Some((0, false)));
        assert_eq!(coop_of(COOP_B + 2), Some((2, true)));
        assert_eq!(coop_of(COOP_A + COOP_SLOTS), None);
        let mut names: Vec<_> = (0..SAVE_SLOTS).chain((0..COOP_SLOTS).flat_map(|i| [COOP_A + i, COOP_B + i])).map(slot_path).collect();
        assert!(names[SAVE_SLOTS].ends_with("coop_0_a.json"));
        assert!(names[SAVE_SLOTS + 1].ends_with("coop_0_b.json"));
        let n = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), n);
    }

    /// A save from before Emberdawn's skill tree (3.2) loads with Emberwake's talents, way and ascent gone and its
    /// points spent anew in the skill tree: every skill on its bar known, no point left.
    #[test]
    fn places_found_before_the_new_names_stay_found() {
        let mut c = Character::new(0, "Alt".into(), Class::Warrior);
        c.version = 4;
        c.landmarks = vec!["Herdmoor".into(), "Die Hohle Gruft".into(), "Spiegelsee".into()];
        upgrade_world_names(&mut c);
        assert_eq!(c.version, 5);
        for l in &c.landmarks {
            assert!(crate::world::layout::LANDMARKS.iter().any(|m| m.name == l), "{l} is no place any more");
        }
    }

    /// Places called after a hall or its master (found under 4.0) are still found under the names of 5.0.
    #[test]
    fn places_named_after_halls_stay_found() {
        let mut c = Character::new(0, "Alt".into(), Class::Warrior);
        c.version = 5;
        c.landmarks = vec![["Schleier", "turm"].concat(), ["Seelen", "brunnen"].concat(), ["Dämmer", "turm"].concat(), "Kohlstatt".into()];
        upgrade_hall_names(&mut c);
        assert_eq!(c.version, 6);
        for l in &c.landmarks {
            assert!(crate::world::layout::LANDMARKS.iter().any(|m| m.name == l), "{l} is no place any more");
        }
    }

    /// Places called after a foe (found under 5.0) are still found under the names of 5.1.
    #[test]
    fn places_named_after_foes_stay_found() {
        let mut c = Character::new(0, "Alt".into(), Class::Warrior);
        c.version = 6;
        c.landmarks = vec![["Grubbel", "s Pfuhl"].concat(), ["Altgrimm", "s Höhle"].concat(), "Kohlstatt".into()];
        upgrade_foe_names(&mut c);
        assert_eq!(c.version, 7);
        for l in &c.landmarks {
            assert!(crate::world::layout::LANDMARKS.iter().any(|m| m.name == l), "{l} is no place any more");
        }
    }

    #[test]
    fn saves_from_before_the_skill_tree_are_given_one() {
        let mut old = serde_json::to_value(Character::new(0, "Alt".into(), Class::Mage)).unwrap();
        let m = old.as_object_mut().unwrap();
        m.insert("version".into(), serde_json::json!(3));
        m.insert("level".into(), serde_json::json!(24));
        m.insert("talents".into(), serde_json::json!({ "m_fire": 5, "m_ignite": 1 }));
        m.insert("spec".into(), serde_json::json!("Timeweaver"));
        let mut c: Character = serde_json::from_value(old).expect("an old save loads");
        upgrade_to_skill_tree(&mut c);
        assert_eq!(c.version, 4);
        assert_eq!(c.spec, None);
        assert_eq!(c.talent_rank("m_fire"), 0);
        assert_eq!(c.skill_points_left(), 0);
        assert!(c.slots().iter().flatten().count() >= 5);
        assert!(c.slots().iter().flatten().all(|a| c.knows(*a)));
    }

    /// A way left and gone back to has its talents as they were learned; the other way's are not mixed in.
    #[test]
    fn a_way_gone_back_to_keeps_its_talents() {
        use crate::data::specs::Spec;
        let mut c = Character::new(0, "Probe".into(), Class::Mage);
        c.level = 40;
        c.choose_spec(Spec::Timeweaver);
        let first: Vec<&str> = crate::data::specs::spec_talents(Spec::Timeweaver).map(|t| t.id).take(2).collect();
        for id in &first {
            c.talents.insert((*id).into(), 1);
        }
        c.choose_spec(Spec::Starsmith);
        assert_eq!(c.spec_points_spent(), 0, "a new way starts empty");
        let other = crate::data::specs::spec_talents(Spec::Starsmith).next().unwrap().id;
        c.talents.insert(other.into(), 1);
        c.choose_spec(Spec::Timeweaver);
        for id in &first {
            assert_eq!(c.talent_rank(id), 1, "{id} is given back");
        }
        assert_eq!(c.talent_rank(other), 0, "the other way's talent is put away");
        c.choose_spec(Spec::Starsmith);
        assert_eq!(c.talent_rank(other), 1, "and comes back with its way");
        // (and an old save, without the field, loads)
        let mut v = serde_json::to_value(&c).unwrap();
        v.as_object_mut().unwrap().remove("spec_kept");
        let back: Character = serde_json::from_value(v).unwrap();
        assert!(back.spec_kept.is_empty());
    }

    /// A save from before the specialisations loads: no way taken, its class talents kept, nothing to spend yet; and
    /// one with a way round-trips with its own tree's talents.
    #[test]
    #[ignore = "Emberdawn 3.2: Klassentalente und Spezialisierungen sind nicht mehr im Spiel; ersetzt durch saves_from_before_the_skill_tree_are_given_one"]
    fn old_saves_load_and_specs_round_trip() {
        let mut old = serde_json::to_value(Character::new(0, "Alt".into(), Class::Mage)).unwrap();
        let m = old.as_object_mut().unwrap();
        m.remove("spec");
        m.insert("level".into(), serde_json::json!(34));
        m.insert("talents".into(), serde_json::json!({ "m_fire": 5, "m_ignite": 1 }));
        let c: Character = serde_json::from_value(old).expect("an old save loads");
        assert_eq!(c.spec, None);
        assert_eq!(c.talent_points_spent(), 6);
        assert_eq!(c.spec_points_spent(), 0);
        assert!(c.spec_ready());
        assert_eq!(c.spec_points_left(), 0, "nothing to spend before a way is taken");

        let mut c = c;
        c.choose_spec(crate::data::specs::Spec::Timeweaver);
        assert_eq!(c.spec_points(), 5);
        c.talents.insert("zw_leap".into(), 1);
        c.talents.insert("zw_haste".into(), 3);
        assert_eq!(c.spec_points_left(), 1);
        assert_eq!(c.talent_points_spent(), 6, "the class trees count apart");
        assert!(c.knows(Ab::TimeLeap));
        assert!(!c.knows(Ab::Stasis));
        let back: Character = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back.spec, Some(crate::data::specs::Spec::Timeweaver));
        assert_eq!(back.talent_rank("zw_haste"), 3);
        // (changing the way gives its points back and keeps the class trees)
        let mut c = back;
        c.set_slot(7, Some(Ab::TimeLeap));
        c.set_slot_of(2, 10, Some(Ab::TimeLeap));
        c.choose_spec(crate::data::specs::Spec::Starsmith);
        assert_eq!(c.spec_points_spent(), 0);
        assert_eq!(c.talent_points_spent(), 6);
        assert!(!c.knows(Ab::TimeLeap));
        assert_eq!(c.bar[7], None, "the old way's ability leaves the bar");
        assert_eq!(c.slot(7), None);
        assert_eq!(c.slots_of(2)[10], None, "and every other bar");
    }

    /// A save from before the twelve places and the three bars: its eight places become the first eight of the first
    /// bar (of its own class, not the warrior's a missing field would bring), the rest are empty; what is put in a
    /// place goes into `bar` too, so that the save still reads as before; the three bars are kept.
    #[test]
    fn old_bars_become_the_first_of_three() {
        let mut old = Character::new(0, "Alt".into(), Class::Mage);
        old.bar = [Some(Ab::Fireball), None, Some(Ab::Frostbolt), None, None, None, None, Some(Ab::Blink)];
        let mut json: serde_json::Value = serde_json::to_value(&old).unwrap();
        let map = json.as_object_mut().unwrap();
        map.remove("bar_sets");
        map.remove("bar_set");
        let mut c: Character = serde_json::from_value(json).unwrap();
        assert!(c.bar_sets.is_empty(), "a missing field is no bar of another class");
        c.ensure_bars();
        assert_eq!(c.bar_sets.len(), BAR_SETS);
        assert_eq!(c.bar_set, 0);
        let first = c.slots();
        assert_eq!(&first[..8], &old.bar[..]);
        assert!(first[8..].iter().all(|s| s.is_none()));
        assert!(c.slots_of(1).iter().chain(c.slots_of(2).iter()).all(|s| s.is_none()));
        // (a twelfth place, another bar, and back)
        c.set_slot(11, Some(Ab::ArcaneMissiles));
        c.set_slot(0, Some(Ab::FireBlast));
        assert_eq!(c.bar[0], Some(Ab::FireBlast), "the old field follows");
        c.switch_bar(1);
        assert_eq!(c.bar, [None; 8]);
        assert!(c.place_on_bar(Ab::Fireball));
        assert_eq!(c.slot(0), Some(Ab::Fireball));
        c.next_bar();
        c.next_bar();
        assert_eq!(c.bar_set, 0);
        assert_eq!(c.slot(11), Some(Ab::ArcaneMissiles));
        let back: Character = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back.bar_sets, c.bar_sets);
        assert_eq!(back.bar, c.bar);
        // (a save whose index is out of reach comes back to a bar there is)
        let mut odd = back.clone();
        odd.bar_set = 7;
        odd.ensure_bars();
        assert_eq!(odd.bar_set, BAR_SETS - 1);
    }
}
