//! Friendly NPCs, quest markers, gather nodes, portals and the contextual interact button.

use crate::assets::Anim;
use crate::audio::Sfx;
use crate::combat::{Auras, Faction, Player, Unit};
use crate::data::abilities::Glyph;
use crate::data::enemies::Family;
use crate::data::npcs::{Npc, NPCS};
use crate::data::quests::{Obj, Q};
use crate::data::spawns::{NodeKind, NODES};
use crate::data::{Rank, ResourceKind, School};
use crate::input::{Btn, Controls};
use crate::loot::{take_loot, Loot};
use crate::models::{self, AnimCtl, Look, ProcAssets};
use crate::player::Mover;
use crate::quests::{self, QuestEvent};
use crate::save::Character;
use crate::states::{in_world, AppState, PlayState};
use crate::ui::Toast;
use crate::util::*;
use crate::vfx::{self, VfxAssets};
use crate::world::layout::*;
use crate::world::meshgen::*;
use crate::world::terrain::{ground_height, Terrain};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

#[derive(Component)]
pub struct NpcTag(pub Npc);

#[derive(Component)]
pub struct QuestMarker {
    pub npc: Npc,
}

#[derive(Component)]
pub struct GatherNode {
    pub kind: NodeKind,
    pub active: bool,
    pub respawn: f32,
}

#[derive(Component)]
pub struct NodeSparkle;

#[derive(Component)]
pub struct Portal {
    pub to: Vec3,
    pub label: &'static str,
    pub yaw: f32,
}

#[derive(Component)]
pub struct Barrier;

/// What the A button would do right now (shown by the HUD prompt).
#[derive(Resource, Default, Clone)]
pub struct InteractPrompt {
    pub label: Option<String>,
    pub target: Option<Entity>,
}

/// Gathering in progress (cast bar).
#[derive(Resource, Default)]
pub struct Gathering {
    pub node: Option<Entity>,
    pub t: f32,
    pub max: f32,
    pub label: String,
}

