//! Character visuals: KayKit glTF humanoids (skinned, animated) and procedural creatures.
//! Gameplay drives both through the same `AnimCtl` component.

use crate::assets::{Anim, GameAssets};
use crate::data::CharModel;
use crate::states::AppState;
use crate::util::*;
use crate::world::meshgen::*;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use std::time::Duration;

/// Animation control written by gameplay.
#[derive(Component, Default)]
pub struct AnimCtl {
    /// horizontal speed (m/s) for locomotion blending
    pub speed: f32,
    /// looping state that overrides locomotion (casting, channel, spin)
    pub hold: Option<Anim>,
    /// one-shot request (attack, hit, cast release); consumed by the animator
    pub play: Option<Anim>,
    pub dead: bool,
    pub in_combat: bool,
    /// external animation speed multiplier (haste)
    pub rate: f32,
}

impl AnimCtl {
    pub fn trigger(&mut self, a: Anim) {
        self.play = Some(a);
    }
}

/// Link from a unit root to its glTF animation player.
#[derive(Component)]
pub struct GltfAnimator {
    pub model: CharModel,
    pub player: Option<Entity>,
    pub current: Option<Anim>,
    pub oneshot_left: f32,
    /// a creature's bite or blow (it has no clip for it): a lunge forward, 1 → 0
    pub lunge: f32,
    /// a creature fallen (no death clip): 0 → 1 as it goes over
    pub fall: f32,
}

/// Which optional mesh parts to show, tint/glow to apply once the scene is ready.
#[derive(Component, Clone)]
pub struct Look {
    pub show: Vec<String>,
    pub tint: Option<Color>,
    pub glow: Option<LinearRgba>,
    pub ghost: bool,
    /// the hero's skin: 0, gear: parts to dye, painted pieces for the bones, magic on the weapon
    pub gear: Option<std::sync::Arc<crate::gear::Gear>>,
    /// a skin painted over a creature's own colours (see `crate::paint::Skin`): 0 none
    pub skin: u8,
}

/// Marker on the visual child (holds the WorldAssetRoot).
#[derive(Component)]
pub struct VisualRoot(pub Entity);

/// Scale punch on hit.
#[derive(Component, Default)]
pub struct Punch(pub f32);

#[derive(Component)]
pub struct BlobShadow;

pub const OPTIONAL_PARTS: &[&str] = &[
    "1H_Sword_Offhand",
    "Badge_Shield",
    "Rectangle_Shield",
    "Round_Shield",
    "Spike_Shield",
    "1H_Sword",
    "2H_Sword",
    "Knight_Helmet",
    "1H_Axe_Offhand",
    "Barbarian_Round_Shield",
    "1H_Axe",
    "2H_Axe",
    "Mug",
    "Barbarian_Hat",
    "Spellbook",
    "Spellbook_open",
    "1H_Wand",
    "2H_Staff",
    "Mage_Hat",
    "Knife_Offhand",
    "1H_Crossbow",
    "2H_Crossbow",
    "Knife",
    "Throwable",
];

/// Skeleton weapons are separate glTF files attached to hand slots (and the hero's weapons of many shapes: "bits:"
/// names, in the right hand, or the left with "bits:l:").
fn skeleton_weapon_path(name: &str) -> Option<(&'static str, bool)> {
    if let Some(rest) = name.strip_prefix("bits:") {
        let (left, model) = match rest.strip_prefix("l:") {
            Some(m) => (true, m),
            None => (false, rest),
        };
        let path: &'static str = Box::leak(format!("models/weapons/bits/{model}.gltf").into_boxed_str());
        return Some((path, left));
    }
    Some(match name {
        "Skeleton_Blade" => ("models/weapons/Skeleton_Blade.gltf", false),
        "Skeleton_Axe" => ("models/weapons/Skeleton_Axe.gltf", false),
        "Skeleton_Staff" => ("models/weapons/Skeleton_Staff.gltf", false),
        "Skeleton_Crossbow" => ("models/weapons/Skeleton_Crossbow.gltf", false),
        "Skeleton_Shield_Small_A" => ("models/weapons/Skeleton_Shield_Small_A.gltf", true),
        "Skeleton_Shield_Large_A" => ("models/weapons/Skeleton_Shield_Large_A.gltf", true),
        _ => return None,
    })
}

/// Spawn the visual for a unit as a child of `root`.
pub fn spawn_visual(
    commands: &mut Commands,
    server: &AssetServer,
    root: Entity,
    model: CharModel,
    scale: f32,
    look: Look,
    proc_assets: &ProcAssets,
    meshes: &mut Assets<Mesh>,
) {
    if let Some(path) = model.gltf_path() {
        let (fit, lift) = model.fit();
        // (the worm is an earthworm's shape: as a wyrm of lava or sand it is thicker, a monster and not a bait)
        let girth = if model == CharModel::Worm { Vec3::new(1.9, 1.9, 1.0) } else { Vec3::ONE };
        let vis = commands
            .spawn((
                WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                Transform::from_scale(girth * scale * fit).with_translation(Vec3::Y * lift * scale),
                VisualRoot(root),
                look,
            ))
            .observe(on_scene_ready)
            .id();
        commands.entity(root).add_child(vis);
        commands.entity(root).try_insert(GltfAnimator { model, player: None, current: None, oneshot_left: 0.0, lunge: 0.0, fall: 0.0 });
    } else {
        let rig = build_creature(commands, proc_assets, meshes, model, scale, &look);
        commands.entity(root).add_child(rig);
    }
    // blob shadow
    let shadow = commands
        .spawn((
            Mesh3d(proc_assets.blob_mesh.clone()),
            MeshMaterial3d(proc_assets.blob_mat.clone()),
            Transform::from_xyz(0.0, 0.06, 0.0).with_scale(Vec3::new(1.6 * scale, 1.0, 1.6 * scale)),
            NotShadowCaster,
            BlobShadow,
        ))
        .id();
    commands.entity(root).add_child(shadow);
}

#[derive(Resource, Default)]
pub struct TintCache(pub HashMap<(AssetId<StandardMaterial>, u64), Handle<StandardMaterial>>);

#[derive(bevy::ecs::system::SystemParam)]
pub struct SceneReadyQueries<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    names: Query<'w, 's, &'static Name>,
    looks: Query<'w, 's, (&'static Look, &'static VisualRoot)>,
    transforms: Query<'w, 's, &'static Transform>,
    players: Query<'w, 's, Entity, With<AnimationPlayer>>,
    mesh_mats: Query<'w, 's, &'static MeshMaterial3d<StandardMaterial>>,
    animators: Query<'w, 's, &'static mut GltfAnimator>,
    parents: Query<'w, 's, &'static ChildOf>,
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct SceneReadyRes<'w> {
    ga: Res<'w, GameAssets>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    cache: ResMut<'w, TintCache>,
    server: Res<'w, AssetServer>,
    tints: ResMut<'w, crate::paint::TintOf>,
    skins: ResMut<'w, crate::paint::SkinOf>,
    looks: ResMut<'w, crate::paint::LookOf>,
    pa: Res<'w, ProcAssets>,
}

/// Put the hero's gear on their figure: the painted pieces on their bones (placed by where the bones are at rest),
/// their own parts dyed to match, and the magic of a fine weapon in their hand.
#[allow(clippy::too_many_arguments)]
fn put_on_gear(
    commands: &mut Commands,
    vis: Entity,
    gear: &crate::gear::Gear,
    children: &Query<&Children>,
    names: &Query<&Name>,
    transforms: &Query<&Transform>,
    mesh_mats: &Query<&MeshMaterial3d<StandardMaterial>>,
    parents: &Query<&ChildOf>,
    materials: &mut Assets<StandardMaterial>,
    cache: &mut TintCache,
    tints: &mut crate::paint::TintOf,
    looks: &mut crate::paint::LookOf,
    pa: &ProcAssets,
) {
    // where every bone is at rest, in the figure's own space. (The head as the figure has it, unshrunk: whether the
    // smaller heroic head (`heroic_heads`) was already set this frame depends on when the figure came up, and a piece
    // placed against the shrunk head was put back at full size and stood off it: the cuts of hair above the crown
    // floated, a mane stood out round the head like a plate. Placed against the head at its own size, every piece
    // shrinks with it.)
    let mut rest: HashMap<Entity, Mat4> = HashMap::default();
    let mut stack: Vec<(Entity, Mat4)> = children.get(vis).map(|c| c.iter().map(|e| (e, Mat4::IDENTITY)).collect()).unwrap_or_default();
    while let Some((e, parent)) = stack.pop() {
        let mut tf = transforms.get(e).copied().unwrap_or_default();
        if names.get(e).is_ok_and(|n| n.as_str() == "head") {
            tf.scale = Vec3::ONE;
        }
        let m = parent * tf.to_matrix();
        rest.insert(e, m);
        if let Ok(ch) = children.get(e) {
            stack.extend(ch.iter().map(|c| (c, m)));
        }
    }
    for d in children.iter_descendants(vis) {
        let Ok(name) = names.get(d) else { continue };
        let n = name.as_str();
        // the painted pieces on this bone
        for p in gear.pieces.iter().filter(|p| p.bone == n) {
            let Some(b) = rest.get(&d) else { continue };
            let local = b.inverse() * p.at;
            let mat = if p.glows { pa.glow_mat.clone() } else { pa.mat.clone() };
            let piece = commands.spawn((Mesh3d(p.mesh.clone()), MeshMaterial3d(mat), Transform::from_matrix(local), bevy::light::NotShadowCaster)).id();
            commands.entity(d).add_child(piece);
        }
        // the magic of a fine weapon
        for a in gear.auras.iter().filter(|a| a.hand == n) {
            let e = commands.spawn((Transform::from_translation(a.offset), Visibility::default(), crate::magic::spells::Aura { school: a.school, size: a.size, lift: 0.0 })).id();
            commands.entity(d).add_child(e);
        }
    }
    // the figure's own parts: dyed (by name, or all of them), and their skin and hair restyled (the hair on the head)
    for t in children.iter_descendants(vis) {
        let Ok(mm) = mesh_mats.get(t) else { continue };
        // (a part is named on its mesh, or on the node its mesh's pieces hang from)
        let own = names.get(t).ok().map(|n| n.as_str());
        let up = parents.get(t).ok().and_then(|p| names.get(p.parent()).ok()).map(|n| n.as_str());
        let named = [own, up].into_iter().flatten();
        let head = named.clone().any(|n| n.ends_with("_Head"));
        // (a townsperson's clothes in their colour, but not their face)
        let dye = named.clone().find_map(|n| gear.dye.iter().find(|(part, _)| part == n).map(|(_, c)| *c)).or(gear.tint_all.filter(|_| !head));
        let hair = gear.hair.filter(|_| head);
        if dye.is_none() && gear.skin.is_none() && hair.is_none() {
            continue;
        }
        let bits = |c: Option<LinearRgba>| c.map(|c| ((c.red * 255.0) as u64) << 16 | ((c.green * 255.0) as u64) << 8 | (c.blue * 255.0) as u64 | 1 << 24).unwrap_or(0);
        let key = 1u64 << 62 ^ bits(dye) ^ bits(gear.skin).rotate_left(21) ^ bits(hair).rotate_left(42);
        let id = mm.0.id();
        let handle = if let Some(h) = cache.0.get(&(id, key)) {
            h.clone()
        } else if let Some(base) = materials.get(&mm.0).cloned() {
            let h = materials.add(base);
            if let Some(c) = dye {
                tints.0.insert(h.id(), c);
            }
            let v = |c: Option<LinearRgba>| c.map(|c| Vec4::new(c.red, c.green, c.blue, 1.0)).unwrap_or(Vec4::ZERO);
            if gear.skin.is_some() || hair.is_some() {
                looks.0.insert(h.id(), (v(gear.skin), v(hair)));
            }
            cache.0.insert((id, key), h.clone());
            h
        } else {
            continue;
        };
        commands.entity(t).try_insert(MeshMaterial3d(handle));
    }
}

