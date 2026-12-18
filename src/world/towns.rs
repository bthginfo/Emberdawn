//! Hand-placed settlements, landmarks, the crypt dungeon and the Veil Tower.

use super::layout::*;
use super::meshgen::*;
use super::props::Colliders;
use super::terrain::{bridge_height, Terrain};
use crate::states::AppState;
use bevy::prelude::*;

/// A model placement: path, position (xz), yaw, scale, collider radius.
pub struct Place {
    pub path: &'static str,
    pub pos: Vec2,
    pub yaw: f32,
    pub scale: f32,
    pub col: f32,
}

const fn pl(path: &'static str, x: f32, z: f32, yaw: f32, scale: f32, col: f32) -> Place {
    Place { path, pos: Vec2::new(x, z), yaw, scale, col }
}

const B: f32 = 6.5; // building scale

pub static PLACES: &[Place] = &[
    // (the towns themselves are laid out by `town_plan`)
    // shrine
    pl("models/grave/shrine_candles.gltf", -248.0, 304.0, 3.14, 1.6, 1.5),
    // the lighthouse on the gull cliffs
    pl("models/town/building_tower_A_blue.gltf", -676.0, 200.0, 0.4, B * 1.35, 3.5),
    pl("models/town/fence_wood_straight.gltf", -664.0, 192.0, 0.6, 4.0, 0.0),
    // the wreck in the bay
    pl("models/town/building_destroyed.gltf", -706.0, -116.0, 0.7, B, 4.0),
    pl("models/town/crate_B_big.gltf", -692.0, -100.0, 0.3, 4.0, 0.0),
    pl("models/town/barrel.gltf", -698.0, -124.0, 0.0, 4.0, 0.0),
    pl("models/grave/ribcage.gltf", -680.0, -114.0, 0.9, 1.6, 0.0),
    // the smugglers' cove
    pl("models/town/tent.gltf", -605.0, -242.0, 0.8, 4.5, 2.2),
    pl("models/town/tent.gltf", -627.0, -256.0, -0.6, 4.5, 2.2),
    pl("models/town/tent.gltf", -615.0, -272.0, 2.2, 4.5, 2.2),
    pl("models/town/crate_A_big.gltf", -621.0, -242.0, 0.5, 4.0, 0.0),
    pl("models/town/crate_long_A.gltf", -601.0, -260.0, 1.2, 4.0, 0.0),
    pl("models/town/barrel.gltf", -631.0, -248.0, 0.0, 4.0, 0.0),
    pl("models/grave/post_lantern.gltf", -611.0, -250.0, 0.0, 1.2, 0.0),
    // the sirens' rocks
    pl("models/town/rock_single_A.gltf", -518.0, 256.0, 0.3, 7.0, 2.5),
    pl("models/town/rock_single_C.gltf", -530.0, 240.0, 1.3, 6.0, 2.0),
    pl("models/town/rock_single_E.gltf", -506.0, 238.0, 2.3, 6.5, 2.2),
    pl("models/grave/pillar.gltf", -520.0, 246.0, 0.0, 2.2, 0.8),
    // the sunken abbey
    pl("models/town/building_destroyed.gltf", 676.0, -204.0, 2.2, B * 1.2, 4.5),
    pl("models/grave/arch_gate.gltf", 660.0, -186.0, 0.6, 2.2, 0.0),
    pl("models/grave/pillar.gltf", 684.0, -186.0, 0.0, 2.4, 0.8),
    pl("models/grave/pillar.gltf", 690.0, -210.0, 0.0, 2.4, 0.8),
    pl("models/grave/coffin_decorated.gltf", 670.0, -214.0, 0.4, 1.4, 0.0),
    pl("models/grave/grave_B.gltf", 652.0, -206.0, 0.9, 1.2, 0.0),
    pl("models/grave/gravemarker_A.gltf", 646.0, -198.0, 0.3, 1.2, 0.0),
    // the gallows hill
    pl("models/grave/post_skull.gltf", 516.0, -214.0, 0.0, 1.6, 0.0),
    pl("models/grave/post_skull.gltf", 528.0, -226.0, 0.0, 1.6, 0.0),
    pl("models/grave/tree_dead_large.gltf", 522.0, -232.0, 1.0, 1.8, 0.8),
    pl("models/grave/fence_broken.gltf", 508.0, -224.0, 0.4, 1.4, 0.0),
    // the shadow grove: the Veil's circle
    pl("models/grave/pillar.gltf", 595.0, 245.0, 0.0, 2.2, 0.8),
    pl("models/grave/pillar.gltf", 625.0, 245.0, 0.0, 2.2, 0.8),
    pl("models/grave/pillar.gltf", 611.0, 269.0, 0.0, 2.2, 0.8),
    pl("models/grave/shrine.gltf", 627.0, 272.0, 2.4, 1.6, 1.5),
    pl("models/grave/tree_dead_large_decorated.gltf", 585.0, 227.0, 0.5, 1.8, 0.8),
    // the mother's mire
    pl("models/grave/ribcage.gltf", 464.0, 86.0, 0.3, 2.2, 0.0),
    pl("models/grave/bone_A.gltf", 474.0, 76.0, 1.0, 1.6, 0.0),
    pl("models/grave/skull.gltf", 458.0, 74.0, 0.4, 1.6, 0.0),
    // ---------------------------------------------------------- Landmarks
    pl("models/grave/crypt.gltf", -342.0, -304.0, 0.75, 1.6, 5.0),
    pl("models/grave/fence.gltf", -330.0, -290.0, 0.75, 1.4, 0.0),
    pl("models/grave/tree_dead_large.gltf", -350.0, -284.0, 0.0, 1.4, 0.8),
    pl("models/grave/grave_A_destroyed.gltf", -326.0, -300.0, 0.3, 1.0, 0.0),
    pl("models/grave/gravemarker_A.gltf", -322.0, -306.0, 0.5, 1.0, 0.0),
    pl("models/grave/post_lantern.gltf", -328.0, -292.0, 0.0, 1.2, 0.0),
    // Hexenkreis (witch circle) stones
    pl("models/grave/pillar.gltf", -118.0, -330.0, 0.0, 2.0, 0.8),
    pl("models/grave/pillar.gltf", -130.0, -318.0, 0.0, 2.0, 0.8),
    pl("models/grave/pillar.gltf", -142.0, -330.0, 0.0, 2.0, 0.8),
    pl("models/grave/pillar.gltf", -138.0, -344.0, 0.0, 2.0, 0.8),
    pl("models/grave/pillar.gltf", -122.0, -344.0, 0.0, 2.0, 0.8),
    pl("models/grave/plaque_candles.gltf", -130.0, -332.0, 0.0, 1.4, 0.0),
    // Bandit camp
    pl("models/town/tent.gltf", -86.0, -258.0, 1.0, 4.5, 2.2),
    pl("models/town/tent.gltf", -104.0, -244.0, -0.6, 4.5, 2.2),
    pl("models/town/crate_B_big.gltf", -94.0, -246.0, 0.4, 4.0, 0.0),
    pl("models/town/barrel.gltf", -98.0, -262.0, 0.0, 4.0, 0.0),
    // Ash cult camp
    pl("models/town/tent.gltf", 338.0, 140.0, 0.8, 4.5, 2.2),
    pl("models/town/tent.gltf", 350.0, 158.0, -1.0, 4.5, 2.2),
    pl("models/grave/shrine.gltf", 344.0, 150.0, 0.0, 1.5, 1.2),
    // Ignarok throne
    pl("models/town/building_destroyed.gltf", 150.0, 360.0, 0.0, B * 1.2, 4.0),
    // Kristallpalast
    pl("models/town/building_castle_yellow.gltf", 150.0, -372.0, 0.0, B * 1.1, 8.0),
    // Yeti caves / mountains for flavour
    pl("models/town/mountain_A.gltf", 352.0, -168.0, 0.4, 9.0, 6.0),
    pl("models/town/mountain_C.gltf", -326.0, 312.0, 1.4, 8.0, 6.0),
];

