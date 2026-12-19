//! The tabbed game menu (Start button): character, bags, spellbook, talents, quests, map, options.

use super::theme::*;
use super::*;
use crate::audio::Sfx;
use crate::combat::abilities::{tooltip, Caster};
use crate::combat::{Player, PlayerTwo, Stats, Unit};
use crate::data::abilities::{class_abilities, def, in_spellbook, Ab, BAR_SETS, BAR_SLOTS};
use crate::data::items::Slot;
use crate::data::quests::{self as qdata, Obj, Reward};
use crate::data::talents::{self, row_requirement};
use crate::input::{Btn, Controls, Nav};
use crate::progression::{PendingTravel, SaveNow};
use crate::settings::Settings;
use crate::states::PlayState;
use crate::world::layout::*;
use crate::world::MapImage;
use bevy::ui::UiGlobalTransform;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Character,
    Bags,
    Spells,
    Talents,
    Quests,
    Craft,
    /// the steeds in the stable: which one comes when called
    Mounts,
    Map,
    Options,
}

const TABS: [Tab; 9] = [Tab::Character, Tab::Bags, Tab::Spells, Tab::Talents, Tab::Quests, Tab::Craft, Tab::Mounts, Tab::Map, Tab::Options];
/// The second player's menu in a game for two: their hero's pages, without the first player's quests, craft and
/// options (saving, leaving the game).
const P2_TABS: [Tab; 5] = [Tab::Character, Tab::Bags, Tab::Spells, Tab::Talents, Tab::Map];

/// The tabs shown: the second player's when they have the menu open.
fn tabs(second: bool) -> &'static [Tab] {
    if second {
        &P2_TABS
    } else {
        &TABS
    }
}

impl Tab {
    fn name(self) -> &'static str {
        match self {
            Tab::Character => "Charakter",
            Tab::Bags => "Taschen",
            Tab::Spells => "Leiste",
            Tab::Talents => "Fertigkeiten",
            Tab::Quests => "Quests",
            Tab::Craft => "Handwerk",
            Tab::Mounts => "Reittiere",
            Tab::Map => "Karte",
            Tab::Options => "Optionen",
        }
    }
    fn glyph(self) -> crate::data::abilities::Glyph {
        use crate::data::abilities::Glyph;
        match self {
            Tab::Character => Glyph::Helm,
            Tab::Bags => Glyph::Bag,
            Tab::Spells => Glyph::Book,
            Tab::Talents => Glyph::Burst,
            Tab::Quests => Glyph::Scroll,
            Tab::Craft => Glyph::Potion,
            Tab::Mounts => Glyph::Paw,
            Tab::Map => Glyph::Star,
            Tab::Options => Glyph::Rune,
        }
    }
}

#[derive(Resource)]
pub struct MenuState {
    pub tab: Tab,
    pub cursor: [usize; 9],
    pub assign: Option<Ab>,
    pub assign_slot: usize,
    pub confirm: Option<(Tab, usize, f32)>,
    pub dirty: bool,
    pub message: Option<(String, f32)>,
    /// the entry last tapped (a second tap on it uses it)
    pub tapped: Option<(Tab, usize)>,
    /// how far each tab's two scrolling columns are scrolled (logical pixels)
    pub scroll: [[f32; 2]; 9],
    /// the cursor moved: scroll its entry into view on the next redraw
    pub follow: bool,
    /// the world map's middle (world metres) and zoom (1 = the whole land fits the height)
    pub map_center: Vec2,
    pub map_zoom: f32,
    /// centre the map on the hero when it is next drawn
    pub map_reset: bool,
    pub map_legend: bool,
    /// the talents page shows the specialisation's tree (X switches), and where its cursor is
    pub spec_view: bool,
    pub spec_cursor: usize,
    /// …and, from level 40, the ascent's tree instead (X goes on to it from the specialisation's)
    pub asc_view: bool,
    /// one of the three bars tapped on the spellbook page: shown and used from now on
    pub want_bar: Option<usize>,
}

impl Default for MenuState {
    fn default() -> Self {
        Self {
            tab: Tab::Character,
            cursor: [0; 9],
            assign: None,
            assign_slot: 0,
            confirm: None,
            dirty: true,
            message: None,
            tapped: None,
            scroll: [[0.0; 2]; 9],
            follow: true,
            map_center: Vec2::ZERO,
            map_zoom: 2.4,
            map_reset: true,
            map_legend: true,
            spec_view: false,
            spec_cursor: 0,
            asc_view: false,
            want_bar: None,
        }
    }
}

/// The spellbook's abilities: the class's, and of the specialisations' only those of the way taken.
///
/// Emberdawn 3.2: the skills of the class's skill tree, in its order (the learned ones can be laid on the bar).
fn spellbook(c: &Character) -> Vec<&'static crate::data::abilities::AbilityDef> {
    let _ = class_abilities;
    crate::data::skilltree::skills(c.class).iter().map(|k| def(k.ab)).filter(|d| in_spellbook(d.id)).collect()
}

/// The tree of the way taken (`asc`: of the ascent taken), in the order of its places (none before one is taken).
fn spec_tree(c: &Character, asc: bool) -> Vec<&'static talents::TalentDef> {
    let mut v: Vec<&talents::TalentDef> = if asc {
        c.ascent.map(|s| crate::data::ascents::asc_talents(s).collect()).unwrap_or_default()
    } else {
        c.spec.map(|s| crate::data::specs::spec_talents(s).collect()).unwrap_or_default()
    };
    v.sort_by_key(|t| (t.row, t.col));
    v
}

impl MenuState {
    /// Open this tab (the map opens on the hero).
    pub fn open(&mut self, tab: Tab) {
        if tab == Tab::Map {
            self.map_reset = true;
        }
        self.tab = tab;
        self.assign = None;
        self.confirm = None;
        self.follow = true;
        self.dirty = true;
    }
}

#[derive(Component)]
struct MenuRoot;

/// Open the quest log at this quest (from the phone's quest tracker).
pub fn open_quest_log(ms: &mut MenuState, c: &Character, q: crate::data::quests::Q) {
    ms.open(Tab::Quests);
    if let Some(i) = c.quests.iter().position(|a| a.id == q) {
        ms.cursor[tab_index(Tab::Quests)] = i;
    }
}

fn tab_index(t: Tab) -> usize {
    TABS.iter().position(|x| *x == t).unwrap()
}

/// Open menus from the world.
fn open_menu(
    mut controls: ResMut<Controls>,
    state: Res<State<PlayState>>,
    mut next: ResMut<NextState<PlayState>>,
    mut ms: ResMut<MenuState>,
    mut sfx: MessageWriter<Sfx>,
) {
    if *state.get() != PlayState::World {
        return;
    }
    if controls.take(Btn::Start) || controls.system_back {
        controls.system_back = false;
        ms.open(Tab::Character);
        next.set(PlayState::Menu);
        sfx.write(Sfx::ui("ui_open"));
    } else if controls.take(Btn::Select) {
        ms.open(Tab::Map);
        next.set(PlayState::Menu);
        sfx.write(Sfx::ui("ui_open"));
    }
}

