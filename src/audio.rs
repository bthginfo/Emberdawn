//! Sound effects (distance-attenuated), zone music with crossfades, ambient loops.

use crate::combat::{Player, Unit};
use crate::data::Rank;
use crate::settings::Settings;
use crate::states::AppState;
use crate::world::layout::{ZoneId, HUBS};
use crate::world::CurrentZone;
use bevy::audio::{AudioSink, AudioSinkPlayback, PlaybackMode, Volume};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::window::AppLifecycle;

#[derive(Message, Clone, Copy)]
pub struct Sfx {
    pub id: &'static str,
    pub pos: Option<Vec3>,
    pub volume: f32,
}

impl Sfx {
    pub fn ui(id: &'static str) -> Self {
        Self { id, pos: None, volume: 1.0 }
    }
    pub fn at(id: &'static str, pos: Vec3) -> Self {
        Self { id, pos: Some(pos), volume: 1.0 }
    }
}

#[derive(Resource, Default)]
pub struct SoundBank {
    pub sfx: HashMap<&'static str, Handle<AudioSource>>,
    pub music: HashMap<&'static str, Handle<AudioSource>>,
    pub ambient: HashMap<&'static str, Handle<AudioSource>>,
}

const SFX_IDS: &[&str] = &[
    "ui_move", "ui_confirm", "ui_back", "ui_open", "ui_close", "ui_error", "ui_tab", "quest_accept", "quest_progress", "quest_complete", "level_up", "loot_coin",
    "loot_item", "loot_rare", "equip", "discover", "talent", "swing_1", "swing_2", "hit_1", "hit_2", "hit_metal", "crit", "block", "crossbow", "arrow_hit", "cast_fire",
    "cast_frost", "cast_arcane", "cast_nature", "cast_holy", "cast_shadow", "launch_fire", "launch_frost", "launch_arcane", "launch_nature", "launch_shadow",
    "impact_fire", "impact_frost", "impact_arcane", "impact_nature", "impact_shadow", "impact_holy", "explosion", "frost_nova", "blink", "heal", "shield", "buff",
    "lightning", "whirlwind", "leap", "step_1", "step_2", "step_3", "jump", "land", "dodge", "aggro_beast", "aggro_humanoid", "death_beast", "death_humanoid",
    "death_skeleton", "slime", "spider", "boss_roar", "hurt_player", "potion", "mount", "hearth", "death", "resurrect", "telegraph", "interrupt", "gather",
    "chest_open", "buy", "sell", "portal",
];

const MUSIC_IDS: &[&str] = &["title", "meadow", "forest", "ashen", "frost", "town", "crypt", "boss", "finale", "sky", "primal", "spore", "crystal", "astral", "raid", "tide", "titan", "dusk"];
const AMBIENT_IDS: &[&str] = &["amb_meadow", "amb_forest", "amb_ashen", "amb_frost", "amb_crypt", "amb_town", "amb_sky", "amb_primal", "amb_spore", "amb_crystal", "amb_astral", "amb_tide"];

fn load_sounds(mut bank: ResMut<SoundBank>, server: Res<AssetServer>) {
    for id in SFX_IDS {
        bank.sfx.insert(id, server.load(format!("audio/sfx/{id}.ogg")));
    }
    for id in MUSIC_IDS {
        bank.music.insert(id, server.load(format!("audio/music/{id}.ogg")));
    }
    for id in AMBIENT_IDS {
        bank.ambient.insert(id, server.load(format!("audio/ambient/{id}.ogg")));
    }
}

/// Limit identical sounds per frame and globally to keep the mix clean.
#[derive(Resource, Default)]
struct SfxThrottle {
    recent: HashMap<&'static str, f32>,
}

