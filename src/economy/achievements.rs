//! All counters are monotonic in a game. Deriving the awards from the saved
//! grid also credits older saves and makes repeated loads idempotent.
//! Prestige banks the best value of each counter before clearing the grid.
use super::{
    data::{TIER_COUNT, UPGRADE_COUNT},
    model::GameState,
};

#[derive(Clone, Copy)]
enum Goal {
    Units,
    Tiers,
    Crew,
    Research,
    Minimum,
}

#[derive(Clone, Copy)]
pub struct Award {
    pub name: &'static str,
    pub description: &'static str,
    pub target: u32,
    goal: Goal,
}

const fn award(name: &'static str, description: &'static str, goal: Goal, target: u32) -> Award {
    Award {
        name,
        description,
        goal,
        target,
    }
}

pub const AWARDS: [Award; 10] = [
    award("Power block", "Build 25 units", Goal::Units, 25),
    award("Diverse supply", "Open 3 tiers", Goal::Tiers, 3),
    award("Shift change", "Hire 2 operators", Goal::Crew, 2),
    award("Retrofit", "Buy 4 upgrades", Goal::Research, 4),
    award("City lights", "Build 250 units", Goal::Units, 250),
    award("Regional utility", "Open 6 tiers", Goal::Tiers, 6),
    award(
        "Fusion age",
        "Open every tier",
        Goal::Tiers,
        TIER_COUNT as u32,
    ),
    award(
        "Around the clock",
        "Hire every operator",
        Goal::Crew,
        TIER_COUNT as u32,
    ),
    award(
        "State of the art",
        "Buy every upgrade",
        Goal::Research,
        UPGRADE_COUNT as u32,
    ),
    award(
        "National grid",
        "Build 100 of each tier",
        Goal::Minimum,
        100,
    ),
];

#[derive(Default, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Progress {
    units: u32,
    tiers: u32,
    crew: u32,
    research: u32,
    minimum: u32,
}

impl Progress {
    pub fn from_game(s: &GameState) -> Self {
        let mut p = Self {
            minimum: if s.tiers.len() >= TIER_COUNT {
                u32::MAX
            } else {
                0
            },
            research: s.upgrades.iter().filter(|&&b| b).count() as u32,
            ..Self::default()
        };
        for t in &s.tiers {
            p.units = p.units.saturating_add(t.owned);
            p.tiers += u32::from(t.owned > 0);
            p.crew += u32::from(t.automated);
            p.minimum = p.minimum.min(t.owned);
        }
        let best = s.records;
        Self {
            units: p.units.max(best.units),
            tiers: p.tiers.max(best.tiers),
            crew: p.crew.max(best.crew),
            research: p.research.max(best.research),
            minimum: p.minimum.max(best.minimum),
        }
    }

    pub fn value(self, award: Award) -> u32 {
        let n = match award.goal {
            Goal::Units => self.units,
            Goal::Tiers => self.tiers,
            Goal::Crew => self.crew,
            Goal::Research => self.research,
            Goal::Minimum => self.minimum,
        };
        n.min(award.target)
    }

    pub fn earned(self, award: Award) -> bool {
        self.value(award) == award.target
    }

    /// Each achievement adds one percentage point to the same global bonus.
    pub fn bonus_percent(self) -> usize {
        AWARDS.iter().filter(|&&a| self.earned(a)).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::math::{advance, apply_offline, revenue_per_cycle, start_cycle};

    #[test]
    fn each_threshold_is_inclusive_and_progress_caps() {
        for a in AWARDS {
            let mut p = Progress::default();
            assert!(!p.earned(a));
            for n in [a.target - 1, a.target, u32::MAX] {
                match a.goal {
                    Goal::Units => p.units = n,
                    Goal::Tiers => p.tiers = n,
                    Goal::Crew => p.crew = n,
                    Goal::Research => p.research = n,
                    Goal::Minimum => p.minimum = n,
                }
                assert_eq!(p.earned(a), n >= a.target);
                assert_eq!(p.value(a), n.min(a.target));
            }
        }
    }

    #[test]
    fn rewards_stack_across_manual_automated_and_offline_play() {
        let mut s = GameState::default();
        s.tiers[0].owned = 24;
        s.tiers[1].owned = 1;
        assert_eq!(Progress::from_game(&s).bonus_percent(), 1);
        assert!(start_cycle(&mut s, 0));
        assert!((advance(&mut s, 1.0)[0].amount - 24.0 * 1.01).abs() < 1e-9);
        s.tiers[0].automated = true;
        s.tiers[1].automated = true;
        assert_eq!(Progress::from_game(&s).bonus_percent(), 2);
        assert_eq!(revenue_per_cycle(&s, 0), 24.0 * 1.02);
        let mut offline = s.clone();
        advance(&mut s, 60.);
        apply_offline(&mut offline, 60.);
        assert!((offline.cash - s.cash).abs() < 1e-6);
        for t in &mut s.tiers {
            t.owned = 100;
            t.automated = true;
        }
        s.upgrades.fill(true);
        assert_eq!(Progress::from_game(&s).bonus_percent(), AWARDS.len());
    }
}