#[derive(Component)]
pub struct WorldModel;

/// What is seen of the towns: each town's houses and pieces, raised when the hero comes within sight of it and taken
/// down when far behind (ten towns of a few hundred pieces each are too many to keep about at once).
#[derive(Resource, Default)]
pub struct TownStream {
    pub pieces: Vec<Vec<(Handle<bevy::world_serialization::WorldAsset>, Transform)>>,
    pub roots: Vec<Vec<Entity>>,
    pub loaded: Vec<bool>,
    /// pieces still to be raised (town, piece): a few each frame
    queue: Vec<(usize, usize)>,
    tick: f32,
}

const TOWN_LOAD: f32 = 470.0;
const TOWN_UNLOAD: f32 = 560.0;

#[allow(clippy::too_many_arguments)]
pub fn stream_towns(
    mut commands: Commands,
    time: Res<Time>,
    stream: Option<ResMut<TownStream>>,
    player: Query<&Transform, With<crate::combat::Player>>,
    folk: Query<(Entity, &crate::townsfolk::Townsperson)>,
    server: Res<AssetServer>,
    pa: Res<crate::models::ProcAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    terrain: Res<Terrain>,
) {
    let Some(mut s) = stream else { return };
    let Ok(ptf) = player.single() else { return };
    let p = Vec2::new(ptf.translation.x, ptf.translation.z);
    s.tick -= time.delta_secs();
    if s.tick <= 0.0 {
        s.tick = 0.5;
        let plans = super::town_plan::plans();
        for (ti, plan) in plans.iter().enumerate().take(s.loaded.len()) {
            let d = plan.centre.distance(p);
            if !s.loaded[ti] && d < TOWN_LOAD {
                s.loaded[ti] = true;
                let n = s.pieces[ti].len();
                // (the nearest pieces first)
                let mut order: Vec<usize> = (0..n).collect();
                order.sort_by(|a, b| {
                    let da = s.pieces[ti][*a].1.translation.xz().distance(p);
                    let db = s.pieces[ti][*b].1.translation.xz().distance(p);
                    da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                });
                s.queue.extend(order.into_iter().map(|k| (ti, k)));
                crate::townsfolk::spawn_folk_of(&mut commands, &server, &pa, &mut meshes, &terrain, ti);
            } else if s.loaded[ti] && d > TOWN_UNLOAD {
                s.loaded[ti] = false;
                s.queue.retain(|q| q.0 != ti);
                for e in std::mem::take(&mut s.roots[ti]) {
                    commands.entity(e).try_despawn();
                }
                for (e, f) in &folk {
                    if f.town == ti {
                        commands.entity(e).try_despawn();
                    }
                }
            }
        }
    }
    // (a town comes up a few dozen pieces a frame: no stall when it does)
    let take = s.queue.len().min(if s.roots.iter().all(|r| r.is_empty()) { 400 } else { 30 });
    let batch: Vec<(usize, usize)> = s.queue.drain(..take).collect();
    for (ti, k) in batch {
        let (scene, tf) = s.pieces[ti][k].clone();
        let e = commands.spawn((WorldAssetRoot(scene), tf, WorldModel, DespawnOnExit(AppState::Playing))).id();
        s.roots[ti].push(e);
    }
}