#[allow(clippy::too_many_arguments)]
fn menu_input(
    mut controls: ResMut<Controls>,
    mut ms: ResMut<MenuState>,
    mut next: ResMut<NextState<PlayState>>,
    mut character: ResMut<Character>,
    mut settings: ResMut<Settings>,
    mut sfx: MessageWriter<Sfx>,
    mut player: Query<(&mut Unit, &mut crate::combat::Auras, &Transform, &crate::player::Mover, Has<PlayerTwo>), Or<(With<Player>, With<PlayerTwo>)>>,
    mut potion_cd: ResMut<crate::loot::PotionCooldown>,
    mut save: MessageWriter<SaveNow>,
    mut look: MessageWriter<crate::player::RefreshPlayerLook>,
    mut app_next: ResMut<NextState<crate::states::AppState>>,
    mut travel: ResMut<PendingTravel>,
    time: Res<Time<Real>>,
    coop: Res<crate::coop::Coop>,
    mut partner: Option<ResMut<crate::save::Partner>>,
) {
    // (the second player's menu, in a game for two: their hero, their controller; see `partner`)
    let second = coop.p2_menu && partner.is_some();
    // (the hero is only marked changed when something was done to it: otherwise the menu would be built anew every
    // frame)
    // (`other`: the second player's hero while the first player has the menu, saved with theirs on leaving)
    let (c, mut other): (&mut Character, Option<&mut Character>) = match partner.as_mut() {
        Some(p) if second => (&mut p.bypass_change_detection().0, None),
        Some(p) => (character.bypass_change_detection(), Some(&mut p.bypass_change_detection().0)),
        None => (character.bypass_change_detection(), None),
    };
    if let Some((_, _, t)) = ms.confirm.as_mut() {
        *t -= time.delta_secs();
        if *t <= 0.0 {
            ms.confirm = None;
            ms.dirty = true;
        }
    }
    if let Some((_, t)) = ms.message.as_mut() {
        *t -= time.delta_secs();
        if *t <= 0.0 {
            ms.message = None;
            ms.dirty = true;
        }
    }
    // (a bar of the three tapped on the spellbook page)
    if let Some(k) = ms.want_bar.take() {
        c.switch_bar(k);
        ms.dirty = true;
        sfx.write(Sfx::ui("ui_move"));
        mark_changed(second, &mut character, partner.as_mut());
        return;
    }
    // assignment mode in the spellbook: press the actual button combo
    if let Some(ab) = ms.assign {
        let lt = controls.pressed(Btn::LT);
        let rb = controls.pressed(Btn::RB);
        let mut slot = None;
        for (i, b) in [Btn::RT, Btn::X, Btn::Y, Btn::B].iter().enumerate() {
            if controls.take(*b) {
                slot = Some(i + if rb { 8 } else if lt { 4 } else { 0 });
            }
        }
        if rb {
            // (RB held picks the third cluster: it does not page the menu meanwhile)
            controls.take(Btn::RB);
        }
        if let Some(k) = controls.key_slot {
            slot = Some(k);
        }
        if let Some(nav) = controls.take_nav() {
            match nav {
                Nav::Left => ms.assign_slot = (ms.assign_slot + BAR_SLOTS - 1) % BAR_SLOTS,
                Nav::Right => ms.assign_slot = (ms.assign_slot + 1) % BAR_SLOTS,
                // (up and down: the bar of the three to lay it on)
                Nav::Up => c.switch_bar((c.bar_set + BAR_SETS - 1) % BAR_SETS),
                Nav::Down => c.next_bar(),
                #[allow(unreachable_patterns)]
                _ => {}
            }
            ms.dirty = true;
            sfx.write(Sfx::ui("ui_move"));
        }
        if controls.take(Btn::A) {
            slot = Some(ms.assign_slot);
        }
        if controls.system_back {
            controls.system_back = false;
            ms.assign = None;
            ms.dirty = true;
            return;
        }
        if let Some(s) = slot {
            // swap if the ability is already on the bar
            if let Some(old) = c.slots().iter().position(|x| *x == Some(ab)) {
                let there = c.slot(s);
                c.set_slot(old, there);
            }
            c.set_slot(s, Some(ab));
            ms.assign = None;
            ms.dirty = true;
            sfx.write(Sfx::ui("equip"));
            mark_changed(second, &mut character, partner.as_mut());
        }
        return;
    }
    if controls.take(Btn::B) || controls.take(Btn::Start) || controls.system_back {
        controls.system_back = false;
        next.set(PlayState::World);
        sfx.write(Sfx::ui("ui_close"));
        return;
    }
    let ti = tab_index(ms.tab);
    let shown = tabs(second);
    if !shown.contains(&ms.tab) {
        ms.open(shown[0]);
        return;
    }
    let si = shown.iter().position(|t| *t == ms.tab).unwrap_or(0);
    if controls.take(Btn::RB) {
        ms.open(shown[(si + 1) % shown.len()]);
        sfx.write(Sfx::ui("ui_tab"));
        return;
    }
    if controls.take(Btn::LB) {
        ms.open(shown[(si + shown.len() - 1) % shown.len()]);
        sfx.write(Sfx::ui("ui_tab"));
        return;
    }
    if ms.tab == Tab::Map {
        let hero = player.iter().find(|p| p.4 == second).map(|p| p.2.translation);
        map_input(&mut controls, &mut ms, hero, time.delta_secs());
        // (Emberdawn: every town once reached is a waypoint; A travels to the one in the middle of the map)
        if controls.take(Btn::A) {
            let reach = crate::world::layout::WORLD_HALF * 0.25 / ms.map_zoom.max(0.5);
            let pick = crate::world::layout::HUBS
                .iter()
                .filter(|h| c.hubs.contains(&h.id))
                .map(|h| (h, h.pos.distance(ms.map_center)))
                .filter(|(_, d)| *d < reach.max(40.0))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(h, _)| h);
            let fighting = player.iter().any(|p| p.0.in_combat());
            match pick {
                _ if second => ms.message = Some(("Reisen kann nur Spieler 1 – Ihr reist mit.".into(), 2.5)),
                None => ms.message = Some(("Schiebt eine bekannte Stadt in die Kartenmitte, dann A: Reisen.".into(), 3.0)),
                Some(_) if fighting => ms.message = Some(("Im Kampf nicht möglich.".into(), 2.0)),
                Some(h) => {
                    travel.0 = Some((Vec3::new(h.pos.x + 3.0, 0.0, h.pos.y + 3.0), 0.0, "hearth"));
                    ms.message = Some((format!("Reise nach {}", h.name), 2.0));
                    next.set(PlayState::World);
                }
            }
            ms.dirty = true;
        }
        return;
    }
    let nav = controls.take_nav();
    let a = controls.take(Btn::A);
    let x = controls.take(Btn::X);
    let y = controls.take(Btn::Y);
    let cur = ms.cursor[ti];
    let moved = |ms: &mut MenuState, n: usize| {
        ms.cursor[ti] = n;
        ms.follow = true;
        ms.dirty = true;
    };
    match ms.tab {
        Tab::Character => {
            let n = Slot::ALL.len();
            if let Some(nv) = nav {
                let col = cur / 6;
                let row = cur % 6;
                let nc = match nv {
                    Nav::Up => if row > 0 { cur - 1 } else { cur },
                    Nav::Down => if row < 5 && cur + 1 < n { cur + 1 } else { cur },
                    Nav::Left => if col == 1 { cur - 6 } else { cur },
                    Nav::Right => if col == 0 && cur + 6 < n { cur + 6 } else { cur },
                };
                if nc != cur {
                    moved(&mut ms, nc);
                    sfx.write(Sfx::ui("ui_move"));
                }
            }
            if x {
                match unequip(c, Slot::ALL[cur]) {
                    Ok(()) => {
                        sfx.write(Sfx::ui("equip"));
                        // (the second player's figure follows their gear by itself: see `partner`)
                        if !second {
                            look.write(crate::player::RefreshPlayerLook);
                        }
                    }
                    Err(e) => ms.message = Some((e, 2.0)),
                }
                ms.dirty = true;
            }
            if y && second {
                // (the journey home is the first player's: the second goes along)
                ms.message = Some(("Den Heimstein nutzt Spieler 1 – Ihr reist mit.".into(), 2.5));
                ms.dirty = true;
                sfx.write(Sfx::ui("ui_error"));
            } else if y {
                // hearthstone
                let h = hub(c.hearth);
                // (either hero: with two of them there is no single one to ask)
                if let Some((u, ..)) = player.iter().find(|p| p.0.in_combat()) {
                    if u.in_combat() {
                        ms.message = Some(("Im Kampf nicht möglich.".into(), 2.0));
                        ms.dirty = true;
                        return;
                    }
                }
                travel.0 = Some((Vec3::new(h.pos.x + 3.0, 0.0, h.pos.y + 3.0), 0.0, "hearth"));
                next.set(PlayState::World);
            }
        }
        Tab::Bags => {
            let cols = 6;
            if let Some(nv) = nav {
                let nc = match nv {
                    Nav::Up => cur.saturating_sub(cols),
                    Nav::Down => (cur + cols).min(c.bag.len() - 1),
                    Nav::Left => if cur % cols > 0 { cur - 1 } else { cur },
                    Nav::Right => if cur % cols < cols - 1 { (cur + 1).min(c.bag.len() - 1) } else { cur },
                };
                if nc != cur {
                    moved(&mut ms, nc);
                    sfx.write(Sfx::ui("ui_move"));
                }
            }
            if a {
                if let Some(it) = c.bag[cur].clone() {
                    match it.kind {
                        crate::data::items::ItemKind::Equip(_) => match equip_from_bag(c, cur) {
                            Ok(_) => {
                                sfx.write(Sfx::ui("equip"));
                                if !second {
                                    look.write(crate::player::RefreshPlayerLook);
                                }
                            }
                            Err(e) => {
                                ms.message = Some((e, 2.0));
                                sfx.write(Sfx::ui("ui_error"));
                            }
                        },
                        crate::data::items::ItemKind::Use(_) => {
                            if let Some((mut u, mut au, ..)) = player.iter_mut().find(|p| p.4 == second) {
                                match crate::loot::use_item(c, cur, &mut u, &mut au, &mut potion_cd.0) {
                                    Ok(n) => {
                                        ms.message = Some((format!("{n} benutzt."), 1.5));
                                        sfx.write(Sfx::ui("potion"));
                                    }
                                    Err(e) => ms.message = Some((e, 2.0)),
                                }
                            }
                        }
                        _ => {}
                    }
                    ms.dirty = true;
                }
            }
            if x && c.bag[cur].is_some() {
                let is_quest = c.bag[cur].as_ref().is_some_and(|i| i.kind == crate::data::items::ItemKind::Quest);
                if is_quest {
                    ms.message = Some(("Questgegenstände können nicht zerstört werden.".into(), 2.0));
                } else if ms.confirm.is_some_and(|(t, i, _)| t == Tab::Bags && i == cur) {
                    c.bag[cur] = None;
                    ms.confirm = None;
                    sfx.write(Sfx::ui("ui_back"));
                } else {
                    ms.confirm = Some((Tab::Bags, cur, 2.5));
                }
                ms.dirty = true;
            }
            if y {
                // sort: equipment by rarity, then consumables, quest, junk
                let mut items: Vec<_> = c.bag.iter().flatten().cloned().collect();
                items.sort_by_key(|i| {
                    let k = match i.kind {
                        crate::data::items::ItemKind::Equip(_) => 0,
                        crate::data::items::ItemKind::Use(_) => 1,
                        crate::data::items::ItemKind::Quest => 2,
                        crate::data::items::ItemKind::Junk => 3,
                    };
                    (k, std::cmp::Reverse(i.rarity), std::cmp::Reverse(i.ilvl))
                });
                let n = c.bag.len();
                c.bag = items.into_iter().map(Some).collect();
                c.bag.resize(n, None);
                ms.dirty = true;
                sfx.write(Sfx::ui("ui_tab"));
            }
        }
        Tab::Spells => {
            let list: Vec<Ab> = spellbook(c).iter().map(|d| d.id).collect();
            // (the place may be one of another hero's longer book: a specialisation adds three)
            let cur = cur.min(list.len().saturating_sub(1));
            if list.is_empty() {
                return;
            }
            if let Some(nv) = nav {
                let nc = match nv {
                    Nav::Up => cur.saturating_sub(1),
                    Nav::Down => (cur + 1).min(list.len() - 1),
                    _ => cur,
                };
                if nc != cur {
                    moved(&mut ms, nc);
                    sfx.write(Sfx::ui("ui_move"));
                }
            }
            // (Emberdawn 2.0: X turns the rune on a skill with a cooldown: none, then each one open, then none)
            if x {
                let ab = list[cur];
                if !c.knows(ab) || def(ab).cooldown <= 0.0 {
                    ms.message = Some(("Runen lassen sich nur auf erlernte Fertigkeiten mit Abklingzeit legen.".into(), 2.0));
                    sfx.write(Sfx::ui("ui_error"));
                } else if c.level < crate::data::runes::Rune::Ember.level() {
                    ms.message = Some((format!("Runen öffnen sich ab Stufe {}.", crate::data::runes::Rune::Ember.level()), 2.0));
                    sfx.write(Sfx::ui("ui_error"));
                } else {
                    let next = crate::data::runes::Rune::next(c.rune(ab), c.level);
                    c.set_rune(ab, next);
                    sfx.write(Sfx::ui(if next.is_some() { "equip" } else { "ui_tab" }));
                }
                ms.dirty = true;
            }
            if a {
                let ab = list[cur];
                if c.knows(ab) {
                    ms.assign = Some(ab);
                    ms.assign_slot = c.slots().iter().position(|x| *x == Some(ab)).unwrap_or(0);
                    sfx.write(Sfx::ui("ui_confirm"));
                } else {
                    ms.message = Some((match crate::data::skilltree::teaches(ab) {
                        Some(t) => format!("Erst im Fertigkeitsbaum lernen (ab Stufe {}).", crate::data::skilltree::opens_at(t)),
                        None => "Gehört nicht zu Euren Fertigkeiten.".to_string(),
                    }, 2.2));
                    sfx.write(Sfx::ui("ui_error"));
                }
                ms.dirty = true;
            }
        }
        Tab::Talents if ms.spec_view => {
            let asc = ms.asc_view;
            if x {
                // (from the way's tree on to the ascent's, from level 40; from there back to the class's)
                if !asc && c.level >= crate::data::ascents::UNLOCK_LEVEL {
                    ms.asc_view = true;
                    ms.spec_cursor = 0;
                } else {
                    ms.spec_view = false;
                    ms.asc_view = false;
                }
                ms.tapped = None;
                ms.dirty = true;
                sfx.write(Sfx::ui("ui_tab"));
                return;
            }
            let list = spec_tree(c, asc);
            if list.is_empty() {
                if a || y {
                    ms.message = Some((
                        if asc {
                            "Gildenmeisterin Odila in Kohlstatt zeigt Euch die Pfade des Aufstiegs.".to_string()
                        } else if c.level < crate::data::specs::UNLOCK_LEVEL {
                            format!("Ab Stufe {} wählt Ihr einen Weg der Meisterschaft.", crate::data::specs::UNLOCK_LEVEL)
                        } else {
                            "Gildenmeisterin Odila in Kohlstatt lehrt die Wege der Meisterschaft.".to_string()
                        },
                        2.5,
                    ));
                    ms.dirty = true;
                }
                return;
            }
            let cur = ms.spec_cursor.min(list.len() - 1);
            if let Some(nv) = nav {
                let (cx, cy) = (list[cur].col as i32, list[cur].row as i32);
                let (dx, dy) = match nv {
                    Nav::Up => (0, -1),
                    Nav::Down => (0, 1),
                    Nav::Left => (-1, 0),
                    Nav::Right => (1, 0),
                };
                let nc = list
                    .iter()
                    .enumerate()
                    .filter_map(|(i, t)| {
                        let (ox, oy) = (t.col as i32 - cx, t.row as i32 - cy);
                        let along = ox * dx + oy * dy;
                        (along > 0).then(|| (along * 2 + ((ox * dy).abs() + (oy * dx).abs()) * 3, i))
                    })
                    .min()
                    .map(|(_, i)| i)
                    .unwrap_or(cur);
                if nc != cur {
                    ms.spec_cursor = nc;
                    ms.follow = true;
                    ms.dirty = true;
                    sfx.write(Sfx::ui("ui_move"));
                }
            }
            if a {
                let t = list[cur];
                let rank = c.talent_rank(t.id);
                let (spent, left) = if asc { (c.ascent_points_spent(), c.ascent_points_left()) } else { (c.spec_points_spent(), c.spec_points_left()) };
                match crate::data::specs::blocked(t, |id| c.talent_rank(id), spent, left) {
                    Some(m) => {
                        ms.message = Some((m, 2.0));
                        sfx.write(Sfx::ui("ui_error"));
                    }
                    None => {
                        c.talents.insert(t.id.to_string(), rank + 1);
                        sfx.write(Sfx::ui("talent"));
                        if let talents::TalentEffect::Grants(ab) = t.effect {
                            if !c.on_bar(ab) {
                                c.place_on_bar(ab);
                                ms.message = Some((format!("Neue Fertigkeit: {} (Zauberbuch)", crate::data::abilities::def(ab).name), 3.0));
                            }
                        }
                    }
                }
                ms.dirty = true;
            }
            if y {
                ms.message = Some((
                    if asc { "Den Aufstieg wechselt Ihr bei Gildenmeisterin Odila (Kohlstatt); die Punkte werden erstattet." } else { "Den Weg wechselt Ihr bei Gildenmeisterin Odila (Kohlstatt); die Punkte werden erstattet." }.into(),
                    2.5,
                ));
                ms.dirty = true;
            }
        }
        Tab::Talents => {
            // (Emberdawn 3.2: the skill tree – skills in six tiers, the passives beside them, the chosen skill's two
            // enhancements under X and Y)
            use crate::data::skilltree as st;
            let list = tree_list(c);
            let rt = controls.take(Btn::RT);
            let cur = cur.min(list.len() - 1);
            if let Some(nv) = nav {
                let (cx, cy) = tree_pos(list[cur]);
                let (dx, dy) = match nv {
                    Nav::Up => (0, -1),
                    Nav::Down => (0, 1),
                    Nav::Left => (-1, 0),
                    Nav::Right => (1, 0),
                };
                let nc = list
                    .iter()
                    .enumerate()
                    .filter_map(|(i, t)| {
                        let (x, y) = tree_pos(t);
                        let (ox, oy) = (x - cx, y - cy);
                        let along = ox * dx + oy * dy;
                        (along > 0).then(|| (along * 2 + ((ox * dy).abs() + (oy * dx).abs()) * 3, i))
                    })
                    .min()
                    .map(|(_, i)| i)
                    .unwrap_or(cur);
                if nc != cur {
                    moved(&mut ms, nc);
                    sfx.write(Sfx::ui("ui_move"));
                }
            }
            let t = list[cur];
            let learn = |id: &str, ms: &mut MenuState, c: &mut Character, sfx: &mut MessageWriter<Sfx>| {
                let Some(n) = st::node(id) else { return };
                let left = c.skill_points_left();
                match st::blocked(n, |i| c.talent_rank(i), c.level, left) {
                    Some(m) => {
                        ms.message = Some((m, 2.2));
                        sfx.write(Sfx::ui("ui_error"));
                    }
                    None => {
                        let r = c.talent_rank(n.id);
                        c.talents.insert(n.id.to_string(), r + 1);
                        sfx.write(Sfx::ui("talent"));
                        if let talents::TalentEffect::Grants(ab) = n.effect {
                            if r == 0 && !c.on_bar(ab) {
                                c.place_on_bar(ab);
                                ms.message = Some((format!("Gelernt: {} – liegt auf der Leiste", crate::data::abilities::def(ab).name), 3.0));
                            }
                        }
                    }
                }
                ms.dirty = true;
            };
            if a {
                learn(t.id, &mut ms, c, &mut sfx);
            }
            if (x || y) && st::kind(t) == st::Kind::Skill {
                let id = format!("{}:{}", t.id, if x { "a" } else { "b" });
                learn(&id, &mut ms, c, &mut sfx);
            }
            if rt {
                if ms.confirm.is_some_and(|(t, _, _)| t == Tab::Talents) {
                    c.talents.retain(|id, _| st::node(id).is_none());
                    // (the first basic skill stays: something to press)
                    c.talents.insert(format!("ed:{:?}", st::first_skill(c.class)), 1);
                    st::place_learned(c);
                    ms.confirm = None;
                    ms.message = Some(("Fertigkeiten zurückgesetzt – alle Punkte sind wieder frei.".into(), 2.5));
                    sfx.write(Sfx::ui("ui_back"));
                } else {
                    ms.confirm = Some((Tab::Talents, 0, 2.5));
                }
                ms.dirty = true;
            }
        }
        Tab::Quests => {
            let n = c.quests.len();
            if n > 0 {
                if let Some(nv) = nav {
                    let nc = match nv {
                        Nav::Up => cur.saturating_sub(1),
                        Nav::Down => (cur + 1).min(n - 1),
                        _ => cur,
                    };
                    if nc != cur {
                        moved(&mut ms, nc);
                        sfx.write(Sfx::ui("ui_move"));
                    }
                }
                let cur = cur.min(n - 1);
                let q = c.quests[cur].id;
                if x {
                    c.tracked = Some(q);
                    ms.dirty = true;
                    sfx.write(Sfx::ui("ui_confirm"));
                }
                if y {
                    if ms.confirm.is_some_and(|(t, i, _)| t == Tab::Quests && i == cur) {
                        crate::quests::abandon(c, q);
                        ms.confirm = None;
                        ms.cursor[ti] = 0;
                        sfx.write(Sfx::ui("ui_back"));
                    } else {
                        ms.confirm = Some((Tab::Quests, cur, 2.5));
                    }
                    ms.dirty = true;
                }
            }
        }
        Tab::Mounts => {
            use crate::data::mounts::{self, MOUNTS};
            let n = MOUNTS.len();
            if let Some(nv) = nav {
                let nc = match nv {
                    Nav::Up | Nav::Left => cur.saturating_sub(1),
                    Nav::Down | Nav::Right => (cur + 1).min(n - 1),
                };
                if nc != cur {
                    moved(&mut ms, nc);
                    sfx.write(Sfx::ui("ui_move"));
                }
            }
            if a {
                let m = &MOUNTS[cur.min(n - 1)];
                if mounts::owns(c, m) {
                    if mounts::active(c).id != m.id {
                        c.mount = m.id.into();
                        ms.message = Some((format!("{} ist gesattelt und kommt, wenn Ihr ruft.", m.name), 3.0));
                        sfx.write(Sfx::ui("equip"));
                        save.write(SaveNow);
                        mark_changed(second, &mut character, partner.as_mut());
                    } else {
                        ms.message = Some((format!("{} ist schon gesattelt.", m.name), 2.0));
                    }
                } else if !c.has_mount {
                    ms.message = Some(("Euer erstes Reittier gibt Kutscherin Mira in Rußwacht (ab Stufe 10).".into(), 3.0));
                    sfx.write(Sfx::ui("ui_error"));
                } else {
                    ms.message = Some((format!("{} kauft Ihr im Stall eines Kutschers ({}).", m.name, money_str(m.price)), 3.0));
                    sfx.write(Sfx::ui("ui_error"));
                }
                ms.dirty = true;
            }
        }
        Tab::Craft => {
            let recipes = crate::data::crafting::recipes();
            let n = recipes.len();
            if let Some(nv) = nav {
                let nc = match nv {
                    Nav::Up => cur.saturating_sub(1),
                    Nav::Down => (cur + 1).min(n - 1),
                    Nav::Left => cur.saturating_sub(8),
                    Nav::Right => (cur + 8).min(n - 1),
                };
                if nc != cur {
                    moved(&mut ms, nc);
                    sfx.write(Sfx::ui("ui_move"));
                }
            }
            let times = if a { 1 } else if y { 5 } else { 0 };
            if times > 0 {
                let r = &recipes[cur.min(n - 1)];
                let mut rng = crate::util::Rng::new(crate::save::now_secs() ^ (cur as u64) << 20);
                let mut last = Err(String::new());
                for _ in 0..times {
                    match crate::craft::make(c, r, &mut rng) {
                        Ok(m) => last = Ok(m),
                        Err(e) => {
                            if last.is_err() {
                                last = Err(e);
                            }
                            break;
                        }
                    }
                }
                match last {
                    Ok(m) => {
                        ms.message = Some((m, 3.0));
                        sfx.write(Sfx::ui("level_up"));
                        save.write(SaveNow);
                    }
                    Err(e) => {
                        ms.message = Some((e, 2.5));
                        sfx.write(Sfx::ui("ui_error"));
                    }
                }
                ms.dirty = true;
            }
        }
        Tab::Map => {}
        Tab::Options => {
            let rows = 12;
            if let Some(nv) = nav {
                match nv {
                    Nav::Up => moved(&mut ms, cur.saturating_sub(1)),
                    Nav::Down => moved(&mut ms, (cur + 1).min(rows - 1)),
                    Nav::Left | Nav::Right => {
                        let d = if nv == Nav::Right { 1.0 } else { -1.0 };
                        let s = &mut *settings;
                        match cur {
                            0 => s.music_volume = (s.music_volume + d * 0.1).clamp(0.0, 1.0),
                            1 => s.sfx_volume = (s.sfx_volume + d * 0.1).clamp(0.0, 1.0),
                            // (3.1: the camera is fixed: its three rows are gone)
                            2 => s.damage_numbers = !s.damage_numbers,
                            3 => s.auto_attack = !s.auto_attack,
                            4 => s.screen_shake = (s.screen_shake + d * 0.25).clamp(0.0, 1.5),
                            5 => s.ui_scale = (s.ui_scale + d * 0.05).clamp(0.75, 1.5),
                            6 => s.quality = if d > 0.0 { s.quality.next() } else { s.quality.prev() },
                            7 => s.show_fps = !s.show_fps,
                            8 => s.rumble = !s.rumble,
                            9 => s.render_path = (s.render_path + if d > 0.0 { 1 } else { 2 }) % 3,
                            _ => {}
                        }
                        s.save();
                        ms.dirty = true;
                    }
                }
                sfx.write(Sfx::ui("ui_move"));
            }
            if a {
                match cur {
                    10 => {
                        save.write(SaveNow);
                        ms.message = Some(("Spiel gespeichert.".into(), 2.0));
                        ms.dirty = true;
                    }
                    11 => {
                        // save & return to title (in a game for two both heroes)
                        for (u, _, tf, mv, two) in &player {
                            match other.as_deref_mut() {
                                Some(p) if two => crate::progression::sync_from(p, tf, u, mv),
                                _ if !two => crate::progression::sync_from(c, tf, u, mv),
                                _ => {}
                            }
                        }
                        let _ = crate::save::save_character(c);
                        if let Some(p) = other.as_deref() {
                            let _ = crate::save::save_character(p);
                        }
                        app_next.set(crate::states::AppState::Title);
                    }
                    3 => settings.invert_y = !settings.invert_y,
                    4 => settings.camera_auto_follow = !settings.camera_auto_follow,
                    5 => settings.damage_numbers = !settings.damage_numbers,
                    6 => settings.auto_attack = !settings.auto_attack,
                    10 => settings.show_fps = !settings.show_fps,
                    11 => settings.rumble = !settings.rumble,
                    12 => settings.render_path = (settings.render_path + 1) % 3,
                    _ => {}
                }
                settings.save();
                ms.dirty = true;
            }
        }
    }
    if ms.dirty {
        mark_changed(second, &mut character, partner.as_mut());
    }
}

/// The hero the menu works on is marked changed (the first player's, or in their menu the second player's).
fn mark_changed(second: bool, character: &mut ResMut<Character>, partner: Option<&mut ResMut<crate::save::Partner>>) {
    match partner {
        Some(p) if second => p.set_changed(),
        _ => character.set_changed(),
    }
}

/// Height of the menu's title row and of its button row.
const HEADER: f32 = 50.0;
const FOOTER: f32 = 50.0;

/// The menu's measure. On the phone it is laid out small and shown enlarged (about 1.35×), so that everything in it
/// reads and taps well on a small screen; elsewhere it nearly fills the screen. `bw` × `bh` is the room for a tab's
/// page.
#[derive(Clone, Copy)]
pub struct Lay {
    pub w: f32,
    pub h: f32,
    pub scale: f32,
    pub rail: f32,
    pub bw: f32,
    pub bh: f32,
    pub phone: bool,
    scroll: [f32; 2],
    follow: bool,
}

