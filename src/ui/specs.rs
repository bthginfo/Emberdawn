//! The choice of a way of mastery (Spezialisierung), at the guild's master in Herdmoor: the three ways of the hero's
//! class side by side, each with its tale, its role and the three abilities its tree teaches. The first choice is free; a
//! change costs gold and gives the old way's points back. The same screen offers, from level 40, the two paths of
//! ascent (Aufstieg, see `data::ascents`): a second way on top of the first, with a tree and three abilities of its own.

use super::theme::*;
use super::*;
use crate::audio::Sfx;
use crate::combat::abilities::tooltip;
use crate::combat::{Player, Stats};
use crate::data::abilities::def;
use crate::data::ascents;
use crate::data::specs::{self, Spec, RESPEC_COST, UNLOCK_LEVEL};
use crate::input::{Btn, Controls, Nav};
use crate::progression::SaveNow;
use crate::states::PlayState;

/// The choice screen's state: which way is chosen on it, and whether a change waits to be confirmed.
#[derive(Resource, Default)]
pub struct SpecScreen {
    pub sel: usize,
    pub confirm: bool,
    pub dirty: bool,
    /// seconds until a change asked for can be confirmed (a second press of A, or a double tap, does not change ways)
    pub armed: f32,
    /// the paths of ascent offered, not the ways of mastery
    pub ascent: bool,
}

impl SpecScreen {
    /// Open on the way the hero has (or the first).
    pub fn open(&mut self, c: &Character) {
        let ways = specs::of_class(c.class);
        self.sel = c.spec.and_then(|s| ways.iter().position(|w| *w == s)).unwrap_or(0);
        self.confirm = false;
        self.dirty = true;
        self.ascent = false;
    }

    /// Open on the paths of ascent, on the one the hero has (or the first).
    pub fn open_ascent(&mut self, c: &Character) {
        let ways = ascents::of_class(c.class);
        self.sel = c.ascent.and_then(|s| ways.iter().position(|w| *w == s)).unwrap_or(0);
        self.confirm = false;
        self.dirty = true;
        self.ascent = true;
    }

    /// The ways offered: the class's three of mastery, or its two of ascent.
    pub fn ways(&self, c: &Character) -> Vec<Spec> {
        if self.ascent { ascents::of_class(c.class).to_vec() } else { specs::of_class(c.class).to_vec() }
    }
}

#[derive(Component)]
struct SpecRoot;

/// An ability's text without the name of its way in front ("Fechtmeister. …", "Wilde Bestie · …").
pub fn skill_text(ab: crate::data::abilities::Ab, stats: Option<&Stats>, class: crate::data::Class) -> String {
    let t = match stats {
        Some(s) => tooltip(ab, s, class),
        None => def(ab).desc.replace("{dmg}", "…").replace("{dot}", "…").replace("{heal}", "…"),
    };
    let t = match t.split_once(". ") {
        Some((head, rest)) if specs::SPECS.iter().chain(ascents::ASCENTS).any(|d| d.name == head) => rest.to_string(),
        _ => t,
    };
    t.strip_prefix("Wilde Bestie · ").map(str::to_string).unwrap_or(t)
}

