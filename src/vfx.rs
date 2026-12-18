//! Spell VFX in the "small magic" spirit: over-bright cores, additive particles, rune sigils,
//! flash lights, shockwave rings, screen shake and hit-stop.

use crate::combat::projectile::ProjStyle;
use crate::data::School;
use crate::settings::Quality;
use crate::states::AppState;
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crate::magic::{self, kind, Mark};

pub const SCHOOLS: [School; 7] = [School::Physical, School::Fire, School::Frost, School::Arcane, School::Nature, School::Shadow, School::Holy];

/// Colour ramp per school: white-hot → core → mid → dim.
pub fn ramp(s: School) -> [LinearRgba; 4] {
    let h = |x: u32| crate::util::lin_hex(x);
    match s {
        School::Fire => [h(0xfff4d0) * 4.0, h(0xffc840) * 3.2, h(0xff6a1c) * 2.4, h(0xb02010) * 1.2],
        School::Frost => [h(0xffffff) * 3.5, h(0xd8f6ff) * 2.8, h(0x7fd8ff) * 2.0, h(0x3a7aff) * 1.1],
        School::Arcane => [h(0xffe8ff) * 3.5, h(0xd090ff) * 3.0, h(0xa06bff) * 2.2, h(0x6fe6ff) * 1.4],
        School::Nature => [h(0xf8ffd0) * 3.2, h(0xc8ff60) * 2.6, h(0x7dff5a) * 2.0, h(0xf4d84a) * 1.2],
        School::Shadow => [h(0xffe0ff) * 2.4, h(0xd060ff) * 2.2, h(0x8a30d0) * 1.8, h(0x301050) * 1.0],
        School::Holy => [h(0xffffff) * 4.0, h(0xfff1c9) * 3.2, h(0xffd98a) * 2.4, h(0xffb040) * 1.2],
        School::Physical => [h(0xffffff) * 2.6, h(0xfff0c0) * 2.0, h(0xffd890) * 1.4, h(0xa09080) * 0.8],
    }
}

#[derive(Resource)]
pub struct VfxAssets {
    pub quad: Handle<Mesh>,
    pub orb: Handle<Mesh>,
    pub shard: Handle<Mesh>,
    pub glow: [[Handle<StandardMaterial>; 4]; 7],
    pub spark: [Handle<StandardMaterial>; 7],
    pub sigil: [Handle<StandardMaterial>; 7],
    pub ring: [Handle<StandardMaterial>; 7],
    pub smoke: Handle<StandardMaterial>,
    pub core: [Handle<StandardMaterial>; 7],
    pub tele_ring: Handle<StandardMaterial>,
    pub tele_fill: Handle<StandardMaterial>,
    pub tele_dark: Handle<StandardMaterial>,
    pub blob_shadow: Handle<StandardMaterial>,
    pub blob_mesh: Handle<Mesh>,
    pub marker_ring: Handle<StandardMaterial>,
    pub quest_mat: Handle<StandardMaterial>,
    pub sparkle: Handle<StandardMaterial>,
    pub arrow_mat: Handle<StandardMaterial>,
    pub arrow_mesh: Handle<Mesh>,
}

