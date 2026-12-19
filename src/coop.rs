//! Two at one screen: a second controller joins (Start), and its player steers one of the guild's companions at the
//! hero's side, with a camera and a half of the screen of their own. They choose where to stand and whom to fight
//! and call the companion's great blows (X, Y), roll out of harm (B), change the foe (RB), change the companion
//! (Select), and leave again (hold Start). The rest the companion does itself, as in the halls.

use crate::assets::GameAssets;
use crate::combat::ai::Enemy;
use crate::combat::{Player, Unit};
use crate::party::{self, Comp, CompAi, Companion};
use crate::save::Character;
use crate::states::{AppState, PlayState};
use crate::ui::theme::*;
use crate::ui::Toast;
use crate::world::terrain::{ground_height, Terrain};
use bevy::camera::Viewport;
use bevy::input::gamepad::{Gamepad, GamepadButton};
use bevy::prelude::*;

/// The second player: their controller, their companion, their camera.
#[derive(Resource, Default)]
pub struct Coop {
    pub active: bool,
    /// the first player's controller (the one they play with); others may join
    pub p1_pad: Option<Entity>,
    pub pad: Option<Entity>,
    pub hero: Option<Entity>,
    pub cam: Option<Entity>,
    pub comp: usize,
    /// held Start (to leave)
    hold: f32,
    /// set by the test bot: its input is written straight into `CoopInput`
    pub scripted: bool,
    /// the controllers seen to be real ones (sticks moved, X or Y pressed): a TV's remote control, which also sends
    /// keys, never joins
    real: Vec<Entity>,
    /// a game for two is played (`save::Partner`): the second player has a hero of their own (see `partner`), their
    /// controller is `pad` from the moment it is used, and no companion is steered
    pub duo: bool,
    /// the second player has the menus open (or another full-screen panel of theirs): those act on their hero, and
    /// only their controller works them
    pub p2_menu: bool,
    /// the real controller last used on the title and in the hero's making: the first player's, most likely
    hint: Option<Entity>,
}

/// What the second player asks of their companion this frame (world-space stick, buttons just pressed).
#[derive(Resource, Default, Clone)]
pub struct CoopInput {
    pub mv: Vec2,
    pub look: Vec2,
    pub x: bool,
    pub y: bool,
    pub dodge: bool,
    pub next_target: bool,
    pub target: Option<Entity>,
    /// (the test bot's presses, given to the next frame: X, Y, B, RB)
    pub queued: [bool; 4],
}

/// The second player's companion.
#[derive(Component)]
pub struct CoopHero;

/// The second player's camera.
#[derive(Component)]
pub struct CoopCam {
    pub yaw: f32,
    pub pitch: f32,
}

#[derive(Component)]
struct CoopHud;
#[derive(Component)]
struct CoopName;
#[derive(Component)]
struct CoopHp;
#[derive(Component)]
struct CoopTarget;
#[derive(Component)]
struct CoopCd(usize);
#[derive(Component)]
struct CoopCdText(usize);

impl Coop {
    /// The companion the second player steers.
    pub fn companion(&self) -> Comp {
        ORDER[self.comp % ORDER.len()]
    }
    /// Is this a real controller (not a TV's remote control)?
    pub fn is_real(&self, pad: Entity) -> bool {
        self.real.contains(&pad)
    }
    /// The next companion for the second player.
    pub fn cycle_companion(&mut self) {
        self.comp = (self.comp + 1) % ORDER.len();
        if self.hero.is_some() {
            self.hold = -1.0;
        }
    }
}

const ORDER: [Comp; 5] = [Comp::Hagen, Comp::Ilvy, Comp::Fenn, Comp::Liora, Comp::Garrek];

/// Is this controller handled as a real one: a stick moved, X or Y pressed (a TV's remote has neither)?
fn real_use(p: &Gamepad) -> bool {
    p.left_stick().length() > 0.3 || p.right_stick().length() > 0.3 || p.pressed(GamepadButton::West) || p.pressed(GamepadButton::North)
}

