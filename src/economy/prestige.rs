//! Carbon Credits (PLAN §15). Credits are cumulative entitlement, not a
//! repeatable grant for the same lifetime earnings.
use super::{achievements::Progress, model::GameState};

/// Keep the first 100 credits productive. Further credits fund orbital projects.
pub const ACTIVE_LIMIT: u32 = 100;

pub fn bonus_percent(credits: u32) -> u32 {
    credits.min(ACTIVE_LIMIT) * 2
}

pub fn entitlement(lifetime: f64) -> u32 {
    (150. * (lifetime / 1e15).sqrt()).floor() as u32
}

pub fn available(s: &GameState) -> u32 {
    entitlement(s.lifetime_earned).saturating_sub(s.credits)
}

pub fn next_target(s: &GameState) -> f64 {
    1e15 * ((s.credits as f64 + 1.) / 150.).powi(2)
}

pub fn restart(s: &GameState) -> Option<GameState> {
    if available(s) == 0 {
        return None;
    }
    Some(GameState {
        credits: entitlement(s.lifetime_earned),
        orbital_stage: s.orbital_stage,
        last_order: s.last_order,
        tenders: s.tenders,
        autosave_secs: s.autosave_secs,
        records: Progress::from_game(s),
        contracts: s.contracts,
        research: s.research,
        lifetime_earned: s.lifetime_earned,
        play_secs: s.play_secs,
        last_seen_unix: s.last_seen_unix,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::math::revenue_per_cycle;

    #[test]
    fn credits_are_incremental_and_reset_keeps_permanent_progress() {
        let mut s = GameState::default();
        assert!(restart(&s).is_none());
        assert_eq!(entitlement(44e9), 0);
        assert_eq!(entitlement(45e9), 1);
        s.lifetime_earned = 1e15;
        s.cash = 3e6;
        s.tiers[0].owned = 100;
        s.tiers[0].automated = true;
        s.upgrades[0] = true;
        s.regions[0].connected = true;
        s.play_secs = 600.;
        s.contracts = 2;
        s.research = 1;
        let mut fresh = restart(&s).unwrap();
        assert_eq!(fresh.credits, 150);
        assert_eq!(fresh.cash, 0.);
        assert_eq!(fresh.tiers, GameState::default().tiers);
        assert!(!fresh.regions[0].connected);
        assert!(!fresh.upgrades[0]);
        assert_eq!(fresh.play_secs, 600.);
        assert_eq!(fresh.contracts, 2);
        assert_eq!(fresh.research, 1);
        assert_eq!(Progress::from_game(&fresh).bonus_percent(), 1);
        assert_eq!(revenue_per_cycle(&fresh, 0), 1.05 * 3. * 1.01);
        assert!(restart(&fresh).is_none());
        fresh.lifetime_earned = 4e15;
        assert_eq!(available(&fresh), 150);
        let again = restart(&fresh).unwrap();
        assert_eq!(again.credits, 300);
        assert_eq!(Progress::from_game(&again).bonus_percent(), 1);
    }
}
