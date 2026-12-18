//! The second player's half of the screen in a game for two: their frame (name, level, health, resource), their foe,
//! their cast, their action bar with its cooldowns and buttons, their experience, what they found, their level's
//! banner, the count until they rise, and the hint to switch a controller on. Large enough to read from a sofa.

use super::{P2Note, PartnerState};
use crate::assets::GameAssets;
use crate::combat::abilities::{cost_of, current_bar, effective_cooldown, Caster};
use crate::combat::{Auras, Faction, Player, PlayerTwo, Target, Unit};
use crate::data::abilities::{def, Ab, TargetMode, BAR_SETS, BAR_SLOTS, MELEE_RANGE};
use crate::data::quests::{xp_to_next, MAX_LEVEL};
use crate::icons::Icons;
use crate::input::{Btn, Device, PartnerControls};
use crate::save::Partner;
use crate::states::{AppState, PlayState};
use crate::ui::theme::*;
use crate::util::flat;
use bevy::prelude::*;
use std::collections::VecDeque;

/// A button's place on the second player's bar.
const SLOT: f32 = 54.0;
/// How many lines of what they found are shown at once.
const NOTES: usize = 5;

/// The texts of the second player's half.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum P2Text {
    Name,
    Level,
    Hp,
    Res,
    TargetName,
    TargetHp,
    Cast,
    Xp,
    Note(usize),
    BannerTitle,
    BannerSub,
    Death,
    DeathSub,
    Cd(usize),
}

/// The boxes and bars of the second player's half.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum P2Node {
    Root,
    HpFill,
    ResFill,
    Target,
    TargetFill,
    CastBar,
    CastFill,
    XpFill,
    Banner,
    Death,
    Hint,
    Sweep(usize),
}

#[derive(Component)]
struct P2Icon(usize);
#[derive(Component)]
struct P2Cluster(usize);

fn shadow() -> TextShadow {
    TextShadow { offset: Vec2::new(1.5, 1.5), color: Color::srgba(0.0, 0.0, 0.0, 0.9) }
}

/// A bar with its fill and a text over it.
fn bar(p: &mut ChildSpawnerCommands, ga: &GameAssets, w: f32, h: f32, fill: Color, fill_marker: P2Node, text_marker: Option<(P2Text, f32)>) {
    p.spawn((
        Node { width: px(w), height: px(h), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(h * 0.4)), overflow: Overflow::clip(), ..default() },
        BackgroundColor(Color::srgba(0.06, 0.03, 0.06, 0.92)),
        BorderColor::all(GOLD.with_alpha(0.7)),
    ))
    .with_children(|b| {
        b.spawn((Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() }, BackgroundColor(fill), fill_marker));
        if let Some((t, size)) = text_marker {
            b.spawn(Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() })
                .with_children(|c| {
                    c.spawn((text(ga, "", FontKind::Bold, size, PARCH), shadow(), t));
                });
        }
    });
}