/// On the title and while the heroes are made: the real controller last used there is taken to be the first player's
/// when the game begins (in a game for two the other one is then the second player's at once).
fn note_title_pad(mut coop: ResMut<Coop>, pads: Query<(Entity, &Gamepad)>, create: Option<Res<crate::ui::title::CreateState>>) {
    // (while the second player makes their hero, their controller is not taken for the first player's)
    let second_making = create.is_some_and(|c| c.coop.is_some() && c.first.is_some());
    for (e, p) in &pads {
        if real_use(p) {
            if !second_making || coop.hint.is_none() {
                coop.hint = Some(e);
            }
            if !coop.real.contains(&e) {
                coop.real.push(e);
            }
        }
    }
}

/// Which controller is whose, who joins and who leaves; the second player's stick and buttons, read for the frame.
#[allow(clippy::too_many_arguments)]
pub fn coop_input(
    mut coop: ResMut<Coop>,
    mut input: ResMut<CoopInput>,
    pads: Query<(Entity, &Gamepad)>,
    time: Res<Time<Real>>,
    state: Res<State<PlayState>>,
    cams: Query<&CoopCam>,
    mut toasts: MessageWriter<Toast>,
    partner: Option<Res<crate::save::Partner>>,
) {
    // (the first player's pad: the first to be used; gone, the next)
    if coop.p1_pad.is_some_and(|p| !pads.contains(p)) {
        coop.p1_pad = None;
    }
    let duo = partner.is_some();
    if coop.pad.is_some_and(|p| !pads.contains(p)) {
        coop.pad = None;
        coop.p2_menu = false;
        if duo {
            toasts.write(Toast::info("Der zweite Controller ist fort – Spieler 2 folgt Euch, bis ein Controller eingeschaltet wird."));
        } else if coop.active && !coop.scripted {
            coop.active = false;
            toasts.write(Toast::info("Der zweite Controller ist fort – Spieler 2 hat das Spiel verlassen."));
        }
    }
    for (e, p) in &pads {
        if real_use(p) && !coop.real.contains(&e) {
            coop.real.push(e);
        }
    }
    if coop.p1_pad.is_none() {
        // (the controller used on the title, if it is still there; else the first to be used now)
        if let Some(h) = coop.hint.take().filter(|h| pads.contains(*h) && Some(*h) != coop.pad) {
            coop.p1_pad = Some(h);
        } else {
            let real = coop.real.clone();
            coop.p1_pad = pads.iter().find(|(e, p)| Some(*e) != coop.pad && real.contains(e) && (p.get_pressed().next().is_some() || p.left_stick().length() > 0.3)).map(|x| x.0);
        }
    }
    // a game for two: the other real controller is the second player's as soon as it is used (no Start needed), and
    // no companion is steered
    if duo {
        coop.active = false;
        if coop.pad.is_none() && coop.p1_pad.is_some() {
            let (p1, real) = (coop.p1_pad, coop.real.clone());
            if let Some((e, _)) = pads.iter().find(|(e, _)| Some(*e) != p1 && real.contains(e)) {
                coop.pad = Some(e);
                toasts.write(Toast::info("Spieler 2 steuert jetzt mit dem zweiten Controller."));
            }
        }
        *input = CoopInput::default();
        return;
    }
    if coop.scripted {
        let q = std::mem::take(&mut input.queued);
        input.x = q[0];
        input.y = q[1];
        input.dodge = q[2];
        input.next_target = q[3];
        return;
    }
    let p1 = coop.p1_pad;
    // joining: Start on another controller
    if !coop.active {
        *input = CoopInput::default();
        if *state.get() != PlayState::World {
            return;
        }
        let real = coop.real.clone();
        if let Some((e, _)) = pads.iter().find(|(e, p)| Some(*e) != p1 && p1.is_some() && real.contains(e) && p.just_pressed(GamepadButton::Start)) {
            coop.active = true;
            coop.pad = Some(e);
            coop.hold = 0.0;
            toasts.write(Toast::banner("Spieler 2 ist dabei!", "X/Y: Spezialangriffe · B: Rolle · RB: Ziel · Select: Gefährte wechseln · Start halten: aussteigen"));
        }
        return;
    }
    let Some(pad) = coop.pad.and_then(|e| pads.get(e).ok()).map(|x| x.1) else { return };
    let yaw = cams.iter().next().map(|c| c.yaw).unwrap_or(0.0);
    let l = pad.left_stick();
    let l = if l.length() > 0.18 { l } else { Vec2::ZERO };
    // (the stick turned by the camera: up is away from it)
    let fwd = Vec2::new(-yaw.sin(), -yaw.cos());
    let right = Vec2::new(yaw.cos(), -yaw.sin());
    let keep = input.target;
    *input = CoopInput {
        mv: (fwd * l.y + right * l.x).clamp_length_max(1.0),
        look: pad.right_stick(),
        x: pad.just_pressed(GamepadButton::West),
        y: pad.just_pressed(GamepadButton::North),
        dodge: pad.just_pressed(GamepadButton::East),
        next_target: pad.just_pressed(GamepadButton::RightTrigger),
        target: keep,
        queued: [false; 4],
    };
    if pad.just_pressed(GamepadButton::Select) {
        // (the next companion takes the place: see `coop_keep`)
        coop.cycle_companion();
    }
    if pad.pressed(GamepadButton::Start) {
        coop.hold += time.delta_secs();
        if coop.hold > 1.5 {
            coop.active = false;
            coop.hold = 0.0;
            toasts.write(Toast::info("Spieler 2 hat das Spiel verlassen."));
        }
    } else if coop.hold > 0.0 {
        coop.hold = 0.0;
    }
}