#[derive(Resource, Clone)]
pub struct DialogueState {
    pub npc: Npc,
    pub view: DView,
    pub cursor: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DView {
    Root,
    Offer(Q),
    Progress(Q),
    Complete(Q),
    Travel,
    /// the coachman's stable: steeds to buy and to saddle
    Stable,
    /// at a dungeon's gate: the party, the way in (its place among the choices), going in
    Dungeon(crate::data::dungeons::DungeonId, usize),
    /// choosing the companions (and back to the gate, if there was one)
    Party(Option<(crate::data::dungeons::DungeonId, usize)>),
    /// raising gear with marks of ember
    Upgrade,
    /// the journal of a dungeon: how its masters are fought (and back to the gate as it was)
    Journal(crate::data::dungeons::DungeonId, usize),
    /// the inn's chest (Emberdawn): laying gear in (true) or taking it out, at a page of the list
    Stash(bool, usize),
    /// the guild's ember forge (Emberdawn): salvaging the bags' gear (at a page), a veiled piece bought, a worn piece
    /// forged anew
    Salvage(usize),
    Gamble,
    Reforge,
    /// an epic or legendary piece to be salvaged: asked once more
    SalvageSure(usize),
    /// the guild's board of the day's bounties (Emberdawn 2.0)
    Bounties,
}

pub fn spawn_npcs(
    mut commands: Commands,
    server: Res<AssetServer>,
    pa: Res<ProcAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    terrain: Res<Terrain>,
    vfxa: Res<VfxAssets>,
) {
    let marker_mesh = {
        let mut mb = MeshBuf::default();
        // "!" shape: tall bar + dot (rendered as 3D gold)
        mb.add_solid(&cuboid(0.16, 0.6, 0.16), Transform::from_xyz(0.0, 0.25, 0.0), LinearRgba::WHITE);
        mb.add_solid(&ico(0.12, 1), Transform::from_xyz(0.0, -0.25, 0.0), LinearRgba::WHITE);
        meshes.add(mb.build())
    };
    let q_mesh = {
        let mut mb = MeshBuf::default();
        // "?" shape approximated: arc of cubes + dot
        for i in 0..7 {
            let a = std::f32::consts::PI * (1.1 - i as f32 / 6.0 * 1.4);
            mb.add_solid(&cuboid(0.14, 0.14, 0.14), Transform::from_xyz(a.cos() * 0.2, 0.4 + a.sin() * 0.2, 0.0), LinearRgba::WHITE);
        }
        mb.add_solid(&cuboid(0.14, 0.18, 0.14), Transform::from_xyz(0.0, 0.08, 0.0), LinearRgba::WHITE);
        mb.add_solid(&ico(0.1, 1), Transform::from_xyz(0.0, -0.22, 0.0), LinearRgba::WHITE);
        meshes.add(mb.build())
    };
    commands.insert_resource(MarkerMeshes { bang: marker_mesh, question: q_mesh });
    for d in NPCS {
        let (at, yaw) = (crate::data::npcs::pos(d.id), crate::data::npcs::yaw(d.id));
        let y = ground_height(&terrain, at.x, at.y);
        let e = commands
            .spawn((
                NpcTag(d.id),
                Unit {
                    name: d.name.to_string(),
                    level: 25,
                    faction: Faction::Friendly,
                    hp: 1000.0,
                    max_hp: 1000.0,
                    res: 0.0,
                    max_res: 0.0,
                    res_kind: ResourceKind::None,
                    rank: Rank::Normal,
                    family: Family::Humanoid,
                    dead: false,
                    radius: 0.6,
                    height: 2.1 * d.scale,
                    combat_timer: 99.0,
                    recent_damage: 0.0,
                },
                AnimCtl { rate: 1.0, ..default() },
                Transform::from_xyz(at.x, y, at.y).with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::default(),
                DespawnOnExit(AppState::Playing),
            ))
            .id();
        // (each of their own look: skin, hair, a beard, their height; their clothes in their colour)
        let show: Vec<String> = d.weapons.iter().map(|s| s.to_string()).collect();
        let (look, scale) = if crate::gear::is_adventurer(d.model) {
            let mut app = crate::appearance::Appearance::from_seed(d.id as u64 * 2654435761 + 17);
            // (the old are grey or white)
            let old = ["Älteste", "Alte ", "Alter ", "Großmutter", "Großvater", "Greis", "Mutter ", "Vater "].iter().any(|w| d.name.contains(w) || d.title.contains(w));
            if old {
                app.hair_col = if d.id as u64 % 2 == 0 { 8 } else { 9 };
            }
            let gear = crate::gear::npc_gear(&app, d.model, show.clone(), d.tint.map(|t| srgb_hex(t).to_linear()), &mut meshes);
            (Look { show, tint: None, glow: None, ghost: false, skin: 0, gear: Some(std::sync::Arc::new(gear)) }, d.scale * app.scale())
        } else {
            (Look { show, tint: d.tint.map(srgb_hex), glow: None, ghost: false, skin: 0, gear: None }, d.scale)
        };
        models::spawn_visual(&mut commands, &server, e, d.model, scale, look, &pa, &mut meshes);
        let marker = commands
            .spawn((
                Mesh3d(Handle::default()),
                MeshMaterial3d(vfxa.quest_mat.clone()),
                Transform::from_xyz(at.x, y + 2.9 * d.scale, at.y),
                Visibility::Hidden,
                QuestMarker { npc: d.id },
                NotShadowCaster,
                DespawnOnExit(AppState::Playing),
            ))
            .id();
        let _ = marker;
    }
    // gather nodes
    let mut rng = Rng::new(31337);
    for ns in NODES {
        for _ in 0..ns.count {
            let off = rng.in_circle(ns.radius);
            let p = ns.center + off;
            if !terrain.walkable(p.x, p.y) {
                continue;
            }
            let y = ground_height(&terrain, p.x, p.y);
            spawn_node(&mut commands, &mut meshes, &server, &vfxa, ns.kind, Vec3::new(p.x, y, p.y), &mut rng);
        }
    }
    // portals
    let entrance = Vec3::new(CRYPT_ENTRANCE.x + 4.0, ground_height(&terrain, CRYPT_ENTRANCE.x + 4.0, CRYPT_ENTRANCE.y + 4.0), CRYPT_ENTRANCE.y + 4.0);
    let inside = CRYPT_ORIGIN + Vec3::new(0.0, 0.0, 104.0);
    for (at, to, label, yaw) in [
        (entrance, inside + Vec3::new(0.0, 0.0, -4.0), "Die Hohle Gruft betreten", std::f32::consts::PI),
        (inside + Vec3::new(0.0, 0.0, 3.0), entrance + Vec3::new(3.0, 0.0, 3.0), "Die Gruft verlassen", 0.8),
    ] {
        commands.spawn((Transform::from_translation(at), Visibility::default(), Portal { to, label, yaw }, DespawnOnExit(AppState::Playing)));
        // (the way through: a circle of shadow standing upright, turning slowly)
        let seal = crate::magic::seal::Seal::new(School::Shadow, 1.5, 1.6, f32::INFINITY).spin(0.35).strength(0.95);
        crate::magic::seal::spawn(&mut commands, seal, Transform::from_translation(at + Vec3::Y * 1.7).with_rotation(Quat::from_rotation_y(yaw)), None);
        commands.spawn((
            PointLight { color: Color::srgb(0.7, 0.4, 1.0), intensity: 120_000.0, range: 12.0, ..default() },
            Transform::from_translation(at + Vec3::Y * 2.0),
            DespawnOnExit(AppState::Playing),
        ));
    }
    // bridge barrier
    let bz = BRIDGE_START.y - 4.0;
    let by = crate::world::terrain::bridge_height(bz);
    commands.spawn((
        crate::magic::seal::Seal::new(School::Arcane, 3.1, 1.2, f32::INFINITY).sides(6.0).spin(0.25).strength(0.9),
        Transform::from_xyz(0.0, by + 3.0, bz),
        Visibility::default(),
        Barrier,
        DespawnOnExit(AppState::Playing),
    ));
    commands.insert_resource(InteractPrompt::default());
    commands.insert_resource(Gathering::default());
}

#[derive(Resource)]
pub struct MarkerMeshes {
    pub bang: Handle<Mesh>,
    pub question: Handle<Mesh>,
}

fn spawn_node(commands: &mut Commands, meshes: &mut Assets<Mesh>, server: &AssetServer, vfxa: &VfxAssets, kind: NodeKind, pos: Vec3, rng: &mut Rng) {
    let root = commands
        .spawn((Transform::from_translation(pos), Visibility::default(), GatherNode { kind, active: true, respawn: 0.0 }, DespawnOnExit(AppState::Playing)))
        .id();
    let mut mb = MeshBuf::default();
    let mut gltf: Option<&'static str> = None;
    match kind {
        NodeKind::EmberShrine => {
            // a stone bowl before the shrine, the ember glowing in it among its coals (not, as it was, a pale
            // pyramid hanging in the air)
            let stone = lin(0x8a8278);
            mb.add(&cyl(0.22, 0.8, 8), Transform::from_xyz(0.0, 0.4, 0.0), move |_, _, n| mix(stone * 0.7, stone * 1.1, n.y * 0.5 + 0.5));
            mb.add(&cyl(0.36, 0.12, 8), Transform::from_xyz(0.0, 0.06, 0.0), move |_, _, _| [stone.red * 0.8, stone.green * 0.8, stone.blue * 0.8, 1.0]);
            mb.add(&ico(0.42, 1), Transform::from_xyz(0.0, 0.92, 0.0).with_scale(Vec3::new(1.0, 0.42, 1.0)), move |_, _, n| mix(stone * 0.6, stone * 1.15, n.y * 0.5 + 0.5));
            for i in 0..6 {
                let a = i as f32 * 1.047 + 0.3;
                mb.add_solid(&ico(0.1, 0), Transform::from_xyz(a.cos() * 0.2, 1.04, a.sin() * 0.2), if i % 2 == 0 { LinearRgba::rgb(1.6, 0.45, 0.1) } else { lin(0x2a1a14) });
            }
            mb.add_solid(&ico(0.16, 1), Transform::from_xyz(0.0, 1.12, 0.0), LinearRgba::rgb(3.2, 1.3, 0.3));
            // (its little flame)
            let flame = commands.spawn((Transform::from_xyz(0.0, 1.15, 0.0), Visibility::default(), vfx::Emitter { school: School::Fire, rate: 6.0, acc: 0.0, size: 0.26, life: 1.0, speed: 0.8, smoke: false })).id();
            commands.entity(root).add_child(flame);
        }
        NodeKind::SunBloom | NodeKind::StarOat => {
            let c = if kind == NodeKind::SunBloom { LinearRgba::rgb(3.0, 2.2, 0.3) } else { LinearRgba::rgb(2.6, 2.4, 1.2) };
            for i in 0..6 {
                let a = i as f32 * 1.05 + rng.f();
                let r = rng.range(0.1, 0.4);
                let h = rng.range(0.35, 0.7);
                mb.add_solid(&cuboid(0.03, h, 0.03), Transform::from_xyz(a.cos() * r, h * 0.5, a.sin() * r), lin(0x3a8a30));
                mb.add_solid(&ico(if kind == NodeKind::SunBloom { 0.11 } else { 0.06 }, 1), Transform::from_xyz(a.cos() * r, h, a.sin() * r), c);
            }
        }
        NodeKind::WebSac => {
            for i in 0..4 {
                let a = i as f32 * 1.6;
                mb.add(&ico(0.45, 1), Transform::from_xyz(a.cos() * 0.4, 0.5 + (i as f32 * 0.3), a.sin() * 0.4).with_scale(Vec3::new(1.0, 1.3, 1.0)), |_, _, n| mix(lin(0xc8c0d0), lin(0xffffff), n.y * 0.5 + 0.5));
            }
            for i in 0..6 {
                let a = i as f32 * 1.047;
                let dir = Vec3::new(a.cos(), 0.6, a.sin()).normalize();
                mb.add_solid(&cyl(0.015, 2.2, 3), Transform::from_translation(dir * 1.1 + Vec3::Y * 0.3).with_rotation(Quat::from_rotation_arc(Vec3::Y, dir)), lin(0xeeeeff));
            }
        }
        NodeKind::GlowShroom => {
            for i in 0..3 {
                let a = i as f32 * 2.1;
                let h = rng.range(0.4, 0.9);
                mb.add_solid(&cyl(0.08, h, 6), Transform::from_xyz(a.cos() * 0.3, h * 0.5, a.sin() * 0.3), lin(0xe8dcc8));
                mb.add_solid(&ico(0.3, 1), Transform::from_xyz(a.cos() * 0.3, h, a.sin() * 0.3).with_scale(Vec3::new(1.0, 0.5, 1.0)), LinearRgba::rgb(1.2, 0.8, 4.0));
            }
        }
        NodeKind::SupplyCrate | NodeKind::CargoCrate => gltf = Some("models/town/crate_A_big.gltf"),
        NodeKind::EmberForge => {
            mb.add_solid(&cuboid(1.4, 0.9, 1.0), Transform::from_xyz(0.0, 0.45, 0.0), lin(0x3a3436));
            mb.add_solid(&cuboid(1.1, 0.12, 0.7), Transform::from_xyz(0.0, 0.96, 0.0), LinearRgba::rgb(6.0, 1.8, 0.2));
            mb.add_solid(&cyl(0.18, 1.6, 6), Transform::from_xyz(0.5, 1.6, 0.3), lin(0x2a2426));
        }
        NodeKind::Flotsam => gltf = Some(if rng.chance(0.5) { "models/town/barrel.gltf" } else { "models/town/crate_long_A.gltf" }),
        NodeKind::SignalFire => {
            // a beacon: logs stacked in a cone in a ring of stones, unlit
            for i in 0..7 {
                let a = i as f32 * 0.9;
                mb.add_solid(&cuboid(0.3, 0.25, 0.3), Transform::from_xyz(a.cos() * 0.9, 0.12, a.sin() * 0.9), lin(0x7a7670));
            }
            for i in 0..6 {
                let a = i as f32 * 1.05;
                let d = Vec3::new(a.cos() * 0.35, 0.9, a.sin() * 0.35).normalize();
                mb.add_solid(&cyl(0.07, 1.6, 5), Transform::from_translation(Vec3::new(a.cos() * 0.35, 0.65, a.sin() * 0.35)).with_rotation(Quat::from_rotation_arc(Vec3::Y, Vec3::new(-d.x, 2.0, -d.z).normalize())), lin(0x5a3a22));
            }
        }
        NodeKind::BogLily => {
            for i in 0..4 {
                let a = i as f32 * 1.6 + rng.f();
                let r = rng.range(0.1, 0.35);
                mb.add_solid(&cyl(0.25, 0.03, 8), Transform::from_xyz(a.cos() * r, 0.05, a.sin() * r), lin(0x3a5a2a));
                for k in 0..5 {
                    let b = k as f32 * 1.256;
                    mb.add_solid(&cone(0.05, 0.22, 4), Transform::from_xyz(a.cos() * r + b.cos() * 0.06, 0.14, a.sin() * r + b.sin() * 0.06).with_rotation(Quat::from_rotation_z(b.cos() * 0.5) * Quat::from_rotation_x(b.sin() * 0.5)), LinearRgba::rgb(2.2, 2.3, 2.6));
                }
            }
        }
        NodeKind::SpiritLantern => gltf = Some("models/grave/post_lantern.gltf"),
        NodeKind::Starbloom => {
            // a star bloom: a rosette of pale blue leaves, and five tall stems each holding a glowing six-pointed star
            for i in 0..10 {
                let a = i as f32 * 0.63 + rng.f() * 0.2;
                let tilt = Quat::from_rotation_y(-a) * Quat::from_rotation_z(1.1);
                mb.add_solid(&cone(0.08, 0.42, 4), Transform::from_xyz(a.cos() * 0.16, 0.08, a.sin() * 0.16).with_rotation(tilt).with_scale(Vec3::new(1.0, 1.0, 0.3)), lin(0x5a7aa8) * rng.range(0.85, 1.15));
            }
            for i in 0..5 {
                let a = i as f32 * 1.256 + rng.f() * 0.4;
                let r = rng.range(0.08, 0.22);
                let h = rng.range(0.55, 0.9);
                mb.add_solid(&cyl(0.012, h, 3), Transform::from_xyz(a.cos() * r, h * 0.5, a.sin() * r), lin(0x6a8ab0));
                for k in 0..6 {
                    let b = k as f32 * 1.047;
                    let d = Vec3::new(b.cos(), 0.15, b.sin()).normalize();
                    mb.add_solid(&cone(0.028, 0.13, 3), Transform::from_translation(Vec3::new(a.cos() * r, h, a.sin() * r) + d * 0.05).with_rotation(Quat::from_rotation_arc(Vec3::Y, d)), LinearRgba::rgb(2.4, 2.6, 4.2));
                }
                mb.add_solid(&ico(0.035, 1), Transform::from_xyz(a.cos() * r, h, a.sin() * r), LinearRgba::rgb(4.0, 4.0, 5.0));
            }
        }
        NodeKind::AstralVein | NodeKind::ResonantShard => {
            // a dark rock grown through with crystals (violet starlight for astralite, pale rose for the singing shards)
            let (stone, glow) = if kind == NodeKind::AstralVein { (lin(0x3a3450), LinearRgba::rgb(2.0, 1.2, 4.2)) } else { (lin(0x8a8090), LinearRgba::rgb(3.4, 2.4, 3.0)) };
            mb.add(&ico(0.85, 1), Transform::from_xyz(0.0, 0.38, 0.0).with_scale(Vec3::new(1.2, 0.7, 1.0)), move |_, _, n| mix(stone * 0.6, stone * 1.2, n.y * 0.5 + 0.5));
            for i in 0..8 {
                let a = i as f32 * 0.79 + rng.f() * 0.4;
                let at = Vec3::new(a.cos() * 0.55, 0.5 + rng.range(-0.1, 0.3), a.sin() * 0.45);
                let out = (at - Vec3::Y * 0.1).normalize();
                let len = rng.range(0.4, 1.1);
                mb.add_solid(&cone(0.14, len, 5), Transform::from_translation(at).with_rotation(Quat::from_rotation_arc(Vec3::Y, out)), glow * rng.range(0.7, 1.2));
            }
            mb.add_solid(&cone(0.22, 1.6, 6), Transform::from_xyz(0.05, 0.6, 0.0), glow);
        }
        NodeKind::IronfernLog => {
            // a fallen trunk of iron fern: grey-green and banded, the crown of fronds still on it
            let yaw = rng.f() * 6.28;
            let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
            for k in 0..5 {
                let at = Quat::from_rotation_y(yaw) * Vec3::new(-1.2 + k as f32 * 0.55, 0.34, 0.0);
                mb.add_solid(&cyl(0.36 - k as f32 * 0.02, 0.5, 8), Transform::from_translation(at).with_rotation(rot), if k % 2 == 0 { lin(0x4a5a48) } else { lin(0x5a6a50) });
            }
            let crown = Quat::from_rotation_y(yaw) * Vec3::new(1.5, 0.4, 0.0);
            for i in 0..7 {
                let a = i as f32 * 0.9;
                let d = Quat::from_rotation_y(yaw) * Vec3::new(0.8, 0.25 * a.sin(), a.cos()).normalize();
                mb.add_solid(&cone(0.16, 1.4, 3), Transform::from_translation(crown + d * 0.6).with_rotation(Quat::from_rotation_arc(Vec3::Y, d)).with_scale(Vec3::new(1.0, 1.0, 0.2)), lin(0x4a8a3a) * rng.range(0.8, 1.2));
            }
        }
        NodeKind::StormFeather => {
            // a great feather stuck in the grass, the air crackling round it
            for i in 0..3 {
                let a = i as f32 * 2.1 + rng.f();
                let tilt = Quat::from_rotation_z(a.cos() * 0.35) * Quat::from_rotation_x(a.sin() * 0.35);
                let at = Vec3::new(a.cos() * 0.25, 0.0, a.sin() * 0.25);
                mb.add_solid(&cyl(0.015, 1.2, 3), Transform::from_translation(at + tilt * Vec3::Y * 0.6).with_rotation(tilt), lin(0xd8d8e0));
                mb.add_solid(&ico(0.3, 1), Transform::from_translation(at + tilt * Vec3::Y * 0.75).with_rotation(tilt).with_scale(Vec3::new(0.5, 1.6, 0.08)), LinearRgba::rgb(1.4, 1.7, 2.4));
            }
        }
        NodeKind::DinoEgg => {
            // a nest of trampled fern and three great mottled eggs
            for i in 0..10 {
                let a = i as f32 * 0.63;
                mb.add_solid(&cyl(0.05, 1.0, 3), Transform::from_xyz(a.cos() * 0.55, 0.08, a.sin() * 0.55).with_rotation(Quat::from_rotation_y(a) * Quat::from_rotation_x(1.4)), lin(0x6a5a3a));
            }
            for i in 0..3 {
                let a = i as f32 * 2.1;
                mb.add(&ico(0.28, 2), Transform::from_xyz(a.cos() * 0.22, 0.32, a.sin() * 0.22).with_scale(Vec3::new(1.0, 1.3, 1.0)), |p, _, _| {
                    let spot = ((p.x * 23.0).sin() * (p.y * 19.0).sin() * (p.z * 17.0).sin()).abs();
                    if spot > 0.55 { [0.35, 0.28, 0.18, 1.0] } else { [0.85, 0.8, 0.62, 1.0] }
                });
            }
        }
        NodeKind::SporeSac => {
            // a swollen sac on a stalk, glowing green from within, smaller ones round it
            mb.add_solid(&cyl(0.1, 0.5, 6), Transform::from_xyz(0.0, 0.25, 0.0), lin(0x5a4a5a));
            mb.add_solid(&ico(0.45, 2), Transform::from_xyz(0.0, 0.8, 0.0).with_scale(Vec3::new(1.0, 1.2, 1.0)), LinearRgba::rgb(1.1, 2.6, 0.9));
            for i in 0..4 {
                let a = i as f32 * 1.57 + 0.4;
                mb.add_solid(&ico(0.18, 1), Transform::from_xyz(a.cos() * 0.5, 0.2, a.sin() * 0.5), LinearRgba::rgb(0.9, 2.2, 1.4));
            }
        }
        NodeKind::StarFragment => {
            // a piece of a fallen star in a little crater, still burning white and violet
            for i in 0..8 {
                let a = i as f32 * 0.785;
                mb.add_solid(&ico(0.22, 0), Transform::from_xyz(a.cos() * 0.75, 0.06, a.sin() * 0.75), lin(0x2a2438));
            }
            mb.add_solid(&ico(0.38, 1), Transform::from_xyz(0.0, 0.35, 0.0).with_rotation(Quat::from_rotation_z(0.5)), LinearRgba::rgb(4.0, 3.4, 6.0));
            for i in 0..5 {
                let a = i as f32 * 1.256;
                let d = Vec3::new(a.cos(), 0.8, a.sin()).normalize();
                mb.add_solid(&cone(0.07, 0.5, 4), Transform::from_translation(Vec3::Y * 0.35 + d * 0.3).with_rotation(Quat::from_rotation_arc(Vec3::Y, d)), LinearRgba::rgb(2.6, 1.8, 4.6));
            }
        }
        NodeKind::GiantClam => {
            // a giant clam half open in the sand, a pearl glowing inside
            let yaw = Quat::from_rotation_y(rng.f() * 6.28);
            mb.add(&ico(0.6, 2), Transform::from_rotation(yaw).with_translation(Vec3::Y * 0.12).with_scale(Vec3::new(1.0, 0.28, 0.8)), |p, _, _| {
                let rib = ((p.x * 18.0).sin() * 0.5 + 0.5) * 0.25;
                [0.55 + rib, 0.5 + rib, 0.48 + rib, 1.0]
            });
            mb.add(&ico(0.6, 2), Transform::from_rotation(yaw * Quat::from_rotation_x(-0.7)).with_translation(yaw * Vec3::new(0.0, 0.32, -0.25)).with_scale(Vec3::new(1.0, 0.25, 0.8)), |p, _, _| {
                let rib = ((p.x * 18.0).sin() * 0.5 + 0.5) * 0.25;
                [0.6 + rib, 0.52 + rib, 0.5 + rib, 1.0]
            });
            mb.add_solid(&ico(0.13, 2), Transform::from_translation(Vec3::new(0.0, 0.26, 0.0)), LinearRgba::rgb(3.2, 3.0, 3.4));
        }
        NodeKind::RuneBone => {
            // a great curved rib of the titan, lying in the frost, runes burning in it
            let yaw = Quat::from_rotation_y(rng.f() * 6.28);
            for k in 0..6 {
                let t = k as f32 / 5.0;
                let at = yaw * Vec3::new(-1.0 + t * 2.0, 0.2 + (t * 3.14).sin() * 0.6, 0.0);
                mb.add_solid(&cyl(0.16 - t * 0.05, 0.5, 6), Transform::from_translation(at).with_rotation(yaw * Quat::from_rotation_z(1.2 - t * 2.4)), lin(0xd8ceb4));
                if k % 2 == 1 {
                    mb.add_solid(&cuboid(0.08, 0.14, 0.34), Transform::from_translation(at + Vec3::Y * 0.05).with_rotation(yaw), LinearRgba::rgb(3.4, 1.8, 0.5));
                }
            }
        }
        NodeKind::MoonPetal => {
            // moon blossoms: tall pale stems, wide white-silver cups glowing a little blue
            for i in 0..4 {
                let a = i as f32 * 1.57 + rng.f() * 0.6;
                let r = rng.range(0.1, 0.35);
                let h = rng.range(0.45, 0.8);
                mb.add_solid(&cyl(0.018, h, 3), Transform::from_xyz(a.cos() * r, h * 0.5, a.sin() * r), lin(0x5a6a8a));
                for k in 0..6 {
                    let b = k as f32 * 1.047;
                    let d = Vec3::new(b.cos(), 0.7, b.sin()).normalize();
                    mb.add_solid(&cone(0.05, 0.2, 3), Transform::from_translation(Vec3::new(a.cos() * r, h, a.sin() * r) + d * 0.06).with_rotation(Quat::from_rotation_arc(Vec3::Y, d)).with_scale(Vec3::new(1.0, 1.0, 0.3)), LinearRgba::rgb(2.6, 2.8, 3.8));
                }
            }
        }
        NodeKind::Silverleaf | NodeKind::Firethorn | NodeKind::Frostlotus => {
            // a herb: a low clump of leaves, its flowers (or thorns, or petals) of its colour
            let (leaf, bloom) = match kind {
                NodeKind::Silverleaf => (lin(0x7aa088), LinearRgba::rgb(2.2, 2.3, 2.4)),
                NodeKind::Firethorn => (lin(0x6a3a28), LinearRgba::rgb(3.2, 0.9, 0.2)),
                _ => (lin(0x8ab8d0), LinearRgba::rgb(1.2, 2.0, 3.4)),
            };
            for i in 0..9 {
                let a = i as f32 * 0.7 + rng.f();
                let r = rng.range(0.05, 0.35);
                let h = rng.range(0.25, 0.55);
                let tilt = Quat::from_rotation_z(a.cos() * 0.5) * Quat::from_rotation_x(a.sin() * 0.5);
                mb.add_solid(&cone(0.09, h, 4), Transform::from_xyz(a.cos() * r, h * 0.4, a.sin() * r).with_rotation(tilt).with_scale(Vec3::new(1.0, 1.0, 0.35)), leaf * rng.range(0.8, 1.2));
            }
            for i in 0..5 {
                let a = i as f32 * 1.256 + rng.f() * 0.5;
                let r = rng.range(0.1, 0.3);
                let h = rng.range(0.4, 0.65);
                if kind == NodeKind::Frostlotus {
                    for k in 0..5 {
                        let b = k as f32 * 1.256;
                        mb.add_solid(&cone(0.045, 0.16, 4), Transform::from_xyz(a.cos() * r + b.cos() * 0.05, h, a.sin() * r + b.sin() * 0.05).with_rotation(Quat::from_rotation_z(b.cos() * 0.6) * Quat::from_rotation_x(b.sin() * 0.6)), bloom);
                    }
                } else if kind == NodeKind::Firethorn {
                    mb.add_solid(&cone(0.03, 0.22, 4), Transform::from_xyz(a.cos() * r, h, a.sin() * r), bloom);
                } else {
                    mb.add_solid(&ico(0.05, 1), Transform::from_xyz(a.cos() * r, h, a.sin() * r), bloom);
                }
            }
        }
        NodeKind::CopperVein | NodeKind::IronVein | NodeKind::MoonsilverVein => {
            // a rock with veins of ore showing in it
            let (stone, ore) = match kind {
                NodeKind::CopperVein => (lin(0x6a625a), LinearRgba::rgb(1.6, 0.7, 0.3)),
                NodeKind::IronVein => (lin(0x5a5a60), LinearRgba::rgb(0.75, 0.72, 0.7)),
                _ => (lin(0x6a7080), LinearRgba::rgb(1.6, 2.2, 3.2)),
            };
            mb.add(&ico(0.9, 1), Transform::from_xyz(0.0, 0.45, 0.0).with_scale(Vec3::new(1.2, 0.75, 1.0)), move |_, _, n| mix(stone * 0.7, stone * 1.2, n.y * 0.5 + 0.5));
            mb.add(&ico(0.5, 1), Transform::from_xyz(0.7, 0.3, 0.3).with_scale(Vec3::new(1.0, 0.8, 1.1)), move |_, _, n| mix(stone * 0.6, stone * 1.1, n.y * 0.5 + 0.5));
            for i in 0..7 {
                let a = i as f32 * 0.9 + rng.f();
                let at = Vec3::new(a.cos() * 0.75, 0.45 + rng.range(-0.1, 0.35), a.sin() * 0.62);
                let out = (at - Vec3::Y * 0.45).normalize();
                mb.add_solid(&cone(0.1, 0.32, 4), Transform::from_translation(at).with_rotation(Quat::from_rotation_arc(Vec3::Y, out)), ore * rng.range(0.85, 1.15));
            }
        }
        NodeKind::OakLog | NodeKind::PineLog | NodeKind::ShadowLog => {
            // a fallen trunk, a stump beside it, a branch or two
            let (bark, inner) = match kind {
                NodeKind::OakLog => (lin(0x6a4a30), lin(0xc8a070)),
                NodeKind::PineLog => (lin(0x7a3e28), lin(0xd8b080)),
                _ => (lin(0x3a2a40), LinearRgba::rgb(1.3, 0.6, 2.2)),
            };
            let yaw = rng.f() * 6.28;
            let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
            mb.add_solid(&cyl(0.32, 2.4, 9), Transform::from_xyz(0.0, 0.32, 0.0).with_rotation(rot), bark);
            let end = Quat::from_rotation_y(yaw) * Vec3::X * 1.21;
            mb.add_solid(&cyl(0.27, 0.04, 9), Transform::from_translation(end + Vec3::Y * 0.32).with_rotation(rot), inner);
            mb.add_solid(&cyl(0.35, 0.5, 9), Transform::from_translation(Quat::from_rotation_y(yaw) * Vec3::new(-0.4, 0.25, 1.1)), bark * 0.9);
            mb.add_solid(&cyl(0.31, 0.04, 9), Transform::from_translation(Quat::from_rotation_y(yaw) * Vec3::new(-0.4, 0.51, 1.1)), inner);
            for i in 0..2 {
                let at = Quat::from_rotation_y(yaw) * Vec3::new(-0.5 + i as f32 * 0.8, 0.55, 0.0);
                mb.add_solid(&cyl(0.07, 0.9, 5), Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw + i as f32) * Quat::from_rotation_x(0.8)), bark * 1.1);
            }
        }
        NodeKind::FrozenSoul => {
            for i in 0..5 {
                let a = i as f32 * 1.256;
                let h = rng.range(1.2, 2.2);
                mb.add_solid(&cone(0.3, h, 5), Transform::from_xyz(a.cos() * 0.4, h * 0.45, a.sin() * 0.4).with_rotation(Quat::from_rotation_z(a.cos() * 0.2)), LinearRgba::rgb(0.9, 1.6, 2.4));
            }
            mb.add_solid(&ico(0.3, 1), Transform::from_xyz(0.0, 1.1, 0.0), LinearRgba::rgb(2.5, 3.5, 5.0));
        }
    }
    if let Some(path) = gltf {
        let child = commands
            .spawn((WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))), Transform::from_scale(Vec3::splat(3.2)).with_rotation(Quat::from_rotation_y(rng.f() * 6.0))))
            .id();
        commands.entity(root).add_child(child);
    } else {
        let mat = commands.spawn_empty().id();
        commands.entity(mat).try_despawn();
        let child = commands
            .spawn((Mesh3d(meshes.add(mb.build())), MeshMaterial3d::<StandardMaterial>(Handle::default()), Transform::IDENTITY, NotShadowCaster, NodeMesh))
            .id();
        commands.entity(root).add_child(child);
    }
    let sparkle = vfx::fx_quad(commands, vfxa, vfxa.sparkle.clone(), pos + Vec3::Y * 1.4, Quat::IDENTITY, 1e9, 1.1, 1.1, 1.2, true);
    commands.entity(sparkle).try_insert((NodeSparkle, Visibility::Hidden, vfx::Bob { base: pos.y + 1.4, amp: 0.2, speed: 2.5 }));
    commands.entity(root).add_child(sparkle);
    commands.entity(sparkle).try_insert(Transform::from_xyz(0.0, 1.4, 0.0));
}

