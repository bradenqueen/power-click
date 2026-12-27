//! App lifecycle: synchronous save on suspend, offline earnings after any long gap between
//! frames (MOBILE_PLAN.md §4, R4).
//!
//! Resuming is detected from the wall clock, not from `AppLifecycle`. In Bevy 0.20 the winit
//! runner only ever sends `Suspended` and `Running` (never `WillSuspend` / `WillResume`), and
//! sends nothing at all if a suspend isn't processed before the resume. `Instant` can't be used
//! either: it stops while a phone or laptop sleeps. This also covers a sleeping desktop.
use std::time::Instant;

use bevy::{prelude::*, window::AppLifecycle};

use crate::economy::{Game, WallClock};
use crate::messages::Saved;
use crate::save::{self, SaveCtx, io::now_unix};
use crate::state::{AppState, OfflineReport};

/// A gap between frames of at least this long (s) is paid as offline time. Shorter ones are
/// left to the economy tick.
pub const GAP_SECS: u64 = 10;

/// Unix time of the latest frame (0 before the first one).
#[derive(Resource, Default, Debug)]
pub struct LastFrame(pub u64);

pub struct LifecyclePlugin;

impl Plugin for LifecyclePlugin {
    fn build(&self, app: &mut App) {
        // Idempotent; lets headless test apps (no WindowPlugin) run this system.
        app.add_message::<AppLifecycle>()
            .init_resource::<LastFrame>()
            // PreUpdate runs before the Update-schedule economy tick, so the clock reset
            // lands before the tick measures the gap.
            .add_systems(PreUpdate, handle_lifecycle);
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_lifecycle(
    mut events: MessageReader<AppLifecycle>,
    mut last_frame: ResMut<LastFrame>,
    mut game: ResMut<Game>,
    mut clock: ResMut<WallClock>,
    mut report: ResMut<OfflineReport>,
    state: Res<State<AppState>>,
    mut next: ResMut<NextState<AppState>>,
    mut ctx: Option<ResMut<SaveCtx>>,
    mut saved: MessageWriter<Saved>,
) {
    let now = now_unix();
    let prev = std::mem::replace(&mut last_frame.0, now);
    let suspending = events
        .read()
        .filter(|e| matches!(e, AppLifecycle::WillSuspend | AppLifecycle::Suspended))
        .count()
        > 0;
    // Before the save is loaded there is nothing to save or credit. The offline modal counts
    // as loaded: a gap that starts while it is open must be paid too.
    let modal_open = *state.get() == AppState::OfflineReport;
    if !modal_open && *state.get() != AppState::Playing {
        return;
    }

    if prev != 0 && now.saturating_sub(prev) >= GAP_SECS {
        // Everything up to the previous frame was already ticked, so pay from there.
        game.0.last_seen_unix = prev;
        let (after, r) = save::apply_offline_at(game.0.clone(), now);
        game.0 = after;
        game.0.last_seen_unix = now;
        // The tick must not pay the same gap again.
        clock.last = Instant::now();
        info!("resumed after {:.0}s, earned {}", r.secs, r.earned);
        if r.earned > 0.0 {
            if modal_open {
                report.secs += r.secs;
                report.earned += r.earned;
            } else {
                *report = r;
            }
            // A quick app switch is credited silently. `set` on the current state re-enters
            // it, which rebuilds an open modal with the new total.
            if r.secs >= save::MODAL_MIN_SECS {
                next.set(AppState::OfflineReport);
            }
        }
    }

    if suspending {
        // This may be the last frame before the OS kills the app: write synchronously.
        info!("suspending, saving");
        game.0.last_seen_unix = now;
        if let Some(ctx) = ctx.as_deref_mut() {
            save::save(ctx, &mut game, &mut saved);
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

    /// Pretend the app was frozen for `away` seconds, by unix time and by clock, the way a real
    /// suspend looks: `Suspended`, no frames, then `Running`.
    fn suspend_for(app: &mut App, away: u64) {
        app.world_mut().write_message(AppLifecycle::Suspended);
        app.update();
        app.world_mut().resource_mut::<LastFrame>().0 -= away;
        app.world_mut().resource_mut::<Game>().0.last_seen_unix -= away;
        app.world_mut().resource_mut::<WallClock>().last = Instant::now()
            .checked_sub(Duration::from_secs(away))
            .unwrap_or_else(Instant::now);
        app.world_mut().write_message(AppLifecycle::Running);
        app.update();
    }

    fn state(app: &App) -> AppState {
        *app.world().resource::<State<AppState>>().get()
    }

    #[test]
    fn suspend_stamps_and_resume_pays_once() {
        let mut app = app();
        app.world_mut().write_message(AppLifecycle::Suspended);
        app.update();
        let stamped = app.world().resource::<Game>().0.last_seen_unix;
        assert!(stamped > 0, "suspend stamps last_seen_unix");

        let away = 5 * 3600; // the economy tick alone would clamp this to 1 h
        let before = app.world().resource::<Game>().0.cash;
        suspend_for(&mut app, away);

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
        assert_eq!(state(&app), AppState::OfflineReport);
    }

    #[test]
    fn gap_without_any_lifecycle_message_is_paid() {
        let mut app = app();
        app.update();
        app.world_mut().resource_mut::<LastFrame>().0 -= 3 * 3600;
        app.update();
        let r = *app.world().resource::<OfflineReport>();
        assert!(r.earned > 0.0 && (r.secs - 10800.0).abs() < 5.0);
        assert_eq!(state(&app), AppState::OfflineReport);
    }

    #[test]
    fn running_without_a_gap_is_ignored() {
        let mut app = app();
        let before = app.world().resource::<Game>().0.last_seen_unix;
        app.world_mut().write_message(AppLifecycle::Running);
        app.update();
        assert_eq!(state(&app), AppState::Playing);
        assert_eq!(app.world().resource::<OfflineReport>().earned, 0.0);
        assert_eq!(app.world().resource::<Game>().0.last_seen_unix, before);
    }

    #[test]
    fn quick_switch_pays_without_modal() {
        let mut app = app();
        let before = app.world().resource::<Game>().0.cash;
        suspend_for(&mut app, 20);
        assert!(app.world().resource::<Game>().0.cash > before);
        app.update();
        assert_eq!(state(&app), AppState::Playing);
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
