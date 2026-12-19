//! Spoils on the ground (Emberdawn 3.1): what a foe leaves falls in a little arc onto the ground about it, each piece
//! on its own, in the colour of its worth; rare and better ones under a column of light. Gold is taken by running over
//! it; a piece is picked up by walking onto it (or with the button from a step away). Over every piece near the hero
//! its name stands in its colour, as a list to read at a glance.

use crate::audio::Sfx;
use crate::combat::{Player, Unit};
use crate::data::items::{Item, ItemKind};
use crate::data::Rarity;
use crate::loot::{Loot, LootSparkle};
use crate::save::Character;
use crate::states::{sim_running, AppState, PlayState};
use crate::ui::theme::*;
use crate::ui::Toast;
use crate::util::*;
use crate::vfx::VfxAssets;
use bevy::prelude::*;

/// A piece (or a heap of gold) lying on the ground.
#[derive(Component)]
pub struct GroundDrop {
    /// how long it has lain
    pub t: f32,
    /// the arc it falls in: from, to, how far along (0..1)
    pub from: Vec3,
    pub to: Vec3,
    pub fly: f32,
    /// it could not be taken (the bags were full): not again until the hero has stepped off it
    pub refused: bool,
}

/// How long a piece lies before it is gone (gold a little less).
pub const LIE: f32 = 180.0;

#[derive(Resource)]
pub struct GroundAssets {
    bundle: Handle<Mesh>,
    flask: Handle<Mesh>,
    coins: Handle<Mesh>,
    /// by rarity (Poor … Legendary)
    mats: [Handle<StandardMaterial>; 6],
    gold: Handle<StandardMaterial>,
}

fn ground_assets(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let rar = [Rarity::Poor, Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary];
    let m = rar.map(|r| {
        let c = r.color().to_linear();
        let glow = match r {
            Rarity::Poor | Rarity::Common => 0.15,
            Rarity::Uncommon => 0.9,
            Rarity::Rare => 1.4,
            _ => 2.2,
        };
        mats.add(StandardMaterial { base_color: r.color(), emissive: LinearRgba::rgb(c.red * glow, c.green * glow, c.blue * glow), perceptual_roughness: 0.6, ..default() })
    });
    commands.insert_resource(GroundAssets {
        bundle: meshes.add(Cuboid::new(0.55, 0.16, 0.38)),
        flask: meshes.add(Sphere::new(0.17).mesh().ico(1).unwrap()),
        coins: meshes.add(Cylinder::new(0.2, 0.1)),
        mats: m,
        gold: mats.add(StandardMaterial { base_color: Color::srgb(1.0, 0.78, 0.25), emissive: LinearRgba::rgb(1.3, 0.85, 0.2), metallic: 0.8, perceptual_roughness: 0.35, ..default() }),
    });
}

fn rarity_index(r: Rarity) -> usize {
    match r {
        Rarity::Poor => 0,
        Rarity::Common => 1,
        Rarity::Uncommon => 2,
        Rarity::Rare => 3,
        Rarity::Epic => 4,
        Rarity::Legendary => 5,
    }
}