fn play_sfx(
    mut commands: Commands,
    mut msgs: MessageReader<Sfx>,
    bank: Res<SoundBank>,
    settings: Res<Settings>,
    cam: Query<&GlobalTransform, (With<Camera3d>, Without<crate::coop::CoopCam>)>,
    player: Query<&GlobalTransform, With<Player>>,
    time: Res<Time<Real>>,
    mut throttle: Local<SfxThrottle>,
) {
    let now = time.elapsed_secs();
    let listener = player.single().map(|t| t.translation()).or_else(|_| cam.single().map(|t| t.translation())).ok();
    let mut played = 0;
    for m in msgs.read() {
        if played > 8 {
            break;
        }
        let Some(h) = bank.sfx.get(m.id) else { continue };
        if let Some(last) = throttle.recent.get(m.id) {
            if now - last < 0.05 {
                continue;
            }
        }
        let mut vol = settings.sfx_volume * m.volume;
        if let (Some(p), Some(l)) = (m.pos, listener) {
            let d = p.distance(l);
            if d > 60.0 {
                continue;
            }
            vol *= (1.0 - d / 60.0).powf(1.4).max(0.0);
        }
        if vol < 0.01 {
            continue;
        }
        throttle.recent.insert(m.id, now);
        played += 1;
        let speed = if m.id.starts_with("step") || m.id.starts_with("hit") || m.id.starts_with("swing") {
            0.92 + ((now * 997.0) % 0.16)
        } else {
            1.0
        };
        commands.spawn((
            AudioPlayer::new(h.clone()),
            PlaybackSettings { mode: PlaybackMode::Despawn, volume: Volume::Linear(vol), speed, ..default() },
        ));
    }
}

#[derive(Component)]
pub struct MusicTrack {
    pub id: &'static str,
    pub fade: f32,
    pub target: f32,
    pub ambient: bool,
}

#[derive(Resource, Default)]
pub struct MusicState {
    pub current: Option<&'static str>,
    pub ambient: Option<&'static str>,
    pub forced: Option<&'static str>,
}

fn start_track(commands: &mut Commands, bank: &SoundBank, id: &'static str, ambient: bool) {
    let h = if ambient { bank.ambient.get(id) } else { bank.music.get(id) };
    if let Some(h) = h {
        commands.spawn((
            AudioPlayer::new(h.clone()),
            PlaybackSettings { mode: PlaybackMode::Loop, volume: Volume::Linear(0.0), ..default() },
            MusicTrack { id, fade: 0.0, target: 1.0, ambient },
        ));
    }
}

/// Choose music by situation: title / boss fight / town / zone.
#[allow(clippy::too_many_arguments)]
fn music_director(
    mut commands: Commands,
    bank: Res<SoundBank>,
    mut state: ResMut<MusicState>,
    app_state: Res<State<AppState>>,
    zone: Option<Res<CurrentZone>>,
    player: Query<(&Transform, &Unit), With<Player>>,
    bosses: Query<&Unit, (With<crate::combat::ai::Enemy>, Without<Player>)>,
    mut tracks: Query<&mut MusicTrack>,
) {
    let want: Option<&'static str>;
    let mut amb: Option<&'static str> = None;
    match app_state.get() {
        AppState::Boot => return,
        AppState::Title | AppState::CharCreate | AppState::Loading => want = Some("title"),
        AppState::Playing => {
            let z = zone.map(|z| z.0).unwrap_or(ZoneId::Meadow);
            let boss_fight = bosses.iter().any(|u| matches!(u.rank, Rank::Boss) && !u.dead && u.in_combat());
            let in_town = player
                .single()
                .map(|(t, _)| HUBS.iter().any(|h| Vec2::new(t.translation.x, t.translation.z).distance(h.pos) < h.radius + 8.0))
                .unwrap_or(false);
            want = Some(if let Some(f) = state.forced {
                f
            } else if boss_fight {
                "boss"
            } else if in_town {
                "town"
            } else {
                match z {
                    ZoneId::Meadow => "meadow",
                    ZoneId::Forest => "forest",
                    ZoneId::Ashen => "ashen",
                    ZoneId::Frost => "frost",
                    ZoneId::Lake => "forest",
                    ZoneId::Crypt => "crypt",
                    ZoneId::Coast => "meadow",
                    ZoneId::Moor => "crypt",
                    ZoneId::Steppe => "meadow",
                    ZoneId::Jungle => "forest",
                    ZoneId::Desert | ZoneId::Dragon => "ashen",
                    ZoneId::Sky => "sky",
                    ZoneId::Primal => "primal",
                    ZoneId::Spore => "spore",
                    ZoneId::Crystal => "crystal",
                    ZoneId::Astral => "astral",
                    ZoneId::Tide => "tide",
                    ZoneId::Titan => "titan",
                    ZoneId::Dusk => "dusk",
                }
            });
            amb = Some(if in_town {
                "amb_town"
            } else {
                match z {
                    ZoneId::Meadow | ZoneId::Lake => "amb_meadow",
                    ZoneId::Forest => "amb_forest",
                    ZoneId::Ashen => "amb_ashen",
                    ZoneId::Frost => "amb_frost",
                    ZoneId::Crypt => "amb_crypt",
                    ZoneId::Coast => "amb_meadow",
                    ZoneId::Moor => "amb_forest",
                    ZoneId::Steppe => "amb_meadow",
                    ZoneId::Jungle => "amb_forest",
                    ZoneId::Desert | ZoneId::Dragon => "amb_ashen",
                    ZoneId::Sky => "amb_sky",
                    ZoneId::Primal => "amb_primal",
                    ZoneId::Spore => "amb_spore",
                    ZoneId::Crystal => "amb_crystal",
                    ZoneId::Astral => "amb_astral",
                    ZoneId::Tide => "amb_tide",
                    ZoneId::Titan => "amb_frost",
                    ZoneId::Dusk => "amb_forest",
                }
            });
        }
    }
    if want != state.current {
        for mut t in &mut tracks {
            if !t.ambient {
                t.target = 0.0;
            }
        }
        if let Some(w) = want {
            start_track(&mut commands, &bank, w, false);
        }
        state.current = want;
    }
    if amb != state.ambient {
        for mut t in &mut tracks {
            if t.ambient {
                t.target = 0.0;
            }
        }
        if let Some(a) = amb {
            start_track(&mut commands, &bank, a, true);
        }
        state.ambient = amb;
    }
}