/// Keep the second player's companion and camera while they play (and take them away when they leave); the
/// companion's choice of foe.
#[allow(clippy::too_many_arguments)]
fn coop_keep(
    mut commands: Commands,
    mut coop: ResMut<Coop>,
    mut input: ResMut<CoopInput>,
    character: Res<Character>,
    server: Res<AssetServer>,
    pa: Res<crate::models::ProcAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    terrain: Res<Terrain>,
    player: Query<&Transform, With<Player>>,
    heroes: Query<(&Transform, &Unit), With<CoopHero>>,
    foes: Query<(Entity, &Transform, &Unit), With<Enemy>>,
    main_cam: Query<(Entity, &crate::player::GameCamera, &Transform)>,
) {
    if coop.duo {
        return;
    }
    let alive = coop.hero.is_some_and(|h| heroes.contains(h));
    if !coop.active {
        if let Some(h) = coop.hero.take() {
            if alive {
                commands.entity(h).try_despawn();
            }
        }
        if let Some(c) = coop.cam.take() {
            commands.entity(c).try_despawn();
        }
        return;
    }
    let Ok(ptf) = player.single() else { return };
    // (a change of companion: the old one goes, the new one comes in its place)
    let swap = coop.hold < 0.0;
    if swap {
        coop.hold = 0.0;
        if let Some(h) = coop.hero.take() {
            commands.entity(h).try_despawn();
        }
    }
    if !alive || swap {
        let at = coop.hero.and_then(|h| heroes.get(h).ok()).map(|x| x.0.translation).unwrap_or(ptf.translation + ptf.rotation * Vec3::new(2.5, 0.0, -2.0));
        let at = Vec3::new(at.x, ground_height(&terrain, at.x, at.z), at.z);
        let id = ORDER[coop.comp % ORDER.len()];
        let made = party::spawn_party(&mut commands, &server, &pa, &mut meshes, &character, at, ptf.rotation.to_euler(EulerRot::YXZ).0, &[id]);
        if let Some(e) = made.first() {
            commands.entity(*e).try_insert(CoopHero);
            coop.hero = Some(*e);
        }
    }
    if coop.cam.is_none() {
        // (the second camera: as the first, its own place and look)
        let (yaw, pitch) = main_cam.iter().next().map(|(_, c, _)| (c.yaw, c.pitch)).unwrap_or((0.0, -0.32));
        let tf = main_cam.iter().next().map(|x| *x.2).unwrap_or_default();
        let cam = commands
            .spawn((
                Camera3d::default(),
                Camera { order: 1, clear_color: ClearColorConfig::None, ..default() },
                Projection::Perspective(PerspectiveProjection { fov: 62f32.to_radians(), far: 6000.0, ..default() }),
                bevy::core_pipeline::tonemapping::Tonemapping::None,
                tf,
                DistanceFog { color: Color::srgb(0.56, 0.74, 0.96), falloff: FogFalloff::Exponential { density: 0.0036 }, ..default() },
                CoopCam { yaw, pitch },
                DespawnOnExit(AppState::Playing),
            ))
            .id();
        coop.cam = Some(cam);
    }
    // the foe: RB takes the next near one, in turn
    if let Some((htf, _)) = coop.hero.and_then(|h| heroes.get(h).ok()) {
        let p = htf.translation;
        if input.target.is_some_and(|t| foes.get(t).map_or(true, |f| f.2.dead)) {
            input.target = None;
        }
        if input.next_target {
            let mut near: Vec<(Entity, f32)> = foes.iter().filter(|f| !f.2.dead && f.1.translation.distance(p) < 30.0).map(|f| (f.0, f.1.translation.distance(p))).collect();
            near.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
            let i = input.target.and_then(|t| near.iter().position(|n| n.0 == t)).map(|i| i + 1).unwrap_or(0);
            input.target = near.get(i % near.len().max(1)).map(|n| n.0);
        }
    }
}

