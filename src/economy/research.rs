//! Contract completions fund a finite technology tree. Bit positions are saved
//! IDs. Keep prerequisites earlier in this list and append new IDs at the end.
use super::model::GameState;

pub struct Tech {
    pub name: &'static str,
    pub effect: &'static str,
    pub cost: usize,
    pub parents: &'static [usize],
}

pub const TECH: [Tech; 6] = [
    Tech {
        name: "Field kits",
        effect: "+25% manual profit",
        cost: 1,
        parents: &[],
    },
    Tech {
        name: "Smart relays",
        effect: "+10% auto profit",
        cost: 1,
        parents: &[],
    },
    Tech {
        name: "Local storage",
        effect: "+20% tiers 1–3",
        cost: 2,
        parents: &[0],
    },
    Tech {
        name: "Load balancing",
        effect: "+20% tiers 4–6",
        cost: 2,
        parents: &[1],
    },
    Tech {
        name: "Superconductors",
        effect: "+20% tiers 7–9",
        cost: 2,
        parents: &[2, 3],
    },
    Tech {
        name: "Unified dispatch",
        effect: "+15% all profits",
        cost: 2,
        parents: &[4],
    },
];

pub fn learned(s: &GameState, id: usize) -> bool {
    id < TECH.len() && s.research & (1 << id) != 0
}

pub fn points(s: &GameState) -> usize {
    let spent: usize = TECH
        .iter()
        .enumerate()
        .filter(|(i, _)| learned(s, *i))
        .map(|(_, t)| t.cost)
        .sum();
    s.contracts.saturating_sub(spent)
}

pub fn can_learn(s: &GameState, id: usize) -> bool {
    TECH.get(id).is_some_and(|t| {
        !learned(s, id) && t.parents.iter().all(|&p| learned(s, p)) && points(s) >= t.cost
    })
}

pub fn learn(s: &mut GameState, id: usize) -> bool {
    if !can_learn(s, id) {
        return false;
    }
    s.research |= 1 << id;
    true
}

pub fn normalize(s: &mut GameState) {
    let saved = std::mem::take(&mut s.research);
    for id in 0..TECH.len() {
        if saved & (1 << id) != 0 {
            learn(s, id);
        }
    }
}

pub fn multiplier(s: &GameState, tier: usize) -> f64 {
    let mut bonus = 0;
    if s.tiers[tier].automated {
        if learned(s, 1) {
            bonus += 10;
        }
    } else if learned(s, 0) {
        bonus += 25;
    }
    if learned(s, 2 + tier / 3) {
        bonus += 20;
    }
    if learned(s, 5) {
        bonus += 15;
    }
    1. + bonus as f64 / 100.
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{contracts::CAMPAIGN, math::revenue_per_cycle};

    #[test]
    fn research_is_gated_and_fully_fundable() {
        let mut s = GameState::default();
        assert!(!learn(&mut s, 0));
        s.contracts = 1;
        assert!(learn(&mut s, 1));
        assert!(!learn(&mut s, 1));
        assert!(!learn(&mut s, 0));
        s.contracts = CAMPAIGN.len();
        assert!(!learn(&mut s, 2));
        assert!(!learn(&mut s, 4));
        assert!(learn(&mut s, 3));
        assert!(!learn(&mut s, 4));
        for i in [0, 2, 4, 5] {
            assert!(learn(&mut s, i));
        }
        assert_eq!(points(&s), 0);
        s.normalize();
        assert!(learned(&s, 5));
        assert_eq!(revenue_per_cycle(&s, 0), 1.60);
        s.tiers[0].automated = true;
        assert_eq!(revenue_per_cycle(&s, 0), 1.45);
    }

    #[test]
    fn malformed_tree_loses_unfunded_or_orphan_nodes() {
        let mut s = GameState {
            contracts: 2,
            research: u16::MAX,
            ..Default::default()
        };
        s.normalize();
        assert_eq!(s.research, 3);
        s.research = 1 << 5;
        s.normalize();
        assert_eq!(s.research, 0);
    }
}
