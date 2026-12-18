//! NPC dialogue (quests, inn, coach), vendors, death screen and the victory screen.

use super::theme::*;
use super::*;
use crate::audio::Sfx;
use crate::combat::{Auras, Player, Unit};
use crate::data::abilities::Glyph;
use crate::data::items::{self, Consumable, Item, ItemKind, Slot};
use crate::data::npcs::{self, Vendor};
use crate::data::quests::{self as qdata, Reward};
use crate::input::{Btn, Controls, Nav};
use crate::npc::{DView, DialogueState};
use crate::progression::{GainXp, PendingTravel, SaveNow};
use crate::states::PlayState;
use crate::world::layout::*;
use crate::world::terrain::Terrain;

#[derive(Component)]
struct DialogueRoot;

#[derive(Resource, Default)]
struct DialogueDirty(bool);

#[derive(Clone)]
enum Opt {
    TurnIn(qdata::Q),
    Offer(qdata::Q),
    Progress(qdata::Q),
    Trade,
    Inn,
    Coach,
    /// the stable's steeds
    Stable,
    /// one of them (its place in `mounts::MOUNTS`): bought, or saddled
    Steed(usize),
    Bye,
    Accept(qdata::Q),
    Complete(qdata::Q),
    Back,
    Travel(HubId),
    Dungeon(crate::data::dungeons::DungeonId),
    Party,
    Toggle(crate::party::Comp),
    Difficulty,
    Enter,
    Upgrade,
    Raise(usize),
    Journal,
    /// the ways of mastery (the guild's master in Herdmoor)
    Specs,
    /// the paths of ascent (the same, from level 40)
    Ascents,
    /// (Emberdawn) the inn's chest: open it at laying in or taking out, lay a piece of the bags in, take one out, the
    /// next page
    Stash(bool),
    StashPut(usize),
    StashTake(usize),
    StashPage(usize),
    /// (Emberdawn) the guild's ember forge: salvage a piece of the bags (or all the plain ones), buy a veiled piece of
    /// a kind, forge a worn piece anew
    Salvage(usize),
    SalvageOne(usize),
    SalvagePlain,
    Gamble,
    GambleBuy(usize),
    Reforge,
    ReforgeOne(usize),
    /// salvaging an epic or legendary piece, once confirmed
    SalvageSure(usize),
    /// the day's bounties: the board, and one of them paid
    Bounties,
    BountyClaim(usize),
}

/// The day's bounties as the board shows them (drawn afresh for a new day, without touching the hero).
fn bounty_board(c: &Character) -> crate::data::bounties::BountyLog {
    let mut log = c.bounties.clone();
    log.fresh(crate::dungeon::today(), c.level);
    log
}

/// The ember forge's prices (Emberdawn): what a piece salvaged gives in marks, by its rarity; a veiled piece; forging
/// a worn one anew.
pub fn salvage_marks(r: crate::data::Rarity) -> u32 {
    use crate::data::Rarity::*;
    match r {
        Poor | Common => 1,
        Uncommon => 2,
        Rare => 4,
        Epic => 8,
        Legendary => 15,
    }
}
pub const GAMBLE_COST: u32 = 30;
pub fn reforge_cost(it: &crate::data::items::Item) -> u32 {
    12 + it.ilvl / 2
}
/// What a veiled piece can be: (its name at the forge, the slots it is drawn from).
const GAMBLE_KINDS: [(&str, &[crate::data::items::Slot]); 4] = {
    use crate::data::items::Slot::*;
    [
        ("Eine verhüllte Waffe", &[MainHand, OffHand]),
        ("Eine verhüllte Rüstung", &[Head, Chest, Legs, Feet, Hands, Shoulders]),
        ("Ein verhülltes Schmuckstück", &[Neck, Ring, Trinket]),
        ("Irgendetwas Verhülltes", &[MainHand, Head, Chest, Legs, Feet, Hands, Shoulders, Neck, Ring]),
    ]
};

/// How many pieces the chest holds, and how many of a list a page shows.
pub const STASH_MAX: usize = 70;
const STASH_PAGE: usize = 8;

fn options(c: &Character, st: &DialogueState) -> Vec<(Opt, String)> {
    let d = npcs::def(st.npc);
    match &st.view {
        DView::Root => {
            let mut v = Vec::new();
            for q in crate::quests::turnins(c, st.npc) {
                v.push((Opt::TurnIn(q), format!("? {}", qdata::def(q).name)));
            }
            for q in crate::quests::offers(c, st.npc) {
                v.push((Opt::Offer(q), format!("! {}", qdata::def(q).name)));
            }
            for q in crate::quests::in_progress_for(c, st.npc) {
                v.push((Opt::Progress(q), qdata::def(q).name.to_string()));
            }
            if d.vendor.is_some() {
                v.push((Opt::Trade, "Lasst mich Eure Waren sehen.".into()));
            }
            if d.innkeeper {
                v.push((Opt::Inn, "Ich möchte hier ansässig werden. (Heimstein)".into()));
                v.push((Opt::Stash(true), format!("Meine Truhe: einlagern ({}/{STASH_MAX})", c.stash.len())));
                v.push((Opt::Stash(false), "Meine Truhe: herausnehmen".into()));
            }
            if d.stable.is_some() {
                v.push((Opt::Coach, "Ich brauche eine Kutsche.".into()));
                v.push((Opt::Stable, "Zeigt mir die Reittiere in Eurem Stall.".into()));
            }
            if let Some(id) = d.dungeon {
                v.push((Opt::Dungeon(id), format!("Zum Dungeon: {}", crate::data::dungeons::def(id).name)));
            }
            if d.guild {
                v.push((Opt::Party, "Meine Gruppe zusammenstellen.".into()));
                v.push((Opt::Upgrade, format!("Ausrüstung aufwerten ({} Glutmarken)", c.marks)));
                v.push((Opt::Salvage(0), "Gildenamboss: Ausrüstung zerlegen".into()));
                v.push((Opt::Gamble, format!("Gildenamboss: Verhülltes kaufen ({GAMBLE_COST} Glutmarken)")));
                v.push((Opt::Reforge, "Gildenamboss: Teil neu schmieden".into()));
                let log = bounty_board(c);
                let ready = (0..3).filter(|i| log.done(*i) && !log.paid[*i]).count() + log.owed as usize;
                v.push((Opt::Bounties, if ready > 0 { format!("! Kopfgelder des Tages ({ready} einzulösen)") } else { format!("Kopfgelder des Tages ({}/3 erfüllt)", (0..3).filter(|i| log.done(*i)).count()) }));
            }
            // (the guild's master teaches the ways of mastery, from level 30)
            // (Emberdawn 3.2: no ways of mastery and no ascents any more: the skill tree has taken their place)
            if false && st.npc == npcs::Npc::Odila && c.level >= crate::data::specs::UNLOCK_LEVEL {
                let label = match c.spec {
                    None => "! Lehrt mich die Wege der Meisterschaft (Spezialisierung).".to_string(),
                    Some(s) => format!("Wege der Meisterschaft (Euer Weg: {})", s.name()),
                };
                v.insert(0, (Opt::Specs, label));
            }
            // (and from level 40 the paths of ascent, on top of the way taken)
            if false && st.npc == npcs::Npc::Odila && c.level >= crate::data::ascents::UNLOCK_LEVEL {
                let label = match c.ascent {
                    None => "! Zeigt mir die Pfade des Aufstiegs (zweite Spezialisierung).".to_string(),
                    Some(s) => format!("Pfade des Aufstiegs (Euer Aufstieg: {})", s.name()),
                };
                v.insert(1.min(v.len()), (Opt::Ascents, label));
            }
            v.push((Opt::Bye, "Auf Wiedersehen.".into()));
            v
        }
        DView::Dungeon(id, sel) => {
            let dd = crate::data::dungeons::def(*id);
            let ch = crate::dungeon::choices(c, dd);
            let diff = ch.get(*sel).copied().unwrap_or(crate::dungeon::Difficulty::Normal);
            let names: Vec<&str> = c.party.iter().map(|p| crate::party::def(*p).short).collect();
            let who = if names.is_empty() { "allein".to_string() } else { names.join(", ") };
            vec![
                (Opt::Party, format!("Begleiter: {who}  (ändern)")),
                (Opt::Difficulty, format!("Schwierigkeit:  ◀ {} ▶", diff.name())),
                (Opt::Enter, "Betreten".into()),
                (Opt::Journal, "Taktiken der Bosse".into()),
                (Opt::Back, "Zurück".into()),
            ]
        }
        DView::Party(_) => {
            let mut v: Vec<(Opt, String)> = crate::party::COMPANIONS
                .iter()
                .map(|p| {
                    let on = c.party.contains(&p.id);
                    (Opt::Toggle(p.id), format!("{} {} – {} · Bund {}", if on { "■" } else { "□" }, p.name, p.role.name(), crate::party::bond_level(c, p.id)))
                })
                .collect();
            v.push((Opt::Back, "Fertig".into()));
            v
        }
        DView::Journal(..) => vec![(Opt::Back, "Zurück".into())],
        DView::Stash(put, page) => {
            let all: Vec<(Opt, String)> = if *put {
                c.bag
                    .iter()
                    .enumerate()
                    .filter_map(|(i, it)| it.as_ref().filter(|it| matches!(it.kind, crate::data::items::ItemKind::Equip(_))).map(|it| (Opt::StashPut(i), format!("{} · {} (Stufe {})", it.name, it.rarity.name(), it.ilvl))))
                    .collect()
            } else {
                c.stash.iter().enumerate().map(|(i, it)| (Opt::StashTake(i), format!("{} · {} (Stufe {})", it.name, it.rarity.name(), it.ilvl))).collect()
            };
            let pages = all.len().div_ceil(STASH_PAGE).max(1);
            let page = (*page).min(pages - 1);
            let mut v: Vec<(Opt, String)> = all.into_iter().skip(page * STASH_PAGE).take(STASH_PAGE).collect();
            if v.is_empty() {
                v.push((Opt::Back, if *put { "Keine Ausrüstung in den Taschen.".into() } else { "Die Truhe ist leer.".into() }));
            }
            if pages > 1 {
                v.push((Opt::StashPage((page + 1) % pages), format!("Weiter (Seite {} von {pages})", page + 1)));
            }
            v.push((Opt::Back, "Zurück".into()));
            v
        }
        DView::Salvage(page) => {
            let all: Vec<(Opt, String)> = c
                .bag
                .iter()
                .enumerate()
                .filter_map(|(i, it)| it.as_ref().filter(|it| matches!(it.kind, crate::data::items::ItemKind::Equip(_))).map(|it| (Opt::SalvageOne(i), format!("{} · {} → +{} Glutmarken", it.name, it.rarity.name(), salvage_marks(it.rarity)))))
                .collect();
            let pages = all.len().div_ceil(STASH_PAGE).max(1);
            let page = (*page).min(pages - 1);
            let mut v: Vec<(Opt, String)> = vec![(Opt::SalvagePlain, "Alles Graue, Weiße und Blaue zerlegen, Plunder verkaufen".into())];
            v.extend(all.into_iter().skip(page * STASH_PAGE).take(STASH_PAGE));
            if pages > 1 {
                v.push((Opt::Salvage((page + 1) % pages), format!("Weiter (Seite {} von {pages})", page + 1)));
            }
            v.push((Opt::Back, "Zurück".into()));
            v
        }
        DView::SalvageSure(i) => {
            let mut v = Vec::new();
            if let Some(Some(it)) = c.bag.get(*i) {
                v.push((Opt::SalvageSure(*i), format!("Ja, {} zerlegen (+{} Glutmarken)", it.name, salvage_marks(it.rarity))));
            }
            v.push((Opt::Salvage(0), "Nein, behalten".into()));
            v
        }
        DView::Bounties => {
            let log = bounty_board(c);
            let mut v: Vec<(Opt, String)> = log
                .list()
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    let state = if log.paid[i] {
                        "eingelöst".to_string()
                    } else if log.done(i) {
                        format!("einlösen: +{} Glutmarken und ein Fund", crate::data::bounties::BOUNTY_MARKS)
                    } else {
                        format!("{}/{}", log.progress[i], b.goal())
                    };
                    (Opt::BountyClaim(i), format!("{} – {state}", b.text()))
                })
                .collect();
            if log.paid.iter().all(|p| *p) && !log.crowned {
                v.push((Opt::BountyClaim(crate::data::bounties::CROWN_LINE), "! Belohnung für alle drei abholen".into()));
            }
            if log.owed > 0 {
                v.push((Opt::BountyClaim(crate::data::bounties::OWED_LINE), format!("Erfüllt an früheren Tagen: {} – einlösen", log.owed)));
            }
            v.push((Opt::Back, "Zurück".into()));
            v
        }
        DView::Gamble => {
            let mut v: Vec<(Opt, String)> = GAMBLE_KINDS.iter().enumerate().map(|(i, (name, _))| (Opt::GambleBuy(i), format!("{name} – {GAMBLE_COST} Glutmarken"))).collect();
            v.push((Opt::Back, "Zurück".into()));
            v
        }
        DView::Reforge => {
            let mut v: Vec<(Opt, String)> = c
                .equipment
                .iter()
                .enumerate()
                .filter_map(|(i, it)| it.as_ref().filter(|it| it.rarity >= crate::data::Rarity::Uncommon).map(|it| (i, it)))
                .map(|(i, it)| (Opt::ReforgeOne(i), format!("{} · {} – {} Marken", it.name, it.rarity.name(), reforge_cost(it))))
                .collect();
            if v.is_empty() {
                v.push((Opt::Back, "Nichts Magisches angelegt.".into()));
            }
            v.push((Opt::Back, "Zurück".into()));
            v
        }
        DView::Upgrade => {
            let mut v: Vec<(Opt, String)> = c
                .equipment
                .iter()
                .enumerate()
                .filter_map(|(i, it)| it.as_ref().map(|it| (i, it)))
                .map(|(i, it)| {
                    let label = if it.ilvl >= crate::dungeon::MAX_ILVL {
                        format!("{} (Stufe {}) – vollendet", it.name, it.ilvl)
                    } else {
                        format!("{} (Stufe {} → {}) – {} Marken", it.name, it.ilvl, it.ilvl + 3, crate::dungeon::upgrade_cost(it))
                    };
                    (Opt::Raise(i), label)
                })
                .collect();
            v.push((Opt::Back, "Zurück".into()));
            v
        }
        DView::Offer(q) => vec![(Opt::Accept(*q), "Annehmen".into()), (Opt::Back, "Ablehnen".into())],
        DView::Progress(_) => vec![(Opt::Back, "Zurück".into())],
        DView::Complete(q) => vec![(Opt::Complete(*q), "Quest abschließen".into()), (Opt::Back, "Zurück".into())],
        DView::Stable => {
            use crate::data::mounts;
            let mut v: Vec<(Opt, String)> = mounts::MOUNTS
                .iter()
                .enumerate()
                .map(|(i, m)| {
                    let state = if mounts::owns(c, m) {
                        if mounts::active(c).id == m.id { "■ gesattelt".to_string() } else { "□ im Stall – satteln".to_string() }
                    } else if m.price == 0 {
                        "Miras Lohn in Rußwacht".to_string()
                    } else if c.level < m.level {
                        format!("{}  ·  ab Stufe {}", money_str(m.price), m.level)
                    } else {
                        money_str(m.price)
                    };
                    (Opt::Steed(i), format!("{}  ·  {}  –  {}", m.name, mounts::pace(m), state))
                })
                .collect();
            v.push((Opt::Back, "Zurück".into()));
            v
        }
        DView::Travel => {
            let mut v: Vec<(Opt, String)> = HUBS
                .iter()
                .filter(|h| Some(h.id) != d.stable && c.hubs.contains(&h.id))
                .map(|h| (Opt::Travel(h.id), format!("{}  –  {}", h.name, money_str(travel_cost(c)))))
                .collect();
            v.push((Opt::Back, "Zurück".into()));
            v
        }
    }
}