pub fn spawn_places(commands: &mut Commands, server: &AssetServer, terrain: &Terrain, colliders: &mut Colliders, crowns: &mut super::props::Crowns) -> Vec<UntypedHandle> {
    let mut handles = Vec::new();
    for p in PLACES {
        let h = terrain.height(p.pos.x, p.pos.y);
        // sit buildings slightly into the ground to hide slopes
        let sink = if p.scale > 3.0 { 0.35 } else { 0.0 };
        let scene: Handle<bevy::world_serialization::WorldAsset> = server.load(GltfAssetLabel::Scene(0).from_asset(p.path));
        handles.push(scene.clone().untyped());
        commands.spawn((
            WorldAssetRoot(scene),
            Transform::from_xyz(p.pos.x, h - sink, p.pos.y)
                .with_rotation(Quat::from_rotation_y(p.yaw))
                .with_scale(Vec3::splat(p.scale)),
            WorldModel,
            DespawnOnExit(AppState::Playing),
        ));
        if p.col > 0.0 {
            colliders.add(p.pos, p.col);
        }
        if p.col >= 2.5 {
            crowns.add(p.pos, p.col + 0.8, h - 2.0);
        }
    }
    // the towns, as their plans lay them out: houses on their plots, walls, gates, lanterns, wells, stalls (their
    // colliders now; what is seen of them only when the hero comes near: see `stream_towns`)
    let mut stream = TownStream::default();
    for plan in super::town_plan::plans() {
        let mut list = Vec::new();
        for b in &plan.buildings {
            let h = terrain.height(b.pos.x, b.pos.y);
            let scene: Handle<bevy::world_serialization::WorldAsset> = server.load(GltfAssetLabel::Scene(0).from_asset(b.path.clone()));
            handles.push(scene.clone().untyped());
            list.push((scene, Transform::from_xyz(b.pos.x, h - 0.3, b.pos.y).with_rotation(Quat::from_rotation_y(b.yaw)).with_scale(Vec3::splat(b.scale))));
            colliders.add(b.pos, b.radius * 0.85);
            crowns.add(b.pos, b.radius + 0.6, h - 2.0);
        }
        for pc in &plan.pieces {
            if !pc.path.is_empty() {
                let h = terrain.height(pc.pos.x, pc.pos.y);
                let scene: Handle<bevy::world_serialization::WorldAsset> = server.load(GltfAssetLabel::Scene(0).from_asset(pc.path.clone()));
                handles.push(scene.clone().untyped());
                list.push((scene, Transform::from_xyz(pc.pos.x, h - 0.05, pc.pos.y).with_rotation(Quat::from_rotation_y(pc.yaw)).with_scale(Vec3::splat(pc.scale))));
            }
            if pc.col > 0.0 {
                colliders.add(pc.pos, pc.col);
            }
            // (a wall: a line of colliders along it, open in the middle where it is a gate)
            if let Some((dir, half, gate)) = pc.line {
                // (a stone wall and its gatehouse stand taller than a hero's eye: the camera is pulled in before them,
                // as before a house, rather than looking at their stones; a fence it looks over)
                let stone = pc.path.contains("models/town/wall_straight");
                let mut t = -half + 0.8;
                while t <= half - 0.8 + 1e-3 {
                    let p = pc.pos + dir * t;
                    if !(gate && t.abs() < 1.9) {
                        colliders.add(p, 1.0);
                    }
                    if stone {
                        crowns.add(p, 1.1, terrain.height(p.x, p.y) - 2.0);
                    }
                    t += 1.2;
                }
            }
        }
        stream.pieces.push(list);
        stream.roots.push(Vec::new());
        stream.loaded.push(false);
    }
    commands.insert_resource(stream);
    // spirit healer shrines in the wilderness
    for sp in SPIRIT_HEALERS {
        let h = terrain.height(sp.x, sp.y);
        let scene: Handle<bevy::world_serialization::WorldAsset> = server.load(GltfAssetLabel::Scene(0).from_asset("models/grave/shrine_candles.gltf"));
        handles.push(scene.clone().untyped());
        commands.spawn((
            WorldAssetRoot(scene),
            Transform::from_xyz(sp.x, h, sp.y).with_scale(Vec3::splat(1.3)),
            WorldModel,
            DespawnOnExit(AppState::Playing),
        ));
        colliders.add(*sp, 1.2);
    }
    handles
}