fn on_scene_ready(ev: On<WorldInstanceReady>, mut commands: Commands, mut q: SceneReadyQueries, mut r: SceneReadyRes) {
    let children = &q.children;
    let names = &q.names;
    let looks = &q.looks;
    let players = &q.players;
    let mesh_mats = &q.mesh_mats;
    let animators = &mut q.animators;
    let ga = &r.ga;
    let materials = &mut r.materials;
    let cache = &mut r.cache;
    let tints = &mut r.tints;
    let skins = &mut r.skins;
    let server = &r.server;
    let vis = ev.entity;
    let Ok((look, vroot)) = looks.get(vis) else { return };
    let root = vroot.0;
    let model = animators.get(root).map(|a| a.model).ok();
    if let Some(gear) = look.gear.clone() {
        put_on_gear(&mut commands, vis, &gear, children, names, &q.transforms, mesh_mats, &q.parents, materials, cache, tints, &mut r.looks, &r.pa);
    }
    let mut capes_hidden = Vec::new();
    for d in children.iter_descendants(vis) {
        if let Ok(name) = names.get(d) {
            let n = name.as_str();
            if OPTIONAL_PARTS.contains(&n) && !look.show.iter().any(|s| s == n) {
                commands.entity(d).try_insert(Visibility::Hidden);
            }
            // (the hero wears a cape only with something on their body)
            if look.gear.is_some() && n.ends_with("_Cape") && !look.show.iter().any(|s| s == n) {
                commands.entity(d).try_insert(Visibility::Hidden);
                capes_hidden.push(d);
            }
            // skeleton weapons on hand slots
            if n == "handslot.r" || n == "handslot.l" {
                for w in &look.show {
                    if let Some((path, left)) = skeleton_weapon_path(w) {
                        if left == (n == "handslot.l") {
                            let wpn = commands
                                .spawn((WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))), Transform::IDENTITY))
                                .id();
                            commands.entity(d).add_child(wpn);
                        }
                    }
                }
            }
        }
        if players.get(d).is_ok() {
            if let Some(m) = model {
                if let Some(anims) = ga.anims.get(&m) {
                    let mut transitions = AnimationTransitions::new();
                    commands.entity(d).try_insert((AnimationGraphHandle(anims.graph.clone()), transitions.clone()));
                    let _ = &mut transitions;
                    if let Ok(mut a) = animators.get_mut(root) {
                        a.player = Some(d);
                        a.current = None;
                    }
                }
            }
        }
        if look.tint.is_some() || look.glow.is_some() || look.ghost || look.skin != 0 {
            if let Ok(mm) = mesh_mats.get(d) {
                let key_t = look.tint.map(|c| c.to_srgba()).unwrap_or(Srgba::WHITE);
                let key = ((key_t.red * 255.0) as u64) << 40
                    | ((key_t.green * 255.0) as u64) << 32
                    | ((key_t.blue * 255.0) as u64) << 24
                    | look.glow.map(|g| ((g.red * 10.0) as u64) << 16 | ((g.green * 10.0) as u64) << 8 | (g.blue * 10.0) as u64).unwrap_or(0)
                    | if look.ghost { 1 << 63 } else { 0 }
                    | (look.skin as u64) << 56;
                let id = mm.0.id();
                let handle = if let Some(h) = cache.0.get(&(id, key)) {
                    h.clone()
                } else if let Some(base) = materials.get(&mm.0).cloned() {
                    let mut m = base;
                    // (a ghost is all one colour; anyone else has only their clothes dyed, when they are painted)
                    let mut dye = None;
                    if let Some(t) = look.tint {
                        // (a creature's colours are in its vertices: the tint is laid over them as its base colour)
                        if model.is_some_and(|m| m.is_creature()) && !look.ghost {
                            let tl = t.to_linear();
                            m.base_color = Color::LinearRgba(LinearRgba::new(tl.red * 1.7, tl.green * 1.7, tl.blue * 1.7, 1.0));
                        } else if look.ghost {
                            let a = m.base_color.to_linear();
                            let b = t.to_linear();
                            m.base_color = Color::LinearRgba(LinearRgba::new(a.red * b.red * 1.25, a.green * b.green * 1.25, a.blue * b.blue * 1.25, a.alpha));
                        } else {
                            dye = Some(t.to_linear());
                        }
                    }
                    if let Some(g) = look.glow {
                        m.emissive = g;
                    }
                    if look.ghost {
                        m.alpha_mode = AlphaMode::Blend;
                        let mut c = m.base_color.to_linear();
                        c.alpha = 0.6;
                        m.base_color = Color::LinearRgba(c);
                    }
                    let h = materials.add(m);
                    if let Some(t) = dye {
                        tints.0.insert(h.id(), t);
                    }
                    if look.skin != 0 {
                        skins.0.insert(h.id(), look.skin);
                    }
                    cache.0.insert((id, key), h.clone());
                    h
                } else {
                    continue;
                };
                commands.entity(d).try_insert(MeshMaterial3d(handle));
            }
        }
    }
}

fn drive_gltf_anims(
    time: Res<Time>,
    ga: Res<GameAssets>,
    mut q: Query<(&mut GltfAnimator, &mut AnimCtl, Option<&Far>)>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    let dt = time.delta_secs();
    for (mut an, mut ctl, far) in &mut q {
        if far.is_some_and(|f| f.0) {
            continue;
        }
        let Some(pe) = an.player else { continue };
        let Ok((mut player, mut tr)) = players.get_mut(pe) else { continue };
        let Some(anims) = ga.anims.get(&an.model) else { continue };
        an.oneshot_left -= dt;
        let rate = if ctl.rate > 0.0 { ctl.rate } else { 1.0 };
        let mut want: Option<(Anim, bool)> = None;
        if ctl.dead {
            want = Some((Anim::Death, true));
        } else if an.current == Some(Anim::Death) {
            // brought back to life: they get up off the ground (the death clip waits on and on, so that the body
            // stays down, and is done with here)
            an.oneshot_left = 0.0;
            ctl.play = None;
            want = Some((Anim::Awaken, true));
        } else if let Some(p) = ctl.play.take() {
            want = Some((p, true));
        } else if an.oneshot_left > 0.0 && !(an.current == Some(Anim::Awaken) && ctl.speed > 0.4) {
            // let the one-shot finish (getting up is cut short by walking off)
        } else if let Some(h) = ctl.hold {
            want = Some((h, false));
        } else {
            let loco = if ctl.speed > 4.6 {
                Anim::Run
            } else if ctl.speed > 0.4 {
                Anim::Walk
            } else if ctl.in_combat {
                Anim::CombatIdle
            } else {
                Anim::Idle
            };
            want = Some((loco, false));
        }
        let Some((a, oneshot)) = want else { continue };
        // (a creature has no clips for blows or for dying: it lunges, or goes over, and its legs keep still)
        if an.model.is_creature() && !anims.nodes.contains_key(&a) {
            if matches!(a, Anim::AttackA | Anim::AttackB | Anim::AttackC | Anim::Attack2H | Anim::Stab | Anim::Kick | Anim::Spin | Anim::CastRelease | Anim::Shoot) {
                an.lunge = 1.0;
                continue;
            }
            if a == Anim::Death {
                if an.current != Some(Anim::Death) {
                    if let Some(idx) = anims.nodes.get(&Anim::Idle) {
                        tr.play(&mut player, *idx, Duration::from_millis(200)).set_speed(0.0);
                    }
                    an.current = Some(Anim::Death);
                }
                continue;
            }
            if a == Anim::Awaken {
                an.fall = 0.0;
                an.current = None;
                continue;
            }
        }
        if an.current == Some(a) && !oneshot {
            // adjust locomotion speed
            if let Some(idx) = anims.nodes.get(&a) {
                if let Some(active) = player.animation_mut(*idx) {
                    let s = match a {
                        Anim::Walk => (ctl.speed / 2.6).clamp(0.6, 1.6),
                        Anim::Run => (ctl.speed / 6.5).clamp(0.7, 1.5),
                        _ => rate,
                    };
                    active.set_speed(s);
                }
            }
            continue;
        }
        if an.current == Some(Anim::Death) && ctl.dead {
            continue;
        }
        let Some(idx) = anims.nodes.get(&a).or_else(|| anims.nodes.get(&Anim::Idle)) else { continue };
        let fade = if oneshot { 90 } else { 180 };
        let active = tr.play(&mut player, *idx, Duration::from_millis(fade));
        if oneshot && !a.looping() {
            active.set_speed(rate);
            let dur = anims.durations.get(&a).copied().unwrap_or(1.0);
            an.oneshot_left = if a == Anim::Death { 999.0 } else { (dur / rate - 0.1).max(0.2) };
        } else {
            active.repeat();
        }
        an.current = Some(a);
    }
}

/// The creatures' lunge when they strike and their fall when they die (they have no clips for either).
fn creature_motion(time: Res<Time>, mut q: Query<(&mut GltfAnimator, &AnimCtl, &Children)>, mut vis: Query<&mut Transform, With<VisualRoot>>) {
    let dt = time.delta_secs();
    for (mut an, ctl, children) in &mut q {
        if !an.model.is_creature() {
            continue;
        }
        an.lunge = (an.lunge - dt * 3.2).max(0.0);
        an.fall = if ctl.dead { (an.fall + dt * 2.2).min(1.0) } else { 0.0 };
        let (_, lift) = an.model.fit();
        for c in children.iter() {
            if let Ok(mut tf) = vis.get_mut(c) {
                let s = tf.scale.x;
                let reach = (an.lunge * std::f32::consts::PI).sin();
                let f = an.fall * an.fall * (3.0 - 2.0 * an.fall);
                tf.translation = Vec3::new(0.0, lift * s / an.model.fit().0.max(0.01) * (1.0 - f) - f * 0.15, reach * 0.45);
                tf.rotation = Quat::from_rotation_z(f * 1.45) * Quat::from_rotation_x(-reach * 0.18);
            }
        }
    }
}

// ---------------------------------------------------------------- procedural creatures

#[derive(Resource)]
pub struct ProcAssets {
    pub mat: Handle<StandardMaterial>,
    /// fur, wool and leaves: touches of a brush, as the trees' crowns are painted
    pub fur: Handle<crate::paint::LeafMat>,
    pub glow_mat: Handle<StandardMaterial>,
    pub ghost_mat: Handle<StandardMaterial>,
    pub blob_mesh: Handle<Mesh>,
    pub blob_mat: Handle<StandardMaterial>,
}

fn setup_proc_assets(
    mut commands: Commands,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut leaves: ResMut<Assets<crate::paint::LeafMat>>,
    dyn_tex: Res<crate::paint::PaintDynTex>,
) {
    let blob = images.add({
        let size = 64u32;
        let mut data = Vec::new();
        for j in 0..size {
            for i in 0..size {
                let x = (i as f32 + 0.5) / size as f32 * 2.0 - 1.0;
                let y = (j as f32 + 0.5) / size as f32 * 2.0 - 1.0;
                let r = (x * x + y * y).sqrt();
                let a = ((1.0 - r).max(0.0)).powf(0.8) * 0.5;
                data.extend_from_slice(&[0, 0, 10, (a * 255.0) as u8]);
            }
        }
        Image::new(
            bevy::render::render_resource::Extent3d { width: size, height: size, depth_or_array_layers: 1 },
            bevy::render::render_resource::TextureDimension::D2,
            data,
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
            bevy::asset::RenderAssetUsages::RENDER_WORLD,
        )
    });
    commands.insert_resource(ProcAssets {
        mat: mats.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.75, ..default() }),
        fur: leaves.add(crate::paint::LeafMat { pd: dyn_tex.0.clone() }),
        glow_mat: mats.add(StandardMaterial { base_color: Color::WHITE, unlit: true, ..default() }),
        ghost_mat: mats.add(StandardMaterial { base_color: Color::srgba(1.0, 1.0, 1.0, 0.65), alpha_mode: AlphaMode::Blend, unlit: true, ..default() }),
        blob_mesh: meshes.add(Plane3d::default().mesh().size(1.0, 1.0)),
        blob_mat: mats.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(blob),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            depth_bias: 4.0,
            ..default()
        }),
    });
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Body,
    Head,
    LegFL,
    LegFR,
    LegBL,
    LegBR,
    ArmL,
    ArmR,
    Tail,
    Float,
    Segment(u8),
    /// the lower legs of a beast with knees (the steed): hung from the end of the upper leg of the same corner
    ShinFL,
    ShinFR,
    ShinBL,
    ShinBR,
}

#[derive(Component)]
pub struct ProcPart {
    pub part: Part,
    pub base: Transform,
}

#[derive(Component)]
pub struct ProcRig {
    pub model: CharModel,
    pub phase: f32,
    pub attack: f32,
    pub hit: f32,
    pub death: f32,
    pub cast: f32,
}

fn col(hex: u32, tint: Option<Color>) -> LinearRgba {
    let c = lin(hex);
    if let Some(t) = tint {
        let t = t.to_linear();
        LinearRgba::rgb(c.red * t.red * 1.6, c.green * t.green * 1.6, c.blue * t.blue * 1.6)
    } else {
        c
    }
}

/// How a creature's coat is painted: touches of a brush over its parts (see [`fur`]).
#[derive(Clone, Copy, Debug)]
pub struct Fur {
    /// the touch: 0 leaves, 1 a spray of hairs, 2 a soft mass (wool, mud)
    pub kind: f32,
    /// how big a touch is (m, before the creature's own scale)
    pub size: f32,
    /// touches per square metre of the part's surface
    pub density: f32,
    /// only the head (a treant's crown)
    pub head_only: bool,
    /// only the body (a sheep's fleece: its face and legs are bare)
    pub body_only: bool,
}

/// What a creature's parts are painted with.
pub struct Brush {
    pub mat: Handle<StandardMaterial>,
    pub fur: Option<(Fur, Handle<crate::paint::LeafMat>)>,
    pub seed: u64,
    /// which kind of creature (and colour) the parts are for, and how many have been made: creatures of a kind share
    /// their meshes (a coat is thousands of touches: one per kind, not one per creature)
    pub kind: u64,
    pub n: std::cell::Cell<u32>,
}

type PartMeshes = (Handle<Mesh>, Option<Handle<Mesh>>);
static PART_CACHE: std::sync::Mutex<Option<HashMap<(u64, u32), PartMeshes>>> = std::sync::Mutex::new(None);

fn fur_for(model: CharModel) -> Option<Fur> {
    let f = |kind: f32, size: f32, density: f32| Some(Fur { kind, size, density, head_only: false, body_only: false });
    match model {
        CharModel::Boar => f(1.0, 0.075, 270.0),
        CharModel::Wolf => f(2.0, 0.085, 280.0),
        CharModel::Bear => f(2.0, 0.12, 190.0),
        // (a short, sleek coat: fine hairs, close together)
        CharModel::Horse => f(1.0, 0.055, 300.0),
        CharModel::Sheep => Some(Fur { kind: 2.0, size: 0.12, density: 220.0, head_only: false, body_only: true }),
        CharModel::Yeti => f(1.0, 0.16, 120.0),
        CharModel::Mudling => f(2.0, 0.1, 160.0),
        CharModel::Spider => f(1.0, 0.08, 130.0),
        CharModel::Treant => Some(Fur { kind: 0.0, size: 0.34, density: 32.0, head_only: true, body_only: false }),
        _ => None,
    }
}

