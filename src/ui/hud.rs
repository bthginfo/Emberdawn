//! In-game HUD: unit frames, controller action diamonds, cast bar, XP, minimap, quest tracker,
//! nameplates, floating combat text, toasts and banners.

use super::theme::*;
use super::{FloatKind, FloatText, ScreenFade, Toast, ToastKind};
use crate::assets::GameAssets;
use crate::combat::abilities::{cost_of, Caster};
use crate::combat::ai::Enemy;
use crate::combat::{Auras, DamageDone, DmgKind, Faction, Pet, Player, Target, Unit};
use crate::data::abilities::{def, Ab, TargetMode, BAR_SETS, BAR_SLOTS, MELEE_RANGE};
use crate::data::quests::{self, xp_to_next, Obj, MAX_LEVEL};
use crate::data::{Rank, School};
use crate::icons::Icons;
use crate::input::{Btn, Controls, Device};
use crate::npc::{GatherNode, Gathering, InteractPrompt, NpcTag};
use crate::save::Character;
use crate::settings::Settings;
use crate::states::{AppState, PlayState};
use crate::util::*;
use crate::world::layout::*;
use crate::world::{CurrentZone, MapImage};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

// ---------------------------------------------------------------- markers

#[derive(Component)]
pub struct HudRoot;

/// A part of the HUD put away while the hero talks or trades (the spell buttons, the stick, the quests, the minimap):
/// the window then has the screen, and nothing of the fight shows through it.
#[derive(Component)]
pub struct QuietInTalk;
#[derive(Component)]
struct PlayerName;
#[derive(Component)]
struct PlayerHp;
#[derive(Component)]
struct PlayerHpLag;
#[derive(Component)]
struct PlayerHpText;
#[derive(Component)]
struct PlayerRes;
#[derive(Component)]
struct PlayerResText;
#[derive(Component)]
struct PlayerBuffs;
#[derive(Component)]
pub struct TargetFrame;
/// The row of the first player's buttons (made a little smaller while the screen is split for two).
#[derive(Component)]
pub struct ActionRow;
#[derive(Component)]
struct TargetName;
#[derive(Component)]
struct TargetSub;

#[derive(Component)]
struct TargetLevelNum;
#[derive(Component)]
struct TargetHp;
#[derive(Component)]
struct TargetHpLag;
#[derive(Component)]
struct TargetHpText;
#[derive(Component)]
struct TargetCast;
#[derive(Component)]
struct TargetCastFill;
#[derive(Component)]
struct TargetCastText;
#[derive(Component)]
struct TargetDebuffs;
#[derive(Component)]
struct TargetPortrait;
#[derive(Component)]
struct SlotIcon(usize);
#[derive(Component)]
struct SlotCd(usize);
#[derive(Component)]
struct SlotCdText(usize);
#[derive(Component)]
struct SlotLock(usize);
#[derive(Component)]
struct Cluster(usize);

/// The text that says which of the three bars is in use ("Leiste 2/3").
#[derive(Component)]
struct BarSetText;
/// The little panel with it (Emberdawn: shown only to a hero who has put skills on another bar).
#[derive(Component)]
struct BarSetPanel;
/// The druid's shape over the action buttons (shown only in an animal's: then the buttons are that animal's).
#[derive(Component)]
struct FormLabel;
#[derive(Component)]
struct CastBar;
#[derive(Component)]
struct CastFill;
#[derive(Component)]
struct CastText;
#[derive(Component)]
struct XpFill;
#[derive(Component)]
struct XpText;
#[derive(Component)]
struct MiniMapImage;
#[derive(Component)]
struct MiniMapIcons;
#[derive(Component)]
struct MiniArrow;
#[derive(Component)]
struct QuestPointer;
#[derive(Component)]
struct ZoneLabel;
#[derive(Component)]
pub(crate) struct Tracker;
#[derive(Component)]
struct PromptRoot;
#[derive(Component)]
struct PromptText;
#[derive(Component)]
struct PromptBadge;
#[derive(Component)]
pub struct BannerArea;
#[derive(Component)]
struct ErrorArea;
#[derive(Component)]
pub struct ProgressArea;
#[derive(Component)]
struct LootArea;
#[derive(Component)]
pub struct LogArea;
#[derive(Component)]
struct UtilDodge;
#[derive(Component)]
struct UtilPotion(bool);
/// the phone's mount button (faint until there is a steed)
#[derive(Component)]
struct UtilMount;
#[derive(Component)]
struct UtilText(u8);
#[derive(Component)]
struct FpsText;
#[derive(Component)]
struct SaveIcon;
#[derive(Component)]
struct LowHpVignette;

#[derive(Component)]
struct Fading {
    life: f32,
    max: f32,
    rise: f32,
}

#[derive(Component)]
struct Nameplate {
    unit: Entity,
}
#[derive(Component)]
struct NpFill;
#[derive(Component)]
struct NpName;
#[derive(Component)]
struct NpCast;

#[derive(Component)]
struct Fct {
    world: Vec3,
    life: f32,
    max: f32,
    crit: bool,
    drift: f32,
}

#[derive(Resource, Default)]
struct HudCache {
    /// seconds the first player's target has lain dead (its frame goes after a moment; 6.1)
    dead_t: f32,
    /// the last shout shown and when (the same one twice in a breath is shown once; 6.1)
    last_yell: (String, f32),
    slot_ab: [Option<(Ab, bool)>; BAR_SLOTS],
    tracker_rev: u64,
    lag_player: f32,
    lag_target: f32,
    last_target: Option<Entity>,
    buffs_rev: u64,
    debuffs_rev: u64,
    minimap_t: f32,
    /// where the hero was when the minimap's marks were last laid (they are slid along with the map between)
    minimap_at: Vec2,
    banners: Vec<(String, String, Color, f32)>,
    banner_t: f32,
}

const SLOT: f32 = 62.0;
/// The room between the controller's two crosses of buttons, where the hero stands on the screen.
const HERO_GAP: f32 = 70.0;

fn bar(parent: &mut ChildSpawnerCommands, w: f32, h: f32, bg: Color, fill: Color, lag: Option<Color>, fill_marker: impl Bundle, lag_marker: impl Bundle, text_marker: impl Bundle, ga: &GameAssets, font_size: f32) {
    parent
        .spawn((
            Node { width: px(w), height: px(h), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(h * 0.35)), overflow: Overflow::clip(), ..default() },
            BackgroundColor(bg),
            BorderColor::all(GOLD.with_alpha(0.55)),
        ))
        .with_children(|b| {
            if let Some(lc) = lag {
                b.spawn((Node { position_type: PositionType::Absolute, height: percent(100), width: percent(100), ..default() }, BackgroundColor(lc), lag_marker));
            }
            b.spawn((Node { position_type: PositionType::Absolute, height: percent(100), width: percent(100), ..default() }, BackgroundColor(fill), fill_marker));
            b.spawn((
                Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            ))
            .with_children(|t| {
                t.spawn((text(ga, "", FontKind::Bold, font_size, PARCH), text_marker));
            });
        });
}

// The life bar's frame (Small Magic's, 2326 x 538) drawn 430 wide, and where its parts fall at that size.
const FRAME_W: f32 = 430.0;
/// The minimap's inner size (its 196 px frame less the border): what its marks are placed in.
const MINI: f32 = 192.0;
const FRAME_H: f32 = 99.5;
const FR_CX: f32 = 38.8;
const FR_CY: f32 = 47.1;
const FR_TUBE_X: f32 = 70.0;
const FR_TUBE_W: f32 = 348.5;

/// A bar laid inside the frame's tube.
fn tube(parent: &mut ChildSpawnerCommands, left: f32, bg: Color, fill: Color, lag: Option<Color>, fill_marker: impl Bundle, lag_marker: impl Bundle, text_marker: impl Bundle, name_marker: impl Bundle, ga: &GameAssets) {
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(left),
                top: px(31.0),
                width: px(FR_TUBE_W),
                height: px(14.5),
                border_radius: BorderRadius::all(px(7.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(bg),
        ))
        .with_children(|b| {
            if let Some(lc) = lag {
                b.spawn((Node { position_type: PositionType::Absolute, height: percent(100), width: percent(100), ..default() }, BackgroundColor(lc), lag_marker));
            }
            b.spawn((
                Node { position_type: PositionType::Absolute, height: percent(100), width: percent(100), ..default() },
                BackgroundColor(fill),
                BackgroundGradient::from(LinearGradient::to_bottom(vec![
                    ColorStop::auto(Color::srgba(1.0, 0.85, 0.7, 0.35)),
                    ColorStop::auto(Color::srgba(1.0, 1.0, 1.0, 0.0)),
                    ColorStop::auto(Color::srgba(0.0, 0.0, 0.0, 0.25)),
                ])),
                fill_marker,
            ));
            b.spawn(Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(px(10)),
                ..default()
            })
            .with_children(|t| {
                t.spawn((text(ga, "", FontKind::Bold, 11.5, PARCH), TextShadow { offset: Vec2::new(1.0, 1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.85) }, name_marker));
                t.spawn((text(ga, "", FontKind::Bold, 11.0, PARCH), TextShadow { offset: Vec2::new(1.0, 1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.85) }, text_marker));
            });
        });
}