#[derive(Component)]
pub struct NodeMesh;

/// Give node meshes a shared vertex-colour material once.
fn node_material(mut commands: Commands, q: Query<Entity, Added<NodeMesh>>, mut mat: Local<Option<Handle<StandardMaterial>>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let m = mat.get_or_insert_with(|| mats.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.7, ..default() })).clone();
    for e in &q {
        commands.entity(e).try_insert(MeshMaterial3d(m.clone()));
    }
}

fn node_relevant(c: &Character, kind: NodeKind) -> bool {
    // (the crafting spots are always there to be gathered)
    if kind.material().is_some() {
        return true;
    }
    c.quests.iter().any(|aq| {
        let d = crate::data::quests::def(aq.id);
        d.objs.iter().enumerate().any(|(i, o)| matches!(o, Obj::Gather { node, count, .. } if *node == kind && aq.progress.get(i).copied().unwrap_or(0) < *count))
    })
}

fn update_nodes(
    time: Res<Time>,
    character: Res<Character>,
    mut nodes: Query<(&mut GatherNode, &Children, &mut Visibility)>,
    mut sparkles: Query<&mut Visibility, (With<NodeSparkle>, Without<GatherNode>)>,
) {
    for (mut n, children, mut vis) in &mut nodes {
        if !n.active {
            n.respawn -= time.delta_secs();
            if n.respawn <= 0.0 {
                n.active = true;
            }
        }
        let show = n.active || n.kind == NodeKind::EmberShrine;
        *vis = if show { Visibility::Inherited } else { Visibility::Hidden };
        let relevant = n.active && node_relevant(&character, n.kind);
        for c in children.iter() {
            if let Ok(mut v) = sparkles.get_mut(c) {
                *v = if relevant { Visibility::Inherited } else { Visibility::Hidden };
            }
        }
    }
}