impl Lay {
    fn new(window: &Window, ui_scale: f32, user_scale: f32) -> Self {
        let phone = crate::platform::is_phone();
        // (the tablet is read at arm's length, the screen of a TV or projector from across the room)
        let base = if phone { 500.0 } else { 680.0 };
        let h = (base / user_scale.clamp(0.75, 1.5)).clamp(440.0, 820.0);
        let aspect = (window.width() / window.height().max(1.0)).clamp(1.25, 2.4);
        let w = (h * aspect - 16.0).clamp(h * 1.3, 1240.0);
        let sf = window.scale_factor();
        let avail = window.physical_size().as_vec2() - Vec2::splat(12.0 * sf);
        let size = Vec2::new(w, h) * ui_scale * sf;
        let scale = (avail.x / size.x).min(avail.y / size.y).max(0.1);
        let rail = if phone { 176.0 } else { 196.0 };
        let bw = w - 31.0 - rail - 18.0;
        let bh = h - 31.0 - HEADER - FOOTER - 12.0;
        Lay { w, h, scale, rail, bw, bh, phone, scroll: [0.0; 2], follow: false }
    }
    /// A column that scrolls (with the cursor, or under a finger), keeping its place while the menu is redrawn.
    fn scroll(&self, id: usize, node: Node) -> impl Bundle {
        (
            // (a thin gold edge at the bottom, or the top, while more of the column lies beyond it: a list cut on a
            // row's edge looked complete, see `menu_scroll`)
            Node { overflow: Overflow::scroll_y(), flex_direction: FlexDirection::Column, border: UiRect::vertical(px(2)), ..node },
            BorderColor::all(Color::NONE),
            ScrollPosition(Vec2::new(0.0, self.scroll[id])),
            Scroller(id),
            crate::touch::Draggable,
        )
    }
}

/// One of a tab's scrolling columns (0: the list, 1: the details).
#[derive(Component)]
struct Scroller(usize);

/// The chosen entry of a list: scrolled into view once laid out.
#[derive(Component)]
struct ScrollTarget;

/// Gold, silver and copper as numbers with little coins.
pub fn coins(p: &mut ChildSpawnerCommands, ga: &GameAssets, copper: u64, size: f32) {
    let g = copper / 10_000;
    let s = (copper / 100) % 100;
    let k = copper % 100;
    p.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(5), ..default() }).with_children(|r| {
        let mut part = |n: u64, col: Color, rim: Color| {
            r.spawn(text(ga, format!("{n}"), FontKind::Bold, size, PARCH));
            r.spawn((
                Node { width: px(size * 0.62), height: px(size * 0.62), border_radius: BorderRadius::MAX, border: UiRect::all(px(1.5)), margin: UiRect::right(px(5)), ..default() },
                BackgroundColor(col),
                BorderColor::all(rim),
            ));
        };
        if g > 0 {
            part(g, Color::srgb(1.0, 0.8, 0.25), Color::srgb(0.6, 0.4, 0.05));
        }
        if g > 0 || s > 0 {
            part(s, Color::srgb(0.82, 0.84, 0.9), Color::srgb(0.45, 0.47, 0.55));
        }
        part(k, Color::srgb(0.85, 0.5, 0.28), Color::srgb(0.45, 0.22, 0.1));
    });
}

#[allow(clippy::too_many_arguments)]
fn draw_menu(
    mut commands: Commands,
    mut ms: ResMut<MenuState>,
    character: Res<Character>,
    settings: Res<Settings>,
    ga: Res<GameAssets>,
    mut icons: ResMut<Icons>,
    mut images: ResMut<Assets<Image>>,
    roots: Query<Entity, With<MenuRoot>>,
    controls: Res<Controls>,
    player: Query<(&Stats, &Unit, &Transform, &crate::player::Mover, Has<PlayerTwo>), Or<(With<Player>, With<PlayerTwo>)>>,
    map: Res<MapImage>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    zone: Option<Res<crate::world::CurrentZone>>,
    coop: Res<crate::coop::Coop>,
    partner: Option<Res<crate::save::Partner>>,
) {
    let second = coop.p2_menu && partner.is_some();
    let changed = match &partner {
        Some(p) if second => p.is_changed(),
        _ => character.is_changed(),
    };
    if !ms.dirty && !changed {
        return;
    }
    let Ok(window) = windows.single() else { return };
    ms.dirty = false;
    for r in &roots {
        commands.entity(r).try_despawn();
    }
    let device = controls.device;
    let touch = device == crate::input::Device::Touch || crate::platform::is_phone();
    let c: &Character = match &partner {
        Some(p) if second => &p.0,
        _ => &character,
    };
    let ti = tab_index(ms.tab);
    let cur = ms.cursor[ti];
    let stats = player.iter().find(|p| p.4 == second);
    let mut lay = Lay::new(window, ui_scale.0, settings.ui_scale);
    lay.scroll = ms.scroll[ti];
    lay.follow = std::mem::take(&mut ms.follow);
    // (the map opens on the hero; in a dungeon on the whole land)
    if ms.tab == Tab::Map && ms.map_reset {
        ms.map_reset = false;
        match stats.map(|s| s.2.translation) {
            Some(p) if p.x < 1200.0 => ms.map_center = Vec2::new(p.x, p.z),
            _ => {
                ms.map_center = Vec2::ZERO;
                ms.map_zoom = MAP_ZOOM.0;
            }
        }
    }
    let subtitle = match ms.tab {
        Tab::Character => format!("{}  ·  Stufe {} {}", c.name, c.level, c.class.name()),
        Tab::Bags => format!("{} von {} Plätzen belegt", c.bag.iter().flatten().count(), c.bag.len()),
        Tab::Spells => {
            let all = spellbook(c);
            format!("{} von {} Fertigkeiten erlernt", all.iter().filter(|d| c.knows(d.id)).count(), all.len())
        }
        Tab::Talents if ms.spec_view && ms.asc_view => match c.ascent {
            None => "Pfad des Aufstiegs wählbar: Gildenmeisterin Odila, Kohlstatt".to_string(),
            Some(s) => match c.ascent_points_left() {
                0 => format!("Aufstieg: {}  ·  alle Punkte vergeben", s.name()),
                1 => format!("Aufstieg: {}  ·  1 Punkt zu vergeben", s.name()),
                n => format!("Aufstieg: {}  ·  {n} Punkte zu vergeben", s.name()),
            },
        },
        Tab::Talents if ms.spec_view => match c.spec {
            None if c.level < crate::data::specs::UNLOCK_LEVEL => format!("Spezialisierung ab Stufe {}", crate::data::specs::UNLOCK_LEVEL),
            None => "Spezialisierung wählbar: Gildenmeisterin Odila, Kohlstatt".to_string(),
            Some(s) => match c.spec_points_left() {
                0 => format!("{}  ·  alle Punkte vergeben", s.name()),
                1 => format!("{}  ·  1 Punkt zu vergeben", s.name()),
                n => format!("{}  ·  {n} Punkte zu vergeben", s.name()),
            },
        },
        Tab::Talents => match c.skill_points_left() {
            0 => "Alle Punkte vergeben".to_string(),
            1 => "1 Punkt zu vergeben".to_string(),
            n => format!("{n} Punkte zu vergeben"),
        },
        Tab::Quests => {
            let all = qdata::QUESTS.iter().filter(|q| !q.daily).count();
            let head = format!("{} aktiv  ·  {} von {all} abgeschlossen", c.quests.len(), c.done.len());
            let head = if c.rep > 0 { format!("{head}  ·  Splitterwacht: {}", qdata::rep_rank(c.rep).0) } else { head };
            if c.rep_mark > 0 { format!("{head}  ·  Dämmerwacht: {}", qdata::rep_rank(c.rep_mark).0) } else { head }
        }
        Tab::Craft => format!("Handwerk {} / {}", c.craft, crate::data::crafting::MAX_SKILL),
        Tab::Mounts if !c.has_mount => "Noch kein Reittier".to_string(),
        Tab::Mounts => format!("{} im Stall  ·  gesattelt: {}", crate::data::mounts::count(c), crate::data::mounts::active(c).name),
        Tab::Map => match &zone {
            // (what has been found stands here in the heading: as a plate on the map it lay over the lands' names)
            Some(z) if stats.is_some_and(|s| s.2.translation.x < 1200.0) => format!("{}  ·  {}  ·  Orte {} / {}  ·  Splitter {} / 3", z.0.name(), z.0.levels(), c.landmarks.len(), LANDMARKS.len(), c.shards()),
            _ => format!("Ascharon  ·  Orte {} / {}  ·  Splitter {} / 3", c.landmarks.len(), LANDMARKS.len(), c.shards()),
        },
        Tab::Options => String::new(),
    };
    let ms = &*ms;
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgba(0.016, 0.013, 0.011, 0.7)),
            GlobalZIndex(50),
            MenuRoot,
            DespawnOnExit(PlayState::Menu),
        ))
        .with_children(|bg| {
            bg.spawn((
                FitPanel,
                GrowPanel,
                UiTransform::from_scale(Vec2::splat(lay.scale)),
                Node {
                    width: px(lay.w),
                    height: px(lay.h),
                    padding: UiRect::all(px(14)),
                    border: UiRect::all(px(1.5)),
                    border_radius: BorderRadius::all(px(16)),
                    flex_direction: FlexDirection::Row,
                    column_gap: px(18),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.08, 0.066, 0.056, 0.96)),
                BorderColor::all(GOLD.with_alpha(0.75)),
                BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.6), px(0), px(6), px(0), px(18)),
            ))
            .with_children(|p| {
                draw_rail(p, &ga, &mut icons, &mut images, ms.tab, tabs(second), &lay, device, touch);
                p.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, min_width: px(0), row_gap: px(6), ..default() }).with_children(|main| {
                    // title, purse, close
                    main.spawn((
                        Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(16), height: px(HEADER), flex_shrink: 0.0, border: UiRect::bottom(px(1)), ..default() },
                        BorderColor::all(GOLD.with_alpha(0.22)),
                    ))
                    .with_children(|h| {
                        // (whose menu it is, in a game for two: the second player's says so first)
                        if second {
                            h.spawn((Node { padding: UiRect::axes(px(12), px(4)), border_radius: BorderRadius::all(px(12)), border: UiRect::all(px(1.5)), ..default() }, BackgroundColor(GOLD.with_alpha(0.25)), BorderColor::all(GOLD_HI)))
                                .with_children(|b| {
                                    b.spawn(text(&ga, "Spieler 2", FontKind::Bold, 18.0, GOLD_HI));
                                });
                        }
                        h.spawn(text(&ga, ms.tab.name(), FontKind::Title, 28.0, GOLD_HI));
                        h.spawn(text(&ga, subtitle, FontKind::Ui, 16.0, PARCH_DIM));
                        h.spawn(Node { flex_grow: 1.0, ..default() });
                        h.spawn((Node { padding: UiRect::axes(px(12), px(5)), border_radius: BorderRadius::all(px(14)), ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.3))))
                            .with_children(|m| coins(m, &ga, c.gold, 17.0));
                        if touch {
                            h.spawn((
                                Node { width: px(44), height: px(44), border_radius: BorderRadius::MAX, border: UiRect::all(px(1.5)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                                BackgroundColor(Color::srgba(0.16, 0.08, 0.12, 0.95)),
                                BorderColor::all(GOLD.with_alpha(0.7)),
                                crate::touch::Tappable::Press(Btn::B),
                            ))
                            .with_children(|b| cross(b, 20.0, PARCH));
                        } else {
                            hint_row(h, &ga, device, &[(Btn::B, "Schließen")]);
                        }
                    });
                    // the page
                    main.spawn(Node { flex_grow: 1.0, min_height: px(0), flex_direction: FlexDirection::Row, column_gap: px(16), overflow: Overflow::clip(), ..default() }).with_children(|body| {
                        match ms.tab {
                            Tab::Character => draw_character(body, &ga, &mut icons, &mut images, c, cur, stats.map(|s| (s.0, s.1)), &lay),
                            Tab::Bags => draw_bags(body, &ga, &mut icons, &mut images, c, cur, ms.confirm.is_some_and(|x| x.0 == Tab::Bags), &lay),
                            Tab::Spells => draw_spells(body, &ga, &mut icons, &mut images, c, cur, stats.map(|s| s.0), ms.assign, ms.assign_slot, device, &lay),
                            Tab::Talents if ms.spec_view => draw_spec_tree(body, &ga, &mut icons, &mut images, c, ms.spec_cursor, stats.map(|s| s.0), &lay, ms.asc_view),
                            Tab::Talents => draw_skill_tree(body, &ga, &mut icons, &mut images, c, cur, &lay),
                            Tab::Quests => draw_quests(body, &ga, &mut icons, &mut images, c, cur, &lay),
                            Tab::Craft => draw_craft(body, &ga, c, cur, &lay),
                            Tab::Mounts => draw_mounts(body, &ga, &mut icons, &mut images, c, cur, &lay),
                            Tab::Map => draw_map(body, &ga, c, &map, stats.map(|s| (s.2.translation, s.3.yaw)), ms, &lay, touch),
                            Tab::Options => draw_options(body, &ga, &settings, cur, &lay),
                        }
                    });
                    // what the buttons do here
                    main.spawn((
                        Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(16), height: px(FOOTER), flex_shrink: 0.0, border: UiRect::top(px(1)), ..default() },
                        BorderColor::all(GOLD.with_alpha(0.22)),
                    ))
                    .with_children(|f| {
                        let hints: Vec<(Btn, &str)> = match ms.tab {
                            Tab::Character if second => vec![(Btn::X, "Ablegen")],
                            Tab::Character => vec![(Btn::X, "Ablegen"), (Btn::Y, "Heimstein")],
                            Tab::Bags => vec![(Btn::A, "Benutzen/Anlegen"), (Btn::X, if ms.confirm.is_some() { "Wirklich zerstören?" } else { "Zerstören" }), (Btn::Y, "Sortieren")],
                            Tab::Spells => if ms.assign.is_some() { vec![(Btn::A, "Auf Platz legen"), (Btn::B, "Abbrechen")] } else { vec![(Btn::A, "Auf Leiste legen"), (Btn::X, "Rune")] },
                            Tab::Talents => vec![(Btn::A, "Rang lernen"), (Btn::X, "1. Ausprägung"), (Btn::Y, "2. Ausprägung"), (Btn::RT, if ms.confirm.is_some() { "Wirklich zurücksetzen?" } else { "Zurücksetzen" })],
                            Tab::Quests => vec![(Btn::X, "Verfolgen"), (Btn::Y, if ms.confirm.is_some() { "Wirklich abbrechen?" } else { "Abbrechen" })],
                            Tab::Craft => vec![(Btn::A, "Herstellen"), (Btn::Y, "5× herstellen")],
                            Tab::Mounts => vec![(Btn::A, "Satteln"), (Btn::L3, "Reittier rufen (in der Welt)")],
                            Tab::Map => if touch { vec![(Btn::A, "Reisen"), (Btn::Y, "Zu mir"), (Btn::X, if ms.map_legend { "Legende aus" } else { "Legende" })] } else { vec![(Btn::A, "Reisen"), (Btn::LT, "Kleiner"), (Btn::RT, "Größer"), (Btn::Y, "Zu mir"), (Btn::X, "Legende")] },
                            Tab::Options => vec![(Btn::Left, "Wert ändern"), (Btn::A, "Auswählen")],
                        };
                        hint_row(f, &ga, device, &hints);
                        f.spawn(Node { flex_grow: 1.0, min_width: px(0), ..default() });
                        if let Some((m, _)) = &ms.message {
                            f.spawn(text(&ga, m.clone(), FontKind::Bold, 16.0, GOLD_HI));
                        }
                    });
                });
            });
        });
}

/// The tabs, down the left side (LB/RB above them on a controller).
#[allow(clippy::too_many_arguments)]
fn draw_rail(p: &mut ChildSpawnerCommands, ga: &GameAssets, icons: &mut Icons, images: &mut Assets<Image>, tab: Tab, shown: &[Tab], lay: &Lay, device: crate::input::Device, touch: bool) {
    p.spawn((
        Node { flex_direction: FlexDirection::Column, width: px(lay.rail), flex_shrink: 0.0, row_gap: px(4), padding: UiRect::right(px(12)), border: UiRect::right(px(1)), ..default() },
        BorderColor::all(GOLD.with_alpha(0.22)),
    ))
    .with_children(|r| {
        let top = if touch { 0.0 } else { 34.0 };
        if !touch {
            r.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, height: px(30), padding: UiRect::horizontal(px(4)), ..default() })
                .with_children(|b| {
                    b.spawn((Node::default(), crate::touch::Tappable::Press(Btn::LB))).with_children(|x| badge(x, ga, Btn::LB, device, 24.0));
                    b.spawn(text(ga, "Reiter", FontKind::Ui, 13.0, MUTED));
                    b.spawn((Node::default(), crate::touch::Tappable::Press(Btn::RB))).with_children(|x| badge(x, ga, Btn::RB, device, 24.0));
                });
        }
        let tab_h = ((lay.h - 31.0 - top - (TABS.len() - 1) as f32 * 4.0) / TABS.len() as f32).clamp(38.0, 64.0);
        for t in shown.iter().copied() {
            let i = tab_index(t);
            let active = t == tab;
            r.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(10),
                    height: px(tab_h),
                    flex_shrink: 0.0,
                    padding: UiRect::horizontal(px(10)),
                    border_radius: BorderRadius::all(px(12)),
                    border: UiRect::all(px(1.5)),
                    ..default()
                },
                BackgroundColor(if active { GOLD.with_alpha(0.22) } else { Color::srgba(1.0, 1.0, 1.0, 0.025) }),
                BorderColor::all(if active { GOLD_HI.with_alpha(0.85) } else { Color::NONE }),
                crate::touch::Tappable::Choose(crate::touch::TapScope::MenuTab, i),
            ))
            .with_children(|b| {
                let ic = icons.get(images, t.glyph(), if active { GOLD_HI } else { Color::srgb(0.62, 0.58, 0.68) }, false);
                b.spawn((ImageNode::new(ic), Node { width: px(30), height: px(30), flex_shrink: 0.0, ..default() }));
                b.spawn(text(ga, t.name(), FontKind::Bold, 17.0, if active { GOLD_HI } else { PARCH_DIM }));
            });
        }
    });
}

/// A drawn ✕ (the fonts have none), `size` wide, in the middle of its parent.
pub(crate) fn cross(p: &mut ChildSpawnerCommands, size: f32, col: Color) {
    for a in [std::f32::consts::FRAC_PI_4, -std::f32::consts::FRAC_PI_4] {
        p.spawn((
            Node { position_type: PositionType::Absolute, width: px(size), height: px(3), border_radius: BorderRadius::all(px(1.5)), ..default() },
            BackgroundColor(col),
            UiTransform { rotation: Rot2::radians(a), ..default() },
        ));
    }
}

