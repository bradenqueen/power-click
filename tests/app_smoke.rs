//! ECS smoke test (PLAN.md §11.3). Owned by A5.
//! Headless App: MinimalPlugins + StatesPlugin + messages + EconomyPlugin (no window).
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use power_tycoon::economy::{EconomyPlugin, Game};
use power_tycoon::messages::{self, BuyRequested, StartCycleRequested};
use power_tycoon::state::{AppState, GameSet};
use std::time::Duration;

const FRAME: Duration = Duration::from_millis(16);

fn build_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .init_state::<AppState>();
    messages::add_messages(&mut app);
    app.configure_sets(
        Update,
        (GameSet::Input, GameSet::Economy, GameSet::Ui, GameSet::Fx).chain(),
    )
    .configure_sets(
        Update,
        (GameSet::Input, GameSet::Economy).run_if(in_state(AppState::Playing)),
    )
    .add_plugins(EconomyPlugin);
    app
}

/// One frame. The economy ticks on a wall clock, so real time must pass as well.
fn frame(app: &mut App) {
    std::thread::sleep(FRAME + Duration::from_millis(4));
    app.update();
}

#[test]
fn manual_cycle_pays_and_buy_adds_unit() {
    let mut app = build_app();
    app.update();
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Playing);
    app.update();
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Playing
    );

    app.world_mut()
        .write_message(StartCycleRequested { tier: 0 });
    // 60 frames of >= 20 ms real time: well past tier 1's 0.6 s cycle.
    for _ in 0..60 {
        frame(&mut app);
    }
    let cash = app.world().resource::<Game>().0.cash;
    assert!(cash > 0.0, "manual cycle did not pay: cash = {cash}");

    app.world_mut().resource_mut::<Game>().0.cash = 1_000.0;
    app.world_mut().write_message(BuyRequested { tier: 0 });
    frame(&mut app);
    frame(&mut app);
    let game = &app.world().resource::<Game>().0;
    assert_eq!(game.tiers[0].owned, 2, "BuyRequested did not add a unit");
    assert!(game.cash < 1_000.0, "buy did not deduct cash");
}
