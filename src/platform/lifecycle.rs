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
        // Before the save is loaded there is nothing to save or credit. The offline modal
        // counts as loaded: a gap that starts while it is open must be paid too.
        let modal_open = *state.get() == AppState::OfflineReport;
        let loaded = modal_open || *state.get() == AppState::Playing;
        match ev {
            AppLifecycle::WillSuspend if loaded => {
                // One frame only: write synchronously.
                game.0.last_seen_unix = now_unix();
                if let Some(ctx) = ctx.as_deref_mut() {
                    save::save(ctx, &mut game, &mut saved);
                }
                *suspended = true;
            }
            AppLifecycle::WillResume if loaded && std::mem::take(&mut *suspended) => {
                // Only after a real suspend: the economy never ticked through this gap, and
                // its 3600 s clamp would lose most of it.
                let now = now_unix();
                let (after, r) = save::apply_offline_at(game.0.clone(), now);
                game.0 = after;
                game.0.last_seen_unix = now;
                clock.last = Instant::now();
                info!("resumed after {:.0}s, earned {}", r.secs, r.earned);
                if r.earned <= 0.0 {
                    continue;
                }
                if modal_open {
                    report.secs += r.secs;
                    report.earned += r.earned;
                } else {
                    *report = r;
                }
                // A quick app switch is credited silently. `set` on the current state
                // re-enters it, which rebuilds an open modal with the new total.
                if r.secs >= save::MODAL_MIN_SECS {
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

    /// Suspend, pretend `away` seconds passed, resume.
    fn suspend_for(app: &mut App, away: u64) {
        app.world_mut().write_message(AppLifecycle::WillSuspend);
        app.update();
        app.world_mut().resource_mut::<Game>().0.last_seen_unix -= away;
        app.world_mut().write_message(AppLifecycle::WillResume);
        app.update();
    }

    #[test]
    fn quick_switch_pays_without_modal() {
        let mut app = app();
        let before = app.world().resource::<Game>().0.cash;
        suspend_for(&mut app, 20);
        assert!(app.world().resource::<Game>().0.cash > before);
        app.update();
        assert_eq!(
            *app.world().resource::<State<AppState>>().get(),
            AppState::Playing
        );
    }

    #[test]
    fn gap_with_modal_open_is_paid_and_added_to_the_report() {
        let mut app = app();
        suspend_for(&mut app, 600);
        app.update();
        assert_eq!(
            *app.world().resource::<State<AppState>>().get(),
            AppState::OfflineReport
        );
        let first = *app.world().resource::<OfflineReport>();
        let cash = app.world().resource::<Game>().0.cash;

        suspend_for(&mut app, 1200);
        let total = *app.world().resource::<OfflineReport>();
        let paid = app.world().resource::<Game>().0.cash - cash;
        assert!((total.secs - 1800.0).abs() < 5.0, "{}", total.secs);
        assert!(paid > first.earned);
        assert!((total.earned - first.earned - paid).abs() < 1.0);
    }
}
