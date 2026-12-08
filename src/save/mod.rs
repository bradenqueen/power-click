//! SavePlugin. Owned by A2.
pub mod io;

use crate::state::{AppState, SaveSystems};
use bevy::prelude::*;

pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        // Stub until A2: go straight to Playing.
        app.add_systems(
            Startup,
            (|mut next: ResMut<NextState<AppState>>| next.set(AppState::Playing))
                .in_set(SaveSystems::Load),
        );
    }
}