#[allow(clippy::too_many_arguments)]
fn spawn_hud(mut commands: Commands, ga: Res<GameAssets>, mut icons: ResMut<Icons>, mut images: ResMut<Assets<Image>>, character: Res<Character>, map: Res<MapImage>, controls: Res<Controls>) {
    commands.insert_resource(HudCache::default());
    let device = controls.device;
    let phone = crate::platform::is_phone();
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
            HudRoot,
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|root| {
            // low health vignette
            root.spawn((
                Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
                BackgroundColor(Color::NONE),
                BoxShadow::new(Color::srgba(0.6, 0.0, 0.0, 0.0), px(0), px(0), px(-40), px(120)),
                LowHpVignette,
            ));
            // ------------------------------------------------ player frame: the wooden branch of Small Magic's life bar
            let frame_img: Handle<Image> = ga.life_frame.clone();
            root.spawn(Node { position_type: PositionType::Absolute, left: px(10), top: px(8), flex_direction: FlexDirection::Column, row_gap: px(2), ..default() })
                .with_children(|col| {
                    col.spawn(Node { width: px(FRAME_W), height: px(FRAME_H), ..default() }).with_children(|f| {
                        f.spawn((
                            ImageNode::new(super::class_icon(&mut icons, &mut images, character.class)),
                            Node { position_type: PositionType::Absolute, left: px(FR_CX - 33.0), top: px(FR_CY - 33.0), width: px(66), height: px(66), ..default() },
                        ));
                        tube(f, FR_TUBE_X, HP_BG, HP_FILL, Some(HP_LAG), PlayerHp, PlayerHpLag, PlayerHpText, PlayerName, &ga);
                        f.spawn((ImageNode::new(frame_img.clone()), Node { position_type: PositionType::Absolute, left: px(0), top: px(0), width: px(FRAME_W), height: px(FRAME_H), ..default() }));
                        let rc = character.class.resource().color();
                        f.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(84),
                                top: px(50),
                                width: px(250),
                                height: px(12),
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(5)),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.08, 0.066, 0.056, 0.85)),
                            BorderColor::all(Color::srgb(0.55, 0.38, 0.2)),
                        ))
                        .with_children(|b| {
                            b.spawn((Node { position_type: PositionType::Absolute, height: percent(100), width: percent(100), ..default() }, BackgroundColor(rc), PlayerRes));
                            b.spawn(Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() })
                                .with_children(|t| {
                                    // (dark letters on a light resource's colour, light ones with a shadow on a dark one)
                                    let light = {
                                        let c = rc.to_srgba();
                                        0.299 * c.red + 0.587 * c.green + 0.114 * c.blue > 0.55
                                    };
                                    if light {
                                        t.spawn((text(&ga, "", FontKind::Bold, 10.5, Color::srgb(0.12, 0.08, 0.04)), PlayerResText));
                                    } else {
                                        t.spawn((text(&ga, "", FontKind::Bold, 10.5, PARCH), TextShadow { offset: Vec2::new(1.0, 1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.9) }, PlayerResText));
                                    }
                                });
                        });
                    });
                    col.spawn((Node { flex_direction: FlexDirection::Row, column_gap: px(4), flex_wrap: FlexWrap::Wrap, max_width: px(320), margin: UiRect::left(px(70)), ..default() }, PlayerBuffs));
                });
            // ------------------------------------------------ target frame: the same branch, turned round
            root.spawn((
                Node { position_type: PositionType::Absolute, left: px(452), top: px(8), flex_direction: FlexDirection::Column, row_gap: px(2), display: Display::None, ..default() },
                TargetFrame,
            ))
            .with_children(|col| {
                col.spawn(Node { width: px(FRAME_W), height: px(FRAME_H), ..default() }).with_children(|f| {
                    f.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(FRAME_W - FR_CX - 27.0),
                            top: px(FR_CY - 27.0),
                            width: px(54),
                            height: px(54),
                            border: UiRect::all(px(2)),
                            border_radius: BorderRadius::all(px(27)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.128, 0.105, 0.09)),
                        BorderColor::all(GOLD.with_alpha(0.6)),
                        TargetPortrait,
                        children![(text(&ga, "", FontKind::Title, 20.0, PARCH), TargetLevelNum)],
                    ));
                    tube(f, FRAME_W - FR_TUBE_X - FR_TUBE_W, HP_BG, HP_FILL, Some(HP_LAG), TargetHp, TargetHpLag, TargetHpText, TargetName, &ga);
                    f.spawn((
                        ImageNode { image: frame_img.clone(), flip_x: true, ..default() },
                        Node { position_type: PositionType::Absolute, left: px(0), top: px(0), width: px(FRAME_W), height: px(FRAME_H), ..default() },
                    ));
                    f.spawn(Node { position_type: PositionType::Absolute, right: px(FR_CX + 34.0), top: px(52), ..default() })
                        .with_children(|r| {
                            r.spawn((text(&ga, "", FontKind::Title, 12.0, GOLD_HI), TextShadow { offset: Vec2::new(1.0, 1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.85) }, TargetSub));
                        });
                });
                col.spawn((Node { flex_direction: FlexDirection::Column, display: Display::None, row_gap: px(2), ..default() }, TargetCast)).with_children(|c| {
                    c.spawn((
                        Node { width: px(250), height: px(12), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(4)), overflow: Overflow::clip(), ..default() },
                        BackgroundColor(Color::srgba(0.12, 0.098, 0.084, 0.9)),
                        BorderColor::all(GOLD.with_alpha(0.6)),
                    ))
                    .with_children(|b| {
                        b.spawn((Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(Color::srgb(0.95, 0.55, 0.2)), TargetCastFill));
                    });
                    c.spawn((text(&ga, "", FontKind::Ui, 13.0, PARCH), TargetCastText));
                });
                col.spawn((Node { flex_direction: FlexDirection::Row, column_gap: px(4), ..default() }, TargetDebuffs));
            });
            // ------------------------------------------------ minimap + tracker
            root.spawn((Node { position_type: PositionType::Absolute, right: px(16), top: px(12), flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(8), ..default() }, QuietInTalk))
                .with_children(|col| {
                    col.spawn((text(&ga, "", FontKind::Title, 16.0, GOLD_HI), over_world(), ZoneLabel));
                    col.spawn((
                        Node { width: px(196), height: px(196), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(18)), overflow: Overflow::clip(), ..default() },
                        BackgroundColor(INDIGO),
                        BorderColor::all(GOLD),
                        BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.6), px(0), px(3), px(0), px(10)),
                        // (tapping the minimap opens the map)
                        crate::touch::TouchBtn::Press(Btn::Select),
                        UiTransform::from_scale(Vec2::ONE),
                    ))
                    .with_children(|m| {
                        m.spawn((ImageNode { image: map.0.clone(), rect: Some(Rect::new(0.0, 0.0, 64.0, 64.0)), ..default() }, Node { width: percent(100), height: percent(100), ..default() }, MiniMapImage));
                        m.spawn((Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() }, MiniMapIcons));
                        m.spawn((
                            Node { position_type: PositionType::Absolute, left: px(MINI * 0.5 - 12.0), top: px(MINI * 0.5 - 13.0), width: px(24), height: px(24), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                            MiniArrow,
                            UiTransform::default(),
                        ))
                        .with_children(|a| {
                            a.spawn(text(&ga, "▲", FontKind::Bold, 22.0, Color::srgb(1.0, 0.9, 0.4)));
                        });
                        m.spawn((
                            Node { position_type: PositionType::Absolute, left: px(90), top: px(90), width: px(18), height: px(18), justify_content: JustifyContent::Center, align_items: AlignItems::Center, display: Display::None, ..default() },
                            QuestPointer,
                            UiTransform::default(),
                        ))
                        .with_children(|a| {
                            a.spawn((text(&ga, "◆", FontKind::Bold, 18.0, Color::srgb(1.0, 0.82, 0.2)), TextShadow { offset: Vec2::new(1.0, 1.0), color: Color::BLACK }));
                        });
                    });
                    if !phone {
                        col.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(4), max_width: px(300), ..default() }, Tracker));
                    }
                });
            if phone {
                // the menu button, beside the minimap
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(226),
                        top: px(44),
                        width: px(58),
                        height: px(58),
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::MAX,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.128, 0.105, 0.09, 0.85)),
                    BorderColor::all(GOLD),
                    crate::touch::TouchBtn::Press(Btn::Start),
                    UiTransform::default(),
                ))
                .with_children(|b| {
                    b.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(5), ..default() }).with_children(|bars| {
                        for _ in 0..3 {
                            bars.spawn((Node { width: px(24), height: px(3.5), border_radius: BorderRadius::all(px(2)), ..default() }, BackgroundColor(GOLD_HI)));
                        }
                    });
                });
                // the quests: left of the menu button and the minimap, clear of the spell buttons; their head folds them
                root.spawn((
                    Node { position_type: PositionType::Absolute, right: px(296), top: px(14), flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(4), max_width: px(340), ..default() },
                    Tracker,
                    QuietInTalk,
                ));
                crate::touch::spawn_stick(root);
                spawn_touch_arc(root, &ga, &mut icons, &mut images);
            }
            // ------------------------------------------------ action diamonds
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(16),
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(10),
                    ..default()
                },
                QuietInTalk,
            ))
            .with_children(|bottom| {
                // player cast bar
                bottom
                    .spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(3), display: Display::None, ..default() }, CastBar))
                    .with_children(|c| {
                        c.spawn((
                            Node { width: px(340), height: px(16), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(6)), overflow: Overflow::clip(), ..default() },
                            BackgroundColor(Color::srgba(0.096, 0.079, 0.067, 0.92)),
                            BorderColor::all(GOLD),
                        ))
                        .with_children(|b| {
                            b.spawn((Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(Color::srgb(1.0, 0.75, 0.3)), CastFill));
                        });
                        c.spawn((text(&ga, "", FontKind::Bold, 15.0, PARCH), CastText));
                    });
                // interact prompt
                bottom
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: px(8),
                            align_items: AlignItems::Center,
                            padding: if phone { UiRect::axes(px(26), px(14)) } else { UiRect::axes(px(14), px(6)) },
                            border_radius: BorderRadius::all(px(26)),
                            border: UiRect::all(px(if phone { 2.0 } else { 0.0 })),
                            display: Display::None,
                            ..default()
                        },
                        BackgroundColor(INDIGO_SOFT),
                        BorderColor::all(GOLD_HI),
                        PromptRoot,
                        crate::touch::TouchBtn::Press(Btn::A),
                        UiTransform::default(),
                    ))
                    .with_children(|p| {
                        if phone {
                            // (on the phone the prompt is itself the button: no controller mark)
                            p.spawn((Node { width: px(10), height: px(10), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(GOLD_HI), PromptBadge));
                        } else {
                            p.spawn((Node::default(), PromptBadge)).with_children(|b| badge(b, &ga, Btn::A, device, 26.0));
                        }
                        p.spawn((text(&ga, "", FontKind::Bold, if phone { 21.0 } else { 18.0 }, PARCH), PromptText));
                    });
                if !phone {
                // the druid's animal shape, over the buttons that are now that animal's
                bottom
                    .spawn((
                        Node { display: Display::None, padding: UiRect::axes(px(12), px(3)), border_radius: BorderRadius::all(px(10)), ..default() },
                        BackgroundColor(Color::srgba(0.096, 0.079, 0.067, 0.8)),
                        FormLabel,
                    ))
                    .with_children(|l| {
                        l.spawn(text(&ga, "", FontKind::Bold, 15.0, GOLD_HI));
                    });
                bottom
                    // (Emberdawn: in the corner at the bottom right, out from under the hero in the middle)
                    .spawn((Node { flex_direction: FlexDirection::Row, column_gap: px(24), align_items: AlignItems::End, align_self: AlignSelf::FlexEnd, margin: UiRect::right(px(28)), ..default() }, ActionRow, UiTransform::default()))
                    .with_children(|row| {
                        // (as wide as the third cross of buttons on the right, so that the room for the hero stays in
                        // the middle of the screen: it says which of the three bars is in use, and how to change it)
                        row.spawn((Node { width: px(SLOT * 3.0 + 14.0), flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(4), margin: UiRect::bottom(px(14)), ..default() }, BarSetPanel)).with_children(|b| {
                            b.spawn((
                                Node { padding: UiRect::axes(px(12), px(3)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(10)), ..default() },
                                BackgroundColor(Color::srgba(0.096, 0.079, 0.067, 0.75)),
                                BorderColor::all(GOLD.with_alpha(0.4)),
                            ))
                            .with_children(|l| {
                                l.spawn((text(&ga, "Leiste 1/3", FontKind::Bold, 16.0, GOLD_HI), BarSetText));
                            });
                            b.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(4), align_items: AlignItems::Center, ..default() }).with_children(|h| {
                                if device == Device::Gamepad {
                                    badge(h, &ga, Btn::LT, device, 18.0);
                                    h.spawn(text(&ga, "+", FontKind::Bold, 13.0, PARCH_DIM));
                                    badge(h, &ga, Btn::Left, device, 18.0);
                                    badge(h, &ga, Btn::Right, device, 18.0);
                                } else {
                                    h.spawn(text(&ga, "Wechseln: ^", FontKind::Bold, 13.0, PARCH_DIM));
                                }
                            });
                        });
                        // (Emberdawn: the first cross always in the corner, the others (when they hold skills) to its
                        // left, beyond the potions; so a fifth skill does not push the first cross back under the hero)
                        for cluster in [2usize, 1, 0] {
                            if cluster == 0 {
                                // utility column (dodge, potions)
                                row.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(6), align_items: AlignItems::Center, margin: UiRect::bottom(px(10)), ..default() }).with_children(|u| {
                                    util_icon(u, &ga, &mut icons, &mut images, crate::data::abilities::Glyph::Feather, School::Physical, Btn::LB, device, UtilDodge, 0);
                                    util_icon(u, &ga, &mut icons, &mut images, crate::data::abilities::Glyph::Potion, School::Nature, Btn::Up, device, UtilPotion(true), 1);
                                    util_icon(u, &ga, &mut icons, &mut images, crate::data::abilities::Glyph::Drop, School::Arcane, Btn::Down, device, UtilPotion(false), 2);
                                });
                            }
                            // (room between the two crosses of buttons, under the hero: the camera shows them in the
                            // middle of the screen, and the top buttons sat on their legs and their gear)
                            if cluster == 1 {
                                row.spawn(Node { width: px(HERO_GAP), ..default() });
                            }
                            row.spawn((
                                Node { width: px(SLOT * 3.0 + 14.0), height: px(SLOT * 3.0 + 4.0), ..default() },
                                Cluster(cluster),
                                UiTransform::default(),
                            ))
                            .with_children(|c| {
                                // modifier label in the centre
                                c.spawn(Node { position_type: PositionType::Absolute, left: px(SLOT + 7.0), top: px(SLOT + 2.0), width: px(SLOT), height: px(SLOT), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() })
                                    .with_children(|m| {
                                        if cluster == 1 {
                                            badge(m, &ga, Btn::LT, device, 24.0);
                                        } else if cluster == 2 {
                                            badge(m, &ga, Btn::RB, device, 24.0);
                                        }
                                    });
                                let order = [(Btn::RT, 1.0, 2.0), (Btn::X, 0.0, 1.0), (Btn::Y, 1.0, 0.0), (Btn::B, 2.0, 1.0)];
                                for (i, (b, gx, gy)) in order.iter().enumerate() {
                                    let slot = cluster * 4 + i;
                                    c.spawn(Node { position_type: PositionType::Absolute, left: px(gx * (SLOT + 7.0)), top: px(gy * (SLOT + 1.0)), width: px(SLOT), height: px(SLOT), ..default() })
                                        .with_children(|s| {
                                            s.spawn((ImageNode::default(), Node { width: percent(100), height: percent(100), ..default() }, SlotIcon(slot)));
                                            // cooldown sweep (fills from top)
                                            s.spawn((
                                                Node { position_type: PositionType::Absolute, left: px(4), right: px(4), top: px(4), height: percent(0), border_radius: BorderRadius::all(px(26)), ..default() },
                                                BackgroundColor(Color::srgba(0.04, 0.033, 0.028, 0.72)),
                                                SlotCd(slot),
                                            ));
                                            s.spawn(Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() })
                                                .with_children(|t| {
                                                    t.spawn((text(&ga, "", FontKind::Bold, 20.0, PARCH), SlotCdText(slot)));
                                                });
                                            s.spawn(Node { position_type: PositionType::Absolute, left: px(-2), bottom: px(-2), ..default() }).with_children(|b2| {
                                                badge(b2, &ga, *b, device, 22.0);
                                            });
                                            s.spawn((Node { position_type: PositionType::Absolute, left: px(-12), right: px(-12), top: percent(34), justify_content: JustifyContent::Center, ..default() }, SlotLock(slot)))
                                                .with_children(|l| {
                                                    l.spawn((text(&ga, "", FontKind::Bold, 14.0, GOLD_HI), TextShadow::default()));
                                                });
                                        });
                                }
                            });
                        }
                        // (as wide as the column of dodge and potions on the left, so that the room for the hero is in
                        // the middle of the screen)
                        row.spawn(Node { width: px(40), ..default() });
                    });
                }
                // xp bar
                bottom.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(2), ..default() }).with_children(|x| {
                    x.spawn((
                        Node { width: px(if phone { 420 } else { 560 }), height: px(7), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(4)), overflow: Overflow::clip(), ..default() },
                        BackgroundColor(Color::srgba(0.08, 0.066, 0.056, 0.85)),
                        BorderColor::all(GOLD.with_alpha(0.5)),
                    ))
                    .with_children(|b| {
                        b.spawn((Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(Color::srgb(0.62, 0.4, 0.95)), XpFill));
                    });
                    x.spawn((text(&ga, "", FontKind::Bold, 14.0, PARCH), over_world(), XpText));
                });
            });
            // ------------------------------------------------ toast areas
            root.spawn((
                Node { position_type: PositionType::Absolute, top: px(110), width: percent(100), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(2), ..default() },
                BannerArea,
                // (over the name plates of the world: a deed's banner was drawn across by them)
                GlobalZIndex(25),
            ));
            root.spawn((
                Node { position_type: PositionType::Absolute, top: px(230), width: percent(100), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(4), ..default() },
                ProgressArea,
            ));
            root.spawn((
                // (below the master's bar, not over its name)
                Node { position_type: PositionType::Absolute, top: px(168), width: percent(100), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() },
                ErrorArea,
            ));
            root.spawn((
                // (on the phone the right corner belongs to the ability buttons)
                Node { position_type: PositionType::Absolute, right: px(if phone { 500 } else { 16 }), bottom: px(if phone { 110 } else { 260 }), flex_direction: FlexDirection::ColumnReverse, align_items: AlignItems::End, row_gap: px(4), ..default() },
                LootArea,
            ));
            root.spawn((
                Node { position_type: PositionType::Absolute, left: px(16), bottom: px(140), flex_direction: FlexDirection::ColumnReverse, row_gap: px(3), max_width: px(420), ..default() },
                LogArea,
            ));
            root.spawn((Node { position_type: PositionType::Absolute, left: percent(50), top: px(4), ..default() }, text(&ga, "", FontKind::Ui, 13.0, PARCH_DIM), FpsText));
            root.spawn((Node { position_type: PositionType::Absolute, right: px(18), bottom: px(18), ..default() }, text(&ga, "", FontKind::Ui, 14.0, GOLD_HI), SaveIcon));
        });
}