/// Touches of a brush laid over a part's surface (its larger pieces: eyes, tusks, noses and the like are left bare
/// to be seen), each facing out from the surface where it lies and coloured as the surface is there.
pub fn fur(mb: &MeshBuf, f: Fur, seed: u64) -> Option<crate::paint::flora::Dabs> {
    let n = mb.pos.len();
    if n < 3 || mb.idx.len() < 3 {
        return None;
    }
    // which piece each corner belongs to (pieces share no corners)
    let mut root: Vec<u32> = (0..n as u32).collect();
    fn find(r: &mut [u32], mut i: u32) -> u32 {
        while r[i as usize] != i {
            r[i as usize] = r[r[i as usize] as usize];
            i = r[i as usize];
        }
        i
    }
    let tris: Vec<[u32; 3]> = mb.idx.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
    for t in &tris {
        let a = find(&mut root, t[0]);
        for &b in &t[1..] {
            let b = find(&mut root, b);
            if a != b {
                root[b as usize] = a;
            }
        }
    }
    let p = |i: u32| Vec3::from_array(mb.pos[i as usize]);
    let area = |t: &[u32; 3]| (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0])).length() * 0.5;
    let mut piece: HashMap<u32, f32> = HashMap::default();
    for t in &tris {
        let r = find(&mut root, t[0]);
        *piece.entry(r).or_insert(0.0) += area(t);
    }
    let biggest = piece.values().cloned().fold(0.0, f32::max);
    let mut cum: Vec<(f32, usize)> = Vec::new();
    let mut total = 0.0;
    for (i, t) in tris.iter().enumerate() {
        let r = find(&mut root, t[0]);
        if piece[&r] < biggest * 0.12 {
            continue;
        }
        total += area(t);
        cum.push((total, i));
    }
    if total <= 0.0 {
        return None;
    }
    let mut rng = Rng::new(seed);
    let count = ((total * f.density) as usize).clamp(6, 900);
    let mut d = crate::paint::flora::Dabs::default();
    for _ in 0..count {
        let x = rng.f() * total;
        let k = cum.partition_point(|c| c.0 < x).min(cum.len() - 1);
        let t = tris[cum[k].1];
        let (mut u, mut v) = (rng.f(), rng.f());
        if u + v > 1.0 {
            u = 1.0 - u;
            v = 1.0 - v;
        }
        let w = 1.0 - u - v;
        let at = p(t[0]) * w + p(t[1]) * u + p(t[2]) * v;
        let nr = |i: u32| Vec3::from_array(mb.nrm[i as usize]);
        let nrm = (nr(t[0]) * w + nr(t[1]) * u + nr(t[2]) * v).normalize_or(Vec3::Y);
        let c = |i: u32| Vec3::new(mb.col[i as usize][0], mb.col[i as usize][1], mb.col[i as usize][2]);
        let colour = (c(t[0]) * w + c(t[1]) * u + c(t[2]) * v) * (0.8 + 0.4 * rng.f());
        let s = f.size * (0.8 + 0.4 * rng.f());
        let turn = if f.kind > 0.5 && f.kind < 1.5 { (rng.f() - 0.5) * 1.4 } else { rng.f() * std::f32::consts::TAU };
        d.add(
            at + nrm * s * 0.25,
            crate::paint::flora::Touch { w: s, h: s * (1.1 + 0.4 * rng.f()), turn, seed: rng.f(), kind: f.kind, colour, normal: nrm, inner: 0.55 + 0.45 * rng.f(), sway: 0.0 },
        );
    }
    Some(d)
}

fn part(commands: &mut Commands, meshes: &mut Assets<Mesh>, brush: &Brush, mb: MeshBuf, tf: Transform, p: Part) -> Entity {
    let no = brush.n.get();
    brush.n.set(no + 1);
    let key = (brush.kind, no);
    let cached = PART_CACHE.lock().ok().and_then(|c| c.as_ref().and_then(|m| m.get(&key).cloned()));
    let (body, coat_mesh) = match cached.filter(|(b, _)| meshes.contains(b)) {
        Some(c) => c,
        None => {
            let made = part_meshes(meshes, brush, mb, p);
            if let Ok(mut c) = PART_CACHE.lock() {
                c.get_or_insert_with(HashMap::default).insert(key, made.clone());
            }
            made
        }
    };
    let e = commands.spawn((Mesh3d(body), MeshMaterial3d(brush.mat.clone()), tf, ProcPart { part: p, base: tf })).id();
    if let (Some(cm), Some((_, mat))) = (coat_mesh, brush.fur.as_ref()) {
        let coat_e = commands.spawn((Mesh3d(cm), MeshMaterial3d(mat.clone()), Transform::IDENTITY, NotShadowCaster)).id();
        // (a furred part has no ink line: its coat is its edge)
        commands.entity(e).try_insert(crate::paint::ink::Inked).add_child(coat_e);
    }
    e
}

fn part_meshes(meshes: &mut Assets<Mesh>, brush: &Brush, mut mb: MeshBuf, p: Part) -> PartMeshes {
    let coat = brush.fur.as_ref().filter(|(f, _)| (!f.head_only || p == Part::Head) && (!f.body_only || p == Part::Body));
    // (finer on the head, so that a snout and ears read; only a thin coat on legs and arms, so that they read as legs)
    let (ks, kd) = match p {
        Part::Head => (0.62, 1.8),
        Part::LegFL | Part::LegFR | Part::LegBL | Part::LegBR | Part::ShinFL | Part::ShinFR | Part::ShinBL | Part::ShinBR => (0.5, 0.6),
        Part::ArmL | Part::ArmR | Part::Tail => (0.7, 0.9),
        _ => (1.0, 1.0),
    };
    let dabs = coat.and_then(|(f, _)| {
        let f = Fur { size: f.size * if f.head_only { 1.0 } else { ks }, density: f.density * if f.head_only { 1.0 } else { kd }, ..*f };
        fur(&mb, f, brush.seed.wrapping_add(mb.pos.len() as u64 * 7919 + mb.idx.len() as u64))
    });
    if dabs.is_some() {
        // (under the coat the body is darker, so that between the touches it reads as depth)
        for c in mb.col.iter_mut() {
            c[0] *= 0.5;
            c[1] *= 0.5;
            c[2] *= 0.5;
        }
    }
    let body = meshes.add(mb.build());
    let coat_mesh = if coat.is_some() { dabs.map(|d| meshes.add(d.build())) } else { None };
    (body, coat_mesh)
}

fn solid(mesh: &Mesh, tf: Transform, c: LinearRgba) -> MeshBuf {
    let mut mb = MeshBuf::default();
    mb.add_solid(mesh, tf, c);
    mb
}

fn shaded(mesh: &Mesh, tf: Transform, dark: LinearRgba, light: LinearRgba) -> MeshBuf {
    let mut mb = MeshBuf::default();
    mb.add(mesh, tf, move |_, _, n| mix(dark, light, n.y * 0.5 + 0.5));
    mb
}

fn eyes(mb: &mut MeshBuf, x: f32, y: f32, z: f32, r: f32, c: LinearRgba) {
    mb.add_solid(&ico(r, 1), Transform::from_xyz(-x, y, z), c);
    mb.add_solid(&ico(r, 1), Transform::from_xyz(x, y, z), c);
}

/// A smooth body lofted through rings along local z, each ring (z, y, half-width, half-height), its ends closed.
pub fn loft(rings: &[(f32, f32, f32, f32)], segs: usize) -> Mesh {
    let tau = std::f32::consts::TAU;
    let mut pos: Vec<[f32; 3]> = Vec::new();
    for &(z, y, rx, ry) in rings {
        for j in 0..segs {
            let a = j as f32 / segs as f32 * tau;
            pos.push([a.cos() * rx, y + a.sin() * ry, z]);
        }
    }
    let nr = rings.len();
    let mut idx: Vec<u32> = Vec::new();
    for i in 0..nr - 1 {
        for j in 0..segs {
            let a = (i * segs + j) as u32;
            let b = (i * segs + (j + 1) % segs) as u32;
            let c = ((i + 1) * segs + j) as u32;
            let d = ((i + 1) * segs + (j + 1) % segs) as u32;
            idx.extend_from_slice(&[a, b, c, b, d, c]);
        }
    }
    let (f0, f1) = (rings[0], rings[nr - 1]);
    let c0 = pos.len() as u32;
    pos.push([0.0, f0.1, f0.0 - f0.2.min(f0.3) * 0.6]);
    let c1 = pos.len() as u32;
    pos.push([0.0, f1.1, f1.0 + f1.2.min(f1.3) * 0.6]);
    let o = ((nr - 1) * segs) as u32;
    for j in 0..segs {
        let a = j as u32;
        let b = ((j + 1) % segs) as u32;
        idx.extend_from_slice(&[c0, b, a, c1, o + a, o + b]);
    }
    let mut nrm = vec![Vec3::ZERO; pos.len()];
    for t in idx.chunks_exact(3) {
        let (p0, p1, p2) = (Vec3::from_array(pos[t[0] as usize]), Vec3::from_array(pos[t[1] as usize]), Vec3::from_array(pos[t[2] as usize]));
        let n = (p1 - p0).cross(p2 - p0);
        for &k in t {
            nrm[k as usize] += n;
        }
    }
    let nrm: Vec<[f32; 3]> = nrm.iter().map(|n| n.normalize_or(Vec3::Y).to_array()).collect();
    Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nrm)
        .with_inserted_indices(bevy::mesh::Indices::U32(idx))
}

