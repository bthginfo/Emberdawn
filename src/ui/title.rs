//! Boot splash, title screen with character slots, character creation and the loading screen.

use super::theme::*;
use super::*;
use crate::audio::Sfx;
use crate::data::Class;
use crate::input::{Btn, Controls, Nav};
use crate::save::{self, SlotSummary, COOP_A, COOP_B, SAVE_SLOTS};
use crate::states::AppState;
use crate::util::Rng;
use crate::world::LoadingHandles;

#[derive(Component)]
struct Ember {
    vel: Vec2,
    life: f32,
    max: f32,
}

#[derive(Component)]
struct EmberLayer;

/// Animated ember particles drifting upward behind menus.
fn spawn_ember_layer(commands: &mut Commands, z: i32, scope: AppState) {
    commands.spawn((
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), overflow: Overflow::clip(), ..default() },
        GlobalZIndex(z),
        EmberLayer,
        DespawnOnExit(scope),
    ));
}

fn update_embers(
    mut commands: Commands,
    time: Res<Time<Real>>,
    layers: Query<(Entity, &ComputedNode), With<EmberLayer>>,
    mut q: Query<(Entity, &mut Ember, &mut Node, &mut BackgroundColor)>,
    mut rng: Local<Option<Rng>>,
    ui_scale: Res<UiScale>,
) {
    let rng = rng.get_or_insert_with(|| Rng::new(5));
    let dt = time.delta_secs();
    for (layer, cn) in &layers {
        let size = cn.size() / ui_scale.0 * cn.inverse_scale_factor();
        let size = if size.x < 10.0 { Vec2::new(1280.0, 800.0) } else { size };
        if rng.chance(dt * 22.0) {
            let x = rng.range(0.0, size.x);
            let s = rng.range(2.0, 6.0);
            commands.entity(layer).with_children(|p| {
                p.spawn((
                    Node { position_type: PositionType::Absolute, left: px(x), top: px(size.y + 10.0), width: px(s), height: px(s), border_radius: BorderRadius::MAX, ..default() },
                    BackgroundColor(Color::srgba(1.0, 0.55, 0.15, 0.0)),
                    BoxShadow::new(Color::srgba(1.0, 0.45, 0.1, 0.6), px(0), px(0), px(1), px(6)),
                    Ember { vel: Vec2::new(rng.range(-12.0, 12.0), -rng.range(30.0, 80.0)), life: 0.0, max: rng.range(5.0, 11.0) },
                ));
            });
        }
    }
    for (e, mut em, mut n, mut bg) in &mut q {
        em.life += dt;
        if em.life >= em.max {
            commands.entity(e).try_despawn();
            continue;
        }
        let t = em.life / em.max;
        if let (Val::Px(l), Val::Px(tp)) = (n.left, n.top) {
            n.left = px(l + (em.vel.x + (em.life * 2.0).sin() * 10.0) * dt);
            n.top = px(tp + em.vel.y * dt);
        }
        let a = if t < 0.2 { t / 0.2 } else { 1.0 - (t - 0.2) / 0.8 };
        bg.0 = Color::srgba(1.0, 0.7 - t * 0.3, 0.25, a);
    }
}

// ---------------------------------------------------------------- boot

#[derive(Component)]
struct BootText;

fn spawn_boot(mut commands: Commands) {
    commands.spawn((Camera2d, DespawnOnExit(AppState::Boot)));
    commands
        .spawn((
            Node { width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, flex_direction: FlexDirection::Column, row_gap: px(10), ..default() },
            BackgroundColor(Color::srgb(0.048, 0.039, 0.034)),
            DespawnOnExit(AppState::Boot),
        ))
        .with_children(|p| {
            p.spawn((Text::new("EMBERDAWN"), TextFont { font_size: FontSize::Px(48.0), ..default() }, TextColor(EMBER)));
            p.spawn((Text::new("Die Welt wird erschaffen …"), TextFont { font_size: FontSize::Px(18.0), ..default() }, TextColor(PARCH_DIM), BootText));
        });
}

// ---------------------------------------------------------------- title

#[derive(Resource, Default)]
struct TitleState {
    cursor: usize,
    slots: Vec<Option<SlotSummary>>,
    /// the games for two (tablet, TV, desktop): shown instead of the heroes alone while `coop` is chosen
    coop: bool,
    coop_slots: Vec<Option<(SlotSummary, SlotSummary)>>,
    /// the slot whose hero is asked to be deleted (a dialog is open), and the dialog's chosen button (0: cancel,
    /// 1: delete)
    confirm_delete: Option<usize>,
    del_choice: usize,
    dirty: bool,
}

#[derive(Component)]
struct TitleRoot;

/// Games for two at one screen: on the tablet, the TV and the desktop (a phone is too small to share).
fn two_possible() -> bool {
    !crate::platform::is_phone()
}

/// Which of the shown slots hold a game (the heroes alone, or the games for two).
fn shown_slots(ts: &TitleState) -> Vec<bool> {
    if ts.coop {
        ts.coop_slots.iter().map(|s| s.is_some()).collect()
    } else {
        ts.slots.iter().map(|s| s.is_some()).collect()
    }
}

fn enter_title(mut commands: Commands, mut ts: ResMut<TitleState>, mut coop: ResMut<crate::coop::Coop>) {
    ts.slots = save::list_slots();
    // (read on every device: cheap, and ready whichever way is chosen)
    ts.coop_slots = save::list_coop_slots();
    ts.coop &= two_possible();
    ts.cursor = shown_slots(&ts).iter().position(|s| *s).unwrap_or(0);
    ts.dirty = true;
    // (the second player's hero belongs to the game for two just left; and on the title any controller may choose)
    commands.remove_resource::<save::Partner>();
    *coop = crate::coop::Coop::default();
    // (the menus are drawn by the camera of the painted view behind them: see world::vista)
    spawn_ember_layer(&mut commands, 1, AppState::Title);
}