/// The second player's camera: over their hero, at the same fixed slant as the first player's.
fn coop_camera(time: Res<Time<Real>>, coop: Res<Coop>, heroes: Query<&Transform, (With<CoopHero>, Without<CoopCam>)>, mut cams: Query<(&mut CoopCam, &mut Transform), Without<CoopHero>>, terrain: Res<Terrain>) {
    let (Some(h), Some(c)) = (coop.hero, coop.cam) else { return };
    let (Ok(htf), Ok((mut cam, mut tf))) = (heroes.get(h), cams.get_mut(c)) else { return };
    let dt = time.delta_secs().min(0.05);
    // (3.1: the same fixed view as the first player's)
    cam.yaw = crate::player::ISO_YAW;
    cam.pitch = crate::player::ISO_PITCH;
    let focus = htf.translation + Vec3::Y * 0.9;
    let back = Quat::from_euler(EulerRot::YXZ, cam.yaw, cam.pitch, 0.0) * Vec3::Z * 22.0;
    let mut eye = focus + back;
    let ground = ground_height(&terrain, eye.x, eye.z) + 0.8;
    eye.y = eye.y.max(ground);
    let want = Transform::from_translation(eye).looking_at(focus, Vec3::Y);
    let k = (12.0 * dt).min(1.0);
    tf.translation = tf.translation.lerp(want.translation, k);
    tf.rotation = tf.rotation.slerp(want.rotation, k);
}

/// Split the screen while two play: the first player on the left, the second on the right; the first player's HUD
/// keeps to their half (their buttons a little smaller, so as not to reach over the seam).
#[allow(clippy::type_complexity)]
fn split_screen(
    coop: Res<Coop>,
    mut cams: Query<(&mut Camera, Has<CoopCam>), With<Camera3d>>,
    mut hud: Query<&mut Node, (With<crate::ui::hud::HudRoot>, Without<crate::ui::hud::TargetFrame>)>,
    mut target_frame: Query<&mut Node, (With<crate::ui::hud::TargetFrame>, Without<crate::ui::hud::HudRoot>)>,
    mut rows: Query<&mut UiTransform, (With<crate::ui::hud::ActionRow>, Without<crate::ui::hud::BannerArea>)>,
    mut banner: Query<(&mut Node, &mut UiTransform), (With<crate::ui::hud::BannerArea>, Without<crate::ui::hud::HudRoot>, Without<crate::ui::hud::TargetFrame>, Without<crate::ui::hud::LogArea>)>,
    mut log: Query<&mut Node, (With<crate::ui::hud::LogArea>, Without<crate::ui::hud::HudRoot>, Without<crate::ui::hud::TargetFrame>, Without<crate::ui::hud::BannerArea>, Without<crate::ui::hud::ProgressArea>)>,
    mut progress: Query<&mut Node, (With<crate::ui::hud::ProgressArea>, Without<crate::ui::hud::HudRoot>, Without<crate::ui::hud::TargetFrame>, Without<crate::ui::hud::BannerArea>)>,
) {
    let two = (coop.active && coop.cam.is_some()) || coop.duo;
    // (6.1: in a half, a banner is smaller and stands left of the map and under the target's frame; the log is
    // narrower, so that it ends before the buttons)
    for (mut n, mut t) in &mut banner {
        // (as wide as a banner's title at full size, so that it is not broken in two; made smaller about its middle)
        let (top, left, w, sc) = if two { (px(182), px(-85), px(600), 0.62) } else { (px(110), Val::Auto, percent(100), 1.0) };
        if n.top != top {
            n.top = top;
            n.left = left;
            n.width = w;
            t.scale = Vec2::splat(sc);
        }
    }
    for mut n in &mut log {
        let w = if two { px(300) } else { px(420) };
        if n.max_width != w {
            n.max_width = w;
        }
    }
    for mut n in &mut progress {
        let top = if two { px(262) } else { px(230) };
        if n.top != top {
            n.top = top;
        }
    }
    for mut t in &mut rows {
        // (three crosses of buttons and the bar's sign beside them: a little over a half of the screen at full size)
        let want = Vec2::splat(if two { 0.62 } else { 1.0 });
        if t.scale != want {
            t.scale = want;
        }
    }
    for (mut cam, second) in &mut cams {
        let Some(size) = cam.physical_target_size() else { continue };
        let half = UVec2::new(size.x / 2, size.y);
        let want = if !two {
            None
        } else if second {
            Some(Viewport { physical_position: UVec2::new(size.x - half.x, 0), physical_size: half, ..default() })
        } else {
            Some(Viewport { physical_position: UVec2::ZERO, physical_size: half, ..default() })
        };
        let differs = match (&cam.viewport, &want) {
            (None, None) => false,
            (Some(a), Some(b)) => a.physical_position != b.physical_position || a.physical_size != b.physical_size,
            _ => true,
        };
        if differs {
            cam.viewport = want;
        }
    }
    for mut n in &mut hud {
        let w = if two { percent(50) } else { percent(100) };
        if n.width != w {
            n.width = w;
        }
    }
    // (the first player's target under their own frame, not across the seam)
    for mut n in &mut target_frame {
        let (l, t) = if two { (px(8), px(122)) } else { (px(452), px(8)) };
        if n.left != l {
            n.left = l;
            n.top = t;
        }
    }
}

