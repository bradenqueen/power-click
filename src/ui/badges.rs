//! A dot on each tab whose page has something to buy, claim or sell right now.
use super::{side_panel::Tab, theme::*, widgets::set_display};
use crate::economy::{
    Game,
    contracts::CAMPAIGN,
    data::{TIERS, UPGRADES},
    markets::{self, REGIONS},
    model::GameState,
    orbital, prestige, research, tenders,
};
use bevy::picking::Pickable;
use bevy::prelude::*;

#[derive(Component)]
pub struct TabBadge(pub Tab);

/// Suggest a first reset only once it buys the whole profit bonus.
const FIRST_RESET: u32 = prestige::ACTIVE_LIMIT;

pub fn wants_attention(s: &GameState, tab: Tab) -> bool {
    match tab {
        Tab::Upgrades => {
            UPGRADES
                .iter()
                .zip(&s.upgrades)
                .any(|(u, &bought)| !bought && s.cash >= u.cost)
                || (0..research::TECH.len()).any(|i| research::can_learn(s, i))
        }
        Tab::Operators => s
            .tiers
            .iter()
            .zip(&TIERS)
            .any(|(t, def)| t.owned > 0 && !t.automated && s.cash >= def.operator_cost),
        Tab::Market => {
            // With a tender open the full stores are waiting for it, not for a sale.
            let filling = tenders::open(s) && !tenders::needs_storage(s);
            tenders::ready(s)
                || (0..REGIONS.len()).any(|i| {
                    if s.regions[i].connected {
                        !filling && markets::stock(s, i) == markets::capacity(s)
                    } else {
                        markets::qualifies(s, i) && s.cash >= REGIONS[i].price
                    }
                })
        }
        Tab::Stats => {
            CAMPAIGN
                .get(s.contracts)
                .map_or_else(|| orbital::ready(s), |job| job.progress(s) == job.target)
                || prestige::available(s) >= s.credits.max(FIRST_RESET)
        }
        Tab::Sync => false,
    }
}

/// Child of a tab button.
pub fn spawn(p: &mut ChildSpawnerCommands, tab: Tab, top: f32, right: Val) {
    p.spawn((
        TabBadge(tab),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            top: px(top),
            right,
            width: px(10),
            height: px(10),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(MONEY),
        BorderColor::all(BG_1),
        Pickable::IGNORE,
    ));
}

pub fn sync(game: Res<Game>, mut badges: Query<(&TabBadge, &mut Node)>) {
    for (b, mut node) in &mut badges {
        set_display(&mut node, wants_attention(&game.0, b.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badges_follow_what_the_player_can_do() {
        let on = |s: &GameState| {
            [Tab::Upgrades, Tab::Operators, Tab::Market, Tab::Stats].map(|t| wants_attention(s, t))
        };
        let mut s = GameState::default();
        assert_eq!(on(&s), [false; 4]);
        s.tiers[0].owned = 5; // first contract
        s.cash = TIERS[0].operator_cost;
        assert_eq!(on(&s), [false, true, false, true]);
        s.tiers[0].automated = true;
        s.contracts = 1;
        assert_eq!(on(&s), [true, false, false, false]); // a research point
        s.research = 1;
        s.cash = 0.;
        s.regions[0].connected = true;
        s.play_secs = 119.;
        assert_eq!(on(&s), [false; 4]);
        s.play_secs = 120.;
        assert_eq!(on(&s), [false, false, true, false]);
    }

    #[test]
    fn reset_is_suggested_for_a_full_bonus_or_a_doubling() {
        let mut s = GameState {
            lifetime_earned: 1e14,
            ..Default::default()
        };
        assert!(!wants_attention(&s, Tab::Stats));
        s.lifetime_earned = 1e15;
        assert!(wants_attention(&s, Tab::Stats));
        s.credits = 150;
        assert!(!wants_attention(&s, Tab::Stats));
        s.lifetime_earned = 4e15;
        assert!(wants_attention(&s, Tab::Stats));
    }
}