fn make_image(size: u32, f: impl Fn(f32, f32) -> f32) -> Image {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for j in 0..size {
        for i in 0..size {
            let x = (i as f32 + 0.5) / size as f32 * 2.0 - 1.0;
            let y = (j as f32 + 0.5) / size as f32 * 2.0 - 1.0;
            let v = f(x, y).clamp(0.0, 1.0);
            let b = (v * 255.0) as u8;
            data.extend_from_slice(&[255, 255, 255, b]);
        }
    }
    let mut img = Image::new(
        Extent3d { width: size, height: size, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::linear();
    img
}

fn setup_vfx(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let glow_img = images.add(make_image(64, |x, y| {
        let r = (x * x + y * y).sqrt();
        (1.0 - r).max(0.0).powf(1.8)
    }));
    let spark_img = images.add(make_image(64, |x, y| {
        let r = (x * x + y * y).sqrt();
        let cross = (1.0 - (x.abs() * 6.0 + y.abs() * 0.8)).max(0.0) + (1.0 - (y.abs() * 6.0 + x.abs() * 0.8)).max(0.0);
        (cross * 0.8 + (1.0 - r * 2.5).max(0.0)).min(1.0)
    }));
    let ring_img = images.add(make_image(128, |x, y| {
        let r = (x * x + y * y).sqrt();
        (1.0 - ((r - 0.85).abs() / 0.12)).max(0.0).powf(1.5)
    }));
    let smoke_img = images.add(make_image(64, |x, y| {
        let r = (x * x + y * y).sqrt();
        (1.0 - r).max(0.0).powf(1.2) * 0.8
    }));
    let tele_ring_img = images.add(make_image(128, |x, y| {
        let r = (x * x + y * y).sqrt();
        ((1.0 - ((r - 0.96).abs() / 0.04)).max(0.0) + if r < 0.96 { 0.18 } else { 0.0 }).min(1.0)
    }));
    let disc_img = images.add(make_image(128, |x, y| {
        let r = (x * x + y * y).sqrt();
        if r < 0.97 { 0.55 + 0.45 * (r / 0.97).powi(6) } else { (1.0 - (r - 0.97) / 0.03).max(0.0) * 0.6 }
    }));
    let blob_img = images.add(make_image(64, |x, y| {
        let r = (x * x + y * y).sqrt();
        (1.0 - r).max(0.0).powf(0.9) * 0.55
    }));
    let marker_img = images.add(make_image(128, |x, y| {
        let r = (x * x + y * y).sqrt();
        let ang = y.atan2(x);
        let dash = if ((ang / std::f32::consts::TAU * 12.0).fract()) < 0.6 { 1.0 } else { 0.25 };
        (1.0 - ((r - 0.88).abs() / 0.07)).max(0.0) * dash
    }));

    let add_mat = |mats: &mut Assets<StandardMaterial>, tex: &Handle<Image>, c: LinearRgba| {
        mats.add(StandardMaterial {
            base_color: Color::LinearRgba(c),
            base_color_texture: Some(tex.clone()),
            unlit: true,
            alpha_mode: AlphaMode::Add,
            double_sided: true,
            cull_mode: None,
            fog_enabled: false,
            ..default()
        })
    };
    let glow: [[Handle<StandardMaterial>; 4]; 7] = SCHOOLS.map(|s| ramp(s).map(|c| add_mat(&mut mats, &glow_img, c)));
    let spark = SCHOOLS.map(|s| add_mat(&mut mats, &spark_img, ramp(s)[1]));
    let ring = SCHOOLS.map(|s| add_mat(&mut mats, &ring_img, ramp(s)[2]));
    // (the circles spells write are drawn by `crate::magic::seal` now; these stay only as plain glows)
    let sigil = SCHOOLS.map(|s| add_mat(&mut mats, &ring_img, ramp(s)[1] * 0.9));
    let core = SCHOOLS.map(|s| {
        mats.add(StandardMaterial {
            base_color: Color::LinearRgba(ramp(s)[0]),
            emissive: ramp(s)[1] * 2.0,
            unlit: true,
            fog_enabled: false,
            ..default()
        })
    });
    let smoke = mats.add(StandardMaterial {
        base_color: Color::srgba(0.35, 0.33, 0.36, 0.5),
        base_color_texture: Some(smoke_img),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let tele_ring = mats.add(StandardMaterial {
        base_color: Color::LinearRgba(LinearRgba::rgb(2.2, 0.25, 0.12)),
        base_color_texture: Some(tele_ring_img),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        double_sided: true,
        cull_mode: None,
        fog_enabled: false,
        depth_bias: 10.0,
        ..default()
    });
    let tele_fill = mats.add(StandardMaterial {
        base_color: Color::LinearRgba(LinearRgba::rgb(1.4, 0.2, 0.05)),
        base_color_texture: Some(disc_img),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        double_sided: true,
        cull_mode: None,
        fog_enabled: false,
        depth_bias: 11.0,
        ..default()
    });
    let tele_dark = mats.add(StandardMaterial {
        base_color: Color::srgba(0.05, 0.0, 0.0, 0.42),
        base_color_texture: Some(blob_img.clone()),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        depth_bias: 9.0,
        ..default()
    });
    let blob_shadow = mats.add(StandardMaterial {
        base_color: Color::srgba(0.0, 0.0, 0.05, 1.0),
        base_color_texture: Some(blob_img),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        depth_bias: 5.0,
        ..default()
    });
    let marker_ring = mats.add(StandardMaterial {
        base_color: Color::LinearRgba(LinearRgba::rgb(2.5, 0.5, 0.3)),
        base_color_texture: Some(marker_img.clone()),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        double_sided: true,
        cull_mode: None,
        depth_bias: 12.0,
        ..default()
    });
    let quest_mat = mats.add(StandardMaterial {
        base_color: Color::LinearRgba(LinearRgba::rgb(3.0, 2.3, 0.4)),
        emissive: LinearRgba::rgb(4.0, 3.0, 0.5),
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    let sparkle = add_mat(&mut mats, &spark_img, LinearRgba::rgb(3.0, 2.6, 1.2));
    let arrow_mat = mats.add(StandardMaterial { base_color: Color::srgb(0.55, 0.4, 0.25), perceptual_roughness: 0.8, ..default() });
    let mut arrow = crate::world::meshgen::MeshBuf::default();
    arrow.add_solid(&crate::world::meshgen::cyl(0.03, 0.9, 4), Transform::from_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)), LinearRgba::rgb(0.5, 0.35, 0.2));
    arrow.add_solid(&crate::world::meshgen::cone(0.07, 0.18, 4), Transform::from_xyz(0.0, 0.0, -0.5).with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)), LinearRgba::rgb(0.8, 0.8, 0.85));
    arrow.add_solid(&crate::world::meshgen::cuboid(0.18, 0.01, 0.16), Transform::from_xyz(0.0, 0.0, 0.4), LinearRgba::rgb(0.9, 0.2, 0.2));
    commands.insert_resource(VfxAssets {
        quad: meshes.add(Rectangle::new(1.0, 1.0)),
        orb: meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap()),
        shard: meshes.add(Mesh::from(Tetrahedron::default())),
        glow,
        spark,
        sigil,
        ring,
        smoke,
        core,
        tele_ring,
        tele_fill,
        tele_dark,
        blob_shadow,
        blob_mesh: meshes.add(Plane3d::default().mesh().size(1.0, 1.0)),
        marker_ring,
        quest_mat,
        sparkle,
        arrow_mat,
        arrow_mesh: meshes.add(arrow.build()),
    });
    commands.insert_resource(Shake::default());
    commands.insert_resource(HitStop::default());
}

// ---------------------------------------------------------------- components

#[derive(Component)]
pub struct Billboard;

#[derive(Component)]
pub struct Particle {
    pub vel: Vec3,
    pub life: f32,
    pub max: f32,
    pub size0: f32,
    pub size1: f32,
    pub gravity: f32,
    pub drag: f32,
    pub school: usize,
    pub ramp: bool,
    pub stage: usize,
}

#[derive(Component)]
pub struct Emitter {
    pub school: School,
    pub rate: f32,
    pub acc: f32,
    pub size: f32,
    pub life: f32,
    pub speed: f32,
    pub smoke: bool,
}

/// Embers drifting up out of the floor over a wide place (Emberdawn: the great halls of the Aschentiefen).
#[derive(Component)]
pub struct AshDrift {
    pub half: Vec2,
    pub rate: f32,
}

#[derive(Component)]
pub struct Spin(pub f32);

#[derive(Component)]
pub struct Bob {
    pub base: f32,
    pub amp: f32,
    pub speed: f32,
}

/// Generic timed effect: scales from s0→s1, despawns at end.
#[derive(Component)]
pub struct Fx {
    pub life: f32,
    pub max: f32,
    pub s0: f32,
    pub s1: f32,
    pub spin: f32,
    pub ease_out: bool,
}

#[derive(Component)]
pub struct FlashLight {
    pub life: f32,
    pub max: f32,
    pub intensity: f32,
}

/// Telegraph fill that grows to full size over `max` seconds.
#[derive(Component)]
pub struct TeleFill {
    pub life: f32,
    pub max: f32,
    pub radius: f32,
}

#[derive(Resource, Default)]
pub struct Shake {
    pub trauma: f32,
}

impl Shake {
    pub fn add(&mut self, t: f32) {
        self.trauma = (self.trauma + t).min(1.0);
    }
}

#[derive(Resource, Default)]
pub struct HitStop {
    pub t: f32,
}

#[derive(Resource, Default)]
pub struct LightBudget(pub u32);

// ---------------------------------------------------------------- spawners

pub fn particle_budget(q: Quality) -> usize {
    match q {
        Quality::Low => 350,
        Quality::Medium => 700,
        Quality::High => 1400,
    }
}

#[derive(Resource, Default)]
pub struct ParticleCount(pub usize);

/// One mote or spark of a school's light (a mark: see [`crate::magic`]).
#[allow(clippy::too_many_arguments)]
pub fn particle(
    commands: &mut Commands,
    _vfx: &VfxAssets,
    pos: Vec3,
    vel: Vec3,
    school: School,
    life: f32,
    size: f32,
    gravity: f32,
    spark: bool,
) {
    let (sp, mote, ..) = crate::magic::spells::palette(school);
    let m = if spark {
        Mark::new(kind::SPARK, pos).col(sp).size(size * 0.25, size * 0.08)
    } else {
        Mark::new(kind::MOTE, pos).col(mote).size(size * 0.7, size * 0.2)
    };
    let m = m.vel(vel).life(life).grav(-gravity).drag(1.2);
    magic::with(commands, move |fx| fx.spawn(m));
}

pub fn smoke(commands: &mut Commands, _vfx: &VfxAssets, pos: Vec3, vel: Vec3, life: f32, size: f32) {
    let m = Mark::new(kind::PUFF, pos).vel(vel).life(life).size(size * 0.6, size * 2.0).col([0.12, 0.12, 0.15]).alpha(0.4).wind(1.0).drag(0.6);
    magic::with(commands, move |fx| fx.spawn(m));
}

pub fn flash(commands: &mut Commands, pos: Vec3, school: School, intensity: f32, range: f32, budget: &mut LightBudget) {
    if budget.0 >= 6 {
        return;
    }
    budget.0 += 1;
    let c = ramp(school)[1];
    let max = c.red.max(c.green).max(c.blue).max(0.01);
    commands.spawn((
        PointLight {
            color: Color::LinearRgba(LinearRgba::rgb(c.red / max, c.green / max, c.blue / max)),
            intensity,
            range,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(pos),
        FlashLight { life: 0.0, max: 0.45, intensity },
        DespawnOnExit(AppState::Playing),
    ));
}

pub fn fx_quad(commands: &mut Commands, vfx: &VfxAssets, mat: Handle<StandardMaterial>, pos: Vec3, rot: Quat, life: f32, s0: f32, s1: f32, spin: f32, billboard: bool) -> Entity {
    let mut e = commands.spawn((
        Mesh3d(vfx.quad.clone()),
        MeshMaterial3d(mat),
        Transform::from_translation(pos).with_rotation(rot).with_scale(Vec3::splat(s0.max(0.001))),
        Fx { life: 0.0, max: life, s0, s1, spin, ease_out: true },
        NotShadowCaster,
        DespawnOnExit(AppState::Playing),
    ));
    if billboard {
        e.insert(Billboard);
    }
    e.id()
}

fn flat_rot() -> Quat {
    Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)
}

/// A seal on the ground (a spell's circle where it will fall, or under the caster), written over a fifth of its life.
pub fn ground_sigil(commands: &mut Commands, _vfx: &VfxAssets, pos: Vec3, radius: f32, school: School, life: f32) -> Entity {
    let write = (life * 0.6).clamp(0.12, 0.9);
    magic::seal::ground(commands, pos, school, radius, write, life)
}

/// A seal on the ground carried by `parent` (it goes where they go).
pub fn ground_sigil_on(commands: &mut Commands, parent: Entity, radius: f32, school: School, write: f32, life: f32) -> Entity {
    magic::seal::spawn(commands, magic::seal::Seal::new(school, radius, write, life).on_ground(), Transform::from_xyz(0.0, 0.05, 0.0), Some(parent))
}

/// An upright seal before a caster's hands, facing the way the spell will go, written over `life`.
pub fn hand_sigil(commands: &mut Commands, _vfx: &VfxAssets, pos: Vec3, facing: Vec3, school: School, life: f32, size: f32) -> Entity {
    let tf = Transform::from_translation(pos).looking_to(facing, Vec3::Y);
    let write = (life * 0.85).max(0.1);
    magic::seal::spawn(commands, magic::seal::Seal::new(school, size * 0.5, write, life).spin(1.2).fade(0.2), tf, None)
}

/// The seal before the hands, carried by the caster: `local` is where before them (in their own frame).
pub fn hand_sigil_on(commands: &mut Commands, parent: Entity, local: Vec3, school: School, write: f32, life: f32, size: f32) -> Entity {
    let tf = Transform::from_translation(local);
    magic::seal::spawn(commands, magic::seal::Seal::new(school, size * 0.5, write, life).spin(1.2).fade(0.2), tf, Some(parent))
}

/// Leave a spell's mark on the land (scorched or rimed grass and ground), and send a blast's ring through the grass.
pub fn mark_land(commands: &mut Commands, pos: Vec3, radius: f32, school: School, scale: f32) {
    if pos.x > 1200.0 {
        return;
    }
    let at = Vec2::new(pos.x, pos.z);
    commands.queue(move |w: &mut World| {
        let mut fx = w.resource_mut::<crate::paint::LandFx>();
        match school {
            // (scorched for a few breaths only, and smaller than the blast: a fire mage throws one every two seconds,
            // and the land under a fight is not to go black for the rest of it)
            School::Fire => fx.mark(at, radius * 0.8, false, 8.0),
            School::Frost => fx.mark(at, radius * 1.1, true, 16.0 + radius * 2.0),
            _ => {}
        }
        if scale >= 1.0 && radius >= 3.0 {
            fx.shockwave(at, (0.45 + 0.35 * scale).min(1.4));
        }
    });
}

/// Let go of a spell's seals (they flare and fade).
pub fn release_seals(commands: &mut Commands, seals: impl IntoIterator<Item = Entity>) {
    for e in seals {
        magic::seal::release(commands, e);
    }
}

/// A ground effect that has a look of its own, as it strikes.
pub fn ground_look(commands: &mut Commands, look: crate::combat::projectile::GroundLook, c: Vec3, r: f32, scale: f32) {
    use crate::combat::projectile::GroundLook;
    magic::with(commands, move |fx| match look {
        GroundLook::Auto => fx.blast(c, r, School::Physical, scale),
        GroundLook::Volley => fx.volley(c, r),
        GroundLook::Charge => fx.charge_hit(c),
        GroundLook::Leap => fx.leap_land(c, r),
        GroundLook::Flamestrike => {
            fx.fire_pillar(c, 5.0, r * 0.75);
            fx.blast(c, r, School::Fire, scale);
        }
        GroundLook::Meteor => {
            fx.dust_ring(c, r, 1.6);
            fx.blast(c, r * 0.85, School::Fire, 1.1);
        }
        GroundLook::Trap => {
            fx.fire_burst(c + Vec3::Y * 0.2, 0.55);
            fx.blast(c, r * 0.8, School::Fire, 0.9);
            fx.dust_ring(c, r * 0.7, 0.8);
        }
        GroundLook::Sig(ab) => fx.ground_tick(ab, c, r, scale, 1),
    });
}

pub fn impact(commands: &mut Commands, _vfx: &VfxAssets, pos: Vec3, school: School, scale: f32) {
    magic::with(commands, move |fx| fx.burst(pos, school, scale));
}

pub fn aoe_burst(commands: &mut Commands, _vfx: &VfxAssets, center: Vec3, radius: f32, school: School, scale: f32) {
    magic::with(commands, move |fx| fx.blast(center, radius, school, scale));
}

pub fn cone_burst(commands: &mut Commands, _vfx: &VfxAssets, center: Vec3, dir: Vec2, half: f32, radius: f32, school: School) {
    magic::with(commands, move |fx| fx.fan(center, dir, half, radius, school));
}

/// Telegraph decal for an enemy attack. Returns the root entity (despawn when resolved).
pub fn telegraph(commands: &mut Commands, vfx: &VfxAssets, meshes: &mut Assets<Mesh>, center: Vec3, shape: crate::combat::projectile::Shape, radius: f32, duration: f32) -> Entity {
    use crate::combat::projectile::Shape;
    let root = commands
        .spawn((Transform::from_translation(center + Vec3::Y * 0.12), Visibility::default(), DespawnOnExit(AppState::Playing)))
        .id();
    match shape {
        Shape::Circle | Shape::Ring(_) => {
            let under = commands
                .spawn((Mesh3d(vfx.quad.clone()), MeshMaterial3d(vfx.tele_dark.clone()), Transform::from_rotation(flat_rot()).with_scale(Vec3::splat(radius * 2.3)), NotShadowCaster))
                .id();
            commands.entity(root).add_child(under);
            // (the circle of what is coming, written in red from the rim inward over the time there is to get out)
            let ring = commands
                .spawn((
                    magic::seal::Seal::new(School::Fire, radius, duration * 0.95, duration + 0.4).on_ground().colour(Vec3::new(2.2, 0.32, 0.16)).sides(7.0).spin(0.6).fade(0.25),
                    Transform::IDENTITY,
                    Visibility::default(),
                ))
                .id();
            let fill = commands
                .spawn((
                    Mesh3d(vfx.quad.clone()),
                    MeshMaterial3d(vfx.tele_fill.clone()),
                    Transform::from_rotation(flat_rot()).with_scale(Vec3::splat(0.01)),
                    TeleFill { life: 0.0, max: duration, radius },
                    NotShadowCaster,
                ))
                .id();
            commands.entity(root).add_children(&[ring, fill]);
            if let Shape::Ring(inner) = shape {
                // safe zone marker
                let safe = commands
                    .spawn((Mesh3d(vfx.quad.clone()), MeshMaterial3d(vfx.marker_ring.clone()), Transform::from_rotation(flat_rot()).with_scale(Vec3::splat(inner * 2.0)), NotShadowCaster))
                    .id();
                commands.entity(root).add_child(safe);
            }
        }
        Shape::Cone(dir, half) => {
            // fan mesh
            let mut mb = crate::world::meshgen::MeshBuf::default();
            let segs = 16;
            let base = dir.y.atan2(dir.x);
            let col = [1.6, 0.18, 0.05, 1.0];
            for i in 0..segs {
                let a0 = base - half + (i as f32 / segs as f32) * half * 2.0;
                let a1 = base - half + ((i + 1) as f32 / segs as f32) * half * 2.0;
                mb.tri(Vec3::ZERO, Vec3::new(a1.cos() * radius, 0.0, a1.sin() * radius), Vec3::new(a0.cos() * radius, 0.0, a0.sin() * radius), col);
            }
            let mesh = meshes.add(mb.build());
            let fan = commands
                .spawn((Mesh3d(mesh), MeshMaterial3d(vfx.tele_fill.clone()), Transform::IDENTITY, NotShadowCaster))
                .id();
            commands.entity(root).add_child(fan);
        }
    }
    root
}

pub fn attach_projectile_visual(commands: &mut Commands, vfx: &VfxAssets, parent: Entity, school: School, style: ProjStyle) {
    // (seen from behind the caster, ten metres back: a bolt must be big enough to follow across the field)
    let big = match style {
        ProjStyle::Orb => 0.7,
        ProjStyle::Bolt => 0.45,
        _ => 0.0,
    };
    if style == ProjStyle::Arrow {
        let arrow = commands.spawn((Mesh3d(vfx.arrow_mesh.clone()), MeshMaterial3d(vfx.arrow_mat.clone()), Transform::IDENTITY, NotShadowCaster)).id();
        commands.entity(parent).add_child(arrow);
    }
    commands.entity(parent).try_insert(magic::spells::Trail::new(school, style, big));
}

// ---------------------------------------------------------------- systems





fn update_fx(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Fx, &mut Transform)>) {
    let dt = time.delta_secs();
    for (e, mut fx, mut tf) in &mut q {
        fx.life += dt;
        if fx.life >= fx.max {
            commands.entity(e).try_despawn();
            continue;
        }
        let t = fx.life / fx.max;
        let k = if fx.ease_out { 1.0 - (1.0 - t).powi(3) } else { t };
        let s = fx.s0 + (fx.s1 - fx.s0) * k;
        // fade by shrinking alpha via scale on the last 30%
        let fade = if t > 0.7 { 1.0 - (t - 0.7) / 0.3 } else { 1.0 };
        tf.scale = Vec3::splat((s * (0.6 + 0.4 * fade)).max(0.001));
        if fx.spin != 0.0 {
            tf.rotate_local_z(fx.spin * dt);
        }
    }
}