#[allow(clippy::too_many_arguments)]
fn title_input(
    mut controls: ResMut<Controls>,
    mut ts: ResMut<TitleState>,
    mut next: ResMut<NextState<AppState>>,
    mut commands: Commands,
    mut sfx: MessageWriter<Sfx>,
    mut create: ResMut<CreateState>,
    time: Res<Time<Real>>,
    mut exit: MessageWriter<AppExit>,
) {
    let _ = &time;
    // the dialog asking whether a hero is to be deleted: ← → choose, A takes the chosen button, X deletes, B cancels
    if let Some(i) = ts.confirm_delete {
        if let Some(Nav::Left | Nav::Right) = controls.take_nav() {
            ts.del_choice ^= 1;
            ts.dirty = true;
            sfx.write(Sfx::ui("ui_move"));
        }
        let mut go = None;
        if controls.take(Btn::X) {
            go = Some(true);
        } else if controls.take(Btn::B) || controls.system_back {
            controls.system_back = false;
            go = Some(false);
        } else if controls.confirm() {
            go = Some(ts.del_choice == 1);
        }
        match go {
            Some(true) => {
                // (a copy of the save is kept beside it, to be brought back by hand)
                if ts.coop {
                    save::delete_coop(i);
                    ts.coop_slots = save::list_coop_slots();
                } else {
                    save::delete_character(i);
                    ts.slots = save::list_slots();
                }
                ts.confirm_delete = None;
                ts.dirty = true;
                sfx.write(Sfx::ui("ui_back"));
            }
            Some(false) => {
                ts.confirm_delete = None;
                ts.dirty = true;
                sfx.write(Sfx::ui("ui_back"));
            }
            None => {}
        }
        return;
    }
    let n = SAVE_SLOTS + if cfg!(target_os = "android") { 0 } else { 1 };
    // (alone or two together: ← → or LB RB, on the tablet, the TV and the desktop)
    let switch = match controls.take_nav() {
        Some(Nav::Left | Nav::Right) if two_possible() => true,
        Some(nav) => {
            match nav {
                Nav::Up => ts.cursor = ts.cursor.saturating_sub(1),
                Nav::Down => ts.cursor = (ts.cursor + 1).min(n - 1),
                _ => {}
            }
            ts.dirty = true;
            sfx.write(Sfx::ui("ui_move"));
            false
        }
        None => false,
    };
    if (switch || controls.take(Btn::LB) || controls.take(Btn::RB)) && two_possible() {
        ts.coop = !ts.coop;
        ts.cursor = shown_slots(&ts).iter().position(|s| *s).unwrap_or(0);
        ts.dirty = true;
        sfx.write(Sfx::ui("ui_tab"));
    }
    // (Y asks whether to delete the chosen hero, or the chosen game for two)
    if controls.take(Btn::Y) && ts.cursor < SAVE_SLOTS && shown_slots(&ts).get(ts.cursor).copied().unwrap_or(false) {
        ts.confirm_delete = Some(ts.cursor);
        ts.del_choice = 0;
        ts.dirty = true;
        sfx.write(Sfx::ui("ui_open"));
    }
    if controls.confirm() {
        sfx.write(Sfx::ui("ui_confirm"));
        if ts.cursor >= SAVE_SLOTS {
            exit.write(AppExit::Success);
            return;
        }
        if ts.coop {
            match save::load_coop(ts.cursor) {
                Some((a, b)) => {
                    commands.insert_resource(a);
                    commands.insert_resource(save::Partner(b));
                    next.set(AppState::Loading);
                }
                None => {
                    // (the first player makes their hero, then the second theirs)
                    *create = CreateState { slot: COOP_A + ts.cursor, coop: Some(ts.cursor), name: random_name(&mut Rng::default()), ..default() };
                    next.set(AppState::CharCreate);
                }
            }
            return;
        }
        match save::load_character(ts.cursor) {
            Some(c) => {
                commands.insert_resource(c);
                next.set(AppState::Loading);
            }
            None => {
                *create = CreateState { slot: ts.cursor, name: random_name(&mut Rng::default()), ..default() };
                next.set(AppState::CharCreate);
            }
        }
    }
}

