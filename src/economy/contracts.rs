//! The saved cursor points to the first unpaid job. Append new jobs in order.
use super::{math::add_money, model::GameState};
use Objective::*;

#[derive(Clone, Copy)]
enum Objective {
    Build(usize),
    Crew,
    Upgrades,
    EveryTier,
}

pub struct Contract {
    pub client: &'static str,
    pub task: &'static str,
    objective: Objective,
    pub target: u32,
    pub reward: f64,
}

const fn job(
    client: &'static str,
    task: &'static str,
    objective: Objective,
    target: u32,
    reward: f64,
) -> Contract {
    Contract {
        client,
        task,
        objective,
        target,
        reward,
    }
}

pub const CAMPAIGN: [Contract; 10] = [
    job(
        "School district",
        "Build 5 Rooftop Solar units",
        Build(0),
        5,
        25.,
    ),
    job(
        "Emergency backup",
        "Build 2 Diesel Generators",
        Build(1),
        2,
        100.,
    ),
    job("Night shift", "Hire an operator", Crew, 1, 300.),
    job("Community solar", "Build 3 Solar Farms", Build(2), 3, 1500.),
    job("Efficiency audit", "Buy 2 upgrades", Upgrades, 2, 20e3),
    job("Reservoir supply", "Build 5 Hydro Dams", Build(4), 5, 500e3),
    job("Industrial park", "Hire 6 operators", Crew, 6, 50e6),
    job(
        "Interstate link",
        "Build 3 Transmission Networks",
        Build(7),
        3,
        2e9,
    ),
    job("Plasma lab", "Build 5 Fusion Reactors", Build(8), 5, 80e9),
    job(
        "Universal service",
        "Build 25 units of every tier",
        EveryTier,
        25,
        1e12,
    ),
];

impl Contract {
    pub fn progress(&self, s: &GameState) -> u32 {
        match self.objective {
            Build(i) => s.tiers.get(i).map_or(0, |t| t.owned),
            Crew => s.tiers.iter().filter(|t| t.automated).count() as u32,
            Upgrades => s.upgrades.iter().filter(|&&b| b).count() as u32,
            EveryTier => s.tiers.iter().map(|t| t.owned).min().unwrap_or(0),
        }
        .min(self.target)
    }
}

/// Validate the displayed job as well as its requirements. Repeated inputs
/// for the same card must never pay twice or claim an unseen successor.
pub fn claim(s: &mut GameState, index: usize) -> bool {
    let Some(job) = CAMPAIGN.get(index) else {
        return false;
    };
    if s.contracts != index || job.progress(s) < job.target {
        return false;
    }
    s.cash = add_money(s.cash, job.reward);
    s.lifetime_earned = add_money(s.lifetime_earned, job.reward);
    s.contracts += 1;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn campaign_rejects_early_stale_and_repeated_claims() {
        let mut s = GameState::default();
        assert!(!claim(&mut s, 0));
        assert_eq!(s.cash, 0.);
        for t in &mut s.tiers {
            t.owned = 25;
            t.automated = true;
        }
        s.upgrades.fill(true);
        let mut expected = 0.;
        for (i, job) in CAMPAIGN.iter().enumerate() {
            assert!(!claim(&mut s, i + 1));
            assert!(claim(&mut s, i));
            assert!(!claim(&mut s, i));
            expected += job.reward;
            assert_eq!(s.cash, expected);
            assert_eq!(s.lifetime_earned, expected);
            s = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        }
        assert!(!claim(&mut s, CAMPAIGN.len()));
    }
}