fn travel_cost(c: &Character) -> u64 {
    (c.level as u64 * 8).max(10)
}

#[allow(clippy::too_many_arguments)]
fn dialogue_input(
    mut controls: ResMut<Controls>,
    mut st: ResMut<DialogueState>,
    mut dirty: ResMut<DialogueDirty>,
    mut character: ResMut<Character>,
    mut next: ResMut<NextState<PlayState>>,
    mut sfx: MessageWriter<Sfx>,
    mut toasts: MessageWriter<Toast>,
    mut xp: MessageWriter<GainXp>,
    mut travel: ResMut<PendingTravel>,
    mut vendor: ResMut<VendorState>,
    mut reward: ResMut<RewardSel>,
    mut save: MessageWriter<SaveNow>,
    mut plan: ResMut<crate::dungeon::Plan>,
    mut spec_screen: ResMut<super::specs::SpecScreen>,
) {
    // (borrowed without marking it changed: the dialogue is drawn anew only when something was done, not every
    // frame; whatever changes the choice below sets `dirty`)
    let reward_cursor = &mut reward.bypass_change_detection().0;
    let opts = options(&character, &st);
    if let Some(nav) = controls.take_nav() {
        match nav {
            Nav::Up => st.cursor = st.cursor.saturating_sub(1),
            Nav::Down => st.cursor = (st.cursor + 1).min(opts.len().saturating_sub(1)),
            Nav::Left | Nav::Right if matches!(st.view, DView::Dungeon(..)) => {
                if let DView::Dungeon(id, sel) = st.view {
                    let n = crate::dungeon::choices(&character, crate::data::dungeons::def(id)).len();
                    let sel = if nav == Nav::Right { (sel + 1) % n } else { (sel + n - 1) % n };
                    st.view = DView::Dungeon(id, sel);
                }
            }
            Nav::Left | Nav::Right => {
                if let DView::Complete(q) = st.view {
                    let n = crate::quests::reward_items(q, &character).len();
                    if n > 0 && matches!(qdata::def(q).reward, Reward::Choice(_)) {
                        *reward_cursor = if nav == Nav::Right { (*reward_cursor + 1) % n } else { (*reward_cursor + n - 1) % n };
                    }
                }
            }
        }
        dirty.0 = true;
        sfx.write(Sfx::ui("ui_move"));
    }
    if controls.back() {
        if st.view == DView::Root {
            next.set(PlayState::World);
            sfx.write(Sfx::ui("ui_close"));
        } else if let DView::Party(Some((id, sel))) | DView::Journal(id, sel) = st.view {
            st.view = DView::Dungeon(id, sel);
            st.cursor = 0;
            dirty.0 = true;
        } else {
            st.view = DView::Root;
            st.cursor = 0;
            dirty.0 = true;
        }
        return;
    }
    if !controls.confirm() {
        return;
    }
    let Some((opt, _)) = opts.get(st.cursor).cloned() else { return };
    dirty.0 = true;
    sfx.write(Sfx::ui("ui_confirm"));
    match opt {
        Opt::TurnIn(q) => {
            st.view = DView::Complete(q);
            st.cursor = 0;
            *reward_cursor = 0;
        }
        Opt::Offer(q) => {
            st.view = DView::Offer(q);
            st.cursor = 0;
        }
        Opt::Progress(q) => {
            st.view = DView::Progress(q);
            st.cursor = 0;
        }
        Opt::Trade => {
            vendor.npc = st.npc;
            vendor.cursor = 0;
            vendor.page = 0;
            vendor.dirty = true;
            next.set(PlayState::Vendor);
        }
        Opt::Stash(put) => {
            st.view = DView::Stash(put, 0);
            st.cursor = 0;
        }
        Opt::StashPage(p) => {
            if let DView::Stash(put, _) = st.view {
                st.view = DView::Stash(put, p);
                st.cursor = 0;
            }
        }
        Opt::StashPut(i) => {
            if character.stash.len() >= STASH_MAX {
                toasts.write(Toast::error("Die Truhe ist voll."));
            } else if let Some(it) = character.bag.get_mut(i).and_then(|s| s.take()) {
                toasts.write(Toast::info(&format!("{} liegt in der Truhe.", it.name)));
                character.stash.push(it);
                save.write(SaveNow);
            }
        }
        Opt::StashTake(i) => {
            if i < character.stash.len() {
                let it = character.stash[i].clone();
                if character.add_item(it.clone()) {
                    character.stash.remove(i);
                    toasts.write(Toast::info(&format!("{} ist wieder in den Taschen.", it.name)));
                    save.write(SaveNow);
                } else {
                    toasts.write(Toast::error("Die Taschen sind voll."));
                }
            }
        }
        Opt::Inn => {
            if let Some(h) = npcs::def(st.npc).hub {
                character.hearth = h;
                toasts.write(Toast::info(&format!("{} ist jetzt Euer Zuhause. Nutzt den Heimstein im Charaktermenü.", hub(h).name)));
                save.write(SaveNow);
            }
        }
        Opt::Coach => {
            st.view = DView::Travel;
            st.cursor = 0;
        }
        Opt::Stable => {
            st.view = DView::Stable;
            st.cursor = 0;
        }
        Opt::Steed(i) => {
            use crate::data::mounts;
            let m = &mounts::MOUNTS[i];
            if mounts::owns(&character, m) {
                if character.mount != m.id {
                    character.mount = m.id.into();
                    toasts.write(Toast::info(&format!("{} ist gesattelt.", m.name)));
                    sfx.write(Sfx::ui("mount"));
                    save.write(SaveNow);
                }
            } else if !character.has_mount {
                toasts.write(Toast::error("Erst wer das Glutross reitet, bekommt ein Tier aus dem Stall (ab Stufe 10 bei Kutscherin Mira in Rußwacht)."));
            } else if character.level < m.level {
                toasts.write(Toast::error(&format!("{} lässt sich erst ab Stufe {} reiten.", m.name, m.level)));
            } else if character.gold < m.price {
                toasts.write(Toast::error(&format!("Nicht genug Gold: es fehlen {}.", money_str(m.price - character.gold))));
            } else {
                character.gold -= m.price;
                character.mounts.push(m.id.into());
                character.mount = m.id.into();
                toasts.write(Toast::progress(&format!("Neues Reittier: {} ({}).", m.name, mounts::pace(m))));
                sfx.write(Sfx::ui("quest_complete"));
                save.write(SaveNow);
            }
        }
        Opt::Travel(h) => {
            let cost = travel_cost(&character);
            if character.gold < cost {
                toasts.write(Toast::error("Nicht genug Gold."));
                return;
            }
            character.gold -= cost;
            let hd = hub(h);
            travel.0 = Some((Vec3::new(hd.pos.x + 4.0, 0.0, hd.pos.y + 6.0), 0.0, "mount"));
            next.set(PlayState::World);
        }
        Opt::Bye => {
            next.set(PlayState::World);
        }
        Opt::Accept(q) => {
            crate::quests::accept(&mut character, q);
            toasts.write(Toast::progress(&format!("Quest angenommen: {}", qdata::def(q).name)));
            sfx.write(Sfx::ui("quest_accept"));
            st.view = DView::Root;
            st.cursor = 0;
            if crate::quests::offers(&character, st.npc).is_empty() && crate::quests::turnins(&character, st.npc).is_empty() {
                next.set(PlayState::World);
            }
        }
        Opt::Complete(q) => {
            let choice = match qdata::def(q).reward {
                Reward::Choice(_) => Some(*reward_cursor),
                _ => None,
            };
            if crate::quests::complete(&mut character, q, choice, &mut xp, &mut toasts, &mut sfx) {
                save.write(SaveNow);
                st.view = DView::Root;
                st.cursor = 0;
                let more = !crate::quests::offers(&character, st.npc).is_empty() || !crate::quests::turnins(&character, st.npc).is_empty();
                if !more {
                    next.set(PlayState::World);
                }
            }
        }
        Opt::Back => {
            st.view = match st.view {
                DView::Party(Some((id, sel))) | DView::Journal(id, sel) => DView::Dungeon(id, sel),
                _ => DView::Root,
            };
            st.cursor = 0;
        }
        Opt::Dungeon(id) => {
            st.view = DView::Dungeon(id, 0);
            st.cursor = 2;
        }
        Opt::Party => {
            st.view = DView::Party(if let DView::Dungeon(id, sel) = st.view { Some((id, sel)) } else { None });
            st.cursor = 0;
        }
        Opt::Toggle(p) => {
            character.party_set = true;
            if let Some(i) = character.party.iter().position(|x| *x == p) {
                character.party.remove(i);
            } else {
                // (Emberdawn: one follower at a time; choosing another sends the first back to town)
                character.party.clear();
                character.party.push(p);
            }
        }
        Opt::Difficulty => {
            if let DView::Dungeon(id, sel) = st.view {
                let n = crate::dungeon::choices(&character, crate::data::dungeons::def(id)).len();
                st.view = DView::Dungeon(id, (sel + 1) % n);
                if n == 1 {
                    toasts.write(Toast::info("Heroisch und der Glutpfad öffnen sich ab Stufe 30."));
                }
            }
        }
        Opt::Enter => {
            if let DView::Dungeon(id, sel) = st.view {
                let dd = crate::data::dungeons::def(id);
                let diff = crate::dungeon::choices(&character, dd).get(sel).copied().unwrap_or(crate::dungeon::Difficulty::Normal);
                if character.level + 2 < dd.levels.0 {
                    toasts.write(Toast::error(&format!("Zu gefährlich: erst ab Stufe {}.", dd.levels.0 - 2)));
                    return;
                }
                crate::dungeon::enter(&mut plan, &mut travel, id, diff);
                save.write(SaveNow);
                next.set(PlayState::World);
            }
        }
        Opt::Upgrade => {
            st.view = DView::Upgrade;
            st.cursor = 0;
        }
        Opt::Salvage(p) => {
            st.view = DView::Salvage(p);
            st.cursor = 0;
        }
        Opt::Gamble => {
            st.view = DView::Gamble;
            st.cursor = 0;
        }
        Opt::Reforge => {
            st.view = DView::Reforge;
            st.cursor = 0;
        }
        Opt::SalvageOne(i) if character.bag.get(i).and_then(|s| s.as_ref()).is_some_and(|it| it.rarity >= crate::data::Rarity::Epic) => {
            // (Emberdawn 2.0: an epic or legendary piece is asked about once more)
            st.view = DView::SalvageSure(i);
            st.cursor = 1;
        }
        Opt::Bounties => {
            let (day, lvl) = (crate::dungeon::today(), character.level);
            character.bounties.fresh(day, lvl);
            st.view = DView::Bounties;
            st.cursor = 0;
        }
        Opt::BountyClaim(i) => {
            use crate::data::bounties::Claim;
            use crate::data::Rarity;
            let (day, lvl) = (crate::dungeon::today(), character.level);
            character.bounties.fresh(day, lvl);
            let free = character.bag.iter().filter(|s| s.is_none()).count();
            let how = match crate::data::bounties::claim(&character.bounties, i, free) {
                Ok(how) => how,
                Err(why) => {
                    if !why.is_empty() {
                        toasts.write(Toast::error(&why));
                    }
                    return;
                }
            };
            let mut rng = crate::util::Rng::new(day.wrapping_mul(7919) ^ (i as u64 * 104_729) ^ character.kills as u64);
            if matches!(how, Claim::Pay { .. } | Claim::Owed) {
                let slot = *rng.pick(GAMBLE_KINDS[3].1);
                let it = crate::data::items::generate_equipment(character.level, Rarity::Rare, slot, character.class, &mut rng);
                character.marks += crate::data::bounties::BOUNTY_MARKS;
                if i < 3 {
                    character.bounties.paid[i] = true;
                } else {
                    character.bounties.owed -= 1;
                }
                toasts.write(Toast::progress(&format!("Kopfgeld eingelöst · +{} Glutmarken · {}", crate::data::bounties::BOUNTY_MARKS, it.name)));
                character.add_item(it);
            }
            // (all three of the day: a veiled piece besides, epic or legendary)
            if matches!(how, Claim::Pay { crown: true } | Claim::Crown) {
                character.bounties.crowned = true;
                let slot = *rng.pick(GAMBLE_KINDS[3].1);
                let rarity = if rng.chance(0.3) { Rarity::Legendary } else { Rarity::Epic };
                let it = crate::data::items::generate_equipment(character.level, rarity, slot, character.class, &mut rng);
                toasts.write(Toast::progress(&format!("Alle Kopfgelder des Tages! Dazu: {} ({})", it.name, rarity.name())));
                character.add_item(it);
            }
            sfx.write(Sfx::ui("loot_rare"));
            save.write(SaveNow);
        }
        Opt::SalvageOne(i) | Opt::SalvageSure(i) => {
            if matches!(st.view, DView::SalvageSure(_)) {
                st.view = DView::Salvage(0);
                st.cursor = 0;
            }
            if let Some(it) = character.bag.get_mut(i).and_then(|s| s.take()) {
                let m = salvage_marks(it.rarity);
                character.marks += m;
                toasts.write(Toast::progress(&format!("{} zerlegt · +{m} Glutmarken", it.name)));
                sfx.write(Sfx::ui("sell"));
                save.write(SaveNow);
            }
        }
        Opt::SalvagePlain => {
            use crate::data::items::ItemKind;
            let (mut n, mut marks, mut gold) = (0, 0u32, 0u64);
            for slot in character.bag.iter_mut() {
                let take = slot.as_ref().is_some_and(|it| match it.kind {
                    ItemKind::Equip(_) => it.rarity <= crate::data::Rarity::Uncommon,
                    ItemKind::Junk => true,
                    _ => false,
                });
                if take {
                    if let Some(it) = slot.take() {
                        if it.kind == ItemKind::Junk {
                            gold += it.value as u64 * it.count as u64;
                        } else {
                            marks += salvage_marks(it.rarity);
                        }
                        n += 1;
                    }
                }
            }
            if n == 0 {
                toasts.write(Toast::info("Nichts Schlichtes in den Taschen."));
            } else {
                character.marks += marks;
                character.gold += gold;
                toasts.write(Toast::progress(&format!("{n} Teile zerlegt oder verkauft · +{marks} Glutmarken · +{}", money_str(gold))));
                sfx.write(Sfx::ui("sell"));
                save.write(SaveNow);
            }
        }
        Opt::GambleBuy(k) => {
            use crate::data::Rarity;
            if character.marks < GAMBLE_COST {
                toasts.write(Toast::error(&format!("Nicht genug Glutmarken ({} von {GAMBLE_COST}).", character.marks)));
                return;
            }
            if !character.bag.iter().any(|s| s.is_none()) {
                toasts.write(Toast::error("Die Taschen sind voll."));
                return;
            }
            let mut rng = crate::util::Rng::new(crate::save::now_secs() ^ ((character.marks as u64) << 20) ^ (k as u64 * 7919) ^ character.kills as u64);
            let slots = GAMBLE_KINDS[k.min(GAMBLE_KINDS.len() - 1)].1;
            let slot = *rng.pick(slots);
            let roll = rng.f();
            let rarity = if roll < 0.10 { Rarity::Legendary } else if roll < 0.38 { Rarity::Epic } else { Rarity::Rare };
            let it = crate::data::items::generate_equipment(character.level, rarity, slot, character.class, &mut rng);
            character.marks -= GAMBLE_COST;
            toasts.write(Toast::progress(&format!("Enthüllt: {} ({})", it.name, rarity.name())));
            character.add_item(it);
            sfx.write(Sfx::ui("loot_rare"));
            save.write(SaveNow);
        }
        Opt::ReforgeOne(i) => {
            let Some(Some(old)) = character.equipment.get(i).cloned() else { return };
            let cost = reforge_cost(&old);
            if character.marks < cost {
                toasts.write(Toast::error(&format!("Nicht genug Glutmarken ({} von {cost}).", character.marks)));
                return;
            }
            let Some(slot) = old.slot() else { return };
            let mut rng = crate::util::Rng::new(crate::save::now_secs() ^ ((character.marks as u64) << 20) ^ (i as u64 * 104729));
            let mut it = crate::data::items::generate_equipment(old.req_level + 1, old.rarity, slot, old.class.unwrap_or(character.class), &mut rng);
            // (as high as it was raised at the guild, at least)
            while it.ilvl < old.ilvl && it.ilvl < crate::dungeon::MAX_ILVL {
                crate::dungeon::upgrade(&mut it);
            }
            it.look = old.look;
            if it.flavor.is_empty() {
                it.flavor = old.flavor.clone();
            }
            // (a named piece, a master's or a quest's, keeps its name: only its values are new)
            if !old.flavor.is_empty() {
                it.name = old.name.clone();
            }
            character.marks -= cost;
            toasts.write(Toast::progress(&format!("Neu geschmiedet: {}", it.name)));
            character.equipment[i] = Some(it);
            sfx.write(Sfx::ui("level_up"));
            save.write(SaveNow);
        }
        Opt::Specs => {
            spec_screen.open(&character);
            next.set(PlayState::Specs);
        }
        Opt::Ascents => {
            spec_screen.open_ascent(&character);
            next.set(PlayState::Specs);
        }
        Opt::Journal => {
            if let DView::Dungeon(id, sel) = st.view {
                st.view = DView::Journal(id, sel);
                st.cursor = 0;
            }
        }
        Opt::Raise(i) => {
            let Some(Some(it)) = character.equipment.get(i).cloned() else { return };
            if it.ilvl >= crate::dungeon::MAX_ILVL {
                toasts.write(Toast::info("Dieses Stück ist vollendet."));
                return;
            }
            let cost = crate::dungeon::upgrade_cost(&it);
            if character.marks < cost {
                toasts.write(Toast::error(&format!("Nicht genug Glutmarken ({} von {}).", character.marks, cost)));
                return;
            }
            character.marks -= cost;
            if let Some(Some(it)) = character.equipment.get_mut(i) {
                crate::dungeon::upgrade(it);
                toasts.write(Toast::progress(&format!("{} aufgewertet: Stufe {}", it.name, it.ilvl)));
            }
            sfx.write(Sfx::ui("level_up"));
            save.write(SaveNow);
        }
    }
}