fn draw_title(
    mut commands: Commands,
    mut ts: ResMut<TitleState>,
    ga: Res<GameAssets>,
    mut icons: ResMut<Icons>,
    mut images: ResMut<Assets<Image>>,
    roots: Query<Entity, With<TitleRoot>>,
    controls: Res<Controls>,
) {
    if !ts.dirty {
        return;
    }
    ts.dirty = false;
    for r in &roots {
        commands.entity(r).try_despawn();
    }
    let device = controls.device;
    commands
        .spawn((
            Node { width: percent(100), height: percent(100), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, row_gap: px(if crate::platform::is_phone() { 12 } else { 18 }), ..default() },
            BackgroundGradient(vec![
                Gradient::Linear(LinearGradient::to_bottom(vec![
                    ColorStop::auto(Color::srgba(0.064, 0.052, 0.045, 0.18)),
                    ColorStop::auto(Color::srgba(0.096, 0.079, 0.067, 0.3)),
                    ColorStop::auto(Color::srgba(0.08, 0.066, 0.056, 0.78)),
                ])),
                Gradient::Radial(RadialGradient::new(UiPosition::CENTER, RadialGradientShape::FarthestCorner, vec![
                    ColorStop::auto(Color::srgba(0.064, 0.052, 0.045, 0.35)),
                    ColorStop::auto(Color::srgba(0.064, 0.052, 0.045, 0.0)),
                ])),
            ]),
            GlobalZIndex(0),
            TitleRoot,
            DespawnOnExit(AppState::Title),
        ))
        .with_children(|p| {
            let phone = crate::platform::is_phone();
            p.spawn((text(&ga, "EMBERDAWN", FontKind::Title, if phone { 74.0 } else { 92.0 }, Color::srgb(1.0, 0.66, 0.26)), TextShadow { offset: Vec2::new(0.0, 4.0), color: Color::srgba(0.25, 0.06, 0.0, 0.9) }));
            p.spawn((text(&ga, "Die Aschentiefen", FontKind::Body, 26.0, PARCH), TextShadow { offset: Vec2::new(0.0, 2.0), color: Color::srgba(0.04, 0.033, 0.028, 0.8) }));
            p.spawn(Node { height: px(if phone { 4 } else { 20 }), ..default() });
            // (alone or two together at one screen: two tabs above the slots)
            if two_possible() {
                p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(10), align_items: AlignItems::Center, ..default() }).with_children(|t| {
                    let touch = device == crate::input::Device::Touch;
                    if !touch {
                        badge(t, &ga, Btn::LB, device, 22.0);
                    }
                    for (k, label) in [(false, "Allein"), (true, "Zu zweit")] {
                        let on = ts.coop == k;
                        t.spawn((
                            Node { width: px(170), height: px(44), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(px(if on { 2.0 } else { 1.0 })), border_radius: BorderRadius::all(px(22)), ..default() },
                            BackgroundColor(if on { Color::srgba(0.32, 0.18, 0.08, 0.95) } else { Color::srgba(0.112, 0.092, 0.078, 0.85) }),
                            BorderColor::all(if on { GOLD_HI } else { GOLD.with_alpha(0.35) }),
                            crate::touch::Tappable::Choose(crate::touch::TapScope::TitleMode, k as usize),
                        ))
                        .with_children(|b| {
                            b.spawn(text(&ga, label, FontKind::Bold, 19.0, if on { GOLD_HI } else { PARCH_DIM }));
                        });
                    }
                    if !touch {
                        badge(t, &ga, Btn::RB, device, 22.0);
                    }
                });
            }
            for i in 0..SAVE_SLOTS {
                let sel = i == ts.cursor;
                p.spawn((
                    Node { width: px(560), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(16), padding: UiRect::axes(px(18), px(10)), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(40)), ..default() },
                    BackgroundColor(if sel { Color::srgba(0.3, 0.15, 0.07, 0.92) } else { INDIGO_SOFT }),
                    BorderColor::all(if sel { GOLD_HI } else { GOLD.with_alpha(0.4) }),
                    BoxShadow::new(if sel { Color::srgba(1.0, 0.5, 0.1, 0.35) } else { Color::NONE }, px(0), px(0), px(2), px(18)),
                    crate::touch::Tappable::Select(crate::touch::TapScope::Title, i),
                ))
                .with_children(|row| match (ts.coop, &ts.slots[i], ts.coop_slots.get(i).and_then(|c| c.as_ref())) {
                    (true, _, Some((a, b))) => {
                        // (both heroes of the game for two, side by side)
                        for h in [a, b] {
                            row.spawn((ImageNode::new(class_icon(&mut icons, &mut images, h.class)), Node { width: px(48), height: px(48), ..default() }));
                        }
                        row.spawn(Node { flex_direction: FlexDirection::Column, flex_shrink: 1.0, min_width: px(0), ..default() }).with_children(|t| {
                            t.spawn(text(&ga, format!("{} & {}", a.name, b.name), FontKind::Title, 21.0, GOLD_HI));
                            t.spawn(text(&ga, format!("Stufe {} {}  ·  Stufe {} {}  ·  {}", a.level, a.class.name(), b.level, b.class.name(), a.zone), FontKind::Ui, 14.0, PARCH_DIM));
                        });
                        let touch = device == crate::input::Device::Touch;
                        if touch || sel {
                            row.spawn(Node { flex_grow: 1.0, ..default() });
                            row.spawn((
                                Node { flex_direction: FlexDirection::Row, column_gap: px(6), align_items: AlignItems::Center, padding: UiRect::axes(px(14), px(10)), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(22)), flex_shrink: 0.0, ..default() },
                                BackgroundColor(Color::srgba(0.3, 0.05, 0.05, 0.7)),
                                BorderColor::all(Color::srgba(1.0, 0.45, 0.38, 0.75)),
                                crate::touch::Tappable::Choose(crate::touch::TapScope::TitleDelete, i),
                            ))
                            .with_children(|b| {
                                if !touch {
                                    badge(b, &ga, Btn::Y, device, 22.0);
                                }
                                b.spawn(text(&ga, "Löschen", FontKind::Bold, 16.0, Color::srgb(1.0, 0.74, 0.68)));
                            });
                        }
                    }
                    (true, _, None) => {
                        row.spawn((Node { width: px(56), height: px(56), border: UiRect::all(px(1.5)), border_radius: BorderRadius::MAX, justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, BorderColor::all(GOLD.with_alpha(0.5))))
                            .with_children(|b| {
                                b.spawn(text(&ga, "+", FontKind::Title, 28.0, GOLD));
                            });
                        row.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|t| {
                            t.spawn(text(&ga, "Neues Spiel zu zweit", FontKind::Title, 20.0, PARCH));
                            t.spawn(text(&ga, "Jeder erschafft seinen Helden · zwei Controller · zähere Gegner", FontKind::Ui, 14.0, PARCH_DIM));
                        });
                    }
                    (false, Some(s), _) => {
                        row.spawn((ImageNode::new(class_icon(&mut icons, &mut images, s.class)), Node { width: px(56), height: px(56), ..default() }));
                        row.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|t| {
                            t.spawn(text(&ga, s.name.clone(), FontKind::Title, 22.0, GOLD_HI));
                            t.spawn(text(&ga, format!("Stufe {} {}  ·  {}  ·  {}h {:02}m", s.level, s.class.name(), s.zone, (s.playtime / 3600.0) as u32, ((s.playtime / 60.0) as u32) % 60), FontKind::Ui, 15.0, PARCH_DIM));
                        });
                        // (a button of its own to delete this hero: on the phone always, with a controller on the chosen one)
                        let touch = device == crate::input::Device::Touch || phone;
                        if touch || sel {
                            row.spawn(Node { flex_grow: 1.0, ..default() });
                            row.spawn((
                                Node { flex_direction: FlexDirection::Row, column_gap: px(6), align_items: AlignItems::Center, padding: UiRect::axes(px(16), px(10)), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(22)), ..default() },
                                BackgroundColor(Color::srgba(0.3, 0.05, 0.05, 0.7)),
                                BorderColor::all(Color::srgba(1.0, 0.45, 0.38, 0.75)),
                                crate::touch::Tappable::Choose(crate::touch::TapScope::TitleDelete, i),
                            ))
                            .with_children(|b| {
                                if !touch {
                                    badge(b, &ga, Btn::Y, device, 22.0);
                                }
                                b.spawn(text(&ga, "Löschen", FontKind::Bold, 16.0, Color::srgb(1.0, 0.74, 0.68)));
                            });
                        }
                    }
                    (false, None, _) => {
                        row.spawn((Node { width: px(56), height: px(56), border: UiRect::all(px(1.5)), border_radius: BorderRadius::MAX, justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, BorderColor::all(GOLD.with_alpha(0.5))))
                            .with_children(|b| {
                                b.spawn(text(&ga, "+", FontKind::Title, 28.0, GOLD));
                            });
                        row.spawn(text(&ga, "Neuen Helden erschaffen", FontKind::Title, 20.0, PARCH));
                    }
                });
            }
            if !cfg!(target_os = "android") {
                let sel = ts.cursor == SAVE_SLOTS;
                p.spawn((text(&ga, "Beenden", FontKind::Title, 18.0, if sel { GOLD_HI } else { PARCH }), TextShadow { offset: Vec2::new(1.0, 1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.9) }, crate::touch::Tappable::Select(crate::touch::TapScope::Title, SAVE_SLOTS)));
            }
            p.spawn(Node { height: px(if phone { 2 } else { 14 }), ..default() });
            let hints: &[(Btn, &str)] = if two_possible() { &[(Btn::A, "Spielen"), (Btn::LB, "Allein / Zu zweit")] } else { &[(Btn::A, "Spielen")] };
            p.spawn(Node::default()).with_children(|h| hint_row(h, &ga, device, hints));
            let shadow = TextShadow { offset: Vec2::new(1.0, 1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.9) };
            let footer = if phone {
                concat!("v", env!("CARGO_PKG_VERSION"), " · Ein Offline-Abenteuer · Touch-Steuerung, Controller optional")
            } else if crate::platform::is_tv() {
                concat!("v", env!("CARGO_PKG_VERSION"), " · Ein Offline-Abenteuer · Controller · zu zweit: oben „Zu zweit“ wählen")
            } else {
                concat!("v", env!("CARGO_PKG_VERSION"), " · Ein Offline-Abenteuer · Controller empfohlen · zu zweit: oben „Zu zweit“ wählen")
            };
            p.spawn((text(&ga, footer, FontKind::Ui, 13.0, PARCH_DIM), shadow));
            p.spawn((text(&ga, "Gemalter Look nach „Small Magic“ von Patch (MIT) · Musik u. a. von Kevin MacLeod (incompetech.com), CC BY 4.0", FontKind::Ui, 11.5, PARCH_DIM), shadow));
            if let Some(crash) = crate::crashlog::last() {
                p.spawn((
                    Node { max_width: px(900), padding: UiRect::axes(px(14), px(8)), border_radius: BorderRadius::all(px(10)), flex_direction: FlexDirection::Column, ..default() },
                    BackgroundColor(Color::srgba(0.25, 0.02, 0.02, 0.85)),
                ))
                .with_children(|b| {
                    b.spawn(text(&ga, "Beim letzten Mal ist das Spiel abgestürzt. Bitte ein Bildschirmfoto davon schicken:", FontKind::Bold, 14.0, GOLD_HI));
                    b.spawn(text(&ga, crash, FontKind::Ui, 13.0, PARCH));
                });
            }
        });
    // the dialog asking whether to delete a hero: big buttons, the safe one chosen first
    let doomed: Option<(SlotSummary, Option<SlotSummary>)> = ts.confirm_delete.and_then(|i| {
        if ts.coop {
            ts.coop_slots.get(i).cloned().flatten().map(|(a, b)| (a, Some(b)))
        } else {
            ts.slots.get(i).cloned().flatten().map(|a| (a, None))
        }
    });
    if let Some((s, partner)) = doomed {
        let phone = crate::platform::is_phone();
        let touch = device == crate::input::Device::Touch || phone;
        commands
            .spawn((
                Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                BackgroundColor(Color::srgba(0.016, 0.013, 0.011, 0.72)),
                GlobalZIndex(20),
                TitleRoot,
                DespawnOnExit(AppState::Title),
            ))
            .with_children(|bg| {
                bg.spawn((
                    Node { width: px(600), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(16), padding: UiRect::all(px(28)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(22)), ..default() },
                    BackgroundColor(Color::srgba(0.08, 0.035, 0.07, 0.98)),
                    BorderColor::all(Color::srgb(0.85, 0.35, 0.28)),
                    BoxShadow::new(Color::srgba(0.9, 0.2, 0.1, 0.35), px(0), px(0), px(4), px(30)),
                ))
                .with_children(|d| {
                    d.spawn(text(&ga, if partner.is_some() { "Spiel zu zweit löschen?" } else { "Helden löschen?" }, FontKind::Title, 32.0, Color::srgb(1.0, 0.62, 0.5)));
                    for h in std::iter::once(&s).chain(partner.as_ref()) {
                        d.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(16), ..default() }).with_children(|r| {
                            r.spawn((ImageNode::new(class_icon(&mut icons, &mut images, h.class)), Node { width: px(64), height: px(64), ..default() }));
                            r.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|t| {
                                t.spawn(text(&ga, h.name.clone(), FontKind::Title, 26.0, GOLD_HI));
                                t.spawn(text(&ga, format!("Stufe {} {}  ·  {}", h.level, h.class.name(), h.zone), FontKind::Ui, 17.0, PARCH_DIM));
                            });
                        });
                    }
                    d.spawn(text(&ga, if partner.is_some() { "Beide Helden und ihr ganzer Fortschritt verschwinden aus diesem Platz." } else { "Der Held und sein ganzer Fortschritt verschwinden aus diesem Platz." }, FontKind::Body, 18.0, PARCH));
                    d.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(20), margin: UiRect::top(px(8)), ..default() }).with_children(|b| {
                        for (k, label, btn) in [(0usize, "Abbrechen", Btn::B), (1, "Löschen", Btn::X)] {
                            let sel = ts.del_choice == k;
                            let danger = k == 1;
                            b.spawn((
                                Node {
                                    width: px(240),
                                    height: px(if phone { 78.0 } else { 66.0 }),
                                    flex_direction: FlexDirection::Row,
                                    column_gap: px(10),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border: UiRect::all(px(if sel { 3.0 } else { 1.5 })),
                                    border_radius: BorderRadius::all(px(40)),
                                    ..default()
                                },
                                BackgroundColor(if danger { Color::srgba(0.6, 0.09, 0.07, 0.96) } else { Color::srgba(0.14, 0.09, 0.22, 0.96) }),
                                BorderColor::all(if sel { GOLD_HI } else if danger { Color::srgba(1.0, 0.5, 0.4, 0.8) } else { GOLD.with_alpha(0.6) }),
                                BoxShadow::new(if sel { GOLD.with_alpha(0.55) } else { Color::NONE }, px(0), px(0), px(2), px(16)),
                                crate::touch::Tappable::Choose(crate::touch::TapScope::Confirm, k),
                            ))
                            .with_children(|t| {
                                if !touch {
                                    badge(t, &ga, btn, device, 24.0);
                                }
                                t.spawn(text(&ga, label, FontKind::Bold, 22.0, if danger { Color::srgb(1.0, 0.92, 0.88) } else { PARCH }));
                            });
                        }
                    });
                    if !touch {
                        d.spawn(text(&ga, "← → wählen  ·  A bestätigen", FontKind::Ui, 15.0, MUTED));
                    }
                });
            });
    }
}