/// A four-footed beast, built as an animal is shaped: a body lofted along its spine (deep in the chest, narrower at
/// the hips, the line of its back and belly), a head with its brow and its snout, ears, legs that taper from the
/// thigh to the foot, a tail. Its coat is painted over it (see [`fur`]).
fn quadruped(commands: &mut Commands, meshes: &mut Assets<Mesh>, m: &Brush, model: CharModel, t: Option<Color>) -> Vec<Entity> {
    type Rings = &'static [(f32, f32, f32, f32)];
    struct Q {
        back: LinearRgba,
        belly: LinearRgba,
        dark: LinearRgba,
        body: Rings,
        head_at: Vec3,
        head: Rings,
        leg: Rings,
        hips: [Vec3; 2],
        tail_at: Vec3,
        tail: Rings,
        tail_tilt: f32,
    }
    let q = match model {
        CharModel::Boar => Q {
            back: col(0x5a3e2c, t),
            belly: col(0x8a6a54, t),
            dark: col(0x24180f, None),
            body: &[(-0.62, 0.62, 0.06, 0.07), (-0.52, 0.63, 0.24, 0.27), (-0.3, 0.66, 0.32, 0.34), (-0.02, 0.7, 0.35, 0.38), (0.24, 0.75, 0.34, 0.41), (0.42, 0.72, 0.28, 0.33), (0.56, 0.67, 0.17, 0.21)],
            head_at: Vec3::new(0.0, 0.68, 0.58),
            head: &[(-0.12, 0.02, 0.17, 0.19), (0.02, 0.02, 0.2, 0.2), (0.16, -0.02, 0.17, 0.16), (0.3, -0.06, 0.12, 0.11), (0.4, -0.08, 0.1, 0.09)],
            leg: &[(0.0, 0.0, 0.09, 0.1), (0.18, 0.0, 0.08, 0.09), (0.32, 0.0, 0.05, 0.055), (0.44, 0.0, 0.048, 0.05), (0.5, 0.0, 0.056, 0.06)],
            hips: [Vec3::new(0.2, 0.5, 0.36), Vec3::new(0.2, 0.5, -0.38)],
            tail_at: Vec3::new(0.0, 0.66, -0.62),
            tail: &[(0.0, 0.0, 0.025, 0.025), (0.12, 0.02, 0.02, 0.02), (0.2, 0.06, 0.012, 0.012)],
            tail_tilt: -0.4,
        },
        CharModel::Wolf => Q {
            back: col(0x5c5c66, t),
            belly: col(0xbcb8b0, t),
            dark: col(0x1e1e22, None),
            body: &[(-0.6, 0.78, 0.06, 0.07), (-0.5, 0.8, 0.16, 0.19), (-0.28, 0.8, 0.18, 0.22), (-0.02, 0.82, 0.2, 0.28), (0.22, 0.86, 0.23, 0.33), (0.4, 0.9, 0.2, 0.27), (0.55, 1.0, 0.13, 0.15)],
            head_at: Vec3::new(0.0, 1.05, 0.62),
            head: &[(-0.1, 0.0, 0.13, 0.14), (0.02, 0.01, 0.15, 0.14), (0.14, -0.03, 0.1, 0.09), (0.28, -0.06, 0.06, 0.055), (0.38, -0.07, 0.04, 0.035)],
            leg: &[(0.0, 0.0, 0.075, 0.085), (0.25, 0.0, 0.06, 0.07), (0.45, 0.0, 0.04, 0.045), (0.72, 0.0, 0.035, 0.035), (0.78, 0.0, 0.045, 0.05)],
            hips: [Vec3::new(0.13, 0.78, 0.32), Vec3::new(0.13, 0.78, -0.36)],
            tail_at: Vec3::new(0.0, 0.84, -0.6),
            tail: &[(0.0, 0.0, 0.05, 0.05), (0.15, -0.02, 0.08, 0.08), (0.35, -0.06, 0.085, 0.08), (0.55, -0.08, 0.03, 0.03)],
            tail_tilt: 0.55,
        },
        CharModel::Bear => Q {
            back: col(0x4a3a30, t),
            belly: col(0x6a5446, t),
            dark: col(0x1a1410, None),
            body: &[(-0.85, 0.95, 0.1, 0.1), (-0.7, 1.0, 0.38, 0.4), (-0.4, 1.05, 0.46, 0.5), (0.0, 1.12, 0.5, 0.56), (0.3, 1.2, 0.48, 0.56), (0.55, 1.1, 0.38, 0.44), (0.75, 1.02, 0.26, 0.3)],
            head_at: Vec3::new(0.0, 1.05, 0.85),
            head: &[(-0.15, 0.0, 0.26, 0.26), (0.05, 0.02, 0.28, 0.27), (0.2, -0.04, 0.2, 0.18), (0.32, -0.08, 0.13, 0.11), (0.38, -0.09, 0.1, 0.08)],
            leg: &[(0.0, 0.0, 0.17, 0.18), (0.3, 0.0, 0.15, 0.16), (0.55, 0.0, 0.12, 0.12), (0.7, 0.0, 0.14, 0.15)],
            hips: [Vec3::new(0.3, 0.72, 0.45), Vec3::new(0.3, 0.7, -0.5)],
            tail_at: Vec3::new(0.0, 1.0, -0.88),
            tail: &[(0.0, 0.0, 0.06, 0.06), (0.08, 0.0, 0.05, 0.05)],
            tail_tilt: 0.2,
        },
        _ => Q {
            back: col(0xf2eee4, t),
            belly: col(0xd8d2c4, t),
            dark: col(0x2a2624, None),
            body: &[(-0.45, 0.62, 0.08, 0.08), (-0.38, 0.64, 0.3, 0.3), (-0.15, 0.66, 0.36, 0.36), (0.1, 0.68, 0.36, 0.36), (0.3, 0.68, 0.3, 0.32), (0.42, 0.7, 0.12, 0.14)],
            head_at: Vec3::new(0.0, 0.84, 0.45),
            head: &[(-0.06, 0.0, 0.1, 0.11), (0.06, 0.0, 0.11, 0.11), (0.16, -0.04, 0.08, 0.07), (0.24, -0.07, 0.06, 0.05)],
            leg: &[(0.0, 0.0, 0.045, 0.045), (0.42, 0.0, 0.03, 0.03), (0.48, 0.0, 0.036, 0.036)],
            hips: [Vec3::new(0.15, 0.48, 0.26), Vec3::new(0.15, 0.48, -0.28)],
            tail_at: Vec3::new(0.0, 0.66, -0.46),
            tail: &[(0.0, 0.0, 0.05, 0.05), (0.08, -0.02, 0.04, 0.04)],
            tail_tilt: 0.8,
        },
    };
    let sheep = model == CharModel::Sheep;
    let (back, belly, dark) = (q.back, q.belly, q.dark);
    let mut parts = Vec::new();
    // the body (its part sits at the middle of the spine, so that it bobs and leans about there)
    let by = q.body[q.body.len() / 2].1;
    let mut body = MeshBuf::default();
    body.add(&loft(q.body, 14), Transform::from_xyz(0.0, -by, 0.0), move |_, _, n| mix(belly, back, n.y * 0.55 + 0.55));
    if model == CharModel::Boar {
        // (a ridge of bristles along the spine, longer than the rest)
        for i in 0..9 {
            let z = 0.36 - i as f32 * 0.1;
            body.add_solid(&cone(0.05, 0.2, 4), Transform::from_xyz(0.0, 0.42 - (z - 0.2).abs() * 0.1, z).with_rotation(Quat::from_rotation_x(-0.6)), dark * 1.6);
        }
    }
    parts.push(part(commands, meshes, m, body, Transform::from_xyz(0.0, by, 0.0), Part::Body));
    // the head
    let mut head = MeshBuf::default();
    let face = if sheep { dark * 1.4 } else { back };
    let chin = if sheep { dark } else { belly };
    head.add(&loft(q.head, 12), Transform::IDENTITY, move |_, _, n| mix(chin, face, n.y * 0.5 + 0.6));
    let tip = q.head[q.head.len() - 1];
    let eye_c = if model == CharModel::Wolf { LinearRgba::rgb(2.2, 1.5, 0.3) } else { LinearRgba::rgb(0.03, 0.02, 0.02) };
    let er = (q.head[1].2 * 0.12).max(0.018);
    eyes(&mut head, q.head[1].2 * 0.62, q.head[1].1 + q.head[1].3 * 0.32, q.head[1].0 + q.head[1].2 * 0.62, er, eye_c);
    match model {
        CharModel::Boar => {
            head.add_solid(&cyl(0.085, 0.05, 10), Transform::from_xyz(0.0, tip.1, tip.0 + 0.02).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)), col(0x7a4a40, None));
            for x in [-1.0f32, 1.0] {
                head.add_solid(&cone(0.022, 0.15, 5), Transform::from_xyz(x * 0.08, tip.1 - 0.03, tip.0 - 0.07).with_rotation(Quat::from_rotation_x(-0.5) * Quat::from_rotation_z(-x * 0.35)), col(0xf4ead0, None));
                head.add_solid(&cone(0.07, 0.15, 4), Transform::from_xyz(x * 0.13, 0.17, -0.02).with_rotation(Quat::from_rotation_z(-x * 0.6) * Quat::from_rotation_x(-0.3)).with_scale(Vec3::new(1.0, 1.0, 0.45)), back * 0.8);
            }
        }
        CharModel::Wolf => {
            head.add_solid(&ico(0.035, 1), Transform::from_xyz(0.0, tip.1 + 0.005, tip.0 + 0.01), dark);
            for x in [-1.0f32, 1.0] {
                head.add_solid(&cone(0.06, 0.19, 4), Transform::from_xyz(x * 0.08, 0.14, -0.05).with_rotation(Quat::from_rotation_z(-x * 0.25)).with_scale(Vec3::new(1.0, 1.0, 0.5)), back * 0.9);
            }
        }
        CharModel::Bear => {
            head.add_solid(&ico(0.06, 1), Transform::from_xyz(0.0, tip.1, tip.0 + 0.01), dark);
            for x in [-1.0f32, 1.0] {
                head.add_solid(&ico(0.085, 1), Transform::from_xyz(x * 0.2, 0.24, -0.04).with_scale(Vec3::new(1.0, 1.0, 0.5)), back * 0.9);
            }
        }
        _ => {
            for x in [-1.0f32, 1.0] {
                head.add_solid(&ico(0.06, 1), Transform::from_xyz(x * 0.12, 0.03, -0.02).with_scale(Vec3::new(1.8, 0.5, 0.9)), dark * 1.3);
            }
            head.add_solid(&ico(0.11, 1), Transform::from_xyz(0.0, 0.1, -0.04).with_scale(Vec3::new(1.0, 0.8, 1.0)), back);
        }
    }
    parts.push(part(commands, meshes, m, head, Transform::from_translation(q.head_at), Part::Head));
    // the legs: each hangs from its hip or shoulder, tapering to the foot (the foot dark)
    let leg_len = q.leg[q.leg.len() - 1].0;
    let mut leg = MeshBuf::default();
    let foot = if sheep { dark } else { dark * 1.4 };
    let legc = if sheep { dark * 1.2 } else { back * 0.85 };
    leg.add(&loft(q.leg, 9), Transform::from_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)), move |l, _, _| if l.z > leg_len * 0.86 { foot.to_f32_array() } else { legc.to_f32_array() });
    let [front, hind] = q.hips;
    for (p, at) in [
        (Part::LegFL, Vec3::new(-front.x, front.y, front.z)),
        (Part::LegFR, front),
        (Part::LegBL, Vec3::new(-hind.x, hind.y, hind.z)),
        (Part::LegBR, hind),
    ] {
        parts.push(part(commands, meshes, m, leg.clone(), Transform::from_translation(at), p));
    }
    // the tail
    let mut tail = MeshBuf::default();
    let tail_c = if sheep { back } else { back * 0.9 };
    tail.add(&loft(q.tail, 8), Transform::IDENTITY, move |_, _, _| tail_c.to_f32_array());
    parts.push(part(commands, meshes, m, tail, Transform::from_translation(q.tail_at).with_rotation(Quat::from_rotation_y(std::f32::consts::PI) * Quat::from_rotation_x(q.tail_tilt)), Part::Tail));
    parts
}

/// The steed's measures: the height of the shoulder and hip joints, and the length of the upper legs (front, hind).
pub const HORSE_HIP_Y: [f32; 2] = [1.08, 1.12];
pub const HORSE_UPPER: [f32; 2] = [0.5, 0.54];
/// Where the rider sits: the top of the saddle (rig space).
pub const HORSE_SEAT: Vec3 = Vec3::new(0.0, 1.66, 0.02);