/// A drawn mark for the map and its legend.
#[derive(Clone, Copy)]
enum Mark {
    Dot(Color),
    Ring(Color),
    Diamond(Color),
    Glyph(&'static str, Color),
}

fn mark(p: &mut ChildSpawnerCommands, ga: &GameAssets, m: Mark, size: f32) {
    match m {
        Mark::Dot(c) => {
            p.spawn((Node { width: px(size), height: px(size), border_radius: BorderRadius::MAX, border: UiRect::all(px(1.5)), ..default() }, BackgroundColor(c), BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.7))));
        }
        Mark::Ring(c) => {
            p.spawn((Node { width: px(size), height: px(size), border_radius: BorderRadius::MAX, border: UiRect::all(px(2)), ..default() }, BackgroundColor(c.with_alpha(0.2)), BorderColor::all(c)));
        }
        Mark::Diamond(c) => {
            p.spawn((
                Node { width: px(size * 0.8), height: px(size * 0.8), border: UiRect::all(px(1.5)), margin: UiRect::horizontal(px(size * 0.1)), ..default() },
                BackgroundColor(c),
                BorderColor::all(Color::srgb(1.0, 0.8, 0.4)),
                UiTransform { rotation: Rot2::radians(std::f32::consts::FRAC_PI_4), ..default() },
            ));
        }
        Mark::Glyph(g, c) => {
            p.spawn(text(ga, g, FontKind::Bold, size + 2.0, c));
        }
    }
}

/// A softly lit card.
fn card() -> impl Bundle {
    (
        Node { flex_direction: FlexDirection::Column, row_gap: px(4), padding: UiRect::all(px(12)), border_radius: BorderRadius::all(px(12)), border: UiRect::all(px(1)), flex_shrink: 0.0, ..default() },
        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.035)),
        BorderColor::all(GOLD.with_alpha(0.16)),
    )
}

fn icon_box(p: &mut ChildSpawnerCommands, img: Handle<Image>, size: f32, selected: bool, border: Color) {
    p.spawn((
        Node { width: px(size), height: px(size), border: UiRect::all(px(if selected { 3.0 } else { 1.0 })), border_radius: BorderRadius::all(px(size * 0.5)), ..default() },
        BorderColor::all(if selected { GOLD_HI } else { border }),
        Outline { width: px(if selected { 2.5 } else { 0.0 }), offset: px(2), color: GOLD.with_alpha(0.75) },
    ))
    .with_children(|b| {
        b.spawn((ImageNode::new(img), Node { width: percent(100), height: percent(100), ..default() }));
    });
}

#[allow(clippy::too_many_arguments)]
fn draw_character(body: &mut ChildSpawnerCommands, ga: &GameAssets, icons: &mut Icons, images: &mut Assets<Image>, c: &Character, cur: usize, stats: Option<(&Stats, &Unit)>, lay: &Lay) {
    // the twelve places: two columns of icons with their rarity's rim
    let icon = ((lay.bh - 5.0 * 8.0) / 6.0 - 8.0).clamp(42.0, 62.0);
    body.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(8), flex_shrink: 0.0, ..default() }).with_children(|cols| {
        for col in 0..2 {
            cols.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(8), ..default() }).with_children(|list| {
                for i in (col * 6)..((col + 1) * 6).min(Slot::ALL.len()) {
                    let slot = Slot::ALL[i];
                    let it = c.equipped(slot);
                    let sel = i == cur;
                    list.spawn((Node { padding: UiRect::all(px(3)), ..default() }, crate::touch::Tappable::Select(crate::touch::TapScope::Menu, i)))
                    .with_children(|cell| {
                        let img = match it {
                            Some(it) => item_icon(icons, images, it),
                            None => icons.get(images, slot.glyph(), Color::srgb(0.25, 0.24, 0.3), true),
                        };
                        icon_box(cell, img, icon, sel, it.map(|i| i.rarity.color()).unwrap_or(Color::srgba(1.0, 1.0, 1.0, 0.15)));
                    });
                }
            });
        }
    });
    // the chosen place and what lies in it
    body.spawn(lay.scroll(0, Node { width: px(340), flex_shrink: 0.0, row_gap: px(8), ..default() })).with_children(|mid| {
        let slot = Slot::ALL[cur.min(Slot::ALL.len() - 1)];
        match c.equipped(slot) {
            Some(it) => spawn_item_tooltip(mid, ga, it, None, c.class, c.level, None),
            None => {
                mid.spawn(card()).with_children(|k| {
                    k.spawn(text(ga, format!("{} — leer", slot.name()), FontKind::Bold, 17.0, MUTED));
                    k.spawn(text(ga, "Legt im Reiter „Taschen“ etwas für diesen Platz an.", FontKind::Ui, 15.0, PARCH_DIM));
                });
            }
        }
        // (the hero's story so far)
        mid.spawn(card()).with_children(|k| {
            for (a, b) in [
                ("Heimstein", hub(c.hearth).name.to_string()),
                ("Spielzeit", format!("{} h {:02} min", (c.playtime / 3600.0) as u32, ((c.playtime / 60.0) as u32) % 60)),
                ("Besiegte Gegner", format!("{}", c.kills)),
            ] {
                k.spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, column_gap: px(12), ..default() }).with_children(|r| {
                    r.spawn(text(ga, a, FontKind::Ui, 15.0, PARCH_DIM));
                    r.spawn(text(ga, b, FontKind::Bold, 15.0, PARCH));
                });
            }
            // (the Glutstufen, once the hero is at the highest level)
            if c.level >= crate::data::quests::MAX_LEVEL {
                let need = crate::progression::paragon_need(c.paragon);
                k.spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, column_gap: px(12), ..default() }).with_children(|r| {
                    r.spawn(text(ga, "Glutstufe", FontKind::Ui, 15.0, PARCH_DIM));
                    r.spawn(text(ga, format!("{}  ({} / {need} EP)  +{} %", c.paragon, c.xp, crate::util::dec1(crate::progression::paragon_bonus(c.paragon) * 100.0)), FontKind::Bold, 15.0, GOLD_HI));
                });
            }
            // (standing with the Splitterwacht and the Dämmerwacht, once the hero has any)
            for (faction, rep) in [("Splitterwacht", c.rep), ("Dämmerwacht", c.rep_mark)] {
                if rep == 0 {
                    continue;
                }
                let (rank, into, size) = qdata::rep_rank(rep);
                k.spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, column_gap: px(12), ..default() }).with_children(|r| {
                    r.spawn(text(ga, faction, FontKind::Ui, 15.0, PARCH_DIM));
                    let v = match size {
                        Some(n) => format!("{rank}  {into} / {n}"),
                        None => rank.to_string(),
                    };
                    r.spawn(text(ga, v, FontKind::Bold, 15.0, DAILY));
                });
                let frac = size.map_or(1.0, |n| into as f32 / n.max(1) as f32);
                k.spawn((Node { height: px(6), border_radius: BorderRadius::all(px(3)), overflow: Overflow::clip(), ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45))))
                    .with_children(|b| {
                        b.spawn((Node { width: percent(frac * 100.0), height: percent(100), border_radius: BorderRadius::all(px(3)), ..default() }, BackgroundColor(DAILY)));
                    });
            }
        });
    });
    // values and deeds
    body.spawn(lay.scroll(1, Node { flex_grow: 1.0, min_width: px(0), row_gap: px(10), ..default() })).with_children(|right| {
        let mut lines: Vec<(&str, String)> = Vec::new();
        if let Some((s, u)) = stats {
            lines.extend([
                ("Gesundheit", format!("{:.0}", u.max_hp)),
                (u.res_kind.name(), format!("{:.0}", u.max_res)),
                (if matches!(c.class, crate::data::Class::Warrior | crate::data::Class::Ranger) { "Angriffskraft" } else { "Zaubermacht" }, format!("{:.0}", s.power)),
                ("Kritische Treffer", format!("{} %", crate::util::dec1(s.crit))),
                ("Tempo", format!("{} %", crate::util::dec1(s.haste))),
                ("Rüstung", format!("{:.0}  ({:.0} % weniger Schaden)", s.armor, crate::combat::armor_reduction(s.armor, c.level) * 100.0)),
                ("Waffenschaden", format!("{:.0}–{:.0}", s.weapon_min, s.weapon_max)),
                // (the blows, shots or staff's bolts between spells, a second)
                ("Automatischer Angriff", format!("{:.0} / s", crate::combat::abilities::auto_dps(c.class, s))),
            ]);
        }
        right.spawn(card()).with_children(|l| {
            for (k, v) in lines {
                l.spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, column_gap: px(12), ..default() }).with_children(|r| {
                    r.spawn(text(ga, k, FontKind::Ui, 16.0, PARCH_DIM));
                    r.spawn(text(ga, v, FontKind::Bold, 16.0, PARCH));
                });
            }
        });
        // (deeds: how many, the last one won and what to aim for next)
        let all = crate::achievements::ACHIEVEMENTS;
        let won = |id: &str| c.achievements.iter().any(|x| x == id);
        let got = all.iter().filter(|a| won(a.id)).count();
        right.spawn(card()).with_children(|k| {
            k.spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|r| {
                r.spawn(text(ga, "Erfolge", FontKind::Title, 18.0, GOLD));
                r.spawn(text(ga, format!("{got} / {}", all.len()), FontKind::Bold, 16.0, GOLD_HI));
            });
            k.spawn((Node { height: px(8), border_radius: BorderRadius::all(px(4)), overflow: Overflow::clip(), margin: UiRect::vertical(px(2)), ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45))))
                .with_children(|b| {
                    b.spawn((Node { width: percent(got as f32 / all.len().max(1) as f32 * 100.0), height: percent(100), border_radius: BorderRadius::all(px(4)), ..default() }, BackgroundColor(GOLD)));
                });
            if let Some(last) = c.achievements.iter().rev().find_map(|id| all.iter().find(|a| a.id == id)) {
                k.spawn(text(ga, format!("Zuletzt: {}", last.name), FontKind::Bold, 15.0, GOLD_HI));
            }
            if let Some(next) = all.iter().find(|a| !won(a.id)) {
                k.spawn(text(ga, format!("Als Nächstes: {}", next.name), FontKind::Bold, 15.0, PARCH));
                k.spawn(text(ga, next.desc, FontKind::Ui, 14.0, PARCH_DIM));
            }
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn draw_bags(body: &mut ChildSpawnerCommands, ga: &GameAssets, icons: &mut Icons, images: &mut Assets<Image>, c: &Character, cur: usize, confirm: bool, lay: &Lay) {
    let size = if lay.phone { 62.0 } else { 70.0 };
    let follow = lay.follow;
    body.spawn(lay.scroll(0, Node { width: px(6.0 * (size + 7.0) + 6.0), flex_shrink: 0.0, ..default() })).with_children(|sc| {
    sc.spawn(Node { display: Display::Grid, grid_template_columns: RepeatedGridTrack::px(6, size), row_gap: px(7), column_gap: px(7), padding: UiRect::all(px(3)), ..default() }).with_children(|g| {
        for (i, s) in c.bag.iter().enumerate() {
            let sel = i == cur;
            g.spawn((Node { width: px(size), height: px(size), ..default() }, crate::touch::Tappable::Select(crate::touch::TapScope::Menu, i))).insert_if(ScrollTarget, || sel && follow).with_children(|cell| {
                match s {
                    Some(it) => icon_box(cell, item_icon(icons, images, it), size - 4.0, sel, it.rarity.color()),
                    // (an empty place is a plain dark round, not a framed sign: thirty frames with a ring in them read
                    // as thirty things, and what is carried was hard to pick out among them)
                    None => {
                        let d = size - 4.0;
                        cell.spawn((
                            Node { width: px(d), height: px(d), border: UiRect::all(px(if sel { 3.0 } else { 1.0 })), border_radius: BorderRadius::all(px(d * 0.5)), ..default() },
                            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.28)),
                            BorderColor::all(if sel { GOLD_HI } else { Color::srgba(1.0, 1.0, 1.0, 0.10) }),
                            Outline { width: px(if sel { 2.5 } else { 0.0 }), offset: px(2), color: GOLD.with_alpha(0.75) },
                        ));
                    }
                }
                if let Some(it) = s {
                    if it.count > 1 {
                        cell.spawn((Node { position_type: PositionType::Absolute, right: px(4), bottom: px(2), ..default() }, text(ga, format!("{}", it.count), FontKind::Bold, 15.0, PARCH)));
                    }
                    if let Some(slot) = it.slot() {
                        let better = c.equipped(slot).map(|e| it.score(c.class) > e.score(c.class) + 0.5).unwrap_or(true) && it.class.is_none_or(|cl| cl == c.class);
                        if better {
                            cell.spawn((Node { position_type: PositionType::Absolute, left: px(4), top: px(0), ..default() }, text(ga, "▲", FontKind::Bold, 16.0, GREEN)));
                        }
                    }
                }
            });
        }
    });
    });
    body.spawn(lay.scroll(1, Node { flex_grow: 1.0, min_width: px(0), row_gap: px(8), ..default() })).with_children(|right| {
        if confirm {
            right.spawn(text(ga, if lay.phone { "Noch einmal „Wirklich zerstören?“ tippen, um den Gegenstand zu zerstören." } else { "Noch einmal X drücken, um den Gegenstand zu zerstören." }, FontKind::Bold, 16.0, RED));
        }
        match &c.bag[cur.min(c.bag.len().saturating_sub(1))] {
            Some(it) => {
                let eq = it.slot().and_then(|s| c.equipped(s));
                // (side by side where there is room, else one under the other)
                let side = lay.bw - 6.0 * (size + 7.0) - 22.0 >= 2.0 * 300.0 + 12.0;
                right.spawn(Node { flex_direction: if side { FlexDirection::Row } else { FlexDirection::Column }, column_gap: px(12), row_gap: px(10), align_items: AlignItems::FlexStart, ..default() }).with_children(|tt| {
                    spawn_item_tooltip(tt, ga, it, eq, c.class, c.level, None);
                    if let Some(e) = eq {
                        tt.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4), ..default() }).with_children(|x| {
                            x.spawn(text(ga, "Angelegt:", FontKind::Ui, 14.0, MUTED));
                            spawn_item_tooltip(x, ga, e, None, c.class, c.level, None);
                        });
                    }
                });
            }
            None => {
                right.spawn(card()).with_children(|k| {
                    k.spawn(text(ga, "Leerer Platz", FontKind::Bold, 17.0, MUTED));
                    k.spawn(text(ga, "Beute landet hier. Ein grünes ▲ zeigt eine Verbesserung für Euch.", FontKind::Ui, 15.0, PARCH_DIM));
                });
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn draw_spells(
    body: &mut ChildSpawnerCommands,
    ga: &GameAssets,
    icons: &mut Icons,
    images: &mut Assets<Image>,
    c: &Character,
    cur: usize,
    stats: Option<&Stats>,
    assign: Option<Ab>,
    assign_slot: usize,
    device: crate::input::Device,
    lay: &Lay,
) {
    let list = spellbook(c);
    let follow = lay.follow;
    body.spawn(lay.scroll(0, Node { row_gap: px(3), width: px(if lay.phone { 400.0 } else { 440.0 }), flex_shrink: 0.0, ..default() })).with_children(|l| {
        for (i, d) in list.iter().enumerate() {
            let sel = i == cur;
            let locked = !c.knows(d.id);
            let on_bar = c.slots().iter().position(|x| *x == Some(d.id));
            let elsewhere = (0..BAR_SETS).filter(|k| *k != c.bar_set).find(|k| c.slots_of(*k).contains(&Some(d.id)));
            l.spawn((
                Node { flex_direction: FlexDirection::Row, column_gap: px(10), align_items: AlignItems::Center, padding: UiRect::new(px(3), px(12), px(3), px(3)), border_radius: BorderRadius::all(px(26)), flex_shrink: 0.0, ..default() },
                BackgroundColor(if sel { GOLD.with_alpha(0.18) } else { Color::NONE }),
                crate::touch::Tappable::Select(crate::touch::TapScope::Menu, i),
            ))
            .insert_if(ScrollTarget, || sel && follow)
            .with_children(|row| {
                icon_box(row, icons.ability(images, d, locked), 42.0, sel, Color::NONE);
                row.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, ..default() }).with_children(|t| {
                    t.spawn(text(ga, d.name, FontKind::Bold, 17.0, if locked { MUTED } else { PARCH }));
                    let mut info = vec![d.school.name().to_string()];
                    if d.cast > 0.0 {
                        info.push(format!("{} Sek.", crate::util::dec1(d.cast)));
                    } else if d.channel > 0.0 {
                        info.push("Kanalisiert".into());
                    } else {
                        info.push("Sofort".into());
                    }
                    if d.cooldown > 0.0 {
                        info.push(format!("{:.0} Sek. Abklingzeit", crate::combat::abilities::effective_cooldown(c, d.id)));
                    }
                    t.spawn(text(ga, info.join(" · "), FontKind::Ui, 13.5, PARCH_DIM));
                    if let Some(r) = c.rune(d.id) {
                        t.spawn(text(ga, r.name(), FontKind::Bold, 13.0, EMBER));
                    }
                });
                if locked {
                    let why = match crate::data::skilltree::teaches(d.id) {
                        Some(t) => {
                            let at = crate::data::skilltree::opens_at(t);
                            if at <= c.level { "Im Baum lernen".to_string() } else { format!("Baum · St. {at}") }
                        }
                        None => format!("Stufe {}", d.level),
                    };
                    row.spawn(text(ga, why, FontKind::Bold, 13.0, RED));
                } else if let Some(s) = on_bar {
                    row.spawn(text(ga, format!("Platz {}", s + 1), FontKind::Bold, 14.0, GOLD_HI));
                } else if let Some(k) = elsewhere {
                    row.spawn(text(ga, format!("Leiste {}", k + 1), FontKind::Bold, 13.0, PARCH_DIM));
                }
            });
        }
    });
    body.spawn(lay.scroll(1, Node { row_gap: px(10), flex_grow: 1.0, min_width: px(0), ..default() })).with_children(|right| {
        let d = list[cur.min(list.len() - 1)];
        right.spawn(text(ga, d.name, FontKind::Title, 26.0, d.school.color()));
        if let Some(s) = stats {
            right.spawn(text(ga, tooltip(d.id, s, c.class), FontKind::Body, 18.0, PARCH));
        }
        // (Emberdawn 2.0: the rune on it, and what the next would do)
        if d.cooldown > 0.0 && c.knows(d.id) && c.level >= crate::data::runes::Rune::Ember.level() {
            let now = match c.rune(d.id) {
                Some(r) => format!("{}: {}", r.name(), r.text()),
                None => "Keine Rune gelegt.".into(),
            };
            right.spawn(text(ga, now, FontKind::Ui, 15.0, EMBER));
            let open: Vec<&str> = crate::data::runes::Rune::ALL.iter().filter(|r| r.level() <= c.level).map(|r| r.name()).collect();
            let shut: Vec<String> = crate::data::runes::Rune::ALL.iter().filter(|r| r.level() > c.level).map(|r| format!("{} ab Stufe {}", r.name(), r.level())).collect();
            let mut line = format!("X wechselt die Rune ({})", open.join(", "));
            if !shut.is_empty() {
                line.push_str(&format!(" · {}", shut.join(", ")));
            }
            right.spawn(text(ga, line, FontKind::Ui, 13.5, PARCH_DIM));
        }
        let cost = match c.class.resource() {
            crate::data::ResourceKind::Mana if d.cost > 0.0 => format!("Kosten: {:.0} % Mana", d.cost),
            r if d.cost > 0.0 => format!("Kosten: {:.0} {}", d.cost, r.name()),
            _ => String::new(),
        };
        if !cost.is_empty() {
            right.spawn(text(ga, cost, FontKind::Ui, 15.0, PARCH_DIM));
        }
        // (the druid's animal shapes bring bars of their own: this one is their own shape's)
        if c.class == crate::data::Class::Druid {
            right.spawn(text(ga, "In Bär- oder Wolfsgestalt zeigt die Leiste die Fertigkeiten des Tieres; ihr letzter Platz führt zurück in die eigene Gestalt.", FontKind::Ui, 14.0, PARCH_DIM));
        }
        // current bar layout
        right.spawn(text(ga, if assign.is_some() { "Drückt die gewünschte Tastenkombination (z. B. LT + X, RB + Y) oder wählt einen Platz; ↑/↓ wechselt die Leiste:" } else { "Aktionsleisten (wechseln mit ^, LT + ←/→ oder dem Leisten-Knopf):" }, FontKind::Ui, 14.0, if assign.is_some() { GOLD_HI } else { MUTED }));
        // (the three bars: tabs to choose the one shown and used)
        right.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(8), ..default() }).with_children(|tabs| {
            for k in 0..BAR_SETS {
                let on = k == c.bar_set;
                tabs.spawn((
                    Node { padding: UiRect::axes(px(12), px(4)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(12)), ..default() },
                    BackgroundColor(if on { GOLD.with_alpha(0.25) } else { Color::srgba(0.0, 0.0, 0.0, 0.2) }),
                    BorderColor::all(if on { GOLD_HI } else { GOLD.with_alpha(0.25) }),
                    crate::touch::Tappable::Choose(crate::touch::TapScope::AssignSlot, 100 + k),
                ))
                .with_children(|t| {
                    t.spawn(text(ga, format!("Leiste {}", k + 1), FontKind::Bold, 14.0, if on { GOLD_HI } else { PARCH_DIM }));
                });
            }
        });
        let slot_w = if lay.phone { 44.0 } else { 48.0 } + 16.0;
        right.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(8), row_gap: px(6), flex_wrap: FlexWrap::Wrap, max_width: px(if lay.bw - 456.0 >= 12.0 * (slot_w + 8.0) { 12.0 } else if lay.bw - 456.0 >= 8.0 * (slot_w + 8.0) && !lay.phone { 8.0 } else { 4.0 } * (slot_w + 8.0)), ..default() }).with_children(|bar| {
            let combos = [
                (None, Btn::RT),
                (None, Btn::X),
                (None, Btn::Y),
                (None, Btn::B),
                (Some(Btn::LT), Btn::RT),
                (Some(Btn::LT), Btn::X),
                (Some(Btn::LT), Btn::Y),
                (Some(Btn::LT), Btn::B),
                (Some(Btn::RB), Btn::RT),
                (Some(Btn::RB), Btn::X),
                (Some(Btn::RB), Btn::Y),
                (Some(Btn::RB), Btn::B),
            ];
            let slots = c.slots();
            for (i, (m, b)) in combos.iter().enumerate() {
                let sel = assign.is_some() && i == assign_slot;
                bar.spawn((
                    Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(3), padding: UiRect::all(px(4)), border_radius: BorderRadius::all(px(8)), ..default() },
                    BackgroundColor(if sel { GOLD.with_alpha(0.25) } else { Color::NONE }),
                    crate::touch::Tappable::Choose(crate::touch::TapScope::AssignSlot, i),
                ))
                .with_children(|s| {
                    let img = match slots[i] {
                        Some(a) => {
                            let ad = def(a);
                            icons.ability(images, ad, !c.knows(ad.id))
                        }
                        None => icons.get(images, crate::data::abilities::Glyph::Ring, Color::srgb(0.2, 0.2, 0.25), true),
                    };
                    icon_box(s, img, if lay.phone { 44.0 } else { 48.0 }, sel, Color::NONE);
                    s.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(2), ..default() }).with_children(|bb| {
                        if crate::platform::is_phone() {
                            // (on the phone the places are numbered: 1 is the big button)
                            bb.spawn(text(ga, format!("{}", i + 1), FontKind::Bold, 15.0, PARCH_DIM));
                        } else {
                            if let Some(m) = m {
                                badge(bb, ga, *m, device, 18.0);
                            }
                            badge(bb, ga, *b, device, 18.0);
                        }
                    });
                });
            }
        });
    });
}