#[allow(clippy::too_many_arguments)]
/// The dialogue's text column: where it was scrolled to (kept while it is redrawn; back to the top for a new view).
#[derive(Resource, Default)]
struct DialogueScroll {
    y: f32,
    view: Option<DView>,
}

/// The dialogue's scrolling column.
#[derive(Component)]
struct DialogueBody;

/// The chosen answer: scrolled into view once laid out (after the cursor moved).
#[derive(Component)]
struct DialogueFollow;

/// What an answer is shown with: a quest's mark (! to take one, ? to hand one in), or a painted sign of what it does.
enum Sign {
    Mark(&'static str, Color),
    Glyph(Glyph, Color),
    None,
}

fn sign_of(opt: &Opt) -> Sign {
    match opt {
        Opt::TurnIn(q) => Sign::Mark("?", quest_color(qdata::def(*q))),
        Opt::Offer(q) => Sign::Mark("!", quest_color(qdata::def(*q))),
        Opt::Progress(_) => Sign::Mark("?", MUTED),
        Opt::Trade => Sign::Glyph(Glyph::Coin, GOLD_HI),
        Opt::Inn => Sign::Glyph(Glyph::Hearth, EMBER),
        Opt::Stash(_) | Opt::StashPut(_) | Opt::StashTake(_) | Opt::StashPage(_) => Sign::Glyph(Glyph::Gem, GOLD_HI),
        Opt::Salvage(_) | Opt::SalvageOne(_) | Opt::SalvageSure(_) | Opt::SalvagePlain | Opt::Gamble | Opt::GambleBuy(_) | Opt::Reforge | Opt::ReforgeOne(_) => Sign::Glyph(Glyph::Gem, Color::srgb(1.0, 0.62, 0.22)),
        Opt::Coach | Opt::Travel(_) => Sign::Glyph(Glyph::Horse, GOLD_HI),
        Opt::Stable | Opt::Steed(_) => Sign::Glyph(Glyph::Paw, EMBER),
        Opt::Dungeon(_) | Opt::Enter => Sign::Glyph(Glyph::Swords, EMBER),
        Opt::Party | Opt::Toggle(_) => Sign::Glyph(Glyph::Shield, Color::srgb(0.55, 0.75, 1.0)),
        Opt::Upgrade | Opt::Raise(_) => Sign::Glyph(Glyph::Gem, Color::srgb(0.75, 0.55, 1.0)),
        Opt::Journal => Sign::Glyph(Glyph::Book, PARCH),
        Opt::Bounties | Opt::BountyClaim(_) => Sign::Glyph(Glyph::Scroll, GOLD_HI),
        Opt::Specs => Sign::Glyph(Glyph::Crown, GOLD_HI),
        Opt::Ascents => Sign::Glyph(Glyph::Ascend, Color::srgb(1.0, 0.85, 0.5)),
        Opt::Difficulty => Sign::Glyph(Glyph::Skull, Color::srgb(1.0, 0.55, 0.45)),
        Opt::Accept(_) | Opt::Complete(_) | Opt::Bye | Opt::Back => Sign::None,
    }
}

/// An answer's label as it is shown (the quest marks are drawn, not written).
fn shown(label: &str) -> &str {
    label.strip_prefix("! ").or_else(|| label.strip_prefix("? ")).unwrap_or(label)
}

/// A quest's mark, drawn: the letter in a ring of its colour.
fn mark_badge(p: &mut ChildSpawnerCommands, ga: &GameAssets, ch: &str, col: Color, size: f32) {
    p.spawn((
        Node { width: px(size), height: px(size), flex_shrink: 0.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(px(2)), border_radius: BorderRadius::MAX, ..default() },
        BackgroundColor(col.with_alpha(0.16)),
        BorderColor::all(col),
    ))
    .with_children(|b| {
        b.spawn(text(ga, ch, FontKind::Title, size * 0.66, col));
    });
}

/// A heading inside the dialogue (a quest's goals, its reward), with a fine rule after it.
fn section(p: &mut ChildSpawnerCommands, ga: &GameAssets, title: &str) {
    p.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(10), margin: UiRect::top(px(4)), flex_shrink: 0.0, ..default() }).with_children(|r| {
        r.spawn(text(ga, title, FontKind::Title, 17.0, GOLD));
        r.spawn((Node { height: px(1), flex_grow: 1.0, ..default() }, BackgroundColor(GOLD.with_alpha(0.3))));
    });
}