/// The Glutross, the ember steed: a horse as a horse is shaped (a deep chest and a long barrel, the croup round over
/// strong hindquarters, a long arched neck and a long head carried low), its coat a dark chestnut painted in short
/// hairs, its mane and tail and the feathers over its hooves of living ember. Its legs bend at the knee and the hock,
/// so that it walks and gallops as a horse does (see [`drive_proc_anims`]). It wears a saddle on a red blanket,
/// stirrups, and a bridle.
fn horse(commands: &mut Commands, meshes: &mut Assets<Mesh>, m: &Brush, glow: &Brush, bare: &Brush, t: Option<Color>) -> Vec<Entity> {
    let back = col(0x5a3222, t);
    let belly = col(0x7c4a32, t);
    let dark = col(0x24150f, None);
    let ember = LinearRgba::rgb(2.6, 0.7, 0.12);
    let ember_tip = LinearRgba::rgb(3.6, 1.7, 0.35);
    let mut parts = Vec::new();
    // ---------------------------------------------------------------- the body and the neck (one part: they move as one)
    let mut body = MeshBuf::default();
    let by = 1.2;
    let rings: &[(f32, f32, f32, f32)] = &[
        (-1.0, 1.26, 0.07, 0.08),
        (-0.93, 1.27, 0.2, 0.24),
        (-0.8, 1.27, 0.29, 0.36),
        (-0.56, 1.23, 0.33, 0.42),
        (-0.24, 1.17, 0.33, 0.43),
        (0.08, 1.16, 0.34, 0.44),
        (0.4, 1.2, 0.32, 0.45),
        (0.66, 1.27, 0.25, 0.4),
        (0.84, 1.34, 0.16, 0.27),
    ];
    body.add(&loft(rings, 16), Transform::from_xyz(0.0, -by, 0.0), move |_, _, n| mix(belly, back, n.y * 0.55 + 0.6));
    // the neck, arched up and forward from the withers
    let neck_base = Vec3::new(0.0, 1.32 - by, 0.74);
    let neck_rot = Quat::from_rotation_x(-0.82);
    let neck: &[(f32, f32, f32, f32)] = &[(0.0, 0.0, 0.17, 0.27), (0.22, 0.02, 0.14, 0.23), (0.44, 0.03, 0.115, 0.18), (0.64, 0.02, 0.1, 0.14), (0.74, 0.0, 0.09, 0.12)];
    body.add(&loft(neck, 12), Transform::from_translation(neck_base).with_rotation(neck_rot), move |_, _, n| mix(belly, back, n.y * 0.5 + 0.65));
    parts.push(part(commands, meshes, m, body, Transform::from_xyz(0.0, by, 0.0), Part::Body));
    // the mane: tongues of ember along the crest of the neck, and a forelock
    let mut mane = MeshBuf::default();
    let mut mr = Rng::new(0x6a6e);
    for i in 0..22 {
        let f = (i / 2) as f32 / 10.0;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let along = 0.04 + f * 0.68 + mr.range(-0.02, 0.02);
        let ry = 0.24 - f * 0.11;
        let at = neck_base + neck_rot * Vec3::new(side * 0.03, ry, along);
        let len = (0.26 - f * 0.08) * mr.range(0.75, 1.15);
        // (tongues of flame, leaning back along the neck and falling to either side)
        let lean = Quat::from_rotation_x(-0.75 - f * 0.35 + mr.range(-0.15, 0.15)) * Quat::from_rotation_z(side * mr.range(0.5, 0.9));
        mane.add(&cone(0.05, len, 5), Transform::from_translation(at + lean * Vec3::Y * len * 0.45).with_rotation(lean).with_scale(Vec3::new(1.0, 1.0, 0.55)), move |l, _, _| mix(ember, ember_tip, l.y / len + 0.5));
    }
    parts.push(part(commands, meshes, glow, mane, Transform::from_xyz(0.0, by, 0.0), Part::Body));
    // the saddle on its blanket, the girth, the stirrups hanging
    let mut tack = MeshBuf::default();
    let red = lin(0x8a2418);
    let gold = lin(0xd4a040) * 1.2;
    let leather = lin(0x5a3018);
    let seat_y = HORSE_SEAT.y - by;
    tack.add_solid(&ico(1.0, 2), Transform::from_xyz(0.0, seat_y - 0.1, 0.02).with_scale(Vec3::new(0.4, 0.07, 0.42)), red);
    for x in [-1.0f32, 1.0] {
        // (the blanket hangs down the flanks, edged with gold)
        tack.add_solid(&cuboid(0.04, 0.42, 0.72), Transform::from_xyz(x * 0.33, seat_y - 0.3, 0.02).with_rotation(Quat::from_rotation_z(x * 0.22)), red);
        tack.add_solid(&cuboid(0.05, 0.05, 0.74), Transform::from_xyz(x * 0.38, seat_y - 0.5, 0.02).with_rotation(Quat::from_rotation_z(x * 0.22)), gold);
        // the stirrup leathers and irons
        tack.add_solid(&cuboid(0.03, 0.5, 0.06), Transform::from_xyz(x * 0.36, seat_y - 0.45, 0.12), leather);
        tack.add_solid(&cuboid(0.12, 0.03, 0.1), Transform::from_xyz(x * 0.4, seat_y - 0.72, 0.12), gold * 0.8);
    }
    tack.add_solid(&ico(1.0, 2), Transform::from_xyz(0.0, seat_y, 0.02).with_scale(Vec3::new(0.24, 0.07, 0.3)), leather);
    // (the cantle behind the rider, the pommel before)
    tack.add_solid(&ico(1.0, 1), Transform::from_xyz(0.0, seat_y + 0.07, -0.22).with_scale(Vec3::new(0.2, 0.09, 0.06)), leather * 1.2);
    tack.add_solid(&ico(1.0, 1), Transform::from_xyz(0.0, seat_y + 0.07, 0.28).with_scale(Vec3::new(0.09, 0.1, 0.06)), leather * 1.2);
    tack.add_solid(&cyl(0.42, 0.06, 14), Transform::from_xyz(0.0, 1.13 - by, 0.18).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)).with_scale(Vec3::new(0.85, 1.0, 1.05)), leather * 0.8);
    parts.push(part(commands, meshes, bare, tack, Transform::from_xyz(0.0, by, 0.0), Part::Body));
    // ---------------------------------------------------------------- the head, carried low on the neck
    let head_at = Vec3::new(0.0, by, 0.0) + neck_base + neck_rot * Vec3::new(0.0, 0.0, 0.72);
    let mut head = MeshBuf::default();
    let head_rot = Quat::from_rotation_x(1.0);
    let hr: &[(f32, f32, f32, f32)] = &[(-0.08, 0.0, 0.1, 0.12), (0.06, 0.0, 0.115, 0.14), (0.24, 0.0, 0.095, 0.11), (0.42, 0.0, 0.075, 0.085), (0.52, 0.0, 0.072, 0.07), (0.58, 0.0, 0.05, 0.05)];
    head.add(&loft(hr, 12), Transform::from_rotation(head_rot), move |_, _, n| mix(belly, back, n.y * 0.5 + 0.6));
    let fwd = head_rot * Vec3::Z;
    let up = head_rot * Vec3::Y;
    // eyes at the sides, ears up from the poll, dark nostrils at the end of the muzzle
    for x in [-1.0f32, 1.0] {
        head.add_solid(&ico(0.028, 1), Transform::from_translation(fwd * 0.08 + up * 0.06 + Vec3::X * x * 0.1), LinearRgba::rgb(2.4, 1.0, 0.2));
        head.add_solid(&cone(0.045, 0.16, 4), Transform::from_translation(fwd * -0.06 + up * 0.15 + Vec3::X * x * 0.06).with_rotation(Quat::from_rotation_x(-0.25) * Quat::from_rotation_z(-x * 0.2)).with_scale(Vec3::new(1.0, 1.0, 0.55)), back * 0.9);
        head.add_solid(&ico(0.022, 1), Transform::from_translation(fwd * 0.57 + up * 0.0 + Vec3::X * x * 0.035), dark);
    }
    // the bridle: a noseband and a browband, cheekpieces, the bit, and the reins back to the withers
    head.add_solid(&cyl(0.088, 0.04, 12), Transform::from_translation(fwd * 0.4).with_rotation(head_rot * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)).with_scale(Vec3::new(1.0, 1.0, 1.05)), leather);
    head.add_solid(&cyl(0.122, 0.035, 12), Transform::from_translation(fwd * 0.0 + up * 0.03).with_rotation(head_rot * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2 - 0.4)), leather);
    for x in [-1.0f32, 1.0] {
        head.add_solid(&cuboid(0.02, 0.03, 0.42), Transform::from_translation(fwd * 0.2 + Vec3::X * x * 0.1).with_rotation(head_rot), leather);
        head.add_solid(&ico(0.025, 1), Transform::from_translation(fwd * 0.48 - up * 0.03 + Vec3::X * x * 0.075), gold);
    }
    // the forelock, of ember
    let mut forelock = MeshBuf::default();
    for x in [-0.03f32, 0.03] {
        forelock.add(&cone(0.05, 0.2, 5), Transform::from_translation(up * 0.12 + fwd * 0.02 + Vec3::X * x).with_rotation(head_rot * Quat::from_rotation_x(1.3)), move |l, _, _| mix(ember, ember_tip, l.y / 0.2 + 0.5));
    }
    parts.push(part(commands, meshes, m, head, Transform::from_translation(head_at), Part::Head));
    parts.push(part(commands, meshes, glow, forelock, Transform::from_translation(head_at), Part::Head));
    // ---------------------------------------------------------------- the legs: upper (forearm, gaskin) and lower (cannon to hoof)
    let legc = back * 0.85;
    let lowc = dark * 1.5;
    for (i, (z, upper)) in [(0.6f32, HORSE_UPPER[0]), (-0.62, HORSE_UPPER[1])].into_iter().enumerate() {
        let hy = HORSE_HIP_Y[i];
        let up_rings: Vec<(f32, f32, f32, f32)> = if i == 0 {
            vec![(-0.06, 0.0, 0.13, 0.17), (0.18, 0.0, 0.1, 0.12), (0.4, 0.0, 0.065, 0.075), (upper, 0.0, 0.06, 0.07)]
        } else {
            vec![(-0.08, 0.0, 0.15, 0.22), (0.2, 0.0, 0.11, 0.15), (0.42, 0.0, 0.07, 0.085), (upper, 0.0, 0.06, 0.075)]
        };
        let low_len = hy - upper;
        let low_rings = [(0.0, 0.0, 0.058, 0.068), (low_len * 0.55, 0.0, 0.045, 0.05), (low_len * 0.72, 0.0, 0.06, 0.062), (low_len * 0.84, 0.0, 0.055, 0.06), (low_len, 0.0, 0.085, 0.08)];
        let mut up_mb = MeshBuf::default();
        let ul = upper;
        up_mb.add(&loft(&up_rings, 10), Transform::from_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)), move |l, _, _| mix(legc, back, 1.0 - l.z / ul));
        let mut low_mb = MeshBuf::default();
        let ll = low_len;
        low_mb.add(&loft(&low_rings, 9), Transform::from_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)), move |l, _, _| if l.z > ll * 0.86 { dark.to_f32_array() } else { mix(legc, lowc, l.z / (ll * 0.6)) });
        // (feathers of ember over the hoof)
        let mut feather = MeshBuf::default();
        for k in 0..5 {
            let a = k as f32 / 5.0 * std::f32::consts::TAU;
            feather.add(&cone(0.04, 0.12, 4), Transform::from_xyz(a.cos() * 0.06, -low_len * 0.82, a.sin() * 0.06).with_rotation(Quat::from_rotation_z(a.cos() * 0.6) * Quat::from_rotation_x(-a.sin() * 0.6)), move |l, _, _| mix(ember, ember_tip, l.y / 0.12 + 0.5));
        }
        let (pl, pr, sl, sr) = if i == 0 { (Part::LegFL, Part::LegFR, Part::ShinFL, Part::ShinFR) } else { (Part::LegBL, Part::LegBR, Part::ShinBL, Part::ShinBR) };
        for (x, pu, ps) in [(-0.2f32, pl, sl), (0.2, pr, sr)] {
            parts.push(part(commands, meshes, m, up_mb.clone(), Transform::from_xyz(x, hy, z), pu));
            let knee = Transform::from_xyz(x, hy - upper, z);
            parts.push(part(commands, meshes, m, low_mb.clone(), knee, ps));
            parts.push(part(commands, meshes, glow, feather.clone(), knee, ps));
        }
    }
    // ---------------------------------------------------------------- the tail: a fall of ember from the croup
    let mut tail = MeshBuf::default();
    let mut tr = Rng::new(0x7a11);
    // (three strands falling in a curve from the croup, each of overlapping tongues)
    for strand in 0..3 {
        let sx = (strand as f32 - 1.0) * 0.045;
        for k in 0..8 {
            let f = k as f32 / 7.0;
            let at = Vec3::new(sx + tr.range(-0.02, 0.02), -f * 0.72, -0.06 - (f * 1.4).sin() * 0.2);
            let len = (0.24 - f * 0.06) * tr.range(0.8, 1.2);
            let tilt = std::f32::consts::PI - 0.35 + f * 0.5 + tr.range(-0.12, 0.12);
            tail.add(&cone(0.055 - f * 0.012, len, 5), Transform::from_translation(at).with_rotation(Quat::from_rotation_x(tilt) * Quat::from_rotation_z(tr.range(-0.2, 0.2))).with_scale(Vec3::new(1.0, 1.0, 0.6)), move |l, _, _| mix(ember, ember_tip, -l.y / len + 0.5));
        }
    }
    parts.push(part(commands, meshes, glow, tail, Transform::from_xyz(0.0, 1.3, -0.98).with_rotation(Quat::from_rotation_x(-0.35)), Part::Tail));
    parts
}

