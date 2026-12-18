//! Emberdawn – an offline single-player action RPG for Android tablets (Xbox controller).

pub mod achievements;
pub mod appearance;
pub mod assets;
pub mod audio;
pub mod combat;
pub mod craft;
pub mod crashlog;
pub mod data;
pub mod devtools;
pub mod dungeon;
pub mod gear;
pub mod glut;
pub mod events;
pub mod icons;
pub mod input;
pub mod loot;
pub mod ground;
pub mod models;
pub mod npc;
pub mod pacing;
pub mod paint;
pub mod partner;
pub mod party;
pub mod platform;
pub mod player;
pub mod progression;
pub mod quests;
pub mod quest_tasks;
pub mod quest_sites;
pub mod coop;
pub mod renderpath;
pub mod render_scale;
pub mod save;
pub mod settings;
pub mod states;
pub mod townsfolk;
pub mod touch;
pub mod ui;
pub mod util;
pub mod vfx;
pub mod magic;
pub mod world;

use bevy::asset::AssetMetaCheck;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::log::LogPlugin;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::camera::Hdr;
use bevy::render::view::Msaa;
use bevy::window::{PresentMode, WindowMode};
use settings::{Quality, Settings};

/// Apply quality settings to the 3D camera (bloom/HDR/MSAA).
fn apply_camera_quality(
    mut commands: Commands,
    settings: Res<Settings>,
    cams: Query<(Entity, Has<Bloom>), With<Camera3d>>,
    added: Query<Entity, Added<Camera3d>>,
) {
    if !settings.is_changed() && added.is_empty() {
        return;
    }
    let android = crate::platform::android_like();
    for (e, has_bloom) in &cams {
        let want_bloom = settings.quality == Quality::High;
        let mut ec = commands.entity(e);
        if want_bloom && !has_bloom {
            ec.insert((Hdr, Bloom { intensity: 0.14, ..Bloom::NATURAL }, Tonemapping::None));
        } else if !want_bloom && has_bloom {
            ec.remove::<(Bloom, Hdr)>();
        }
        if android {
            ec.insert(Msaa::Off);
        } else {
            ec.insert(if settings.quality == Quality::Low { Msaa::Off } else { Msaa::Sample4 });
        }
    }
}

#[bevy_main]
pub fn main() {
    crashlog::install();
    crashlog::start_watchdog();
    let android = cfg!(target_os = "android");
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Emberdawn – Die Aschentiefen".into(),
                    // (EMBERDAWN_WINDOW=1300x600 tries out a phone's shape on the desktop)
                    resolution: std::env::var("EMBERDAWN_WINDOW")
                        .ok()
                        .and_then(|v| v.split_once('x').and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?))))
                        .unwrap_or((1280, 800))
                        .into(),
                    mode: if android { WindowMode::BorderlessFullscreen(MonitorSelection::Primary) } else { WindowMode::Windowed },
                    present_mode: PresentMode::AutoVsync,
                    resizable: !android,
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin { meta_check: AssetMetaCheck::Never, ..default() })
            // (EMBERDAWN_LIMITS=storage=4,uniform=16384,...: a mobile GPU's limits tried out on the desktop)
            .set(bevy::render::RenderPlugin {
                render_creation: bevy::render::settings::RenderCreation::Automatic(Box::new(bevy::render::settings::WgpuSettings {
                    constrained_limits: renderpath::test_limits(),
                    disabled_features: renderpath::disabled_features(),
                    ..default()
                })),
                ..default()
            })

            .set(LogPlugin {
                filter: "wgpu=error,naga=warn,bevy_render=info,bevy_gltf=warn,emberdawn=info".into(),
                // (errors are also caught to be shown on the screen, for a device without a console)
                custom_layer: crashlog::layer,
                ..default()
            }),
    );
    // (EMBERDAWN_GPU_PREPROCESS=none: draw lists built on the CPU, as Bevy does on GPUs it does not trust to build them,
    // such as Mali with older drivers: to try that path out on the desktop)
    renderpath::apply(&mut app, settings::Settings::load().render_path);
    renderpath::load_camera_fix();
    renderpath::add_diagnosis(&mut app);
    app.insert_resource(ClearColor(Color::srgb(0.72, 0.86, 1.0)))
    .insert_resource(GlobalAmbientLight { color: Color::srgb(0.78, 0.86, 1.0), brightness: 520.0, ..default() })
    .insert_resource(util::Rng::default())
    .add_plugins((
        platform::PlatformPlugin,
        pacing::PacingPlugin,
        settings::SettingsPlugin,
        input::InputPlugin,
        touch::TouchPlugin,
        states::StatesPlugin,
        assets::AssetsPlugin,
        world::WorldPlugin,
        paint::PaintPlugin,
        render_scale::RenderScalePlugin,
        models::ModelsPlugin,
        vfx::VfxPlugin,
        magic::MagicPlugin,
    ))
    .add_plugins((
        combat::CombatPlugin,
        player::PlayerPlugin,
        (loot::LootPlugin, ground::GroundPlugin),
        quests::QuestsPlugin,
        npc::NpcPlugin,
        progression::ProgressionPlugin,
        audio::AudioPlugin,
        ui::UiPlugin,
        devtools::DevPlugin,
        achievements::AchievementsPlugin,
        party::PartyPlugin,
        dungeon::DungeonPlugin,
        craft::CraftPlugin,
        townsfolk::TownsfolkPlugin,
        combat::classes::ClassesPlugin,
    ))
    .add_plugins((quest_tasks::QuestTasksPlugin, quest_sites::QuestSitesPlugin, coop::CoopPlugin, partner::PartnerPlugin, glut::GlutPlugin, events::EventsPlugin))
    .add_systems(Update, (apply_camera_quality, crashlog::notice_toast.run_if(in_state(states::AppState::Playing))));
    app.add_systems(Last, crashlog::track_run);
    app.add_systems(Update, (crashlog::show_live, crashlog::path_fallback));
    // (a failing system or command, or something the graphics card cannot do, is written down and the game runs on,
    // rather than closing)
    app.set_error_handler(crashlog::report_error);
    app.insert_resource(crashlog::render_error_handler());
    app.run();
}
