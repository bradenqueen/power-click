//! EconomyPlugin: Game resource, wall clock tick, request handlers. Owned by A1.
pub mod data;
pub mod format;
pub mod math;
pub mod model;

use bevy::prelude::*;
use model::GameState;

#[derive(Resource, Default, Debug, Clone)]
pub struct Game(pub GameState);

pub struct EconomyPlugin;

impl Plugin for EconomyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Game>();
    }
}
