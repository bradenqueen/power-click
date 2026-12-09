//! Battery: continuous rendering only while the player is touching (mobile, MOBILE_PLAN.md §4).
use std::time::Duration;

use bevy::{
    input::{mouse::MouseButtonInput, touch::TouchInput},
    prelude::*,
    winit::{UpdateMode, WinitSettings},
};

/// Seconds without input before dropping to the idle rate.
pub const IDLE_AFTER_SECS: f32 = 10.0;
/// Idle frame interval (~30 fps).
pub const IDLE_FRAME: Duration = Duration::from_millis(33);

pub struct PowerPlugin;

impl Plugin for PowerPlugin {
    fn build(&self, app: &mut App) {
        if !super::IS_MOBILE {
            return;
        }
        app.insert_resource(WinitSettings {
            focused_mode: UpdateMode::Continuous,
            unfocused_mode: UpdateMode::reactive_low_power(Duration::from_secs(1)),
        })
        .add_systems(Update, throttle);
    }
}

fn throttle(
    time: Res<Time<Real>>,
    mut touch: MessageReader<TouchInput>,
    mut mouse: MessageReader<MouseButtonInput>,
    mut settings: ResMut<WinitSettings>,
    mut last_input: Local<f32>,
) {
    let now = time.elapsed_secs();
    if touch.read().count() + mouse.read().count() > 0 {
        *last_input = now;
    }
    let want = if now - *last_input < IDLE_AFTER_SECS {
        UpdateMode::Continuous
    } else {
        UpdateMode::reactive(IDLE_FRAME)
    };
    if settings.focused_mode != want {
        settings.focused_mode = want;
    }
}