/// The skill tree's places in the order the cursor counts them: the skills tier by tier, then the passives.
fn tree_list(c: &Character) -> Vec<&'static talents::TalentDef> {
    use crate::data::skilltree as st;
    let mut v: Vec<&talents::TalentDef> = st::class_nodes(c.class).filter(|t| st::kind(t) == st::Kind::Skill).collect();
    v.sort_by_key(|t| (t.row, t.col));
    v.extend(st::class_nodes(c.class).filter(|t| st::kind(t) == st::Kind::Passive));
    v
}

/// Where a place of the skill tree stands: skills in three columns, tier under tier; the passives in a fourth.
fn tree_pos(t: &talents::TalentDef) -> (i32, i32) {
    use crate::data::skilltree as st;
    match st::kind(t) {
        st::Kind::Passive => (4, t.row as i32),
        _ => (t.col as i32, t.row as i32),
    }
}

/// The skill tree (Emberdawn 3.2): the six tiers of skills with their ranks, the passives beside them, and what the
/// chosen place does, with a skill's two enhancements.
fn draw_skill_tree(body: &mut ChildSpawnerCommands, ga: &GameAssets, icons: &mut Icons, images: &mut Assets<Image>, c: &Character, cur: usize, lay: &Lay) {
    use crate::data::skilltree as st;
    let list = tree_list(c);
    let cur = cur.min(list.len() - 1);
    let sel_t = list[cur];
    let icon = ((lay.bh - 60.0) / 6.0 - 24.0).min((lay.bw - 380.0) / 4.0 - 16.0).clamp(28.0, 46.0);
    let cell = icon + 14.0;
    let left = c.skill_points_left();
    let ring_of = |rank: u32, max: u32, live: bool| if rank >= max { GOLD_HI } else if rank > 0 { GREEN } else if live { Color::srgba(1.0, 1.0, 1.0, 0.3) } else { Color::srgba(1.0, 1.0, 1.0, 0.08) };
    let num_col = |rank: u32, max: u32, live: bool| if rank >= max { GOLD_HI } else if rank > 0 { GREEN } else if live { PARCH_DIM } else { MUTED };
    body.spawn((
        Node { flex_direction: FlexDirection::Row, column_gap: px(10), padding: UiRect::all(px(8)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(12)), flex_shrink: 0.0, ..default() },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.24)),
        BorderColor::all(GOLD.with_alpha(0.4)),
    ))
    .with_children(|g| {
        // the tiers of skills (the level each opens at beside it)
        g.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4), ..default() }).with_children(|col| {
            for tier in 0..6u32 {
                let open = c.level >= st::TIER_LEVELS[tier as usize];
                col.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(6), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                    r.spawn(Node { width: px(26), justify_content: JustifyContent::Center, ..default() }).with_children(|n| {
                        n.spawn(text(ga, format!("{}", st::TIER_LEVELS[tier as usize]), FontKind::Bold, 12.0, if open { GOLD } else { MUTED }));
                    });
                    for (i, t) in list.iter().enumerate().filter(|(_, t)| st::kind(t) == st::Kind::Skill && t.row == tier) {
                        let rank = c.talent_rank(t.id);
                        let enh = ["a", "b"].iter().any(|k| c.talent_rank(&format!("{}:{k}", t.id)) > 0);
                        r.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, width: px(cell), ..default() }, crate::touch::Tappable::Select(crate::touch::TapScope::Menu, i))).with_children(|cl| {
                            icon_box(cl, icons.talent(images, t, !open && rank == 0), icon, i == cur, ring_of(rank, t.max_rank, open));
                            cl.spawn(text(ga, format!("{}/{}{}", rank, t.max_rank, if enh { " ◆" } else { "" }), FontKind::Bold, 12.5, num_col(rank, t.max_rank, open)));
                        });
                    }
                });
            }
        });
        // the passives
        g.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(4), padding: UiRect::left(px(10)), border: UiRect::left(px(1)), ..default() }, BorderColor::all(GOLD.with_alpha(0.25)))).with_children(|col| {
            for (i, t) in list.iter().enumerate().filter(|(_, t)| st::kind(t) == st::Kind::Passive) {
                let rank = c.talent_rank(t.id);
                let open = c.level >= st::opens_at(t);
                col.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, width: px(cell), ..default() }, crate::touch::Tappable::Select(crate::touch::TapScope::Menu, i))).with_children(|cl| {
                    icon_box(cl, icons.talent(images, t, !open && rank == 0), icon * 0.9, i == cur, ring_of(rank, t.max_rank, open));
                    cl.spawn(text(ga, format!("{}/{}", rank, t.max_rank), FontKind::Bold, 12.5, num_col(rank, t.max_rank, open)));
                });
            }
        });
    });
    // what the chosen place does
    body.spawn(lay.scroll(1, Node { row_gap: px(7), flex_grow: 1.0, min_width: px(200), ..default() })).with_children(|right| {
        let t = sel_t;
        let rank = c.talent_rank(t.id);
        let skill = st::kind(t) == st::Kind::Skill;
        right.spawn(text(ga, t.name, FontKind::Title, 22.0, if skill { t.school.color() } else { GOLD_HI }));
        let what = if skill { format!("{} · ab Stufe {} · Rang {}/{}", st::TIER_NAMES[t.row as usize], st::opens_at(t), rank, t.max_rank) } else { format!("Passiv · ab Stufe {} · Rang {}/{}", st::opens_at(t), rank, t.max_rank) };
        right.spawn(text(ga, what, FontKind::Bold, 14.0, PARCH_DIM));
        if let talents::TalentEffect::Grants(ab) = t.effect {
            let d = crate::data::abilities::def(ab);
            let stats = crate::player::compute_stats(c, &crate::combat::Auras::default()).0;
            right.spawn(text(ga, crate::combat::abilities::tooltip(ab, &stats, c.class), FontKind::Body, 16.5, PARCH));
            let pct = if c.class.resource() == crate::data::ResourceKind::Mana { " %" } else { "" };
            let mut facts = Vec::new();
            if d.cost > 0.0 {
                facts.push(format!("Kostet {}{pct} {}", crate::util::dec1(d.cost), c.class.resource().name()));
            }
            // (most texts already say what a skill brings; said once is enough)
            if d.gain > 0.0 && !d.desc.contains("Erzeugt") {
                facts.push(format!("Erzeugt {}{pct} {}", crate::util::dec1(d.gain), c.class.resource().name()));
            }
            if d.cooldown > 0.0 {
                facts.push(format!("Abklingzeit {} Sek.", crate::util::dec1(crate::combat::abilities::effective_cooldown(c, ab))));
            }
            if rank > 0 && rank < t.max_rank {
                facts.push(format!("nächster Rang: +{:.0} % Schaden", st::RANK_DMG * 100.0));
            }
            if !facts.is_empty() {
                right.spawn(text(ga, facts.join(" · "), FontKind::Ui, 14.0, GOLD));
            }
        } else {
            right.spawn(text(ga, t.desc, FontKind::Body, 16.5, PARCH));
        }
        if let Some(why) = st::blocked(t, |id| c.talent_rank(id), c.level, left.max(1)) {
            if rank < t.max_rank {
                right.spawn(text(ga, why, FontKind::Ui, 14.5, Color::srgb(1.0, 0.5, 0.42)));
            }
        }
        if skill {
            right.spawn(text(ga, format!("Ausprägungen (ab Rang {}, nur eine)", st::ENH_RANK), FontKind::Title, 15.0, GOLD));
            for (k, b, tap) in [("a", Btn::X, 2000usize), ("b", Btn::Y, 2001)] {
                let Some(e) = st::node(&format!("{}:{k}", t.id)) else { continue };
                let have = c.talent_rank(e.id) > 0;
                let open = st::blocked(e, |id| c.talent_rank(id), c.level, left.max(1)).is_none();
                right
                    .spawn((
                        Node { flex_direction: FlexDirection::Row, column_gap: px(8), align_items: AlignItems::Center, padding: UiRect::axes(px(8), px(5)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(8)), ..default() },
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, if have { 0.4 } else { 0.18 })),
                        BorderColor::all(if have { GOLD_HI } else if open { GOLD.with_alpha(0.5) } else { Color::srgba(1.0, 1.0, 1.0, 0.1) }),
                        crate::touch::Tappable::Select(crate::touch::TapScope::Menu, tap),
                    ))
                    .with_children(|r| {
                        badge(r, ga, b, if lay.phone { crate::input::Device::Touch } else { crate::input::Device::Gamepad }, 18.0);
                        r.spawn(text(ga, format!("{}{}", e.name, if have { " ✓" } else { "" }), FontKind::Bold, 14.5, if have { GOLD_HI } else if open { PARCH } else { MUTED }));
                        r.spawn(text(ga, e.desc, FontKind::Ui, 13.5, PARCH_DIM));
                    });
            }
        }
        right.spawn(card()).with_children(|k| {
            k.spawn(text(ga, format!("{}: {}", c.class.name(), c.class.tagline()), FontKind::Title, 15.0, GOLD));
            k.spawn(text(ga, format!("Investiert: {} von {}. Jede Stufe bringt einen Punkt. Zurücksetzen kostet nichts.", c.talent_points_spent(), st::points_for_level(c.level)), FontKind::Ui, 13.5, PARCH_DIM));
            if c.talent_points_spent() > 1 {
                k.spawn((text(ga, "▸ Alle Punkte zurücksetzen", FontKind::Bold, 13.5, Color::srgb(1.0, 0.65, 0.45)), crate::touch::Tappable::Select(crate::touch::TapScope::Menu, 3000)));
            }
        });
    });
}

#[allow(dead_code)]
fn draw_talents(body: &mut ChildSpawnerCommands, ga: &GameAssets, icons: &mut Icons, images: &mut Assets<Image>, c: &Character, cur: usize, lay: &Lay) {
    // (sized to the page: five tiers of three, three trees)
    // (and to its width: nine columns and the details beside them, or the third tree's name was cut on the tablet)
    let icon = ((lay.bh - 70.0) / 5.0 - 22.0).min((lay.bw - 360.0) / 9.0 - 14.0).clamp(30.0, 48.0);
    let cell = icon + 12.0;
    let list: Vec<&talents::TalentDef> = talents::class_talents(c.class).collect();
    let spent = c.talent_points_spent();
    let total = talents::points_for_level(c.level);
    let names = talents::tree_names(c.class);
    let blurbs = talents::tree_blurbs(c.class);
    let sel_t = list[cur.min(list.len() - 1)];
    // the three trees, side by side
    body.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(10), flex_shrink: 0.0, ..default() }).with_children(|trees| {
        for tree in 0..3u32 {
            let in_tree = c.points_in_tree(tree);
            let here = sel_t.tree == tree;
            trees
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(5),
                        padding: UiRect::axes(px(8), px(8)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(12)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, if here { 0.28 } else { 0.16 })),
                    BorderColor::all(if here { GOLD.with_alpha(0.6) } else { GOLD.with_alpha(0.18) }),
                ))
                .with_children(|g| {
                    g.spawn(text(ga, format!("{}  ·  {}", names[tree as usize], in_tree), FontKind::Title, 18.0, if here { GOLD_HI } else { GOLD }));
                    for row in 0..5u32 {
                        let open = in_tree >= row_requirement(row);
                        g.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(6), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                            for col in 0..3u32 {
                                let found = list.iter().enumerate().find(|(_, t)| t.tree == tree && t.row == row && t.col == col);
                                match found {
                                    Some((i, t)) => {
                                        let rank = c.talent_rank(t.id);
                                        let sel = i == cur;
                                        let req_ok = t.req.and_then(talents::talent).is_none_or(|q| c.talent_rank(q.id) >= q.max_rank);
                                        let live = open && req_ok;
                                        r.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, width: px(cell), ..default() }, crate::touch::Tappable::Select(crate::touch::TapScope::Menu, i))).with_children(|cell| {
                                            let ring = if rank >= t.max_rank { GOLD_HI } else if rank > 0 { GREEN } else if live { Color::srgba(1.0, 1.0, 1.0, 0.3) } else { Color::srgba(1.0, 1.0, 1.0, 0.08) };
                                            icon_box(cell, icons.talent(images, t, !live && rank == 0), if row == 4 { icon + 4.0 } else { icon }, sel, ring);
                                            cell.spawn(text(ga, format!("{}/{}", rank, t.max_rank), FontKind::Bold, 13.5, if rank == t.max_rank { GOLD_HI } else if rank > 0 { GREEN } else if live { PARCH_DIM } else { MUTED }));
                                        });
                                    }
                                    None => {
                                        r.spawn(Node { width: px(cell), height: px(10), ..default() });
                                    }
                                }
                            }
                        });
                    }
                });
        }
    });
    // what the chosen talent does
    body.spawn(lay.scroll(1, Node { row_gap: px(8), flex_grow: 1.0, min_width: px(200), ..default() })).with_children(|right| {
        let t = sel_t;
        right.spawn(text(ga, t.name, FontKind::Title, 22.0, t.school.color()));
        right.spawn(text(ga, format!("{} · Stufe {} · Rang {}/{}", names[t.tree as usize], t.row + 1, c.talent_rank(t.id), t.max_rank), FontKind::Bold, 14.0, PARCH_DIM));
        right.spawn(text(ga, t.desc, FontKind::Body, 17.0, PARCH));
        if let talents::TalentEffect::Grants(ab) = t.effect {
            let d = crate::data::abilities::def(ab);
            right.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(8), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                icon_box(r, icons.ability(images, d, c.talent_rank(t.id) == 0), 40.0, false, Color::NONE);
                r.spawn(text(ga, format!("Neue Fertigkeit: {}", d.name), FontKind::Bold, 15.0, GOLD_HI));
            });
        }
        let avail = total.saturating_sub(spent).max(1);
        if let Some(why) = talents::blocked(t, |id| c.talent_rank(id), c.points_in_tree(t.tree), avail) {
            if c.talent_rank(t.id) < t.max_rank {
                right.spawn(text(ga, why, FontKind::Ui, 15.0, Color::srgb(1.0, 0.5, 0.42)));
            }
        }
        right.spawn(card()).with_children(|k| {
            k.spawn(text(ga, names[t.tree as usize], FontKind::Title, 16.0, GOLD));
            k.spawn(text(ga, blurbs[t.tree as usize], FontKind::Ui, 14.0, PARCH_DIM));
            k.spawn(text(ga, format!("Investiert: {spent} von {total}. Ab Stufe 5 gibt es pro Stufe einen Punkt; Zurücksetzen kostet nichts."), FontKind::Ui, 14.5, PARCH_DIM));
        });
    });
}