// ---------------------------------------------------------------- character creation

#[derive(Resource, Default)]
pub struct CreateState {
    pub slot: usize,
    pub class_idx: usize,
    pub name: String,
    pub dirty: bool,
    /// 0: choosing the path (the class), 1: the hero's looks
    pub step: u8,
    pub look: crate::appearance::Appearance,
    /// the builder's chosen row
    pub row: usize,
    /// the figure beside the builder is to be made anew
    pub preview_dirty: bool,
    /// a game for two (its index): the first player makes their hero, then the second
    pub coop: Option<usize>,
    /// the first player's hero, once made (the second is making theirs)
    pub first: Option<crate::save::Character>,
}

impl CreateState {
    /// Who is making their hero, for the heading: "" alone, "Spieler 1 · " or "Spieler 2 · " in a game for two.
    fn who(&self) -> &'static str {
        match (self.coop, self.first.is_some()) {
            (None, _) => "",
            (Some(_), false) => "Spieler 1 · ",
            (Some(_), true) => "Spieler 2 · ",
        }
    }
}

/// The hero as they will look, standing beside the builder (a child of the title's eye, so that it stays put).
#[derive(Component)]
struct Preview;

#[derive(Component)]
struct CreateRoot;

pub fn random_name(rng: &mut Rng) -> String {
    let a = ["Ae", "Bra", "Cal", "Da", "El", "Fen", "Gar", "Hal", "Is", "Jor", "Ka", "Lun", "Mor", "Ny", "Or", "Pe", "Ra", "Sil", "Tor", "Ul", "Va", "Wy", "Ys", "Zer"];
    let b = ["ric", "wyn", "dor", "ra", "lia", "mir", "gar", "thea", "den", "rin", "vald", "na", "son", "ris", "wen", "brand", "dra", "nor"];
    format!("{}{}", rng.pick(&a), rng.pick(&b))
}

