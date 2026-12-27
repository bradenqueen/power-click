//! Safe-area insets (MOBILE_PLAN.md §4, R3). Writes the `SafeArea` resource in logical px.
//!
//! * Android: `AndroidApp::content_rect()` (physical px) against the window size, with a
//!   constant fallback only when the `AndroidApp` or rect is unavailable.
//! * iOS: `safeAreaInsets` pushed by `mobile/ios/PowerTycoon/main.m`, constant fallback until then.
//! * Desktop: zero, or `PT_SAFE_AREA=top,bottom` for testing phone layouts.
use bevy::{
    prelude::*,
    window::{PrimaryWindow, WindowResized, WindowScaleFactorChanged},
};

use crate::ui::layout::SafeArea;

pub struct InsetsPlugin;

impl Plugin for InsetsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<WindowResized>()
            .add_message::<WindowScaleFactorChanged>()
            .add_systems(PreUpdate, update_safe_area);
    }
}

/// Phone fallback when the OS can't be asked (logical px).
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub const FALLBACK_TOP: f32 = 48.0;
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub const FALLBACK_BOTTOM: f32 = 34.0;

/// Parse `"top,bottom"` (logical px).
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub fn parse_override(v: &str) -> Option<(f32, f32)> {
    let (t, b) = v.split_once(',')?;
    Some((t.trim().parse().ok()?, b.trim().parse().ok()?))
}

fn update_safe_area(
    mut resized: MessageReader<WindowResized>,
    mut scaled: MessageReader<WindowScaleFactorChanged>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut area: ResMut<SafeArea>,
    mut done_first: Local<bool>,
) {
    // Drain both readers (no short-circuit).
    let changed = resized.read().count() + scaled.read().count() > 0;
    // Android delivers the content rect after the first frames and without a resize message,
    // so ask every frame there (a cheap read). Elsewhere recompute only on window changes.
    // iOS pushes its insets once the window is laid out, also without a message.
    if !cfg!(any(target_os = "android", target_os = "ios")) && *done_first && !changed {
        return;
    }
    let Ok(window) = window.single() else {
        return;
    };
    *done_first = true;
    let new = compute(window);
    if *area != new {
        info!("safe area: {new:?}");
        *area = new;
    }
}

#[cfg(target_os = "android")]
fn compute(window: &Window) -> SafeArea {
    let scale = window.scale_factor().max(0.1);
    let Some(app) = bevy::android::ANDROID_APP.get() else {
        return fallback_android();
    };
    let r = app.content_rect();
    let (w, h) = (
        window.physical_width() as i32,
        window.physical_height() as i32,
    );
    if r.right <= r.left || r.bottom <= r.top {
        return fallback_android();
    }
    // The manifest theme opts out of edge-to-edge, so a zero result is legitimate
    // (system bars already sit outside the window).
    SafeArea {
        top: r.top.max(0) as f32 / scale,
        bottom: (h - r.bottom).max(0) as f32 / scale,
        left: r.left.max(0) as f32 / scale,
        right: (w - r.right).max(0) as f32 / scale,
    }
}

#[cfg(target_os = "android")]
fn fallback_android() -> SafeArea {
    // Typical status bar and gesture bar.
    SafeArea {
        top: 32.0,
        bottom: 24.0,
        ..default()
    }
}

/// Last insets from UIKit (top, bottom, left, right). `None` until the window is on screen.
#[cfg(target_os = "ios")]
static UIKIT_INSETS: std::sync::Mutex<Option<[f32; 4]>> = std::sync::Mutex::new(None);

/// Called by `mobile/ios/PowerTycoon/main.m` with the window's `safeAreaInsets`.
#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn pt_set_safe_area(top: f32, bottom: f32, left: f32, right: f32) {
    *UIKIT_INSETS.lock().unwrap_or_else(|e| e.into_inner()) = Some([top, bottom, left, right]);
}

#[cfg(target_os = "ios")]
fn compute(_window: &Window) -> SafeArea {
    let insets = *UIKIT_INSETS.lock().unwrap_or_else(|e| e.into_inner());
    let [top, bottom, left, right] = insets.unwrap_or([FALLBACK_TOP, FALLBACK_BOTTOM, 0.0, 0.0]);
    SafeArea {
        top,
        bottom,
        left,
        right,
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn compute(_window: &Window) -> SafeArea {
    let (top, bottom) = std::env::var("PT_SAFE_AREA")
        .ok()
        .and_then(|v| parse_override(&v))
        .unwrap_or((0.0, 0.0));
    SafeArea {
        top,
        bottom,
        ..default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_override() {
        assert_eq!(parse_override("48, 34"), Some((48.0, 34.0)));
        assert_eq!(parse_override("48"), None);
        assert_eq!(parse_override("a,b"), None);
    }
}