/// The specialisation's tree (the fourth of the talents page): before a way is taken, the three ways of the class to look
/// at; once it is, its tree of five tiers, and what the chosen talent does.
#[allow(clippy::too_many_arguments)]
fn draw_spec_tree(body: &mut ChildSpawnerCommands, ga: &GameAssets, icons: &mut Icons, images: &mut Assets<Image>, c: &Character, cur: usize, stats: Option<&Stats>, lay: &Lay, asc: bool) {
    use crate::data::specs::{self, UNLOCK_LEVEL};
    if asc && c.ascent.is_none() {
        // (no ascent yet: the class's two, and where they are taken)
        body.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(10), flex_grow: 1.0, min_width: px(0), ..default() }).with_children(|row| {
            for w in crate::data::ascents::of_class(c.class) {
                super::specs::spec_card(row, ga, icons, images, c, stats, w, false, false, None);
            }
        });
        body.spawn(lay.scroll(1, Node { row_gap: px(8), width: px(if lay.phone { 230.0 } else { 260.0 }), flex_shrink: 0.0, ..default() })).with_children(|right| {
            right.spawn(text(ga, "Pfade des Aufstiegs", FontKind::Title, 20.0, GOLD_HI));
            right.spawn(text(ga, "Ab Stufe 40 wählt Ihr bei Gildenmeisterin Odila in Kohlstatt einen zweiten Weg – zusätzlich zu Eurem Weg der Meisterschaft.", FontKind::Body, 15.0, PARCH));
            right.spawn(text(ga, "Jeder Pfad bringt einen eigenen Talentbaum und drei neue Zauber. Punkte gibt es für jede Stufe ab 40 und für jede zweite Glutstufe.", FontKind::Ui, 13.5, PARCH_DIM));
        });
        return;
    }
    let taken = if asc { c.ascent } else { c.spec };
    let Some(way) = taken else {
        // (no way yet: the three of the class, side by side, and where they are learned)
        body.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(10), flex_grow: 1.0, min_width: px(0), ..default() }).with_children(|row| {
            for w in specs::of_class(c.class) {
                // (the short card: the page is narrower than the choice screen, and the long one was cut off on the tablet)
                super::specs::spec_card(row, ga, icons, images, c, stats, w, false, false, None);
            }
        });
        body.spawn(lay.scroll(1, Node { row_gap: px(8), width: px(if lay.phone { 230.0 } else { 260.0 }), flex_shrink: 0.0, ..default() })).with_children(|right| {
            right.spawn(text(ga, "Wege der Meisterschaft", FontKind::Title, 20.0, GOLD_HI));
            let when = if c.level < UNLOCK_LEVEL {
                format!("Ab Stufe {UNLOCK_LEVEL} wählt Ihr einen der drei Wege Eurer Klasse – bei Gildenmeisterin Odila in Kohlstatt.")
            } else {
                "Gildenmeisterin Odila in Kohlstatt lehrt Euch jetzt einen der drei Wege. Die erste Wahl kostet nichts.".to_string()
            };
            right.spawn(text(ga, when, FontKind::Body, 15.0, PARCH));
            right.spawn(text(ga, "Jeder Weg bringt einen eigenen Talentbaum mit eigenen Punkten und drei neue Fertigkeiten. Punkte gibt es für jede Stufe ab 30, die ersten heroischen Siege in sechs Dungeons und die Meilensteine des Glutpfads.", FontKind::Ui, 13.5, PARCH_DIM));
        });
        return;
    };
    let d = way.def();
    let list = spec_tree(c, asc);
    let (spent, total, left) = if asc { (c.ascent_points_spent(), c.ascent_points(), c.ascent_points_left()) } else { (c.spec_points_spent(), c.spec_points(), c.spec_points_left()) };
    let sel_t = list[cur.min(list.len() - 1)];
    let icon = ((lay.bh - 90.0) / 5.0 - 22.0).clamp(32.0, 54.0);
    let cell = icon + 16.0;
    body.spawn((
        Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(5), padding: UiRect::axes(px(12), px(8)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(12)), flex_shrink: 0.0, ..default() },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.28)),
        BorderColor::all(GOLD.with_alpha(0.6)),
    ))
    .with_children(|g| {
        g.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(8), align_items: AlignItems::Center, ..default() }).with_children(|h| {
            h.spawn((ImageNode::new(icons.get(images, d.glyph, c.class.color(), false)), Node { width: px(26), height: px(26), ..default() }));
            h.spawn(text(ga, format!("{}  ·  {spent}", d.name), FontKind::Title, 18.0, GOLD_HI));
        });
        g.spawn(text(ga, "Links: Punkte im Baum, ab denen die Reihe offen ist", FontKind::Ui, 11.5, MUTED));
        for row in 0..5u32 {
            let open = spent >= specs::row_requirement(row);
            g.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(6), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                // (how many points the tier asks for, at its side)
                r.spawn((Node { width: px(18), justify_content: JustifyContent::Center, ..default() },)).with_children(|n| {
                    n.spawn(text(ga, format!("{}", specs::row_requirement(row)), FontKind::Bold, 12.0, if open { GOLD } else { MUTED }));
                });
                for col in 0..3u32 {
                    match list.iter().enumerate().find(|(_, t)| t.row == row && t.col == col) {
                        Some((i, t)) => {
                            let rank = c.talent_rank(t.id);
                            let req_ok = t.req.and_then(talents::talent).is_none_or(|q| c.talent_rank(q.id) >= q.max_rank);
                            let live = open && req_ok;
                            let sel = i == cur;
                            r.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, width: px(cell), ..default() }, crate::touch::Tappable::Select(crate::touch::TapScope::Menu, i)))
                                .with_children(|cell| {
                                    let ring = if rank >= t.max_rank { GOLD_HI } else if rank > 0 { GREEN } else if live { Color::srgba(1.0, 1.0, 1.0, 0.3) } else { Color::srgba(1.0, 1.0, 1.0, 0.08) };
                                    // (a talent that teaches an ability shows that ability's own sign, see `Icons::talent`)
                                    let img = icons.talent(images, t, !live && rank == 0);
                                    icon_box(cell, img, if matches!(t.effect, talents::TalentEffect::Grants(_)) { icon + 4.0 } else { icon }, sel, ring);
                                    cell.spawn(text(ga, format!("{}/{}", rank, t.max_rank), FontKind::Bold, 13.5, if rank == t.max_rank { GOLD_HI } else if rank > 0 { GREEN } else if live { PARCH_DIM } else { MUTED }));
                                });
                        }
                        None => {
                            r.spawn(Node { width: px(cell), height: px(10), ..default() });
                        }
                    }
                }
            });
        }
    });
    body.spawn(lay.scroll(1, Node { row_gap: px(8), flex_grow: 1.0, min_width: px(0), ..default() })).with_children(|right| {
        let t = sel_t;
        right.spawn(text(ga, t.name, FontKind::Title, 22.0, t.school.color()));
        right.spawn(text(
            ga,
            format!("{} · Reihe {} · ab {} Punkten · Rang {}/{}", d.name, t.row + 1, specs::row_requirement(t.row), c.talent_rank(t.id), t.max_rank),
            FontKind::Bold,
            14.0,
            PARCH_DIM,
        ));
        right.spawn(text(ga, t.desc, FontKind::Body, 17.0, PARCH));
        // (what it rests on, always shown, not only when it bars the way)
        if let Some(q) = t.req.and_then(talents::talent) {
            let have = c.talent_rank(q.id);
            right.spawn(text(
                ga,
                format!("Setzt voraus: {} ({}/{})", q.name, have, q.max_rank),
                FontKind::Ui,
                14.0,
                if have >= q.max_rank { GREEN } else { Color::srgb(1.0, 0.7, 0.45) },
            ));
        }
        if let talents::TalentEffect::Grants(ab) = t.effect {
            let ad = crate::data::abilities::def(ab);
            right.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(8), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                icon_box(r, icons.ability(images, ad, c.talent_rank(t.id) == 0), 40.0, false, Color::NONE);
                r.spawn(text(ga, format!("Neue Fertigkeit: {}", ad.name), FontKind::Bold, 15.0, GOLD_HI));
            });
            right.spawn(text(ga, super::specs::skill_text(ab, stats, c.class), FontKind::Ui, 14.0, PARCH_DIM));
        }
        if let Some(why) = specs::blocked(t, |id| c.talent_rank(id), spent, left.max(1)) {
            if c.talent_rank(t.id) < t.max_rank {
                right.spawn(text(ga, why, FontKind::Ui, 15.0, Color::srgb(1.0, 0.5, 0.42)));
            }
        }
        right.spawn(card()).with_children(|k| {
            k.spawn(text(ga, format!("{} · {}", d.name, d.role), FontKind::Title, 16.0, GOLD));
            k.spawn(text(ga, d.blurb, FontKind::Ui, 14.0, PARCH_DIM));
            if asc {
                k.spawn(text(
                    ga,
                    format!(
                        "Verteilt: {spent} von {total}. Punkte aus Stufen ab 40: {}, aus Glutstufen: {}. Wechseln bei Gildenmeisterin Odila.",
                        c.level.min(crate::data::quests::MAX_LEVEL).saturating_sub(crate::data::ascents::UNLOCK_LEVEL - 1),
                        total.saturating_sub(c.level.min(crate::data::quests::MAX_LEVEL).saturating_sub(crate::data::ascents::UNLOCK_LEVEL - 1))
                    ),
                    FontKind::Ui,
                    14.5,
                    PARCH_DIM,
                ));
                return;
            }
            let heroic = (c.dungeons.iter().filter(|r| r.heroic > 0).count() as u32).min(specs::HEROIC_HALLS);
            let best = c.dungeons.iter().map(|r| r.best).max().unwrap_or(0);
            let path = specs::PATH_MILESTONES.iter().filter(|m| best >= **m).count();
            k.spawn(text(
                ga,
                format!(
                    "Verteilt: {spent} von {total}. Punkte aus Stufen ab 30: {}, heroischen Erstsiegen: {heroic} von {}, Glutpfad-Meilensteinen (Stufe 2, 4, 6, 8, 10): {path}. Wechseln bei Gildenmeisterin Odila.",
                    c.level.saturating_sub(UNLOCK_LEVEL - 1),
                    specs::HEROIC_HALLS
                ),
                FontKind::Ui,
                14.5,
                PARCH_DIM,
            ));
        });
    });
}

fn draw_quests(body: &mut ChildSpawnerCommands, ga: &GameAssets, icons: &mut Icons, images: &mut Assets<Image>, c: &Character, cur: usize, lay: &Lay) {
    let follow = lay.follow;
    body.spawn(lay.scroll(0, Node { row_gap: px(3), width: px(if lay.phone { 340.0 } else { 380.0 }), flex_shrink: 0.0, ..default() })).with_children(|l| {
        if c.quests.is_empty() {
            l.spawn(text(ga, "Keine aktiven Quests. Sucht nach gelben Ausrufezeichen!", FontKind::Body, 17.0, PARCH_DIM));
        }
        let mut last_zone = None;
        for (i, aq) in c.quests.iter().enumerate() {
            let d = qdata::def(aq.id);
            if last_zone != Some(d.zone) {
                last_zone = Some(d.zone);
                l.spawn((Node { margin: UiRect::top(px(if i == 0 { 0 } else { 6 })), ..default() }, text(ga, format!("Akt {} · {}", ["I", "II", "III", "IV", "V"][(d.zone.act().0 as usize).clamp(1, 5) - 1], d.zone.name()), FontKind::Title, 15.0, GOLD)));
            }
            let sel = i == cur;
            let ready = crate::quests::objectives_done(c, aq.id);
            l.spawn((
                Node { flex_direction: FlexDirection::Row, column_gap: px(8), align_items: AlignItems::Center, padding: UiRect::axes(px(10), px(8)), border_radius: BorderRadius::all(px(10)), flex_shrink: 0.0, ..default() },
                BackgroundColor(if sel { GOLD.with_alpha(0.18) } else { Color::NONE }),
                crate::touch::Tappable::Select(crate::touch::TapScope::Menu, i),
            ))
            .insert_if(ScrollTarget, || sel && follow)
            .with_children(|row| {
                row.spawn(text(ga, format!("[{}]", d.level), FontKind::Bold, 15.0, difficulty_color(d.level, c.level)));
                row.spawn(text(ga, if d.story { format!("◆ {}", d.name) } else { d.name.to_string() }, FontKind::Bold, 16.0, if ready { GREEN } else if d.daily { DAILY } else { PARCH }));
                // (said in words at the row's end: a lone dot after the name read as a stray mark, not as "followed")
                let note = match (ready, c.tracked == Some(aq.id)) {
                    (true, _) => Some(("abgeben", GREEN)),
                    (false, true) => Some(("verfolgt", GOLD_HI)),
                    _ if d.daily => Some(("täglich", DAILY)),
                    _ => None,
                };
                if let Some((word, col)) = note {
                    row.spawn(Node { flex_grow: 1.0, ..default() });
                    row.spawn(text(ga, word, FontKind::Ui, 13.0, col));
                }
            });
        }
    });
    body.spawn(lay.scroll(1, Node { row_gap: px(8), flex_grow: 1.0, min_width: px(0), ..default() })).with_children(|right| {
        let Some(aq) = c.quests.get(cur.min(c.quests.len().saturating_sub(1))) else { return };
        let d = qdata::def(aq.id);
        right.spawn(text(ga, d.name, FontKind::Title, 26.0, if d.daily { DAILY } else { GOLD_HI }));
        let kind = if d.daily { " · Tagesquest" } else { "" };
        right.spawn(text(ga, format!("{} · Stufe {} · bei {}{kind}", d.zone.name(), d.level, crate::data::npcs::def(d.turnin).name), FontKind::Ui, 14.0, PARCH_DIM));
        right.spawn(text(ga, d.text, FontKind::Body, 17.0, PARCH));
        right.spawn(text(ga, "Ziele", FontKind::Title, 18.0, GOLD));
        right.spawn(text(ga, d.summary, FontKind::Body, 15.0, PARCH_DIM));
        for (i, o) in d.objs.iter().enumerate() {
            let n = crate::quests::objective_progress(c, aq.id, i);
            let max = o.count();
            right.spawn(text(ga, format!("{} {}  {}/{}", if n >= max { "◆" } else { "◇" }, o.label(), n, max), FontKind::Ui, 16.0, if n >= max { GREEN } else { PARCH }));
        }
        right.spawn(text(ga, "Belohnung", FontKind::Title, 18.0, GOLD));
        let mut reward = format!("{} EP   ·   {}", qdata::quest_xp(d), money_str(d.gold as u64));
        if d.marks > 0 {
            reward += &format!("   ·   {} Glutmarken", d.marks);
        }
        let rep = qdata::rep_reward(d);
        if rep > 0 {
            reward += &format!("   ·   {rep} Ruf ({})", qdata::rep_faction(d));
        }
        right.spawn(text(ga, reward, FontKind::Ui, 15.0, PARCH));
        let items = crate::quests::reward_items(aq.id, c);
        if !items.is_empty() {
            right.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(8), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                if matches!(d.reward, Reward::Choice(_)) {
                    r.spawn(text(ga, "Wählt eines:", FontKind::Ui, 14.0, PARCH_DIM));
                }
                for it in &items {
                    icon_box(r, item_icon(icons, images, it), 46.0, false, it.rarity.color());
                }
            });
        }
        if d.reward == Reward::Mount {
            right.spawn(text(ga, "Reittier: Glutross", FontKind::Bold, 15.0, GOLD_HI));
        }
        let _ = Obj::Talk { npc: d.giver, label: "" };
    });
}

