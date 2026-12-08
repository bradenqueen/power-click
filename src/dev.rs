//! Dev hooks. Owned by A2. PLAN.md §4.7.
//!
//! Env hooks (all builds):
//! - `PT_SCREENSHOT=path PT_EXIT_AFTER=secs`: screenshot at `secs - 0.5` real seconds, then exit.
//! - `PT_EXIT_AFTER=secs` alone: exit after `secs` real seconds.
//! - `PT_SCREENSHOT=path` alone: screenshot after 2 real seconds, keep running.
//!
//! Cheats (debug builds only): F1 cash, F2 units, F3 FPS overlay, F12 screenshot.
use bevy::prelude::*;
use bevy::render::view::window::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use std::path::PathBuf;

/// Seconds before `PT_EXIT_AFTER` at which the screenshot is taken.
const SHOT_LEAD_SECS: f64 = 0.5;
/// Screenshot time when only `PT_SCREENSHOT` is set.
const SHOT_DEFAULT_SECS: f64 = 2.0;
/// Extra real seconds to wait past `PT_EXIT_AFTER` for a pending screenshot to land on disk.
const SHOT_GRACE_SECS: f64 = 15.0;

pub struct DevPlugin;

impl Plugin for DevPlugin {
    fn build(&self, app: &mut App) {
        if let Some(hooks) = EnvHooks::from_env() {
            app.insert_resource(hooks)
                .add_systems(Update, run_env_hooks);
        }
        #[cfg(debug_assertions)]
        cheats::build(app);
    }
}

#[derive(Resource, Debug)]
struct EnvHooks {
    screenshot: Option<PathBuf>,
    shot_at: f64,
    exit_at: Option<f64>,
    /// 0 = not requested, 1 = requested, 2 = captured and saved.
    shot_stage: u8,
    exit_sent: bool,
}

impl EnvHooks {
    fn from_env() -> Option<Self> {
        let screenshot = std::env::var_os("PT_SCREENSHOT")
            .filter(|p| !p.is_empty())
            .map(PathBuf::from);
        let exit_at =
            std::env::var("PT_EXIT_AFTER")
                .ok()
                .and_then(|s| match s.trim().parse::<f64>() {
                    Ok(v) if v.is_finite() && v >= 0.0 => Some(v),
                    _ => {
                        warn!("PT_EXIT_AFTER={s:?} is not a non-negative number; ignored");
                        None
                    }
                });
        if screenshot.is_none() && exit_at.is_none() {
            return None;
        }
        let shot_at = exit_at.map_or(SHOT_DEFAULT_SECS, |e| (e - SHOT_LEAD_SECS).max(0.0));
        Some(Self {
            screenshot,
            shot_at,
            exit_at,
            shot_stage: 0,
            exit_sent: false,
        })
    }
}

fn run_env_hooks(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut hooks: ResMut<EnvHooks>,
    mut exit: MessageWriter<AppExit>,
) {
    let t = time.elapsed_secs_f64();
    if hooks.shot_stage == 0
        && t >= hooks.shot_at
        && let Some(path) = hooks.screenshot.clone()
    {
        info!("PT_SCREENSHOT: capturing {}", path.display());
        hooks.shot_stage = 1;
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path))
            .observe(|_: On<ScreenshotCaptured>, mut hooks: ResMut<EnvHooks>| {
                hooks.shot_stage = 2;
            });
    }
    let Some(exit_at) = hooks.exit_at else {
        return;
    };
    // Wait (bounded) for a requested screenshot so slow software renderers still produce it.
    let shot_pending = hooks.screenshot.is_some() && hooks.shot_stage < 2;
    let deadline = if shot_pending {
        exit_at + SHOT_GRACE_SECS
    } else {
        exit_at
    };
    if !hooks.exit_sent && t >= exit_at && (!shot_pending || t >= deadline) {
        if shot_pending {
            warn!("PT_EXIT_AFTER: screenshot was not captured in time");
        }
        info!("PT_EXIT_AFTER: exiting after {t:.2}s");
        hooks.exit_sent = true;
        exit.write(AppExit::Success);
    }
}

#[cfg(debug_assertions)]
mod cheats {
    use super::*;
    use crate::economy::Game;

    pub(super) fn build(app: &mut App) {
        app.init_resource::<FpsOverlay>()
            .add_systems(Update, (cheat_keys, update_fps_overlay).chain());
    }

    #[derive(Resource, Default)]
    struct FpsOverlay {
        entity: Option<Entity>,
        smoothed_dt: f64,
        refresh: f64,
    }

    #[derive(Component)]
    struct FpsText;

    fn cheat_keys(
        mut commands: Commands,
        keys: Option<Res<ButtonInput<KeyCode>>>,
        mut game: ResMut<Game>,
        mut overlay: ResMut<FpsOverlay>,
    ) {
        // Absent in headless test apps without InputPlugin.
        let Some(keys) = keys else {
            return;
        };
        if keys.just_pressed(KeyCode::F1) {
            let cash = game.0.cash * 10.0 + 1000.0;
            game.0.cash = if cash.is_finite() { cash } else { f64::MAX };
            info!("F1 cheat: cash = {}", game.0.cash);
        }
        if keys.just_pressed(KeyCode::F2) {
            for tier in game.0.tiers.iter_mut().filter(|t| t.owned > 0) {
                tier.owned = tier.owned.saturating_add(25);
            }
            info!("F2 cheat: +25 units in every owned tier");
        }
        if keys.just_pressed(KeyCode::F3) {
            match overlay.entity.take() {
                Some(e) => {
                    commands.entity(e).try_despawn();
                }
                None => {
                    let e = commands
                        .spawn((
                            FpsText,
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(8),
                                bottom: px(8),
                                padding: UiRect::axes(px(8), px(4)),
                                border_radius: BorderRadius::all(px(6)),
                                ..default()
                            },
                            BackgroundColor(Color::BLACK.with_alpha(0.65)),
                            GlobalZIndex(1000),
                            Text::new("FPS --"),
                            TextFont::from_font_size(13.0),
                            TextColor(Color::srgb(0.6, 1.0, 0.6)),
                        ))
                        .id();
                    overlay.entity = Some(e);
                    overlay.refresh = 0.0;
                }
            }
        }
        if keys.just_pressed(KeyCode::F12) {
            let path = format!("./screenshot-{}.png", crate::save::io::now_unix());
            info!("F12: screenshot to {path}");
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path));
        }
    }

    fn update_fps_overlay(
        time: Res<Time<Real>>,
        mut overlay: ResMut<FpsOverlay>,
        entities: Query<Entity>,
        mut text: Query<&mut Text, With<FpsText>>,
    ) {
        let dt = time.delta_secs_f64();
        if dt <= 0.0 {
            return;
        }
        overlay.smoothed_dt = if overlay.smoothed_dt <= 0.0 {
            dt
        } else {
            overlay.smoothed_dt * 0.9 + dt * 0.1
        };
        if overlay.entity.is_none() {
            return;
        }
        overlay.refresh -= dt;
        if overlay.refresh > 0.0 {
            return;
        }
        overlay.refresh = 0.25;
        let fps = 1.0 / overlay.smoothed_dt;
        let count = entities.iter().count();
        for mut t in &mut text {
            **t = format!(
                "FPS {fps:.0} | {:.1} ms | entities {count}",
                overlay.smoothed_dt * 1000.0
            );
        }
    }
}
