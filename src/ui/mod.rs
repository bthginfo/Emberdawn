//! UI: shared messages (toasts, floating text), screen fade, item tooltips.

pub mod bossbar;
pub mod dialogue;
pub mod hints;
pub mod hud;
pub mod menu;
pub mod specs;
pub mod theme;
pub mod title;

use crate::assets::GameAssets;
use crate::data::abilities::Glyph;
use crate::data::items::{Item, ItemKind};
use crate::data::{Class, Rarity};
use crate::icons::Icons;
use crate::save::Character;
use crate::states::AppState;
use bevy::prelude::*;
use theme::*;
pub use crate::util::money_str;

#[derive(Clone, Debug)]
pub enum ToastKind {
    Info,
    Error,
    Progress,
    QuestReady,
    QuestDone { xp: u32, gold: u64 },
    LootGold(u64),
    LootItem { rarity: Rarity, count: u32, glyph: Glyph },
    Banner { subtitle: String },
    Zone { levels: String },
    Discover,
    Boss,
    Yell { speaker: String },
    Emote,
}

#[derive(Message, Clone, Debug)]
pub struct Toast {
    pub kind: ToastKind,
    pub text: String,
}

impl Toast {
    pub fn info(s: &str) -> Self {
        Self { kind: ToastKind::Info, text: s.into() }
    }
    pub fn error(s: &str) -> Self {
        Self { kind: ToastKind::Error, text: s.into() }
    }
    pub fn progress(s: &str) -> Self {
        Self { kind: ToastKind::Progress, text: s.into() }
    }
    pub fn quest_ready(name: &str) -> Self {
        Self { kind: ToastKind::QuestReady, text: format!("{name} – abgeschlossen! Kehrt zum Auftraggeber zurück.") }
    }
    pub fn quest_done(name: &str, xp: u32, gold: u64) -> Self {
        Self { kind: ToastKind::QuestDone { xp, gold }, text: name.into() }
    }
    pub fn loot_gold(g: u64) -> Self {
        Self { kind: ToastKind::LootGold(g), text: crate::util::money_str(g) }
    }
    pub fn loot_item(name: &str, rarity: Rarity, count: u32, glyph: Glyph) -> Self {
        Self { kind: ToastKind::LootItem { rarity, count, glyph }, text: name.into() }
    }
    pub fn banner(title: &str, subtitle: &str) -> Self {
        Self { kind: ToastKind::Banner { subtitle: subtitle.into() }, text: title.into() }
    }
    pub fn zone(name: &str, levels: &str) -> Self {
        Self { kind: ToastKind::Zone { levels: levels.into() }, text: name.into() }
    }
    pub fn discover(name: &str) -> Self {
        Self { kind: ToastKind::Discover, text: name.into() }
    }
    pub fn boss(name: &str) -> Self {
        Self { kind: ToastKind::Boss, text: name.into() }
    }
    pub fn yell(speaker: &str, text: &str) -> Self {
        Self { kind: ToastKind::Yell { speaker: speaker.into() }, text: text.into() }
    }
    pub fn emote(text: &str) -> Self {
        Self { kind: ToastKind::Emote, text: text.into() }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FloatKind {
    DamageOut,
    DamageIn,
    Heal,
    Xp,
    Absorb,
}

#[derive(Message, Clone, Debug)]
pub struct FloatText {
    pub pos: Vec3,
    pub text: String,
    pub kind: FloatKind,
    pub crit: bool,
    pub color: Color,
}

impl FloatText {
    pub fn xp(pos: Vec3, amount: u32) -> Self {
        Self { pos, text: format!("+{amount} EP"), kind: FloatKind::Xp, crit: false, color: Color::srgb(0.75, 0.55, 1.0) }
    }
}

/// Full-screen fade used for travel/portals.
#[derive(Resource, Default)]
pub struct ScreenFade {
    pub t: f32,
    pub max: f32,
}

impl ScreenFade {
    pub fn start(&mut self, dur: f32) {
        self.t = 0.0;
        self.max = dur;
    }
    pub fn alpha(&self) -> f32 {
        if self.max <= 0.0 || self.t >= self.max {
            return 0.0;
        }
        let k = self.t / self.max;
        if k < 0.5 { k * 2.0 } else { (1.0 - k) * 2.0 }
    }
}

#[derive(Resource, Default)]
pub struct SaveIndicator {
    pub t: f32,
}

/// Hide the main visual (polymorph) – toggles VisualRoot / ProcRig children.
#[derive(Component)]
pub struct HideVisual(pub bool);

fn apply_hide_visual(
    q: Query<(&HideVisual, &Children), Changed<HideVisual>>,
    mut vis: Query<&mut Visibility, Or<(With<crate::models::VisualRoot>, With<crate::models::ProcRig>)>>,
    sheep: Query<&crate::models::ProcRig>,
) {
    for (h, children) in &q {
        for c in children.iter() {
            if let Ok(rig) = sheep.get(c) {
                if rig.model == crate::data::CharModel::Sheep {
                    continue;
                }
            }
            if let Ok(mut v) = vis.get_mut(c) {
                *v = if h.0 { Visibility::Hidden } else { Visibility::Inherited };
            }
        }
    }
}

#[derive(Component)]
struct FadeOverlay;

fn spawn_fade(mut commands: Commands) {
    commands.spawn((
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
        GlobalZIndex(1000),
        FadeOverlay,
        Pickable::IGNORE,
    ));
}

fn update_fade(time: Res<Time<Real>>, mut fade: ResMut<ScreenFade>, mut q: Query<&mut BackgroundColor, With<FadeOverlay>>) {
    if fade.max > 0.0 && fade.t < fade.max {
        fade.t += time.delta_secs();
    }
    let a = fade.alpha();
    for mut bg in &mut q {
        bg.0 = Color::srgba(0.0, 0.0, 0.0, a);
    }
}

// ---------------------------------------------------------------- tooltips

pub fn rarity_color(r: Rarity) -> Color {
    r.color()
}

pub fn item_icon(icons: &mut Icons, images: &mut Assets<Image>, it: &Item) -> Handle<Image> {
    let c = match it.kind {
        ItemKind::Junk => Color::srgb(0.5, 0.5, 0.5),
        ItemKind::Quest => Color::srgb(1.0, 0.82, 0.3),
        _ => it.rarity.color(),
    };
    icons.get(images, it.glyph, c, false)
}

fn stat_lines(it: &Item) -> Vec<(String, Color)> {
    let mut v = Vec::new();
    let s = &it.stats;
    if let Some(w) = &it.weapon {
        v.push((format!("{:.0} – {:.0} Schaden    Tempo {}", w.min, w.max, crate::util::dec1(w.speed)), PARCH));
        v.push((format!("({} Schaden pro Sekunde)", crate::util::dec1(w.dps())), PARCH_DIM));
    }
    if s.armor > 0 {
        v.push((format!("{} Rüstung", s.armor), PARCH));
    }
    for (val, name) in [(s.str, "Stärke"), (s.agi, "Beweglichkeit"), (s.int, "Intelligenz"), (s.sta, "Ausdauer")] {
        if val != 0 {
            v.push((format!("+{val} {name}"), PARCH));
        }
    }
    if s.crit > 0.0 {
        v.push((format!("Anlegen: +{} % kritische Trefferchance", crate::util::dec1(s.crit)), GREEN));
    }
    if s.haste > 0.0 {
        v.push((format!("Anlegen: +{} % Tempo", crate::util::dec1(s.haste)), GREEN));
    }
    // (Emberdawn: the rolled properties, in the blue of magic)
    let blue = Color::srgb(0.55, 0.72, 1.0);
    for (val, text) in [
        (s.crit_dmg, format!("+{:.0} % kritischer Schaden", s.crit_dmg)),
        (s.life_hit as f32, format!("+{} Leben pro Treffer", s.life_hit)),
        (s.regen as f32, format!("+{} Leben pro Sekunde", s.regen)),
        (s.speed, format!("+{:.0} % Lauftempo", s.speed)),
        (s.elite_dmg, format!("+{:.0} % Schaden gegen Elite und Meister", s.elite_dmg)),
        (s.cdr, format!("−{} % Abklingzeiten", crate::util::dec1(s.cdr))),
        (s.find, format!("+{:.0} % Chance auf magische Gegenstände", s.find)),
        (s.all_dmg, format!("+{} % Schaden", crate::util::dec1(s.all_dmg))),
    ] {
        if val > 0.0 {
            v.push((text, blue));
        }
    }
    // (Emberdawn: the Glutkraft of a legendary piece, in its own ember colour)
    if let Some(p) = it.glut {
        v.push((format!("Glutkraft – {}: {}", p.name(), p.text()), Color::srgb(1.0, 0.62, 0.22)));
    }
    v
}

/// Build a tooltip panel for an item (with comparison against `equipped`).
pub fn spawn_item_tooltip(
    parent: &mut ChildSpawnerCommands,
    ga: &GameAssets,
    it: &Item,
    equipped: Option<&Item>,
    class: Class,
    level: u32,
    price: Option<(String, u64)>,
) {
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(12)),
                row_gap: px(3),
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::all(px(8)),
                min_width: px(280),
                max_width: px(340),
                ..default()
            },
            BackgroundColor(INDIGO_DEEP),
            BorderColor::all(it.rarity.color().with_alpha(0.8)),
        ))
        .with_children(|p| {
            p.spawn(text(ga, it.name.clone(), FontKind::Bold, 19.0, it.rarity.color()));
            match it.kind {
                ItemKind::Equip(slot) => {
                    p.spawn(text(ga, format!("{}    Gegenstandsstufe {}", slot.name(), it.ilvl), FontKind::Ui, 14.0, PARCH_DIM));
                }
                ItemKind::Quest => {
                    p.spawn(text(ga, "Questgegenstand", FontKind::Ui, 14.0, GOLD_HI));
                }
                ItemKind::Junk => {
                    p.spawn(text(ga, "Plunder – beim Händler verkaufen", FontKind::Ui, 14.0, MUTED));
                }
                ItemKind::Use(_) => {
                    p.spawn(text(ga, "Verbrauchbar", FontKind::Ui, 14.0, PARCH_DIM));
                }
            }
            for (line, col) in stat_lines(it) {
                p.spawn(text(ga, line, FontKind::Ui, 15.0, col));
            }
            if !it.flavor.is_empty() {
                p.spawn(text(ga, it.flavor.clone(), FontKind::Body, 14.0, if it.kind == ItemKind::Quest { PARCH_DIM } else { GOLD_HI }));
            }
            if let Some(cl) = it.class {
                let ok = cl == class;
                p.spawn(text(ga, format!("Klasse: {}", cl.name()), FontKind::Ui, 14.0, if ok { PARCH_DIM } else { RED }));
            }
            if it.req_level > 1 {
                p.spawn(text(ga, format!("Benötigt Stufe {}", it.req_level), FontKind::Ui, 14.0, if level >= it.req_level { PARCH_DIM } else { RED }));
            }
            // comparison
            if let ItemKind::Equip(_) = it.kind {
                if it.class.is_none_or(|c| c == class) {
                    let new_score = it.score(class);
                    let old_score = equipped.map(|e| e.score(class)).unwrap_or(0.0);
                    let delta = new_score - old_score;
                    let (msg, col) = if equipped.is_none() {
                        ("▲ Leerer Platz – sofortige Verbesserung".to_string(), GREEN)
                    } else if delta > 0.5 {
                        (format!("▲ Verbesserung (+{:.0})", delta), GREEN)
                    } else if delta < -0.5 {
                        (format!("▼ Schwächer ({:.0})", delta), RED)
                    } else {
                        ("= Gleichwertig".to_string(), PARCH_DIM)
                    };
                    p.spawn(text(ga, msg, FontKind::Bold, 14.0, col));
                    if let Some(e) = equipped {
                        let ds = diff_stats(it, e);
                        if !ds.is_empty() {
                            p.spawn(text(ga, ds, FontKind::Ui, 13.0, PARCH_DIM));
                        }
                    }
                }
            }
            if it.value > 0 {
                p.spawn(text(ga, format!("Verkaufspreis: {}", crate::util::money_str(it.value as u64 * it.count.max(1) as u64)), FontKind::Ui, 13.0, MUTED));
            }
            if let Some((label, amount)) = price {
                p.spawn(text(ga, format!("{label}: {}", crate::util::money_str(amount)), FontKind::Bold, 15.0, GOLD_HI));
            }
        });
}