/// The stable's page: every steed, those in the hero's stable first in colour; the chosen one's pace, how quickly it
/// comes and where it is to be had. The saddled one is the one that comes when called.
fn draw_mounts(body: &mut ChildSpawnerCommands, ga: &GameAssets, icons: &mut Icons, images: &mut Assets<Image>, c: &Character, cur: usize, lay: &Lay) {
    use crate::data::mounts::{self, MOUNTS};
    let cur = cur.min(MOUNTS.len() - 1);
    let follow = lay.follow;
    let saddled = mounts::active(c).id;
    body.spawn(lay.scroll(0, Node { row_gap: px(3), width: px(if lay.phone { 330.0 } else { 380.0 }), flex_shrink: 0.0, ..default() })).with_children(|l| {
        for (i, m) in MOUNTS.iter().enumerate() {
            let sel = i == cur;
            let own = mounts::owns(c, m);
            let on = own && m.id == saddled;
            l.spawn((
                Node { flex_direction: FlexDirection::Row, column_gap: px(10), align_items: AlignItems::Center, padding: UiRect::axes(px(10), px(8)), border_radius: BorderRadius::all(px(10)), border: UiRect::all(px(1.5)), flex_shrink: 0.0, ..default() },
                BackgroundColor(if sel { GOLD.with_alpha(0.18) } else { Color::NONE }),
                BorderColor::all(if on { GOLD_HI.with_alpha(0.8) } else { Color::NONE }),
                crate::touch::Tappable::Select(crate::touch::TapScope::Menu, i),
            ))
            .insert_if(ScrollTarget, || sel && follow)
            .with_children(|row| {
                let ic = icons.get(images, crate::data::abilities::Glyph::Paw, if own { GOLD_HI } else { Color::srgb(0.42, 0.4, 0.48) }, false);
                row.spawn((ImageNode::new(ic), Node { width: px(28), height: px(28), flex_shrink: 0.0, ..default() }));
                row.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|t| {
                    t.spawn(text(ga, m.name, FontKind::Bold, 16.5, if on { GOLD_HI } else if own { PARCH } else { MUTED }));
                    let state = if on {
                        "gesattelt".to_string()
                    } else if own {
                        "im Stall".to_string()
                    } else if m.price == 0 {
                        "Miras Lohn in Rußwacht".to_string()
                    } else {
                        format!("{}  ·  ab Stufe {}", money_str(m.price), m.level)
                    };
                    t.spawn(text(ga, format!("{}  ·  {state}", mounts::pace(m)), FontKind::Ui, 13.0, if on { GOLD } else { PARCH_DIM }));
                });
            });
        }
    });
    body.spawn(lay.scroll(1, Node { row_gap: px(8), flex_grow: 1.0, min_width: px(0), ..default() })).with_children(|right| {
        let m = &MOUNTS[cur];
        let own = mounts::owns(c, m);
        right.spawn(text(ga, m.name, FontKind::Title, 24.0, GOLD_HI));
        right.spawn(text(ga, format!("{}  ·  kommt in {:.1} s  ·  ab Stufe {}", mounts::pace(m), m.call, m.level).replace('.', ","), FontKind::Ui, 15.0, PARCH_DIM));
        right.spawn(text(ga, m.desc, FontKind::Body, 15.0, PARCH));
        let (line, col) = if own && m.id == saddled {
            ("Gesattelt: dieses Tier kommt, wenn Ihr Euer Reittier ruft.".to_string(), GREEN)
        } else if own {
            ("In Eurem Stall. A sattelt es: danach kommt es, wenn Ihr ruft.".to_string(), PARCH)
        } else if m.price == 0 {
            ("Das Glutross gibt Kutscherin Mira in Rußwacht als Lohn (ab Stufe 10).".to_string(), PARCH_DIM)
        } else {
            (format!("Zu kaufen im Stall jedes Kutschers für {} (ab Stufe {}).", money_str(m.price), m.level), PARCH_DIM)
        };
        right.spawn(text(ga, line, FontKind::Ui, 15.0, col));
        right.spawn(text(ga, "Sitzt Ihr gerade auf einem anderen Tier, kommt das gesattelte beim nächsten Rufen. Im Koop reitet Spieler 2 dasselbe Tier wie Spieler 1.", FontKind::Body, 13.5, PARCH_DIM));
    });
}

/// The crafting page: the recipes (a window of them about the cursor), and the chosen one's needs and product; the
/// pouch of materials.
fn draw_craft(body: &mut ChildSpawnerCommands, ga: &GameAssets, c: &Character, cur: usize, lay: &Lay) {
    use crate::data::crafting::{recipes, Make, Mat};
    let all = recipes();
    let cur = cur.min(all.len() - 1);
    let follow = lay.follow;
    body.spawn(lay.scroll(0, Node { row_gap: px(2), width: px(if lay.phone { 370.0 } else { 410.0 }), flex_shrink: 0.0, ..default() })).with_children(|l| {
        for (i, r) in all.iter().enumerate() {
            let sel = i == cur;
            let ok = crate::craft::can_make(c, r).is_ok();
            let locked = c.craft < r.skill;
            let col = if locked { MUTED } else if ok { GREEN } else { PARCH };
            l.spawn((
                Node { flex_direction: FlexDirection::Row, column_gap: px(8), align_items: AlignItems::Center, padding: UiRect::axes(px(10), px(7)), border_radius: BorderRadius::all(px(10)), flex_shrink: 0.0, ..default() },
                BackgroundColor(if sel { GOLD.with_alpha(0.18) } else { Color::NONE }),
                crate::touch::Tappable::Select(crate::touch::TapScope::Menu, i),
            ))
            .insert_if(ScrollTarget, || sel && follow)
            .with_children(|row| {
                row.spawn(text(ga, r.group.name(), FontKind::Ui, 13.5, PARCH_DIM));
                row.spawn(text(ga, r.name.clone(), FontKind::Bold, 16.0, col));
                if locked {
                    row.spawn(text(ga, format!("ab {}", r.skill), FontKind::Ui, 13.0, MUTED));
                }
            });
        }
    });
    body.spawn(lay.scroll(1, Node { row_gap: px(8), flex_grow: 1.0, min_width: px(0), ..default() })).with_children(|right| {
        let r = &all[cur];
        right.spawn(text(ga, r.name.clone(), FontKind::Title, 24.0, GOLD_HI));
        right.spawn(text(ga, format!("{} · benötigt Handwerk {}", r.group.name(), r.skill), FontKind::Ui, 14.0, PARCH_DIM));
        right.spawn(text(ga, "Zutaten", FontKind::Title, 17.0, GOLD));
        for (m, n) in &r.needs {
            let have = c.mat(*m);
            right.spawn(text(ga, format!("{} {n}× {}   (vorhanden: {have} · {})", if have >= *n { "✓" } else { "•" }, m.name(), m.whence()), FontKind::Ui, 15.0, if have >= *n { GREEN } else { PARCH }));
        }
        right.spawn(text(ga, "Ergebnis", FontKind::Title, 17.0, GOLD));
        let what = match r.makes {
            Make::Potion(_, tier, n) => format!("{n}× {}", crate::data::items::potion(match r.makes { Make::Potion(k, ..) => k, _ => unreachable!() }, tier).name),
            Make::Elixir(_, p, n) => format!("{n}× Elixier: {:.0} % für 20 Minuten", p * 100.0),
            Make::Food(n) => format!("{n}× Essen (Wohlgenährt: +5 % Ausdauer)"),
            Make::Gear(slot, t) => {
                let (lvl, rar) = crate::data::crafting::gear_tier(t);
                format!("{} für Eure Klasse · Stufe {lvl} · {}", slot.name(), ["ungewöhnlich", "selten", "episch"][rar as usize])
            }
        };
        right.spawn(text(ga, what, FontKind::Ui, 15.0, PARCH));
        if let Err(e) = crate::craft::can_make(c, r) {
            right.spawn(text(ga, e, FontKind::Ui, 14.0, Color::srgb(1.0, 0.55, 0.45)));
        }
        right.spawn(text(ga, "Materialbeutel", FontKind::Title, 17.0, GOLD));
        right.spawn(Node { flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, column_gap: px(14), row_gap: px(4), ..default() }).with_children(|w| {
            for m in Mat::ALL {
                let n = c.mat(m);
                w.spawn(text(ga, format!("{} {}", m.name(), n), FontKind::Ui, 14.0, if n > 0 { PARCH } else { MUTED }));
            }
        });
        right.spawn(text(ga, "Kräuter, Erze und Holz findet Ihr überall in der Welt (auf der Minikarte als farbige Punkte). Je höher Euer Handwerk, desto mehr bringt jedes Sammeln. Glutkristalle gibt es in den Dungeons.", FontKind::Body, 14.0, PARCH_DIM));
    });
}

/// The world map's frame (a finger drags and pinches it).
#[derive(Component)]
struct MapView;
/// The map itself, moved and sized by [`update_map`].
#[derive(Component)]
struct MapCanvas;
/// A label shown only from this zoom on (so that the whole land is not a heap of names).
#[derive(Component)]
struct MinZoom(f32);

const MAP_ZOOM: (f32, f32) = (1.25, 5.0);

/// A land's name on the map (it grows with the zoom).
#[derive(Component)]
struct ZoneName;

fn zone_font(zoom: f32) -> f32 {
    13.5 + 8.0 * ((zoom - 1.25) / 1.3).clamp(0.0, 1.0)
}

/// Where the map lies in its frame (left, top, side; logical pixels) for this middle and zoom.
fn map_place(center: Vec2, zoom: f32, vw: f32, vh: f32) -> (f32, f32, f32) {
    let size = vh * zoom;
    let cx = (center.x + WORLD_HALF) / (WORLD_HALF * 2.0) * size;
    let cy = (center.y + WORLD_HALF) / (WORLD_HALF * 2.0) * size;
    (vw * 0.5 - cx, vh * 0.5 - cy, size)
}

/// Keep as much land in the frame as there can be.
fn map_clamp(center: Vec2, zoom: f32, vw: f32, vh: f32) -> Vec2 {
    let half_y = WORLD_HALF / zoom;
    let half_x = WORLD_HALF * vw / (vh * zoom);
    let cl = |v: f32, half: f32| if half >= WORLD_HALF { 0.0 } else { v.clamp(-WORLD_HALF + half, WORLD_HALF - half) };
    Vec2::new(cl(center.x, half_x), cl(center.y, half_y))
}

/// A thing on the map at a place of the world, `w` × `h` large and centred there (its size does not grow with the
/// zoom).
fn pin(p: Vec2, w: f32, h: f32) -> Node {
    let x = (p.x + WORLD_HALF) / (WORLD_HALF * 2.0) * 100.0;
    let y = (p.y + WORLD_HALF) / (WORLD_HALF * 2.0) * 100.0;
    Node {
        position_type: PositionType::Absolute,
        left: percent(x),
        top: percent(y),
        width: px(w),
        height: px(h),
        margin: UiRect { left: px(-w * 0.5), top: px(-h * 0.5), ..default() },
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

/// A name to the right of a pin.
fn pin_label(p: Vec2, gap: f32) -> Node {
    Node { width: px(240), justify_content: JustifyContent::FlexStart, margin: UiRect { left: px(gap), top: px(-12.0), ..default() }, ..pin(p, 0.0, 24.0) }
}

#[allow(clippy::too_many_arguments)]
fn draw_map(body: &mut ChildSpawnerCommands, ga: &GameAssets, c: &Character, map: &MapImage, player: Option<(Vec3, f32)>, ms: &MenuState, lay: &Lay, touch: bool) {
    let shadow = TextShadow { offset: Vec2::new(1.5, 1.5), color: Color::srgba(0.0, 0.0, 0.0, 0.95) };
    let zoom = ms.map_zoom;
    let show = |min: f32| if zoom >= min { Display::Flex } else { Display::None };
    let (vw, vh) = (lay.bw - 4.0, lay.bh - 4.0);
    let center = map_clamp(ms.map_center, zoom, vw, vh);
    let (left, top, size) = map_place(center, zoom, vw, vh);
    body.spawn((
        Node { flex_grow: 1.0, height: percent(100), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(14)), overflow: Overflow::clip(), ..default() },
        BackgroundColor(Color::srgb(0.137, 0.373, 0.549)),
        BorderColor::all(GOLD.with_alpha(0.8)),
        MapView,
        crate::touch::Draggable,
    ))
    .with_children(|v| {
        // (Emberdawn: the waypoint sight in the middle: the town under it is where A travels)
        v.spawn((
            Node { position_type: PositionType::Absolute, left: percent(50), top: percent(50), margin: UiRect { left: px(-11), top: px(-11), ..default() }, width: px(22), height: px(22), border: UiRect::all(px(2)), border_radius: BorderRadius::MAX, ..default() },
            BorderColor::all(GOLD_HI.with_alpha(0.9)),
            ZIndex(20),
        ));
        v.spawn((Node { position_type: PositionType::Absolute, left: px(left), top: px(top), width: px(size), height: px(size), ..default() }, MapCanvas)).with_children(|m| {
            m.spawn((ImageNode::new(map.0.clone()), Node { width: percent(100), height: percent(100), ..default() }));
            // quest areas (round where the open objectives really are; they grow with the map)
            for aq in &c.quests {
                let tracked = c.tracked == Some(aq.id);
                for (center, r) in crate::quests::objective_areas(c, aq.id) {
                    let f = r / (WORLD_HALF * 2.0) * 100.0;
                    let x = (center.x + WORLD_HALF) / (WORLD_HALF * 2.0) * 100.0;
                    let y = (center.y + WORLD_HALF) / (WORLD_HALF * 2.0) * 100.0;
                    m.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: percent(x - f),
                            top: percent(y - f),
                            width: percent(f * 2.0),
                            height: percent(f * 2.0),
                            min_width: px(10),
                            min_height: px(10),
                            border_radius: BorderRadius::MAX,
                            border: UiRect::all(px(if tracked { 2.5 } else { 1.5 })),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1.0, 0.8, 0.2, if tracked { 0.24 } else { 0.1 })),
                        BorderColor::all(Color::srgba(1.0, 0.85, 0.3, if tracked { 1.0 } else { 0.7 })),
                    ));
                }
            }
            // the lands' names
            // (a little north of the middle, where the town usually is; small when the whole land is seen)
            for zc in &ZONE_CENTERS {
                m.spawn(Node { flex_direction: FlexDirection::Column, ..pin(zc.center - Vec2::new(0.0, 110.0), 300.0, 50.0) }).with_children(|l| {
                    // (on a soft dark band: white names on the snow of the north and the sand of the waste were lost)
                    l.spawn((
                        Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: UiRect::axes(px(10), px(2)), border_radius: BorderRadius::all(px(10)), ..default() },
                        BackgroundColor(Color::srgba(0.04, 0.033, 0.028, 0.38)),
                    ))
                    .with_children(|band| {
                        band.spawn((text(ga, zc.zone.name(), FontKind::Title, zone_font(zoom), PARCH.with_alpha(0.95)), shadow, ZoneName));
                        band.spawn((text(ga, zc.zone.levels(), FontKind::Bold, 14.0, Color::srgb(0.95, 0.85, 0.6)), shadow, Node { display: show(1.6), ..default() }, MinZoom(1.6)));
                    });
                });
            }
            // places found
            for lm in LANDMARKS {
                if c.landmarks.iter().any(|n| n == lm.name) && !HUBS.iter().any(|h| h.name == lm.name) {
                    m.spawn((Node { display: show(3.2), ..pin(lm.pos, 220.0, 22.0) }, MinZoom(3.2))).with_children(|l| {
                        l.spawn((text(ga, lm.name, FontKind::Ui, 14.0, Color::srgb(0.92, 0.88, 0.8)), shadow));
                    });
                }
            }
            // spirit healers
            for sp in SPIRIT_HEALERS {
                m.spawn((Node { display: show(2.2), border_radius: BorderRadius::MAX, border: UiRect::all(px(1.5)), ..pin(*sp, 10.0, 10.0) }, BackgroundColor(Color::srgb(0.55, 0.85, 1.0)), BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.7)), MinZoom(2.2)));
            }
            // the dungeons' gates
            for d in crate::data::dungeons::DUNGEONS.iter() {
                m.spawn((
                    Node { display: show(1.5), border: UiRect::all(px(2)), ..pin(d.entrance, 15.0, 15.0) },
                    BackgroundColor(Color::srgb(0.55, 0.25, 0.75)),
                    BorderColor::all(Color::srgb(1.0, 0.8, 0.4)),
                    UiTransform { rotation: Rot2::radians(std::f32::consts::FRAC_PI_4), ..default() },
                    MinZoom(1.5),
                ));
                m.spawn((Node { display: show(3.0), ..pin_label(d.entrance, 13.0) }, MinZoom(3.0))).with_children(|l| {
                    l.spawn((text(ga, d.name, FontKind::Bold, 14.0, Color::srgb(0.92, 0.78, 1.0)), shadow));
                });
            }
            // towns
            for h in &HUBS {
                let known = c.hubs.contains(&h.id);
                m.spawn((
                    Node { border: UiRect::all(px(2)), border_radius: BorderRadius::MAX, ..pin(h.pos, 16.0, 16.0) },
                    BackgroundColor(if known { GOLD_HI } else { MUTED }),
                    BorderColor::all(Color::srgb(0.2, 0.12, 0.05)),
                ));
                m.spawn((Node { display: show(1.7), ..pin_label(h.pos, 13.0) }, MinZoom(1.7))).with_children(|l| {
                    l.spawn((text(ga, h.name, FontKind::Bold, 16.0, if known { Color::srgb(1.0, 0.93, 0.75) } else { PARCH_DIM }), shadow));
                });
            }
            // the tower
            m.spawn((Node { display: show(1.7), ..pin(TOWER_POS, 200.0, 24.0) }, MinZoom(1.7))).with_children(|l| {
                l.spawn((text(ga, "Rußturm", FontKind::Title, 15.0, Color::srgb(0.88, 0.66, 1.0)), shadow));
            });
            // quest givers
            for npc in crate::data::npcs::NPCS {
                let ready = !crate::quests::turnins(c, npc.id).is_empty();
                let offer = !crate::quests::offers(c, npc.id).is_empty();
                if ready || offer {
                    let p = crate::data::npcs::pos(npc.id);
                    m.spawn(Node { margin: UiRect { left: px(-11.0), top: px(-34.0), ..default() }, ..pin(p, 22.0, 26.0) }).with_children(|l| {
                        l.spawn((text(ga, if ready { "?" } else { "!" }, FontKind::Bold, 22.0, Color::srgb(1.0, 0.85, 0.2)), shadow));
                    });
                }
            }
            // the hero
            if let Some((p, yaw)) = player {
                if p.x < 1200.0 {
                    let at = Vec2::new(p.x, p.z);
                    m.spawn((Node { border: UiRect::all(px(2.5)), border_radius: BorderRadius::MAX, ..pin(at, 34.0, 34.0) }, BackgroundColor(Color::srgba(1.0, 0.9, 0.4, 0.18)), BorderColor::all(Color::srgb(1.0, 0.92, 0.45))));
                    m.spawn((pin(at, 30.0, 30.0), UiTransform { rotation: Rot2::radians(-yaw + std::f32::consts::PI), ..default() })).with_children(|a| {
                        a.spawn((text(ga, "▲", FontKind::Bold, 22.0, Color::srgb(1.0, 0.95, 0.45)), shadow));
                    });
                }
            }
        });
        // zoom with a thumb
        if touch {
            v.spawn(Node { position_type: PositionType::Absolute, right: px(10), top: px(10), flex_direction: FlexDirection::Column, row_gap: px(10), ..default() }).with_children(|z| {
                for (label, b) in [("+", Btn::RT), ("−", Btn::LT), ("◎", Btn::Y)] {
                    z.spawn((
                        Node { width: px(50), height: px(50), border_radius: BorderRadius::MAX, border: UiRect::all(px(1.5)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                        BackgroundColor(Color::srgba(0.096, 0.079, 0.067, 0.9)),
                        BorderColor::all(GOLD.with_alpha(0.8)),
                        crate::touch::Tappable::Press(b),
                    ))
                    .with_children(|t| {
                        if b == Btn::Y {
                            // (a crosshair: back to the hero)
                            t.spawn((Node { width: px(22), height: px(22), border_radius: BorderRadius::MAX, border: UiRect::all(px(2.5)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, BorderColor::all(GOLD_HI)))
                                .with_children(|r| {
                                    r.spawn((Node { width: px(7), height: px(7), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(GOLD_HI)));
                                });
                        } else {
                            t.spawn(text(ga, label, FontKind::Bold, 26.0, GOLD_HI));
                        }
                    });
                }
            });
        }
        // what the marks mean
        if ms.map_legend {
            v.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(10),
                    bottom: px(10),
                    right: px(if touch { 70.0 } else { 10.0 }),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    align_items: AlignItems::Center,
                    column_gap: px(16),
                    row_gap: px(4),
                    padding: UiRect::axes(px(12), px(7)),
                    border_radius: BorderRadius::all(px(12)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.064, 0.052, 0.045, 0.82)),
            ))
            .with_children(|l| {
                let mut item = |m: Mark, what: &str| {
                    l.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(7), align_items: AlignItems::Center, ..default() }).with_children(|i| {
                        mark(i, ga, m, 13.0);
                        i.spawn(text(ga, what, FontKind::Ui, 14.0, PARCH));
                    });
                };
                item(Mark::Dot(GOLD_HI), "Stadt");
                item(Mark::Diamond(Color::srgb(0.55, 0.25, 0.75)), "Dungeon");
                item(Mark::Glyph("!", Color::srgb(1.0, 0.85, 0.2)), "Quest");
                item(Mark::Glyph("?", Color::srgb(1.0, 0.85, 0.2)), "Abgeben");
                item(Mark::Ring(Color::srgb(1.0, 0.85, 0.3)), "Questgebiet");
                item(Mark::Dot(Color::srgb(0.55, 0.85, 1.0)), "Geisterheiler");
                item(Mark::Glyph("▲", Color::srgb(1.0, 0.95, 0.45)), "Ihr");
            });
        }
    });
}