fn fade_tracks(
    mut commands: Commands,
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    mut q: Query<(Entity, &mut MusicTrack, Option<&mut AudioSink>)>,
) {
    let dt = time.delta_secs();
    for (e, mut t, sink) in &mut q {
        let speed = if t.target > t.fade { 0.5 } else { 0.8 };
        if t.fade < t.target {
            t.fade = (t.fade + dt * speed).min(t.target);
        } else {
            t.fade = (t.fade - dt * speed).max(t.target);
        }
        let base = if t.ambient { settings.sfx_volume * 0.55 } else { settings.music_volume * 0.8 };
        if let Some(mut s) = sink {
            s.set_volume(Volume::Linear(t.fade * base));
        }
        if t.target <= 0.0 && t.fade <= 0.0 {
            commands.entity(e).try_despawn();
        }
    }
}

/// Footsteps for the player while running on the ground.
fn footsteps(
    time: Res<Time>,
    player: Query<(&Transform, &crate::player::Mover, &Unit), With<Player>>,
    mut acc: Local<f32>,
    mut idx: Local<usize>,
    mut sfx: MessageWriter<Sfx>,
) {
    let Ok((tf, mv, u)) = player.single() else { return };
    if u.dead || !mv.moving || !mv.grounded || mv.dodge_t > 0.0 {
        *acc = 0.0;
        return;
    }
    *acc += time.delta_secs() * if mv.mounted { 3.6 } else { 3.1 };
    if *acc >= 1.0 {
        *acc = 0.0;
        *idx = (*idx + 1) % 3;
        let mut s = Sfx::at(["step_1", "step_2", "step_3"][*idx], tf.translation);
        s.volume = 0.6;
        sfx.write(s);
    }
}

/// Pause everything when Android suspends the app.
fn lifecycle(mut ev: MessageReader<AppLifecycle>, mut sinks: Query<&mut AudioSink>) {
    for e in ev.read() {
        match e {
            AppLifecycle::Suspended | AppLifecycle::WillSuspend => {
                for s in &mut sinks {
                    s.pause();
                }
            }
            AppLifecycle::Running | AppLifecycle::WillResume => {
                for s in &mut sinks {
                    s.play();
                }
            }
            _ => {}
        }
    }
}

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Sfx>()
            .init_resource::<SoundBank>()
            .init_resource::<MusicState>()
            .add_systems(Startup, load_sounds)
            .add_systems(Update, (play_sfx, music_director, fade_tracks, lifecycle))
            .add_systems(Update, footsteps.run_if(in_state(AppState::Playing).and_then(crate::states::sim_running)));
    }
}
