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
    Next,
}

impl BuyMode {
    pub const ALL: [BuyMode; 5] = [
        BuyMode::X1,
        BuyMode::X10,
        BuyMode::X100,
        BuyMode::Max,
        BuyMode::Next,
    ];
    pub fn label(self) -> &'static str {
        match self {
            BuyMode::X1 => "x1",
            BuyMode::X10 => "x10",
            BuyMode::X100 => "x100",
            BuyMode::Max => "MAX",
            BuyMode::Next => "NEXT",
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
    pub lifetime_earned: f64,
    pub credits: u32,
    /// Completed Orbital Solar stages. Credits remain a lifetime counter.
    pub orbital_stage: usize,
    pub last_order: u64,
    /// Export tenders delivered, across all grids.
    pub tenders: u32,
    /// Seconds between periodic saves. Lifecycle saves remain independent.
    pub autosave_secs: u32,
    pub records: super::achievements::Progress,
    /// len == TIER_COUNT
    pub tiers: Vec<TierState>,
    /// len == UPGRADE_COUNT
    pub upgrades: Vec<bool>,
    pub buy_mode: BuyMode,
    /// Number of contracts paid, in campaign order.
    pub contracts: usize,
    /// Technology IDs purchased with points from paid contracts.
    pub research: u16,
    pub regions: [super::markets::Connection; super::markets::REGIONS.len()],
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
            credits: 0,
            orbital_stage: 0,
            last_order: 0,
            tenders: 0,
            autosave_secs: super::data::AUTOSAVE_SECS as u32,
            records: Default::default(),
            tiers,
            upgrades: vec![false; UPGRADE_COUNT],
            buy_mode: BuyMode::X1,
            contracts: 0,
            research: 0,
            regions: Default::default(),
            last_seen_unix: 0,
            play_secs: 0.0,
        }
    }
}

impl GameState {
    const SAVE_INTERVALS: [u32; 4] = [5, super::data::AUTOSAVE_SECS as u32, 30, 60];

    pub fn cycle_autosave(&mut self) {
        let options = Self::SAVE_INTERVALS;
        let current = options
            .iter()
            .position(|&v| v == self.autosave_secs)
            .unwrap_or(0);
        self.autosave_secs = options[(current + 1) % options.len()];
    }

    /// Pad/truncate vecs to table lengths, sanitize non-finite numbers, clamp progress.
    /// Also guarantees tier 0 owns at least one unit (otherwise a game with
    /// no units and no cash could never progress).
    pub fn normalize(&mut self) {
        fn money(x: f64) -> f64 {
            if x.is_nan() || x < 0.0 {
                0.0
            } else if x.is_infinite() {
                f64::MAX
            } else {
                x
            }
        }
        self.tiers.resize_with(TIER_COUNT, TierState::default);
        self.upgrades.resize(UPGRADE_COUNT, false);
        self.contracts = self.contracts.min(super::contracts::CAMPAIGN.len());
        super::orbital::normalize(self);
        if self.contracts < super::contracts::CAMPAIGN.len() {
            self.tenders = 0;
        }
        super::research::normalize(self);
        if !Self::SAVE_INTERVALS.contains(&self.autosave_secs) {
            self.autosave_secs = super::data::AUTOSAVE_SECS as u32;
        }
        self.cash = money(self.cash);
        self.lifetime_earned = money(self.lifetime_earned);
        self.play_secs = if self.play_secs.is_finite() && self.play_secs > 0.0 {
            self.play_secs
        } else {
            0.0
        };
        // A demand event from the future would block every order until then.
        self.last_order = self
            .last_order
            .min(self.play_secs as u64 / super::demand::PERIOD);
        for region in &mut self.regions {
            if !region.since.is_finite() || region.since < 0. || region.since > self.play_secs {
                region.since = self.play_secs;
            }
        }
        // Largest f64 below 1.0.
        let below_one = f64::from_bits(1.0f64.to_bits() - 1);
        for t in &mut self.tiers {
            t.progress = if t.progress.is_nan() || t.progress < 0.0 {
                0.0
            } else {
                t.progress.min(below_one)
            };
            if t.owned == 0 {
                t.running = false;
                t.automated = false;
                t.progress = 0.0;
            }
        }
        if self.tiers[0].owned == 0 {
            self.tiers[0].owned = 1;
        }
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