fn spawn_partner_hud(mut commands: Commands, ga: Res<GameAssets>, partner: Option<Res<Partner>>, mut icons: ResMut<Icons>, mut images: ResMut<Assets<Image>>) {
    let Some(partner) = partner else { return };
    let class = partner.0.class;
    let device = Device::Gamepad;
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, left: percent(50), width: percent(50), height: percent(100), ..default() },
            Pickable::IGNORE,
            P2Node::Root,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|root| {
            // the seam between the halves
            root.spawn((Node { position_type: PositionType::Absolute, left: px(-2), width: px(4), height: percent(100), ..default() }, BackgroundColor(Color::srgba(0.064, 0.052, 0.045, 0.95))));
            // ------------------------------------------------ their frame
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(14),
                    top: px(10),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(10),
                    padding: UiRect::axes(px(10), px(8)),
                    border: UiRect::all(px(1.5)),
                    border_radius: BorderRadius::all(px(12)),
                    ..default()
                },
                BackgroundColor(INDIGO.with_alpha(0.78)),
                BorderColor::all(GOLD.with_alpha(0.7)),
            ))
            .with_children(|f| {
                f.spawn((ImageNode::new(crate::ui::class_icon(&mut icons, &mut images, class)), Node { width: px(58), height: px(58), flex_shrink: 0.0, ..default() }));
                f.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4), ..default() }).with_children(|col| {
                    col.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(8), ..default() }).with_children(|r| {
                        r.spawn((Node { padding: UiRect::axes(px(7), px(1)), border_radius: BorderRadius::all(px(8)), ..default() }, BackgroundColor(GOLD.with_alpha(0.3))))
                            .with_children(|p| {
                                p.spawn(text(&ga, "Spieler 2", FontKind::Bold, 13.0, GOLD_HI));
                            });
                        r.spawn((text(&ga, "", FontKind::Title, 19.0, GOLD_HI), shadow(), P2Text::Name));
                        r.spawn((text(&ga, "", FontKind::Ui, 14.0, PARCH_DIM), P2Text::Level));
                    });
                    bar(col, &ga, 250.0, 19.0, HP_FILL, P2Node::HpFill, Some((P2Text::Hp, 13.0)));
                    bar(col, &ga, 250.0, 13.0, class.resource().color(), P2Node::ResFill, Some((P2Text::Res, 11.0)));
                });
            });
            // ------------------------------------------------ their foe
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(14),
                    top: px(104),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    padding: UiRect::axes(px(10), px(6)),
                    border_radius: BorderRadius::all(px(10)),
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(INDIGO.with_alpha(0.72)),
                P2Node::Target,
            ))
            .with_children(|t| {
                t.spawn((text(&ga, "", FontKind::Bold, 16.0, PARCH), shadow(), P2Text::TargetName));
                bar(t, &ga, 230.0, 15.0, Color::srgb(0.75, 0.2, 0.15), P2Node::TargetFill, Some((P2Text::TargetHp, 11.5)));
            });
            // ------------------------------------------------ what they found, what went wrong
            // (below the height of their frame: at the top they ran over its name and bars in a half 640 wide)
            root.spawn(Node { position_type: PositionType::Absolute, right: px(14), top: px(104), flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(3), max_width: px(300), ..default() })
                .with_children(|n| {
                    for i in 0..NOTES {
                        n.spawn((text(&ga, "", FontKind::Bold, 15.0, PARCH), shadow(), P2Text::Note(i)));
                    }
                });
            // ------------------------------------------------ a level reached
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: px(160),
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(4),
                    display: Display::None,
                    ..default()
                },
                P2Node::Banner,
            ))
            .with_children(|b| {
                b.spawn((text(&ga, "", FontKind::Title, 32.0, GOLD_HI), shadow(), P2Text::BannerTitle));
                b.spawn((text(&ga, "", FontKind::Bold, 16.0, PARCH), shadow(), P2Text::BannerSub));
            });
            // ------------------------------------------------ fallen: the count until they rise
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: percent(34),
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(6),
                    display: Display::None,
                    ..default()
                },
                P2Node::Death,
            ))
            .with_children(|d| {
                d.spawn((text(&ga, "Ihr seid gefallen", FontKind::Title, 36.0, Color::srgb(0.95, 0.4, 0.35)), shadow(), P2Text::Death));
                d.spawn((text(&ga, "", FontKind::Bold, 20.0, PARCH), shadow(), P2Text::DeathSub));
            });
            // ------------------------------------------------ no controller: the hint
            // (above the cast bar, which stands over the action bar)
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(276),
                    width: percent(100),
                    justify_content: JustifyContent::Center,
                    display: Display::None,
                    ..default()
                },
                P2Node::Hint,
            ))
            .with_children(|h| {
                h.spawn((Node { padding: UiRect::axes(px(14), px(7)), border_radius: BorderRadius::all(px(14)), border: UiRect::all(px(1.5)), max_width: px(520), ..default() }, BackgroundColor(INDIGO.with_alpha(0.85)), BorderColor::all(GOLD.with_alpha(0.8))))
                    .with_children(|b| {
                        b.spawn(text(&ga, "Kein zweiter Controller: Spieler 2 folgt Spieler 1 und kämpft mit. Schaltet einen Controller ein, um selbst zu spielen.", FontKind::Bold, 15.0, PARCH));
                    });
            });
            // ------------------------------------------------ cast bar, action bar, experience
            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: px(14),
                width: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(8),
                ..default()
            })
            .with_children(|bottom| {
                bottom.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(2), display: Display::None, ..default() }, P2Node::CastBar)).with_children(|c| {
                    c.spawn((
                        Node { width: px(300), height: px(14), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(6)), overflow: Overflow::clip(), ..default() },
                        BackgroundColor(Color::srgba(0.096, 0.079, 0.067, 0.92)),
                        BorderColor::all(GOLD),
                    ))
                    .with_children(|b| {
                        b.spawn((Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(Color::srgb(1.0, 0.75, 0.3)), P2Node::CastFill));
                    });
                    c.spawn((text(&ga, "", FontKind::Bold, 15.0, PARCH), shadow(), P2Text::Cast));
                });
                bottom.spawn((text(&ga, "Leiste 1/3", FontKind::Bold, 14.0, GOLD_HI), shadow(), P2BarSet, Node { display: Display::None, align_self: AlignSelf::FlexEnd, margin: UiRect::right(px(40)), ..default() }));
                // (Emberdawn: as the first player's, in the corner at the bottom right of the half)
                bottom.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(24), align_items: AlignItems::End, align_self: AlignSelf::FlexEnd, margin: UiRect::right(px(28)), ..default() }).with_children(|row| {
                    for cluster in [2usize, 1, 0] {
                        row.spawn((Node { width: px(SLOT * 3.0 + 12.0), height: px(SLOT * 3.0 + 4.0), display: if cluster == 0 { Display::Flex } else { Display::None }, ..default() }, P2Cluster(cluster), UiTransform::default())).with_children(|c| {
                            c.spawn(Node { position_type: PositionType::Absolute, left: px(SLOT + 6.0), top: px(SLOT + 2.0), width: px(SLOT), height: px(SLOT), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() })
                                .with_children(|m| {
                                    if cluster == 1 {
                                        badge(m, &ga, Btn::LT, device, 22.0);
                                    } else if cluster == 2 {
                                        badge(m, &ga, Btn::RB, device, 22.0);
                                    }
                                });
                            let order = [(Btn::RT, 1.0, 2.0), (Btn::X, 0.0, 1.0), (Btn::Y, 1.0, 0.0), (Btn::B, 2.0, 1.0)];
                            for (i, (b, gx, gy)) in order.iter().enumerate() {
                                let slot = cluster * 4 + i;
                                c.spawn((Node { position_type: PositionType::Absolute, left: px(gx * (SLOT + 6.0)), top: px(gy * (SLOT + 1.0)), width: px(SLOT), height: px(SLOT), ..default() }, P2Slot(slot), Visibility::Hidden)).with_children(|s| {
                                    s.spawn((ImageNode::default(), Node { width: percent(100), height: percent(100), ..default() }, P2Icon(slot)));
                                    s.spawn((
                                        Node { position_type: PositionType::Absolute, left: px(4), right: px(4), top: px(4), height: percent(0), border_radius: BorderRadius::all(px(22)), ..default() },
                                        BackgroundColor(Color::srgba(0.04, 0.033, 0.028, 0.72)),
                                        P2Node::Sweep(slot),
                                    ));
                                    s.spawn(Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() })
                                        .with_children(|t| {
                                            t.spawn((text(&ga, "", FontKind::Bold, 19.0, PARCH), shadow(), P2Text::Cd(slot)));
                                        });
                                    s.spawn(Node { position_type: PositionType::Absolute, left: px(-3), bottom: px(-3), ..default() }).with_children(|b2| {
                                        badge(b2, &ga, *b, device, 21.0);
                                    });
                                });
                            }
                        });
                    }
                });
                bottom.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(2), ..default() }).with_children(|x| {
                    x.spawn((
                        Node { width: px(420), height: px(8), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(4)), overflow: Overflow::clip(), ..default() },
                        BackgroundColor(Color::srgba(0.08, 0.066, 0.056, 0.85)),
                        BorderColor::all(GOLD.with_alpha(0.5)),
                    ))
                    .with_children(|b| {
                        b.spawn((Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(Color::srgb(0.62, 0.4, 0.95)), P2Node::XpFill));
                    });
                    x.spawn((text(&ga, "", FontKind::Ui, 13.0, PARCH), shadow(), P2Text::Xp));
                });
            });
        });
}