/// Build a procedural creature; returns the rig entity (child of the unit).
pub fn build_creature(commands: &mut Commands, pa: &ProcAssets, meshes: &mut Assets<Mesh>, model: CharModel, scale: f32, look: &Look) -> Entity {
    let t = look.tint;
    let rig = commands
        .spawn((Transform::from_scale(Vec3::splat(scale)), Visibility::default(), ProcRig { model, phase: 0.0, attack: 0.0, hit: 0.0, death: 0.0, cast: 0.0 }))
        .id();
    let seed = (model as u64).wrapping_mul(0x9e37_79b9);
    let tint_bits = look.tint.map(|c| {
        let c = c.to_srgba();
        ((c.red * 255.0) as u64) << 16 | ((c.green * 255.0) as u64) << 8 | (c.blue * 255.0) as u64
    });
    let kind = (model as u64) << 40 | tint_bits.unwrap_or(0xff_ffff) << 8 | u64::from(look.ghost);
    let m = Brush {
        mat: if look.ghost { pa.ghost_mat.clone() } else { pa.mat.clone() },
        fur: if look.ghost { None } else { fur_for(model).map(|f| (f, pa.fur.clone())) },
        seed,
        kind,
        n: std::cell::Cell::new(0),
    };
    let g = Brush { mat: pa.glow_mat.clone(), fur: None, seed, kind: kind ^ 0x1, n: std::cell::Cell::new(1000) };
    let mut parts: Vec<Entity> = Vec::new();
    let eye_c = LinearRgba::rgb(0.05, 0.03, 0.03);
    let glow_eye = LinearRgba::rgb(4.0, 1.2, 0.3);
    match model {
        CharModel::Boar | CharModel::Wolf | CharModel::Bear | CharModel::Sheep => {
            parts.extend(quadruped(commands, meshes, &m, model, t));
        }
        CharModel::Horse => {
            let bare = Brush { mat: pa.mat.clone(), fur: None, seed, kind: kind ^ 0x2, n: std::cell::Cell::new(2000) };
            parts.extend(horse(commands, meshes, &m, &g, &bare, t));
        }
        CharModel::Crab => {
            // a shell wider than it is long, studded; eyes on stalks; two great claws; three legs a side
            let shell = col(0xc85a3a, t);
            let under = col(0xe8c8a0, None);
            let mut body = MeshBuf::default();
            body.add(&ico(0.7, 2), Transform::from_scale(Vec3::new(1.0, 0.42, 0.72)), move |_, _, n| mix(under, shell, n.y * 0.7 + 0.5));
            for i in 0..7 {
                let a = i as f32 * 0.9;
                body.add_solid(&ico(0.08, 1), Transform::from_xyz(a.cos() * 0.4, 0.24, a.sin() * 0.28), shell * 0.75);
            }
            body.add_solid(&cone(0.06, 0.2, 4), Transform::from_xyz(-0.55, 0.12, 0.25).with_rotation(Quat::from_rotation_z(1.0)), shell * 0.8);
            body.add_solid(&cone(0.06, 0.2, 4), Transform::from_xyz(0.55, 0.12, 0.25).with_rotation(Quat::from_rotation_z(-1.0)), shell * 0.8);
            parts.push(part(commands, meshes, &m, body, Transform::from_xyz(0.0, 0.62, 0.0), Part::Body));
            let mut head = MeshBuf::default();
            for x in [-0.15f32, 0.15] {
                head.add_solid(&cyl(0.03, 0.26, 5), Transform::from_xyz(x, 0.13, 0.0), shell);
                head.add_solid(&ico(0.06, 1), Transform::from_xyz(x, 0.28, 0.02), LinearRgba::rgb(0.03, 0.02, 0.02));
            }
            parts.push(part(commands, meshes, &g, head, Transform::from_xyz(0.0, 0.78, 0.42), Part::Head));
            for (p, x) in [(Part::ArmL, -1.0f32), (Part::ArmR, 1.0)] {
                let mut arm = MeshBuf::default();
                arm.add(&capsule(0.07, 0.4), Transform::from_xyz(x * 0.15, 0.0, 0.2).with_rotation(Quat::from_rotation_x(1.2) * Quat::from_rotation_z(x * 0.5)), move |_, _, _| shell.to_f32_array());
                // the claw: a heavy palm and a hooked finger
                arm.add(&ico(0.18, 2), Transform::from_xyz(x * 0.3, 0.02, 0.5).with_scale(Vec3::new(0.8, 0.7, 1.2)), move |_, _, n| mix(shell * 0.8, shell * 1.2, n.y * 0.5 + 0.5));
                arm.add_solid(&cone(0.07, 0.32, 5), Transform::from_xyz(x * 0.3, 0.06, 0.7).with_rotation(Quat::from_rotation_x(1.4)), under * 0.8);
                arm.add_solid(&cone(0.06, 0.26, 5), Transform::from_xyz(x * 0.36, -0.06, 0.66).with_rotation(Quat::from_rotation_x(1.8)), shell * 0.9);
                parts.push(part(commands, meshes, &m, arm, Transform::from_xyz(x * 0.45, 0.6, 0.3), p));
            }
            let mut leg = MeshBuf::default();
            leg.add(&capsule(0.04, 0.45), Transform::from_xyz(0.22, 0.05, 0.0).with_rotation(Quat::from_rotation_z(-1.1)), move |_, _, _| shell.to_f32_array());
            leg.add(&capsule(0.035, 0.45), Transform::from_xyz(0.5, -0.22, 0.0).with_rotation(Quat::from_rotation_z(-0.35)), move |_, _, _| (shell * 0.85).to_f32_array());
            let legs = [Part::LegFL, Part::LegFR, Part::LegBL, Part::LegBR, Part::LegFL, Part::LegFR];
            for (i, p) in legs.iter().enumerate() {
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let z = 0.18 - (i / 2) as f32 * 0.22;
                let tf = Transform::from_xyz(side * 0.45, 0.55, z).with_rotation(Quat::from_rotation_y(if side < 0.0 { std::f32::consts::PI } else { 0.0 }));
                parts.push(part(commands, meshes, &m, leg.clone(), tf, *p));
            }
        }
        CharModel::Toad => {
            // squat and wide: a warty back, a broad mouth, eyes bulging on top, great folded hind legs
            let skin = col(0x5a7a3a, t);
            let belly = col(0xd8c890, None);
            let mut body = MeshBuf::default();
            body.add(&loft(&[(-0.55, 0.0, 0.18, 0.16), (-0.4, 0.04, 0.46, 0.36), (-0.1, 0.08, 0.58, 0.44), (0.2, 0.08, 0.54, 0.4), (0.42, 0.04, 0.36, 0.28), (0.52, 0.0, 0.14, 0.12)], 14), Transform::IDENTITY, move |_, _, n| mix(belly, skin, n.y * 0.8 + 0.55));
            for i in 0..14 {
                let a = i as f32 * 2.399;
                let r = (i as f32 / 14.0).sqrt() * 0.4;
                body.add_solid(&ico(0.045, 1), Transform::from_xyz(a.cos() * r, 0.42 - r * 0.3, a.sin() * r * 1.1 - 0.05), skin * 0.7);
            }
            parts.push(part(commands, meshes, &m, body, Transform::from_xyz(0.0, 0.5, 0.0), Part::Body));
            let mut head = MeshBuf::default();
            head.add(&ico(0.34, 2), Transform::from_scale(Vec3::new(1.25, 0.62, 1.0)), move |_, _, n| mix(belly, skin, n.y * 0.8 + 0.5));
            head.add_solid(&cyl(0.36, 0.02, 12), Transform::from_xyz(0.0, -0.06, 0.12).with_scale(Vec3::new(1.15, 1.0, 0.9)), col(0x2a1a14, None));
            for x in [-0.2f32, 0.2] {
                head.add_solid(&ico(0.1, 2), Transform::from_xyz(x, 0.2, 0.08), col(0xe8c040, None) * 1.4);
                head.add_solid(&ico(0.045, 1), Transform::from_xyz(x * 1.05, 0.22, 0.17), LinearRgba::rgb(0.02, 0.02, 0.02));
            }
            parts.push(part(commands, meshes, &m, head, Transform::from_xyz(0.0, 0.62, 0.55), Part::Head));
            let mut hind = MeshBuf::default();
            hind.add(&ico(0.22, 2), Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(0.8, 0.9, 1.5)), move |_, _, n| mix(skin * 0.7, skin, n.y * 0.5 + 0.5));
            hind.add(&capsule(0.06, 0.3), Transform::from_xyz(0.05, -0.18, 0.18).with_rotation(Quat::from_rotation_x(1.2)), move |_, _, _| (skin * 0.8).to_f32_array());
            hind.add_solid(&ico(0.09, 1), Transform::from_xyz(0.08, -0.3, 0.34).with_scale(Vec3::new(1.4, 0.4, 1.4)), skin * 0.6);
            let mut fore = MeshBuf::default();
            fore.add(&capsule(0.05, 0.28), Transform::from_xyz(0.0, -0.14, 0.0), move |_, _, _| (skin * 0.8).to_f32_array());
            fore.add_solid(&ico(0.07, 1), Transform::from_xyz(0.0, -0.3, 0.04).with_scale(Vec3::new(1.4, 0.4, 1.4)), skin * 0.6);
            for (p, x, z, l) in [(Part::LegFL, -0.36f32, 0.32f32, &fore), (Part::LegFR, 0.36, 0.32, &fore), (Part::LegBL, -0.44, -0.3, &hind), (Part::LegBR, 0.44, -0.3, &hind)] {
                parts.push(part(commands, meshes, &m, l.clone(), Transform::from_xyz(x, 0.36, z), p));
            }
        }
        CharModel::Spider => {
            let c = col(0x4a3a5a, t);
            let mut body = shaded(&ico(0.7, 2), Transform::from_xyz(0.0, 0.1, -0.6).with_scale(Vec3::new(1.0, 0.85, 1.2)), c * 0.6, c * 1.3);
            body.add_solid(&ico(0.2, 1), Transform::from_xyz(0.0, 0.55, -0.7), col(0xc02020, None) * 1.5);
            parts.push(part(commands, meshes, &m, body, Transform::from_xyz(0.0, 0.8, 0.0), Part::Body));
            let mut head = shaded(&ico(0.4, 2), Transform::IDENTITY, c * 0.6, c);
            for i in 0..4 {
                let x = (i as f32 - 1.5) * 0.12;
                head.add_solid(&ico(0.06, 1), Transform::from_xyz(x, 0.15, 0.33), glow_eye * 0.6);
            }
            head.add_solid(&cone(0.05, 0.25, 4), Transform::from_xyz(-0.12, -0.2, 0.35).with_rotation(Quat::from_rotation_x(2.6)), col(0x201818, None));
            head.add_solid(&cone(0.05, 0.25, 4), Transform::from_xyz(0.12, -0.2, 0.35).with_rotation(Quat::from_rotation_x(2.6)), col(0x201818, None));
            parts.push(part(commands, meshes, &m, head, Transform::from_xyz(0.0, 0.75, 0.45), Part::Head));
            for i in 0..8 {
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let k = (i / 2) as f32;
                let z = 0.4 - k * 0.3;
                let mut leg = MeshBuf::default();
                leg.add(&capsule(0.06, 0.8), Transform::from_xyz(side * 0.45, 0.25, 0.0).with_rotation(Quat::from_rotation_z(side * 1.0)), move |_, _, _| (c * 0.5).to_f32_array());
                leg.add(&capsule(0.05, 0.9), Transform::from_xyz(side * 0.95, -0.15, 0.0).with_rotation(Quat::from_rotation_z(-side * 0.5)), move |_, _, _| (c * 0.4).to_f32_array());
                let p = [Part::LegFL, Part::LegFR, Part::LegBL, Part::LegBR][i % 4];
                parts.push(part(commands, meshes, &m, leg, Transform::from_xyz(0.0, 0.8, z).with_rotation(Quat::from_rotation_y(side * (k - 1.5) * 0.25)), p));
            }
        }
        CharModel::Slime => {
            // a drop of jelly: wide at the foot, a little peak on top, a darker heart inside, a gloss of light on it
            let c = col(0x7ad86a, t);
            let mut body = MeshBuf::default();
            body.add(
                &loft(&[(-0.78, -0.05, 0.12, 0.1), (-0.6, -0.2, 0.6, 0.38), (-0.2, -0.18, 0.86, 0.6), (0.2, -0.18, 0.86, 0.6), (0.6, -0.2, 0.6, 0.38), (0.78, -0.05, 0.12, 0.1)], 16),
                Transform::from_xyz(0.0, 0.05, 0.0),
                move |_, _, n| mix(c * 0.45, c * 1.35, n.y * 0.5 + 0.5),
            );
            body.add_solid(&ico(0.32, 1), Transform::from_xyz(0.0, 0.42, 0.0).with_scale(Vec3::new(1.0, 1.3, 1.0)), c * 1.2);
            eyes(&mut body, 0.22, 0.25, 0.7, 0.1, eye_c);
            body.add_solid(&ico(0.05, 1), Transform::from_xyz(-0.2, 0.29, 0.79), LinearRgba::WHITE);
            body.add_solid(&ico(0.05, 1), Transform::from_xyz(0.24, 0.29, 0.79), LinearRgba::WHITE);
            parts.push(part(commands, meshes, &Brush { mat: pa.ghost_mat.clone(), fur: None, seed, kind: kind ^ 0x2, n: std::cell::Cell::new(2000) }, body, Transform::from_xyz(0.0, 0.6, 0.0), Part::Body));
            let mut heart = solid(&ico(0.3, 2), Transform::from_xyz(0.0, -0.05, -0.1).with_scale(Vec3::new(1.0, 0.8, 1.0)), c * 0.35);
            heart.add_solid(&ico(0.12, 1), Transform::from_xyz(-0.28, 0.42, 0.42).with_scale(Vec3::new(1.4, 0.6, 1.0)), LinearRgba::rgb(2.2, 2.4, 2.0));
            parts.push(part(commands, meshes, &g, heart, Transform::from_xyz(0.0, 0.6, 0.0), Part::Float));
        }
        CharModel::Mudling => {
            let c = col(0x6b5a3a, t.or(Some(Color::WHITE)));
            let mut body = shaded(&ico(0.55, 2), Transform::from_scale(Vec3::new(1.0, 1.1, 0.9)), c * 0.6, c * 1.2);
            body.add_solid(&ico(0.15, 1), Transform::from_xyz(0.0, 0.2, 0.0).with_scale(Vec3::new(1.0, 0.5, 1.0)), col(0x8a3aff, None) * 1.2);
            parts.push(part(commands, meshes, &m, body, Transform::from_xyz(0.0, 0.75, 0.0), Part::Body));
            let mut head = shaded(&ico(0.42, 2), Transform::IDENTITY, c * 0.7, c * 1.3);
            eyes(&mut head, 0.16, 0.08, 0.36, 0.09, LinearRgba::rgb(3.0, 2.6, 0.4));
            head.add_solid(&cone(0.1, 0.35, 4), Transform::from_xyz(-0.35, 0.15, 0.0).with_rotation(Quat::from_rotation_z(1.2)), c);
            head.add_solid(&cone(0.1, 0.35, 4), Transform::from_xyz(0.35, 0.15, 0.0).with_rotation(Quat::from_rotation_z(-1.2)), c);
            parts.push(part(commands, meshes, &m, head, Transform::from_xyz(0.0, 1.45, 0.05), Part::Head));
            let arm = shaded(&capsule(0.1, 0.45), Transform::from_xyz(0.0, -0.3, 0.0), c * 0.6, c);
            parts.push(part(commands, meshes, &m, arm.clone(), Transform::from_xyz(-0.55, 1.0, 0.0), Part::ArmL));
            let mut arm_r = arm.clone();
            arm_r.add_solid(&cyl(0.05, 1.1, 5), Transform::from_xyz(0.0, -0.55, 0.35).with_rotation(Quat::from_rotation_x(1.2)), col(0x5a3a20, None));
            parts.push(part(commands, meshes, &m, arm_r, Transform::from_xyz(0.55, 1.0, 0.0), Part::ArmR));
            let leg = shaded(&capsule(0.11, 0.3), Transform::from_xyz(0.0, -0.2, 0.0), c * 0.5, c * 0.8);
            parts.push(part(commands, meshes, &m, leg.clone(), Transform::from_xyz(-0.2, 0.35, 0.0), Part::LegFL));
            parts.push(part(commands, meshes, &m, leg, Transform::from_xyz(0.2, 0.35, 0.0), Part::LegFR));
        }
        CharModel::Treant => {
            let bark = col(0x5a3a2a, t);
            let leaf = col(0x3a5a2a, t);
            let mut body = shaded(&cyl(0.45, 1.8, 7), Transform::IDENTITY, bark * 0.6, bark * 1.2);
            body.add_solid(&ico(0.12, 1), Transform::from_xyz(-0.15, 0.6, 0.42), LinearRgba::rgb(3.0, 1.0, 4.0));
            body.add_solid(&ico(0.12, 1), Transform::from_xyz(0.15, 0.6, 0.42), LinearRgba::rgb(3.0, 1.0, 4.0));
            parts.push(part(commands, meshes, &m, body, Transform::from_xyz(0.0, 1.5, 0.0), Part::Body));
            let mut crown = MeshBuf::default();
            for i in 0..5 {
                let a = i as f32 * 1.3;
                crown.add(&ico(0.6, 1), Transform::from_xyz(a.cos() * 0.4, (i as f32 * 0.7).sin() * 0.2, a.sin() * 0.4), move |_, _, n| mix(leaf * 0.6, leaf * 1.6, n.y * 0.5 + 0.5));
            }
            crown.add_solid(&ico(0.2, 1), Transform::from_xyz(0.3, 0.4, 0.3), col(0x8a3aff, None) * 1.8);
            parts.push(part(commands, meshes, &m, crown, Transform::from_xyz(0.0, 2.7, 0.0), Part::Head));
            let arm = shaded(&capsule(0.14, 1.2), Transform::from_xyz(0.0, -0.6, 0.0), bark * 0.5, bark);
            parts.push(part(commands, meshes, &m, arm.clone(), Transform::from_xyz(-0.65, 2.0, 0.0).with_rotation(Quat::from_rotation_z(-0.3)), Part::ArmL));
            parts.push(part(commands, meshes, &m, arm, Transform::from_xyz(0.65, 2.0, 0.0).with_rotation(Quat::from_rotation_z(0.3)), Part::ArmR));
            let leg = shaded(&capsule(0.16, 0.5), Transform::from_xyz(0.0, -0.35, 0.0), bark * 0.4, bark * 0.8);
            parts.push(part(commands, meshes, &m, leg.clone(), Transform::from_xyz(-0.25, 0.6, 0.0), Part::LegFL));
            parts.push(part(commands, meshes, &m, leg, Transform::from_xyz(0.25, 0.6, 0.0), Part::LegFR));
        }
        CharModel::Elemental | CharModel::Wisp => {
            let (core_c, shard_c) = if model == CharModel::Elemental {
                (LinearRgba::rgb(5.0, 2.2, 0.4), LinearRgba::rgb(0.35, 0.12, 0.05))
            } else {
                (LinearRgba::rgb(2.2, 3.6, 5.0), LinearRgba::rgb(0.6, 0.85, 1.0))
            };
            // (what it is made of is drawn by the magic in the air: see `crate::magic::spells::Aura`; here only its
            // heart, and the stones or the ice that go round it)
            let fire = model == CharModel::Elemental;
            let core = solid(&ico(if fire { 0.3 } else { 0.24 }, 2), Transform::IDENTITY, core_c * 0.8);
            parts.push(part(commands, meshes, &g, core, Transform::from_xyz(0.0, 1.5, 0.0), Part::Body));
            for i in 0..5 {
                let a = i as f32 / 5.0 * std::f32::consts::TAU;
                let mut sh = MeshBuf::default();
                if fire {
                    // a lump of basalt, cracked and glowing in its cracks
                    sh.add_solid(&ico(0.2, 1), Transform::from_scale(Vec3::new(1.0, 0.8, 1.2)), col(0x2a2220, None));
                    sh.add_solid(&ico(0.08, 0), Transform::from_xyz(0.0, 0.08, 0.14), LinearRgba::rgb(4.0, 1.4, 0.2));
                } else {
                    sh.add_solid(&cone(0.1, 0.45, 5), Transform::from_rotation(Quat::from_rotation_x(0.4 * i as f32)), shard_c);
                }
                parts.push(part(commands, meshes, &m, sh, Transform::from_xyz(a.cos() * 0.75, 1.5 + (i as f32).sin() * 0.3, a.sin() * 0.75), Part::Segment(i as u8)));
            }
            let mut head = MeshBuf::default();
            eyes(&mut head, 0.1, 0.0, 0.22, 0.05, if fire { LinearRgba::rgb(5.0, 4.0, 1.5) } else { LinearRgba::rgb(3.0, 4.0, 5.0) });
            parts.push(part(commands, meshes, &g, head, Transform::from_xyz(0.0, 1.75, 0.0), Part::Head));
            commands.entity(rig).try_insert(crate::magic::spells::Aura { school: if fire { crate::data::School::Fire } else { crate::data::School::Frost }, size: 1.0, lift: 1.5 });
        }
        CharModel::Scorpion => {
            // (an armoured scorpion: plated back, eight jointed legs, great pincers, the tail's five segments curled up
            // over it to the stinger)
            let c = col(0x9a5a3a, t);
            let dark = c * 0.42;
            let rim = c * 1.35;
            // a limb's segment from a to b, as a capsule along it
            let seg = |mb: &mut MeshBuf, a: Vec3, b: Vec3, r: f32, lo: LinearRgba, hi: LinearRgba| {
                let d = b - a;
                let len = d.length().max(0.01);
                let tf = Transform::from_translation((a + b) * 0.5).with_rotation(Quat::from_rotation_arc(Vec3::Y, d / len));
                let m = capsule(r, (len - 2.0 * r).max(0.01));
                mb.add(&m, tf, move |_, _, n| mix(lo, hi, n.y * 0.5 + 0.5));
            };
            // body: the head's shield, then the back's plates, each a little lower and narrower toward the tail
            let mut body = MeshBuf::default();
            body.add(&ico(0.5, 2), Transform::from_xyz(0.0, 0.0, 0.55).with_scale(Vec3::new(1.0, 0.42, 0.85)), move |_, _, n| mix(dark, rim, n.y * 0.5 + 0.5));
            for i in 0..6 {
                let f = i as f32;
                let w = 0.58 - f * 0.045;
                body.add(&capsule(0.2, w * 1.5), Transform::from_xyz(0.0, 0.04 - f * 0.012, 0.18 - f * 0.2).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)).with_scale(Vec3::new(1.0, 1.0, 0.75)), move |_, _, n| mix(dark, if n.y > 0.55 { rim } else { c }, n.y * 0.5 + 0.5));
            }
            eyes(&mut body, 0.09, 0.17, 0.92, 0.055, glow_eye);
            body.add_solid(&ico(0.035, 0), Transform::from_xyz(-0.22, 0.12, 0.86), glow_eye);
            body.add_solid(&ico(0.035, 0), Transform::from_xyz(0.22, 0.12, 0.86), glow_eye);
            parts.push(part(commands, meshes, &m, body, Transform::from_xyz(0.0, 0.5, 0.0), Part::Body));
            // the head (its jaws), small, under the shield's front
            let mut head = MeshBuf::default();
            seg(&mut head, Vec3::new(-0.08, 0.0, 0.0), Vec3::new(-0.1, -0.05, 0.16), 0.05, dark, c);
            seg(&mut head, Vec3::new(0.08, 0.0, 0.0), Vec3::new(0.1, -0.05, 0.16), 0.05, dark, c);
            parts.push(part(commands, meshes, &m, head, Transform::from_xyz(0.0, 0.42, 0.95), Part::Head));
            // pincers: upper arm, forearm, and the great claw with its two fingers
            for (p, sx) in [(Part::ArmL, -1.0f32), (Part::ArmR, 1.0)] {
                let mut arm = MeshBuf::default();
                let a = Vec3::ZERO;
                let b = Vec3::new(sx * 0.42, 0.12, 0.22);
                let cl = Vec3::new(sx * 0.5, 0.1, 0.62);
                seg(&mut arm, a, b, 0.075, dark, c);
                seg(&mut arm, b, cl, 0.085, dark, rim);
                arm.add(&ico(0.2, 1), Transform::from_translation(cl + Vec3::new(0.0, 0.0, 0.12)).with_scale(Vec3::new(0.85, 0.6, 1.25)), move |_, _, n| mix(dark, rim, n.y * 0.5 + 0.5));
                let tip = cl + Vec3::new(0.0, 0.0, 0.32);
                seg(&mut arm, tip, tip + Vec3::new(-sx * 0.1, 0.03, 0.3), 0.045, dark, rim);
                seg(&mut arm, tip + Vec3::new(sx * 0.06, -0.02, 0.0), tip + Vec3::new(sx * 0.02, -0.04, 0.26), 0.04, dark, c);
                parts.push(part(commands, meshes, &m, arm, Transform::from_xyz(sx * 0.3, 0.45, 0.82), p));
            }
            // the tail: five segments rising from the back's end and curling forward over it, then the bulb and the sting
            let mut tail = MeshBuf::default();
            let mut prev = Vec3::ZERO;
            for i in 1..=5 {
                let a = i as f32 / 5.0 * 2.35;
                let p = Vec3::new(0.0, a.sin() * 0.85, -(1.0 - a.cos()) * 0.42 + a.sin() * 0.12);
                let p = Vec3::new(0.0, p.y + i as f32 * 0.06, -0.12 * i as f32 + (a - 1.2).max(0.0) * 0.55);
                let r = 0.12 - i as f32 * 0.01;
                seg(&mut tail, prev, p, r, dark, rim);
                prev = p;
            }
            tail.add(&ico(0.15, 1), Transform::from_translation(prev + Vec3::new(0.0, -0.02, 0.12)).with_scale(Vec3::new(0.9, 0.85, 1.3)), move |_, _, n| mix(dark, c * 1.2, n.y * 0.5 + 0.5));
            tail.add_solid(&cone(0.06, 0.32, 6), Transform::from_translation(prev + Vec3::new(0.0, -0.12, 0.3)).with_rotation(Quat::from_rotation_x(2.4)), col(0x1a0808, None));
            tail.add_solid(&ico(0.04, 0), Transform::from_translation(prev + Vec3::new(0.0, -0.24, 0.42)), LinearRgba::rgb(1.6, 0.5, 0.1));
            parts.push(part(commands, meshes, &m, tail, Transform::from_xyz(0.0, 0.52, -0.9), Part::Tail));
            // eight legs, two to each moving part: hip up and out, the knee high, the foot down on the ground
            for (p, sx, zs) in [(Part::LegFL, -1.0f32, [0.32, 0.1]), (Part::LegFR, 1.0, [0.32, 0.1]), (Part::LegBL, -1.0, [-0.12, -0.34]), (Part::LegBR, 1.0, [-0.12, -0.34])] {
                let mut leg = MeshBuf::default();
                for (k, z) in zs.iter().enumerate() {
                    let spread = if *z > 0.0 { 0.25 } else { -0.25 } * (k as f32 * 0.6 + 0.4);
                    let hip = Vec3::new(0.0, 0.0, *z);
                    let knee = Vec3::new(sx * 0.45, 0.25, *z + spread * 0.4);
                    let foot = Vec3::new(sx * 0.78, -0.5, *z + spread);
                    seg(&mut leg, hip, knee, 0.045, dark, c);
                    seg(&mut leg, knee, foot, 0.035, dark, c);
                }
                parts.push(part(commands, meshes, &m, leg, Transform::from_xyz(sx * 0.3, 0.5, 0.0), p));
            }
        }
        CharModel::Yeti => {
            let fur = col(0xe8eef8, t);
            let skin = col(0x6a8aa8, None);
            let body = shaded(&ico(0.9, 2), Transform::from_scale(Vec3::new(1.0, 1.15, 0.85)), fur * 0.7, fur);
            parts.push(part(commands, meshes, &m, body, Transform::from_xyz(0.0, 1.6, 0.0), Part::Body));
            let mut head = shaded(&ico(0.5, 2), Transform::IDENTITY, fur * 0.7, fur);
            head.add_solid(&ico(0.32, 1), Transform::from_xyz(0.0, -0.08, 0.3).with_scale(Vec3::new(1.0, 0.8, 0.6)), skin);
            eyes(&mut head, 0.13, 0.05, 0.47, 0.07, eye_c);
            head.add_solid(&cone(0.1, 0.35, 5), Transform::from_xyz(-0.35, 0.4, 0.0).with_rotation(Quat::from_rotation_z(0.6)), col(0xd8d0c0, None));
            head.add_solid(&cone(0.1, 0.35, 5), Transform::from_xyz(0.35, 0.4, 0.0).with_rotation(Quat::from_rotation_z(-0.6)), col(0xd8d0c0, None));
            parts.push(part(commands, meshes, &m, head, Transform::from_xyz(0.0, 2.7, 0.1), Part::Head));
            let arm = shaded(&capsule(0.25, 1.2), Transform::from_xyz(0.0, -0.7, 0.0), fur * 0.6, fur);
            parts.push(part(commands, meshes, &m, arm.clone(), Transform::from_xyz(-1.0, 2.2, 0.0), Part::ArmL));
            parts.push(part(commands, meshes, &m, arm, Transform::from_xyz(1.0, 2.2, 0.0), Part::ArmR));
            let leg = shaded(&capsule(0.28, 0.5), Transform::from_xyz(0.0, -0.4, 0.0), fur * 0.5, fur * 0.9);
            parts.push(part(commands, meshes, &m, leg.clone(), Transform::from_xyz(-0.4, 0.8, 0.0), Part::LegFL));
            parts.push(part(commands, meshes, &m, leg, Transform::from_xyz(0.4, 0.8, 0.0), Part::LegFR));
        }
        CharModel::Worm => {
            let c = LinearRgba::rgb(0.35, 0.12, 0.06);
            let glow = LinearRgba::rgb(5.0, 1.6, 0.3);
            for i in 0..7 {
                let f = i as f32;
                let r = 0.75 - f * 0.06;
                let mut seg = MeshBuf::default();
                seg.add(&ico(r, 2), Transform::IDENTITY, move |_, _, n| if n.y < -0.2 { glow.to_f32_array() } else { mix(c * 0.6, c * 1.5, n.y) });
                if i == 0 {
                    eyes(&mut seg, 0.3, 0.25, 0.55, 0.12, glow);
                    seg.add_solid(&ico(0.3, 1), Transform::from_xyz(0.0, -0.1, 0.6).with_scale(Vec3::new(1.0, 0.4, 0.4)), glow);
                }
                parts.push(part(commands, meshes, &m, seg, Transform::from_xyz(0.0, 1.0 + f * 0.25, -f * 0.7), Part::Segment(i as u8)));
            }
        }
        _ => {
            let body = solid(&capsule(0.4, 1.0), Transform::IDENTITY, col(0x888888, t));
            parts.push(part(commands, meshes, &m, body, Transform::from_xyz(0.0, 0.9, 0.0), Part::Body));
        }
    }
    for p in &parts {
        commands.entity(*p).try_insert(NotShadowCaster);
    }
    commands.entity(rig).add_children(&parts);
    rig
}