fn diff_stats(a: &Item, b: &Item) -> String {
    let mut parts = Vec::new();
    let pairs = [
        (a.stats.str - b.stats.str, "Stä"),
        (a.stats.agi - b.stats.agi, "Bew"),
        (a.stats.int - b.stats.int, "Int"),
        (a.stats.sta - b.stats.sta, "Aus"),
        (a.stats.armor - b.stats.armor, "Rüs"),
    ];
    for (d, n) in pairs {
        if d != 0 {
            parts.push(format!("{}{} {}", if d > 0 { "+" } else { "" }, d, n));
        }
    }
    if let (Some(wa), Some(wb)) = (&a.weapon, &b.weapon) {
        let d = wa.dps() - wb.dps();
        if d.abs() > 0.05 {
            parts.push(format!("{}{} DPS", if d > 0.0 { "+" } else { "" }, crate::util::dec1(d)));
        }
    }
    parts.join("  ")
}

pub fn class_glyph(c: Class) -> Glyph {
    match c {
        Class::Warrior => Glyph::Shield,
        Class::Mage => Glyph::Star,
        Class::Ranger => Glyph::Crossbow,
        Class::Shaman => Glyph::Bolt,
        Class::Druid => Glyph::Paw,
        Class::Necromancer => Glyph::Skull,
    }
}

