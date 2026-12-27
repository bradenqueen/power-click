//! SavePlugin. Owned by A2. PLAN.md §4.2 (state flow) and §4.6 (persistence).
pub mod io;

use crate::economy::{Game, data::AUTOSAVE_SECS, math, model::GameState};
use crate::messages::Saved;
use crate::state::{AppState, OfflineReport, SaveSystems};
use bevy::prelude::*;
use bevy::window::{ExitSystems, WindowCloseRequested, WindowFocused};
use io::LoadResult;
use std::path::PathBuf;
use std::time::Instant;

/// Shorter absences are paid without the "Welcome back" modal (s).
pub const MODAL_MIN_SECS: f64 = 60.0;

pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        // Idempotent; lets headless test apps (no WindowPlugin) run these systems.
        app.add_message::<WindowFocused>()
            .add_message::<WindowCloseRequested>();
        app.insert_resource(SaveCtx {
            dir: None,
            loaded: false,
            last_save: Instant::now(),
        })
        .add_systems(Startup, load_game.in_set(SaveSystems::Load))
        .add_systems(
            Update,
            (
                autosave.run_if(in_state(AppState::Playing)),
                save_on_focus_lost,
            ),
        )
        .add_systems(OnExit(AppState::OfflineReport), save_now)
        .add_systems(
            Last,
            (
                save_on_close.before(ExitSystems),
                save_on_exit.after(ExitSystems),
            ),
        );
    }
}

#[derive(Resource, Debug)]
pub struct SaveCtx {
    /// `None`: no usable save location, play without saving.
    dir: Option<PathBuf>,
    /// Set once the load system has inserted the real game state.
    loaded: bool,
    /// Real-time instant of the last successful (or attempted) save.
    last_save: Instant,
}

fn load_game(
    mut commands: Commands,
    mut ctx: ResMut<SaveCtx>,
    mut next: ResMut<NextState<AppState>>,
) {
    let mut dir = io::save_dir();
    let state = match &dir {
        None => {
            warn!("no save directory available (set PT_SAVE_DIR); playing without saving");
            GameState::default()
        }
        Some(d) => match io::load_from(d) {
            LoadResult::Fresh => {
                info!("no save in {}; starting a new game", d.display());
                GameState::default()
            }
            LoadResult::Loaded(s) => {
                info!("loaded save from {}", io::save_path(d).display());
                s
            }
            LoadResult::Quarantined(q) => {
                warn!(
                    "save was unusable; moved to {}; starting a new game",
                    q.display()
                );
                GameState::default()
            }
            LoadResult::Unavailable(why) => {
                warn!("{why}; playing without saving");
                dir = None;
                GameState::default()
            }
        },
    };
    let (state, report) = apply_offline_at(state, io::now_unix());
    if report.secs > 0.0 {
        info!("offline for {:.0}s, earned {}", report.secs, report.earned);
    }
    next.set(if report.earned > 0.0 && report.secs >= MODAL_MIN_SECS {
        AppState::OfflineReport
    } else {
        AppState::Playing
    });
    commands.insert_resource(Game(state));
    commands.insert_resource(report);
    ctx.dir = dir;
    ctx.loaded = true;
    ctx.last_save = Instant::now();
}

/// Credit offline earnings for the time since `last_seen_unix`.
/// A fresh game (`last_seen_unix == 0`) or a clock that went backwards gives 0 seconds.
pub fn apply_offline_at(mut state: GameState, now_unix: u64) -> (GameState, OfflineReport) {
    let secs = if state.last_seen_unix == 0 {
        0
    } else {
        now_unix.saturating_sub(state.last_seen_unix)
    } as f64;
    let earned = if secs > 0.0 {
        math::apply_offline(&mut state, secs)
    } else {
        0.0
    };
    let earned = if earned.is_finite() && earned > 0.0 {
        earned
    } else {
        0.0
    };
    (state, OfflineReport { secs, earned })
}

/// Stamp `last_seen_unix`, write the save and announce it. No-op before load or without a dir.
pub fn save(ctx: &mut SaveCtx, game: &mut Game, saved: &mut MessageWriter<Saved>) {
    if !ctx.loaded {
        return;
    }
    ctx.last_save = Instant::now();
    let Some(dir) = &ctx.dir else {
        return;
    };
    game.0.last_seen_unix = io::now_unix();
    match io::write_atomic_in(dir, &game.0) {
        Ok(()) => {
            saved.write(Saved);
        }
        Err(e) => warn!("saving to {} failed: {e}", dir.display()),
    }
}

fn save_now(mut ctx: ResMut<SaveCtx>, mut game: ResMut<Game>, mut saved: MessageWriter<Saved>) {
    save(&mut ctx, &mut game, &mut saved);
}

fn autosave(mut ctx: ResMut<SaveCtx>, mut game: ResMut<Game>, mut saved: MessageWriter<Saved>) {
    if ctx.last_save.elapsed().as_secs_f64() >= AUTOSAVE_SECS {
        save(&mut ctx, &mut game, &mut saved);
    }
}

fn save_on_focus_lost(
    mut focus: MessageReader<WindowFocused>,
    mut ctx: ResMut<SaveCtx>,
    mut game: ResMut<Game>,
    mut saved: MessageWriter<Saved>,
) {
    // Drain every message (no short-circuit) so none linger to the next frame.
    if focus.read().filter(|f| !f.focused).count() > 0 {
        save(&mut ctx, &mut game, &mut saved);
    }
}

fn save_on_close(
    mut close: MessageReader<WindowCloseRequested>,
    mut ctx: ResMut<SaveCtx>,
    mut game: ResMut<Game>,
    mut saved: MessageWriter<Saved>,
) {
    if close.read().count() > 0 {
        save(&mut ctx, &mut game, &mut saved);
    }
}

fn save_on_exit(
    mut exit: MessageReader<AppExit>,
    mut ctx: ResMut<SaveCtx>,
    mut game: ResMut<Game>,
    mut saved: MessageWriter<Saved>,
) {
    if exit.read().count() > 0 {
        save(&mut ctx, &mut game, &mut saved);
    }
}

impl SaveCtx {
    /// Only swap the live grid after the confirmed restart is safely on disk.
    pub(crate) fn restart_grid(&mut self, game: &mut Game) -> bool {
        let Some(dir) = self.dir.as_ref().filter(|_| self.loaded) else {
            return false;
        };
        let Some(mut fresh) = crate::economy::prestige::restart(&game.0) else {
            return false;
        };
        fresh.last_seen_unix = io::now_unix();
        if let Err(e) = io::write_atomic_in(dir, &fresh) {
            warn!("Could not save new grid: {e}");
            return false;
        }
        game.0 = fresh;
        self.last_save = Instant::now();
        true
    }
}

#[cfg(test)]
mod restart_tests {
    use super::*;
    #[test]
    fn unavailable_save_cannot_reset_the_live_grid() {
        let mut game = Game::default();
        game.0.lifetime_earned = 1e15;
        game.0.cash = 300.;
        let before = game.0.clone();
        let mut ctx = SaveCtx {
            dir: None,
            loaded: true,
            last_save: Instant::now(),
        };
        assert!(!ctx.restart_grid(&mut game));
        assert_eq!(game.0, before);
    }
}