#[allow(clippy::too_many_arguments)]
fn draw_dialogue(
    mut commands: Commands,
    st: Res<DialogueState>,
    mut dirty: ResMut<DialogueDirty>,
    character: Res<Character>,
    ga: Res<GameAssets>,
    mut icons: ResMut<Icons>,
    mut images: ResMut<Assets<Image>>,
    roots: Query<Entity, With<DialogueRoot>>,
    controls: Res<Controls>,
    reward: Res<RewardSel>,
    mut scroll: ResMut<DialogueScroll>,
    mut last_cursor: Local<Option<usize>>,
    mut last_device: Local<Option<crate::input::Device>>,
) {
    // (and when the hand changes from pad to touch or back: the buttons shown are that device's)
    let device_changed = *last_device != Some(controls.device);
    *last_device = Some(controls.device);
    if !dirty.0 && !st.is_changed() && !character.is_changed() && !reward.is_changed() && !device_changed {
        return;
    }
    dirty.0 = false;
    for r in &roots {
        commands.entity(r).try_despawn();
    }
    // (a new view starts at its top; the same one, redrawn, stays where it was)
    if scroll.view.as_ref() != Some(&st.view) {
        scroll.view = Some(st.view.clone());
        scroll.y = 0.0;
        *last_cursor = None;
    }
    let follow = *last_cursor != Some(st.cursor);
    *last_cursor = Some(st.cursor);
    let c = &*character;
    let d = npcs::def(st.npc);
    let opts = options(c, &st);
    let device = controls.device;
    let phone = crate::platform::is_phone();
    let touch = phone || device == crate::input::Device::Touch;
    // (a quest's own answers, to take it, hand it in or turn away, are the buttons at the foot; every other view lists
    // its answers in the column, as cards)
    let foot_buttons = matches!(st.view, DView::Offer(_) | DView::Complete(_) | DView::Progress(_));
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Row,
                column_gap: px(14),
                justify_content: JustifyContent::End,
                align_items: AlignItems::Center,
                padding: UiRect::axes(px(if phone { 14 } else { 36 }), px(if phone { 10 } else { 24 })),
                ..default()
            },
            GlobalZIndex(40),
            DialogueRoot,
            DespawnOnExit(PlayState::Dialogue),
        ))
        .with_children(|bg| {
            let w = if phone { 640.0 } else { 600.0 };
            // (the reward's details: the one chosen, or the first)
            let side = match &st.view {
                DView::Offer(q) | DView::Complete(q) => {
                    let items = crate::quests::reward_items(*q, c);
                    let i = if matches!(qdata::def(*q).reward, Reward::Choice(_)) { reward.0.min(items.len().saturating_sub(1)) } else { 0 };
                    items.get(i).cloned()
                }
                _ => None,
            };
            // (as tall as what it holds, up to the height of the screen; past that its column scrolls)
            bg.spawn(panel(px(w), Val::Auto))
                .insert(BackgroundColor(INDIGO_DEEP.with_alpha(1.0)))
                .insert(Node {
                    width: px(w),
                    height: Val::Auto,
                    max_height: percent(100),
                    padding: UiRect::all(px(if phone { 16 } else { 20 })),
                    border: UiRect::all(px(1.5)),
                    border_radius: BorderRadius::all(px(16)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(10),
                    ..default()
                })
                .with_children(|p| {
                    // (a reward's details stand beside the dialogue, level with its top)
                    if let Some(it) = side.as_ref() {
                        let eq = it.slot().and_then(|s| c.equipped(s));
                        p.spawn(Node { position_type: PositionType::Absolute, top: px(0), right: percent(100), margin: UiRect::right(px(14)), flex_direction: FlexDirection::Column, ..default() }).with_children(|t| {
                            spawn_item_tooltip(t, &ga, it, eq, c.class, c.level, None);
                        });
                    }
                    // ---- head: who this is, and (on the touch screen) the cross that ends the talk
                    p.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(14), flex_shrink: 0.0, ..default() }).with_children(|h| {
                        let initial: String = d.name.split_whitespace().last().unwrap_or(d.name).chars().take(1).collect();
                        h.spawn((
                            Node { width: px(54), height: px(54), flex_shrink: 0.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(px(2.5)), border_radius: BorderRadius::MAX, ..default() },
                            BackgroundColor(Color::srgba(0.42, 0.26, 0.08, 0.55)),
                            BorderColor::all(GOLD_HI),
                        ))
                        .with_children(|m| {
                            m.spawn(text(&ga, initial, FontKind::Title, 28.0, GOLD_HI));
                        });
                        h.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, min_width: px(0), row_gap: px(2), ..default() }).with_children(|n| {
                            n.spawn(text(&ga, d.name, FontKind::Title, if phone { 25.0 } else { 27.0 }, GOLD_HI));
                            n.spawn(text(&ga, d.title, FontKind::Ui, 15.0, PARCH_DIM));
                        });
                        if touch {
                            h.spawn((
                                Node { width: px(48), height: px(48), flex_shrink: 0.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(px(1.5)), border_radius: BorderRadius::MAX, ..default() },
                                BackgroundColor(Color::srgba(0.144, 0.118, 0.101, 0.95)),
                                BorderColor::all(GOLD.with_alpha(0.6)),
                                crate::touch::Tappable::Press(Btn::B),
                            ))
                            .with_children(|x| super::menu::cross(x, 22.0, PARCH));
                        }
                    });
                    p.spawn((Node { height: px(1), width: percent(100), flex_shrink: 0.0, ..default() }, BackgroundColor(GOLD.with_alpha(0.45))));
                    // ---- the column: what they say, the quest, its goals and reward, and the answers
                    p.spawn((
                        Node { flex_direction: FlexDirection::Column, row_gap: px(if phone { 8 } else { 10 }), flex_grow: 1.0, flex_shrink: 1.0, min_height: px(0), overflow: Overflow::scroll_y(), padding: UiRect::right(px(4)), ..default() },
                        ScrollPosition(Vec2::new(0.0, scroll.y)),
                        DialogueBody,
                        crate::touch::Draggable,
                    ))
                    .with_children(|p| {
                        let body_size = if phone { 18.0 } else { 18.5 };
                        match &st.view {
                            DView::Root => {
                                p.spawn(text(&ga, d.greeting, FontKind::Body, body_size + 1.0, PARCH));
                            }
                            DView::Offer(q) | DView::Progress(q) | DView::Complete(q) => {
                                let qd = qdata::def(*q);
                                let col = quest_color(qd);
                                p.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(10), flex_shrink: 0.0, ..default() }).with_children(|r| {
                                    let (m, mc) = match st.view {
                                        DView::Offer(_) => ("!", col),
                                        DView::Complete(_) => ("?", col),
                                        _ => ("?", MUTED),
                                    };
                                    mark_badge(r, &ga, m, mc, 32.0);
                                    r.spawn(text(&ga, qd.name, FontKind::Title, 23.0, col));
                                });
                                if qd.daily {
                                    p.spawn(text(&ga, "Tagesquest – einmal an jedem Tag", FontKind::Ui, 14.5, DAILY));
                                }
                                let body = match &st.view {
                                    DView::Offer(_) => qd.text,
                                    DView::Progress(_) => if qd.progress.is_empty() { "Habt Ihr es schon erledigt?" } else { qd.progress },
                                    _ => qd.complete,
                                };
                                p.spawn(text(&ga, body, FontKind::Body, body_size, PARCH));
                                if matches!(st.view, DView::Offer(_) | DView::Progress(_)) {
                                    section(p, &ga, "Ziele");
                                    p.spawn((
                                        Node { flex_direction: FlexDirection::Column, row_gap: px(6), padding: UiRect::all(px(12)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(10)), flex_shrink: 0.0, ..default() },
                                        BackgroundColor(Color::srgba(1.0, 0.9, 0.7, 0.05)),
                                        BorderColor::all(GOLD.with_alpha(0.25)),
                                    ))
                                    .with_children(|g| {
                                        g.spawn(text(&ga, qd.summary, FontKind::Ui, 16.5, PARCH));
                                        for (i, o) in qd.objs.iter().enumerate() {
                                            let n = crate::quests::objective_progress(c, *q, i);
                                            let done = n >= o.count();
                                            g.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(8), ..default() }).with_children(|r| {
                                                r.spawn((
                                                    Node { width: px(14), height: px(14), flex_shrink: 0.0, border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(3)), ..default() },
                                                    BackgroundColor(if done { GREEN.with_alpha(0.8) } else { Color::NONE }),
                                                    BorderColor::all(if done { GREEN } else { PARCH_DIM }),
                                                ));
                                                let what = if matches!(st.view, DView::Progress(_)) { format!("{}  {}/{}", o.label(), n.min(o.count()), o.count()) } else { o.label().to_string() };
                                                r.spawn(text(&ga, what, FontKind::Ui, 15.0, if done { GREEN } else { PARCH_DIM }));
                                            });
                                        }
                                    });
                                }
                                section(p, &ga, "Belohnung");
                                let xp = if c.level >= qdata::MAX_LEVEL { 0 } else { qdata::quest_xp(qd) };
                                p.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(18), flex_shrink: 0.0, ..default() }).with_children(|r| {
                                    if xp > 0 {
                                        r.spawn(text(&ga, format!("{xp} EP"), FontKind::Bold, 17.0, Color::srgb(0.78, 0.62, 1.0)));
                                    }
                                    super::menu::coins(r, &ga, qd.gold as u64, 17.0);
                                    if qd.marks > 0 {
                                        r.spawn(text(&ga, format!("{} Glutmarken", qd.marks), FontKind::Bold, 17.0, EMBER));
                                    }
                                    let rep = qdata::rep_reward(qd);
                                    if rep > 0 {
                                        r.spawn(text(&ga, format!("{rep} Ruf ({})", qdata::rep_faction(qd)), FontKind::Bold, 17.0, DAILY));
                                    }
                                });
                                let items = crate::quests::reward_items(*q, c);
                                if !items.is_empty() {
                                    let choice = matches!(qd.reward, Reward::Choice(_));
                                    if choice {
                                        let how = if !matches!(st.view, DView::Complete(_)) {
                                            "Ihr dürft eines davon wählen:"
                                        } else if touch {
                                            "Wählt Eure Belohnung (antippen):"
                                        } else {
                                            "Wählt Eure Belohnung (← →):"
                                        };
                                        p.spawn(text(&ga, how, FontKind::Ui, 14.5, PARCH_DIM));
                                    }
                                    p.spawn(Node { flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, column_gap: px(12), row_gap: px(10), flex_shrink: 0.0, ..default() }).with_children(|r| {
                                        for (i, it) in items.iter().enumerate() {
                                            let chosen = choice && i == reward.0.min(items.len() - 1);
                                            let picking = matches!(st.view, DView::Complete(_)) && choice;
                                            r.spawn((
                                                Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(4), width: px(96), padding: UiRect::all(px(6)), border: UiRect::all(px(if picking && chosen { 2.5 } else { 1.0 })), border_radius: BorderRadius::all(px(12)), ..default() },
                                                BackgroundColor(if picking && chosen { GOLD.with_alpha(0.22) } else { Color::srgba(1.0, 0.9, 0.7, 0.04) }),
                                                BorderColor::all(if picking && chosen { GOLD_HI } else { it.rarity.color().with_alpha(0.6) }),
                                                crate::touch::Tappable::Select(crate::touch::TapScope::Reward, i),
                                            ))
                                            .with_children(|b| {
                                                b.spawn(Node { width: px(60), height: px(60), ..default() }).with_children(|ic| {
                                                    ic.spawn((ImageNode::new(item_icon(&mut icons, &mut images, it)), Node { width: percent(100), height: percent(100), ..default() }));
                                                    if it.count > 1 {
                                                        ic.spawn((Node { position_type: PositionType::Absolute, right: px(2), bottom: px(0), ..default() }, text(&ga, format!("{}", it.count), FontKind::Bold, 14.0, PARCH)));
                                                    }
                                                });
                                                b.spawn((text(&ga, it.name.clone(), FontKind::Ui, 12.5, it.rarity.color()), TextLayout::justify(Justify::Center)));
                                            });
                                        }
                                    });
                                }
                                if qd.reward == Reward::Mount {
                                    p.spawn(text(&ga, "Reittier: Glutross (+75 % Tempo). Weitere Tiere verkaufen die Ställe der Kutscher.", FontKind::Bold, 16.0, GOLD_HI));
                                }
                            }
                            DView::Stable => {
                                use crate::data::mounts;
                                p.spawn(text(&ga, "Der Stall", FontKind::Title, 23.0, EMBER));
                                if let Some(m) = mounts::MOUNTS.get(st.cursor) {
                                    p.spawn(text(&ga, m.name, FontKind::Bold, 18.0, GOLD_HI));
                                    p.spawn(text(&ga, format!("{}  ·  kommt in {:.1} s  ·  ab Stufe {}", mounts::pace(m), m.call, m.level).replace('.', ","), FontKind::Ui, 15.0, PARCH_DIM));
                                    p.spawn(text(&ga, m.desc, FontKind::Body, body_size - 1.0, PARCH));
                                }
                                p.spawn((Node { flex_direction: FlexDirection::Row, column_gap: px(8), align_items: AlignItems::Center, ..default() },)).with_children(|r| {
                                    r.spawn(text(&ga, "Euer Gold:", FontKind::Ui, 15.0, PARCH_DIM));
                                    super::menu::coins(r, &ga, c.gold, 17.0);
                                });
                            }
                            DView::Travel => {
                                p.spawn(text(&ga, "Wohin soll die Reise gehen? Nur entdeckte Kutschstationen werden angefahren.", FontKind::Body, body_size, PARCH));
                            }
                            DView::Dungeon(id, sel) => {
                                let dd = crate::data::dungeons::def(*id);
                                let ch = crate::dungeon::choices(c, dd);
                                let diff = ch.get(*sel).copied().unwrap_or(crate::dungeon::Difficulty::Normal);
                                let rec = crate::dungeon::record(c, *id);
                                p.spawn(text(&ga, dd.name, FontKind::Title, 23.0, EMBER));
                                p.spawn(text(&ga, format!("{} · Stufe {}–{} · für einen Helden mit Begleiter oder zwei Helden", dd.zone, dd.levels.0, dd.levels.1), FontKind::Ui, 15.0, PARCH_DIM));
                                p.spawn(text(&ga, dd.lore, FontKind::Body, body_size - 1.0, PARCH));
                                let bosses: Vec<&str> = dd.bosses.iter().map(|b| crate::data::enemies::def(b.0).name).collect();
                                p.spawn(text(&ga, format!("Bosse: {}", bosses.join(" · ")), FontKind::Ui, 15.0, PARCH));
                                if rec.deepest > 0 {
                                    p.spawn(text(&ga, format!("Tiefste bezwungene Ebene: Tiefe {} · Nach dem letzten Boss führt ein Glutriss tiefer.", rec.deepest), FontKind::Ui, 15.0, EMBER));
                                }
                                let how = match diff {
                                    crate::dungeon::Difficulty::Normal => format!("Normal: Gegner Stufe {}–{}. Belohnung: seltene Beute, 10 Glutmarken.", dd.levels.0, dd.levels.1),
                                    crate::dungeon::Difficulty::Heroic => format!("Heroisch: alle Gegner Stufe {} und härter. Belohnung: epische Beute (Gegenstandsstufe {}), 20 Glutmarken, öffnet den Glutpfad.", crate::dungeon::hard_level(dd, c), crate::dungeon::hard_level(dd, c).saturating_sub(2).max(28)),
                                    crate::dungeon::Difficulty::Path(n) => format!("Glutpfad {n}: härter mit jeder Stufe, gegen die Uhr ({} min). Beute bis Gegenstandsstufe {}, {} Glutmarken. In der Zeit öffnen sich höhere Stufen.", (dd.par / 60.0) as u32, crate::dungeon::hard_level(dd, c).saturating_sub(4).max(26) + 2 + 2 * n.min(40), 20 + 5 * n),
                                    crate::dungeon::Difficulty::Hard => format!("Hart: Gegner auf Eurer Stufe ({}), 50 % mehr Leben, 25 % härtere Schläge. Belohnung: +30 % Erfahrung, +40 % magisches Finden, 14 Glutmarken.", c.level.max(dd.levels.1)),
                                    crate::dungeon::Difficulty::Torment(n) => format!("{}: Gegner auf Eurer Stufe ({}), viel stärker. Belohnung: +{} % Erfahrung und magisches Finden, öfter episch und legendär, {} Glutmarken.", diff.name(), c.level.max(dd.levels.1), 60 * n, 16 + 4 * n),
                                };
                                p.spawn(text(&ga, how, FontKind::Ui, 15.0, GOLD_HI));
                                let aff = crate::dungeon::affixes(diff, crate::dungeon::today());
                                for a in aff {
                                    p.spawn(text(&ga, format!("{}: {}", a.name(), a.text()), FontKind::Ui, 14.0, Color::srgb(1.0, 0.6, 0.45)));
                                }
                                let mut done = Vec::new();
                                if rec.normal > 0 {
                                    done.push(format!("Normal ×{}", rec.normal));
                                }
                                if rec.heroic > 0 {
                                    done.push(format!("Heroisch ×{}", rec.heroic));
                                }
                                if rec.best > 0 {
                                    done.push(format!("Bestwert Glutpfad {} in {}:{:02}", rec.best, (rec.best_time / 60.0) as u32, (rec.best_time % 60.0) as u32));
                                }
                                if !done.is_empty() {
                                    p.spawn(text(&ga, done.join(" · "), FontKind::Ui, 14.0, PARCH_DIM));
                                }
                                if c.party.is_empty() {
                                    p.spawn(text(&ga, "Ohne Gefährten wird es sehr schwer. Stellt Euch eine Gruppe zusammen!", FontKind::Ui, 14.0, Color::srgb(1.0, 0.5, 0.4)));
                                }
                            }
                            DView::Party(_) => {
                                p.spawn(text(&ga, "Bis zu drei Gefährten der Gilde gehen mit Euch in die Dungeons. Ein Beschützer hält die Gegner, eine Heilerin hält Euch am Leben – mit jedem gemeinsamen Dungeon wächst Euer Bund und sie werden stärker.", FontKind::Body, body_size - 1.0, PARCH));
                                let sel = opts.get(st.cursor).and_then(|o| if let Opt::Toggle(p) = o.0 { Some(p) } else { None });
                                if let Some(id) = sel {
                                    let pd = crate::party::def(id);
                                    p.spawn(text(&ga, format!("{} – {}", pd.name, pd.title), FontKind::Title, 18.0, GOLD_HI));
                                    p.spawn(text(&ga, pd.blurb, FontKind::Ui, 15.0, PARCH));
                                }
                            }
                            DView::Journal(id, _) => {
                                let dd = crate::data::dungeons::def(*id);
                                p.spawn(text(&ga, format!("{} – Taktiken", dd.name), FontKind::Title, 20.0, EMBER));
                                for (b, _) in dd.bosses {
                                    p.spawn(text(&ga, crate::data::enemies::def(*b).name, FontKind::Bold, 17.0, GOLD_HI));
                                    p.spawn(text(&ga, crate::data::dungeons::tactics(*b), FontKind::Body, 15.0, PARCH));
                                }
                                p.spawn(text(&ga, "Anführer (goldener Rahmen) heilen ihre Gruppe, schirmen sie ab oder treiben sie in Raserei – tötet sie zuerst. In jeder Halle wartet ein seltener Gegner in einem Seitenraum: er bringt einen Glutkristall.", FontKind::Ui, 13.5, PARCH_DIM));
                            }
                            DView::Stash(put, _) => {
                                p.spawn(text(&ga, format!("Truhe · {}/{STASH_MAX}", c.stash.len()), FontKind::Title, 20.0, EMBER));
                                let line = if *put { "Was Ihr hier ablegt, wartet in jedem Gasthaus auf Euch." } else { "Wählt, was zurück in die Taschen soll." };
                                p.spawn(text(&ga, line, FontKind::Body, body_size - 1.0, PARCH));
                            }
                            DView::Bounties => {
                                p.spawn(text(&ga, "Kopfgelder des Tages", FontKind::Title, 20.0, EMBER));
                                p.spawn(text(&ga, format!("Drei Aufträge, jeden Tag neue. Jeder erfüllte bringt {} Glutmarken und ein seltenes Teil, alle drei dazu ein verhülltes episches oder legendäres.", crate::data::bounties::BOUNTY_MARKS), FontKind::Body, body_size - 1.0, PARCH));
                            }
                            DView::SalvageSure(_) => {
                                p.spawn(text(&ga, "Wirklich zerlegen?", FontKind::Title, 20.0, EMBER));
                                p.spawn(text(&ga, "Ein episches oder legendäres Teil ist danach fort.", FontKind::Body, body_size - 1.0, PARCH));
                            }
                            DView::Salvage(_) | DView::Gamble | DView::Reforge => {
                                p.spawn(text(&ga, format!("Gildenamboss · {} Glutmarken", c.marks), FontKind::Title, 20.0, EMBER));
                                let line = match st.view {
                                    DView::Salvage(_) => "Zerlegte Ausrüstung wird zu Glutmarken: grau und weiß 1, blau 2, gelb 4, episch 8, legendär 15. Plunder wird gleich verkauft.",
                                    DView::Gamble => "Ein verhülltes Teil ist immer selten oder besser, eines von zehn legendär – mit einer Glutkraft.",
                                    _ => "Ein angelegtes Teil wird neu geschmiedet: Seltenheit und Stufe bleiben, alle Werte (und eine Glutkraft) werden neu gewürfelt.",
                                };
                                p.spawn(text(&ga, line, FontKind::Body, body_size - 1.0, PARCH));
                            }
                            DView::Upgrade => {
                                p.spawn(text(&ga, format!("Glutmarken: {}", c.marks), FontKind::Title, 20.0, EMBER));
                                p.spawn(text(&ga, "Jede Aufwertung hebt ein angelegtes Teil um 3 Gegenstandsstufen (bis 90) – so wachst Ihr über Stufe 30 hinaus. Glutmarken gibt es für jeden bezwungenen Dungeon, doppelt für den ersten am Tag.", FontKind::Body, body_size - 1.0, PARCH));
                            }
                        }
                        // the answers, as cards
                        if !foot_buttons {
                            p.spawn(Node { height: px(4), flex_shrink: 0.0, ..default() });
                            for (i, (opt, label)) in opts.iter().enumerate() {
                                let sel = i == st.cursor;
                                let quiet = matches!(opt, Opt::Bye | Opt::Back);
                                let col = match opt {
                                    Opt::TurnIn(q) | Opt::Offer(q) => quest_color(qdata::def(*q)),
                                    Opt::Progress(_) => PARCH_DIM,
                                    _ if quiet => PARCH_DIM,
                                    _ => PARCH,
                                };
                                let mut card = p.spawn((
                                    Node {
                                        flex_direction: FlexDirection::Row,
                                        column_gap: px(12),
                                        align_items: AlignItems::Center,
                                        min_height: px(if phone { 58 } else { 50 }),
                                        padding: UiRect::axes(px(14), px(8)),
                                        border: UiRect::all(px(if sel { 2.0 } else { 1.0 })),
                                        border_radius: BorderRadius::all(px(12)),
                                        flex_shrink: 0.0,
                                        ..default()
                                    },
                                    BackgroundColor(if sel { GOLD.with_alpha(0.22) } else if quiet { Color::NONE } else { Color::srgba(1.0, 0.9, 0.7, 0.05) }),
                                    BorderColor::all(if sel { GOLD_HI } else { GOLD.with_alpha(if quiet { 0.2 } else { 0.32 }) }),
                                    crate::touch::Tappable::Choose(crate::touch::TapScope::Dialogue, i),
                                ));
                                if sel && follow {
                                    card.insert(DialogueFollow);
                                }
                                card.with_children(|r| {
                                    match sign_of(opt) {
                                        Sign::Mark(m, mc) => mark_badge(r, &ga, m, mc, 32.0),
                                        Sign::Glyph(g, gc) => {
                                            r.spawn((ImageNode::new(icons.get(&mut images, g, gc, false)), Node { width: px(32), height: px(32), flex_shrink: 0.0, ..default() }));
                                        }
                                        Sign::None => {
                                            r.spawn(Node { width: px(32), height: px(32), flex_shrink: 0.0, ..default() });
                                        }
                                    }
                                    r.spawn((text(&ga, shown(label).to_string(), FontKind::Bold, if phone { 19.0 } else { 18.0 }, col), Node { flex_grow: 1.0, min_width: px(0), ..default() }));
                                    if matches!(opt, Opt::Progress(_)) {
                                        r.spawn(text(&ga, "in Arbeit", FontKind::Ui, 13.0, MUTED));
                                    }
                                    if sel && !touch {
                                        badge(r, &ga, Btn::A, device, 24.0);
                                    }
                                });
                            }
                        }
                    });
                    // ---- foot: a quest's own buttons; or (with a controller) what the buttons do
                    if foot_buttons {
                        p.spawn((Node { height: px(1), width: percent(100), flex_shrink: 0.0, ..default() }, BackgroundColor(GOLD.with_alpha(0.3))));
                        p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(12), flex_shrink: 0.0, ..default() }).with_children(|f| {
                            for (i, (opt, label)) in opts.iter().enumerate() {
                                let sel = i == st.cursor;
                                let primary = matches!(opt, Opt::Accept(_) | Opt::Complete(_));
                                let shown_label = match opt {
                                    Opt::Accept(_) => "Annehmen",
                                    Opt::Complete(_) => "Abschließen",
                                    _ => label.as_str(),
                                };
                                f.spawn((
                                    Node {
                                        flex_grow: if primary { 1.6 } else { 1.0 },
                                        flex_basis: px(0),
                                        height: px(if phone { 60 } else { 54 }),
                                        flex_direction: FlexDirection::Row,
                                        column_gap: px(10),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(px(if sel { 2.5 } else { 1.5 })),
                                        border_radius: BorderRadius::all(px(30)),
                                        ..default()
                                    },
                                    BackgroundColor(if primary { Color::srgba(0.46, 0.29, 0.08, if sel { 1.0 } else { 0.85 }) } else { Color::srgba(0.15, 0.11, 0.09, if sel { 1.0 } else { 0.9 }) }),
                                    BorderColor::all(if sel { GOLD_HI } else if primary { GOLD } else { GOLD.with_alpha(0.45) }),
                                    crate::touch::Tappable::Choose(crate::touch::TapScope::Dialogue, i),
                                ))
                                .with_children(|b| {
                                    if !touch {
                                        if sel {
                                            badge(b, &ga, Btn::A, device, 24.0);
                                        } else if !primary {
                                            badge(b, &ga, Btn::B, device, 24.0);
                                        }
                                    }
                                    b.spawn(text(&ga, shown_label, FontKind::Bold, if phone { 21.0 } else { 19.0 }, if primary { GOLD_HI } else { PARCH }));
                                });
                            }
                        });
                    } else if !touch {
                        p.spawn((Node { height: px(1), width: percent(100), flex_shrink: 0.0, ..default() }, BackgroundColor(GOLD.with_alpha(0.3))));
                        hint_row(p, &ga, device, &[(Btn::A, "Auswählen"), (Btn::B, if st.view == DView::Root { "Gespräch beenden" } else { "Zurück" })]);
                    }
                });
        });
}