fn update_markers(
    character: Res<Character>,
    mm: Res<MarkerMeshes>,
    time: Res<Time>,
    mut q: Query<(&QuestMarker, &mut Mesh3d, &mut Visibility, &mut Transform, &mut MeshMaterial3d<StandardMaterial>)>,
    mut gray: Local<Option<Handle<StandardMaterial>>>,
    mut blue: Local<Option<Handle<StandardMaterial>>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    vfxa: Res<VfxAssets>,
) {
    let g = gray.get_or_insert_with(|| mats.add(StandardMaterial { base_color: Color::srgb(0.6, 0.6, 0.65), unlit: true, ..default() })).clone();
    let b = blue.get_or_insert_with(|| mats.add(StandardMaterial { base_color: crate::ui::theme::DAILY, emissive: LinearRgba::from(crate::ui::theme::DAILY) * 2.0, unlit: true, ..default() })).clone();
    for (m, mut mesh, mut vis, mut tf, mut mat) in &mut q {
        let turnins = quests::turnins(&character, m.npc);
        let offers = quests::offers(&character, m.npc);
        let ready = !turnins.is_empty();
        // (the guild's master has a way of mastery to teach, once the hero may choose one)
        let offer = !offers.is_empty() || (m.npc == crate::data::npcs::Npc::Odila && (character.spec_ready() || character.ascent_ready()));
        // (only daily quests to give or take: the mark is blue, as in the quest log)
        let is_daily = |q: &Q| crate::data::quests::def(*q).daily;
        let daily = if ready { turnins.iter().all(is_daily) } else { !offers.is_empty() && offers.iter().all(is_daily) };
        let progress = !quests::in_progress_for(&character, m.npc).is_empty();
        let soon = quests::soon_available(&character, m.npc);
        let (show, question, golden) = if ready {
            (true, true, true)
        } else if offer {
            (true, false, true)
        } else if progress {
            (true, true, false)
        } else if soon {
            (true, false, false)
        } else {
            (false, false, false)
        };
        *vis = if show { Visibility::Inherited } else { Visibility::Hidden };
        mesh.0 = if question { mm.question.clone() } else { mm.bang.clone() };
        mat.0 = if golden && daily { b.clone() } else if golden { vfxa.quest_mat.clone() } else { g.clone() };
        tf.rotation = Quat::from_rotation_y(time.elapsed_secs() * 1.6);
        let s = 1.0 + (time.elapsed_secs() * 3.0).sin() * 0.06;
        tf.scale = Vec3::splat(if golden { 1.25 * s } else { 1.0 });
    }
}

