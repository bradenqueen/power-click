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
