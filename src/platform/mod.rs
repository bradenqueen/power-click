//! Platform layer: window setup, save paths, lifecycle, safe area. Owned by B1 (MOBILE_PLAN.md §4).
pub mod insets;
pub mod lifecycle;
pub mod paths;
pub mod power;

use bevy::{
    prelude::*,
    window::{WindowResizeConstraints, WindowResolution},
};

pub const IS_MOBILE: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// Primary window for this platform.
///
/// Test overrides (desktop only): `PT_WINDOW=390x844` sets the logical size and
/// drops the desktop minimum size, so phone layouts can be checked on desktop/xvfb.
pub fn primary_window() -> Window {
    if IS_MOBILE {
        return Window {
            title: "Power Tycoon".into(),
            ..default()
        };
    }
    let forced = std::env::var("PT_WINDOW").ok().and_then(|v| {
        let (w, h) = v.split_once('x')?;
        Some((w.trim().parse::<u32>().ok()?, h.trim().parse::<u32>().ok()?))
    });
    let (resolution, resize_constraints) = match forced {
        Some((w, h)) => (
            WindowResolution::new(w, h),
            WindowResizeConstraints::default(),
        ),
        None => (
            WindowResolution::new(1280, 800),
            WindowResizeConstraints {
                min_width: 1024.0,
                min_height: 640.0,
                ..default()
            },
        ),
    };
    Window {
        title: "Power Tycoon".into(),
        resolution,
        resize_constraints,
        ..default()
    }
}

pub struct PlatformPlugin;

impl Plugin for PlatformPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            lifecycle::LifecyclePlugin,
            insets::InsetsPlugin,
            power::PowerPlugin,
        ));
    }
}