/// The dialogue's column under a finger, kept in its bounds, and the chosen answer kept in view; where it stands is
/// remembered for the next redraw.
fn dialogue_scroll(
    mut commands: Commands,
    drag: Res<crate::touch::TouchDrag>,
    mut scroll: ResMut<DialogueScroll>,
    targets: Query<(Entity, &ComputedNode, &UiGlobalTransform), With<DialogueFollow>>,
    mut bodies: Query<(Entity, &ComputedNode, &UiGlobalTransform, &mut ScrollPosition), With<DialogueBody>>,
) {
    let Ok((be, n, btf, mut pos)) = bodies.single_mut() else { return };
    if n.size().y <= 0.0 {
        return;
    }
    let k = btf.matrix2.y_axis.length().max(1e-3);
    if drag.target == Some(be) {
        pos.y -= drag.delta.y * n.inverse_scale_factor / k;
    }
    for (e, node, tf) in &targets {
        if node.size().y <= 0.0 {
            continue;
        }
        commands.entity(e).try_remove::<DialogueFollow>();
        let (ht, hs) = (node.size().y * 0.5 * k, n.size().y * 0.5 * k);
        let (t0, t1) = (tf.translation.y - ht, tf.translation.y + ht);
        let (s0, s1) = (btf.translation.y - hs, btf.translation.y + hs);
        let pad = 10.0 * k / n.inverse_scale_factor;
        let d = if t0 < s0 + pad { t0 - s0 - pad } else if t1 > s1 - pad { t1 - s1 + pad } else { 0.0 };
        pos.y += d * n.inverse_scale_factor / k;
    }
    let max = ((n.content_size().y - n.size().y) * n.inverse_scale_factor).max(0.0);
    let y = pos.y.clamp(0.0, max);
    if y != pos.y {
        pos.y = y;
    }
    scroll.bypass_change_detection().y = y;
}