fn enter_create(mut commands: Commands, mut cs: ResMut<CreateState>) {
    cs.dirty = true;
    cs.step = 0;
    cs.row = 0;
    cs.preview_dirty = true;
    cs.look = crate::appearance::Appearance::from_seed(crate::save::now_secs() ^ 0x5eed);
    spawn_ember_layer(&mut commands, 1, AppState::CharCreate);
}

fn create_input(mut controls: ResMut<Controls>, mut cs: ResMut<CreateState>, mut next: ResMut<NextState<AppState>>, mut commands: Commands, mut sfx: MessageWriter<Sfx>) {
    // the looks: ↑ ↓ a row, ← → its choice, X all at random, A off on the adventure, B back to the path
    if cs.step == 1 {
        let rows = crate::appearance::ROWS.len();
        if let Some(nav) = controls.take_nav() {
            match nav {
                Nav::Up => cs.row = (cs.row + rows - 1) % rows,
                Nav::Down => cs.row = (cs.row + 1) % rows,
                Nav::Left | Nav::Right => {
                    let row = cs.row;
                    let n = crate::appearance::ROWS[row].1;
                    let v = cs.look.get(row) + if nav == Nav::Right { 1 } else { n - 1 };
                    cs.look.set(row, v);
                    cs.preview_dirty = true;
                }
            }
            cs.dirty = true;
            sfx.write(Sfx::ui("ui_move"));
        }
        if controls.take(Btn::X) {
            cs.look = crate::appearance::Appearance::from_seed(crate::save::now_secs().wrapping_mul(2654435761) ^ cs.row as u64 ^ Rng::default().int(0, 1 << 30) as u64);
            cs.dirty = true;
            cs.preview_dirty = true;
            sfx.write(Sfx::ui("ui_tab"));
        }
        if controls.take(Btn::Y) {
            cs.name = random_name(&mut Rng::default());
            cs.dirty = true;
            sfx.write(Sfx::ui("ui_tab"));
        }
        if controls.back() {
            cs.step = 0;
            cs.dirty = true;
            sfx.write(Sfx::ui("ui_back"));
            return;
        }
        if controls.confirm() {
            let class = Class::ALL[cs.class_idx];
            let mut c = crate::save::Character::new(cs.slot, cs.name.clone(), class);
            c.look = Some(cs.look);
            match (cs.coop, cs.first.take()) {
                // (a game for two: the first player's hero is kept, and the second player makes theirs)
                (Some(i), None) => {
                    let other = (cs.class_idx + 1) % Class::ALL.len();
                    let mut rng = Rng::default();
                    let mut name = random_name(&mut rng);
                    while name == c.name {
                        name = random_name(&mut rng);
                    }
                    cs.first = Some(c);
                    cs.slot = COOP_B + i;
                    cs.class_idx = other;
                    cs.name = name;
                    cs.look = crate::appearance::Appearance::from_seed(crate::save::now_secs().wrapping_mul(0x9e37_79b9) ^ 0x2b2);
                    cs.step = 0;
                    cs.row = 0;
                    cs.dirty = true;
                    cs.preview_dirty = true;
                    sfx.write(Sfx::ui("ui_confirm"));
                    return;
                }
                (Some(_), Some(a)) => {
                    let _ = crate::save::save_character(&a);
                    let _ = crate::save::save_character(&c);
                    commands.insert_resource(a);
                    commands.insert_resource(crate::save::Partner(c));
                }
                (None, _) => {
                    let _ = crate::save::save_character(&c);
                    commands.insert_resource(c);
                }
            }
            next.set(AppState::Loading);
            sfx.write(Sfx::ui("quest_accept"));
        }
        return;
    }
    if let Some(nav) = controls.take_nav() {
        match nav {
            Nav::Left => cs.class_idx = (cs.class_idx + Class::ALL.len() - 1) % Class::ALL.len(),
            Nav::Right => cs.class_idx = (cs.class_idx + 1) % Class::ALL.len(),
            _ => {}
        }
        cs.dirty = true;
        cs.preview_dirty = true;
        sfx.write(Sfx::ui("ui_move"));
    }
    if controls.take(Btn::Y) {
        cs.name = random_name(&mut Rng::default());
        cs.dirty = true;
        sfx.write(Sfx::ui("ui_tab"));
    }
    if controls.back() {
        // (the second player going back: to the first player's looks, as they were left)
        if let Some(a) = cs.first.take() {
            cs.slot = a.slot;
            cs.class_idx = Class::ALL.iter().position(|k| *k == a.class).unwrap_or(0);
            cs.name = a.name.clone();
            if let Some(look) = a.look {
                cs.look = look;
            }
            cs.step = 1;
            cs.dirty = true;
            cs.preview_dirty = true;
            sfx.write(Sfx::ui("ui_back"));
            return;
        }
        next.set(AppState::Title);
        sfx.write(Sfx::ui("ui_back"));
        return;
    }
    // (on to the looks)
    if controls.confirm() {
        cs.step = 1;
        cs.dirty = true;
        cs.preview_dirty = true;
        sfx.write(Sfx::ui("ui_confirm"));
    }
}