/// A way as a card: its sign and name, its role, its tale, and the abilities it brings (`full`: with their texts).
#[allow(clippy::too_many_arguments)]
pub fn spec_card(p: &mut ChildSpawnerCommands, ga: &GameAssets, icons: &mut Icons, images: &mut Assets<Image>, c: &Character, stats: Option<&Stats>, spec: Spec, sel: bool, full: bool, index: Option<usize>) {
    let d = spec.def();
    let mine = c.spec == Some(spec) || c.ascent == Some(spec);
    // (on the phone the screen is small and shown enlarged: smaller type, and the tree's summary is left to the
    // talents page)
    let phone = crate::platform::is_phone();
    let mut card = p.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            // (three cards on a phone's screen: the one chosen is wider, with its texts; the others short)
            flex_grow: if phone && sel && index.is_some() { 1.7 } else { 1.0 },
            flex_basis: px(0),
            min_width: px(0),
            row_gap: px(if phone { 4 } else { 6 }),
            padding: UiRect::all(px(if phone { 10 } else { 12 })),
            border: UiRect::all(px(if sel { 2.5 } else { 1.0 })),
            border_radius: BorderRadius::all(px(14)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(if sel { Color::srgba(0.16, 0.1, 0.06, 0.92) } else { Color::srgba(0.0, 0.0, 0.0, 0.3) }),
        BorderColor::all(if sel { GOLD_HI } else { GOLD.with_alpha(0.25) }),
    ));
    if let Some(i) = index {
        card.insert(crate::touch::Tappable::Select(crate::touch::TapScope::Spec, i));
    }
    card.with_children(|k| {
        k.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(10), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }).with_children(|h| {
            let img = icons.get(images, d.glyph, d.class.color(), false);
            let s = if full && !phone { 56.0 } else { 40.0 };
            h.spawn((ImageNode::new(img), Node { width: px(s), height: px(s), flex_shrink: 0.0, ..default() }));
            h.spawn(Node { flex_direction: FlexDirection::Column, min_width: px(0), ..default() }).with_children(|t| {
                t.spawn(text(ga, d.name, FontKind::Title, if full && !phone { 24.0 } else { 20.0 }, if sel { GOLD_HI } else { GOLD }));
                t.spawn(text(ga, d.role, FontKind::Bold, 14.0, PARCH_DIM));
            });
            if mine {
                h.spawn(Node { flex_grow: 1.0, ..default() });
                h.spawn((Node { padding: UiRect::axes(px(10), px(4)), border_radius: BorderRadius::all(px(10)), ..default() }, BackgroundColor(GREEN.with_alpha(0.25))))
                    .with_children(|b| {
                        b.spawn(text(ga, if spec.is_ascent() { "Euer Aufstieg" } else { "Euer Weg" }, FontKind::Bold, 13.0, GREEN));
                    });
            }
        });
        k.spawn(text(ga, if full { d.fantasy } else { d.blurb }, FontKind::Body, if full && !phone { 15.0 } else if phone { 12.5 } else { 13.5 }, PARCH));
        if full {
            k.spawn((Node { height: px(1), flex_shrink: 0.0, margin: UiRect::vertical(px(2)), ..default() }, BackgroundColor(GOLD.with_alpha(0.25))));
        }
        for ab in d.skills {
            let ad = def(ab);
            k.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(8), align_items: if full { AlignItems::FlexStart } else { AlignItems::Center }, flex_shrink: 0.0, ..default() }).with_children(|r| {
                let known = c.knows(ab);
                let s = if full && !phone { 40.0 } else { 30.0 };
                r.spawn((ImageNode::new(icons.ability(images, ad, !known && !full)), Node { width: px(s), height: px(s), flex_shrink: 0.0, ..default() }));
                r.spawn(Node { flex_direction: FlexDirection::Column, min_width: px(0), flex_grow: 1.0, ..default() }).with_children(|t| {
                    t.spawn(text(ga, ad.name, FontKind::Bold, if full && !phone { 15.5 } else { 14.0 }, ad.school.color()));
                    if full {
                        t.spawn(text(ga, skill_text(ab, stats, c.class), FontKind::Ui, if phone { 11.5 } else { 13.0 }, PARCH_DIM));
                    }
                });
            });
        }
        // (and what its tree is about: its theme and its one passive talent)
        if full && !phone {
            k.spawn((Node { height: px(1), flex_shrink: 0.0, margin: UiRect::vertical(px(2)), ..default() }, BackgroundColor(GOLD.with_alpha(0.25))));
            k.spawn(text(ga, format!("Talentbaum: {}", d.blurb), FontKind::Bold, 13.5, GOLD));
            let tree: Vec<&crate::data::talents::TalentDef> = if spec.is_ascent() { ascents::asc_talents(spec).collect() } else { specs::spec_talents(spec).collect() };
            if let Some(t) = tree.into_iter().find(|t| matches!(t.effect, crate::data::talents::TalentEffect::Flag(_))) {
                k.spawn(text(ga, format!("{}: {}", t.name, t.desc), FontKind::Ui, if phone { 12.0 } else { 13.0 }, PARCH_DIM));
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    mut screen: ResMut<SpecScreen>,
    character: Res<Character>,
    ga: Res<GameAssets>,
    mut icons: ResMut<Icons>,
    mut images: ResMut<Assets<Image>>,
    roots: Query<Entity, With<SpecRoot>>,
    controls: Res<Controls>,
    player: Query<&Stats, With<Player>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    settings: Res<crate::settings::Settings>,
) {
    if !screen.dirty && !character.is_changed() {
        return;
    }
    screen.dirty = false;
    for r in &roots {
        commands.entity(r).try_despawn();
    }
    let Ok(window) = windows.single() else { return };
    let c = &*character;
    let ways = screen.ways(c);
    let asc = screen.ascent;
    let (unlock, cost) = if asc { (ascents::UNLOCK_LEVEL, ascents::RESPEC_COST) } else { (UNLOCK_LEVEL, RESPEC_COST) };
    let taken = if asc { c.ascent } else { c.spec };
    // (each way's numbers as they would be in it: from the hero with that way taken and its talents as they would be,
    // not from the live ones, which hold the way now followed and are not reckoned anew while this screen is open)
    let _ = &player;
    let card_stats: Vec<Stats> = ways
        .iter()
        .map(|w| {
            let mut cc = c.clone();
            if asc {
                cc.choose_ascent(*w);
            } else {
                cc.choose_spec(*w);
            }
            crate::player::compute_stats(&cc, &crate::combat::Auras::default()).0
        })
        .collect();
    let device = controls.device;
    let touch = device == crate::input::Device::Touch || crate::platform::is_phone();
    // (laid out like the menu: small on the phone and shown enlarged)
    let phone = crate::platform::is_phone();
    let h = ((if phone { 500.0 } else { 680.0 }) / settings.ui_scale.clamp(0.75, 1.5)).clamp(440.0, 820.0);
    let aspect = (window.width() / window.height().max(1.0)).clamp(1.25, 2.4);
    let w = (h * aspect - 16.0).clamp(h * 1.3, 1240.0).min(1100.0);
    let sel = ways[screen.sel.min(ways.len() - 1)];
    let change = taken.is_some_and(|s| s != sel);
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgba(0.016, 0.013, 0.011, 0.72)),
            GlobalZIndex(52),
            SpecRoot,
            DespawnOnExit(PlayState::Specs),
        ))
        .with_children(|bg| {
            bg.spawn((
                theme::FitPanel,
                theme::GrowPanel,
                Node {
                    width: px(w),
                    height: px(h),
                    padding: UiRect::all(px(16)),
                    border: UiRect::all(px(1.5)),
                    border_radius: BorderRadius::all(px(16)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(10),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.08, 0.066, 0.056, 0.97)),
                BorderColor::all(GOLD.with_alpha(0.75)),
                BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.6), px(0), px(6), px(0), px(18)),
            ))
            .with_children(|p| {
                p.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(14), flex_shrink: 0.0, ..default() }).with_children(|t| {
                    t.spawn(text(&ga, if asc { "Pfade des Aufstiegs" } else { "Wege der Meisterschaft" }, FontKind::Title, 28.0, GOLD_HI));
                    let sub = if asc {
                        format!("{} · ein zweiter Weg, zu „{}“ hinzu", c.class.name(), c.spec.map(|s| s.name()).unwrap_or("Eurem ersten"))
                    } else {
                        format!("{} · wählt einen der drei Wege", c.class.name())
                    };
                    t.spawn(text(&ga, sub, FontKind::Ui, 16.0, PARCH_DIM));
                    t.spawn(Node { flex_grow: 1.0, ..default() });
                    t.spawn((Node { padding: UiRect::axes(px(12), px(5)), border_radius: BorderRadius::all(px(14)), ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.3))))
                        .with_children(|m| super::menu::coins(m, &ga, c.gold, 17.0));
                    if touch {
                        t.spawn((
                            Node { width: px(44), height: px(44), border_radius: BorderRadius::MAX, border: UiRect::all(px(1.5)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                            BackgroundColor(Color::srgba(0.16, 0.08, 0.12, 0.95)),
                            BorderColor::all(GOLD.with_alpha(0.7)),
                            crate::touch::Tappable::Press(Btn::B),
                        ))
                        .with_children(|b| super::menu::cross(b, 20.0, PARCH));
                    }
                });
                // the three ways
                p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(if phone { 8 } else { 12 }), flex_grow: 1.0, min_height: px(0), ..default() }).with_children(|row| {
                    for (i, w) in ways.into_iter().enumerate() {
                        spec_card(row, &ga, &mut icons, &mut images, c, card_stats.get(i), w, i == screen.sel, !phone || i == screen.sel, Some(i));
                    }
                });
                // what the choice means, and the buttons
                let (spent, earned) = if asc { (c.ascent_points_spent(), c.ascent_points()) } else { (c.spec_points_spent(), c.spec_points()) };
                let note = if c.level < unlock {
                    if asc { format!("Ab Stufe {unlock} könnt Ihr einen Pfad des Aufstiegs wählen.") } else { format!("Ab Stufe {unlock} könnt Ihr einen Weg wählen.") }
                } else if screen.confirm {
                    let old = taken.map(|o| o.name()).unwrap_or_default();
                    format!(
                        "Wirklich zum Weg „{}“ wechseln? Kosten: {}. Die {} verteilten Punkte und die drei Fertigkeiten von „{old}“ ruhen, bis Ihr zurückwechselt; dann ist alles wieder so verteilt.",
                        sel.name(),
                        crate::util::money_str(cost),
                        spent
                    )
                } else if taken == Some(sel) {
                    format!("Ihr folgt dem Weg „{}“. Punkte: {} von {} verteilt.", sel.name(), spent, earned)
                } else if change {
                    format!("Ein Wechsel kostet {}. Die Talente jedes Wegs bleiben für ihn aufbewahrt, die Klassentalente bleiben.", crate::util::money_str(cost))
                } else if asc {
                    "Der Aufstieg kommt zu Eurem Weg der Meisterschaft hinzu, er ersetzt ihn nicht. Die erste Wahl kostet nichts. Jede Stufe ab 40 und jede zweite Glutstufe bringen einen Aufstiegspunkt.".to_string()
                } else {
                    "Die erste Wahl kostet nichts. Jede Stufe ab 30, die ersten heroischen Siege in sechs Dungeons und die Meilensteine des Glutpfads bringen Spezialisierungspunkte.".to_string()
                };
                p.spawn(text(&ga, note, FontKind::Ui, 14.5, if screen.confirm { GOLD_HI } else { PARCH_DIM }));
                p.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(14), flex_shrink: 0.0, ..default() }).with_children(|f| {
                    let label = if taken == Some(sel) {
                        "Gewählt"
                    } else if screen.confirm {
                        "Wechsel bestätigen"
                    } else if change {
                        "Zu diesem Weg wechseln"
                    } else {
                        "Diesen Weg wählen"
                    };
                    let can = c.level >= unlock && taken != Some(sel);
                    f.spawn((
                        Node { padding: UiRect::axes(px(22), px(10)), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(22)), column_gap: px(8), align_items: AlignItems::Center, ..default() },
                        BackgroundColor(if can && screen.confirm {
                            Color::srgba(0.55, 0.12, 0.08, 0.95)
                        } else if can {
                            Color::srgba(0.42, 0.26, 0.08, 0.92)
                        } else {
                            Color::srgba(0.144, 0.118, 0.101, 0.92)
                        }),
                        BorderColor::all(if can { GOLD_HI } else { GOLD.with_alpha(0.4) }),
                        crate::touch::Tappable::Press(Btn::A),
                    ))
                    .with_children(|b| {
                        if !touch {
                            badge(b, &ga, Btn::A, device, 22.0);
                        }
                        b.spawn(text(&ga, label, FontKind::Bold, 17.0, if can { GOLD_HI } else { MUTED }));
                    });
                    f.spawn(Node { flex_grow: 1.0, ..default() });
                    hint_row(f, &ga, device, &[(Btn::Left, "Voriger Weg"), (Btn::Right, "Nächster Weg"), (Btn::B, "Zurück")]);
                });
            });
        });
}