fn set_text(t: &mut Text, s: String) {
    if t.0 != s {
        t.0 = s;
    }
}

fn show(n: &mut Node, on: bool) {
    let want = if on { Display::Flex } else { Display::None };
    if n.display != want {
        n.display = want;
    }
}

/// The lines of what the second player found, each for a few seconds, the newest at the bottom.
#[derive(Resource, Default)]
struct Feed(VecDeque<(String, Color, f32)>);

fn read_notes(mut feed: ResMut<Feed>, mut notes: MessageReader<P2Note>, time: Res<Time<Real>>, state: Option<Res<super::PartnerState>>, mut sfx: MessageWriter<crate::audio::Sfx>) {
    // (Emberdawn 3.0: a hero left to itself tries what it can; its refusals are no one's business)
    let ai = state.is_some_and(|s| s.ai);
    let dt = time.delta_secs();
    for n in feed.0.iter_mut() {
        n.2 -= dt;
    }
    feed.0.retain(|n| n.2 > 0.0);
    for n in notes.read() {
        if ai && n.refusal {
            continue;
        }
        if n.refusal {
            sfx.write(crate::audio::Sfx::ui("ui_error"));
        }
        feed.0.push_back((n.text.clone(), n.color, 4.5));
        while feed.0.len() > NOTES {
            feed.0.pop_front();
        }
    }
}