/// The hero beside the builder: made anew when their class or looks change, turning a little to be seen round.
#[allow(clippy::too_many_arguments)]
fn update_preview(
    mut commands: Commands,
    mut cs: ResMut<CreateState>,
    cams: Query<Entity, With<crate::world::vista::VistaCam>>,
    old: Query<Entity, With<Preview>>,
    mut turning: Query<&mut Transform, With<Preview>>,
    server: Res<AssetServer>,
    pa: Option<Res<crate::models::ProcAssets>>,
    mut meshes: ResMut<Assets<Mesh>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    time: Res<Time<Real>>,
) {
    let t = time.elapsed_secs();
    for mut tf in &mut turning {
        tf.rotation = Quat::from_rotation_y((t * 0.55).sin() * 0.7);
    }
    // (only on the looks page)
    if cs.step != 1 {
        for e in &old {
            commands.entity(e).try_despawn();
        }
        cs.preview_dirty = true;
        return;
    }
    if !cs.preview_dirty {
        return;
    }
    let (Ok(cam), Some(pa)) = (cams.single(), pa) else { return };
    cs.preview_dirty = false;
    for e in &old {
        commands.entity(e).try_despawn();
    }
    let class = Class::ALL[cs.class_idx];
    let mut c = crate::save::Character::new(cs.slot, cs.name.clone(), class);
    c.look = Some(cs.look);
    // (to the right of the builder on the looks page, in the middle of the class cards' empty right side before)
    let aspect = windows.single().map(|w| w.width() / w.height().max(1.0)).unwrap_or(1.6);
    let dist = 4.4;
    let half_h = dist * (28f32).to_radians().tan();
    let x = half_h * aspect * if cs.step == 1 { 0.46 } else { 0.62 };
    let root = commands
        .spawn((
            Transform::from_xyz(x, -1.4, -dist),
            Visibility::default(),
            crate::models::AnimCtl { rate: 1.0, ..default() },
            Preview,
            DespawnOnExit(AppState::CharCreate),
        ))
        .id();
    commands.entity(cam).add_child(root);
    crate::models::spawn_visual(&mut commands, &server, root, crate::gear::hero_model(&c), c.appearance().scale(), crate::gear::hero_look(&c, &mut meshes), &pa, &mut meshes);
}

fn draw_create(
    mut commands: Commands,
    mut cs: ResMut<CreateState>,
    ga: Res<GameAssets>,
    mut icons: ResMut<Icons>,
    mut images: ResMut<Assets<Image>>,
    roots: Query<Entity, With<CreateRoot>>,
    controls: Res<Controls>,
) {
    if !cs.dirty {
        return;
    }
    cs.dirty = false;
    for r in &roots {
        commands.entity(r).try_despawn();
    }
    let device = controls.device;
    if cs.step == 1 {
        draw_looks(&mut commands, &cs, &ga, device);
        return;
    }
    commands
        .spawn((
            Node { width: percent(100), height: percent(100), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, row_gap: px(18), ..default() },
            BackgroundGradient::from(LinearGradient::to_bottom(vec![ColorStop::auto(Color::srgba(0.072, 0.059, 0.05, 0.35)), ColorStop::auto(Color::srgba(0.08, 0.066, 0.056, 0.75))])),
            CreateRoot,
            DespawnOnExit(AppState::CharCreate),
        ))
        .with_children(|p| {
            p.spawn(text(&ga, format!("{}Wählt Euren Pfad", cs.who()), FontKind::Title, 40.0, GOLD_HI));
            if cs.coop.is_some() {
                let line = match &cs.first {
                    None => "Zuerst erschafft Spieler 1 seinen Helden, danach Spieler 2. Zu zweit sind die Gegner zäher und schlagen härter zu.".to_string(),
                    Some(a) => format!("{} ist bereit. Jetzt erschafft Spieler 2 seinen Helden.", a.name),
                };
                p.spawn(text(&ga, line, FontKind::Ui, 18.0, PARCH));
            }
            // (six classes: a row of them to choose from, and what the chosen one is, below)
            p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(12), ..default() }).with_children(|row| {
                for (i, class) in Class::ALL.iter().enumerate() {
                    let sel = i == cs.class_idx;
                    row.spawn((
                        Node { width: px(156), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(6), padding: UiRect::axes(px(4), px(12)), border: UiRect::all(px(if sel { 2.5 } else { 1.0 })), border_radius: BorderRadius::all(px(14)), ..default() },
                        BackgroundColor(if sel { Color::srgba(0.18, 0.1, 0.22, 0.95) } else { INDIGO_SOFT }),
                        BorderColor::all(if sel { class.color() } else { GOLD.with_alpha(0.3) }),
                        BoxShadow::new(if sel { class.color().with_alpha(0.45) } else { Color::NONE }, px(0), px(0), px(4), px(18)),
                        UiTransform { scale: Vec2::splat(if sel { 1.06 } else { 0.96 }), ..default() },
                        crate::touch::Tappable::Select(crate::touch::TapScope::Class, i),
                    ))
                    .with_children(|card| {
                        card.spawn((ImageNode::new(class_icon(&mut icons, &mut images, *class)), Node { width: px(64), height: px(64), ..default() }));
                        card.spawn(text(&ga, class.name(), FontKind::Title, if class.name().chars().count() > 12 { 13.0 } else { 18.0 }, class.color()));
                    });
                }
            });
            let class = Class::ALL[cs.class_idx];
            p.spawn((
                Node { width: px(820), flex_direction: FlexDirection::Row, column_gap: px(20), padding: UiRect::all(px(18)), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(14)), ..default() },
                BackgroundColor(Color::srgba(0.112, 0.092, 0.078, 0.92)),
                BorderColor::all(class.color().with_alpha(0.7)),
            ))
            .with_children(|d| {
                d.spawn((ImageNode::new(class_icon(&mut icons, &mut images, class)), Node { width: px(110), height: px(110), flex_shrink: 0.0, ..default() }));
                d.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(8), flex_grow: 1.0, flex_shrink: 1.0, min_width: px(0), ..default() }).with_children(|c| {
                    c.spawn(text(&ga, class.name(), FontKind::Title, 30.0, class.color()));
                    c.spawn(text(&ga, class.tagline(), FontKind::Ui, 15.0, PARCH_DIM));
                    c.spawn(text(&ga, class.description(), FontKind::Body, 17.0, PARCH));
                    c.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(6), flex_wrap: FlexWrap::Wrap, ..default() }).with_children(|ab| {
                        for sk in crate::data::skilltree::skills(class).iter().take(12) {
                            let d = crate::data::abilities::def(sk.ab);
                            ab.spawn((ImageNode::new(icons.ability(&mut images, d, false)), Node { width: px(38), height: px(38), ..default() }));
                        }
                    });
                });
            });
            p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(14), align_items: AlignItems::Center, ..default() }).with_children(|n| {
                n.spawn(text(&ga, "Name:", FontKind::Ui, 20.0, PARCH_DIM));
                n.spawn(text(&ga, cs.name.clone(), FontKind::Title, 30.0, GOLD_HI));
            });
            p.spawn(Node::default()).with_children(|h| hint_row(h, &ga, device, &[(Btn::Left, "Klasse"), (Btn::Y, "Anderer Name"), (Btn::A, "Weiter: Aussehen"), (Btn::B, "Zurück")]));
        });
}

