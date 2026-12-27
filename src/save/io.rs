//! Save file IO (std + serde_json only, no Bevy). Owned by A2. PLAN.md §4.6.
//!
//! The public `*_in(dir)` / `load_from(dir)` variants take an explicit directory so tests
//! (and tools) can use an isolated folder; the plain variants resolve [`save_dir`].
use crate::economy::model::{BuyMode, GameState, SAVE_VERSION};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const SAVE_FILE: &str = "save.json";
pub const TMP_FILE: &str = "save.json.tmp";

#[derive(Debug, Clone, PartialEq)]
pub enum LoadResult {
    /// No save file: start a new game.
    Fresh,
    /// Parsed and normalized.
    Loaded(GameState),
    /// The save was unreadable or from a newer version; it was moved to this path.
    Quarantined(PathBuf),
    /// A save exists but could neither be read nor moved aside. The caller must not
    /// save (that would overwrite it); play without saving.
    Unavailable(String),
}

/// Seconds since the Unix epoch (0 if the clock is before 1970).
pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// `$PT_SAVE_DIR` if set and non-empty, else the platform data dir
/// ([`crate::platform::paths::data_dir`]). `None` if neither exists.
pub fn save_dir() -> Option<PathBuf> {
    match std::env::var_os("PT_SAVE_DIR") {
        Some(dir) if !dir.is_empty() => Some(PathBuf::from(dir)),
        _ => crate::platform::paths::data_dir(),
    }
}

pub fn save_path(dir: &Path) -> PathBuf {
    dir.join(SAVE_FILE)
}

fn no_dir() -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, "no save directory available")
}

/// Atomically write the save into [`save_dir`].
pub fn write_atomic(state: &GameState) -> io::Result<()> {
    write_atomic_in(&save_dir().ok_or_else(no_dir)?, state)
}

// Older v1 readers reject unknown enum variants, but ignore extra keys.
// Keep their single-unit fallback alongside the new preference.
#[derive(serde::Serialize, serde::Deserialize)]
struct LocalSave {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    next_milestone: bool,
    #[serde(flatten)]
    state: GameState,
}

/// Write `save.json.tmp`, `sync_all`, then rename over `save.json`.
pub fn write_atomic_in(dir: &Path, state: &GameState) -> io::Result<()> {
    let mut state = state.clone();
    let next_milestone = state.buy_mode == BuyMode::Next;
    if next_milestone {
        state.buy_mode = BuyMode::X1;
    }
    let bytes = serde_json::to_vec_pretty(&LocalSave {
        next_milestone,
        state,
    })
    .map_err(io::Error::other)?;
    fs::create_dir_all(dir)?;
    let tmp = dir.join(TMP_FILE);
    let result = (|| {
        let mut f = File::create(&tmp)?;
        f.write_all(&bytes)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, save_path(dir))
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    } else {
        // Best effort: persist the rename itself (not supported on every platform).
        if let Ok(d) = File::open(dir) {
            let _ = d.sync_all();
        }
    }
    result
}

/// Load from [`save_dir`]; `Fresh` if there is no save directory.
pub fn load() -> LoadResult {
    match save_dir() {
        Some(dir) => load_from(&dir),
        None => LoadResult::Fresh,
    }
}

pub fn load_from(dir: &Path) -> LoadResult {
    let path = save_path(dir);
    let bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return LoadResult::Fresh,
        Err(e) => return quarantine(dir, &format!("read error: {e}")),
    };
    match serde_json::from_slice::<LocalSave>(&bytes).map(|mut file| {
        if file.next_milestone {
            file.state.buy_mode = BuyMode::Next;
        }
        file.state
    }) {
        Ok(state) if state.version > SAVE_VERSION => quarantine(
            dir,
            &format!(
                "save version {} is newer than supported {SAVE_VERSION}",
                state.version
            ),
        ),
        Ok(mut state) => {
            state.normalize();
            LoadResult::Loaded(state)
        }
        Err(e) => quarantine(dir, &format!("parse error: {e}")),
    }
}