/// The frame, the foe, the cast, experience, notes, banner and the count while fallen.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_partner_hud(
    time: Res<Time<Real>>,
    coop: Res<crate::coop::Coop>,
    partner: Option<Res<Partner>>,
    mut st: ResMut<PartnerState>,
    feed: Res<Feed>,
    state: Option<Res<State<PlayState>>>,
    hero: Query<(&Unit, &Caster, &Target), With<PlayerTwo>>,
    p1: Query<&Unit, (With<Player>, Without<PlayerTwo>)>,
    others: Query<&Unit, Without<PlayerTwo>>,
    mut nodes: Query<(&P2Node, &mut Node)>,
    mut texts: Query<(&P2Text, &mut Text, &mut TextColor)>,
) {
    let world = state.is_some_and(|s| matches!(s.get(), PlayState::World | PlayState::Dead));
    let Some(partner) = partner else {
        for (k, mut n) in &mut nodes {
            if *k == P2Node::Root {
                show(&mut n, false);
            }
        }
        return;
    };
    let c = &partner.0;
    let Ok((u, caster, target)) = hero.single() else { return };
    if let Some(b) = st.banner.as_mut() {
        b.2 -= time.delta_secs();
    }
    if st.banner.as_ref().is_some_and(|b| b.2 <= 0.0) {
        st.banner = None;
    }
    let foe = target.0.and_then(|t| others.get(t).ok());
    let p1_dead = p1.single().is_ok_and(|u| u.dead);
    let cast = caster.casting.as_ref().map(|c| {
        let f = (c.elapsed / c.cast_time.max(0.01)).clamp(0.0, 1.0);
        (if c.channel { 1.0 - f } else { f }, def(c.ab).name)
    });
    let at_max = c.level >= MAX_LEVEL;
    let xp_frac = if at_max { 1.0 } else { c.xp as f32 / xp_to_next(c.level).max(1) as f32 };
    for (k, mut n) in &mut nodes {
        match *k {
            P2Node::Root => show(&mut n, coop.duo && world),
            P2Node::HpFill => n.width = percent(u.hp_frac() * 100.0),
            P2Node::ResFill => n.width = percent(if u.max_res > 0.0 { u.res / u.max_res * 100.0 } else { 0.0 }),
            P2Node::Target => show(&mut n, foe.is_some()),
            P2Node::TargetFill => n.width = percent(foe.map_or(0.0, |f| f.hp_frac() * 100.0)),
            P2Node::CastBar => show(&mut n, cast.is_some()),
            P2Node::CastFill => n.width = percent(cast.map_or(0.0, |c| c.0 * 100.0)),
            P2Node::XpFill => n.width = percent(xp_frac * 100.0),
            P2Node::Banner => show(&mut n, st.banner.is_some()),
            P2Node::Death => show(&mut n, u.dead),
            // (Emberdawn 3.0: told for a while, then out of the way of the picture)
            P2Node::Hint => show(&mut n, st.ai && !u.dead && st.alone < 20.0),
            P2Node::Sweep(_) => {}
        }
    }
    let notes: Vec<&(String, Color, f32)> = feed.0.iter().collect();
    for (k, mut t, mut col) in &mut texts {
        match *k {
            P2Text::Name => set_text(&mut t, c.name.clone()),
            P2Text::Level => set_text(&mut t, format!("Stufe {} {}", c.level, c.class.name())),
            P2Text::Hp => set_text(&mut t, format!("{:.0} / {:.0}", u.hp.max(0.0), u.max_hp)),
            P2Text::Res => set_text(&mut t, if u.max_res > 0.0 { format!("{:.0} / {:.0}", u.res, u.max_res) } else { String::new() }),
            P2Text::TargetName => {
                if let Some(f) = foe {
                    set_text(&mut t, format!("{}  ·  Stufe {}", f.name, f.level));
                    col.0 = if f.faction == Faction::Hostile { Color::srgb(1.0, 0.62, 0.55) } else { PARCH };
                }
            }
            P2Text::TargetHp => set_text(&mut t, foe.map(|f| if f.dead { "Tot".to_string() } else { format!("{:.0} %", f.hp_frac() * 100.0) }).unwrap_or_default()),
            P2Text::Cast => set_text(&mut t, cast.map(|c| c.1.to_string()).unwrap_or_default()),
            P2Text::Xp => set_text(&mut t, if at_max { format!("Höchste Stufe  ·  {} Glutmarken", c.marks) } else { format!("EP {} / {}", c.xp, xp_to_next(c.level)) }),
            P2Text::Note(i) => {
                // (the newest at the bottom; each fades in its last second)
                let skip = NOTES - notes.len();
                match i.checked_sub(skip).and_then(|j| notes.get(j)) {
                    Some((s, colour, left)) => {
                        set_text(&mut t, s.clone());
                        col.0 = colour.with_alpha(left.clamp(0.0, 1.0));
                    }
                    None => set_text(&mut t, String::new()),
                }
            }
            P2Text::BannerTitle => set_text(&mut t, st.banner.as_ref().map(|b| b.0.clone()).unwrap_or_default()),
            P2Text::BannerSub => set_text(&mut t, st.banner.as_ref().map(|b| b.1.clone()).unwrap_or_default()),
            P2Text::Death => {}
            P2Text::DeathSub => set_text(
                &mut t,
                match st.rise {
                    _ if p1_dead => "Ihr erhebt Euch mit Spieler 1.".to_string(),
                    Some(s) => format!("Ihr erhebt Euch in {} s neben Spieler 1.", s.ceil().max(0.0) as u32),
                    None => String::new(),
                },
            ),
            P2Text::Cd(_) => {}
        }
    }
}

