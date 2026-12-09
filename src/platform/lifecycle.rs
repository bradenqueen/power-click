//! Mobile app lifecycle: synchronous save on suspend, offline earnings on resume
//! (MOBILE_PLAN.md §4, R4). Harmless on desktop, where winit sends no suspend.
use std::time::Instant;

use bevy::{prelude::*, window::AppLifecycle};

use crate::economy::{Game, WallClock};
use crate::messages::Saved;
use crate::save::{self, SaveCtx, io::now_unix};
use crate::state::{AppState, OfflineReport};

pub struct LifecyclePlugin;

impl Plugin for LifecyclePlugin {
    fn build(&self, app: &mut App) {
        // Idempotent; lets headless test apps (no WindowPlugin) run this system.
        app.add_message::<AppLifecycle>()
            // PreUpdate runs before the Update-schedule economy tick, so the clock reset
            // lands before the tick measures the suspended gap.
            .add_systems(PreUpdate, handle_lifecycle);
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_lifecycle(
    mut events: MessageReader<AppLifecycle>,
    mut game: ResMut<Game>,
    mut clock: ResMut<WallClock>,
    mut report: ResMut<OfflineReport>,
    state: Res<State<AppState>>,
    mut next: ResMut<NextState<AppState>>,
    mut ctx: Option<ResMut<SaveCtx>>,
    mut saved: MessageWriter<Saved>,
    mut suspended: Local<bool>,
) {
    for ev in events.read() {
        // Before the game is loaded, or while the offline modal is up, there is nothing to
        // save or credit (the load system already paid offline earnings).
        let live = *state.get() == AppState::Playing;
        match ev {
            AppLifecycle::WillSuspend if live => {
                // One frame only: write synchronously.
                game.0.last_seen_unix = now_unix();
                if let Some(ctx) = ctx.as_deref_mut() {
                    save::save(ctx, &mut game, &mut saved);
                }
                *suspended = true;
            }
            AppLifecycle::WillResume if live && std::mem::take(&mut *suspended) => {
                // Only after a real suspend: the economy never ticked through this gap, and
                // its 3600 s clamp would lose most of it.
                let now = now_unix();
                let (after, r) = save::apply_offline_at(game.0.clone(), now);
                game.0 = after;
                game.0.last_seen_unix = now;
                clock.last = Instant::now();
                if r.earned > 0.0 {
                    info!("resumed after {:.0}s, earned {}", r.secs, r.earned);
                    *report = r;
                    next.set(AppState::OfflineReport);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::EconomyPlugin;
    use crate::messages::add_messages;
    use crate::state::GameSet;
    use bevy::state::app::StatesPlugin;
    use std::time::Duration;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<AppState>()
            .init_resource::<OfflineReport>();
        add_messages(&mut app);
        app.configure_sets(Update, GameSet::Economy.run_if(in_state(AppState::Playing)))
            .add_plugins((EconomyPlugin, LifecyclePlugin));
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Playing);
        app.update();
        // One automated tier so time produces money.
        let mut g = app.world_mut().resource_mut::<Game>();
        g.0.tiers[0].owned = 10;
        g.0.tiers[0].automated = true;
        app
    }

    #[test]
    fn suspend_stamps_and_resume_pays_once() {
        let mut app = app();
        app.world_mut().write_message(AppLifecycle::WillSuspend);
        app.update();
        let stamped = app.world().resource::<Game>().0.last_seen_unix;
        assert!(stamped > 0, "suspend stamps last_seen_unix");

        // Pretend we were away 5 h (the tick clamp is 1 h), by unix time and by clock.
        let away = 5 * 3600;
        app.world_mut().resource_mut::<Game>().0.last_seen_unix = stamped - away;
        let long_ago = Instant::now()
            .checked_sub(Duration::from_secs(away))
            .unwrap_or_else(Instant::now);
        app.world_mut().resource_mut::<WallClock>().last = long_ago;
        let before = app.world().resource::<Game>().0.cash;

        app.world_mut().write_message(AppLifecycle::WillResume);
        app.update();

        let paid = app.world().resource::<Game>().0.cash - before;
        let report = *app.world().resource::<OfflineReport>();
        assert!(report.earned > 0.0);
        assert!((report.secs - away as f64).abs() < 5.0, "{}", report.secs);
        // The economy tick that ran this frame did not add the 5 h gap on top.
        assert!(
            (paid - report.earned).abs() <= report.earned * 1e-3 + 1.0,
            "paid {paid} vs earned {}",
            report.earned
        );
        assert!(app.world().resource::<WallClock>().last.elapsed().as_secs() < 2);
        assert_eq!(
            *app.world().resource::<State<AppState>>().get(),
            AppState::OfflineReport
        );
    }

    #[test]
    fn resume_without_suspend_is_ignored() {
        let mut app = app();
        let before = app.world().resource::<Game>().0.last_seen_unix;
        app.world_mut().write_message(AppLifecycle::WillResume);
        app.update();
        assert_eq!(
            *app.world().resource::<State<AppState>>().get(),
            AppState::Playing
        );
        assert_eq!(app.world().resource::<OfflineReport>().earned, 0.0);
        assert_eq!(app.world().resource::<Game>().0.last_seen_unix, before);
    }
}
