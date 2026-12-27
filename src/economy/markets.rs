//! Regions add steady profit and a small dispatchable surplus. Active play
//! fills storage. The ordinary offline payout already includes region bonuses.
use super::{math::add_money, model::GameState};
use serde::{Deserialize, Serialize};

pub const STOCK_LIMIT: u32 = 4;
pub fn capacity(s: &GameState) -> u32 {
    STOCK_LIMIT + 2 * s.orbital_stage.min(super::orbital::STAGES.len()) as u32
}
pub const BATCH_SECS: f64 = 30.;
pub const QUOTES: [u32; 4] = [100, 75, 125, 160];

#[derive(Clone, Copy, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Connection {
    pub connected: bool,
    /// Start of the oldest uncollected batch, in active play seconds.
    pub since: f64,
}

pub struct Region {
    pub name: &'static str,
    pub tier: usize,
    pub units: u32,
    pub crew: usize,
    pub price: f64,
    pub base_export: f64,
}

pub const REGIONS: [Region; 3] = [
    Region {
        name: "Harbor district",
        tier: 1,
        units: 5,
        crew: 1,
        price: 2500.,
        base_export: 400.,
    },
    Region {
        name: "Highland county",
        tier: 4,
        units: 5,
        crew: 4,
        price: 10e6,
        base_export: 1.5e6,
    },
    Region {
        name: "Capital corridor",
        tier: 7,
        units: 5,
        crew: 7,
        price: 100e9,
        base_export: 15e9,
    },
];

pub fn qualifies(s: &GameState, i: usize) -> bool {
    let Some(r) = REGIONS.get(i) else {
        return false;
    };
    s.tiers.get(r.tier).is_some_and(|t| t.owned >= r.units)
        && s.tiers.iter().filter(|t| t.automated).count() >= r.crew
}

pub fn connect(s: &mut GameState, i: usize) -> bool {
    if !qualifies(s, i) || s.regions[i].connected || s.cash < REGIONS[i].price {
        return false;
    }
    s.cash -= REGIONS[i].price;
    s.regions[i] = Connection {
        connected: true,
        since: s.play_secs,
    };
    true
}

pub fn multiplier(s: &GameState) -> f64 {
    1. + s.regions.iter().filter(|r| r.connected).count() as f64 * 0.01
}

pub fn quote(play: f64) -> (u32, u32, u32) {
    let now = play as u64;
    let i = ((now / 60) % QUOTES.len() as u64) as usize;
    (
        QUOTES[i],
        QUOTES[(i + 1) % QUOTES.len()],
        60 - (now % 60) as u32,
    )
}

pub fn stock(s: &GameState, i: usize) -> u32 {
    let Some(c) = s.regions.get(i).filter(|c| c.connected) else {
        return 0;
    };
    (((s.play_secs - c.since) / BATCH_SECS) as u32).min(capacity(s))
}

pub fn proceeds(s: &GameState, i: usize) -> f64 {
    REGIONS.get(i).map_or(0., |r| {
        r.base_export * stock(s, i) as f64 * quote(s.play_secs).0 as f64 / 100.
    })
}

/// Reject stale quotes, e.g. a tap delivered as the price changes.
pub fn sell(s: &mut GameState, i: usize, displayed: u32) -> bool {
    let amount = proceeds(s, i);
    if amount <= 0. || displayed != quote(s.play_secs).0 {
        return false;
    }
    let elapsed = s.play_secs - s.regions[i].since;
    let partial = if elapsed >= BATCH_SECS * capacity(s) as f64 {
        0.
    } else {
        elapsed % BATCH_SECS
    };
    s.regions[i].since = s.play_secs - partial;
    s.cash = add_money(s.cash, amount);
    s.lifetime_earned = add_money(s.lifetime_earned, amount);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::math::{apply_offline, revenue_per_cycle};

    #[test]
    fn expansion_requires_capacity_crew_and_cash_and_charges_once() {
        let mut s = GameState {
            cash: 2500.,
            ..Default::default()
        };
        assert!(!connect(&mut s, 0));
        s.tiers[1].owned = 5;
        assert!(!connect(&mut s, 0));
        s.tiers[0].automated = true;
        s.cash = 2499.;
        assert!(!connect(&mut s, 0));
        s.cash = 2500.;
        assert!(connect(&mut s, 0));
        assert_eq!(s.cash, 0.);
        assert_eq!(revenue_per_cycle(&s, 0), 1.01);
        s.cash = 2500.;
        assert!(!connect(&mut s, 0));
        assert_eq!(s.cash, 2500.);
        assert!(!connect(&mut s, 99));
        let earned = apply_offline(&mut s, 60.);
        assert_eq!(earned, 101.);
        assert_eq!(stock(&s, 0), 0);
    }

    #[test]
    fn exports_follow_price_clock_cap_and_preserve_partial_batches() {
        let mut s = GameState::default();
        s.regions[0].connected = true;
        s.play_secs = 29.9;
        assert!(!sell(&mut s, 0, 100));
        s.play_secs = 45.;
        assert!(sell(&mut s, 0, 100));
        assert_eq!(s.cash, 400.);
        assert!(!sell(&mut s, 0, 100));
        s.play_secs = 60.;
        assert_eq!(stock(&s, 0), 1);
        assert_eq!(quote(60.), (75, 125, 60));
        assert!(!sell(&mut s, 0, 100));
        assert_eq!(proceeds(&s, 0), 300.);
        s.play_secs = 225.;
        assert_eq!(stock(&s, 0), 4);
        assert!(sell(&mut s, 0, 160));
        assert_eq!(s.cash, 2960.);
        assert_eq!(s.lifetime_earned, s.cash);
        s.play_secs = 240.;
        assert_eq!(stock(&s, 0), 0);
        assert_eq!(quote(240.), (100, 75, 60));
    }
}