fn update_barrier(character: Res<Character>, mut q: Query<&mut Visibility, With<Barrier>>) {
    let open = character.quest_done(Q::TheEmberCrown);
    for mut v in &mut q {
        *v = if open { Visibility::Hidden } else { Visibility::Inherited };
    }
}

/// Block the bridge until the Ember Crown is assembled.
fn bridge_block(character: Res<Character>, mut q: Query<&mut Transform, With<Player>>, mut toasts: MessageWriter<Toast>, mut cd: Local<f32>, time: Res<Time>) {
    *cd -= time.delta_secs();
    if character.quest_done(Q::TheEmberCrown) {
        return;
    }
    let Ok(mut tf) = q.single_mut() else { return };
    let bz = BRIDGE_START.y - 4.0;
    if tf.translation.x.abs() < 4.0 && tf.translation.z < bz && tf.translation.z > BRIDGE_END.y - 4.0 {
        tf.translation.z = bz + 0.2;
        if *cd <= 0.0 {
            *cd = 3.0;
            toasts.write(Toast::error("Eine Barriere aus Schleiermagie versperrt die Brücke."));
        }
    }
}

/// Find the best interactable and handle the A button.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn interact(
    mut commands: Commands,
    mut controls: ResMut<Controls>,
    mut prompt: ResMut<InteractPrompt>,
    mut gathering: ResMut<Gathering>,
    mut character: ResMut<Character>,
    mut player: Query<(Entity, &mut Transform, &Unit, &mut AnimCtl, &mut Mover), With<Player>>,
    npcs: Query<(Entity, &NpcTag, &Transform), Without<Player>>,
    mut corpses: Query<(Entity, &Transform, &mut Loot, &Children), (Without<Player>, Without<NpcTag>)>,
    nodes: Query<(Entity, &Transform, Option<&GatherNode>, Option<&crate::quest_tasks::QuestSpot>), (Or<(With<GatherNode>, With<crate::quest_tasks::QuestSpot>)>, Without<Player>, Without<NpcTag>)>,
    portals: Query<(&Transform, &Portal), (Without<Player>, Without<NpcTag>, Without<GatherNode>)>,
    sparkles: Query<Entity, With<crate::loot::LootSparkle>>,
    mut next: ResMut<NextState<PlayState>>,
    mut toasts: MessageWriter<Toast>,
    mut sfx: MessageWriter<Sfx>,
    mut quest_ev: MessageWriter<QuestEvent>,
    mut fade: ResMut<crate::ui::ScreenFade>,
) {
    let Ok((_pe, mut ptf, unit, mut anim, mut mv)) = player.single_mut() else { return };
    let pos = ptf.translation;
    prompt.label = None;
    prompt.target = None;
    if unit.dead {
        return;
    }
    if gathering.node.is_some() {
        return;
    }
    #[derive(Clone, Copy)]
    enum Act {
        Talk(Entity, Npc),
        Loot(Entity),
        Gather(Entity, NodeKind),
        Use(Entity, &'static str),
        Portal(Vec3, f32),
    }
    let mut best: Option<(f32, Act, String)> = None;
    let mut consider = |d: f32, a: Act, label: String| {
        if best.as_ref().is_none_or(|b| d < b.0) {
            best = Some((d, a, label));
        }
    };
    for (e, tag, tf) in &npcs {
        let d = tf.translation.distance(pos);
        if d < 4.2 {
            let def = crate::data::npcs::def(tag.0);
            consider(d, Act::Talk(e, tag.0), format!("Sprechen: {}", def.name));
        }
    }
    for (e, tf, loot, _) in &corpses {
        let d = tf.translation.distance(pos);
        // (Emberdawn: not in the thick of a fight, where the prompt would only stand over the fray)
        if d < 3.6 && !loot.is_empty() && !unit.in_combat() {
            consider(d - 0.5, Act::Loot(e), "Plündern".into());
        }
    }
    for (e, tf, n, spot) in &nodes {
        let d = tf.translation.distance(pos);
        if let Some(n) = n {
            if d < 3.2 && n.active && node_relevant(&character, n.kind) {
                consider(d - 0.3, Act::Gather(e, n.kind), format!("{}: {}", n.kind.verb(), n.kind.name()));
            }
        } else if let Some(s) = spot {
            if d < 3.4 {
                consider(d - 0.4, Act::Use(e, s.verb), s.verb.to_string());
            }
        }
    }
    for (tf, p) in &portals {
        let d = tf.translation.distance(pos);
        if d < 4.0 {
            consider(d, Act::Portal(p.to, p.yaw), p.label.into());
        }
    }
    let Some((_, act, label)) = best else { return };
    prompt.label = Some(label);
    if !controls.just_pressed(Btn::A) {
        return;
    }
    controls.consume(Btn::A);
    match act {
        Act::Talk(e, npc) => {
            // talk objectives
            quest_ev.write(QuestEvent::Talk(npc));
            let _ = e;
            commands.insert_resource(DialogueState { npc, view: DView::Root, cursor: 0 });
            next.set(PlayState::Dialogue);
            sfx.write(Sfx::ui("ui_open"));
            if mv.mounted {
                mv.mounted = false;
            }
        }
        Act::Loot(e) => {
            if let Ok((_, _, mut loot, children)) = corpses.get_mut(e) {
                take_loot(&mut loot, &mut character, &mut toasts, &mut sfx);
                if loot.is_empty() {
                    for c in children.iter() {
                        if sparkles.get(c).is_ok() {
                            commands.entity(c).try_despawn();
                        }
                    }
                }
                anim.trigger(Anim::Interact);
            }
        }
        Act::Gather(e, kind) => {
            gathering.node = Some(e);
            gathering.t = 0.0;
            gathering.max = kind.time();
            gathering.label = format!("{} …", kind.verb());
            anim.hold = Some(Anim::Interact);
            sfx.write(Sfx::at("gather", pos));
        }
        Act::Use(e, verb) => {
            gathering.node = Some(e);
            gathering.t = 0.0;
            gathering.max = 2.5;
            gathering.label = format!("{verb} …");
            anim.hold = Some(Anim::Interact);
            sfx.write(Sfx::at("gather", pos));
        }
        Act::Portal(to, yaw) => {
            fade.start(0.5);
            sfx.write(Sfx::ui("portal"));
            ptf.translation = to;
            mv.yaw = yaw;
            mv.last_safe = to;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn gather_progress(
    time: Res<Time>,
    mut gathering: ResMut<Gathering>,
    mut player: Query<(&Unit, &mut AnimCtl, &Mover, &Transform, &mut Auras), With<Player>>,
    mut nodes: Query<(&mut GatherNode, &Transform)>,
    mut quest_ev: MessageWriter<QuestEvent>,
    mut sfx: MessageWriter<Sfx>,
    mut commands: Commands,
    vfxa: Res<VfxAssets>,
    mut toasts: MessageWriter<Toast>,
    mut budget: ResMut<crate::vfx::LightBudget>,
    spots: Query<(&crate::quest_tasks::QuestSpot, &Transform), Without<GatherNode>>,
) {
    let Some(ne) = gathering.node else { return };
    let Ok((unit, mut anim, mv, ptf, mut auras)) = player.single_mut() else { return };
    if unit.dead || mv.moving || unit.combat_timer < 0.2 {
        gathering.node = None;
        anim.hold = None;
        return;
    }
    gathering.t += time.delta_secs();
    if gathering.t >= gathering.max {
        gathering.node = None;
        anim.hold = None;
        if let Ok((mut n, tf)) = nodes.get_mut(ne) {
            quest_ev.write(QuestEvent::Gather(n.kind));
            let school = match n.kind {
                NodeKind::EmberShrine | NodeKind::EmberForge => School::Fire,
                NodeKind::FrozenSoul => School::Frost,
                NodeKind::SignalFire => School::Fire,
                NodeKind::SpiritLantern => School::Holy,
                NodeKind::Flotsam => School::Physical,
                NodeKind::GlowShroom => School::Arcane,
                NodeKind::StarFragment | NodeKind::ResonantShard | NodeKind::MoonPetal => School::Arcane,
                NodeKind::GiantClam => School::Frost,
                NodeKind::RuneBone => School::Fire,
                NodeKind::StormFeather => School::Nature,
                NodeKind::WebSac => School::Fire,
                _ => School::Nature,
            };
            vfx::aoe_burst(&mut commands, &vfxa, tf.translation, 1.6, school, 0.7);
            if n.kind == NodeKind::EmberShrine {
                vfx::aoe_burst(&mut commands, &vfxa, ptf.translation, 5.0, School::Fire, 1.6);
                vfx::ground_sigil(&mut commands, &vfxa, ptf.translation, 4.0, School::Fire, 2.0);
                vfx::flash(&mut commands, ptf.translation + Vec3::Y * 2.0, School::Fire, 800_000.0, 20.0, &mut budget);
                auras.apply(crate::combat::Aura::new("ember_blessing", "Segen der Glut", crate::combat::AuraKind::DamageDone(1.1), 600.0, School::Fire, Glyph::Flame, true));
                toasts.write(Toast::banner("Die Glut erwacht in Euch", "Segen der Glut: +10 % Schaden für 10 Minuten"));
                sfx.write(Sfx::ui("level_up"));
            } else {
                sfx.write(Sfx::ui("loot_item"));
                n.active = false;
                n.respawn = 40.0;
            }
        } else if let Ok((s, tf)) = spots.get(ne) {
            // a quest's deed done at its place
            quest_ev.write(QuestEvent::Used(s.q, s.i));
            vfx::aoe_burst(&mut commands, &vfxa, tf.translation, 3.0, School::Holy, 1.2);
            vfx::flash(&mut commands, tf.translation + Vec3::Y * 2.0, School::Holy, 500_000.0, 16.0, &mut budget);
            sfx.write(Sfx::ui("quest_progress"));
        }
    } else {
        anim.hold = Some(Anim::Interact);
    }
}

pub struct NpcPlugin;

impl Plugin for NpcPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InteractPrompt>()
            .init_resource::<Gathering>()
            .add_systems(OnEnter(AppState::Loading), spawn_npcs)
            .add_systems(
                Update,
                (interact.before(crate::combat::CombatSet::Act).run_if(in_world), gather_progress, bridge_block)
                    .run_if(in_state(AppState::Playing).and_then(crate::states::sim_running)),
            )
            .add_systems(Update, (update_nodes, update_markers, update_barrier, node_material).run_if(in_state(AppState::Playing)));
    }
}
