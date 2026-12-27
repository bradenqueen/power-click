//! Cloud sync client: contract types (MOBILE_PLAN.md §5.2). Implementation: B4 (milestone N4).
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Cloud sync is deferred (MOBILE_PLAN.md §12a). While `false`, no Sync UI is spawned and
/// [`SyncPlugin`] isn't added. Flip to `true` when the client (N4) lands.
pub const ENABLED: bool = false;

/// Stored in `<save_dir>/sync.json`, never inside save.json.
#[derive(Resource, Default, Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SyncLink {
    pub account_id: Option<String>,
    pub device_token: Option<String>,
    /// Shown in Settings.
    pub sync_code: Option<String>,
    /// Last rev this device pushed or adopted.
    pub synced_rev: u64,
    /// Local changes since `synced_rev`.
    pub dirty: bool,
}

#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum SyncStatus {
    #[default]
    Off,
    Idle,
    Pulling,
    Pushing,
    Offline,
    Error,
}

#[derive(Message, Clone, Debug)]
pub enum SyncRequest {
    Enable,
    Link(String),
    Pull,
    Push,
    Unlink,
    RotateCode,
}

#[derive(Message, Clone, Debug)]
pub enum SyncEvent {
    Linked,
    Adopted { from_device: bool },
    Pushed,
    ConflictKeptLocal,
    Failed(String),
}

/// Stub until N4: registers the contract types; status stays `Off`.
pub struct SyncPlugin;

impl Plugin for SyncPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SyncLink>()
            .init_resource::<SyncStatus>()
            .add_message::<SyncRequest>()
            .add_message::<SyncEvent>();
    }
}
