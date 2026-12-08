//! Pure economy formulas (Bevy-free). PLAN.md §5.1, §4.4. Owned by A1.
use super::data::*;
use super::model::*;

/// Cost of the next unit; f64::INFINITY on overflow.
pub fn unit_cost(tier: usize, owned: u32) -> f64 {
    todo!()
}
pub fn bulk_cost(tier: usize, owned: u32, k: u32) -> f64 {
    todo!()
}
pub fn max_affordable(tier: usize, owned: u32, cash: f64) -> u32 {
    todo!()
}
/// From s.buy_mode; Max -> max(k_max, 1) for display.
pub fn buy_quantity(s: &GameState, tier: usize) -> u32 {
    todo!()
}
pub fn speed_milestones(owned: u32) -> u32 {
    todo!()
}
pub fn revenue_milestones(owned: u32) -> u32 {
    todo!()
}
pub fn global_milestones(s: &GameState) -> u32 {
    todo!()
}
/// For "next 50 -> speed x2".
pub fn next_milestone(owned: u32) -> Option<(u32, Milestone)> {
    todo!()
}
pub fn cycle_secs(tier: usize, owned: u32) -> f64 {
    todo!()
}
pub fn revenue_per_cycle(s: &GameState, tier: usize) -> f64 {
    todo!()
}
/// revenue_per_cycle / cycle_secs
pub fn income_per_sec(s: &GameState, tier: usize) -> f64 {
    todo!()
}
/// Automated tiers only.
pub fn total_income(s: &GameState) -> f64 {
    todo!()
}
/// automated && cycle < CONTINUOUS_CYCLE_SECS
pub fn is_continuous(s: &GameState, tier: usize) -> bool {
    todo!()
}
pub fn tier_view(s: &GameState, tier: usize) -> TierView {
    todo!()
}
/// Closed form, any dt >= 0.
pub fn advance(s: &mut GameState, dt: f64) -> [Payout; TIER_COUNT] {
    todo!()
}
pub fn start_cycle(s: &mut GameState, tier: usize) -> bool {
    todo!()
}
pub fn try_buy(s: &mut GameState, tier: usize) -> Option<BuyOutcome> {
    todo!()
}
/// Requires owned >= 1.
pub fn try_hire(s: &mut GameState, tier: usize) -> bool {
    todo!()
}
pub fn try_upgrade(s: &mut GameState, id: usize) -> bool {
    todo!()
}
/// Clamps secs to [0, OFFLINE_CAP_SECS]; returns earned.
pub fn apply_offline(s: &mut GameState, secs: f64) -> f64 {
    todo!()
}