fn spawn_coop_hud(mut commands: Commands, ga: Res<GameAssets>) {
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, left: percent(50), width: percent(50), height: percent(100), display: Display::None, ..default() },
            Pickable::IGNORE,
            CoopHud,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|r| {
            // the seam between the halves
            r.spawn((Node { position_type: PositionType::Absolute, left: px(-2), width: px(4), height: percent(100), ..default() }, BackgroundColor(Color::srgba(0.05, 0.03, 0.08, 0.9))));
            r.spawn((
                Node { position_type: PositionType::Absolute, left: px(18), bottom: px(18), flex_direction: FlexDirection::Column, row_gap: px(4), padding: UiRect::all(px(8)), border_radius: BorderRadius::all(px(8)), ..default() },
                BackgroundColor(Color::srgba(0.04, 0.03, 0.08, 0.6)),
            ))
            .with_children(|c| {
                c.spawn((text(&ga, "Spieler 2", FontKind::Title, 15.0, GOLD_HI), CoopName));
                c.spawn((Node { width: px(220), height: px(12), border_radius: BorderRadius::all(px(4)), overflow: Overflow::clip(), ..default() }, BackgroundColor(Color::srgba(0.15, 0.05, 0.05, 0.9))))
                    .with_children(|b| {
                        b.spawn((Node { width: percent(100), height: percent(100), ..default() }, BackgroundColor(Color::srgb(0.25, 0.75, 0.3)), CoopHp));
                    });
                c.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(10), ..default() }).with_children(|row| {
                    for (i, label) in ["X", "Y", "B"].iter().enumerate() {
                        row.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(2), ..default() }).with_children(|col| {
                            col.spawn((
                                Node { width: px(44), height: px(44), border: UiRect::all(px(3)), border_radius: BorderRadius::all(px(22)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                                BackgroundColor(Color::srgba(0.1, 0.08, 0.16, 0.9)),
                                BorderColor::all(GOLD),
                                CoopCd(i),
                            ))
                            .with_children(|b| {
                                b.spawn(text(&ga, *label, FontKind::Bold, 18.0, PARCH));
                            });
                            col.spawn((text(&ga, "", FontKind::Ui, 13.0, PARCH), TextShadow { offset: Vec2::new(1.0, 1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.9) }, CoopCdText(i)));
                        });
                    }
                });
                c.spawn((text(&ga, "", FontKind::Ui, 13.0, PARCH), CoopTarget));
            });
        });
}