#[allow(clippy::too_many_arguments)]
/// The phone's ability buttons: a big one in the bottom right corner for the first spell, three round it and four
/// more in a wider arc, the dodge below, the target switch above; potions and the mount along the bottom.
fn spawn_touch_arc(root: &mut ChildSpawnerCommands, ga: &GameAssets, icons: &mut Icons, images: &mut Assets<Image>) {
    use crate::touch::TouchBtn;
    const W: f32 = 480.0;
    const H: f32 = 470.0;
    let c = Vec2::new(W - 100.0, H - 112.0);
    let at = |deg: f32, r: f32| c + Vec2::new(deg.to_radians().cos() * r, -deg.to_radians().sin() * r);
    root.spawn((Node { position_type: PositionType::Absolute, right: px(0), bottom: px(0), width: px(W), height: px(H), ..default() }, QuietInTalk))
        .with_children(|arc| {
            // the druid's animal shape, above the buttons that are now that animal's
            arc.spawn((
                Node { position_type: PositionType::Absolute, right: px(8), top: px(2), display: Display::None, padding: UiRect::axes(px(14), px(4)), border_radius: BorderRadius::all(px(12)), ..default() },
                BackgroundColor(Color::srgba(0.096, 0.079, 0.067, 0.8)),
                FormLabel,
            ))
            .with_children(|l| {
                l.spawn(text(ga, "", FontKind::Bold, 20.0, GOLD_HI));
            });
            let mut places: Vec<(usize, Vec2, f32)> = vec![(0, c, 112.0)];
            for (i, deg) in [100.0, 140.0, 180.0].iter().enumerate() {
                places.push((1 + i, at(*deg, 126.0), 78.0));
            }
            for (i, deg) in [95.0, 119.0, 143.0, 167.0].iter().enumerate() {
                places.push((4 + i, at(*deg, 216.0), 66.0));
            }
            // (the third ring: places 9 to 12, a little smaller, outside the second)
            for (i, deg) in [108.0, 126.0, 144.0, 162.0].iter().enumerate() {
                places.push((8 + i, at(*deg, 300.0), 58.0));
            }
            for (slot, p, size) in places {
                arc.spawn((
                    Node { position_type: PositionType::Absolute, left: px(p.x - size * 0.5), top: px(p.y - size * 0.5), width: px(size), height: px(size), ..default() },
                    TouchBtn::Ability(slot),
                    UiTransform::default(),
                ))
                .with_children(|s| {
                    s.spawn((ImageNode::default(), Node { width: percent(100), height: percent(100), ..default() }, SlotIcon(slot)));
                    s.spawn((
                        Node { position_type: PositionType::Absolute, left: px(size * 0.1), right: px(size * 0.1), top: px(size * 0.1), height: percent(0), border_radius: BorderRadius::all(px(size * 0.4)), ..default() },
                        BackgroundColor(Color::srgba(0.04, 0.033, 0.028, 0.72)),
                        SlotCd(slot),
                    ));
                    s.spawn(Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() })
                        .with_children(|t| {
                            t.spawn((text(ga, "", FontKind::Bold, if size > 100.0 { 26.0 } else { 20.0 }, PARCH), TextShadow::default(), SlotCdText(slot)));
                        });
                    s.spawn((Node { position_type: PositionType::Absolute, left: px(-12), right: px(-12), top: percent(34), justify_content: JustifyContent::Center, ..default() }, SlotLock(slot))).with_children(|l| {
                        l.spawn((text(ga, "", FontKind::Bold, 14.0, GOLD_HI), TextShadow::default()));
                    });
                });
            }
            let mut util = |arc: &mut ChildSpawnerCommands, p: Vec2, size: f32, glyph: crate::data::abilities::Glyph, school: School, b: Btn, marker: Option<UtilKind>, idx: Option<u8>| {
                arc.spawn((
                    Node { position_type: PositionType::Absolute, left: px(p.x - size * 0.5), top: px(p.y - size * 0.5), width: px(size), height: px(size), ..default() },
                    TouchBtn::Press(b),
                    UiTransform::default(),
                ))
                .with_children(|s| {
                    let mut img = s.spawn((ImageNode::new(icons.get(images, glyph, school.color(), false)), Node { width: percent(100), height: percent(100), ..default() }));
                    match marker {
                        Some(UtilKind::Dodge) => {
                            img.insert(UtilDodge);
                        }
                        Some(UtilKind::Potion(h)) => {
                            img.insert(UtilPotion(h));
                        }
                        Some(UtilKind::Mount) => {
                            img.insert(UtilMount);
                        }
                        None => {}
                    }
                    if let Some(i) = idx {
                        s.spawn(Node { position_type: PositionType::Absolute, right: px(-2), top: px(-4), ..default() }).with_children(|t| {
                            t.spawn((text(ga, "", FontKind::Bold, 14.0, PARCH), TextShadow::default(), UtilText(i)));
                        });
                    }
                });
            };
            // the bar button: the next of the three bars (it shows which is in use)
            {
                let p = at(80.0, 290.0);
                let size = 52.0;
                arc.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(p.x - size * 0.5),
                        top: px(p.y - size * 0.5),
                        width: px(size),
                        height: px(size),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.096, 0.079, 0.067, 0.8)),
                    BorderColor::all(GOLD.with_alpha(0.7)),
                    TouchBtn::BarSet,
                    UiTransform::default(),
                ))
                .with_children(|b| {
                    b.spawn((text(ga, "1/3", FontKind::Bold, 18.0, GOLD_HI), TextShadow::default(), BarSetText));
                });
            }
            util(arc, at(214.0, 132.0), 68.0, crate::data::abilities::Glyph::Feather, School::Physical, Btn::LB, Some(UtilKind::Dodge), Some(0));
            util(arc, at(58.0, 128.0), 58.0, crate::data::abilities::Glyph::Eye, School::Holy, Btn::RB, None, None);
            util(arc, Vec2::new(W - 312.0, H - 40.0), 54.0, crate::data::abilities::Glyph::Potion, School::Nature, Btn::Up, Some(UtilKind::Potion(true)), Some(1));
            util(arc, Vec2::new(W - 372.0, H - 40.0), 54.0, crate::data::abilities::Glyph::Drop, School::Arcane, Btn::Down, Some(UtilKind::Potion(false)), Some(2));
            // (always there, as the stick's press is on a controller: without a steed yet, a tap says where to get one)
            util(arc, Vec2::new(W - 432.0, H - 40.0), 54.0, crate::data::abilities::Glyph::Paw, School::Fire, Btn::L3, Some(UtilKind::Mount), None);
        });
}

#[derive(Clone, Copy)]
enum UtilKind {
    Dodge,
    Potion(bool),
    Mount,
}

fn util_icon(
    parent: &mut ChildSpawnerCommands,
    ga: &GameAssets,
    icons: &mut Icons,
    images: &mut Assets<Image>,
    glyph: crate::data::abilities::Glyph,
    school: School,
    b: Btn,
    device: Device,
    marker: impl Bundle,
    idx: u8,
) {
    parent
        .spawn(Node { width: px(40), height: px(40), ..default() })
        .with_children(|s| {
            s.spawn((ImageNode::new(icons.get(images, glyph, school.color(), false)), Node { width: percent(100), height: percent(100), ..default() }, marker));
            s.spawn(Node { position_type: PositionType::Absolute, left: px(-6), bottom: px(-4), ..default() }).with_children(|bb| badge(bb, ga, b, device, 18.0));
            s.spawn(Node { position_type: PositionType::Absolute, right: px(-4), top: px(-4), ..default() }).with_children(|t| {
                t.spawn((text(ga, "", FontKind::Bold, 13.0, PARCH), UtilText(idx)));
            });
        });
}

/// Texts and bars are written only when they change: written every frame, each one was laid out anew every frame
/// (every name plate among them), which a tablet feels.
fn put<T: std::ops::DerefMut<Target = Text>>(t: &mut T, s: String) {
    if t.0 != s {
        t.0 = s;
    }
}