/// Selected quest reward (shared by input and drawing).
#[derive(Resource, Default)]
pub struct RewardSel(pub usize);

// ---------------------------------------------------------------- vendor

#[derive(Resource)]
pub struct VendorState {
    pub npc: crate::data::npcs::Npc,
    pub cursor: usize,
    /// 0 buying, 1 selling, 2 buying back what was sold
    pub page: u8,
    /// the entry last tapped (a second tap on it buys or sells)
    pub tapped: Option<usize>,
    pub dirty: bool,
}

impl Default for VendorState {
    fn default() -> Self {
        Self { npc: crate::data::npcs::Npc::Helga, cursor: 0, page: 0, dirty: true, tapped: None }
    }
}

#[derive(Component)]
struct VendorRoot;

pub fn vendor_stock(npc: crate::data::npcs::Npc, c: &Character) -> Vec<Item> {
    let d = npcs::def(npc);
    let hub_level = match d.hub {
        Some(HubId::Herdmoor) => 3,
        Some(HubId::Dornwacht) => 8,
        Some(HubId::Glutfeste) => 13,
        Some(HubId::Sturmhafen) => 13,
        Some(HubId::Reifwacht) => 22,
        Some(HubId::Nebelfurt) => 27,
        Some(HubId::Bernsteinwacht) => 31,
        Some(HubId::Smaragdhain) => 33,
        Some(HubId::Sandmark) => 35,
        Some(HubId::Drachenhort) => 38,
        Some(HubId::Windhorst) => 40,
        Some(HubId::Farnwacht) => 42,
        Some(HubId::Myzelheim) => 44,
        Some(HubId::Prismenhall) => 46,
        Some(HubId::Sternenanker) => 48,
        Some(HubId::Perlwacht) => 50,
        Some(HubId::Gebeinwacht) => 53,
        Some(HubId::Letztlicht) => 56,
        None => 30,
    };
    match d.vendor {
        Some(Vendor::Provisions) => {
            let tier = if hub_level >= 40 { 4 } else if hub_level >= 23 { 3 } else if hub_level >= 13 { 2 } else if hub_level >= 8 { 1 } else { 0 };
            let mut v = vec![];
            for t in 0..=tier {
                v.push(items::potion(Consumable::HealthPotion, t));
                v.push(items::potion(Consumable::ResourcePotion, t));
            }
            v.push(items::potion(Consumable::Food, 0));
            v
        }
        Some(Vendor::Armory) => {
            let lvl = c.level.max(hub_level).min(hub_level + 3);
            // (a new assortment with every level the hero gains)
            let mut rng = crate::util::Rng::new(npc as u64 * 1000 + lvl as u64 * 7 + c.class as u64 + c.level as u64 * 7919);
            let slots = [Slot::MainHand, Slot::OffHand, Slot::Chest, Slot::Legs, Slot::Head, Slot::Feet, Slot::Hands, Slot::Shoulders];
            slots
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let r = if i % 3 == 0 { crate::data::Rarity::Uncommon } else { crate::data::Rarity::Common };
                    items::generate_equipment(lvl, r, *s, c.class, &mut rng)
                })
                .collect()
        }
        None => vec![],
    }
}

/// What was sold at a vendor this session, newest first (to be bought back for what it fetched, as long as the game
/// runs): one press too many does not lose a good sword.
#[derive(Resource, Default)]
pub struct Buyback(pub Vec<(Item, u64)>);

impl Buyback {
    fn keep(&mut self, it: Item, v: u64) {
        self.0.insert(0, (it, v));
        self.0.truncate(12);
    }
}

pub fn buy_price(it: &Item) -> u64 {
    (it.value as u64 * 4).max(5)
}

#[allow(clippy::too_many_arguments)]
fn vendor_input(
    mut controls: ResMut<Controls>,
    mut vs: ResMut<VendorState>,
    mut character: ResMut<Character>,
    mut buyback: ResMut<Buyback>,
    mut next: ResMut<NextState<PlayState>>,
    mut sfx: MessageWriter<Sfx>,
    mut toasts: MessageWriter<Toast>,
) {
    if controls.back() {
        next.set(PlayState::Dialogue);
        sfx.write(Sfx::ui("ui_close"));
        return;
    }
    let turn = if controls.take(Btn::RB) { 1 } else if controls.take(Btn::LB) { 2 } else { 0 };
    if turn > 0 {
        vs.page = (vs.page + turn) % 3;
        vs.cursor = 0;
        vs.dirty = true;
        sfx.write(Sfx::ui("ui_tab"));
    }
    let stock = vendor_stock(vs.npc, &character);
    let sell_list: Vec<usize> = character.bag.iter().enumerate().filter(|(_, s)| s.as_ref().is_some_and(|i| i.value > 0)).map(|(i, _)| i).collect();
    let n = match vs.page {
        0 => stock.len(),
        1 => sell_list.len(),
        _ => buyback.0.len(),
    };
    if let Some(nav) = controls.take_nav() {
        match nav {
            Nav::Up => vs.cursor = vs.cursor.saturating_sub(1),
            Nav::Down => vs.cursor = (vs.cursor + 1).min(n.saturating_sub(1)),
            _ => {}
        }
        vs.dirty = true;
        sfx.write(Sfx::ui("ui_move"));
    }
    if controls.take(Btn::Y) {
        // sell all junk
        let mut total = 0u64;
        for s in character.bag.iter_mut() {
            if let Some(it) = s {
                if it.kind == ItemKind::Junk {
                    let v = it.value as u64 * it.count.max(1) as u64;
                    total += v;
                    buyback.keep(it.clone(), v);
                    *s = None;
                }
            }
        }
        if total > 0 {
            character.gold += total;
            toasts.write(Toast::info(&format!("Plunder verkauft: {}", money_str(total))));
            sfx.write(Sfx::ui("sell"));
        }
        vs.dirty = true;
    }
    if vs.page == 0 && controls.take(Btn::X) {
        // (a handful of a thing that stacks, at once: potions, food)
        if let Some(it) = stock.get(vs.cursor).filter(|it| it.max_stack > 1) {
            let price = buy_price(it);
            let mut bought = 0;
            for _ in 0..BUY_MANY {
                if character.gold < price || !character.add_item(it.clone()) {
                    break;
                }
                character.gold -= price;
                bought += 1;
            }
            if bought > 0 {
                sfx.write(Sfx::ui("buy"));
                toasts.write(Toast::info(&format!("{bought}× {} gekauft", it.name)));
            } else {
                toasts.write(Toast::error(if character.gold < price { "Nicht genug Gold." } else { "Eure Taschen sind voll." }));
                sfx.write(Sfx::ui("ui_error"));
            }
            vs.dirty = true;
        }
    }
    if controls.confirm() {
        if vs.page == 1 {
            if let Some(&bi) = sell_list.get(vs.cursor) {
                if let Some(it) = character.bag[bi].take() {
                    let v = it.value as u64 * it.count.max(1) as u64;
                    character.gold += v;
                    toasts.write(Toast::info(&format!("{} verkauft für {}", it.name, money_str(v))));
                    sfx.write(Sfx::ui("sell"));
                    buyback.keep(it, v);
                    vs.cursor = vs.cursor.min(sell_list.len().saturating_sub(2));
                }
            }
        } else if vs.page == 2 {
            if let Some((it, v)) = buyback.0.get(vs.cursor).cloned() {
                if character.gold < v {
                    toasts.write(Toast::error("Nicht genug Gold."));
                    sfx.write(Sfx::ui("ui_error"));
                } else if character.add_item(it.clone()) {
                    character.gold -= v;
                    buyback.0.remove(vs.cursor);
                    vs.cursor = vs.cursor.min(buyback.0.len().saturating_sub(1));
                    toasts.write(Toast::info(&format!("{} zurückgekauft", it.name)));
                    sfx.write(Sfx::ui("buy"));
                } else {
                    toasts.write(Toast::error("Eure Taschen sind voll."));
                }
            }
        } else if let Some(it) = stock.get(vs.cursor) {
            let price = buy_price(it);
            if character.gold < price {
                toasts.write(Toast::error("Nicht genug Gold."));
                sfx.write(Sfx::ui("ui_error"));
            } else if character.add_item(it.clone()) {
                character.gold -= price;
                sfx.write(Sfx::ui("buy"));
            } else {
                toasts.write(Toast::error("Eure Taschen sind voll."));
            }
        }
        vs.dirty = true;
    }
}

/// How many of a thing the hero already carries (all their stacks of it).
fn owned(c: &Character, it: &Item) -> u32 {
    c.bag.iter().flatten().filter(|b| b.key == it.key).map(|b| b.count.max(1)).sum()
}

/// What a thing is, in a few words, for its line in the list.
fn kind_line(c: &Character, it: &Item) -> String {
    match it.kind {
        ItemKind::Equip(s) => {
            let lvl = if it.req_level > c.level { format!("  ·  ab Stufe {}", it.req_level) } else { String::new() };
            format!("{}{}", s.name(), lvl)
        }
        ItemKind::Use(_) => {
            let n = owned(c, it);
            if n > 0 { format!("Verbrauchbar  ·  im Besitz: {n}") } else { "Verbrauchbar".into() }
        }
        ItemKind::Quest => "Questgegenstand".into(),
        ItemKind::Junk => "Plunder".into(),
    }
}

/// The vendor's list: where it was scrolled to (kept while it is redrawn).
#[derive(Resource, Default)]
struct VendorScroll(f32);

#[derive(Component)]
struct VendorBody;

#[derive(Component)]
struct VendorFollow;

/// How many a press of X buys of a thing that stacks.
const BUY_MANY: u32 = 5;