/// Lay a foe's spoils on the ground about `at`: the gold as one heap, every piece apart. Returns what was laid (a hall
/// underground marks them as its own, so that they go with it).
pub fn spill(commands: &mut Commands, ga: &GroundAssets, vfxa: &VfxAssets, at: Vec3, loot: Loot, rng: &mut Rng) -> Vec<Entity> {
    let mut out = Vec::new();
    let n = loot.items.len() + (loot.gold > 0) as usize;
    let mut k = 0usize;
    let mut place = |rng: &mut Rng| {
        // (spread on a ring about the fallen, a little turned for every piece, so that none lies on another)
        let a = rng.range(0.0, std::f32::consts::TAU) + k as f32 * 2.1;
        let r = rng.range(1.0, 2.2) + (n > 4) as u32 as f32 * 0.6;
        k += 1;
        at + Vec3::new(a.cos() * r, 0.0, a.sin() * r)
    };
    if loot.gold > 0 {
        let to = place(rng);
        let e = commands.spawn((
            Mesh3d(ga.coins.clone()),
            MeshMaterial3d(ga.gold.clone()),
            Transform::from_translation(at + Vec3::Y * 0.8),
            GroundDrop { t: 0.0, from: at + Vec3::Y * 0.8, to: to + Vec3::Y * 0.06, fly: 0.0, refused: false },
            Loot { gold: loot.gold, items: Vec::new() },
            bevy::light::NotShadowCaster,
            DespawnOnExit(AppState::Playing),
        )).id();
        out.push(e);
    }
    for it in loot.items {
        let to = place(rng);
        let (mesh, lift) = match it.kind {
            ItemKind::Use(_) => (ga.flask.clone(), 0.17),
            _ => (ga.bundle.clone(), 0.08),
        };
        let r = it.rarity;
        let yaw = rng.range(0.0, std::f32::consts::TAU);
        let e = commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(ga.mats[rarity_index(r)].clone()),
                Transform::from_translation(at + Vec3::Y * 0.8).with_rotation(Quat::from_rotation_y(yaw)),
                GroundDrop { t: 0.0, from: at + Vec3::Y * 0.8, to: to + Vec3::Y * lift, fly: 0.0, refused: false },
                Loot { gold: 0, items: vec![it] },
                DespawnOnExit(AppState::Playing),
            ))
            .id();
        out.push(e);
        if r >= Rarity::Rare {
            // a column of light in its colour, seen from far (a rare one gold, an epic violet, a legendary fire)
            let school = match r {
                Rarity::Legendary => crate::data::School::Fire,
                Rarity::Epic => crate::data::School::Arcane,
                _ => crate::data::School::Holy,
            };
            let mat = vfxa.glow[crate::combat::school_index(school)][if r == Rarity::Rare { 2 } else { 1 }].clone();
            let beam = commands
                .spawn((
                    Mesh3d(vfxa.quad.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_xyz(0.0, 3.4, 0.0).with_scale(Vec3::new(0.7, 7.0, 1.0)),
                    crate::vfx::Billboard,
                    LootSparkle,
                    bevy::light::NotShadowCaster,
                ))
                .id();
            commands.entity(e).add_child(beam);
        }
    }
    out
}

/// Pieces fall, lie, and are taken: gold by running over it, a piece by stepping onto it.
#[allow(clippy::too_many_arguments)]
fn ground_drops(
    mut commands: Commands,
    time: Res<Time>,
    mut drops: Query<(Entity, &mut GroundDrop, &mut Transform, &mut Loot)>,
    player: Query<(&Transform, &Unit), (With<Player>, Without<GroundDrop>)>,
    mut character: ResMut<Character>,
    mut toasts: MessageWriter<Toast>,
    mut sfx: MessageWriter<Sfx>,
) {
    let dt = time.delta_secs();
    let hero = player.single().ok().filter(|(_, u)| !u.dead).map(|(t, _)| t.translation);
    for (e, mut d, mut tf, mut loot) in &mut drops {
        d.t += dt;
        if loot.is_empty() || d.t > if loot.items.is_empty() { LIE * 0.6 } else { LIE } {
            commands.entity(e).try_despawn();
            continue;
        }
        if d.fly < 1.0 {
            d.fly = (d.fly + dt / 0.45).min(1.0);
            let f = d.fly;
            let mut p = d.from.lerp(d.to, f);
            p.y += (1.0 - (2.0 * f - 1.0).powi(2)) * 1.6;
            tf.translation = p;
            if loot.items.is_empty() {
                tf.rotate_x(dt * 9.0);
            }
            if f >= 1.0 {
                tf.translation = d.to;
                if loot.items.is_empty() {
                    tf.rotation = Quat::IDENTITY;
                }
            }
            continue;
        }
        let Some(h) = hero else { continue };
        let flat = Vec3::new(h.x, tf.translation.y, h.z);
        let dist = flat.distance(tf.translation);
        if loot.items.is_empty() {
            // gold: drawn to the hero from a few steps, taken at their feet
            if dist < 1.1 {
                character.gold += loot.gold;
                toasts.write(Toast::loot_gold(loot.gold));
                sfx.write(Sfx::ui("loot_coin"));
                loot.gold = 0;
                commands.entity(e).try_despawn();
            } else if dist < 4.0 {
                let step = (flat - tf.translation).normalize_or_zero() * (12.0 * dt).min(dist);
                tf.translation += step;
            }
            continue;
        }
        if d.refused {
            if dist > 2.4 {
                d.refused = false;
            }
            continue;
        }
        if dist < 1.25 {
            crate::loot::take_loot(&mut loot, &mut character, &mut toasts, &mut sfx);
            if loot.is_empty() {
                commands.entity(e).try_despawn();
            } else {
                d.refused = true;
            }
        }
    }
}

/// The name over a piece on the ground.
#[derive(Component)]
struct DropLabel {
    of: Entity,
}

const LABELS: usize = 14;