/// The hero builder: a row for each part of their looks, each changed with ◀ ▶; the hero beside it as they will be.
fn draw_looks(commands: &mut Commands, cs: &CreateState, ga: &GameAssets, device: crate::input::Device) {
    use crate::appearance::ROWS;
    let class = Class::ALL[cs.class_idx];
    let phone = crate::platform::is_phone();
    commands
        .spawn((
            Node { width: percent(100), height: percent(100), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(percent(if phone { 3 } else { 6 })), ..default() },
            BackgroundGradient::from(LinearGradient::to_right(vec![ColorStop::auto(Color::srgba(0.072, 0.059, 0.05, 0.7)), ColorStop::auto(Color::srgba(0.072, 0.059, 0.05, 0.1))])),
            CreateRoot,
            DespawnOnExit(AppState::CharCreate),
        ))
        .with_children(|root| {
            root.spawn((
                Node { width: px(if phone { 600.0 } else { 620.0 }), flex_direction: FlexDirection::Column, row_gap: px(if phone { 6.0 } else { 10.0 }), padding: UiRect::all(px(22)), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(18)), ..default() },
                BackgroundColor(Color::srgba(0.088, 0.072, 0.062, 0.93)),
                BorderColor::all(class.color().with_alpha(0.7)),
                BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.55), px(0), px(6), px(0), px(18)),
            ))
            .with_children(|p| {
                p.spawn(text(ga, format!("{}Euer Aussehen", cs.who()), FontKind::Title, 34.0, GOLD_HI));
                p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(10), align_items: AlignItems::Baseline, margin: UiRect::bottom(px(6)), ..default() }).with_children(|n| {
                    n.spawn(text(ga, cs.name.clone(), FontKind::Title, 24.0, PARCH));
                    n.spawn(text(ga, class.name(), FontKind::Bold, 17.0, class.color()));
                });
                for (row, (name, _)) in ROWS.iter().enumerate() {
                    let sel = row == cs.row;
                    p.spawn((
                        Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(10), padding: UiRect::axes(px(12), px(5)), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(14)), ..default() },
                        BackgroundColor(if sel { GOLD.with_alpha(0.18) } else { Color::srgba(1.0, 1.0, 1.0, 0.03) }),
                        BorderColor::all(if sel { GOLD_HI.with_alpha(0.8) } else { Color::NONE }),
                        crate::touch::Tappable::Choose(crate::touch::TapScope::Look, row * 3),
                    ))
                    .with_children(|r| {
                        r.spawn((Node { width: px(130), ..default() }, text(ga, *name, FontKind::Bold, 19.0, if sel { GOLD_HI } else { PARCH_DIM })));
                        for (k, arrow) in [(1usize, "◀"), (2, "▶")] {
                            if k == 2 {
                                // (the choice: its colour, and its name)
                                r.spawn(Node { flex_grow: 1.0, flex_direction: FlexDirection::Row, column_gap: px(10), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() }).with_children(|v| {
                                    if let Some(col) = cs.look.swatch(row) {
                                        v.spawn((Node { width: px(24), height: px(24), border_radius: BorderRadius::MAX, border: UiRect::all(px(2)), ..default() }, BackgroundColor(col), BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.6))));
                                    }
                                    v.spawn(text(ga, cs.look.label(row), FontKind::Ui, 19.0, PARCH));
                                });
                            }
                            r.spawn((
                                Node { width: px(46), height: px(42), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::all(px(12)), ..default() },
                                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.35)),
                                crate::touch::Tappable::Choose(crate::touch::TapScope::Look, row * 3 + k),
                            ))
                            .with_children(|a| {
                                a.spawn(text(ga, arrow, FontKind::Ui, 22.0, GOLD_HI));
                            });
                        }
                    });
                }
                p.spawn(Node { margin: UiRect::top(px(8)), ..default() }).with_children(|h| {
                    let go = if cs.coop.is_some() && cs.first.is_none() { "Weiter: Spieler 2" } else { "Abenteuer beginnen" };
                    hint_row(h, ga, device, &[(Btn::X, "Zufall"), (Btn::Y, "Anderer Name"), (Btn::A, go), (Btn::B, "Zurück")]);
                });
            });
        });
}

