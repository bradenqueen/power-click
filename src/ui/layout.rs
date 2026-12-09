//! Layout contract shared by UI (B2) and platform (B1). MOBILE_PLAN.md §5.3.
use bevy::prelude::*;

/// Phone when logical width < 760 or portrait (width/height < 0.8).
/// `PT_LAYOUT=phone|desktop` forces a mode (testing on desktop).
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LayoutMode {
    #[default]
    Desktop,
    Phone,
}

/// Screen insets in logical px (notch, status bar, home indicator).
/// Written by `platform` (B1); read by UI (B2). Zero on desktop.
#[derive(Resource, Clone, Copy, Default, Debug, PartialEq)]
pub struct SafeArea {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

/// Logical window width below which the phone layout is used.
pub const PHONE_MAX_WIDTH: f32 = 760.0;
/// Width / height below which the phone layout is used (portrait).
pub const PHONE_MAX_ASPECT: f32 = 0.8;

/// Pure layout decision from the logical window size (MOBILE_PLAN.md §5.3).
pub fn classify(width: f32, height: f32) -> LayoutMode {
    if width < PHONE_MAX_WIDTH || (height > 0.0 && width / height < PHONE_MAX_ASPECT) {
        LayoutMode::Phone
    } else {
        LayoutMode::Desktop
    }
}

/// `PT_LAYOUT=phone|desktop` override (testing on desktop).
pub fn forced_from_env() -> Option<LayoutMode> {
    parse_forced(std::env::var("PT_LAYOUT").ok().as_deref())
}

fn parse_forced(v: Option<&str>) -> Option<LayoutMode> {
    match v?.trim().to_ascii_lowercase().as_str() {
        "phone" | "mobile" => Some(LayoutMode::Phone),
        "desktop" => Some(LayoutMode::Desktop),
        _ => None,
    }
}

/// Recomputes `LayoutMode` when the logical window size changes (and once at startup).
pub fn update_layout_mode(
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut mode: ResMut<LayoutMode>,
    mut last: Local<Option<(f32, f32)>>,
    mut forced: Local<Option<Option<LayoutMode>>>,
) {
    let Ok(win) = windows.single() else {
        return;
    };
    let size = (win.width(), win.height());
    if *last == Some(size) {
        return;
    }
    *last = Some(size);
    let forced = *forced.get_or_insert_with(forced_from_env);
    let next = forced.unwrap_or_else(|| classify(size.0, size.1));
    mode.set_if_neq(next);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_matches_contract() {
        assert_eq!(classify(1280.0, 800.0), LayoutMode::Desktop);
        assert_eq!(classify(390.0, 844.0), LayoutMode::Phone);
        assert_eq!(classify(759.0, 500.0), LayoutMode::Phone);
        // Tablet portrait: wide enough but tall.
        assert_eq!(classify(800.0, 1200.0), LayoutMode::Phone);
        // Tablet landscape keeps desktop.
        assert_eq!(classify(1200.0, 800.0), LayoutMode::Desktop);
        assert_eq!(classify(800.0, 1000.0), LayoutMode::Desktop);
    }

    #[test]
    fn env_override_parses() {
        assert_eq!(parse_forced(Some("phone")), Some(LayoutMode::Phone));
        assert_eq!(parse_forced(Some(" Desktop ")), Some(LayoutMode::Desktop));
        assert_eq!(parse_forced(Some("x")), None);
        assert_eq!(parse_forced(None), None);
    }
}