/// The names of the pieces near the hero, each over its piece in its colour (the nearest first, at most a handful).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn drop_labels(
    mut commands: Commands,
    ga: Res<crate::assets::GameAssets>,
    root: Query<Entity, With<crate::ui::hud::HudRoot>>,
    cam: Query<(&Camera, &GlobalTransform), (With<Camera3d>, Without<crate::coop::CoopCam>)>,
    player: Query<(&GlobalTransform, &crate::combat::Unit), With<Player>>,
    drops: Query<(Entity, &GlobalTransform, &Loot, &GroundDrop)>,
    mut labels: Query<(Entity, &DropLabel, &mut Node, &mut Text, &mut TextColor)>,
    ui_scale: Res<UiScale>,
    state: Res<State<PlayState>>,
) {
    let (Ok(root), Ok((cam, ctf)), Ok((ptf, pu))) = (root.single(), cam.single(), player.single()) else {
        for (e, ..) in &labels {
            commands.entity(e).try_despawn();
        }
        return;
    };
    let show = matches!(state.get(), PlayState::World | PlayState::Dead);
    let hero = ptf.translation();
    let mut near: Vec<(Entity, f32, Vec3, String, Color)> = Vec::new();
    if show {
        for (e, gt, loot, d) in &drops {
            if d.fly < 1.0 || loot.is_empty() {
                continue;
            }
            let at = gt.translation();
            let dist = at.distance(hero);
            if dist > 15.0 {
                continue;
            }
            // (6.1: in a fight only what is rare or better is named; the rest is named once the fight is over)
            if pu.in_combat() && loot.items.first().is_none_or(|it| it.rarity < crate::data::Rarity::Rare) {
                continue;
            }
            let (name, col) = match loot.items.first() {
                Some(it) => (label_of(it), it.rarity.color()),
                None => (crate::util::money_str(loot.gold), GOLD_HI),
            };
            near.push((e, dist, at, name, col));
        }
        near.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        near.truncate(LABELS);
    }
    let mut placed: Vec<Vec2> = Vec::new();
    let mut want: Vec<(Entity, Vec2, String, Color)> = Vec::new();
    for (e, _, at, name, col) in near {
        let Ok(v) = cam.world_to_viewport(ctf, at + Vec3::Y * 0.5) else { continue };
        let mut v = v / ui_scale.0;
        // (labels that would lie over one another are stacked upward, as a short list)
        for _ in 0..6 {
            if placed.iter().any(|p| (p.y - v.y).abs() < 17.0 && (p.x - v.x).abs() < 120.0) {
                v.y -= 18.0;
            } else {
                break;
            }
        }
        // (never over the HUD: the hero's frame and the minimap at the top, the bar of skills and potions bottom right,
        // the experience bar along the bottom)
        let size = cam.logical_viewport_size().unwrap_or(Vec2::new(1280.0, 800.0)) / ui_scale.0;
        let hud = v.y < 64.0
            || v.y > size.y - 70.0
            || (v.x < 470.0 && v.y < 110.0)
            || (v.x > size.x - 300.0 && v.y < 270.0)
            || (v.x > size.x - 420.0 && v.y > size.y - 240.0);
        if hud {
            continue;
        }
        placed.push(v);
        want.push((e, v, name, col));
    }
    let mut used: Vec<Entity> = Vec::new();
    for (le, l, mut n, mut t, mut c) in &mut labels {
        if let Some(w) = want.iter().find(|w| w.0 == l.of) {
            n.left = px(w.1.x - 110.0);
            n.top = px(w.1.y - 10.0);
            if t.0 != w.2 {
                t.0 = w.2.clone();
            }
            c.0 = w.3;
            used.push(l.of);
        } else {
            commands.entity(le).try_despawn();
        }
    }
    for (e, v, name, col) in want {
        if used.contains(&e) {
            continue;
        }
        commands.entity(root).with_children(|r| {
            r.spawn((
                Node { position_type: PositionType::Absolute, left: px(v.x - 110.0), top: px(v.y - 10.0), width: px(220), justify_content: JustifyContent::Center, ..default() },
                Text::new(name),
                font(&ga, FontKind::Bold, 13.0),
                TextColor(col),
                TextLayout::justify(Justify::Center),
                TextShadow { offset: Vec2::new(1.0, 1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.95) },
                DropLabel { of: e },
            ));
        });
    }
}

fn label_of(it: &Item) -> String {
    if it.count > 1 {
        format!("{} ×{}", it.name, it.count)
    } else {
        it.name.clone()
    }
}

pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, ground_assets)
            .add_systems(Update, ground_drops.in_set(crate::combat::CombatSet::React).run_if(in_state(AppState::Playing).and_then(sim_running)))
            .add_systems(Update, drop_labels.run_if(in_state(AppState::Playing)));
    }
}