/// Wooden bridge to the Veil Tower and the island ruin.
pub fn spawn_bridge_and_tower(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    terrain: &Terrain,
) {
    let mut mb = MeshBuf::default();
    let plank = lin(0x8a6a48);
    let dark = lin(0x5a4430);
    let steps = 40;
    for i in 0..steps {
        let z = BRIDGE_END.y + (BRIDGE_START.y - BRIDGE_END.y) * (i as f32 + 0.5) / steps as f32;
        let y = bridge_height(z);
        mb.add_solid(&cuboid(6.4, 0.25, 1.7), Transform::from_xyz(0.0, y - 0.12, z), if i % 2 == 0 { plank } else { plank * 0.9 });
        if i % 4 == 0 {
            for side in [-3.3, 3.3] {
                mb.add_solid(&cuboid(0.3, 1.6, 0.3), Transform::from_xyz(side, y + 0.5, z), dark);
                mb.add_solid(&cuboid(0.3, 4.0, 0.3), Transform::from_xyz(side, y - 2.0, z), dark);
            }
        }
    }
    // railings
    for side in [-3.3f32, 3.3] {
        for i in 0..steps {
            let z0 = BRIDGE_END.y + (BRIDGE_START.y - BRIDGE_END.y) * i as f32 / steps as f32;
            let z1 = BRIDGE_END.y + (BRIDGE_START.y - BRIDGE_END.y) * (i + 1) as f32 / steps as f32;
            let y0 = bridge_height(z0) + 1.1;
            let y1 = bridge_height(z1) + 1.1;
            let mid = Vec3::new(side, (y0 + y1) * 0.5, (z0 + z1) * 0.5);
            let dir = Vec3::new(0.0, y1 - y0, z1 - z0);
            mb.add_solid(&cuboid(0.16, 0.16, dir.length()), Transform::from_translation(mid).looking_to(dir.normalize(), Vec3::Y), dark);
        }
    }
    // island ruin: ring of broken pillars and a dais
    let stone = lin(0x9c988f);
    let stone_dark = lin(0x5a5660);
    let ih = terrain.height(0.0, 0.0);
    mb.add_solid(&cyl(14.0, 1.2, 24), Transform::from_xyz(0.0, ih + 0.2, 0.0), stone_dark);
    mb.add_solid(&cyl(11.0, 0.6, 24), Transform::from_xyz(0.0, ih + 1.0, 0.0), stone);
    for i in 0..10 {
        let a = i as f32 / 10.0 * std::f32::consts::TAU;
        let h = if i % 3 == 0 { 4.0 } else { 11.0 + (i as f32 * 1.7).sin() * 3.0 };
        let p = Vec3::new(a.cos() * 16.5, ih + h * 0.5, a.sin() * 16.5);
        mb.add_solid(&cuboid(2.0, h, 2.0), Transform::from_translation(p).with_rotation(Quat::from_rotation_y(a)), stone);
        mb.add_solid(&cuboid(2.4, 0.6, 2.4), Transform::from_translation(Vec3::new(p.x, ih + h, p.z)).with_rotation(Quat::from_rotation_y(a)), stone_dark);
    }
    let mesh = meshes.add(mb.build());
    let mat = materials.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.9, ..default() });
    commands.spawn((Mesh3d(mesh), MeshMaterial3d(mat), Transform::IDENTITY, DespawnOnExit(AppState::Playing)));
    // floating veil crystals
    let crystal = materials.add(StandardMaterial {
        base_color: Color::srgb(0.25, 0.1, 0.4),
        emissive: LinearRgba::rgb(2.4, 0.8, 5.0),
        ..default()
    });
    let cm = meshes.add(Mesh::from(Tetrahedron::default()));
    for i in 0..6 {
        let a = i as f32 / 6.0 * std::f32::consts::TAU;
        commands.spawn((
            Mesh3d(cm.clone()),
            MeshMaterial3d(crystal.clone()),
            Transform::from_xyz(a.cos() * 9.0, ih + 9.0 + (i as f32).sin() * 2.0, a.sin() * 9.0).with_scale(Vec3::splat(1.6)),
            crate::vfx::Spin(0.6 + i as f32 * 0.1),
            crate::vfx::Bob { base: ih + 9.0 + (i as f32).sin() * 2.0, amp: 0.6, speed: 1.0 + i as f32 * 0.2 },
            DespawnOnExit(AppState::Playing),
        ));
    }
}

