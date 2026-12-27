//! A utility can accept one short-notice order per active-play window.
//! Paying the extra production upfront keeps idle production independent
//! of frame rate and prevents away-time boosts leaking beyond the offer.
use super::{
    math::{add_money, total_income},
    model::GameState,
    research,
};

pub const PERIOD: u64 = 180;
/// Seconds of automated income paid by one order.
pub fn bonus_secs(s: &GameState) -> u64 {
    if research::learned(s, research::DEMAND_DESK) {
        18
    } else {
        9
    }
}
const DURATION: u64 = 30;
const EVENTS: [&str; 3] = ["Heatwave", "Night market", "Cold snap"];

pub struct Offer {
    pub id: u64,
    pub name: &'static str,
    pub left: u64,
    pub bonus: f64,
}

pub fn offer(s: &GameState) -> Option<Offer> {
    let now = s.play_secs as u64;
    let id = now / PERIOD;
    if id == 0 || id <= s.last_order || now % PERIOD >= DURATION {
        return None;
    }
    let income = total_income(s);
    if income <= 0. {
        return None;
    }
    Some(Offer {
        id,
        name: EVENTS[((id - 1) % EVENTS.len() as u64) as usize],
        left: DURATION - now % PERIOD,
        bonus: (income * bonus_secs(s) as f64).min(f64::MAX),
    })
}

pub fn accept(s: &mut GameState, id: u64) -> bool {
    let Some(o) = offer(s).filter(|o| o.id == id) else {
        return false;
    };
    s.last_order = id;
    s.cash = add_money(s.cash, o.bonus);
    s.lifetime_earned = add_money(s.lifetime_earned, o.bonus);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::math::apply_offline;

    #[test]
    fn order_needs_automation_and_cannot_repeat_or_pay_after_expiry() {
        let mut s = GameState {
            play_secs: 180.,
            ..Default::default()
        };
        assert!(offer(&s).is_none());
        s.tiers[0].automated = true;
        assert_eq!(offer(&s).unwrap().left, 30);
        assert!(accept(&mut s, 1));
        assert_eq!(s.cash, 15.);
        assert_eq!(s.lifetime_earned, s.cash);
        s = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert!(!accept(&mut s, 1));
        s.play_secs = 360.;
        assert!(!accept(&mut s, 1));
        assert_eq!(offer(&s).unwrap().name, "Night market");
        s.play_secs = 390.;
        assert!(!accept(&mut s, 2));
        apply_offline(&mut s, 7200.);
        assert!(offer(&s).is_none());
        assert_eq!(s.last_order, 1);
    }
}
