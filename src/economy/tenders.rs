//! Export tenders: the repeatable goal after the contract campaign. Each one takes the same
//! number of lots from every region at twice the par price and permanently adds to all profits.
//! Orders outgrow the starting stores, so the Orbital Solar stages open the later ones.
use super::{
    contracts::CAMPAIGN,
    markets::{self, REGIONS},
    math::add_money,
    model::GameState,
};

/// Paid against the par price. The best open-market quote is 160.
pub const PRICE: u32 = 200;
/// Each tender adds [`STEP_PERCENT`] to all profits up to this many. Later ones still pay cash and research.
pub const RATED: u32 = 60;
pub const STEP_PERCENT: f64 = 0.5;
/// Tenders per research point.
pub const PER_POINT: u32 = 5;
/// (tenders delivered before this step, lots per region).
const SIZES: [(u32, u32); 4] = [(0, 4), (10, 6), (25, 8), (45, 10)];

pub fn size(delivered: u32) -> u32 {
    SIZES
        .iter()
        .rev()
        .find(|&&(from, _)| delivered >= from)
        .map_or(SIZES[0].1, |&(_, lots)| lots)
}

pub fn bonus_percent(s: &GameState) -> f64 {
    f64::from(s.tenders.min(RATED)) * STEP_PERCENT
}

/// Share (0 to 1) of the income-indexed export price this utility can ask for. It starts
/// with the first tender and is complete after ten, which keeps the first hour's pacing.
pub fn standing(s: &GameState) -> f64 {
    if s.contracts < CAMPAIGN.len() {
        0.
    } else {
        f64::from(s.tenders.saturating_add(1).min(10)) / 10.
    }
}

/// Offered once the campaign is paid and this grid reaches every region.
pub fn open(s: &GameState) -> bool {
    s.contracts >= CAMPAIGN.len() && s.regions.iter().all(|r| r.connected)
}

/// The next order needs more storage than this utility has built.
pub fn needs_storage(s: &GameState) -> bool {
    size(s.tenders) > markets::capacity(s)
}

/// Lots ready in the region that is furthest behind.
pub fn stocked(s: &GameState) -> u32 {
    (0..REGIONS.len())
        .map(|i| markets::stock(s, i))
        .min()
        .unwrap_or(0)
        .min(size(s.tenders))
}

pub fn reward(s: &GameState) -> f64 {
    let lots = f64::from(size(s.tenders));
    let par: f64 = (0..REGIONS.len()).map(|i| markets::lot_value(s, i)).sum();
    (par * lots * f64::from(PRICE) / 100.).min(f64::MAX)
}

pub fn ready(s: &GameState) -> bool {
    open(s) && stocked(s) == size(s.tenders)
}

/// `id` is the number of tenders delivered when the button was drawn, so a repeated tap
/// can never deliver the next order.
pub fn deliver(s: &mut GameState, id: u32) -> bool {
    if s.tenders != id || !ready(s) {
        return false;
    }
    let (pay, lots) = (reward(s), size(s.tenders));
    for i in 0..REGIONS.len() {
        markets::take(s, i, lots);
    }
    s.cash = add_money(s.cash, pay);
    s.lifetime_earned = add_money(s.lifetime_earned, pay);
    s.tenders = s.tenders.saturating_add(1);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{math::revenue_per_cycle, prestige, research};

    fn utility() -> GameState {
        let mut s = GameState {
            contracts: CAMPAIGN.len(),
            ..Default::default()
        };
        for r in &mut s.regions {
            r.connected = true;
        }
        s
    }

    #[test]
    fn delivery_takes_equal_lots_pays_once_and_beats_the_peak_quote() {
        let mut s = utility();
        s.play_secs = 119.;
        assert!(!deliver(&mut s, 0));
        s.play_secs = 130.;
        let par: f64 = REGIONS.iter().map(|r| r.base_export * 4.).sum();
        assert_eq!(reward(&s), par * 2.);
        const { assert!(PRICE > 160) };
        assert!(!deliver(&mut s, 1));
        assert!(deliver(&mut s, 0));
        assert!(!deliver(&mut s, 0) && !deliver(&mut s, 1));
        assert_eq!((s.cash, s.lifetime_earned), (par * 2., par * 2.));
        // A full store had stopped loading, so the next lot takes a whole batch.
        s.play_secs = 159.;
        assert_eq!(markets::stock(&s, 0), 0);
        s.play_secs = 160.;
        assert_eq!(markets::stock(&s, 0), 1);
        assert_eq!(revenue_per_cycle(&s, 0), 1.03 * 1.005);
    }

    #[test]
    fn tender_needs_the_campaign_and_every_region() {
        let mut s = utility();
        s.play_secs = 1000.;
        s.regions[2].connected = false;
        assert!(!deliver(&mut s, 0));
        s.regions[2].connected = true;
        s.contracts -= 1;
        assert!(!deliver(&mut s, 0));
        s.contracts += 1;
        assert!(deliver(&mut s, 0));
    }

    #[test]
    fn later_orders_wait_for_orbital_storage() {
        let mut s = utility();
        s.tenders = 10;
        s.play_secs = 1e6;
        assert!(needs_storage(&s) && !ready(&s));
        s.orbital_stage = 1;
        assert!(!needs_storage(&s) && deliver(&mut s, 10));
        // Every order fits in the finished network.
        s.orbital_stage = super::super::orbital::STAGES.len();
        for n in [24, 25, 44, 45, u32::MAX] {
            s.tenders = n;
            assert!(!needs_storage(&s));
        }
        assert_eq!(bonus_percent(&s), 30.);
    }

    #[test]
    fn rating_and_research_survive_a_new_grid() {
        let mut s = utility();
        s.research = 63;
        s.tenders = 4;
        assert_eq!(research::points(&s), 0);
        s.tenders = 5;
        assert_eq!(research::points(&s), 1);
        s.lifetime_earned = 1e15;
        let fresh = prestige::restart(&s).unwrap();
        assert_eq!(fresh.tenders, 5);
        assert_eq!(research::points(&fresh), 1);
        assert!(!open(&fresh));
        // A damaged save cannot hold a rating without the campaign.
        s.contracts = 3;
        s.normalize();
        assert_eq!(s.tenders, 0);
    }

    #[test]
    fn late_technologies_change_their_rules() {
        use crate::economy::{data::OFFLINE_CAP_SECS, demand, math};
        let mut s = utility();
        s.play_secs = 24.;
        assert_eq!(markets::stock(&s, 0), 0);
        assert_eq!(math::offline_cap_secs(&s), OFFLINE_CAP_SECS);
        assert_eq!(demand::bonus_secs(&s), 9);
        s.tenders = 25;
        for id in [0, 1, 2, 3, 4, 5, 6, 7, 8] {
            assert!(research::learn(&mut s, id), "technology {id}");
        }
        assert_eq!(research::points(&s), 0);
        assert_eq!(markets::stock(&s, 0), 1);
        assert_eq!(math::offline_cap_secs(&s), 1.5 * OFFLINE_CAP_SECS);
        assert_eq!(demand::bonus_secs(&s), 18);
        s.normalize();
        assert!(research::learned(&s, research::DEMAND_DESK));
    }
}
