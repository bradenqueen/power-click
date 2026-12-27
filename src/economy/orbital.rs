//! A permanent post-Fusion construction project. Credits spent are derived
//! from completed stages, never subtracted from prestige entitlement.
use super::{contracts::CAMPAIGN, markets, model::GameState, prestige::ACTIVE_LIMIT};

pub struct Stage {
    pub name: &'static str,
    pub cash: f64,
    pub credits: u32,
}

// Costs are part of save semantics. Append stages, don't reprice completed ones.
pub const STAGES: [Stage; 3] = [
    Stage {
        name: "Launch complex",
        cash: 1e15,
        credits: 0,
    },
    Stage {
        name: "Collector array",
        cash: 2e17,
        credits: 1500,
    },
    Stage {
        name: "Orbital relay",
        cash: 8e17,
        credits: 5000,
    },
];

pub fn reserve(s: &GameState) -> u32 {
    let used: u32 = STAGES.iter().take(s.orbital_stage).map(|p| p.credits).sum();
    s.credits.saturating_sub(ACTIVE_LIMIT + used)
}

pub fn normalize(s: &mut GameState) {
    if s.contracts < CAMPAIGN.len() {
        s.orbital_stage = 0;
        return;
    }
    let mut available = s.credits.saturating_sub(ACTIVE_LIMIT);
    s.orbital_stage = STAGES
        .iter()
        .take(s.orbital_stage)
        .take_while(|p| {
            if p.credits > available {
                return false;
            }
            available -= p.credits;
            true
        })
        .count();
}

pub fn grid_ready(s: &GameState) -> bool {
    s.contracts == CAMPAIGN.len()
        && s.upgrades.iter().all(|&b| b)
        && s.tiers.iter().all(|t| t.owned >= 100)
}

pub fn ready(s: &GameState) -> bool {
    STAGES.get(s.orbital_stage).is_some_and(|stage| {
        s.cash >= stage.cash
            && reserve(s) >= stage.credits
            && grid_ready(s)
            && (0..markets::REGIONS.len()).all(|i| markets::stock(s, i) == markets::capacity(s))
    })
}

/// The caller must identify the stage that was quoted. A launch consumes
/// every stored lot, so the new capacity starts empty even after a long wait.
pub fn build(s: &mut GameState, stage: usize) -> bool {
    if s.orbital_stage != stage || !ready(s) {
        return false;
    }
    s.cash -= STAGES[stage].cash;
    for region in &mut s.regions {
        region.since = s.play_secs;
    }
    s.orbital_stage += 1;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::prestige;
    #[test]
    fn launch_requires_the_whole_grid_and_never_spends_active_credits() {
        let mut s = GameState {
            contracts: CAMPAIGN.len(),
            credits: 6600,
            cash: 1e19,
            play_secs: 1000.,
            ..Default::default()
        };
        s.upgrades.fill(true);
        for t in &mut s.tiers {
            t.owned = 100;
        }
        for r in &mut s.regions {
            r.connected = true;
        }
        s.tiers[8].owned = 99;
        assert!(!build(&mut s, 0));
        s.tiers[8].owned = 100;
        for (i, stage) in STAGES.iter().enumerate() {
            let cash = s.cash;
            s.cash = stage.cash.next_down();
            assert!(!build(&mut s, i));
            s.cash = cash;
            let before = reserve(&s);
            assert!(build(&mut s, i));
            assert_eq!(s.cash, cash - stage.cash);
            assert_eq!(reserve(&s), before - stage.credits);
            assert_eq!(markets::stock(&s, 0), 0);
            assert!(!build(&mut s, i));
            assert!(!ready(&s));
            s.play_secs += 600.;
        }
        assert_eq!(reserve(&s), 0);
        assert_eq!(markets::capacity(&s), 10);
        assert_eq!(prestige::bonus_percent(s.credits), 200);
        assert!(!build(&mut s, 3));
        s.lifetime_earned = 1e20;
        let next = prestige::restart(&s).unwrap();
        assert_eq!(next.orbital_stage, 3);
        assert_eq!(reserve(&next), next.credits - 6600);
        assert_eq!(prestige::available(&next), 0);
    }
}