fn update_flash(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut FlashLight, &mut PointLight)>, mut budget: ResMut<LightBudget>) {
    let dt = time.delta_secs();
    let mut n = 0;
    for (e, mut f, mut l) in &mut q {
        f.life += dt;
        if f.life >= f.max {
            commands.entity(e).try_despawn();
            continue;
        }
        n += 1;
        let t = 1.0 - f.life / f.max;
        l.intensity = f.intensity * t * t;
    }
    budget.0 = n;
}

fn update_telegraph_fill(time: Res<Time>, mut q: Query<(&mut TeleFill, &mut Transform)>) {
    for (mut f, mut tf) in &mut q {
        f.life += time.delta_secs();
        let t = (f.life / f.max).clamp(0.0, 1.0);
        tf.scale = Vec3::splat((f.radius * 2.0 * t).max(0.01));
    }
}

fn billboards(cam: Query<&GlobalTransform, (With<Camera3d>, Without<crate::coop::CoopCam>)>, mut q: Query<(&mut Transform, Option<&ChildOf>), With<Billboard>>, parents: Query<&GlobalTransform>) {
    let Ok(cam) = cam.single() else { return };
    let rot = cam.compute_transform().rotation;
    for (mut tf, parent) in &mut q {
        if let Some(p) = parent {
            if let Ok(pg) = parents.get(p.parent()) {
                let prot = pg.compute_transform().rotation;
                tf.rotation = prot.inverse() * rot;
                continue;
            }
        }
        tf.rotation = rot;
    }
}

