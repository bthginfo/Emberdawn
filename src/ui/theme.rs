//! Visual language (Emberdawn 3.1): charred, ash-dark panels, thin rims of glowing copper, ash-white text, serif type.
//! (The names INDIGO… are kept from Emberwake; the colours are Emberdawn's own.)

use crate::assets::GameAssets;
use crate::input::{Btn, Device};
use bevy::prelude::*;

pub const INDIGO: Color = Color::srgba(0.069, 0.056, 0.048, 0.92);
pub const INDIGO_SOFT: Color = Color::srgba(0.12, 0.098, 0.084, 0.82);
pub const INDIGO_DEEP: Color = Color::srgba(0.04, 0.033, 0.028, 0.96);
pub const PARCH: Color = Color::srgb(0.93, 0.89, 0.83);
pub const PARCH_DIM: Color = Color::srgb(0.75, 0.7, 0.62);
pub const MUTED: Color = Color::srgb(0.55, 0.52, 0.5);
pub const GOLD: Color = Color::srgb(0.82, 0.44, 0.19);
pub const GOLD_HI: Color = Color::srgb(0.945, 0.851, 0.643);
pub const RED: Color = Color::srgb(0.851, 0.169, 0.169);
pub const GREEN: Color = Color::srgb(0.35, 0.85, 0.35);
pub const EMBER: Color = Color::srgb(1.0, 0.48, 0.11);
pub const HP_BG: Color = Color::srgba(0.12, 0.03, 0.03, 0.9);
pub const HP_FILL: Color = Color::srgb(0.78, 0.16, 0.14);
pub const HP_LAG: Color = Color::srgb(0.98, 0.86, 0.7);
/// a daily quest's (Tagesquest) mark and name
pub const DAILY: Color = Color::srgb(0.45, 0.72, 1.0);

/// A quest's colour: the tale's in ember, a daily's in blue, the rest in gold.
pub fn quest_color(q: &crate::data::quests::QuestDef) -> Color {
    if q.daily {
        DAILY
    } else if q.story {
        EMBER
    } else {
        GOLD_HI
    }
}

pub fn font(ga: &GameAssets, kind: FontKind, size: f32) -> TextFont {
    let f = match kind {
        FontKind::Title => ga.font_title.clone(),
        FontKind::Body => ga.font_body.clone(),
        FontKind::Ui => ga.font_ui.clone(),
        FontKind::Bold => ga.font_bold.clone(),
    };
    // (read from across the room on a TV or a projector, and on a phone's small screen: never smaller than this)
    let size = if crate::platform::is_tv() {
        size.max(16.0)
    } else if crate::platform::is_phone() {
        size.max(13.5)
    } else {
        size
    };
    TextFont { font: f.into(), font_size: FontSize::Px(size), ..default() }
}

/// A dark edge under text that stands on the world itself (no panel behind it), so that it reads on sand and sky.
pub fn over_world() -> TextShadow {
    TextShadow { offset: Vec2::new(1.5, 1.5), color: Color::srgba(0.0, 0.0, 0.0, 0.95) }
}

#[derive(Clone, Copy)]
pub enum FontKind {
    Title,
    Body,
    Ui,
    Bold,
}

pub fn text(ga: &GameAssets, s: impl Into<String>, kind: FontKind, size: f32, color: Color) -> impl Bundle {
    (Text::new(s.into()), font(ga, kind, size), TextColor(color))
}

/// A panel that shrinks to fit a small screen (see `fit_panels`).
#[derive(Component)]
pub struct FitPanel;

/// A [`FitPanel`] that also grows to fill a screen larger than it (the game menu: on the phone it is laid out small
/// and shown enlarged).
#[derive(Component)]
pub struct GrowPanel;

pub fn panel(width: Val, height: Val) -> impl Bundle {
    (
        FitPanel,
        UiTransform::default(),
        Node {
            width,
            height,
            padding: UiRect::all(px(14)),
            border: UiRect::all(px(1.5)),
            border_radius: BorderRadius::all(px(10)),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        BackgroundColor(INDIGO),
        BorderColor::all(GOLD.with_alpha(0.75)),
        BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.55), px(0), px(4), px(0), px(14)),
    )
}

pub fn rim(color: Color) -> BorderColor {
    BorderColor::all(color)
}

/// Xbox-style button badge colours.
pub fn btn_color(b: Btn) -> Color {
    match b {
        Btn::A => Color::srgb(0.35, 0.72, 0.2),
        Btn::B => Color::srgb(0.85, 0.2, 0.18),
        Btn::X => Color::srgb(0.2, 0.45, 0.9),
        Btn::Y => Color::srgb(0.95, 0.75, 0.15),
        _ => Color::srgb(0.25, 0.22, 0.3),
    }
}