fn drive_proc_anims(
    time: Res<Time>,
    mut rigs: Query<(&mut ProcRig, &Children, &ChildOf)>,
    mut ctls: Query<(&mut AnimCtl, Option<&Far>)>,
    mut parts: Query<(&ProcPart, &mut Transform)>,
) {
    let dt = time.delta_secs();
    let t_all = time.elapsed_secs();
    for (mut rig, children, parent) in &mut rigs {
        let Ok((mut ctl, far)) = ctls.get_mut(parent.parent()) else { continue };
        if far.is_some_and(|f| f.0) {
            continue;
        }
        let speed = ctl.speed;
        // (a steed under its rider moves with the rider's pace, and leaves the rider's own motions to the rider)
        let steed = rig.model == CharModel::Horse;
        if steed {
            horse_gait(&mut rig, speed, dt, t_all, children, &mut parts);
            continue;
        }
        if let Some(p) = ctl.play.take() {
            match p {
                Anim::Hit => rig.hit = 0.25,
                Anim::Death => {}
                Anim::CastRelease | Anim::CastLong | Anim::Raise => rig.cast = 0.5,
                _ => rig.attack = 0.45,
            }
        }
        if ctl.dead {
            rig.death = (rig.death + dt * 2.0).min(1.0);
        } else {
            rig.death = 0.0;
        }
        rig.phase += dt * (speed * 2.2 + 0.0);
        rig.attack = (rig.attack - dt).max(0.0);
        rig.hit = (rig.hit - dt).max(0.0);
        rig.cast = (rig.cast - dt).max(0.0);
        let ph = rig.phase;
        let move_amt = (speed / 4.0).clamp(0.0, 1.0);
        let atk = if rig.attack > 0.0 { (rig.attack / 0.45 * std::f32::consts::PI).sin() } else { 0.0 };
        let hit = rig.hit / 0.25;
        let floaty = matches!(rig.model, CharModel::Elemental | CharModel::Wisp);
        for c in children.iter() {
            let Ok((pp, mut tf)) = parts.get_mut(c) else { continue };
            let b = pp.base;
            let mut nt = b;
            match pp.part {
                Part::Body => {
                    nt.translation.y += (ph * 2.0).sin().abs() * 0.08 * move_amt + (t_all * 2.0).sin() * 0.02;
                    nt.translation.z += atk * 0.3;
                    nt.translation.z -= hit * 0.15;
                    if rig.model == CharModel::Slime {
                        let sq = 1.0 + (t_all * 4.0 + ph * 3.0).sin() * 0.08 + atk * 0.25;
                        nt.scale = Vec3::new(b.scale.x / sq.sqrt(), b.scale.y * sq, b.scale.z / sq.sqrt());
                        nt.translation.y += (ph * 3.0).sin().abs() * 0.25 * move_amt;
                    }
                    if floaty {
                        nt.translation.y += (t_all * 1.6).sin() * 0.15;
                        nt.scale = b.scale * (1.0 + (t_all * 6.0).sin() * 0.06 + rig.cast * 0.6);
                    }
                }
                Part::Head => {
                    nt.translation.z += atk * 0.5;
                    nt.rotation = b.rotation * Quat::from_rotation_x(-atk * 0.4 + (t_all * 1.3).sin() * 0.05);
                    if floaty {
                        nt.translation.y += (t_all * 1.6 + 0.5).sin() * 0.2;
                        nt.rotation = Quat::from_rotation_y(t_all * 1.5);
                    }
                }
                Part::LegFL | Part::LegBR => {
                    nt.rotation = b.rotation * Quat::from_rotation_x((ph * 2.0).sin() * 0.7 * move_amt);
                }
                Part::LegFR | Part::LegBL => {
                    nt.rotation = b.rotation * Quat::from_rotation_x(-(ph * 2.0).sin() * 0.7 * move_amt);
                }
                Part::ArmL => {
                    nt.rotation = b.rotation * Quat::from_rotation_x(-(ph * 2.0).sin() * 0.5 * move_amt - atk * 1.6 - rig.cast * 2.0);
                }
                Part::ArmR => {
                    nt.rotation = b.rotation * Quat::from_rotation_x((ph * 2.0).sin() * 0.5 * move_amt - atk * 2.2 - rig.cast * 2.0);
                }
                Part::Tail => {
                    nt.rotation = b.rotation * Quat::from_rotation_y((t_all * 3.0).sin() * 0.4) * Quat::from_rotation_x(-atk * 0.8);
                }
                Part::ShinFL | Part::ShinFR | Part::ShinBL | Part::ShinBR => {}
                Part::Float | Part::Segment(_) => {
                    if let Part::Segment(i) = pp.part {
                        if floaty {
                            let a = t_all * 1.4 + i as f32 * 1.047;
                            let r = 0.8 + rig.cast * 0.6 + atk * 0.5;
                            nt.translation = Vec3::new(a.cos() * r, b.translation.y + (t_all * 2.0 + i as f32).sin() * 0.25, a.sin() * r);
                            nt.rotation = Quat::from_rotation_y(a * 2.0) * Quat::from_rotation_x(a);
                        } else {
                            // worm: wave
                            let f = i as f32;
                            nt.translation.x += (t_all * 3.0 - f * 0.8).sin() * 0.25 * (f * 0.2);
                            nt.translation.y += (t_all * 2.0 - f * 0.6).sin() * 0.15 + atk * (1.0 - f * 0.12) * 0.8;
                        }
                    }
                }
            }
            // death: collapse
            if rig.death > 0.0 {
                nt.translation.y *= 1.0 - rig.death * 0.7;
            }
            *tf = nt;
        }
    }
}