/// The piers of the harbour towns: planks on posts, out over the water from the quay (seen from the quay; nobody
/// walks out on them).
pub fn spawn_piers(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) {
    let mut mb = MeshBuf::default();
    let plank = lin(0x8a6a48);
    let dark = lin(0x5a4430);
    for plan in super::town_plan::plans() {
        let y = plan.ground - 0.45;
        for (a, b, width) in &plan.piers {
            let len = a.distance(*b);
            let dir = (*b - *a) / len;
            let side = Vec2::new(-dir.y, dir.x);
            let turn = Quat::from_rotation_y(dir.x.atan2(dir.y));
            let n = (len / 1.1).ceil() as i32;
            for i in 0..n {
                let p = *a + dir * ((i as f32 + 0.5) * len / n as f32);
                let c = if i % 3 == 0 { plank * 0.86 } else if i % 2 == 0 { plank * 0.94 } else { plank };
                mb.add_solid(&cuboid(*width, 0.22, len / n as f32 * 0.9), Transform::from_xyz(p.x, y, p.y).with_rotation(turn), c);
            }
            // (posts along both sides, down into the water, standing a little proud of the planks; a beam across the
            // end)
            let m = (len / 3.4).ceil() as i32;
            for i in 0..=m {
                for s in [-1.0, 1.0] {
                    let p = *a + dir * (i as f32 * len / m as f32) + side * s * (width * 0.5 - 0.1);
                    mb.add_solid(&cuboid(0.34, 5.4, 0.34), Transform::from_xyz(p.x, y - 2.2, p.y).with_rotation(turn), dark);
                }
            }
            let end = *b - dir * 0.3;
            mb.add_solid(&cuboid(*width + 0.4, 0.3, 0.3), Transform::from_xyz(end.x, y + 0.3, end.y).with_rotation(turn), dark);
        }
    }
    if mb.is_empty() {
        return;
    }
    let mesh = meshes.add(mb.build());
    let mat = materials.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.9, ..default() });
    commands.spawn((Mesh3d(mesh), MeshMaterial3d(mat), Transform::IDENTITY, DespawnOnExit(AppState::Playing)));
}