pub fn btn_label(b: Btn, device: Device) -> &'static str {
    match device {
        Device::Gamepad | Device::Touch => match b {
            Btn::A => "A",
            Btn::B => "B",
            Btn::X => "X",
            Btn::Y => "Y",
            Btn::LB => "LB",
            Btn::RB => "RB",
            Btn::LT => "LT",
            Btn::RT => "RT",
            Btn::L3 => "L3",
            Btn::R3 => "R3",
            Btn::Start => "Menü",
            Btn::Select => "Karte",
            Btn::Up => "↑",
            Btn::Down => "↓",
            Btn::Left => "←",
            Btn::Right => "→",
        },
        Device::Keyboard => match b {
            Btn::A => "E",
            Btn::B => "Esc",
            Btn::X => "2",
            Btn::Y => "3",
            Btn::LB => "Q",
            Btn::RB => "R",
            Btn::LT => "Z",
            Btn::RT => "1",
            Btn::L3 => "F",
            Btn::R3 => "V",
            Btn::Start => "C",
            Btn::Select => "M",
            Btn::Up => "↑",
            Btn::Down => "↓",
            Btn::Left => "←",
            Btn::Right => "→",
        },
    }
}

/// Spawn a button badge as child content.
pub fn badge(parent: &mut ChildSpawnerCommands, ga: &GameAssets, b: Btn, device: Device, size: f32) {
    let round = matches!(b, Btn::A | Btn::B | Btn::X | Btn::Y) && device == Device::Gamepad;
    let label = btn_label(b, device);
    let w = if round { size } else { (size * 0.55 * label.chars().count() as f32 + size * 0.5).max(size) };
    parent
        .spawn((
            Node {
                width: px(w),
                height: px(size),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(px(1.5)),
                border_radius: if round { BorderRadius::MAX } else { BorderRadius::all(px(size * 0.3)) },
                ..default()
            },
            BackgroundColor(if device == Device::Gamepad { btn_color(b) } else { Color::srgb(0.22, 0.19, 0.17) }),
            BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.35)),
        ))
        .with_children(|p| {
            p.spawn(text(ga, label, FontKind::Bold, size * 0.58, Color::WHITE));
        });
}

/// "A Auswählen  B Zurück" style hint row. Every hint is also a button: tapping it presses that button (on the
/// phone the hints are drawn as plain buttons, without the controller's marks).
pub fn hint_row(parent: &mut ChildSpawnerCommands, ga: &GameAssets, device: Device, hints: &[(Btn, &str)]) {
    let touch = device == Device::Touch || crate::platform::is_phone();
    parent
        .spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(if touch { 10 } else { 18 }), align_items: AlignItems::Center, flex_wrap: FlexWrap::NoWrap, flex_shrink: 0.0, ..default() })
        .with_children(|row| {
            for (b, label) in hints {
                if touch {
                    let primary = *b == Btn::A;
                    let arrow = match b {
                        Btn::Left => "◀  ",
                        Btn::Right => "▶  ",
                        Btn::Up => "▲  ",
                        Btn::Down => "▼  ",
                        _ => "",
                    };
                    row.spawn((
                        Node {
                            padding: UiRect::axes(px(16), px(9)),
                            border: UiRect::all(px(1.5)),
                            border_radius: BorderRadius::all(px(20)),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(if primary { Color::srgba(0.42, 0.26, 0.08, 0.92) } else { Color::srgba(0.144, 0.118, 0.101, 0.92) }),
                        BorderColor::all(if primary { GOLD_HI } else { GOLD.with_alpha(0.6) }),
                        crate::touch::Tappable::Press(*b),
                    ))
                    .with_children(|h| {
                        h.spawn(text(ga, format!("{arrow}{label}"), FontKind::Bold, 16.0, if primary { GOLD_HI } else { PARCH }));
                    });
                } else {
                    row.spawn((Node { flex_direction: FlexDirection::Row, column_gap: px(6), align_items: AlignItems::Center, ..default() }, crate::touch::Tappable::Press(*b)))
                        .with_children(|h| {
                            badge(h, ga, *b, device, 22.0);
                            h.spawn(text(ga, *label, FontKind::Ui, 16.0, PARCH_DIM));
                        });
                }
            }
        });
}

pub fn difficulty_color(enemy_level: u32, player_level: u32) -> Color {
    let d = enemy_level as i32 - player_level as i32;
    if d >= 5 {
        Color::srgb(0.95, 0.2, 0.15)
    } else if d >= 3 {
        Color::srgb(1.0, 0.5, 0.15)
    } else if d >= -2 {
        Color::srgb(1.0, 0.85, 0.2)
    } else if d >= -4 {
        Color::srgb(0.3, 0.85, 0.3)
    } else {
        Color::srgb(0.6, 0.6, 0.6)
    }
}