fn spin_bob(time: Res<Time>, mut q: Query<(&mut Transform, Option<&Spin>, Option<&Bob>)>) {
    let t = time.elapsed_secs();
    for (mut tf, spin, bob) in &mut q {
        if let Some(s) = spin {
            tf.rotate_y(s.0 * time.delta_secs());
        }
        if let Some(b) = bob {
            tf.translation.y = b.base + (t * b.speed).sin() * b.amp;
        }
    }
}

/// The game's own speed (testing: `EMBERDAWN_SLOWMO=0.25` slows everything, to watch spells frame by frame).
pub fn base_speed() -> f32 {
    static S: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *S.get_or_init(|| std::env::var("EMBERDAWN_SLOWMO").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0))
}

fn hit_stop(real: Res<Time<Real>>, mut hs: ResMut<HitStop>, mut virt: ResMut<Time<Virtual>>) {
    if hs.t > 0.0 {
        hs.t -= real.delta_secs();
        virt.set_relative_speed(0.06 * base_speed());
        if hs.t <= 0.0 {
            virt.set_relative_speed(base_speed());
        }
    } else if (virt.relative_speed() - base_speed()).abs() > 1e-4 && base_speed() != 1.0 {
        virt.set_relative_speed(base_speed());
    }
}

pub struct VfxPlugin;

impl Plugin for VfxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ParticleCount>()
            .init_resource::<LightBudget>()
            .add_systems(Startup, setup_vfx)
            .add_systems(
                Update,
                (update_fx, update_flash, update_telegraph_fill, spin_bob, hit_stop)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(PostUpdate, billboards.before(bevy::transform::TransformSystems::Propagate).run_if(in_state(AppState::Playing)));
    }
}