#[allow(clippy::too_many_arguments)]
fn input(
    mut controls: ResMut<Controls>,
    mut screen: ResMut<SpecScreen>,
    mut character: ResMut<Character>,
    mut next: ResMut<NextState<PlayState>>,
    mut sfx: MessageWriter<Sfx>,
    mut toasts: MessageWriter<Toast>,
    mut save: MessageWriter<SaveNow>,
    mut taps: MessageReader<crate::touch::Tap>,
    time: Res<Time<Real>>,
) {
    screen.armed = (screen.armed - time.delta_secs()).max(0.0);
    for t in taps.read() {
        if t.scope == crate::touch::TapScope::Spec && t.index != screen.sel {
            screen.sel = t.index.min(if screen.ascent { ascents::WAYS } else { specs::WAYS } - 1);
            screen.confirm = false;
            screen.dirty = true;
            sfx.write(Sfx::ui("ui_move"));
        }
    }
    if controls.back() || controls.take(Btn::B) {
        next.set(PlayState::World);
        sfx.write(Sfx::ui("ui_close"));
        return;
    }
    // (the d-pad, or the button of the hint row tapped)
    let nav = controls.take_nav();
    let left = controls.take(Btn::Left);
    let right = controls.take(Btn::Right);
    let step = match nav {
        Some(Nav::Left) => -1,
        Some(Nav::Right) => 1,
        _ if left => -1,
        _ if right => 1,
        _ => 0,
    };
    if step != 0 {
        {
            let n = if screen.ascent { ascents::WAYS } else { specs::WAYS } as i32;
            screen.sel = (screen.sel.min(n as usize - 1) as i32 + step).rem_euclid(n) as usize;
            screen.confirm = false;
            screen.dirty = true;
            sfx.write(Sfx::ui("ui_move"));
        }
    }
    if !controls.take(Btn::A) {
        return;
    }
    let c = character.bypass_change_detection();
    let asc = screen.ascent;
    let ways = screen.ways(c);
    let way = ways[screen.sel.min(ways.len() - 1)];
    let (unlock, cost, taken) = if asc { (ascents::UNLOCK_LEVEL, ascents::RESPEC_COST, c.ascent) } else { (UNLOCK_LEVEL, RESPEC_COST, c.spec) };
    if c.level < unlock {
        toasts.write(Toast::error(&format!("Erst ab Stufe {unlock}.")));
        sfx.write(Sfx::ui("ui_error"));
        return;
    }
    if taken == Some(way) {
        return;
    }
    if taken.is_some() {
        if !screen.confirm {
            screen.confirm = true;
            screen.armed = 0.6;
            screen.dirty = true;
            sfx.write(Sfx::ui("ui_confirm"));
            return;
        }
        if screen.armed > 0.0 {
            return;
        }
        if c.gold < cost {
            toasts.write(Toast::error(&format!("Nicht genug Gold ({} nötig).", crate::util::money_str(cost))));
            sfx.write(Sfx::ui("ui_error"));
            screen.confirm = false;
            screen.dirty = true;
            return;
        }
        c.gold -= cost;
    }
    if asc {
        c.choose_ascent(way);
    } else {
        c.choose_spec(way);
    }
    screen.confirm = false;
    screen.dirty = true;
    character.set_changed();
    if asc {
        toasts.write(Toast::banner(&format!("Aufstieg: {}", way.name()), &format!("{} Punkte zu vergeben · Menü → Talente → Aufstieg", character.ascent_points_left())));
    } else {
        toasts.write(Toast::banner(&format!("Spezialisierung: {}", way.name()), &format!("{} Punkte zu vergeben · Menü → Talente → Spezialisierung", character.spec_points_left())));
    }
    sfx.write(Sfx::ui("level_up"));
    save.write(SaveNow);
}

pub struct SpecsPlugin;

impl Plugin for SpecsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpecScreen>()
            .add_systems(Update, (input, draw).chain().run_if(in_state(PlayState::Specs)))
            .add_systems(OnEnter(PlayState::Specs), |mut s: ResMut<SpecScreen>| s.dirty = true);
    }
}