fn set_width<T: std::ops::DerefMut<Target = Node>>(n: &mut T, frac: f32) {
    let w = percent((frac.clamp(0.0, 1.0) * 100.0).max(0.0));
    if n.width != w {
        n.width = w;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_frames(
    time: Res<Time<Real>>,
    character: Res<Character>,
    player: Query<(&Unit, &Target, &Auras, &Caster), With<Player>>,
    units: Query<(&Unit, &Auras, Option<&Enemy>), Without<Player>>,
    mut cache: ResMut<HudCache>,
    mut q: ParamSet<(
        Query<&mut Node, With<PlayerHp>>,
        Query<&mut Node, With<PlayerHpLag>>,
        Query<&mut Node, With<PlayerRes>>,
        Query<&mut Node, With<TargetHp>>,
        Query<&mut Node, With<TargetHpLag>>,
        Query<&mut Node, With<TargetFrame>>,
        Query<&mut Node, With<TargetCast>>,
        Query<&mut Node, With<TargetCastFill>>,
    )>,
    mut texts: ParamSet<(
        Query<&mut Text, With<PlayerName>>,
        Query<&mut Text, With<PlayerHpText>>,
        Query<&mut Text, With<PlayerResText>>,
        Query<(&mut Text, &mut TextColor), With<TargetName>>,
        Query<&mut Text, With<TargetSub>>,
        Query<&mut Text, With<TargetHpText>>,
        Query<&mut Text, With<TargetCastText>>,
    )>,
    mut portrait: Query<&mut BorderColor, With<TargetPortrait>>,
    mut level_num: Query<(&mut Text, &mut TextColor), (With<TargetLevelNum>, Without<TargetName>, Without<TargetSub>, Without<TargetHpText>, Without<TargetCastText>, Without<PlayerName>, Without<PlayerHpText>, Without<PlayerResText>)>,
    mut vignette: Query<&mut BoxShadow, With<LowHpVignette>>,
) {
    let dt = time.delta_secs();
    let Ok((pu, target, _pa, _caster)) = player.single() else { return };
    let hp = pu.hp_frac();
    cache.lag_player = if cache.lag_player < hp { hp } else { (cache.lag_player - dt * 0.35).max(hp) };
    for mut n in &mut q.p0() {
        set_width(&mut n, hp);
    }
    let lag = cache.lag_player;
    for mut n in &mut q.p1() {
        set_width(&mut n, lag);
    }
    let rf = if pu.max_res > 0.0 { pu.res / pu.max_res } else { 0.0 };
    for mut n in &mut q.p2() {
        set_width(&mut n, rf);
    }
    for mut t in &mut texts.p0() {
        put(&mut t, format!("{}  ·  {}", character.name, character.level));
    }
    for mut t in &mut texts.p1() {
        // (both rounded up, the life never above the most: 1057 / 1056 read as a fault)
        let most = pu.max_hp.ceil();
        put(&mut t, format!("{:.0} / {:.0}", pu.hp.ceil().min(most), most));
    }
    for mut t in &mut texts.p2() {
        put(&mut t, format!("{:.0} {}", pu.res, pu.res_kind.name()));
    }
    // low hp vignette
    for mut v in &mut vignette {
        let a = if hp < 0.35 && !pu.dead { (0.35 - hp) / 0.35 * (0.6 + 0.4 * (time.elapsed_secs() * 4.0).sin().abs()) } else { 0.0 };
        if let Some(s) = v.0.first_mut() {
            s.color = Color::srgba(0.6, 0.0, 0.0, a * 0.8);
        }
    }
    // target
    let tinfo = target.0.and_then(|t| units.get(t).ok().map(|x| (t, x)));
    if tinfo.map(|x| x.0) != cache.last_target {
        cache.last_target = tinfo.map(|x| x.0);
        cache.lag_target = tinfo.map(|x| x.1 .0.hp_frac()).unwrap_or(1.0);
    }
    cache.dead_t = if tinfo.is_some_and(|x| x.1 .0.dead) { cache.dead_t + dt } else { 0.0 };
    let shown = tinfo.is_some() && cache.dead_t < 1.5;
    for mut n in &mut q.p5() {
        n.display = if shown { Display::Flex } else { Display::None };
    }
    let Some((_, (tu, _ta, ten))) = tinfo else { return };
    let thp = tu.hp_frac();
    cache.lag_target = if cache.lag_target < thp { thp } else { (cache.lag_target - dt * 0.35).max(thp) };
    for mut n in &mut q.p3() {
        set_width(&mut n, thp);
    }
    let lt = cache.lag_target;
    for mut n in &mut q.p4() {
        set_width(&mut n, lt);
    }
    // (the name always in parchment, readable on the red of the life; how hard the foe is, in the colour of its level
    // in the medallion: green on red was hard to read, and harder for eyes that tell the two apart badly)
    let level_col = match tu.faction {
        Faction::Hostile => difficulty_color(tu.level, character.level),
        Faction::Friendly => GREEN,
        _ => PARCH,
    };
    for (mut t, mut c) in &mut texts.p3() {
        put(&mut t, tu.name.clone());
        c.0 = if tu.dead { PARCH_DIM } else { PARCH };
    }
    for mut t in &mut texts.p4() {
        let shown: String = match tu.rank {
            _ if tu.dead => String::new(),
            Rank::Normal => String::new(),
            r => r.label().to_string(),
        };
        put(&mut t, shown);
    }
    for (mut t, mut c) in &mut level_num {
        put(&mut t, format!("{}", tu.level));
        c.0 = level_col;
    }
    // (a fallen foe's "Tot" where its share of life stood, not under the medallion)
    for mut t in &mut texts.p5() {
        put(&mut t, if tu.dead { "Tot".into() } else { format!("{:.0} %", thp * 100.0) });
    }
    for mut b in &mut portrait {
        *b = BorderColor::all(match tu.rank {
            Rank::Elite => GOLD_HI,
            Rank::Boss => Color::srgb(1.0, 0.45, 0.2),
            Rank::Rare => Color::srgb(0.85, 0.85, 0.95),
            Rank::Normal => GOLD.with_alpha(0.6),
        });
    }
    let cast = ten.and_then(|e| e.cast.as_ref());
    for mut n in &mut q.p6() {
        n.display = if cast.is_some() { Display::Flex } else { Display::None };
    }
    if let Some(c) = cast {
        for mut n in &mut q.p7() {
            set_width(&mut n, c.elapsed / c.time);
        }
        for mut t in &mut texts.p6() {
            put(&mut t, c.name.to_string());
        }
    }
}

/// Buff/debuff medallions under the frames (rebuilt when the set changes).
#[allow(clippy::too_many_arguments)]
fn update_auras_ui(
    mut commands: Commands,
    ga: Res<GameAssets>,
    mut icons: ResMut<Icons>,
    mut images: ResMut<Assets<Image>>,
    player: Query<(&Auras, &Target), With<Player>>,
    others: Query<&Auras, Without<Player>>,
    buffs: Query<Entity, With<PlayerBuffs>>,
    debuffs: Query<Entity, With<TargetDebuffs>>,
    mut cache: ResMut<HudCache>,
    time: Res<Time<Real>>,
    mut acc: Local<f32>,
) {
    *acc += time.delta_secs();
    if *acc < 0.25 {
        return;
    }
    *acc = 0.0;
    let Ok((pa, target)) = player.single() else { return };
    let mut draw = |commands: &mut Commands, container: Entity, list: Vec<&crate::combat::Aura>| {
        commands.entity(container).despawn_related::<Children>();
        commands.entity(container).with_children(|row| {
            for a in list.iter().take(10) {
                let h = icons.aura(&mut images, a.name, a.glyph, a.school.color());
                row.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }).with_children(|c| {
                    c.spawn((
                        ImageNode::new(h),
                        Node { width: px(30), height: px(30), border: UiRect::all(px(1.5)), border_radius: BorderRadius::MAX, ..default() },
                        BorderColor::all(if a.beneficial { GREEN.with_alpha(0.8) } else { RED.with_alpha(0.9) }),
                    ));
                    let left = a.remaining;
                    let s = if left > 60.0 { format!("{:.0}m", left / 60.0) } else { format!("{:.0}", left.ceil()) };
                    c.spawn(text(&ga, s, FontKind::Bold, 11.0, PARCH));
                });
            }
        });
    };
    let rev = pa.0.iter().fold(0u64, |acc, a| acc.wrapping_mul(31).wrapping_add(a.id.len() as u64 * 7 + (a.remaining as u64)));
    if rev != cache.buffs_rev {
        cache.buffs_rev = rev;
        if let Ok(b) = buffs.single() {
            let list: Vec<&crate::combat::Aura> = pa.0.iter().filter(|a| a.id != "ember_light").collect();
            draw(&mut commands, b, list);
        }
    }
    if let Ok(d) = debuffs.single() {
        let list: Vec<&crate::combat::Aura> = target.0.and_then(|t| others.get(t).ok()).map(|a| a.0.iter().collect()).unwrap_or_default();
        let rev2 = list.iter().fold(1u64, |acc, a| acc.wrapping_mul(31).wrapping_add(a.id.len() as u64 * 7 + (a.remaining as u64)));
        if rev2 != cache.debuffs_rev {
            cache.debuffs_rev = rev2;
            draw(&mut commands, d, list);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_action_bar(
    character: Res<Character>,
    controls: Res<Controls>,
    player: Query<(&Unit, &Caster, &Target, &Transform, &Auras), With<Player>>,
    others: Query<(&GlobalTransform, &Unit), Without<Player>>,
    mut icons: ResMut<Icons>,
    mut images: ResMut<Assets<Image>>,
    mut cache: ResMut<HudCache>,
    mut slot_icons: Query<(&SlotIcon, &mut ImageNode)>,
    mut cds: Query<(&SlotCd, &mut Node)>,
    mut cd_texts: Query<(&SlotCdText, &mut Text)>,
    locks: Query<(&SlotLock, &Children, &ChildOf)>,
    mut lock_texts: Query<&mut Text, Without<SlotCdText>>,
    mut slot_vis: Query<&mut Visibility>,
    mut clusters: Query<(&Cluster, &mut UiTransform, &mut Node), Without<SlotCd>>,
    mut form_label: Query<(&mut Node, &Children), (With<FormLabel>, Without<SlotCd>, Without<Cluster>)>,
) {
    let Ok((unit, caster, target, ptf, auras)) = player.single() else { return };
    let tgt = target.0.and_then(|t| others.get(t).ok());
    // (the bar the buttons work now: a druid in an animal's shape has that animal's)
    let bar = crate::combat::abilities::current_bar(&character, Some(auras));
    let form = crate::combat::classes::form_of(auras);
    for (mut n, children) in &mut form_label {
        let show = character.class == crate::data::Class::Druid && form != crate::data::abilities::Form::Own;
        let want = if show { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
        for c in children.iter() {
            if let Ok(mut t) = lock_texts.get_mut(c) {
                if t.0 != form.name() {
                    put(&mut t, form.name().to_string());
                }
            }
        }
    }
    for (si, mut img) in &mut slot_icons {
        let ab = bar[si.0];
        let key = ab.map(|a| (a, !character.knows(a)));
        if cache.slot_ab[si.0] != key || img.image == Handle::default() {
            cache.slot_ab[si.0] = key;
            img.image = match ab {
                Some(a) => {
                    let d = def(a);
                    icons.ability(&mut images, d, !character.knows(d.id))
                }
                None => icons.get(&mut images, crate::data::abilities::Glyph::Ring, Color::srgb(0.2, 0.2, 0.25), true),
            };
        }
        // usability tint
        let mut col = Color::WHITE;
        if let Some(a) = ab {
            let d = def(a);
            if d.level <= character.level {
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
                if caster.casting.as_ref().is_some_and(|c| c.ab == a) {
                    col = Color::srgb(1.3, 1.2, 0.8);
                }
            }
        }
        img.color = col;
    }
    for (sc, mut n) in &mut cds {
        let frac = match bar[sc.0] {
            Some(a) if def(a).level <= character.level => {
                let cd = caster.cd(a);
                let total = crate::combat::abilities::effective_cooldown(&character, a);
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
        n.height = percent(frac * 92.0);
    }
    for (st, mut t) in &mut cd_texts {
        let shown: String = match bar[st.0] {
            Some(a) if caster.cd(a) > 0.0 => {
                let cd = caster.cd(a);
                if cd > 10.0 { format!("{:.0}", cd) } else { crate::util::dec1(cd) }
            }
            _ => String::new(),
        };
        put(&mut t, shown);
    }
    // (Emberdawn: a place without a skill the hero can use yet is not shown at all, nor a ring with none in it)
    let mut ring_used = [false; 3];
    for (sl, children, parent) in &locks {
        let usable = bar[sl.0].is_some_and(|a| def(a).level <= character.level && character.knows(a));
        if usable {
            ring_used[(sl.0 / 4).min(2)] = true;
        }
        if let Ok(mut v) = slot_vis.get_mut(parent.parent()) {
            let want = if usable { Visibility::Inherited } else { Visibility::Hidden };
            if *v != want {
                *v = want;
            }
        }
        for c in children.iter() {
            if let Ok(mut t) = lock_texts.get_mut(c) {
                let shown: String = match bar[sl.0] {
                    Some(a) if def(a).level > character.level => format!("Stufe {}", def(a).level),
                    Some(a) if !character.knows(a) => "Talent".to_string(),
                    _ => String::new(),
                };
                put(&mut t, shown);
            }
        }
    }
    let lt = controls.pressed(Btn::LT);
    let rb = controls.pressed(Btn::RB);
    let held = if rb { 2 } else if lt { 1 } else { 0 };
    for (c, mut tf, mut n) in &mut clusters {
        let want = if c.0 == 0 || ring_used[c.0.min(2)] { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
        let active = c.0 == held;
        tf.scale = Vec2::splat(if active { 1.06 } else { 0.9 });
        n.margin = UiRect::bottom(px(if active { 6.0 } else { 0.0 }));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_cast_util(
    character: Res<Character>,
    player: Query<&Caster, With<Player>>,
    mut cast_bar: Query<&mut Node, (With<CastBar>, Without<CastFill>)>,
    mut cast_fill: Query<&mut Node, (With<CastFill>, Without<CastBar>)>,
    mut cast_text: Query<&mut Text, With<CastText>>,
    gathering: Res<Gathering>,
    potion_cd: Res<crate::loot::PotionCooldown>,
    mover: Query<&crate::player::Mover, With<Player>>,
    mut util_icons: Query<(&mut ImageNode, Option<&UtilDodge>, Option<&UtilPotion>, Has<UtilMount>), (Without<SlotIcon>,)>,
    mut util_texts: Query<(&UtilText, &mut Text), Without<CastText>>,
) {
    let Ok(caster) = player.single() else { return };
    // cast bar (spells or gathering)
    let (show, frac, label) = if let Some(c) = &caster.casting {
        let frac = if c.channel { 1.0 - c.elapsed / c.cast_time } else { c.elapsed / c.cast_time };
        (true, frac, def(c.ab).name.to_string())
    } else if gathering.node.is_some() {
        (true, gathering.t / gathering.max.max(0.01), gathering.label.clone())
    } else if let Ok(mv) = mover.single() {
        if mv.mount_cast > 0.0 {
            {
                let m = crate::data::mounts::active(&character);
                (true, 1.0 - mv.mount_cast / m.call, format!("{} rufen", m.name))
            }
        } else {
            (false, 0.0, String::new())
        }
    } else {
        (false, 0.0, String::new())
    };
    for mut n in &mut cast_bar {
        n.display = if show { Display::Flex } else { Display::None };
    }
    for mut n in &mut cast_fill {
        set_width(&mut n, frac);
    }
    for mut t in &mut cast_text {
        put(&mut t, label.clone());
    }
    // utility
    let dodge_cd = mover.single().map(|m| m.dodge_cd).unwrap_or(0.0);
    let count = |kind: crate::data::items::Consumable| -> u32 {
        character.bag.iter().flatten().filter(|i| i.kind == crate::data::items::ItemKind::Use(kind)).map(|i| i.count).sum()
    };
    let mounted = mover.single().is_ok_and(|m| m.mounted || m.mount_cast > 0.0);
    for (mut img, dodge, pot, steed) in &mut util_icons {
        if steed {
            img.color = if !character.has_mount {
                Color::srgba(0.55, 0.55, 0.6, 0.8)
            } else if mounted {
                Color::srgb(1.0, 0.82, 0.45)
            } else {
                Color::WHITE
            };
        } else if dodge.is_some() {
            img.color = if dodge_cd > 0.0 { Color::srgb(0.4, 0.4, 0.45) } else { Color::WHITE };
        } else if pot.is_some() {
            img.color = if potion_cd.0 > 0.0 { Color::srgb(0.4, 0.4, 0.45) } else { Color::WHITE };
        }
    }
    for (u, mut t) in &mut util_texts {
        let shown: String = match u.0 {
            0 => if dodge_cd > 0.0 { format!("{:.0}", dodge_cd.ceil()) } else { String::new() },
            1 => format!("{}", count(crate::data::items::Consumable::HealthPotion)),
            _ => format!("{}", count(crate::data::items::Consumable::ResourcePotion)),
        };
        put(&mut t, shown);
    }
}

fn update_xp(character: Res<Character>, mut fill: Query<&mut Node, With<XpFill>>, mut t: Query<&mut Text, With<XpText>>) {
    let need = xp_to_next(character.level);
    let pneed = crate::progression::paragon_need(character.paragon);
    let frac = if character.level >= MAX_LEVEL { (character.xp as f32 / pneed as f32).min(1.0) } else { character.xp as f32 / need as f32 };
    for mut n in &mut fill {
        set_width(&mut n, frac);
    }
    for mut tx in &mut t {
        tx.0 = if character.level >= MAX_LEVEL {
            format!("Stufe {} · Glutstufe {}   ·   {} / {} EP   ·   {}", character.level, character.paragon, character.xp, pneed, money_str(character.gold))
        } else {
            format!("Stufe {}   ·   {} / {} EP   ·   {}", character.level, character.xp, need, money_str(character.gold))
        };
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_minimap(
    mut commands: Commands,
    time: Res<Time<Real>>,
    player: Query<(&Transform, &crate::player::Mover), With<Player>>,
    mut img: Query<&mut ImageNode, With<MiniMapImage>>,
    mut icons_root: Query<(Entity, &mut Node), With<MiniMapIcons>>,
    mut arrow: Query<&mut UiTransform, With<MiniArrow>>,
    mut zone_label: Query<&mut Text, With<ZoneLabel>>,
    zone: Res<CurrentZone>,
    enemies: Query<(&Transform, &Unit), (With<Enemy>, Without<Player>)>,
    npcs: Query<(&Transform, &NpcTag), Without<Player>>,
    nodes: Query<(&Transform, &GatherNode), Without<Player>>,
    character: Res<Character>,
    mut cache: ResMut<HudCache>,
    ga: Res<GameAssets>,
    run: Option<Res<crate::dungeon::Run>>,
    rifts: Res<crate::events::Rifts>,
) {
    let Ok((ptf, mv)) = player.single() else { return };
    let p = ptf.translation;
    let in_crypt = p.x > 1200.0;
    let dungeon = crate::data::dungeons::at(Vec2::new(p.x, p.z));
    // map texture: 512 px for 1024 m => 0.5 px/m; show 180 m around the player
    let span_m = 180.0;
    let px_per_m = crate::world::MAP_PX as f32 / (WORLD_HALF * 2.0);
    let cx = (p.x + WORLD_HALF) * px_per_m;
    let cz = (p.z + WORLD_HALF) * px_per_m;
    let half = span_m * 0.5 * px_per_m;
    for mut i in &mut img {
        i.rect = Some(Rect::new(cx - half, cz - half, cx + half, cz + half));
        i.color = if in_crypt { Color::srgb(0.112, 0.092, 0.078) } else { Color::WHITE };
    }
    for mut a in &mut arrow {
        a.rotation = Rot2::radians(-mv.yaw + std::f32::consts::PI);
    }
    // (in a dungeon: its own name, not the crypt's)
    let zone_name = crate::data::dungeons::at(Vec2::new(p.x, p.z)).map(|d| d.name).unwrap_or(zone.0.name());
    for mut t in &mut zone_label {
        if t.0 != zone_name {
            put(&mut t, zone_name.to_string());
        }
    }
    let size = MINI;
    // (the marks are laid anew five times a second; between, they slide with the map every frame, so that they keep
    // to their places on it instead of jumping after it)
    let Ok((root, mut root_node)) = icons_root.single_mut() else { return };
    let slide = (cache.minimap_at - Vec2::new(p.x, p.z)) / span_m * size;
    root_node.left = px(slide.x);
    root_node.top = px(slide.y);
    cache.minimap_t -= time.delta_secs();
    if cache.minimap_t > 0.0 {
        return;
    }
    cache.minimap_t = 0.2;
    cache.minimap_at = Vec2::new(p.x, p.z);
    root_node.left = px(0.0);
    root_node.top = px(0.0);
    commands.entity(root).despawn_related::<Children>();
    let to_ui = |w: Vec3| -> Option<Vec2> {
        let d = Vec2::new(w.x - p.x, w.z - p.z) / span_m * size;
        if d.x.abs() > size * 0.56 || d.y.abs() > size * 0.56 {
            None
        } else {
            Some(Vec2::new(size * 0.5 + d.x, size * 0.5 + d.y))
        }
    };
    commands.entity(root).with_children(|r| {
        let dot = |r: &mut ChildSpawnerCommands, at: Vec2, s: f32, c: Color| {
            r.spawn((
                Node { position_type: PositionType::Absolute, left: px(at.x - s * 0.5), top: px(at.y - s * 0.5), width: px(s), height: px(s), border_radius: BorderRadius::MAX, border: UiRect::all(px(1)), ..default() },
                BackgroundColor(c),
                BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.6)),
            ));
        };
        // in a dungeon: its halls and ways, the room the hero is in a little brighter, its masters where they wait
        if let Some(dd) = dungeon {
            let here = dd.room_at(Vec2::new(p.x - dd.origin.x, p.z - dd.origin.z)).map(|r| (r.x0, r.z0));
            for room in dd.rooms {
                let c = dd.world(room.centre());
                let rel = Vec2::new(c.x - p.x, c.z - p.z) / span_m * size;
                let half = room.size() / span_m * size * 0.5;
                if rel.x.abs() > size * 0.5 + half.x || rel.y.abs() > size * 0.5 + half.y {
                    continue;
                }
                let lit = here == Some((room.x0, room.z0));
                r.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(size * 0.5 + rel.x - half.x),
                        top: px(size * 0.5 + rel.y - half.y),
                        width: px(half.x * 2.0),
                        height: px(half.y * 2.0),
                        border: UiRect::all(px(1)),
                        ..default()
                    },
                    BackgroundColor(if lit { Color::srgba(0.62, 0.55, 0.48, 0.95) } else { Color::srgba(0.42, 0.37, 0.36, 0.9) }),
                    BorderColor::all(Color::srgba(0.85, 0.75, 0.55, 0.5)),
                    Pickable::IGNORE,
                ));
            }
            // (the way out)
            if let Some(at) = to_ui(dd.world(dd.start)) {
                dot(r, at, 9.0, Color::srgb(0.5, 0.85, 1.0));
            }
            for (i, (_, at)) in dd.bosses.iter().enumerate() {
                let slain = run.as_ref().is_some_and(|r| r.id == dd.id && r.killed[i]);
                if let Some(ui) = to_ui(dd.world(*at)) {
                    r.spawn((
                        Node { position_type: PositionType::Absolute, left: px(ui.x - 7.0), top: px(ui.y - 10.0), ..default() },
                        text(&ga, "◆", FontKind::Bold, 15.0, if slain { Color::srgb(0.55, 0.55, 0.55) } else { Color::srgb(1.0, 0.35, 0.3) }),
                        TextShadow { offset: Vec2::new(1.0, 1.0), color: Color::BLACK },
                    ));
                }
            }
        }
        // quest areas
        // (round where the open objectives really are: the camps, spots and places that serve them; none in a dungeon)
        for aq in character.quests.iter().filter(|_| !in_crypt) {
            for (c, rad) in crate::quests::objective_areas(&character, aq.id) {
                // (c is on the ground's plane, x and z: the hero's z, not his height)
                let rel = Vec2::new(c.x - p.x, c.y - p.z) / span_m * size;
                let rr = (rad / span_m * size).max(6.0);
                let at = Vec2::new(size * 0.5 + rel.x, size * 0.5 + rel.y);
                // (the whole circle, if any of it is on the map: the map's frame cuts it off at its edge)
                if rel.x.abs() < size * 0.5 + rr + 8.0 && rel.y.abs() < size * 0.5 + rr + 8.0 {
                    let tracked = character.tracked == Some(aq.id);
                    r.spawn((
                        Node { position_type: PositionType::Absolute, left: px(at.x - rr), top: px(at.y - rr), width: px(rr * 2.0), height: px(rr * 2.0), border_radius: BorderRadius::MAX, border: UiRect::all(px(1.5)), ..default() },
                        BackgroundColor(Color::srgba(1.0, 0.8, 0.2, if tracked { 0.12 } else { 0.04 })),
                        BorderColor::all(Color::srgba(1.0, 0.85, 0.3, if tracked { 0.75 } else { 0.4 })),
                        Pickable::IGNORE,
                    ));
                }
            }
        }
        // (Emberdawn 2.0: an open ember rift, at the map's edge when it is farther off)
        if let Some(rp) = crate::events::open_rift(&rifts) {
            let d = Vec2::new(rp.x - p.x, rp.z - p.z) / span_m * size;
            let edge = size * 0.46;
            let d = if d.x.abs() > edge || d.y.abs() > edge { d * (edge / d.x.abs().max(d.y.abs())) } else { d };
            dot(r, Vec2::splat(size * 0.5) + d, 11.0, Color::srgb(1.0, 0.55, 0.1));
        }
        for (t, u) in &enemies {
            if u.dead {
                continue;
            }
            if let Some(at) = to_ui(t.translation) {
                let s = if matches!(u.rank, Rank::Boss | Rank::Elite | Rank::Rare) { 8.0 } else { 5.0 };
                dot(r, at, s, if u.in_combat() { Color::srgb(1.0, 0.25, 0.2) } else { Color::srgb(0.85, 0.3, 0.25) });
            }
        }
        for (t, n) in &nodes {
            if !n.active {
                continue;
            }
            let relevant = character.quests.iter().any(|aq| quests::def(aq.id).objs.iter().any(|o| matches!(o, Obj::Gather { node, .. } if *node == n.kind)));
            if relevant {
                if let Some(at) = to_ui(t.translation) {
                    dot(r, at, 6.0, Color::srgb(1.0, 0.9, 0.3));
                }
            } else if let Some(m) = n.kind.material() {
                // (crafting spots: herbs green, ore orange, wood brown)
                if let Some(at) = to_ui(t.translation) {
                    let col = match m.kind() {
                        crate::data::crafting::MatKind::Herb => Color::srgb(0.45, 0.95, 0.45),
                        crate::data::crafting::MatKind::Ore => Color::srgb(1.0, 0.62, 0.3),
                        _ => Color::srgb(0.72, 0.5, 0.3),
                    };
                    dot(r, at, 4.5, col);
                }
            }
        }
        for (t, tag) in &npcs {
            if let Some(at) = to_ui(t.translation) {
                let ready = !crate::quests::turnins(&character, tag.0).is_empty();
                let offer = !crate::quests::offers(&character, tag.0).is_empty();
                if ready || offer {
                    r.spawn((
                        Node { position_type: PositionType::Absolute, left: px(at.x - 5.0), top: px(at.y - 10.0), ..default() },
                        text(&ga, if ready { "?" } else { "!" }, FontKind::Bold, 16.0, Color::srgb(1.0, 0.85, 0.2)),
                    ));
                } else {
                    dot(r, at, 5.0, Color::srgb(0.4, 0.9, 0.4));
                }
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
/// Where the tracked quest wants the player to go (turn-in NPC when done, else the quest area).
pub fn quest_target(c: &Character) -> Option<(Vec2, &'static str)> {
    let q = c.tracked.or_else(|| c.quests.first().map(|a| a.id))?;
    let d = quests::def(q);
    if crate::quests::objectives_done(c, q) {
        let n = crate::data::npcs::def(d.turnin);
        return Some((crate::data::npcs::pos(n.id), n.name));
    }
    // talk objectives point at the npc
    for o in d.objs {
        if let Obj::Talk { npc, .. } = o {
            let n = crate::data::npcs::def(*npc);
            return Some((crate::data::npcs::pos(n.id), n.name));
        }
    }
    // (else where the first open objective is really done)
    crate::quests::objective_areas(c, q).first().map(|(p, _)| (*p, d.name)).or(d.area.map(|(p, _)| (p, d.name)))
}

fn update_quest_pointer(
    character: Res<Character>,
    player: Query<&Transform, With<Player>>,
    mut q: Query<(&mut Node, &mut UiTransform), With<QuestPointer>>,
) {
    let Ok(ptf) = player.single() else { return };
    let Ok((mut n, mut tf)) = q.single_mut() else { return };
    let Some((target, _)) = quest_target(&character) else {
        n.display = Display::None;
        return;
    };
    if ptf.translation.x > 1200.0 {
        n.display = Display::None;
        return;
    }
    n.display = Display::Flex;
    let span_m = 180.0;
    let size = MINI;
    let d = Vec2::new(target.x - ptf.translation.x, target.y - ptf.translation.z) / span_m * size;
    let lim = size * 0.44;
    let k = (lim / d.x.abs().max(d.y.abs()).max(0.001)).min(1.0);
    let at = Vec2::new(size * 0.5, size * 0.5) + d * k;
    n.left = px(at.x - 9.0);
    n.top = px(at.y - 9.0);
    let s = if k < 1.0 { 1.0 } else { 1.25 };
    tf.scale = Vec2::splat(s);
}

/// The phone's quest tracker is folded to its head.
#[derive(Resource, Default)]
pub struct TrackerFold(pub bool);

/// The quests as the tracker lists them: the tracked one first.
fn tracker_order(c: &Character) -> Vec<quests::Q> {
    let mut list: Vec<_> = c.quests.iter().map(|a| a.id).collect();
    if let Some(t) = c.tracked {
        if let Some(i) = list.iter().position(|x| *x == t) {
            let q = list.remove(i);
            list.insert(0, q);
        }
    }
    list
}

/// Taps on the phone's quest tracker: its head folds it, a quest is tracked, the tracked one opens the quest log.
#[allow(clippy::too_many_arguments)]
fn tracker_taps(
    mut taps: MessageReader<crate::touch::Tap>,
    mut fold: ResMut<TrackerFold>,
    mut ch: ResMut<Character>,
    mut ms: ResMut<crate::ui::menu::MenuState>,
    state: Res<State<PlayState>>,
    mut next: ResMut<NextState<PlayState>>,
    mut sfx: MessageWriter<crate::audio::Sfx>,
) {
    for t in taps.read() {
        if t.scope != crate::touch::TapScope::Tracker || *state.get() != PlayState::World {
            continue;
        }
        if t.index == 0 {
            fold.0 = !fold.0;
            sfx.write(crate::audio::Sfx::ui("ui_tab"));
            continue;
        }
        let Some(q) = tracker_order(&ch).get(t.index - 1).copied() else { continue };
        if t.index == 1 {
            crate::ui::menu::open_quest_log(&mut ms, &ch, q);
            next.set(PlayState::Menu);
            sfx.write(crate::audio::Sfx::ui("ui_open"));
        } else {
            ch.tracked = Some(q);
            sfx.write(crate::audio::Sfx::ui("ui_confirm"));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn update_tracker(
    fold: Res<TrackerFold>,
    mut commands: Commands,
    ga: Res<GameAssets>,
    root: Query<Entity, With<Tracker>>,
    mut cache: ResMut<HudCache>,
    mut controls: ResMut<Controls>,
    state: Res<State<PlayState>>,
    mut ch: ResMut<Character>,
    player: Query<&Transform, With<Player>>,
    mut dist_t: Local<f32>,
    time: Res<Time<Real>>,
    clocks: Res<crate::quest_tasks::CourierClocks>,
) {
    let ppos = player.single().ok().map(|t| t.translation);
    *dist_t += time.delta_secs();
    let force = *dist_t > 1.0;
    if force {
        *dist_t = 0.0;
    }
    // cycle tracked quest with d-pad left/right
    // (not with LT held: LT and left or right change the bar)
    if *state.get() == PlayState::World && !ch.quests.is_empty() && !controls.pressed(Btn::LT) {
        let dir = if controls.take(Btn::Right) { 1 } else if controls.take(Btn::Left) { -1 } else { 0 };
        if dir != 0 {
            let ids: Vec<_> = ch.quests.iter().map(|a| a.id).collect();
            let cur = ch.tracked.and_then(|t| ids.iter().position(|x| *x == t)).unwrap_or(0) as i32;
            let n = ids.len() as i32;
            ch.tracked = Some(ids[((cur + dir).rem_euclid(n)) as usize]);
        }
    }
    let character: &Character = ch.bypass_change_detection();
    let phone = crate::platform::is_phone();
    let rev = {
        let mut h: u64 = character.tracked.map(|q| q as u64 + 1).unwrap_or(0) ^ if fold.0 { 0x9e37_79b9 } else { 0 };
        for aq in &character.quests {
            h = h.wrapping_mul(131).wrapping_add(aq.id as u64);
            for (i, _) in aq.progress.iter().enumerate() {
                h = h.wrapping_mul(17).wrapping_add(crate::quests::objective_progress(&character, aq.id, i) as u64);
            }
        }
        h
    };
    if rev == cache.tracker_rev && !force {
        return;
    }
    cache.tracker_rev = rev;
    let Ok(root) = root.single() else { return };
    commands.entity(root).despawn_related::<Children>();
    let list = tracker_order(character);
    commands.entity(root).with_children(|r| {
        if phone {
            if list.is_empty() {
                return;
            }
            // (the head: how many quests, and a tap folds or unfolds the list)
            r.spawn((
                Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(10), padding: UiRect::axes(px(16), px(8)), border_radius: BorderRadius::all(px(18)), border: UiRect::all(px(1.5)), ..default() },
                BackgroundColor(Color::srgba(0.096, 0.079, 0.067, 0.9)),
                BorderColor::all(GOLD.with_alpha(0.65)),
                crate::touch::Tappable::Choose(crate::touch::TapScope::Tracker, 0),
            ))
            .with_children(|h| {
                h.spawn(text(&ga, format!("Quests  {}", list.len()), FontKind::Bold, 16.0, GOLD_HI));
                h.spawn(text(&ga, if fold.0 { "◀" } else { "▼" }, FontKind::Bold, 18.0, PARCH));
            });
            if fold.0 {
                return;
            }
        }
        for (idx, q) in list.iter().take(if phone { 3 } else { 4 }).enumerate() {
            let d = quests::def(*q);
            let ready = crate::quests::objectives_done(&character, *q);
            let tracked = idx == 0;
            let mut e = r.spawn((
                Node { flex_direction: FlexDirection::Column, align_items: AlignItems::End, padding: UiRect::axes(px(10), px(6)), border_radius: BorderRadius::all(px(8)), row_gap: px(1), ..default() },
                BackgroundColor(if tracked { INDIGO_SOFT } else { Color::srgba(0.04, 0.03, 0.08, if phone { 0.7 } else { 0.45 }) }),
            ));
            if phone {
                e.insert(crate::touch::Tappable::Choose(crate::touch::TapScope::Tracker, idx + 1));
            }
            e.with_children(|qn| {
                let mut title = if d.story { format!("◆ {}", d.name) } else if d.daily { format!("{} (täglich)", d.name) } else { d.name.to_string() };
                if tracked {
                    if let (Some((t, _)), Some(pp)) = (quest_target(character), ppos) {
                        if pp.x < 1200.0 {
                            title = format!("{title}  ·  {:.0} m", t.distance(Vec2::new(pp.x, pp.z)));
                        }
                    }
                }
                qn.spawn(text(&ga, title, FontKind::Bold, if tracked { 16.0 } else { 14.0 } + if phone { 1.0 } else { 0.0 }, if ready { GREEN } else { GOLD_HI }));
                if ready {
                    let who = crate::data::npcs::def(d.turnin).name;
                    qn.spawn(text(&ga, format!("Zurück zu {who}"), FontKind::Ui, 13.0, PARCH));
                } else if tracked || (idx < 2 && !phone) {
                    for (i, o) in d.objs.iter().enumerate() {
                        let n = crate::quests::objective_progress(&character, *q, i);
                        let max = o.count();
                        let mut line = if max > 1 { format!("{}  {}/{}", o.label(), n, max) } else { o.label().to_string() };
                        if let (Obj::Courier { .. }, Some(left)) = (o, clocks.0.get(q)) {
                            let s = left.max(0.0) as u32;
                            line = format!("{line}  ◆ {}:{:02}", s / 60, s % 60);
                        }
                        qn.spawn(text(&ga, line, FontKind::Ui, 13.0, if n >= max { MUTED } else { PARCH }));
                    }
                }
            });
        }
        if phone && list.len() > 1 {
            r.spawn((text(&ga, "Antippen: verfolgen", FontKind::Ui, 13.0, PARCH_DIM), over_world()));
        } else if !phone && character.quests.len() > 1 {
            r.spawn((text(&ga, "← → Quest wechseln", FontKind::Ui, 12.0, PARCH_DIM), over_world()));
        }
    });
}

fn update_prompt(
    prompt: Res<InteractPrompt>,
    mut root: Query<&mut Node, With<PromptRoot>>,
    mut t: Query<&mut Text, With<PromptText>>,
    state: Res<State<PlayState>>,
) {
    let show = prompt.label.is_some() && *state.get() == PlayState::World;
    for mut n in &mut root {
        n.display = if show { Display::Flex } else { Display::None };
    }
    if let Some(l) = &prompt.label {
        for mut tx in &mut t {
            tx.0 = l.clone();
        }
    }
}

// ---------------------------------------------------------------- toasts

/// A boss's shout in the log.
#[derive(Component)]
struct YellLine;

#[allow(clippy::too_many_arguments)]
fn show_toasts(
    mut commands: Commands,
    mut toasts: MessageReader<Toast>,
    ga: Res<GameAssets>,
    mut icons: ResMut<Icons>,
    mut images: ResMut<Assets<Image>>,
    banner: Query<Entity, With<BannerArea>>,
    error: Query<Entity, With<ErrorArea>>,
    progress: Query<Entity, With<ProgressArea>>,
    loot: Query<Entity, With<LootArea>>,
    log: Query<Entity, With<LogArea>>,
    mut cache: ResMut<HudCache>,
    mut sfx: MessageWriter<crate::audio::Sfx>,
    kids: Query<&Children>,
    yells: Query<Entity, With<YellLine>>,
    real: Res<Time<Real>>,
) {
    // (Emberdawn 2.0: each column keeps only so many lines; the oldest goes first, so a burst of news never runs over
    // the bars and the map)
    let mut added: Vec<(Entity, usize)> = Vec::new();
    let mut make_room = |commands: &mut Commands, area: Entity, keep: usize| {
        let new = match added.iter_mut().find(|(e, _)| *e == area) {
            Some((_, n)) => {
                *n += 1;
                *n
            }
            None => {
                added.push((area, 1));
                1
            }
        };
        if let Ok(ch) = kids.get(area) {
            let over = (ch.len() + new).saturating_sub(keep);
            for c in ch.iter().take(over) {
                commands.entity(c).try_despawn();
            }
        }
    };
    // (Emberdawn 3.0: of a burst within one frame only the newest that fit a column are shown at all)
    let column = |k: &ToastKind| match k {
        ToastKind::Progress | ToastKind::QuestReady | ToastKind::Discover | ToastKind::QuestDone { .. } => Some((0usize, 3usize)),
        ToastKind::LootGold(_) | ToastKind::LootItem { .. } => Some((1, 4)),
        ToastKind::Yell { .. } | ToastKind::Emote | ToastKind::Info => Some((2, 4)),
        _ => None,
    };
    let all: Vec<&Toast> = toasts.read().collect();
    let mut skip = [0usize; 3];
    for t in &all {
        if let Some((c, _)) = column(&t.kind) {
            skip[c] += 1;
        }
    }
    for (c, keep) in [(0, 3), (1, 4), (2, 4)] {
        skip[c] = skip[c].saturating_sub(keep);
    }
    for t in all {
        if let Some((c, _)) = column(&t.kind) {
            if skip[c] > 0 {
                skip[c] -= 1;
                continue;
            }
        }
        match &t.kind {
            ToastKind::Banner { subtitle } => {
                // (6.0: a boss's last shout does not stand over the banner of its fall)
                if t.text.ends_with("bezwungen") {
                    for e in &yells {
                        commands.entity(e).try_despawn();
                    }
                }
                cache.banners.push((t.text.clone(), subtitle.clone(), GOLD_HI, 4.0))
            }
            ToastKind::Zone { levels } => cache.banners.push((t.text.clone(), levels.clone(), PARCH, 3.5)),
            ToastKind::Boss => {
                cache.banners.push((t.text.clone(), "Bossgegner".into(), Color::srgb(1.0, 0.45, 0.25), 2.5));
            }
            ToastKind::Error => {
                if let Ok(e) = error.single() {
                    commands.entity(e).despawn_related::<Children>();
                    commands.entity(e).with_children(|p| {
                        p.spawn((text(&ga, t.text.clone(), FontKind::Bold, 18.0, Color::srgb(1.0, 0.35, 0.3)), Fading { life: 0.0, max: 2.0, rise: 0.0 }));
                    });
                }
            }
            ToastKind::Progress | ToastKind::QuestReady | ToastKind::Discover | ToastKind::QuestDone { .. } => {
                if let Ok(e) = progress.single() {
                    let (msg, col, size) = match &t.kind {
                        ToastKind::QuestReady => (t.text.clone(), GREEN, 18.0),
                        ToastKind::Discover => (format!("Entdeckt: {}", t.text), GOLD_HI, 20.0),
                        ToastKind::QuestDone { xp, gold } => {
                            let mut s = format!("Quest abgeschlossen: {}", t.text);
                            if *xp > 0 {
                                s.push_str(&format!("   +{xp} EP"));
                            }
                            if *gold > 0 {
                                s.push_str(&format!("   +{}", money_str(*gold)));
                            }
                            (s, GOLD_HI, 20.0)
                        }
                        _ => (t.text.clone(), PARCH, 17.0),
                    };
                    make_room(&mut commands, e, 3);
                    commands.entity(e).with_children(|p| {
                        p.spawn((text(&ga, msg, FontKind::Bold, size, col), Fading { life: 0.0, max: 3.5, rise: 0.0 }));
                    });
                }
            }
            ToastKind::LootGold(_) | ToastKind::LootItem { .. } => {
                if let Ok(e) = loot.single() {
                    make_room(&mut commands, e, 4);
                    commands.entity(e).with_children(|p| {
                        p.spawn((
                            Node { flex_direction: FlexDirection::Row, column_gap: px(8), align_items: AlignItems::Center, padding: UiRect::axes(px(10), px(4)), border_radius: BorderRadius::all(px(14)), ..default() },
                            BackgroundColor(INDIGO_SOFT),
                            Fading { life: 0.0, max: 4.0, rise: 0.0 },
                        ))
                        .with_children(|row| match &t.kind {
                            ToastKind::LootItem { rarity, count, glyph } => {
                                row.spawn((ImageNode::new(icons.get(&mut images, *glyph, rarity.color(), false)), Node { width: px(28), height: px(28), ..default() }));
                                let s = if *count > 1 { format!("{} ×{}", t.text, count) } else { t.text.clone() };
                                row.spawn(text(&ga, s, FontKind::Bold, 16.0, rarity.color()));
                            }
                            _ => {
                                row.spawn(text(&ga, format!("+ {}", t.text), FontKind::Bold, 16.0, GOLD_HI));
                            }
                        });
                    });
                }
            }
            ToastKind::Yell { speaker } => {
                let (line, now) = (format!("{speaker}: {}", t.text), real.elapsed_secs());
                if cache.last_yell.0 == line && now - cache.last_yell.1 < 3.0 {
                    continue;
                }
                cache.last_yell = (line, now);
                if let Ok(e) = log.single() {
                    make_room(&mut commands, e, 4);
                    commands.entity(e).with_children(|p| {
                        p.spawn((text(&ga, format!("{speaker} schreit: {}", t.text), FontKind::Bold, 16.0, Color::srgb(1.0, 0.4, 0.3)), YellLine, Fading { life: 0.0, max: 6.0, rise: 0.0 }));
                    });
                }
                sfx.write(crate::audio::Sfx::ui("ui_open"));
            }
            ToastKind::Emote | ToastKind::Info => {
                if let Ok(e) = log.single() {
                    let col = if matches!(t.kind, ToastKind::Emote) { Color::srgb(1.0, 0.7, 0.42) } else { PARCH };
                    make_room(&mut commands, e, 4);
                    commands.entity(e).with_children(|p| {
                        p.spawn((text(&ga, t.text.clone(), FontKind::Body, 16.0, col), over_world(), Fading { life: 0.0, max: 8.0, rise: 0.0 }));
                    });
                }
            }
        }
    }
}

fn update_banners(mut commands: Commands, time: Res<Time<Real>>, mut cache: ResMut<HudCache>, banner: Query<Entity, With<BannerArea>>, ga: Res<GameAssets>) {
    cache.banner_t -= time.delta_secs();
    if cache.banner_t > 0.0 || cache.banners.is_empty() {
        return;
    }
    let (title, sub, col, dur) = cache.banners.remove(0);
    cache.banner_t = dur;
    if let Ok(e) = banner.single() {
        commands.entity(e).despawn_related::<Children>();
        commands.entity(e).with_children(|p| {
            p.spawn((
                // (on a dark band of its own, readable over any ground or crowd)
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(2),
                    padding: UiRect::axes(px(28), px(8)),
                    border_radius: BorderRadius::all(px(18)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.048, 0.039, 0.034, 0.62)),
                Fading { life: 0.0, max: dur, rise: 0.0 },
                UiTransform::default(),
            ))
            .with_children(|b| {
                b.spawn((text(&ga, title, FontKind::Title, 40.0, col), TextShadow { offset: Vec2::new(2.0, 2.0), color: Color::srgba(0.0, 0.0, 0.0, 0.8) }));
                if !sub.is_empty() {
                    b.spawn((text(&ga, sub, FontKind::Body, 20.0, PARCH), TextShadow { offset: Vec2::new(1.0, 1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.8) }));
                }
            });
        });
    }
}

#[allow(clippy::type_complexity)]
fn fade_items(mut commands: Commands, time: Res<Time<Real>>, mut q: Query<(Entity, &mut Fading, Option<&mut TextColor>, Option<&mut BackgroundColor>, Option<&mut UiTransform>, Option<&mut TextShadow>)>) {
    for (e, mut f, tc, bg, tf, shadow) in &mut q {
        f.life += time.delta_secs();
        if f.life >= f.max {
            commands.entity(e).try_despawn();
            continue;
        }
        let t = f.life / f.max;
        let a = if t < 0.08 { t / 0.08 } else if t > 0.75 { (1.0 - t) / 0.25 } else { 1.0 };
        if let Some(mut c) = tc {
            c.0 = c.0.with_alpha(a);
        }
        if let Some(mut sh) = shadow {
            sh.color = sh.color.with_alpha(0.95 * a);
        }
        if let Some(mut b) = bg {
            if b.0.alpha() > 0.001 {
                b.0 = b.0.with_alpha((a * 0.82).max(0.002));
            }
        }
        if let Some(mut tr) = tf {
            let pop = if t < 0.08 { 0.85 + 0.15 * crate::util::ease_out_back(t / 0.08) } else { 1.0 };
            tr.scale = Vec2::splat(pop);
            tr.translation = Val2::px(0.0, -f.rise * t);
        }
    }
}

// ---------------------------------------------------------------- floating combat text

fn damage_to_float(
    mut done: MessageReader<DamageDone>,
    mut out: MessageWriter<FloatText>,
    player: Query<Entity, With<Player>>,
    pets: Query<Entity, With<Pet>>,
    units: Query<(&GlobalTransform, &Unit)>,
    settings: Res<Settings>,
) {
    if !settings.damage_numbers {
        done.clear();
        return;
    }
    let Ok(pe) = player.single() else { return };
    for d in done.read() {
        if d.quiet {
            continue;
        }
        let Ok((t, u)) = units.get(d.dst) else { continue };
        let from_player = d.src == Some(pe) || d.src.is_some_and(|s| pets.get(s).is_ok());
        let pos = t.translation() + Vec3::Y * u.height;
        if d.kind == DmgKind::Heal {
            if d.dst == pe && d.amount >= 1.0 {
                out.write(FloatText { pos, text: format!("+{:.0}", d.amount), kind: FloatKind::Heal, crit: d.crit, color: Color::srgb(0.4, 1.0, 0.45) });
            }
            continue;
        }
        if d.dst == pe {
            if d.absorbed > 0.5 && d.amount < 0.5 {
                out.write(FloatText { pos, text: "Absorbiert".into(), kind: FloatKind::Absorb, crit: false, color: Color::srgb(0.6, 0.85, 1.0) });
            } else if d.amount >= 0.5 {
                out.write(FloatText { pos, text: format!("-{:.0}", d.amount), kind: FloatKind::DamageIn, crit: d.crit, color: Color::srgb(1.0, 0.3, 0.25) });
            }
        } else if from_player {
            let col = if d.school == School::Physical { if d.crit { Color::srgb(1.0, 0.85, 0.25) } else { Color::WHITE } } else { d.school.color() };
            out.write(FloatText { pos, text: if d.crit { format!("{:.0}!", d.amount) } else { format!("{:.0}", d.amount) }, kind: FloatKind::DamageOut, crit: d.crit, color: col });
        }
    }
}

fn spawn_floats(mut commands: Commands, mut msgs: MessageReader<FloatText>, ga: Res<GameAssets>, root: Query<Entity, With<HudRoot>>, mut rng: ResMut<Rng>) {
    let Ok(root) = root.single() else { return };
    for m in msgs.read() {
        let size = match (m.kind, m.crit) {
            (FloatKind::DamageOut, true) => 34.0,
            (FloatKind::DamageOut, false) => 22.0,
            (FloatKind::Xp, _) => 18.0,
            (_, true) => 26.0,
            _ => 20.0,
        };
        commands.entity(root).with_children(|r| {
            r.spawn((
                Node { position_type: PositionType::Absolute, left: px(-500), top: px(-500), ..default() },
                text(&ga, m.text.clone(), FontKind::Bold, size, m.color),
                TextShadow { offset: Vec2::new(1.5, 1.5), color: Color::srgba(0.0, 0.0, 0.0, 0.85) },
                Fct { world: m.pos, life: 0.0, max: if m.crit { 1.3 } else { 1.0 }, crit: m.crit, drift: rng.range(-30.0, 30.0) },
                UiTransform::default(),
            ));
        });
    }
}

fn update_floats(
    mut commands: Commands,
    time: Res<Time<Real>>,
    cam: Query<(&Camera, &GlobalTransform), (With<Camera3d>, Without<crate::coop::CoopCam>)>,
    mut q: Query<(Entity, &mut Fct, &mut Node, &mut TextColor, &mut UiTransform)>,
    ui_scale: Res<UiScale>,
) {
    let Ok((cam, ctf)) = cam.single() else { return };
    for (e, mut f, mut n, mut c, mut tf) in &mut q {
        f.life += time.delta_secs();
        if f.life >= f.max {
            commands.entity(e).try_despawn();
            continue;
        }
        let t = f.life / f.max;
        if let Ok(v) = cam.world_to_viewport(ctf, f.world) {
            let v = v / ui_scale.0;
            n.left = px(v.x + f.drift * t - 20.0);
            n.top = px(v.y - 70.0 * t - 10.0);
        }
        let pop = if t < 0.12 { 0.6 + 0.4 * crate::util::ease_out_back(t / 0.12) * if f.crit { 1.4 } else { 1.0 } } else if f.crit && t < 0.25 { 1.4 - (t - 0.12) / 0.13 * 0.4 } else { 1.0 };
        tf.scale = Vec2::splat(pop);
        c.0 = c.0.with_alpha(if t > 0.7 { (1.0 - t) / 0.3 } else { 1.0 });
    }
}

// ---------------------------------------------------------------- nameplates

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn nameplates(
    mut commands: Commands,
    ga: Res<GameAssets>,
    root: Query<Entity, With<HudRoot>>,
    cam: Query<(&Camera, &GlobalTransform), (With<Camera3d>, Without<crate::coop::CoopCam>)>,
    units: Query<(Entity, &GlobalTransform, &Unit, Option<&Enemy>, Option<&NpcTag>), Without<Player>>,
    player: Query<(&GlobalTransform, &Target), With<Player>>,
    mut plates: Query<(Entity, &Nameplate, &mut Node, &Children)>,
    mut fills: Query<&mut Node, (With<NpFill>, Without<Nameplate>)>,
    mut names: Query<(&mut Text, &mut TextColor), With<NpName>>,
    mut casts: Query<&mut Text, (With<NpCast>, Without<NpName>)>,
    kids: Query<&Children>,
    character: Res<Character>,
    ui_scale: Res<UiScale>,
    state: Res<State<PlayState>>,
) {
    let Ok(root) = root.single() else { return };
    let Ok((cam, ctf)) = cam.single() else { return };
    let Ok((ptf, target)) = player.single() else { return };
    let visible = *state.get() == PlayState::World || *state.get() == PlayState::Dead;
    let mut existing: HashMap<Entity, Entity> = HashMap::default();
    for (pe, np, ..) in &plates {
        existing.insert(np.unit, pe);
    }
    let mut keep: Vec<Entity> = Vec::new();
    for (e, gt, u, en, npc) in &units {
        let d = gt.translation().distance(ptf.translation());
        let is_target = target.0 == Some(e);
        let show = visible && !u.dead && match u.faction {
            // (Emberdawn: from above, a plate over every foe of a pack is a wall of text: a plain foe shows one only
            // when targeted or wounded, the strong ones always)
            Faction::Hostile => d < 40.0 && (is_target || u.rank >= Rank::Elite || (u.hp_frac() < 0.999 && d < 14.0)),
            Faction::Friendly => d < 18.0 && npc.is_some(),
            _ => d < 25.0,
        };
        if !show {
            continue;
        }
        let Ok(v) = cam.world_to_viewport(ctf, gt.translation() + Vec3::Y * (u.height + 0.5)) else { continue };
        let v = v / ui_scale.0;
        // (none under the top bar, the map or the list of masters)
        if v.y < 64.0 {
            continue;
        }
        keep.push(e);
        let col = match u.faction {
            Faction::Hostile => difficulty_color(u.level, character.level),
            Faction::Friendly => Color::srgb(0.5, 1.0, 0.5),
            _ => Color::srgb(0.6, 0.9, 1.0),
        };
        // (folk with a trade carry a longer title: wide enough that "Schmiedin Brunhild <Waffen & Rüstungen>" takes two
        // lines, not four)
        let width = if is_target { 130.0 } else if u.faction == Faction::Friendly { 170.0 } else { 96.0 };
        if let Some(pe) = existing.get(&e) {
            if let Ok((_, _, mut n, children)) = plates.get_mut(*pe) {
                n.left = px(v.x - width * 0.5);
                n.top = px(v.y - 24.0);
                n.width = px(width);
                for c in children.iter() {
                    if let Ok((mut t, mut tc)) = names.get_mut(c) {
                        let label = match (u.faction, npc) {
                            (Faction::Friendly, Some(tag)) => {
                                let d = crate::data::npcs::def(tag.0);
                                format!("{}\n<{}>", d.name, d.title)
                            }
                            _ => {
                                let r = match u.rank {
                                    Rank::Elite => " ◆",
                                    Rank::Boss => " ◆◆",
                                    Rank::Rare => " ◇",
                                    _ => "",
                                };
                                format!("{}{}  {}", u.name, r, u.level)
                            }
                        };
                        put(&mut t, label);
                        tc.0 = if is_target { GOLD_HI } else { col };
                    }
                    if let Ok(cc) = kids.get(c) {
                        for g in cc.iter() {
                            if let Ok(mut f) = fills.get_mut(g) {
                                set_width(&mut f, u.hp_frac());
                            }
                        }
                    }
                    if let Ok(mut ct) = casts.get_mut(c) {
                        put(&mut ct, en.and_then(|x| x.cast.as_ref()).map(|c| format!("» {} «", c.name)).unwrap_or_default());
                    }
                }
            }
        } else {
            let friendly = u.faction == Faction::Friendly;
            commands.entity(root).with_children(|r| {
                r.spawn((
                    Node { position_type: PositionType::Absolute, left: px(v.x - width * 0.5), top: px(v.y - 24.0), width: px(width), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(2), ..default() },
                    Nameplate { unit: e },
                ))
                .with_children(|p| {
                    p.spawn((text(&ga, "", FontKind::Bold, if friendly { 14.0 } else { 13.0 }, col), TextLayout::justify(Justify::Center), TextShadow { offset: Vec2::new(1.0, 1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.9) }, NpName));
                    if !friendly {
                        p.spawn((
                            Node { width: percent(100), height: px(7), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(3)), overflow: Overflow::clip(), ..default() },
                            BackgroundColor(HP_BG),
                            BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.8)),
                        ))
                        .with_children(|b| {
                            b.spawn((Node { width: percent(100), height: percent(100), ..default() }, BackgroundColor(if u.faction == Faction::Hostile { HP_FILL } else { GREEN }), NpFill));
                        });
                        p.spawn((text(&ga, "", FontKind::Bold, 12.0, Color::srgb(1.0, 0.7, 0.3)), NpCast));
                    }
                });
            });
        }
    }
    for (pe, np, ..) in &plates {
        if !keep.contains(&np.unit) {
            commands.entity(pe).try_despawn();
        }
    }
}

fn misc(
    time: Res<Time<Real>>,
    clock: Res<crate::pacing::FrameClock>,
    settings: Res<Settings>,
    mut fps: Query<&mut Text, With<FpsText>>,
    mut save_ind: ResMut<super::SaveIndicator>,
    mut save_t: Query<&mut Text, (With<SaveIcon>, Without<FpsText>)>,
    mut avg: Local<f32>,
    fade: Res<ScreenFade>,
) {
    let dt = time.delta_secs();
    *avg = *avg * 0.95 + dt * 0.05;
    for mut t in &mut fps {
        // (and how evenly they come: frames that missed their moment in the last ten seconds, and the longest)
        let shown: String = if settings.show_fps && *avg > 0.0 {
            let hz = clock.period.map(|p| format!(" @{:.0} Hz", 1.0 / p)).unwrap_or_default();
            format!("{:.0} FPS{hz} · {} Ruckler/10 s · max {:.0} ms", 1.0 / *avg, clock.missed, clock.worst * 1000.0)
        } else {
            String::new()
        };
        put(&mut t, shown);
    }
    save_ind.t -= dt;
    for mut t in &mut save_t {
        put(&mut t, if save_ind.t > 0.0 { "Gespeichert".into() } else { String::new() });
    }
    let _ = fade;
}

fn hide_hud_in_menus(state: Res<State<PlayState>>, mut q: Query<&mut Visibility, (With<HudRoot>, Without<QuietInTalk>)>, mut quiet: Query<&mut Visibility, With<QuietInTalk>>) {
    let show = matches!(state.get(), PlayState::World | PlayState::Dead | PlayState::Dialogue | PlayState::Vendor | PlayState::Travel);
    for mut v in &mut q {
        let want = if show { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
    let talk = matches!(state.get(), PlayState::Dialogue | PlayState::Vendor);
    for mut v in &mut quiet {
        let want = if talk { Visibility::Hidden } else { Visibility::Inherited };
        if *v != want {
            *v = want;
        }
    }
}

/// Change to another of the three bars: ^ on the keyboard, LT and left or right on the controller, the bar button on
/// the phone. Says so, and the bar's text shows which.
fn switch_bars(
    mut controls: ResMut<Controls>,
    mut ch: ResMut<Character>,
    state: Res<State<PlayState>>,
    mut sfx: MessageWriter<crate::audio::Sfx>,
    mut texts: Query<&mut Text, With<BarSetText>>,
    mut panels: Query<&mut Node, With<BarSetPanel>>,
) {
    let others = ch.bar_sets.iter().enumerate().any(|(i, b)| i != ch.bar_set && b.iter().any(|x| x.is_some()));
    let shown = if others { Display::Flex } else { Display::None };
    for mut n in &mut panels {
        if n.display != shown {
            n.display = shown;
        }
    }
    if *state.get() == PlayState::World {
        let mut dir = controls.bar_cycle;
        if controls.pressed(Btn::LT) {
            if controls.take(Btn::Right) {
                dir = 1;
            } else if controls.take(Btn::Left) {
                dir = -1;
            }
        }
        if dir != 0 {
            let to = (ch.bar_set as i32 + dir).rem_euclid(BAR_SETS as i32) as usize;
            ch.switch_bar(to);
            sfx.write(crate::audio::Sfx::ui("ui_tab"));
        }
    }
    let want = if crate::platform::is_phone() { format!("{}/{}", ch.bar_set + 1, BAR_SETS) } else { format!("Leiste {}/{}", ch.bar_set + 1, BAR_SETS) };
    for mut t in &mut texts {
        if t.0 != want {
            t.0 = want.clone();
        }
    }
}

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TrackerFold>().add_systems(Update, tracker_taps.run_if(in_state(AppState::Playing))).add_systems(OnEnter(AppState::Playing), spawn_hud).add_systems(
            Update,
            (
                update_frames,
                update_auras_ui,
                switch_bars,
                update_action_bar.after(switch_bars),
                update_cast_util,
                update_xp,
                update_minimap,
                update_quest_pointer,
                update_tracker,
                update_prompt,
                show_toasts,
                update_banners,
                fade_items,
                damage_to_float,
                spawn_floats,
                update_floats,
                nameplates,
                misc,
                hide_hud_in_menus,
            )
                .run_if(in_state(AppState::Playing)),
        );
    }
}
