//! Dev tool: render a grid of glTF models to a PNG.
//! Usage: PREVIEW_LIST=file PREVIEW_OUT=out.png cargo run --example preview
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(Window { resolution: (1600u32, 1000u32).into(), ..default() }), ..default() }))
        .insert_resource(ClearColor(Color::srgb(0.55, 0.7, 0.9)))
        .add_systems(Startup, setup)
        .add_systems(Update, shot)
        .run();
}

fn setup(mut commands: Commands, assets: Res<AssetServer>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let list = std::fs::read_to_string(std::env::var("PREVIEW_LIST").unwrap()).unwrap();
    let items: Vec<&str> = list.lines().filter(|l| !l.trim().is_empty()).collect();
    let cols = (items.len() as f32).sqrt().ceil() as usize;
    let spacing: f32 = std::env::var("PREVIEW_SPACING").ok().and_then(|s| s.parse().ok()).unwrap_or(4.0);
    for (i, path) in items.iter().enumerate() {
        let (x, z) = ((i % cols) as f32 * spacing, (i / cols) as f32 * spacing);
        commands.spawn((WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(path.to_string()))), Transform::from_xyz(x, 0.0, z)));
    }
    let w = cols as f32 * spacing;
    commands.spawn((Mesh3d(meshes.add(Plane3d::default().mesh().size(w + 10.0, w + 10.0))), MeshMaterial3d(mats.add(Color::srgb(0.35, 0.55, 0.3))), Transform::from_xyz(w / 2.0 - spacing / 2.0, 0.0, w / 2.0 - spacing / 2.0)));
    let c = Vec3::new(w / 2.0 - spacing / 2.0, 0.0, w / 2.0 - spacing / 2.0);
    commands.spawn((Camera3d::default(), Transform::from_translation(c + Vec3::new(0.0, w * 0.75, w * 0.85)).looking_at(c, Vec3::Y)));
    commands.spawn((DirectionalLight { illuminance: 9000.0, ..default() }, Transform::from_xyz(3.0, 5.0, 2.0).looking_at(Vec3::ZERO, Vec3::Y)));
    // labels
    let mut text = String::new();
    for (i, p) in items.iter().enumerate() { text.push_str(&format!("{i}: {}\n", p.rsplit('/').next().unwrap())); }
    commands.spawn((Text::new(text), TextFont { font_size: FontSize::Px(11.0), ..default() }, TextColor(Color::BLACK)));
}

fn shot(mut commands: Commands, mut n: Local<u32>) {
    *n += 1;
    if *n == 60 { commands.spawn(Screenshot::primary_window()).observe(save_to_disk(std::env::var("PREVIEW_OUT").unwrap())); }
    if *n == 75 { std::process::exit(0); }
}
