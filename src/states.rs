//! App flow: Boot → Title → (CharCreate) → Loading → Playing.

use bevy::prelude::*;

#[derive(States, Default, Clone, Copy, Eq, PartialEq, Hash, Debug)]
pub enum AppState {
    #[default]
    Boot,
    Title,
    CharCreate,
    Loading,
    Playing,
}

/// What has input focus while playing. World simulation only runs in `World`/`Dead`.
#[derive(SubStates, Default, Clone, Copy, Eq, PartialEq, Hash, Debug)]
#[source(AppState = AppState::Playing)]
pub enum PlayState {
    #[default]
    World,
    Menu,
    Dialogue,
    Vendor,
    Map,
    Dead,
    Travel,
    Victory,
    /// choosing a way of mastery (at the guild's master)
    Specs,
}

/// Run condition: world simulation is active.
pub fn sim_running(state: Option<Res<State<PlayState>>>) -> bool {
    matches!(state.map(|s| *s.get()), Some(PlayState::World) | Some(PlayState::Dead))
}

pub fn in_world(state: Option<Res<State<PlayState>>>) -> bool {
    matches!(state.map(|s| *s.get()), Some(PlayState::World))
}

/// Pause virtual time whenever a full-screen panel is open (single-player courtesy).
fn pause_time(state: Res<State<PlayState>>, mut time: ResMut<Time<Virtual>>) {
    let run = matches!(state.get(), PlayState::World | PlayState::Dead | PlayState::Travel | PlayState::Victory);
    if run && time.is_paused() {
        time.unpause();
    } else if !run && !time.is_paused() {
        time.pause();
    }
}

fn unpause_on_exit(mut time: ResMut<Time<Virtual>>) {
    time.unpause();
}

pub struct StatesPlugin;

impl Plugin for StatesPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .add_sub_state::<PlayState>()
            .add_systems(Update, pause_time.run_if(in_state(AppState::Playing)))
            .add_systems(OnExit(AppState::Playing), unpause_on_exit);
    }
}