/// The Hollow Crypt dungeon interior (KayKit dungeon kit, 4 m modules).
pub fn spawn_crypt(commands: &mut Commands, server: &AssetServer, colliders: &mut Colliders) -> Vec<UntypedHandle> {
    let o = CRYPT_ORIGIN;
    let mut handles = Vec::new();
    let mut put = |commands: &mut Commands, path: &'static str, x: f32, z: f32, yaw: f32, y: f32| {
        let scene: Handle<bevy::world_serialization::WorldAsset> = server.load(GltfAssetLabel::Scene(0).from_asset(path));
        handles.push(scene.clone().untyped());
        commands.spawn((
            WorldAssetRoot(scene),
            Transform::from_xyz(o.x + x, o.y + y, o.z + z).with_rotation(Quat::from_rotation_y(yaw)),
            WorldModel,
            DespawnOnExit(AppState::Playing),
        ));
    };
    // rooms: (center z, half width, half length)
    let rooms: [(f32, f32, f32); 7] = [(96.0, 8.0, 14.0), (64.0, 6.0, 18.0), (24.0, 16.0, 22.0), (-8.0, 6.0, 10.0), (-38.0, 16.0, 20.0), (-66.0, 10.0, 10.0), (-98.0, 20.0, 22.0)];
    let tile = 4.0;
    for (cz, hw, hl) in rooms {
        let nx = (hw * 2.0 / tile) as i32;
        let nz = (hl * 2.0 / tile) as i32;
        for ix in 0..nx {
            for iz in 0..nz {
                let x = -hw + tile * 0.5 + ix as f32 * tile;
                let z = cz - hl + tile * 0.5 + iz as f32 * tile;
                let path = if (ix * 7 + iz * 3) % 9 == 0 { "models/dungeon/floor_tile_large_rocks.glb" } else { "models/dungeon/floor_tile_large.glb" };
                put(commands, path, x, z, 0.0, 0.0);
            }
        }
        // side walls
        for iz in 0..nz {
            let z = cz - hl + tile * 0.5 + iz as f32 * tile;
            let wall = if iz % 3 == 1 { "models/dungeon/wall_cracked.glb" } else { "models/dungeon/wall.glb" };
            put(commands, wall, -hw, z, std::f32::consts::FRAC_PI_2, 0.0);
            put(commands, wall, hw, z, -std::f32::consts::FRAC_PI_2, 0.0);
            if iz % 2 == 0 {
                put(commands, "models/dungeon/torch_mounted.glb", -hw + 0.4, z, std::f32::consts::FRAC_PI_2, 2.2);
                put(commands, "models/dungeon/torch_mounted.glb", hw - 0.4, z, -std::f32::consts::FRAC_PI_2, 2.2);
            }
        }
        // pillars in big rooms
        if hw >= 16.0 {
            for side in [-1.0f32, 1.0] {
                for k in 0..3 {
                    let z = cz - hl * 0.6 + k as f32 * hl * 0.6;
                    put(commands, "models/dungeon/pillar_decorated.glb", side * hw * 0.55, z, 0.0, 0.0);
                    colliders.add(Vec2::new(o.x + side * hw * 0.55, z), 1.0);
                }
            }
        }
    }
    // end walls with doorways between rooms
    put(commands, "models/dungeon/wall_doorway.glb", 0.0, 110.0, 0.0, 0.0);
    put(commands, "models/dungeon/wall.glb", -4.0, 110.0, 0.0, 0.0);
    put(commands, "models/dungeon/wall.glb", 4.0, 110.0, 0.0, 0.0);
    put(commands, "models/dungeon/wall.glb", -8.0, -120.0, 0.0, 0.0);
    put(commands, "models/dungeon/wall.glb", 0.0, -120.0, 0.0, 0.0);
    put(commands, "models/dungeon/wall.glb", 8.0, -120.0, 0.0, 0.0);
    // decoration
    for (path, x, z, yaw) in [
        ("models/dungeon/barrel_large.glb", -6.0, 104.0, 0.0),
        ("models/dungeon/crates_stacked.glb", 6.0, 100.0, 0.4),
        ("models/dungeon/banner_patternA_red.glb", -15.6, 24.0, std::f32::consts::FRAC_PI_2),
        ("models/dungeon/banner_patternA_red.glb", 15.6, 24.0, -std::f32::consts::FRAC_PI_2),
        ("models/dungeon/rubble_large.glb", 10.0, 6.0, 0.3),
        ("models/dungeon/rubble_half.glb", -10.0, -24.0, 1.3),
        ("models/dungeon/table_long_decorated_A.glb", 10.0, -46.0, 1.57),
        ("models/dungeon/shelf_large.glb", -15.0, -44.0, 1.57),
        ("models/dungeon/sword_shield_gold.glb", 0.0, -116.0, 0.0),
        ("models/dungeon/chest_gold.glb", 0.0, -112.0, 3.14),
        ("models/dungeon/banner_triple_red.glb", -19.6, -98.0, std::f32::consts::FRAC_PI_2),
        ("models/dungeon/banner_triple_red.glb", 19.6, -98.0, -std::f32::consts::FRAC_PI_2),
        ("models/dungeon/candle_triple.glb", -4.0, -110.0, 0.0),
        ("models/dungeon/candle_triple.glb", 4.0, -110.0, 0.0),
        ("models/grave/coffin_decorated.gltf", -8.0, -60.0, 0.0),
        ("models/grave/coffin.gltf", 8.0, -62.0, 0.2),
        ("models/grave/skull_candle.gltf", 0.0, -30.0, 0.0),
    ] {
        put(commands, path, x, z, yaw, 0.0);
    }
    handles
}