#[allow(clippy::type_complexity)]
fn update_coop_hud(
    coop: Res<Coop>,
    input: Res<CoopInput>,
    mut root: Query<&mut Node, (With<CoopHud>, Without<CoopHp>)>,
    heroes: Query<(&Unit, &CompAi, &Companion), With<CoopHero>>,
    foes: Query<&Unit, Without<CoopHero>>,
    mut hp: Query<&mut Node, (With<CoopHp>, Without<CoopHud>)>,
    mut name: Query<&mut Text, (With<CoopName>, Without<CoopTarget>)>,
    mut target: Query<&mut Text, (With<CoopTarget>, Without<CoopName>)>,
    mut cds: Query<(&CoopCd, &mut BorderColor)>,
    mut cd_texts: Query<(&CoopCdText, &mut Text), (Without<CoopName>, Without<CoopTarget>)>,
) {
    let show = coop.active && coop.hero.is_some();
    for mut n in &mut root {
        n.display = if show { Display::Flex } else { Display::None };
    }
    let Some((u, ai, comp)) = coop.hero.and_then(|h| heroes.get(h).ok()) else { return };
    for mut n in &mut hp {
        n.width = percent(u.hp_frac() * 100.0);
    }
    for mut t in &mut name {
        t.0 = format!("Spieler 2 · {} ({})", party::def(comp.id).short, comp.role.name());
    }
    for mut t in &mut target {
        t.0 = ai.target.or(input.target).and_then(|e| foes.get(e).ok()).map(|f| format!("Ziel: {} ({:.0} %)", f.name, f.hp_frac() * 100.0)).unwrap_or_else(|| "RB: Ziel wählen".into());
    }
    for (c, mut b) in &mut cds {
        let ready = match c.0 {
            0 | 1 => ai.ready(comp.role, c.0),
            _ => true,
        };
        *b = BorderColor::all(if ready { GOLD_HI } else { Color::srgba(0.4, 0.4, 0.45, 0.6) });
    }
    // (what each button does, and how long until it can again)
    for (c, mut t) in &mut cd_texts {
        t.0 = match c.0 {
            0 | 1 => {
                let left = ai.cooldown(comp.role, c.0);
                if left > 0.05 { format!("{} {:.0}", comp.role.blow(c.0), left.ceil()) } else { comp.role.blow(c.0).to_string() }
            }
            _ => "Rolle".into(),
        };
    }
}

/// A controller gone (its batteries, a dropped connection) while the hero is out in the world: the game waits in
/// its menu instead of the hero standing undefended (the second player's going is handled in `coop_input`).
fn pause_on_lost_pad(
    mut events: MessageReader<bevy::input::gamepad::GamepadConnectionEvent>,
    coop: Res<Coop>,
    pads: Query<Entity, With<Gamepad>>,
    state: Res<State<PlayState>>,
    mut next: ResMut<NextState<PlayState>>,
    mut toasts: MessageWriter<Toast>,
) {
    for ev in events.read() {
        if !ev.disconnected() || coop.pad == Some(ev.gamepad) {
            continue;
        }
        let was_theirs = coop.p1_pad.is_none_or(|p| p == ev.gamepad);
        let none_left = pads.iter().all(|p| p == ev.gamepad);
        if (was_theirs || none_left) && matches!(state.get(), PlayState::World) && !crate::platform::is_phone() {
            next.set(PlayState::Menu);
            toasts.write(Toast::error("Controller getrennt – das Spiel wartet. Verbinden und A drücken."));
        }
    }
}

pub struct CoopPlugin;

impl Plugin for CoopPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Coop>()
            .init_resource::<CoopInput>()
            .add_systems(OnEnter(AppState::Playing), spawn_coop_hud)
            .add_systems(PreUpdate, coop_input.after(crate::input::gather_input).run_if(in_state(AppState::Playing)))
            .add_systems(PreUpdate, note_title_pad.after(crate::input::gather_input).run_if(|s: Res<State<AppState>>| matches!(s.get(), AppState::Title | AppState::CharCreate)))
            .add_systems(Update, (coop_keep, coop_camera, split_screen, update_coop_hud).chain().run_if(in_state(AppState::Playing)))
            .add_systems(Update, pause_on_lost_pad.run_if(in_state(AppState::Playing)))
            .add_systems(OnExit(AppState::Playing), |mut c: ResMut<Coop>| {
                c.active = false;
                c.hero = None;
                c.cam = None;
                c.duo = false;
                c.p2_menu = false;
            });
    }
}
