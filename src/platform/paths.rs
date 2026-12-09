//! Per-platform data directory (MOBILE_PLAN.md §4).
use std::path::PathBuf;

/// Directory for persistent app data.
///
/// * Android: the app's internal data path (`/data/data/<id>/files`), app-private.
/// * iOS: `$HOME/Library/Application Support/power_tycoon`.
/// * Desktop: `<dirs::data_dir()>/power_tycoon`.
pub fn data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "android")]
    {
        bevy::android::ANDROID_APP.get()?.internal_data_path()
    }
    #[cfg(target_os = "ios")]
    {
        ios_data_dir(std::env::var_os("HOME")?)
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        dirs::data_dir().map(|d| d.join("power_tycoon"))
    }
}

/// `<home>/Library/Application Support/power_tycoon` (pure, so it is testable on any host).
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
pub(crate) fn ios_data_dir(home: std::ffi::OsString) -> Option<PathBuf> {
    if home.is_empty() {
        return None;
    }
    Some(
        PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("power_tycoon"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ios_path_shape() {
        let p = ios_data_dir("/var/mobile/Containers/Data/Application/X".into()).unwrap();
        assert!(p.ends_with("Library/Application Support/power_tycoon"));
        assert_eq!(ios_data_dir("".into()), None);
    }
}