/// Dungeon walkable mask: inside any room or the corridors between them.
pub fn crypt_walkable(local: Vec2) -> bool {
    let rooms: [(f32, f32, f32); 7] = [(96.0, 8.0, 14.0), (64.0, 6.0, 18.0), (24.0, 16.0, 22.0), (-8.0, 6.0, 10.0), (-38.0, 16.0, 20.0), (-66.0, 10.0, 10.0), (-98.0, 20.0, 22.0)];
    rooms.iter().any(|(cz, hw, hl)| local.x.abs() < hw - 1.0 && (local.y - cz).abs() < *hl)
}

/// Campfires with flickering light and sparks in every settlement.
pub fn spawn_campfires(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, _vfx: &crate::vfx::VfxAssets, terrain: &Terrain, colliders: &mut Colliders) {
    // (a fire on each town's square, opposite its well; and at the camps and the bridge)
    let mut spots: Vec<Vec2> = super::town_plan::plans().iter().map(|t| t.fire()).collect();
    spots.extend([Vec2::new(-96.0, -250.0), Vec2::new(340.0, 152.0), Vec2::new(4.0, 116.0)]);
    let mut mb = MeshBuf::default();
    for i in 0..9 {
        let a = i as f32 / 9.0 * std::f32::consts::TAU;
        mb.add_solid(&ico(0.32, 0), Transform::from_xyz(a.cos() * 1.0, 0.12, a.sin() * 1.0).with_scale(Vec3::new(1.0, 0.6, 1.0)), lin(0x6a6660));
    }
    for i in 0..4 {
        let a = i as f32 / 4.0 * std::f32::consts::PI;
        mb.add_solid(&cyl(0.1, 1.3, 6), Transform::from_xyz(0.0, 0.25, 0.0).with_rotation(Quat::from_rotation_y(a) * Quat::from_rotation_z(1.3)), lin(0x4a3020));
    }
    mb.add_solid(&ico(0.35, 1), Transform::from_xyz(0.0, 0.3, 0.0), LinearRgba::rgb(6.0, 2.2, 0.4));
    let mesh = meshes.add(mb.build());
    let mat = materials.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.9, ..default() });
    for s in spots {
        let y = terrain.height(s.x, s.y);
        let root = commands
            .spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), Transform::from_xyz(s.x, y, s.y), DespawnOnExit(AppState::Playing)))
            .id();
        let fire = commands
            .spawn((
                Transform::from_xyz(0.0, 0.6, 0.0),
                Visibility::default(),
                crate::vfx::Emitter { school: crate::data::School::Fire, rate: 26.0, acc: 0.0, size: 0.32, life: 0.7, speed: 0.9, smoke: true },
            ))
            .id();
        let light = commands
            .spawn((
                PointLight { color: Color::srgb(1.0, 0.62, 0.3), intensity: 90_000.0, range: 14.0, shadow_maps_enabled: false, ..default() },
                Transform::from_xyz(0.0, 1.4, 0.0),
                Flicker,
            ))
            .id();
        commands.entity(root).add_children(&[fire, light]);
        colliders.add(s, 1.2);
    }
}

#[derive(Component)]
pub struct Flicker;