pub fn class_icon(icons: &mut Icons, images: &mut Assets<Image>, c: Class) -> Handle<Image> {
    icons.get(images, class_glyph(c), c.color(), false)
}

/// Whether an item can be equipped by this character.
pub fn can_equip(c: &Character, it: &Item) -> Result<(), String> {
    let ItemKind::Equip(_) = it.kind else { return Err("Kann nicht angelegt werden.".into()) };
    if it.req_level > c.level {
        return Err(format!("Benötigt Stufe {}.", it.req_level));
    }
    if let Some(cl) = it.class {
        if cl != c.class {
            return Err(format!("Nur für {}.", cl.name()));
        }
    }
    Ok(())
}

/// Equip item from bag index; previous item goes back to the bag slot.
pub fn equip_from_bag(c: &mut Character, idx: usize) -> Result<String, String> {
    let Some(it) = c.bag.get(idx).cloned().flatten() else { return Err("Leer.".into()) };
    can_equip(c, &it)?;
    let slot = it.slot().unwrap();
    let old = c.equipment[slot.index()].take();
    c.equipment[slot.index()] = Some(it.clone());
    c.bag[idx] = old;
    Ok(it.name)
}

pub fn unequip(c: &mut Character, slot: crate::data::items::Slot) -> Result<(), String> {
    let Some(it) = c.equipment[slot.index()].clone() else { return Err("Nichts angelegt.".into()) };
    if c.free_bag_slots() == 0 {
        return Err("Eure Taschen sind voll.".into());
    }
    c.equipment[slot.index()] = None;
    c.add_item(it);
    Ok(())
}