/// Zoom with the triggers (a tap on + or − steps), move with the stick or the cross, Y back to the hero, X shows the
/// legend.
fn map_input(controls: &mut Controls, ms: &mut MenuState, hero: Option<Vec3>, dt: f32) {
    let _ = controls.take_nav();
    let dt = dt.min(0.05);
    let z0 = ms.map_zoom;
    if controls.take(Btn::RT) {
        ms.map_zoom *= 1.4;
    } else if controls.pressed(Btn::RT) {
        ms.map_zoom *= (1.5 * dt).exp();
    }
    if controls.take(Btn::LT) {
        ms.map_zoom /= 1.4;
    } else if controls.pressed(Btn::LT) {
        ms.map_zoom /= (1.5 * dt).exp();
    }
    ms.map_zoom = ms.map_zoom.clamp(MAP_ZOOM.0, MAP_ZOOM.1);
    let mut pan = controls.move_axis;
    for (b, d) in [(Btn::Up, Vec2::Y), (Btn::Down, -Vec2::Y), (Btn::Left, -Vec2::X), (Btn::Right, Vec2::X)] {
        if controls.pressed(b) {
            pan += d;
        }
    }
    if pan.length() > 0.15 {
        let speed = WORLD_HALF * 2.0 / ms.map_zoom * 0.7;
        ms.map_center += Vec2::new(pan.x, -pan.y).clamp_length_max(1.0) * speed * dt;
    }
    if controls.take(Btn::Y) {
        if let Some(p) = hero.filter(|p| p.x < 1200.0) {
            ms.map_center = Vec2::new(p.x, p.z);
        }
    }
    if controls.take(Btn::X) {
        ms.map_legend = !ms.map_legend;
        ms.dirty = true;
    }
    // (names come and go with the zoom: see `update_map`)
    let _ = z0;
}

/// Lay the map where its middle and zoom say (a finger drags and pinches it), without building it anew.
#[allow(clippy::type_complexity)]
fn update_map(
    mut ms: ResMut<MenuState>,
    drag: Res<crate::touch::TouchDrag>,
    views: Query<(Entity, &ComputedNode, &UiGlobalTransform), With<MapView>>,
    mut canvas: Query<&mut Node, (With<MapCanvas>, Without<MinZoom>)>,
    mut pins: Query<(&MinZoom, &mut Node), Without<MapCanvas>>,
    mut names: Query<&mut TextFont, With<ZoneName>>,
    mut last: Local<f32>,
) {
    let Ok((view, vn, vtf)) = views.single() else { return };
    let inv = vn.inverse_scale_factor;
    let vs = vn.size() * inv - Vec2::splat(4.0);
    if vs.min_element() <= 1.0 {
        return;
    }
    let ms = ms.bypass_change_detection();
    if drag.target == Some(view) {
        if drag.pinch != 1.0 {
            ms.map_zoom = (ms.map_zoom * drag.pinch).clamp(MAP_ZOOM.0, MAP_ZOOM.1);
        }
        let k = vtf.matrix2.y_axis.length().max(1e-3);
        let d = drag.delta * inv / k;
        ms.map_center -= d / (vs.y * ms.map_zoom) * WORLD_HALF * 2.0;
    }
    ms.map_center = map_clamp(ms.map_center, ms.map_zoom, vs.x, vs.y);
    let (l, t, s) = map_place(ms.map_center, ms.map_zoom, vs.x, vs.y);
    for mut n in &mut canvas {
        if n.left != px(l) || n.top != px(t) || n.width != px(s) {
            n.left = px(l);
            n.top = px(t);
            n.width = px(s);
            n.height = px(s);
        }
    }
    if (ms.map_zoom - *last).abs() > 1e-4 {
        *last = ms.map_zoom;
        for (mz, mut n) in &mut pins {
            let d = if ms.map_zoom >= mz.0 { Display::Flex } else { Display::None };
            if n.display != d {
                n.display = d;
            }
        }
        for mut f in &mut names {
            f.font_size = FontSize::Px(zone_font(ms.map_zoom));
        }
    }
}

/// Keep each tab's scrolled place across redraws, scroll the chosen entry into view, and let a finger scroll a
/// column.
fn menu_scroll(
    mut commands: Commands,
    mut ms: ResMut<MenuState>,
    drag: Res<crate::touch::TouchDrag>,
    targets: Query<(Entity, &ComputedNode, &UiGlobalTransform), With<ScrollTarget>>,
    parents: Query<&ChildOf>,
    mut scrollers: Query<(&Scroller, &ComputedNode, &UiGlobalTransform, &mut ScrollPosition, &mut BorderColor)>,
) {
    if let Some(t) = drag.target {
        if let Ok((_, n, tf, mut pos, _)) = scrollers.get_mut(t) {
            let k = tf.matrix2.y_axis.length().max(1e-3);
            pos.y -= drag.delta.y * n.inverse_scale_factor / k;
        }
    }
    for (e, node, tf) in &targets {
        if node.size().y <= 0.0 {
            continue;
        }
        commands.entity(e).try_remove::<ScrollTarget>();
        let mut at = e;
        let mut found = None;
        while let Ok(p) = parents.get(at) {
            at = p.parent();
            if scrollers.contains(at) {
                found = Some(at);
                break;
            }
        }
        let Some(s) = found else { continue };
        let Ok((_, sn, stf, mut pos, _)) = scrollers.get_mut(s) else { continue };
        if sn.size().y <= 0.0 {
            continue;
        }
        let k = stf.matrix2.y_axis.length().max(1e-3);
        let (ht, hs) = (node.size().y * 0.5 * k, sn.size().y * 0.5 * k);
        let (t0, t1) = (tf.translation.y - ht, tf.translation.y + ht);
        let (s0, s1) = (stf.translation.y - hs, stf.translation.y + hs);
        let pad = 10.0 * k / sn.inverse_scale_factor;
        let d = if t0 < s0 + pad { t0 - s0 - pad } else if t1 > s1 - pad { t1 - s1 + pad } else { 0.0 };
        if d != 0.0 {
            pos.y += d * sn.inverse_scale_factor / k;
        }
    }
    let ti = tab_index(ms.tab);
    let ms = ms.bypass_change_detection();
    for (sc, n, _, mut pos, mut edge) in &mut scrollers {
        if n.size().y <= 0.0 {
            continue;
        }
        let max = ((n.content_size().y - n.size().y) * n.inverse_scale_factor).max(0.0);
        let y = pos.y.clamp(0.0, max);
        if y != pos.y {
            pos.y = y;
        }
        ms.scroll[ti][sc.0.min(1)] = y;
        let (top, bottom) = (if y > 1.0 { GOLD.with_alpha(0.55) } else { Color::NONE }, if y < max - 1.0 { GOLD.with_alpha(0.75) } else { Color::NONE });
        if edge.top != top || edge.bottom != bottom {
            edge.top = top;
            edge.bottom = bottom;
        }
    }
}

/// The ◀ ▶ of a setting: round buttons big enough for a thumb.
fn arrow_btn() -> impl Bundle {
    (
        Node { width: px(40), height: px(36), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::all(px(10)), ..default() },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.3)),
    )
}

fn draw_options(body: &mut ChildSpawnerCommands, ga: &GameAssets, s: &Settings, cur: usize, lay: &Lay) {
    let onoff = |b: bool| if b { "An" } else { "Aus" }.to_string();
    let pct = |v: f32| format!("{:.0} %", v * 100.0);
    let rows: Vec<(&str, String)> = vec![
        ("Musik", pct(s.music_volume)),
        ("Effekte & Umgebung", pct(s.sfx_volume)),
        ("Schadenszahlen", onoff(s.damage_numbers)),
        ("Automatischer Angriff", onoff(s.auto_attack)),
        ("Bildschirmwackeln", pct(s.screen_shake)),
        ("Oberflächengröße", pct(s.ui_scale)),
        ("Grafikqualität", format!("{}  (Vegetation nach Neustart)", s.quality.label())),
        ("FPS anzeigen", onoff(s.show_fps)),
        (if crate::platform::is_phone() { "Vibration" } else { "Controller-Vibration" }, onoff(s.rumble)),
        ("Grafikpfad (nach Neustart)", ["Kompatibel", "Automatisch", "CPU"][s.render_path.min(2) as usize].to_string()),
        ("Jetzt speichern", String::new()),
        ("Speichern & zum Titelbildschirm", String::new()),
    ];
    let follow = lay.follow;
    body.spawn(lay.scroll(0, Node { row_gap: px(4), width: px(if lay.phone { 520.0 } else { 600.0 }), flex_shrink: 0.0, ..default() })).with_children(|l| {
        for (i, (k, v)) in rows.iter().enumerate() {
            let sel = i == cur;
            l.spawn((
                Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, min_height: px(44), padding: UiRect::axes(px(14), px(6)), border_radius: BorderRadius::all(px(10)), flex_shrink: 0.0, ..default() },
                BackgroundColor(if sel { GOLD.with_alpha(0.18) } else { Color::srgba(1.0, 1.0, 1.0, 0.025) }),
                crate::touch::Tappable::Select(crate::touch::TapScope::Menu, i),
            ))
            .insert_if(ScrollTarget, || sel && follow)
            .with_children(|r| {
                r.spawn(text(ga, *k, FontKind::Bold, 17.0, if sel { GOLD_HI } else { PARCH }));
                if !v.is_empty() {
                    if sel {
                        // (on a touch screen the arrows are buttons)
                        r.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(6), align_items: AlignItems::Center, ..default() }).with_children(|v2| {
                            v2.spawn((arrow_btn(), crate::touch::Tappable::Press(Btn::Left))).with_children(|a| {
                                a.spawn(text(ga, "◀", FontKind::Ui, 22.0, GOLD_HI));
                            });
                            v2.spawn(text(ga, v.clone(), FontKind::Ui, 17.0, PARCH));
                            v2.spawn((arrow_btn(), crate::touch::Tappable::Press(Btn::Right))).with_children(|a| {
                                a.spawn(text(ga, "▶", FontKind::Ui, 22.0, GOLD_HI));
                            });
                        });
                    } else {
                        r.spawn(text(ga, v.clone(), FontKind::Ui, 17.0, PARCH));
                    }
                }
            });
        }
    });
    body.spawn(lay.scroll(1, Node { row_gap: px(8), flex_grow: 1.0, min_width: px(0), ..default() })).with_children(|r| {
        let (title, lines): (&str, &[&str]) = if crate::platform::is_phone() {
            (
                "Steuerung (Touch)",
                &[
                    "Linke Bildschirmhälfte: Daumen ziehen zum Laufen",
                    "Rechte Hälfte wischen: Kamera · zwei Finger: Zoom",
                    "Großer Knopf unten rechts: Fertigkeit 1",
                    "Knöpfe im Bogen: Fertigkeiten 2–8",
                    "Dazwischen greift Ihr von selbst an (oben: „Automatischer Angriff“)",
                    "Feder: Ausweichrolle · Auge: nächstes Ziel",
                    "Tränke unten: Heilen / Erfrischen · Pfote: Reittier",
                    "Gesprächs-Knopf unten: Sprechen, Plündern, Benutzen",
                    "Minikarte antippen: Weltkarte · drei Striche: Menü",
                    "Listen: einmal tippen wählt, zweimal tippen benutzt",
                    "Ein Xbox-Controller funktioniert zusätzlich.",
                ],
            )
        } else {
            (
                "Steuerung (Xbox-Controller)",
                &[
                    "Linker Stick: Bewegen · Rechter Stick: Kamera",
                    "RT · X · Y · B: Fertigkeiten 1–4",
                    "LT halten + RT/X/Y/B: Fertigkeiten 5–8",
                    "Dazwischen greift Ihr von selbst an (links: „Automatischer Angriff“)",
                    "A: Interagieren / Springen · LB: Ausweichrolle",
                    "RB: Nächstes Ziel (halten: Ziel löschen)",
                    "Steuerkreuz ↑/↓: Heil-/Erfrischungstrank",
                    "Steuerkreuz ←/→: Verfolgte Quest wechseln",
                    "L3: Reittier · R3: Kamera zentrieren/Zoom",
                    "Menü: Spielmenü · Ansicht: Weltkarte",
                ],
            )
        };
        r.spawn(text(ga, title, FontKind::Title, 20.0, GOLD_HI));
        for line in lines {
            r.spawn(text(ga, *line, FontKind::Ui, 15.0, PARCH_DIM));
        }
    });
}

fn menu_cleanup(mut ms: ResMut<MenuState>) {
    ms.assign = None;
    ms.confirm = None;
    ms.dirty = true;
}

/// Taps on the menu: a tab opens it; an entry is selected, and tapped again it is used (A); a place of the action
/// bar takes the spell being laid on it.
fn menu_taps(mut taps: MessageReader<crate::touch::Tap>, mut ms: ResMut<MenuState>, mut controls: ResMut<Controls>) {
    use crate::touch::TapScope;
    for t in taps.read() {
        match t.scope {
            TapScope::MenuTab => {
                if let Some(tab) = TABS.get(t.index) {
                    if *tab != ms.tab {
                        ms.open(*tab);
                    }
                }
            }
            TapScope::Menu if ms.tab == Tab::Talents && ms.spec_view => {
                // (the specialisation's tree has its own cursor: a place chosen, and tapped again learned)
                if ms.tapped == Some((Tab::Talents, 1000 + t.index)) || t.confirm {
                    ms.spec_cursor = t.index;
                    controls.force(Btn::A);
                } else {
                    ms.spec_cursor = t.index;
                    ms.tapped = Some((Tab::Talents, 1000 + t.index));
                    ms.dirty = true;
                }
            }
            // (the skill tree's enhancements and its reset, as X, Y and RT)
            TapScope::Menu if ms.tab == Tab::Talents && t.index >= 2000 => {
                controls.force(match t.index {
                    2000 => Btn::X,
                    2001 => Btn::Y,
                    _ => Btn::RT,
                });
            }
            TapScope::Menu => {
                let ti = tab_index(ms.tab);
                if ms.assign.is_some() {
                    continue;
                }
                let tab = ms.tab;
                if ms.tapped == Some((tab, t.index)) || t.confirm {
                    ms.cursor[ti] = t.index;
                    controls.force(Btn::A);
                } else {
                    ms.cursor[ti] = t.index;
                    ms.tapped = Some((tab, t.index));
                    ms.confirm = None;
                    ms.dirty = true;
                }
            }
            TapScope::AssignSlot => {
                // (100 and on: the tabs of the three bars)
                if t.index >= 100 {
                    ms.want_bar = Some(t.index - 100);
                } else if ms.assign.is_some() {
                    ms.assign_slot = t.index;
                    controls.force(Btn::A);
                }
            }
            _ => {}
        }
    }
}

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MenuState>()
            .add_systems(Update, open_menu.run_if(in_state(PlayState::World)))
            // (the hero's numbers worked out again between a press and the drawing: a rune turned shows at once)
            .add_systems(Update, (menu_taps, menu_input, crate::player::update_player_stats, draw_menu, menu_scroll, update_map).chain().run_if(in_state(PlayState::Menu)))
            .add_systems(OnEnter(PlayState::Menu), |mut ms: ResMut<MenuState>| {
                ms.dirty = true;
                ms.tapped = None;
                ms.follow = true;
                ms.map_reset = true;
            })
            .add_systems(OnExit(PlayState::Menu), menu_cleanup);
        let _ = Caster::default;
    }
}