pub fn flicker(time: Res<Time>, mut q: Query<&mut PointLight, With<Flicker>>) {
    let t = time.elapsed_secs();
    for (i, mut l) in q.iter_mut().enumerate() {
        let f = 0.82 + 0.1 * (t * 9.0 + i as f32).sin() + 0.08 * (t * 23.0 + i as f32 * 2.0).sin();
        l.intensity = 90_000.0 * f;
    }
}

/// One leaf of a gate (a wall gate's left or right door): it swings open when someone comes near the gate and shuts
/// again once they have gone through. `hand` is which way its leaf runs from its hinge (+1 for the left door, whose
/// leaf runs toward the gate's middle along -x, -1 for the right); `way` the side it opens to (+1 toward the gate's +z,
/// -1 toward -z, 0 while it is shut), chosen as it starts to open: away from whoever comes, so that it is pushed open
/// before them, as a real gate is.
#[derive(Component)]
pub struct GateLeaf {
    hand: f32,
    base: Quat,
    angle: f32,
    way: f32,
}

/// How far a leaf opens (a little short of square to the wall, so that it does not stand in the wall's own walk).
const LEAF_OPEN: f32 = 1.45;
/// Someone this near a gate (its middle) has it opened; it shuts only when nobody is within the farther distance.
const GATE_NEAR: f32 = 8.0;
const GATE_FAR: f32 = 10.5;

/// The doors of the gate models are their own nodes, hinged at their outer edge: find them as the town's pieces come
/// up (and wherever else a gate stands).
pub fn find_gate_leaves(mut commands: Commands, named: Query<(Entity, &Name, &Transform), Added<Name>>) {
    for (e, name, tf) in &named {
        let n = name.as_str();
        let hand = if n.ends_with("_gate_door_left") {
            1.0
        } else if n.ends_with("_gate_door_right") {
            -1.0
        } else {
            continue;
        };
        commands.entity(e).try_insert(GateLeaf { hand, base: tf.rotation, angle: 0.0, way: 0.0 });
    }
}

/// Open the gates before the heroes (both of them, when two play) and shut them behind.
pub fn swing_gates(
    time: Res<Time>,
    heroes: Query<&GlobalTransform, With<crate::combat::Player>>,
    frames: Query<&GlobalTransform, Without<GateLeaf>>,
    mut leaves: Query<(&mut GateLeaf, &mut Transform, &ChildOf)>,
    mut sfx: MessageWriter<crate::audio::Sfx>,
) {
    let dt = time.delta_secs();
    let heroes: Vec<Vec3> = heroes.iter().map(|g| g.translation()).collect();
    for (mut leaf, mut tf, parent) in &mut leaves {
        // (the gate's own frame: the wall piece that holds the leaf)
        let Ok(frame) = frames.get(parent.parent()) else { continue };
        let middle = frame.translation();
        let near = heroes.iter().map(|h| h.xz().distance(middle.xz())).fold(f32::INFINITY, f32::min);
        let open = if leaf.angle > 0.01 { near < GATE_FAR } else { near < GATE_NEAR };
        if open && leaf.way == 0.0 {
            // (away from the nearest of them: which side of the gate they stand on, in its frame)
            let Some(h) = heroes.iter().min_by(|a, b| a.xz().distance(middle.xz()).total_cmp(&b.xz().distance(middle.xz()))) else { continue };
            let local = frame.affine().inverse().transform_point3(*h);
            leaf.way = if local.z > 0.0 { -1.0 } else { 1.0 };
            // (one creak for the pair: the left leaf speaks for both)
            if leaf.hand > 0.0 {
                let mut s = crate::audio::Sfx::at("chest_open", middle);
                s.volume = 0.55;
                sfx.write(s);
            }
        }
        let target = if open { LEAF_OPEN } else { 0.0 };
        if (target - leaf.angle).abs() < 0.002 {
            if !open && leaf.way != 0.0 {
                leaf.angle = 0.0;
                leaf.way = 0.0;
                tf.rotation = leaf.base;
            }
            continue;
        }
        // (thrown open briskly, swung shut slowly)
        let k = if open { 5.0 } else { 2.2 };
        leaf.angle += (target - leaf.angle) * (1.0 - (-k * dt).exp());
        if leaf.angle < 0.002 && !open {
            leaf.angle = 0.0;
        }
        tf.rotation = leaf.base * Quat::from_rotation_y(leaf.hand * leaf.way * leaf.angle);
    }
}