/// One big button of the vendor's: what it does, what it costs, and whether it can be done now.
fn trade_button(p: &mut ChildSpawnerCommands, ga: &GameAssets, label: &str, cost: Option<u64>, can: bool, primary: bool, b: Btn, device: crate::input::Device, touch: bool) {
    p.spawn((
        Node {
            height: px(54),
            flex_direction: FlexDirection::Row,
            column_gap: px(10),
            padding: UiRect::horizontal(px(16)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(if primary { 2.0 } else { 1.5 })),
            border_radius: BorderRadius::all(px(28)),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(if !can { Color::srgba(0.2, 0.18, 0.22, 0.8) } else if primary { Color::srgba(0.46, 0.29, 0.08, 1.0) } else { Color::srgba(0.16, 0.131, 0.112, 0.95) }),
        BorderColor::all(if !can { MUTED.with_alpha(0.5) } else if primary { GOLD_HI } else { GOLD.with_alpha(0.55) }),
        crate::touch::Tappable::Press(b),
    ))
    .with_children(|r| {
        if !touch {
            badge(r, ga, b, device, 24.0);
        }
        r.spawn(text(ga, label, FontKind::Bold, 19.0, if !can { MUTED } else if primary { GOLD_HI } else { PARCH }));
        if let Some(v) = cost {
            super::menu::coins(r, ga, v, 17.0);
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn draw_vendor(
    mut commands: Commands,
    mut vs: ResMut<VendorState>,
    character: Res<Character>,
    buyback: Res<Buyback>,
    ga: Res<GameAssets>,
    mut icons: ResMut<Icons>,
    mut images: ResMut<Assets<Image>>,
    roots: Query<Entity, With<VendorRoot>>,
    controls: Res<Controls>,
    scroll: Res<VendorScroll>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut last: Local<Option<(u8, usize)>>,
) {
    if !vs.dirty && !character.is_changed() && !buyback.is_changed() {
        return;
    }
    vs.dirty = false;
    for r in &roots {
        commands.entity(r).try_despawn();
    }
    let c = &*character;
    let d = npcs::def(vs.npc);
    let stock = vendor_stock(vs.npc, c);
    let sell_list: Vec<usize> = c.bag.iter().enumerate().filter(|(_, s)| s.as_ref().is_some_and(|i| i.value > 0)).map(|(i, _)| i).collect();
    let device = controls.device;
    let phone = crate::platform::is_phone();
    let touch = phone || device == crate::input::Device::Touch;
    // (a new side, or the cursor moved: the list follows it; a redraw for anything else keeps its place)
    let follow = *last != Some((vs.page, vs.cursor));
    let page_changed = last.map(|l| l.0) != Some(vs.page);
    *last = Some((vs.page, vs.cursor));
    let rows: Vec<(Item, u64)> = match vs.page {
        1 => sell_list
            .iter()
            .map(|i| {
                let it = c.bag[*i].clone().unwrap();
                let v = it.value as u64 * it.count.max(1) as u64;
                (it, v)
            })
            .collect(),
        2 => buyback.0.clone(),
        _ => stock.iter().map(|it| (it.clone(), buy_price(it))).collect(),
    };
    let cursor = vs.cursor.min(rows.len().saturating_sub(1));
    // (shaped like the screen: on the phone laid out small and shown enlarged, as the game menu is)
    let aspect = windows.single().map(|w| (w.width() / w.height().max(1.0)).clamp(1.3, 2.3)).unwrap_or(1.6);
    let h = if phone { 520.0 } else { 660.0 };
    let w = (h * aspect - 24.0).clamp(h * 1.3, 1180.0);
    let free = c.bag.iter().filter(|s| s.is_none()).count();
    let junk: u64 = c.bag.iter().flatten().filter(|i| i.kind == ItemKind::Junk).map(|i| i.value as u64 * i.count.max(1) as u64).sum();
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgba(0.016, 0.013, 0.011, 0.62)),
            GlobalZIndex(45),
            VendorRoot,
            DespawnOnExit(PlayState::Vendor),
        ))
        .with_children(|bg| {
            let mut pn = bg.spawn(panel(px(w), px(h)));
            pn.insert(BackgroundColor(INDIGO_DEEP.with_alpha(1.0))).insert(Node {
                width: px(w),
                height: px(h),
                padding: UiRect::all(px(16)),
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::all(px(16)),
                flex_direction: FlexDirection::Column,
                row_gap: px(10),
                ..default()
            });
            if phone {
                pn.insert(super::theme::GrowPanel);
            }
            pn.with_children(|p| {
                // ---- head: who sells, the three sides, the purse, and the cross
                p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(12), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }).with_children(|hd| {
                    let glyph = match d.vendor {
                        Some(Vendor::Armory) => Glyph::Swords,
                        _ => Glyph::Potion,
                    };
                    hd.spawn((ImageNode::new(icons.get(&mut images, glyph, GOLD_HI, false)), Node { width: px(44), height: px(44), flex_shrink: 0.0, ..default() }));
                    hd.spawn(Node { flex_direction: FlexDirection::Column, min_width: px(0), ..default() }).with_children(|n| {
                        n.spawn(text(&ga, d.name, FontKind::Title, 24.0, GOLD_HI));
                        n.spawn(text(&ga, d.title, FontKind::Ui, 14.0, PARCH_DIM));
                    });
                    hd.spawn(Node { flex_grow: 1.0, ..default() });
                    if !touch {
                        hd.spawn((Node::default(), crate::touch::Tappable::Press(Btn::LB))).with_children(|b| badge(b, &ga, Btn::LB, device, 24.0));
                    }
                    hd.spawn((
                        Node { flex_direction: FlexDirection::Row, padding: UiRect::all(px(3)), border_radius: BorderRadius::all(px(22)), border: UiRect::all(px(1)), ..default() },
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.35)),
                        BorderColor::all(GOLD.with_alpha(0.35)),
                    ))
                    .with_children(|tabs| {
                        for (pg, label) in ["Kaufen", "Verkaufen", "Rückkauf"].into_iter().enumerate() {
                            let active = vs.page as usize == pg;
                            tabs.spawn((
                                Node { padding: UiRect::axes(px(if phone { 18 } else { 16 }), px(if phone { 9 } else { 6 })), border_radius: BorderRadius::all(px(20)), ..default() },
                                BackgroundColor(if active { Color::srgba(0.46, 0.29, 0.08, 1.0) } else { Color::NONE }),
                                crate::touch::Tappable::Choose(crate::touch::TapScope::Vendor, VENDOR_BUY_TAB - pg),
                            ))
                            .with_children(|b| {
                                b.spawn(text(&ga, label, FontKind::Bold, 17.0, if active { GOLD_HI } else { PARCH_DIM }));
                            });
                        }
                    });
                    if !touch {
                        hd.spawn((Node::default(), crate::touch::Tappable::Press(Btn::RB))).with_children(|b| badge(b, &ga, Btn::RB, device, 24.0));
                    }
                    hd.spawn(Node { width: px(10), ..default() });
                    super::menu::coins(hd, &ga, c.gold, 19.0);
                    if touch {
                        hd.spawn((
                            Node { width: px(46), height: px(46), margin: UiRect::left(px(6)), flex_shrink: 0.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(px(1.5)), border_radius: BorderRadius::MAX, ..default() },
                            BackgroundColor(Color::srgba(0.144, 0.118, 0.101, 0.95)),
                            BorderColor::all(GOLD.with_alpha(0.6)),
                            crate::touch::Tappable::Press(Btn::B),
                        ))
                        .with_children(|x| super::menu::cross(x, 21.0, PARCH));
                    }
                });
                p.spawn((Node { height: px(1), width: percent(100), flex_shrink: 0.0, ..default() }, BackgroundColor(GOLD.with_alpha(0.4))));
                // ---- body: the list, and beside it what is chosen and what can be done with it
                p.spawn(Node { flex_grow: 1.0, min_height: px(0), flex_direction: FlexDirection::Row, column_gap: px(16), ..default() }).with_children(|body| {
                    body.spawn((
                        Node { flex_grow: 1.0, flex_basis: px(0), min_width: px(0), flex_direction: FlexDirection::Column, row_gap: px(6), overflow: Overflow::scroll_y(), padding: UiRect::right(px(4)), ..default() },
                        ScrollPosition(Vec2::new(0.0, if page_changed { 0.0 } else { scroll.0 })),
                        VendorBody,
                        crate::touch::Draggable,
                    ))
                    .with_children(|l| {
                        if rows.is_empty() {
                            let empty = match vs.page {
                                1 => "Nichts, was sich verkaufen ließe.",
                                2 => "Noch nichts verkauft. Was Ihr hier verkauft, könnt Ihr zurückkaufen, solange das Spiel läuft.",
                                _ => "Nichts im Angebot.",
                            };
                            l.spawn(text(&ga, empty, FontKind::Body, 17.0, PARCH_DIM));
                        }
                        for (i, (it, price)) in rows.iter().enumerate() {
                            let sel = i == cursor;
                            let dear = vs.page != 1 && c.gold < *price;
                            let mut row = l.spawn((
                                Node {
                                    flex_direction: FlexDirection::Row,
                                    column_gap: px(12),
                                    align_items: AlignItems::Center,
                                    min_height: px(if phone { 62 } else { 56 }),
                                    padding: UiRect::axes(px(8), px(5)),
                                    border: UiRect::all(px(if sel { 2.0 } else { 1.0 })),
                                    border_radius: BorderRadius::all(px(12)),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                                BackgroundColor(if sel { GOLD.with_alpha(0.2) } else { Color::srgba(1.0, 0.9, 0.7, 0.04) }),
                                BorderColor::all(if sel { GOLD_HI } else { GOLD.with_alpha(0.18) }),
                                crate::touch::Tappable::Select(crate::touch::TapScope::Vendor, i),
                            ));
                            if sel && follow {
                                row.insert(VendorFollow);
                            }
                            row.with_children(|r| {
                                r.spawn((
                                    Node { width: px(46), height: px(46), flex_shrink: 0.0, border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(10)), overflow: Overflow::clip(), ..default() },
                                    BorderColor::all(it.rarity.color().with_alpha(0.8)),
                                ))
                                .with_children(|ic| {
                                    ic.spawn((ImageNode::new(item_icon(&mut icons, &mut images, it)), Node { width: percent(100), height: percent(100), ..default() }));
                                });
                                r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, min_width: px(0), row_gap: px(2), ..default() }).with_children(|n| {
                                    let name = if it.count > 1 { format!("{} ×{}", it.name, it.count) } else { it.name.clone() };
                                    n.spawn(text(&ga, name, FontKind::Bold, 17.0, it.rarity.color()));
                                    n.spawn(text(&ga, kind_line(c, it), FontKind::Ui, 13.5, PARCH_DIM));
                                });
                                r.spawn(Node { flex_shrink: 0.0, ..default() }).with_children(|pr| {
                                    if dear {
                                        pr.spawn(text(&ga, money_str(*price), FontKind::Bold, 15.0, Color::srgb(1.0, 0.45, 0.4)));
                                    } else {
                                        super::menu::coins(pr, &ga, *price, 15.0);
                                    }
                                });
                            });
                        }
                    });
                    // what is chosen, and the buttons
                    body.spawn(Node { width: px(if phone { 400.0 } else { 420.0 }), flex_shrink: 0.0, flex_direction: FlexDirection::Column, row_gap: px(10), ..default() }).with_children(|r| {
                        let Some((it, price)) = rows.get(cursor).cloned() else { return };
                        r.spawn(Node { flex_grow: 1.0, min_height: px(0), flex_direction: FlexDirection::Column, overflow: Overflow::clip_y(), ..default() }).with_children(|t| {
                            let eq = it.slot().and_then(|s| c.equipped(s));
                            spawn_item_tooltip(t, &ga, &it, eq, c.class, c.level, None);
                        });
                        match vs.page {
                            1 => {
                                trade_button(r, &ga, "Verkaufen", Some(price), true, true, Btn::A, device, touch);
                            }
                            2 => {
                                let can = c.gold >= price && free > 0;
                                trade_button(r, &ga, if free == 0 { "Taschen voll" } else if can { "Zurückkaufen" } else { "Zu wenig Geld" }, Some(price), can, true, Btn::A, device, touch);
                            }
                            _ => {
                                let can = c.gold >= price;
                                let label = if !can { "Zu wenig Geld" } else if free == 0 && it.max_stack <= 1 { "Taschen voll" } else { "Kaufen" };
                                trade_button(r, &ga, label, Some(price), can && (free > 0 || it.max_stack > 1), true, Btn::A, device, touch);
                                if it.max_stack > 1 {
                                    let many = (price * BUY_MANY as u64, c.gold >= price * BUY_MANY as u64);
                                    trade_button(r, &ga, &format!("{BUY_MANY} Stück kaufen"), Some(many.0), many.1, false, Btn::X, device, touch);
                                }
                            }
                        }
                    });
                });
                // ---- foot: the bags, selling the junk at once, and (with a controller) the way back
                p.spawn((Node { height: px(1), width: percent(100), flex_shrink: 0.0, ..default() }, BackgroundColor(GOLD.with_alpha(0.3))));
                p.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(14), flex_shrink: 0.0, ..default() }).with_children(|f| {
                    f.spawn((ImageNode::new(icons.get(&mut images, Glyph::Bag, PARCH, false)), Node { width: px(28), height: px(28), ..default() }));
                    let used = c.bag.len() - free;
                    f.spawn(text(&ga, format!("Taschen: {used} / {} belegt", c.bag.len()), FontKind::Ui, 16.0, if free == 0 { Color::srgb(1.0, 0.45, 0.4) } else { PARCH_DIM }));
                    f.spawn(Node { flex_grow: 1.0, ..default() });
                    if junk > 0 {
                        f.spawn((
                            Node { flex_direction: FlexDirection::Row, column_gap: px(8), align_items: AlignItems::Center, padding: UiRect::axes(px(14), px(7)), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(20)), ..default() },
                            BackgroundColor(Color::srgba(0.16, 0.131, 0.112, 0.95)),
                            BorderColor::all(GOLD.with_alpha(0.55)),
                            crate::touch::Tappable::Press(Btn::Y),
                        ))
                        .with_children(|b| {
                            if !touch {
                                badge(b, &ga, Btn::Y, device, 22.0);
                            }
                            b.spawn(text(&ga, "Plunder verkaufen", FontKind::Bold, 16.0, PARCH));
                            super::menu::coins(b, &ga, junk, 15.0);
                        });
                    }
                    if !touch {
                        hint_row(f, &ga, device, &[(Btn::B, "Zurück")]);
                    }
                });
            });
        });
}

