//! Mobile entry point (Android + iOS). Owned by B1. See MOBILE_PLAN.md §4.
use bevy::prelude::*;

/// On Android, `#[bevy_main]` generates `android_main`, which stores the
/// `AndroidApp` in `bevy::android::ANDROID_APP` and calls this.
#[bevy_main]
fn main() {
    power_tycoon::run();
}

/// iOS: called from the Xcode app's `main.m`.
#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn main_rs() {
    main();
}