/// The steed's gait: a four-beat walk, the legs one after another; at speed a gallop, the hind legs and then the
/// fore striking close together, the back rocking. Each leg swings from the shoulder or hip, and folds at the knee or
/// hock as it is carried forward.
fn horse_gait(rig: &mut ProcRig, speed: f32, dt: f32, t_all: f32, children: &Children, parts: &mut Query<(&ProcPart, &mut Transform)>) {
    let tau = std::f32::consts::TAU;
    let moving = (speed / 2.5).clamp(0.0, 1.0);
    let gallop = ((speed - 5.0) / 4.0).clamp(0.0, 1.0);
    // (cycles of the stride: about one a second at a walk, two and more at a gallop)
    rig.phase = (rig.phase + dt * (0.6 + speed * 0.15) * moving.max(0.15)).fract();
    let ph = rig.phase;
    let amp = (0.32 + 0.38 * gallop) * moving;
    let knee = (0.55 + 0.75 * gallop) * moving;
    let leg = |p: Part| -> (f32, f32, usize) {
        let (walk, run, i) = match p {
            Part::LegFL | Part::ShinFL => (0.25, 0.5, 0),
            Part::LegFR | Part::ShinFR => (0.75, 0.62, 0),
            Part::LegBL | Part::ShinBL => (0.0, 0.0, 1),
            _ => (0.5, 0.12, 1),
        };
        let off = walk + (run - walk) * gallop;
        let th = tau * (ph + off);
        let a = amp * th.sin();
        let bend = (-th.cos()).max(0.0) * knee;
        (a, bend, i)
    };
    let rock = (tau * ph).sin() * 0.055 * gallop;
    let bob = (tau * ph * 2.0).sin().abs() * (0.03 + 0.07 * gallop) * moving;
    for c in children.iter() {
        let Ok((pp, mut tf)) = parts.get_mut(c) else { continue };
        let b = pp.base;
        let mut nt = b;
        match pp.part {
            Part::Body => {
                // (rocking about the middle of the back)
                let pivot = Vec3::new(0.0, b.translation.y, 0.0);
                let r = Quat::from_rotation_x(rock);
                nt.translation = pivot + r * (b.translation - pivot) + Vec3::Y * (bob + (t_all * 1.7).sin() * 0.008);
                nt.rotation = r * b.rotation;
            }
            Part::Head => {
                let nod = (tau * ph + 1.2).sin() * (0.06 + 0.1 * gallop) * moving + (t_all * 0.9).sin() * 0.04 * (1.0 - moving);
                let r = Quat::from_rotation_x(rock);
                nt.translation = r * b.translation + Vec3::Y * bob;
                nt.rotation = r * Quat::from_rotation_x(nod) * b.rotation;
            }
            Part::Tail => {
                let sway = (t_all * 2.1).sin() * 0.25 * (1.0 - moving * 0.6);
                nt.translation = b.translation + Vec3::Y * bob;
                nt.rotation = b.rotation * Quat::from_rotation_x(-0.5 * gallop - (tau * ph).sin() * 0.15 * moving) * Quat::from_rotation_z(sway);
            }
            Part::LegFL | Part::LegFR | Part::LegBL | Part::LegBR => {
                let (a, _, _) = leg(pp.part);
                nt.rotation = b.rotation * Quat::from_rotation_x(a);
            }
            Part::ShinFL | Part::ShinFR | Part::ShinBL | Part::ShinBR => {
                let (a, bend, i) = leg(pp.part);
                let upper = HORSE_UPPER[i];
                let hip = b.translation + Vec3::Y * upper;
                nt.translation = hip + Quat::from_rotation_x(a) * Vec3::new(0.0, -upper, 0.0);
                nt.rotation = b.rotation * Quat::from_rotation_x(a + bend);
            }
            _ => {}
        }
        *tf = nt;
    }
}

/// Death pose for procedural creatures: tilt the rig on its side.
fn proc_death_tilt(mut rigs: Query<(&ProcRig, &mut Transform)>) {
    for (rig, mut tf) in &mut rigs {
        let target = Quat::from_rotation_z(rig.death * 1.4);
        tf.rotation = target;
    }
}

fn punch(time: Res<Time>, mut q: Query<(&mut Punch, &Children)>, mut vis: Query<&mut Transform, Or<(With<VisualRoot>, With<ProcRig>)>>) {
    for (mut p, children) in &mut q {
        if p.0 <= 0.0 {
            continue;
        }
        p.0 = (p.0 - time.delta_secs() * 4.0).max(0.0);
        let k = 1.0 + (p.0 * std::f32::consts::PI).sin() * 0.12;
        for c in children.iter() {
            if let Ok(mut tf) = vis.get_mut(c) {
                let base = tf.scale.x.max(0.01);
                let _ = base;
                tf.scale = Vec3::new(tf.scale.x.signum() * tf.scale.x.abs(), tf.scale.y, tf.scale.z);
                tf.translation.y = (k - 1.0) * 0.5;
            }
        }
    }
}

/// Distance LOD for units: far units are hidden, their animation paused, their AI throttled.
#[derive(Component, Default)]
pub struct Far(pub bool);

/// A far figure's animation graph, kept while its bones rest (see `unit_lod`).
#[derive(Component)]
pub struct ParkedGraph(AnimationGraphHandle);

fn unit_lod(
    time: Res<Time<Real>>,
    mut acc: Local<f32>,
    cams: Query<&GlobalTransform, With<Camera3d>>,
    mut units: Query<(&GlobalTransform, &mut Visibility, Option<&GltfAnimator>, Option<&mut Far>, Entity), With<AnimCtl>>,
    mut players: Query<(&mut AnimationPlayer, Option<&AnimationGraphHandle>, Option<&ParkedGraph>)>,
    mut commands: Commands,
    settings: Res<crate::settings::Settings>,
) {
    *acc += time.delta_secs();
    if *acc < 0.4 {
        return;
    }
    *acc = 0.0;
    let eyes: Vec<Vec3> = cams.iter().map(|c| c.translation()).collect();
    if eyes.is_empty() {
        return;
    }
    // (Emberdawn: from high above, in a hall, nothing farther than this is ever in the picture)
    let below = eyes[0].x > 1200.0;
    let far_dist = match (below, settings.quality) {
        (true, _) => 48.0,
        (_, crate::settings::Quality::Low) => 85.0,
        (_, crate::settings::Quality::Medium) => 110.0,
        (_, crate::settings::Quality::High) => 150.0,
    };
    for (gt, mut vis, anim, far, e) in &mut units {
        let p = gt.translation();
        let is_far = eyes.iter().all(|c| p.distance(*c) > far_dist);
        let changed = far.as_ref().map(|f| f.0 != is_far).unwrap_or(true);
        // (6.0: a paused figure's bones are still worked out every frame; without its graph they are passed over.
        // Looked at on every round, not only as it goes far: a figure may get its player after it went)
        if let Some(pe) = anim.and_then(|a| a.player) {
            if let Ok((_, graph, parked)) = players.get(pe) {
                match (is_far, graph, parked) {
                    (true, Some(g), _) => {
                        commands.entity(pe).try_insert(ParkedGraph(g.clone())).try_remove::<AnimationGraphHandle>();
                    }
                    (false, None, Some(g)) => {
                        commands.entity(pe).try_insert(g.0.clone()).try_remove::<ParkedGraph>();
                    }
                    _ => {}
                }
            }
        }
        if !changed {
            continue;
        }
        match far {
            Some(mut f) => f.0 = is_far,
            None => {
                commands.entity(e).try_insert(Far(is_far));
            }
        }
        *vis = if is_far { Visibility::Hidden } else { Visibility::Inherited };
        if let Some(a) = anim {
            if let Some(pe) = a.player {
                if let Ok((mut p, _, _)) = players.get_mut(pe) {
                    if is_far {
                        p.pause_all();
                    } else {
                        p.resume_all();
                    }
                }
            }
        }
    }
}

/// A glTF figure's head bone.
#[derive(Component)]
pub struct HeadJoint;

fn mark_heads(mut commands: Commands, q: Query<(Entity, &Name), Added<Name>>) {
    for (e, n) in &q {
        match n.as_str() {
            "head" => {
                commands.entity(e).try_insert(HeadJoint);
            }
            "upperleg.l" => {
                commands.entity(e).try_insert(ThighJoint(1.0));
            }
            "upperleg.r" => {
                commands.entity(e).try_insert(ThighJoint(-1.0));
            }
            _ => {}
        }
    }
}

/// A figure's thigh (+1 left, -1 right): in the saddle the legs are spread about the steed's barrel.
#[derive(Component)]
pub struct ThighJoint(pub f32);

/// How the rider's thighs are turned from the sitting pose: down toward the stirrups, and out about the horse.
pub const RIDE_THIGH: (f32, f32) = (1.0, 0.45);

/// The rider astride: the sitting pose's thighs, which point straight ahead, are turned down and spread (after each
/// frame's animation, before the bones are put together). The rider's thighs are found once, by their figure.
fn riding_legs(
    player: Query<(Entity, &crate::player::Mover, &GlobalTransform), With<crate::combat::Player>>,
    mut thighs: Query<(Entity, &ThighJoint, &mut Transform)>,
    parents: Query<&ChildOf>,
    globals: Query<&GlobalTransform, Without<crate::combat::Player>>,
    mut mine: Local<Vec<Entity>>,
) {
    let Ok((pe, mv, pg)) = player.single() else { return };
    if !mv.mounted {
        return;
    }
    if mine.len() != 2 || mine.iter().any(|e| thighs.get(*e).is_err()) {
        let before = mine.len();
        mine.clear();
        for (e, ..) in &thighs {
            let mut at = e;
            for _ in 0..12 {
                let Ok(p) = parents.get(at) else { break };
                at = p.parent();
                if at == pe {
                    mine.push(e);
                    break;
                }
            }
        }
        if mine.len() != before {
            info!("riding: the rider's thighs found: {}", mine.len());
        }
    }
    // (the turn is meant in the figure's own frame (forward +z, up +y); the thigh's parent, the hips, has a frame of
    // its own, so the turn is carried into it: from last frame's placement of the hips relative to the hero)
    let hero = pg.rotation().inverse();
    for e in mine.iter() {
        let Ok(parent) = parents.get(*e).map(|p| p.parent()) else { continue };
        let Ok(hips) = globals.get(parent) else { continue };
        let h = hero * hips.rotation();
        if let Ok((_, side, mut t)) = thighs.get_mut(*e) {
            let turn = Quat::from_rotation_y(side.0 * RIDE_THIGH.1) * Quat::from_rotation_x(RIDE_THIGH.0);
            t.rotation = (h.inverse() * turn * h) * t.rotation;
        }
    }
}

/// The glTF figures are drawn as toys are, with heads as big as their bodies; a smaller head makes heroes and folk
/// of them (applied after each frame's animation, before the bones are put together).
fn heroic_heads(mut q: Query<&mut Transform, With<HeadJoint>>) {
    for mut t in &mut q {
        t.scale = Vec3::splat(HEAD_SCALE);
    }
}

pub const HEAD_SCALE: f32 = 0.8;

pub struct ModelsPlugin;

impl Plugin for ModelsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TintCache>()
            .add_systems(Startup, setup_proc_assets.after(crate::paint::setup_dyn_tex))
            // (the hero beside the builder breathes too)
            .add_systems(Update, drive_gltf_anims.run_if(in_state(AppState::Playing).or_else(in_state(AppState::CharCreate))))
            .add_systems(Update, (creature_motion.after(drive_gltf_anims), drive_proc_anims, proc_death_tilt, punch, unit_lod).run_if(in_state(AppState::Playing)))
            .add_systems(PostUpdate, (mark_heads, heroic_heads, riding_legs).chain().after(bevy::app::AnimationSystems).before(bevy::transform::TransformSystems::Propagate));
    }
}
