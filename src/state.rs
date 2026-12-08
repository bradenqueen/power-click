//! App states and system sets (frozen contract, owned by LEAD).
use bevy::prelude::*;

#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Loading,
    OfflineReport,
    Playing,
}

/// `Update` sets, chained Input -> Economy -> Ui -> Fx.
/// Input and Economy only run in `AppState::Playing`; Ui and Fx always run.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameSet {
    Input,
    Economy,
    Ui,
    Fx,
}

/// `Startup` set: A2 puts its load system in it; UI/FX spawn `.after(SaveSystems::Load)`.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum SaveSystems {
    Load,
}

/// Inserted by the save plugin at load, read by the UI offline modal.
#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct OfflineReport {
    pub secs: f64,
    pub earned: f64,
}
