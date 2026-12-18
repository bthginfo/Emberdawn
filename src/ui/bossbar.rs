//! The master's bar: when a master (a boss) fights the hero, a wide bar across the top of the screen with its name,
//! its life, marks where it calls for help or changes its ways, and its great spell when it begins one (to be
//! interrupted).

use super::theme::*;
use crate::assets::GameAssets;
use crate::combat::ai::{AiState, CastKind, Enemy};
use crate::combat::{Player, Unit};
use crate::data::Rank;
use crate::states::AppState;
use bevy::prelude::*;

#[derive(Component)]
struct BossBar;
#[derive(Component)]
struct BossName;
#[derive(Component)]
struct BossFill;
#[derive(Component)]
struct BossLag;
#[derive(Component)]
struct BossPct;
#[derive(Component)]
struct BossMark(usize);
#[derive(Component)]
struct BossCast;
#[derive(Component)]
struct BossCastFill;
#[derive(Component)]
struct BossCastText;

const W: f32 = 460.0;

fn spawn_bar(mut commands: Commands, ga: Res<GameAssets>) {
    let phone = crate::platform::is_phone();
    let top = if phone { 128.0 } else { 104.0 };
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, top: px(top), left: px(0), right: px(0), justify_content: JustifyContent::Center, display: Display::None, ..default() },
            Pickable::IGNORE,
            BossBar,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|row| {
            row.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(3), ..default() }).with_children(|col| {
                col.spawn((text(&ga, "", FontKind::Title, 17.0, Color::srgb(1.0, 0.72, 0.45)), TextShadow { offset: Vec2::new(1.0, 1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.9) }, BossName));
                col.spawn((
                    Node { width: px(W), height: px(16), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(5)), overflow: Overflow::clip(), ..default() },
                    BackgroundColor(Color::srgba(0.08, 0.03, 0.05, 0.92)),
                    BorderColor::all(Color::srgb(0.85, 0.5, 0.25)),
                    BoxShadow::new(Color::srgba(1.0, 0.35, 0.1, 0.35), Val::Px(0.0), Val::Px(0.0), Val::Px(2.0), Val::Px(10.0)),
                ))
                .with_children(|b| {
                    b.spawn((Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() }, BackgroundColor(Color::srgb(0.95, 0.85, 0.7)), BossLag));
                    b.spawn((Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() }, BackgroundColor(Color::srgb(0.78, 0.16, 0.12)), BossFill));
                    // (marks at 60 % and 30 %, where helpers come)
                    for (i, at) in [0.6f32, 0.3].iter().enumerate() {
                        b.spawn((
                            Node { position_type: PositionType::Absolute, left: percent(at * 100.0), width: px(2), height: percent(100), ..default() },
                            BackgroundColor(Color::srgba(1.0, 0.92, 0.6, 0.9)),
                            BossMark(i),
                        ));
                    }
                    b.spawn(Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() })
                        .with_children(|t| {
                            t.spawn((text(&ga, "", FontKind::Bold, 13.0, PARCH), TextShadow { offset: Vec2::new(1.0, 1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.9) }, BossPct));
                        });
                });
                col.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(2), display: Display::None, ..default() }, BossCast)).with_children(|c| {
                    c.spawn((
                        Node { width: px(W), height: px(16), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(5)), overflow: Overflow::clip(), ..default() },
                        BackgroundColor(Color::srgba(0.12, 0.098, 0.084, 0.92)),
                        BorderColor::all(Color::srgb(1.0, 0.6, 0.2)),
                        BoxShadow::new(Color::srgba(1.0, 0.55, 0.15, 0.45), Val::Px(0.0), Val::Px(0.0), Val::Px(2.0), Val::Px(12.0)),
                    ))
                    .with_children(|b| {
                        b.spawn((Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(Color::srgb(1.0, 0.62, 0.18)), BossCastFill));
                    });
                    c.spawn((text(&ga, "", FontKind::Bold, 20.0, Color::srgb(1.0, 0.78, 0.4)), TextShadow { offset: Vec2::new(1.0, 1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.9) }, BossCastText));
                });
            });
        });
}