pub struct UiPlugin;

/// Big panels (menus, vendor, dialogue) shrink to fit a small screen, keeping their layout.
fn fit_panels(windows: Query<&Window, With<bevy::window::PrimaryWindow>>, mut q: Query<(&ComputedNode, &mut UiTransform, Has<theme::GrowPanel>), With<theme::FitPanel>>) {
    let Ok(w) = windows.single() else { return };
    let avail = w.physical_size().as_vec2() - Vec2::splat(12.0 * w.scale_factor());
    for (node, mut tf, grow) in &mut q {
        let size = node.size();
        if size.min_element() <= 0.0 {
            continue;
        }
        let s = (avail.x / size.x).min(avail.y / size.y).min(if grow { 4.0 } else { 1.0 });
        if (tf.scale.x - s).abs() > 1e-3 {
            tf.scale = Vec2::splat(s);
        }
    }
}

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Toast>()
            .add_message::<FloatText>()
            .init_resource::<ScreenFade>()
            .init_resource::<SaveIndicator>()
            .add_systems(Startup, spawn_fade)
            .add_systems(Update, (update_fade, apply_hide_visual, fit_panels))
            .add_plugins((hud::HudPlugin, menu::MenuPlugin, dialogue::DialoguePlugin, title::TitlePlugin, hints::HintsPlugin, bossbar::BossBarPlugin, specs::SpecsPlugin));
        let _ = AppState::Boot;
    }
}
