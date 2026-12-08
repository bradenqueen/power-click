//! Power Tycoon: an idle energy-utility tycoon.
// Remove once all modules are implemented (CP2).
#![allow(dead_code, unused_variables, unused_imports)]

pub mod dev;
pub mod economy;
pub mod fx;
pub mod messages;
pub mod save;
pub mod sim;
pub mod state;
pub mod ui;

use bevy::{
    prelude::*,
    window::{WindowResizeConstraints, WindowResolution},
    winit::WinitSettings,
};
use state::{AppState, GameSet};

pub const BG_0: Color = Color::srgb(0.027, 0.043, 0.086); // #070B16

pub fn run() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Power Tycoon".into(),
            resolution: WindowResolution::new(1280, 800),
            resize_constraints: WindowResizeConstraints {
                min_width: 1024.0,
                min_height: 640.0,
                ..default()
            },
            ..default()
        }),
        close_when_requested: true,
        ..default()
    }))
    .insert_resource(WinitSettings::game())
    .insert_resource(ClearColor(BG_0));
    build_game(&mut app);
    app.run();
}

/// Everything except windowing/rendering plugins, so tests can reuse it.
pub fn build_game(app: &mut App) {
    app.init_state::<AppState>()
        .init_resource::<state::OfflineReport>();
    messages::add_messages(app);
    app.configure_sets(
        Update,
        (GameSet::Input, GameSet::Economy, GameSet::Ui, GameSet::Fx).chain(),
    )
    .configure_sets(
        Update,
        (GameSet::Input, GameSet::Economy).run_if(in_state(AppState::Playing)),
    )
    .add_plugins((
        economy::EconomyPlugin,
        save::SavePlugin,
        ui::UiPlugin,
        fx::FxPlugin,
        dev::DevPlugin,
    ));
}