/// The vendor's list under a finger, kept in its bounds, and the chosen entry kept in view.
fn vendor_scroll(
    mut commands: Commands,
    drag: Res<crate::touch::TouchDrag>,
    mut scroll: ResMut<VendorScroll>,
    targets: Query<(Entity, &ComputedNode, &UiGlobalTransform), With<VendorFollow>>,
    mut bodies: Query<(Entity, &ComputedNode, &UiGlobalTransform, &mut ScrollPosition), With<VendorBody>>,
) {
    let Ok((be, n, btf, mut pos)) = bodies.single_mut() else { return };
    if n.size().y <= 0.0 {
        return;
    }
    let k = btf.matrix2.y_axis.length().max(1e-3);
    if drag.target == Some(be) {
        pos.y -= drag.delta.y * n.inverse_scale_factor / k;
    }
    for (e, node, tf) in &targets {
        if node.size().y <= 0.0 {
            continue;
        }
        commands.entity(e).try_remove::<VendorFollow>();
        let (ht, hs) = (node.size().y * 0.5 * k, n.size().y * 0.5 * k);
        let (t0, t1) = (tf.translation.y - ht, tf.translation.y + ht);
        let (s0, s1) = (btf.translation.y - hs, btf.translation.y + hs);
        let pad = 8.0 * k / n.inverse_scale_factor;
        let d = if t0 < s0 + pad { t0 - s0 - pad } else if t1 > s1 - pad { t1 - s1 + pad } else { 0.0 };
        pos.y += d * n.inverse_scale_factor / k;
    }
    let max = ((n.content_size().y - n.size().y) * n.inverse_scale_factor).max(0.0);
    let y = pos.y.clamp(0.0, max);
    if y != pos.y {
        pos.y = y;
    }
    scroll.bypass_change_detection().0 = y;
}

// ---------------------------------------------------------------- death & victory

#[derive(Component)]
struct DeathRoot;

fn spawn_death(mut commands: Commands, ga: Res<GameAssets>, controls: Res<Controls>, coop: Option<Res<crate::coop::Coop>>, run: Option<Res<crate::dungeon::Run>>) {
    // (in a dungeon one stands up again at its door, inside, not at a graveyard)
    let body = if run.is_some() { "Die Glut in Euch glimmt noch. Am Eingang dieser Tiefe könnt Ihr wieder aufstehen." } else { "Die Glut in Euch glimmt noch. Am nächsten Friedhof könnt Ihr wieder aufstehen." };
    // (in a game for two only the fallen hero's half: the other fights on and must see)
    let wide = if coop.is_some_and(|c| c.duo) { 50 } else { 100 };
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: percent(wide), height: percent(100), flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, align_items: AlignItems::Center, row_gap: px(16), ..default() },
            BackgroundColor(Color::srgba(0.12, 0.0, 0.02, 0.55)),
            GlobalZIndex(60),
            DeathRoot,
            DespawnOnExit(PlayState::Dead),
        ))
        .with_children(|p| {
            p.spawn((text(&ga, "Ihr seid gefallen", FontKind::Title, 54.0, Color::srgb(0.95, 0.35, 0.3)), TextShadow { offset: Vec2::new(2.0, 2.0), color: Color::BLACK }));
            p.spawn(text(&ga, body, FontKind::Body, 20.0, PARCH));
            p.spawn(Node { margin: UiRect::top(px(10)), ..default() }).with_children(|h| {
                hint_row(h, &ga, controls.device, &[(Btn::A, "Wiederbeleben")]);
            });
        });
}

#[allow(clippy::type_complexity)]
fn death_input(
    mut controls: ResMut<Controls>,
    mut next: ResMut<NextState<PlayState>>,
    mut player: Query<(&mut Unit, &mut Transform, &mut Auras, &mut crate::player::Mover, &mut crate::models::AnimCtl), With<Player>>,
    terrain: Res<Terrain>,
    mut fade: ResMut<ScreenFade>,
    mut sfx: MessageWriter<Sfx>,
    mut delay: Local<f32>,
    time: Res<Time<Real>>,
) {
    *delay += time.delta_secs();
    if *delay < 1.2 {
        return;
    }
    if controls.confirm() {
        *delay = 0.0;
        if crate::progression::resurrect(&mut player, &terrain).is_some() {
            fade.start(1.0);
            sfx.write(Sfx::ui("resurrect"));
            next.set(PlayState::World);
        }
    }
}

#[derive(Component)]
struct VictoryRoot;

fn spawn_victory(mut commands: Commands, ga: Res<GameAssets>, controls: Res<Controls>, character: Res<Character>) {
    let c = &*character;
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, align_items: AlignItems::Center, row_gap: px(14), padding: UiRect::all(px(60)), ..default() },
            BackgroundColor(Color::srgba(0.04, 0.033, 0.028, 0.8)),
            GlobalZIndex(70),
            VictoryRoot,
            DespawnOnExit(PlayState::Victory),
        ))
        .with_children(|p| {
            // (Malvoren's fall; and at the very end, the scattered sparks brought home)
            let last = c.quest_done(crate::data::quests::Q::Glutschwinge);
            let end = c.quest_done(crate::data::quests::Q::DawnReturns);
            let (title, body) = if end {
                ("Ascharon hat wieder einen Morgen", "Der Urfunke liegt im Schacht unter Thymeras Thron, und die Weltenglut steht wieder, wo sie hingehört. Es fällt keine Asche mehr. Über dem Meer wird der Rand rot und breiter, zum ersten Mal seit drei Generationen. Den Funken, der Euch aus dem Riss zurückgeholt hat, habt Ihr dazugelegt. Was Euch jetzt wärmt, wärmt alle.\n\nDie Tiefen unter dem Land ordnen sich weiter bei jedem Abstieg neu. Sie warten auf Euch.")
            } else if last {
                ("Der Himmel reißt", "Brandschwinge ist gefallen. Alle Funken, die der Kult ihr zugetragen hatte, stiegen in einer Säule bis in die Wolken, und im Osten ging der Himmel auf wie eine Naht. Sie war nur der Ofen. Die Glut hat einen Weg nach außen gefunden.\n\nJenseits des Risses hängen die Splitterlande über dem Meer. Dort baut der Aschenfürst seinen Leib.")
            } else {
                ("Der Rußturm fällt", "Tharvold ist gefallen. Die drei Splitter sitzen im Urfunken-Gefäß, und über dem Schwelsee hebt sich der Rauch. In Kohlstatt läuten die Glocken, in Schlackenfeste dröhnen die Essen, in Weißwacht knackt das Eis.\n\nDoch aus dem Riss hat etwas geantwortet: Tharvold war nur die Hand des Aschenfürsten. Und aus dem Turm stoben Funken nach Norden, über die Landenge. Die Glutwächterin am Schwelsee weiß mehr.")
            };
            p.spawn((text(&ga, title, FontKind::Title, 52.0, EMBER), TextShadow { offset: Vec2::new(2.0, 2.0), color: Color::BLACK }));
            p.spawn(text(&ga, body, FontKind::Body, 21.0, PARCH));
            p.spawn(text(&ga, format!("{} · Stufe {} {} · Spielzeit {}h {:02}m · {} Gegner besiegt · {} Tode · {} Quests", c.name, c.level, c.class.name(), (c.playtime / 3600.0) as u32, ((c.playtime / 60.0) as u32) % 60, c.kills, c.deaths, c.done.len()), FontKind::Ui, 17.0, GOLD_HI));
            p.spawn(text(&ga, concat!("Emberdawn v", env!("CARGO_PKG_VERSION"), " · Musik: Kevin MacLeod (incompetech.com, CC BY 4.0) u. a. · Figuren: KayKit (CC0) · Kreaturen: Polyfork (CC BY 4.0) · Gemalter Look nach „Small Magic“ (MIT) · Engine: Bevy"), FontKind::Ui, 14.0, PARCH_DIM));
            p.spawn(Node { margin: UiRect::top(px(10)), ..default() }).with_children(|h| hint_row(h, &ga, controls.device, &[(Btn::A, "Weiterspielen")]));
        });
}

fn victory_input(mut controls: ResMut<Controls>, mut next: ResMut<NextState<PlayState>>, mut character: ResMut<Character>, mut ms: ResMut<crate::audio::MusicState>, mut delay: Local<f32>, time: Res<Time<Real>>) {
    *delay += time.delta_secs();
    if *delay > 2.0 && controls.confirm() {
        // (the next such screen waits its two seconds again)
        *delay = 0.0;
        character.victory = true;
        if character.quest_done(crate::data::quests::Q::Glutschwinge) {
            character.ending = true;
        }
        if character.quest_done(crate::data::quests::Q::DawnReturns) {
            character.finale = true;
        }
        ms.forced = None;
        next.set(PlayState::World);
    }
}

const VENDOR_BUY_TAB: usize = usize::MAX - 1;

/// Taps in a dialogue: an answer is chosen at once; a reward is selected.
fn dialogue_taps(mut taps: MessageReader<crate::touch::Tap>, mut st: ResMut<DialogueState>, mut reward: ResMut<RewardSel>, mut dirty: ResMut<DialogueDirty>, mut controls: ResMut<Controls>) {
    use crate::touch::TapScope;
    for t in taps.read() {
        match t.scope {
            TapScope::Dialogue => {
                st.cursor = t.index;
                controls.force(Btn::A);
            }
            TapScope::Reward => {
                reward.0 = t.index;
                dirty.0 = true;
            }
            _ => {}
        }
    }
}

/// Taps at a vendor: buying or selling; an item is selected, and tapped again bought or sold.
fn vendor_taps(mut taps: MessageReader<crate::touch::Tap>, mut vs: ResMut<VendorState>, mut controls: ResMut<Controls>) {
    for t in taps.read() {
        if t.scope != crate::touch::TapScope::Vendor {
            continue;
        }
        if t.index >= VENDOR_BUY_TAB - 2 {
            let pg = (VENDOR_BUY_TAB - t.index.min(VENDOR_BUY_TAB)) as u8;
            if vs.page != pg {
                vs.page = pg;
                vs.cursor = 0;
                vs.dirty = true;
            }
            vs.tapped = None;
        } else if vs.tapped == Some(t.index) {
            vs.cursor = t.index;
            controls.force(Btn::A);
        } else {
            vs.cursor = t.index;
            vs.tapped = Some(t.index);
            vs.dirty = true;
        }
    }
}

pub struct DialoguePlugin;

impl Plugin for DialoguePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DialogueDirty>()
            .init_resource::<DialogueScroll>()
            .init_resource::<VendorScroll>()
            .init_resource::<VendorState>()
            .init_resource::<Buyback>()
            .init_resource::<RewardSel>()
            .add_systems(Update, (dialogue_taps, dialogue_input, draw_dialogue, dialogue_scroll).chain().run_if(in_state(PlayState::Dialogue)))
            .add_systems(OnEnter(PlayState::Dialogue), |mut d: ResMut<DialogueDirty>| d.0 = true)
            .add_systems(Update, (vendor_taps, vendor_input, draw_vendor, vendor_scroll).chain().run_if(in_state(PlayState::Vendor)))
            .add_systems(OnEnter(PlayState::Vendor), |mut v: ResMut<VendorState>| {
                v.dirty = true;
                v.tapped = None;
            })
            .add_systems(OnEnter(PlayState::Dead), spawn_death)
            .add_systems(Update, death_input.run_if(in_state(PlayState::Dead)))
            .add_systems(OnEnter(PlayState::Victory), spawn_victory)
            .add_systems(Update, victory_input.run_if(in_state(PlayState::Victory)));
    }
}