// ---------------------------------------------------------------- loading

#[derive(Component)]
struct LoadingBar;

#[derive(Resource, Default)]
struct LoadingTimer(f32);

const TIPS: &[&str] = &[
    "Rote Bodenmarkierungen kündigen mächtige Angriffe an – weicht mit LB aus!",
    "Haltet LT gedrückt, um Eure zweite Fertigkeitenleiste zu nutzen.",
    "Außerhalb des Kampfes regeneriert Ihr schnell. Atmet durch zwischen den Kämpfen.",
    "Gelbe Ausrufezeichen markieren neue Quests, gelbe Fragezeichen fertige.",
    "Grüne Pfeile in den Taschen zeigen Verbesserungen an.",
    "Talente lassen sich jederzeit kostenlos neu verteilen.",
    "Mit dem Steuerkreuz trinkt Ihr Tränke: ↑ Heilung, ↓ Erfrischung.",
    "Ab Stufe 10 wartet in Rußwacht ein Glutross auf Euch.",
];

fn enter_loading(mut commands: Commands, ga: Res<GameAssets>, mut timer: ResMut<LoadingTimer>) {
    timer.0 = 0.0;
    let tip = TIPS[(crate::save::now_secs() % TIPS.len() as u64) as usize];
    commands.spawn((Camera2d, Camera { order: 10, ..default() }, DespawnOnExit(AppState::Loading)));
    commands
        .spawn((
            Node { width: percent(100), height: percent(100), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, row_gap: px(16), ..default() },
            BackgroundColor(Color::srgb(0.048, 0.039, 0.034)),
            GlobalZIndex(200),
            DespawnOnExit(AppState::Loading),
        ))
        .with_children(|p| {
            p.spawn(text(&ga, "EMBERDAWN", FontKind::Title, 56.0, EMBER));
            p.spawn(text(&ga, "Ascharon erwacht …", FontKind::Body, 22.0, PARCH));
            p.spawn((Node { width: px(420), height: px(10), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(5)), overflow: Overflow::clip(), ..default() }, BorderColor::all(GOLD), BackgroundColor(INDIGO)))
                .with_children(|b| {
                    b.spawn((Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(EMBER), LoadingBar));
                });
            p.spawn(text(&ga, tip, FontKind::Body, 18.0, PARCH_DIM));
        });
}

fn loading_progress(
    handles: Option<Res<LoadingHandles>>,
    server: Res<AssetServer>,
    mut bar: Query<&mut Node, With<LoadingBar>>,
    mut next: ResMut<NextState<AppState>>,
    time: Res<Time<Real>>,
    mut timer: ResMut<LoadingTimer>,
) {
    timer.0 += time.delta_secs();
    let Some(h) = handles else { return };
    let total = h.0.len().max(1);
    let done = h.0.iter().filter(|x| server.is_loaded_with_dependencies(x.id())).count();
    let frac = done as f32 / total as f32;
    for mut n in &mut bar {
        n.width = percent(frac * 100.0);
    }
    if (done == total && timer.0 > 0.8) || timer.0 > 30.0 {
        next.set(AppState::Playing);
    }
}

pub struct TitlePlugin;

/// Taps on the title: a slot is selected, and tapped again played (or a hero made in it).
fn title_taps(mut taps: MessageReader<crate::touch::Tap>, mut ts: ResMut<TitleState>, mut controls: ResMut<Controls>) {
    use crate::touch::TapScope;
    for t in taps.read() {
        match t.scope {
            // (while the dialog is open only its buttons count)
            TapScope::Confirm if ts.confirm_delete.is_some() => {
                ts.del_choice = t.index.min(1);
                controls.force(Btn::A);
            }
            TapScope::TitleDelete if ts.confirm_delete.is_none() => {
                ts.cursor = t.index;
                ts.confirm_delete = Some(t.index);
                ts.del_choice = 0;
                ts.dirty = true;
            }
            TapScope::TitleMode if ts.confirm_delete.is_none() => {
                let coop = t.index == 1;
                if ts.coop != coop {
                    ts.coop = coop;
                    ts.cursor = shown_slots(&ts).iter().position(|s| *s).unwrap_or(0);
                    ts.dirty = true;
                }
            }
            TapScope::Title if ts.confirm_delete.is_none() => {
                if ts.cursor == t.index {
                    controls.force(Btn::A);
                } else {
                    ts.cursor = t.index;
                    ts.dirty = true;
                }
            }
            _ => {}
        }
    }
}

/// Taps on character creation: a class card selects the class; on the looks page a row is chosen, and its ◀ ▶
/// change it.
fn create_taps(mut taps: MessageReader<crate::touch::Tap>, mut cs: ResMut<CreateState>) {
    for t in taps.read() {
        if t.scope == crate::touch::TapScope::Class && cs.class_idx != t.index {
            cs.class_idx = t.index;
            cs.dirty = true;
            cs.preview_dirty = true;
        }
        if t.scope == crate::touch::TapScope::Look && cs.step == 1 {
            let (row, k) = (t.index / 3, t.index % 3);
            if row >= crate::appearance::ROWS.len() {
                continue;
            }
            cs.row = row;
            if k > 0 {
                let n = crate::appearance::ROWS[row].1;
                let v = cs.look.get(row) + if k == 2 { 1 } else { n - 1 };
                cs.look.set(row, v);
                cs.preview_dirty = true;
            }
            cs.dirty = true;
        }
    }
}

impl Plugin for TitlePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TitleState>()
            .init_resource::<CreateState>()
            .init_resource::<LoadingTimer>()
            .add_systems(OnEnter(AppState::Boot), spawn_boot)
            .add_systems(OnEnter(AppState::Title), enter_title)
            .add_systems(Update, (title_taps, title_input, draw_title).chain().run_if(in_state(AppState::Title)))
            .add_systems(OnEnter(AppState::CharCreate), enter_create)
            .add_systems(Update, (create_taps, create_input, draw_create, update_preview).chain().run_if(in_state(AppState::CharCreate)))
            .add_systems(OnEnter(AppState::Loading), enter_loading)
            .add_systems(Update, loading_progress.run_if(in_state(AppState::Loading)))
            .add_systems(Update, update_embers);
    }
}