#[allow(clippy::type_complexity)]
fn update_bar(
    time: Res<Time>,
    player: Query<&Transform, With<Player>>,
    bosses: Query<(&Transform, &Unit, &Enemy)>,
    mut lag: Local<(Option<Entity>, f32)>,
    mut nodes: ParamSet<(
        Query<&mut Node, With<BossBar>>,
        Query<&mut Node, With<BossFill>>,
        Query<&mut Node, With<BossLag>>,
        Query<(&mut Node, &BossMark)>,
        Query<&mut Node, With<BossCast>>,
        Query<&mut Node, With<BossCastFill>>,
    )>,
    mut texts: ParamSet<(Query<&mut Text, With<BossName>>, Query<&mut Text, With<BossPct>>, Query<(&mut Text, &mut TextColor), With<BossCastText>>)>,
    ids: Query<Entity, With<Enemy>>,
    coop: Option<Res<crate::coop::Coop>>,
) {
    // (two at one screen: the bar keeps to the first player's half)
    let two = coop.is_some_and(|c| c.active || c.duo);
    let Ok(ptf) = player.single() else { return };
    let p = ptf.translation;
    // (the nearest master in the fight)
    let boss = ids
        .iter()
        .filter_map(|e| bosses.get(e).ok().map(|b| (e, b)))
        .filter(|(_, (tf, u, en))| u.rank == Rank::Boss && !u.dead && en.state == AiState::Chase && tf.translation.distance(p) < 55.0)
        .min_by(|a, b| a.1 .0.translation.distance(p).partial_cmp(&b.1 .0.translation.distance(p)).unwrap_or(std::cmp::Ordering::Equal));
    for mut n in &mut nodes.p0() {
        n.display = if boss.is_some() { Display::Flex } else { Display::None };
        let r = if two { percent(50) } else { px(0) };
        if n.right != r {
            n.right = r;
        }
    }
    let Some((e, (_, u, en))) = boss else {
        lag.0 = None;
        return;
    };
    let hp = u.hp_frac();
    if lag.0 != Some(e) {
        *lag = (Some(e), hp);
    }
    lag.1 = if lag.1 < hp { hp } else { (lag.1 - time.delta_secs() * 0.3).max(hp) };
    for mut n in &mut nodes.p1() {
        n.width = percent(hp * 100.0);
    }
    let l = lag.1;
    for mut n in &mut nodes.p2() {
        n.width = percent(l * 100.0);
    }
    // (the marks only for masters that call for help, faded once passed)
    let calls = crate::combat::bosskit::kit(en.id).map(|k| k.adds.is_some()).unwrap_or(true);
    for (mut n, m) in &mut nodes.p3() {
        n.display = if calls && (en.phase as usize) <= m.0 { Display::Flex } else { Display::None };
    }
    for mut t in &mut texts.p0() {
        t.0 = if en.enraged { format!("{}  ·  RASEREI", u.name) } else { u.name.clone() };
    }
    for mut t in &mut texts.p1() {
        t.0 = format!("{:.0} %", hp * 100.0);
    }
    let big = en.cast.as_ref().filter(|c| matches!(c.kind, CastKind::Big(_)));
    for mut n in &mut nodes.p4() {
        n.display = if big.is_some() { Display::Flex } else { Display::None };
    }
    if let Some(c) = big {
        let f = (c.elapsed / c.time.max(0.01)).clamp(0.0, 1.0);
        for mut n in &mut nodes.p5() {
            n.width = percent(f * 100.0);
        }
        let pulse = 0.65 + 0.35 * (time.elapsed_secs() * 7.0).sin().abs();
        for (mut t, mut col) in &mut texts.p2() {
            t.0 = format!("{} – unterbrechen!", c.name);
            col.0 = Color::srgb(1.0, 0.55 + 0.3 * pulse, 0.25);
        }
    }
}

pub struct BossBarPlugin;

impl Plugin for BossBarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_bar).add_systems(Update, update_bar.run_if(in_state(AppState::Playing)));
    }
}