/// The second player's action bar: the icons of their bar (a druid's animal's in its shape), tinted when out of mana or
/// reach, the cooldowns sweeping down with the seconds left, the cluster LT holds made larger.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_partner_bar(
    partner: Option<Res<Partner>>,
    pc: Res<PartnerControls>,
    hero: Query<(&Unit, &Caster, &Target, &Transform, &Auras), With<PlayerTwo>>,
    others: Query<(&GlobalTransform, &Unit), Without<PlayerTwo>>,
    mut icons: ResMut<Icons>,
    mut images: ResMut<Assets<Image>>,
    mut cache: Local<[Option<(Ab, bool)>; BAR_SLOTS]>,
    mut slot_icons: Query<(&P2Icon, &mut ImageNode)>,
    mut nodes: Query<(&P2Node, &mut Node)>,
    mut texts: Query<(&P2Text, &mut Text)>,
    mut clusters: Query<(&P2Cluster, &mut UiTransform, &mut Node), Without<P2Node>>,
    mut slots: Query<(&P2Slot, &mut Visibility)>,
) {
    let Some(partner) = partner else { return };
    let c = &partner.0;
    let Ok((unit, caster, target, ptf, auras)) = hero.single() else { return };
    let bar = current_bar(c, Some(auras));
    let tgt = target.0.and_then(|t| others.get(t).ok());
    for (si, mut img) in &mut slot_icons {
        let ab = bar[si.0];
        let key = ab.map(|a| (a, !c.knows(a)));
        if cache[si.0] != key || img.image == Handle::default() {
            cache[si.0] = key;
            img.image = match ab {
                Some(a) => icons.ability(&mut images, def(a), !c.knows(a)),
                None => icons.get(&mut images, crate::data::abilities::Glyph::Ring, Color::srgb(0.2, 0.2, 0.25), true),
            };
        }
        let mut col = Color::WHITE;
        if let Some(a) = ab {
            let d = def(a);
            if d.level <= c.level {
                if unit.res + 0.01 < cost_of(a, unit) {
                    col = Color::srgb(0.45, 0.55, 1.0);
                } else if d.target == TargetMode::Enemy {
                    if let Some((tt, tu)) = tgt.filter(|(_, u)| !u.dead) {
                        let dist = flat(tt.translation()).distance(flat(ptf.translation)) - tu.radius;
                        if dist > d.range.max(MELEE_RANGE) && tu.faction == Faction::Hostile {
                            col = Color::srgb(1.0, 0.4, 0.4);
                        }
                    }
                }
                if caster.casting.as_ref().is_some_and(|k| k.ab == a) {
                    col = Color::srgb(1.3, 1.2, 0.8);
                }
            }
        }
        if img.color != col {
            img.color = col;
        }
    }
    for (k, mut n) in &mut nodes {
        let P2Node::Sweep(i) = *k else { continue };
        let frac = match bar[i] {
            Some(a) if def(a).level <= c.level => {
                let cd = caster.cd(a);
                let total = effective_cooldown(c, a);
                if cd > 0.0 && total > 0.0 {
                    cd / total
                } else if def(a).gcd && caster.gcd > 0.0 {
                    caster.gcd / caster.gcd_max.max(0.01)
                } else {
                    0.0
                }
            }
            _ => 0.0,
        };
        n.height = percent(frac.clamp(0.0, 1.0) * 92.0);
    }
    for (k, mut t) in &mut texts {
        let P2Text::Cd(i) = *k else { continue };
        let s = match bar[i] {
            Some(a) if caster.cd(a) > 0.0 => {
                let cd = caster.cd(a);
                if cd > 10.0 { format!("{:.0}", cd) } else { crate::util::dec1(cd) }
            }
            Some(a) if def(a).level > c.level => format!("{}", def(a).level),
            _ => String::new(),
        };
        set_text(&mut t, s);
    }
    // (Emberdawn: a place without a skill the hero can use yet is not shown, nor a ring with none in it)
    let mut ring_used = [false; 3];
    for (sl, mut v) in &mut slots {
        let usable = bar[sl.0].is_some_and(|a| def(a).level <= c.level && c.knows(a));
        if usable {
            ring_used[(sl.0 / 4).min(2)] = true;
        }
        let want = if usable { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
    let held = if pc.c.pressed(Btn::RB) { 2 } else if pc.c.pressed(Btn::LT) { 1 } else { 0 };
    for (cl, mut tf, mut n) in &mut clusters {
        let shown = if cl.0 == 0 || ring_used[cl.0.min(2)] { Display::Flex } else { Display::None };
        if n.display != shown {
            n.display = shown;
        }
        let active = cl.0 == held;
        let want = Vec2::splat(if active { 1.04 } else { 0.9 });
        if tf.scale != want {
            tf.scale = want;
        }
    }
}

/// A place on the second player's bar (hidden while it holds no skill they can use).
#[derive(Component)]
struct P2Slot(usize);

/// The text over the second player's bar that says which of their three bars is in use.
#[derive(Component)]
struct P2BarSet;

/// The second player changes to another of their three bars: LT and left or right on their controller.
fn partner_switch_bars(partner: Option<ResMut<Partner>>, mut pc: ResMut<PartnerControls>, state: Option<Res<State<PlayState>>>, mut texts: Query<(&mut Text, &mut Node), With<P2BarSet>>) {
    let Some(mut partner) = partner else { return };
    if state.is_some_and(|s| *s.get() == PlayState::World) && pc.c.pressed(Btn::LT) {
        let dir = if pc.c.take(Btn::Right) { 1 } else if pc.c.take(Btn::Left) { -1 } else { 0 };
        if dir != 0 {
            let to = (partner.0.bar_set as i32 + dir).rem_euclid(BAR_SETS as i32) as usize;
            partner.0.switch_bar(to);
        }
    }
    let want = format!("Leiste {}/{}", partner.0.bar_set + 1, BAR_SETS);
    // (Emberdawn: shown only to a hero who has put skills on another bar)
    let others = partner.0.bar_sets.iter().enumerate().any(|(i, b)| i != partner.0.bar_set && b.iter().any(|x| x.is_some()));
    for (mut t, mut n) in &mut texts {
        set_text(&mut t, want.clone());
        show(&mut n, others);
    }
}

pub struct PartnerHudPlugin;

impl Plugin for PartnerHudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Feed>()
            .add_systems(OnEnter(AppState::Playing), spawn_partner_hud)
            .add_systems(OnExit(AppState::Playing), |mut f: ResMut<Feed>| f.0.clear())
            .add_systems(Update, (read_notes, update_partner_hud, partner_switch_bars, update_partner_bar).chain().run_if(in_state(AppState::Playing)));
    }
}
