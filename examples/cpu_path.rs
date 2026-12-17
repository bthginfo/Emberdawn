//! A bare scene drawn with the draw lists built on the CPU (as on Mali with older drivers): does Bevy draw opaque
//! things on that path at all? EMBERWAKE_GPU_PREPROCESS=none to force it; EMBERWAKE_SHOT=path to save a picture.
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    emberwake::renderpath::apply(&mut app, 1);
    app.add_systems(Startup, setup).add_systems(Update, shoot).run();
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    commands.spawn((Mesh3d(meshes.add(Circle::new(4.0))), MeshMaterial3d(mats.add(Color::WHITE)), Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))));
    commands.spawn((Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))), MeshMaterial3d(mats.add(Color::srgb_u8(200, 40, 40))), Transform::from_xyz(-1.0, 0.5, 0.0)));
    commands.spawn((Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))), MeshMaterial3d(mats.add(StandardMaterial { base_color: Color::srgba(0.1, 0.2, 1.0, 0.6), alpha_mode: AlphaMode::Blend, ..default() })), Transform::from_xyz(1.0, 0.5, 0.0)));
    commands.spawn((PointLight { shadow_maps_enabled: true, ..default() }, Transform::from_xyz(4.0, 8.0, 4.0)));
    commands.spawn((Camera3d::default(), Transform::from_xyz(-2.5, 4.5, 9.0).looking_at(Vec3::ZERO, Vec3::Y)));
}

fn shoot(mut commands: Commands, mut n: Local<u32>, mut exit: MessageWriter<AppExit>) {
    *n += 1;
    if *n == 90 {
        if let Ok(p) = std::env::var("EMBERWAKE_SHOT") {
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(p));
        }
    }
    if *n == 120 {
        exit.write(AppExit::Success);
    }
}
