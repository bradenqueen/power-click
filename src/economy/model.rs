//! Game state (Bevy-free, serde). This struct IS the save file.
use super::data::{TIER_COUNT, UPGRADE_COUNT};
use serde::{Deserialize, Serialize};

pub const SAVE_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuyMode {
    #[default]
    X1,
    X10,
    X100,
    Max,
}

impl BuyMode {
    pub const ALL: [BuyMode; 4] = [BuyMode::X1, BuyMode::X10, BuyMode::X100, BuyMode::Max];
    pub fn label(self) -> &'static str {
        match self {
            BuyMode::X1 => "x1",
            BuyMode::X10 => "x10",
            BuyMode::X100 => "x100",
            BuyMode::Max => "MAX",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TierState {
    pub owned: u32,
    /// Fraction of the current cycle in [0,1); survives cycle-time changes.
    pub progress: f64,
    /// Manual cycle in progress (automated tiers are always running).
    pub running: bool,
    /// Operator hired.
    pub automated: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GameState {
    pub version: u32,
    pub cash: f64,
    /// Kept for post-MVP prestige.
    pub lifetime_earned: f64,
    /// len == TIER_COUNT
    pub tiers: Vec<TierState>,
    /// len == UPGRADE_COUNT
    pub upgrades: Vec<bool>,
    pub buy_mode: BuyMode,
    pub last_seen_unix: u64,
    pub play_secs: f64,
}

impl Default for GameState {
    fn default() -> Self {
        let mut tiers = vec![TierState::default(); TIER_COUNT];
        tiers[0].owned = 1;
        Self {
            version: SAVE_VERSION,
            cash: 0.0,
            lifetime_earned: 0.0,
            tiers,
            upgrades: vec![false; UPGRADE_COUNT],
            buy_mode: BuyMode::X1,
            last_seen_unix: 0,
            play_secs: 0.0,
        }
    }
}

impl GameState {
    /// Pad/truncate vecs to table lengths, sanitize non-finite numbers, clamp progress.
    pub fn normalize(&mut self) {
        todo!("A1: PLAN.md §4.3")
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Milestone {
    Speed { tier: usize, at: u32 },
    Revenue { tier: usize, at: u32 },
    Global { at: u32 },
}

/// Owned: full card. Buildable: owned==0 and (tier==0 or prev owned>0). Hidden: "???".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TierView {
    Owned,
    Buildable,
    Hidden,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Payout {
    pub cycles: u64,
    pub amount: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BuyOutcome {
    pub tier: usize,
    pub count: u32,
    pub cost: f64,
    pub unlocked: bool,
    pub milestones: Vec<Milestone>,
}