/// Move `save.json` aside to `save.corrupt-<unix>[-n].json`; never overwrite an existing file.
fn quarantine(dir: &Path, why: &str) -> LoadResult {
    let src = save_path(dir);
    let stamp = now_unix();
    for n in 0..100u32 {
        let name = if n == 0 {
            format!("save.corrupt-{stamp}.json")
        } else {
            format!("save.corrupt-{stamp}-{n}.json")
        };
        let dst = dir.join(name);
        if dst.exists() {
            continue;
        }
        return match fs::rename(&src, &dst) {
            Ok(()) => LoadResult::Quarantined(dst),
            Err(e) => LoadResult::Unavailable(format!(
                "save {} unusable ({why}) and could not be moved aside: {e}",
                src.display()
            )),
        };
    }
    LoadResult::Unavailable(format!(
        "save {} unusable ({why}); too many quarantined saves",
        src.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::data::{TIER_COUNT, UPGRADE_COUNT};

    use std::sync::atomic::{AtomicU32, Ordering};

    /// Unique, empty temp dir; removed on drop.
    struct TempDir(PathBuf);
    impl TempDir {
        fn new(name: &str) -> Self {
            static N: AtomicU32 = AtomicU32::new(0);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.subsec_nanos())
                .unwrap_or(0);
            let p = std::env::temp_dir().join(format!(
                "pt-save-{name}-{}-{}-{nanos}",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
            let _ = fs::remove_dir_all(&p);
            fs::create_dir_all(&p).expect("create temp dir");
            Self(p)
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn files(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(dir)
            .expect("read_dir")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }

    #[test]
    fn next_save_has_legacy_fallback_and_restores_preference() {
        let d = TempDir::new("next");
        let state = GameState {
            buy_mode: BuyMode::Next,
            cash: 123.5,
            ..Default::default()
        };
        write_atomic_in(&d.0, &state).unwrap();
        let bytes = fs::read(save_path(&d.0)).unwrap();
        let legacy: GameState = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(legacy.buy_mode, BuyMode::X1);
        assert_eq!(legacy.cash, state.cash);
        assert_eq!(load_from(&d.0), LoadResult::Loaded(state));
        write_atomic_in(&d.0, &legacy).unwrap();
        assert_eq!(load_from(&d.0), LoadResult::Loaded(legacy));
    }

    #[test]
    fn existing_grid_earns_achievements_without_duplicate_credit() {
        use crate::economy::achievements::Progress;
        let d = TempDir::new("existing-grid");
        fs::write(
            save_path(&d.0),
            br#"{"version":1,"tiers":[{"owned":25},{"owned":1},{"owned":1}],"buy_mode":"Max"}"#,
        )
        .unwrap();
        for _ in 0..2 {
            let LoadResult::Loaded(s) = load_from(&d.0) else {
                panic!("legacy save did not load")
            };
            assert_eq!(s.buy_mode, BuyMode::Max);
            assert_eq!(Progress::from_game(&s).bonus_percent(), 2);
            write_atomic_in(&d.0, &s).unwrap();
        }
    }

    #[test]
    fn autosave_preference_survives_disk_and_prestige() {
        let d = TempDir::new("interval");
        for json in [
            r#"{"version":1}"#,
            r#"{"autosave_secs":0}"#,
            r#"{"autosave_secs":86400}"#,
        ] {
            fs::write(save_path(&d.0), json).unwrap();
            let LoadResult::Loaded(s) = load_from(&d.0) else {
                panic!("save rejected")
            };
            assert_eq!(s.autosave_secs, 10);
        }
        let s = GameState {
            autosave_secs: 60,
            lifetime_earned: 1e15,
            ..Default::default()
        };
        let fresh = crate::economy::prestige::restart(&s).unwrap();
        write_atomic_in(&d.0, &fresh).unwrap();
        let LoadResult::Loaded(s) = load_from(&d.0) else {
            panic!("reload failed")
        };
        assert_eq!(s.autosave_secs, 60);
    }

    #[test]
    fn prior_campaign_credits_become_reserves_without_repaying_jobs() {
        use crate::economy::{orbital, prestige};
        let d = TempDir::new("orbital-upgrade");
        fs::write(save_path(&d.0),br#"{"version":1,"credits":1950,"contracts":10,"research":63,"cash":42.0,"lifetime_earned":169000000000000000,"autosave_secs":30,"regions":[{"connected":true},{},{}]}"#).unwrap();
        let LoadResult::Loaded(mut s) = load_from(&d.0) else {
            panic!("campaign rejected")
        };
        assert_eq!((s.contracts, s.research, s.autosave_secs), (10, 63, 30));
        assert!(s.regions[0].connected);
        assert_eq!((s.cash, s.credits, s.orbital_stage), (42., 1950, 0));
        assert_eq!(s.tenders, 0);
        assert_eq!(orbital::reserve(&s), 1850);
        assert_eq!(prestige::available(&s), 0);
        write_atomic_in(&d.0, &s).unwrap();
        assert_eq!(load_from(&d.0), LoadResult::Loaded(s.clone()));
        s.orbital_stage = usize::MAX;
        s.normalize();
        assert_eq!(s.orbital_stage, 2);
        assert_eq!(orbital::reserve(&s), 350);
    }

    #[test]
    fn save_roundtrip_equal() {
        let d = TempDir::new("roundtrip");
        let mut s = GameState {
            cash: 12345.678,
            lifetime_earned: 99999.5,
            buy_mode: BuyMode::X100,
            last_seen_unix: 1_700_000_000,
            play_secs: 321.5,
            ..GameState::default()
        };
        s.tiers[0].owned = 42;
        s.tiers[0].progress = 0.25;
        s.tiers[0].automated = true;
        s.tiers[1].owned = 3;
        s.tiers[1].running = true;
        s.tiers[1].progress = 0.5;
        s.upgrades[2] = true;
        write_atomic_in(&d.0, &s).expect("write");
        assert_eq!(load_from(&d.0), LoadResult::Loaded(s));
    }

    #[test]
    fn missing_file_is_fresh() {
        let d = TempDir::new("missing");
        assert_eq!(load_from(&d.0), LoadResult::Fresh);
        assert_eq!(load_from(&d.0.join("does-not-exist")), LoadResult::Fresh);
    }

    #[test]
    fn missing_fields_default() {
        let d = TempDir::new("missing-fields");
        fs::write(save_path(&d.0), br#"{"cash": 5}"#).expect("write");
        let LoadResult::Loaded(s) = load_from(&d.0) else {
            panic!("expected Loaded");
        };
        let expected = GameState {
            cash: 5.0,
            ..GameState::default()
        };
        assert_eq!(s, expected);
    }

    #[test]
    fn vec_lengths_normalized() {
        let d = TempDir::new("vec-lengths");
        // Too few tiers, too many upgrades.
        fs::write(
            save_path(&d.0),
            br#"{"version":1,"cash":1.0,"tiers":[{"owned":7}],"upgrades":[true,false,true,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,true]}"#,
        )
        .expect("write");
        let LoadResult::Loaded(s) = load_from(&d.0) else {
            panic!("expected Loaded");
        };
        assert_eq!(s.tiers.len(), TIER_COUNT);
        assert_eq!(s.upgrades.len(), UPGRADE_COUNT);
        assert_eq!(s.tiers[0].owned, 7);
        assert!(s.upgrades[0] && s.upgrades[2]);
        // Too many tiers, empty upgrades.
        let many = vec![r#"{"owned":1}"#; TIER_COUNT + 5].join(",");
        fs::write(
            save_path(&d.0),
            format!(r#"{{"tiers":[{many}],"upgrades":[]}}"#),
        )
        .expect("write");
        let LoadResult::Loaded(s) = load_from(&d.0) else {
            panic!("expected Loaded");
        };
        assert_eq!(s.tiers.len(), TIER_COUNT);
        assert_eq!(s.upgrades.len(), UPGRADE_COUNT);
    }

    #[test]
    fn future_version_quarantined() {
        let d = TempDir::new("future");
        let body = format!(r#"{{"version": {}, "cash": 10}}"#, SAVE_VERSION + 1);
        fs::write(save_path(&d.0), &body).expect("write");
        let LoadResult::Quarantined(q) = load_from(&d.0) else {
            panic!("expected Quarantined");
        };
        assert!(!save_path(&d.0).exists());
        let name = q.file_name().unwrap().to_string_lossy().into_owned();
        assert!(
            name.starts_with("save.corrupt-") && name.ends_with(".json"),
            "{name}"
        );
        assert_eq!(fs::read_to_string(&q).expect("read"), body);
        assert_eq!(load_from(&d.0), LoadResult::Fresh);
    }

    #[test]
    fn garbage_quarantined_and_fresh() {
        let d = TempDir::new("garbage");
        fs::write(save_path(&d.0), b"\x00not json{{{").expect("write");
        let LoadResult::Quarantined(q) = load_from(&d.0) else {
            panic!("expected Quarantined");
        };
        assert!(q.exists());
        assert_eq!(fs::read(&q).expect("read"), b"\x00not json{{{");
        // Next start is fresh, and a second bad file never overwrites the first.
        assert_eq!(load_from(&d.0), LoadResult::Fresh);
        fs::write(save_path(&d.0), br#"{"cash": "lots"}"#).expect("write");
        let LoadResult::Quarantined(q2) = load_from(&d.0) else {
            panic!("expected Quarantined");
        };
        assert_ne!(q, q2);
        assert!(q.exists() && q2.exists());
        // A fresh save can be written afterwards.
        write_atomic_in(&d.0, &GameState::default()).expect("write");
        assert_eq!(load_from(&d.0), LoadResult::Loaded(GameState::default()));
    }

    #[test]
    fn atomic_write_leaves_no_tmp() {
        let d = TempDir::new("atomic");
        let sub = d.0.join("nested").join("dir");
        write_atomic_in(&sub, &GameState::default()).expect("write 1");
        let s = GameState {
            cash: 7.0,
            ..GameState::default()
        };
        write_atomic_in(&sub, &s).expect("write 2");
        assert_eq!(files(&sub), vec![SAVE_FILE.to_string()]);
        assert!(!sub.join(TMP_FILE).exists());
        assert_eq!(load_from(&sub), LoadResult::Loaded(s));
    }
}
