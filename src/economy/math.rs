//! Pure economy formulas (Bevy-free). PLAN.md §5.1, §4.4. Owned by A1.
use super::data::*;
use super::model::*;

/// `r^n` computed as `exp(n * ln r)` (PLAN §5.1).
fn pow(r: f64, n: f64) -> f64 {
    (n * r.ln()).exp()
}

/// Non-finite (or NaN) costs mean "cannot be bought".
fn finite_or_inf(x: f64) -> f64 {
    if x.is_finite() { x } else { f64::INFINITY }
}

/// Adds money without ever producing +inf / NaN.
pub(super) fn add_money(a: f64, b: f64) -> f64 {
    let x = a + b;
    if x.is_finite() { x } else { f64::MAX }
}

/// Clamp a revenue/income value into finite range.
fn finite_or_max(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else if x.is_finite() {
        x
    } else {
        f64::MAX
    }
}

fn owned(s: &GameState, tier: usize) -> u32 {
    s.tiers.get(tier).map_or(0, |t| t.owned)
}

/// Cost of the next unit; f64::INFINITY on overflow.
pub fn unit_cost(tier: usize, owned: u32) -> f64 {
    let Some(d) = TIERS.get(tier) else {
        return f64::INFINITY;
    };
    finite_or_inf(d.base_cost * pow(d.growth, owned as f64))
}

pub fn bulk_cost(tier: usize, owned: u32, k: u32) -> f64 {
    if k == 0 {
        return 0.0;
    }
    if k == 1 {
        return unit_cost(tier, owned);
    }
    let Some(d) = TIERS.get(tier) else {
        return f64::INFINITY;
    };
    // r^k - 1 via exp_m1 for accuracy at small k.
    let geom = (k as f64 * d.growth.ln()).exp_m1() / (d.growth - 1.0);
    finite_or_inf(unit_cost(tier, owned) * geom)
}

pub fn max_affordable(tier: usize, owned: u32, cash: f64) -> u32 {
    let Some(d) = TIERS.get(tier) else {
        return 0;
    };
    if cash.is_nan() || cash <= 0.0 {
        return 0;
    }
    let cash = cash.min(f64::MAX);
    let first = unit_cost(tier, owned);
    if !first.is_finite() || first > cash {
        return 0;
    }
    let limit = u32::MAX - owned;
    let est = ((cash * (d.growth - 1.0) / first).ln_1p() / d.growth.ln()).floor();
    let mut k = if est.is_finite() && est > 0.0 {
        est.min(limit as f64) as u32
    } else {
        0
    };
    // Float-error correction (a few steps at most).
    while k > 0 && bulk_cost(tier, owned, k) > cash {
        k -= 1;
    }
    while k < limit && bulk_cost(tier, owned, k + 1) <= cash {
        k += 1;
    }
    k
}

/// From s.buy_mode; Max -> max(k_max, 1) for display.
pub fn buy_quantity(s: &GameState, tier: usize) -> u32 {
    match s.buy_mode {
        BuyMode::X1 => 1,
        BuyMode::X10 => 10,
        BuyMode::X100 => 100,
        BuyMode::Next => {
            // Keep new tiers accessible at their single-unit unlock price.
            let n = owned(s, tier);
            if n == 0 {
                1
            } else {
                next_milestone(n).map_or(0, |(target, _)| target - n)
            }
        }
        BuyMode::Max => max_affordable(tier, owned(s, tier), s.cash).max(1),
    }
}

pub fn speed_milestones(owned: u32) -> u32 {
    SPEED_MILESTONES.iter().filter(|&&t| owned >= t).count() as u32
}

pub fn revenue_milestones(owned: u32) -> u32 {
    if owned < REVENUE_MILESTONE_START {
        0
    } else {
        (owned - REVENUE_MILESTONE_START) / REVENUE_MILESTONE_STEP + 1
    }
}

pub fn global_milestones(s: &GameState) -> u32 {
    let min = (0..TIER_COUNT).map(|i| owned(s, i)).min().unwrap_or(0);
    GLOBAL_MILESTONES.iter().filter(|&&t| min >= t).count() as u32
}

/// Next revenue-milestone threshold strictly above `owned`.
fn next_revenue_threshold(owned: u32) -> Option<u32> {
    if owned < REVENUE_MILESTONE_START {
        Some(REVENUE_MILESTONE_START)
    } else {
        let n = revenue_milestones(owned);
        REVENUE_MILESTONE_STEP
            .checked_mul(n)
            .and_then(|x| x.checked_add(REVENUE_MILESTONE_START))
    }
}

/// For "next 50 -> speed x2". The returned milestone's `tier` field is 0;
/// use [`next_milestone_for`] to get it filled in.
pub fn next_milestone(owned: u32) -> Option<(u32, Milestone)> {
    next_milestone_for(0, owned)
}

/// Like [`next_milestone`], with the milestone's `tier` set.
pub fn next_milestone_for(tier: usize, owned: u32) -> Option<(u32, Milestone)> {
    if let Some(&at) = SPEED_MILESTONES.iter().find(|&&t| t > owned) {
        return Some((at, Milestone::Speed { tier, at }));
    }
    next_revenue_threshold(owned).map(|at| (at, Milestone::Revenue { tier, at }))
}

/// Previous milestone threshold at or below `owned` (0 if none), for progress bars.
pub fn prev_milestone(owned: u32) -> u32 {
    if owned >= REVENUE_MILESTONE_START {
        REVENUE_MILESTONE_START + (revenue_milestones(owned) - 1) * REVENUE_MILESTONE_STEP
    } else {
        SPEED_MILESTONES
            .iter()
            .rev()
            .find(|&&t| owned >= t)
            .copied()
            .unwrap_or(0)
    }
}

pub fn cycle_secs(tier: usize, owned: u32) -> f64 {
    let Some(d) = TIERS.get(tier) else {
        return f64::INFINITY;
    };
    d.cycle_secs / MILESTONE_FACTOR.powi(speed_milestones(owned) as i32)
}

/// Combined upgrade multiplier for a tier (`3^u_i * 3^u_all`).
pub fn upgrade_multiplier(s: &GameState, tier: usize) -> f64 {
    let n = UPGRADES
        .iter()
        .zip(s.upgrades.iter())
        .filter(|(u, bought)| {
            **bought && (u.target == UpgradeTarget::All || u.target == UpgradeTarget::Tier(tier))
        })
        .count();
    UPGRADE_FACTOR.powi(n as i32)
}

pub fn revenue_per_cycle(s: &GameState, tier: usize) -> f64 {
    let Some(d) = TIERS.get(tier) else {
        return 0.0;
    };
    let n = owned(s, tier);
    if n == 0 {
        return 0.0;
    }
    let m = revenue_milestones(n) as f64;
    let g = global_milestones(s) as f64;
    finite_or_max(
        d.base_revenue
            * n as f64
            * MILESTONE_FACTOR.powf(m + g)
            * upgrade_multiplier(s, tier)
            * super::research::multiplier(s, tier)
            * super::markets::multiplier(s)
            * (1. + super::tenders::bonus_percent(s) / 100.)
            * (1. + super::prestige::bonus_percent(s.credits) as f64 / 100.)
            * (1.0 + super::achievements::Progress::from_game(s).bonus_percent() as f64 / 100.0),
    )
}

/// revenue_per_cycle / cycle_secs
pub fn income_per_sec(s: &GameState, tier: usize) -> f64 {
    let n = owned(s, tier);
    if n == 0 {
        return 0.0;
    }
    finite_or_max(revenue_per_cycle(s, tier) / cycle_secs(tier, n))
}

/// Automated tiers only.
pub fn total_income(s: &GameState) -> f64 {
    let sum: f64 = (0..TIER_COUNT)
        .filter(|&i| s.tiers.get(i).is_some_and(|t| t.automated && t.owned > 0))
        .map(|i| income_per_sec(s, i))
        .sum();
    finite_or_max(sum)
}

/// automated && cycle < CONTINUOUS_CYCLE_SECS
pub fn is_continuous(s: &GameState, tier: usize) -> bool {
    s.tiers.get(tier).is_some_and(|t| {
        t.automated && t.owned > 0 && cycle_secs(tier, t.owned) < CONTINUOUS_CYCLE_SECS
    })
}

pub fn tier_view(s: &GameState, tier: usize) -> TierView {
    if owned(s, tier) > 0 {
        TierView::Owned
    } else if tier == 0 || owned(s, tier - 1) > 0 {
        TierView::Buildable
    } else {
        TierView::Hidden
    }
}

/// Closed form, any dt >= 0. Non-finite or negative dt is treated as 0.
pub fn advance(s: &mut GameState, dt: f64) -> [Payout; TIER_COUNT] {
    let dt = if dt.is_finite() && dt > 0.0 { dt } else { 0.0 };
    let mut out = [Payout::default(); TIER_COUNT];
    if dt == 0.0 {
        return out;
    }
    // Revenue does not change during advance; compute before mutating.
    let rev: [f64; TIER_COUNT] = std::array::from_fn(|i| revenue_per_cycle(s, i));
    let cont: [bool; TIER_COUNT] = std::array::from_fn(|i| is_continuous(s, i));
    let mut total = 0.0;
    for (i, ts) in s.tiers.iter_mut().enumerate().take(TIER_COUNT) {
        if ts.owned == 0 {
            continue;
        }
        let t = cycle_secs(i, ts.owned);
        let p = &mut out[i];
        if cont[i] {
            p.amount = finite_or_max(rev[i] / t * dt);
            p.cycles = (dt / t).floor() as u64;
            ts.progress = 0.0;
            ts.running = true;
        } else if ts.automated {
            let x = ts.progress + dt / t;
            let c = x.floor();
            ts.progress = x - c;
            if !(0.0..1.0).contains(&ts.progress) {
                ts.progress = 0.0;
            }
            ts.running = true;
            p.cycles = c as u64;
            p.amount = finite_or_max(c * rev[i]);
        } else if ts.running {
            ts.progress += dt / t;
            if ts.progress >= 1.0 {
                ts.progress = 0.0;
                ts.running = false;
                p.cycles = 1;
                p.amount = rev[i];
            }
        }
        total = add_money(total, p.amount);
    }
    s.cash = add_money(s.cash, total);
    s.lifetime_earned = add_money(s.lifetime_earned, total);
    s.play_secs += dt;
    debug_assert!(s.cash.is_finite());
    debug_assert!(s.lifetime_earned.is_finite());
    debug_assert!(s.play_secs.is_finite());
    out
}

pub fn start_cycle(s: &mut GameState, tier: usize) -> bool {
    match s.tiers.get_mut(tier) {
        Some(t) if t.owned > 0 && !t.automated && !t.running => {
            t.running = true;
            t.progress = 0.0;
            true
        }
        _ => false,
    }
}

/// Buys `buy_quantity` units (Max: k_max, failing if 0). Atomic.
pub fn try_buy(s: &mut GameState, tier: usize) -> Option<BuyOutcome> {
    if tier >= TIER_COUNT || tier >= s.tiers.len() || tier_view(s, tier) == TierView::Hidden {
        return None;
    }
    let before = s.tiers[tier].owned;
    let k = match s.buy_mode {
        BuyMode::Max => max_affordable(tier, before, s.cash),
        _ => buy_quantity(s, tier),
    };
    if k == 0 {
        return None;
    }
    let after = before.checked_add(k)?;
    let cost = bulk_cost(tier, before, k);
    if !cost.is_finite() || cost > s.cash {
        return None;
    }
    let g_before = global_milestones(s);
    s.cash = (s.cash - cost).max(0.0);
    s.tiers[tier].owned = after;
    debug_assert!(s.cash.is_finite());
    let g_after = global_milestones(s);

    let mut milestones = Vec::new();
    for &at in SPEED_MILESTONES.iter() {
        if before < at && at <= after {
            milestones.push(Milestone::Speed { tier, at });
        }
    }
    let (r0, r1) = (revenue_milestones(before), revenue_milestones(after));
    for n in r0..r1 {
        let at = REVENUE_MILESTONE_START + n * REVENUE_MILESTONE_STEP;
        milestones.push(Milestone::Revenue { tier, at });
    }
    for &at in &GLOBAL_MILESTONES[g_before as usize..g_after as usize] {
        milestones.push(Milestone::Global { at });
    }
    Some(BuyOutcome {
        tier,
        count: k,
        cost,
        unlocked: before == 0,
        milestones,
    })
}

/// Requires owned >= 1.
pub fn try_hire(s: &mut GameState, tier: usize) -> bool {
    let Some(d) = TIERS.get(tier) else {
        return false;
    };
    let cash = s.cash;
    match s.tiers.get_mut(tier) {
        Some(t) if t.owned > 0 && !t.automated && cash >= d.operator_cost => {
            t.automated = true;
            t.running = true;
            s.cash = (cash - d.operator_cost).max(0.0);
            true
        }
        _ => false,
    }
}

pub fn try_upgrade(s: &mut GameState, id: usize) -> bool {
    let Some(u) = UPGRADES.get(id) else {
        return false;
    };
    let cash = s.cash;
    match s.upgrades.get_mut(id) {
        Some(b) if !*b && cash >= u.cost => {
            *b = true;
            s.cash = (cash - u.cost).max(0.0);
            true
        }
        _ => false,
    }
}

/// Longest time away that still pays.
pub fn offline_cap_secs(s: &GameState) -> f64 {
    if super::research::learned(s, super::research::LONG_WATCH) {
        1.5 * OFFLINE_CAP_SECS
    } else {
        OFFLINE_CAP_SECS
    }
}

/// Clamps secs to [0, offline_cap_secs]; returns earned. Manual tiers pay at
/// most their one pending cycle. Offline time is not added to `play_secs`.
pub fn apply_offline(s: &mut GameState, secs: f64) -> f64 {
    let secs = if secs.is_nan() {
        0.0
    } else {
        secs.clamp(0.0, offline_cap_secs(s))
    };
    let play = s.play_secs;
    let pays = advance(s, secs);
    s.play_secs = play;
    finite_or_max(pays.iter().map(|p| p.amount).sum())
}

#[cfg(test)]
#[allow(clippy::field_reassign_with_default, clippy::needless_range_loop)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        ((a - b) / b.abs().max(1e-300)).abs() < 1e-9
    }

    fn all_owned(n: u32) -> GameState {
        let mut s = GameState::default();
        for t in &mut s.tiers {
            t.owned = n;
        }
        s
    }

    #[test]
    fn unit_cost_matches_formula() {
        for i in 0..TIER_COUNT {
            let d = &TIERS[i];
            assert!(close(unit_cost(i, 0), d.base_cost));
            assert!(close(unit_cost(i, 1), d.base_cost * d.growth));
            assert!(close(unit_cost(i, 10), d.base_cost * d.growth.powi(10)));
        }
        assert_eq!(unit_cost(0, u32::MAX), f64::INFINITY);
        assert_eq!(unit_cost(99, 0), f64::INFINITY);
    }

    #[test]
    fn bulk_cost_equals_sum_of_singles() {
        for i in 0..TIER_COUNT {
            for &n in &[0u32, 1, 7, 50, 300] {
                for &k in &[1u32, 2, 10, 100] {
                    let sum: f64 = (0..k).map(|j| unit_cost(i, n + j)).sum();
                    let b = bulk_cost(i, n, k);
                    assert!(close(b, sum), "tier {i} n {n} k {k}: {b} vs {sum}");
                }
                assert_eq!(bulk_cost(i, n, 0), 0.0);
            }
        }
        assert_eq!(bulk_cost(0, u32::MAX - 10, 10), f64::INFINITY);
    }

    #[test]
    fn max_affordable_exact() {
        for i in 0..TIER_COUNT {
            for &n in &[0u32, 3, 40, 250] {
                for &cash in &[1.0, 123.0, 4.5e4, 9.9e9, 3.3e15, 1e20] {
                    let k = max_affordable(i, n, cash);
                    if k > 0 {
                        assert!(bulk_cost(i, n, k) <= cash);
                    }
                    assert!(bulk_cost(i, n, k + 1) > cash);
                }
                assert_eq!(max_affordable(i, n, 0.0), 0);
                assert_eq!(max_affordable(i, n, -5.0), 0);
                assert_eq!(max_affordable(i, n, f64::NAN), 0);
            }
            // Exactly the price of k units buys k.
            let c = bulk_cost(i, 5, 17);
            assert_eq!(max_affordable(i, 5, c), 17);
        }
        let k = max_affordable(0, 0, 1e300);
        assert!(k > 0);
        assert!(bulk_cost(0, 0, k).is_finite());
        assert!(bulk_cost(0, 0, k) <= 1e300);
        assert!(bulk_cost(0, 0, k + 1) > 1e300);
        assert!(max_affordable(0, 0, f64::INFINITY) > 0);
    }

    #[test]
    fn buy_is_atomic() {
        let mut s = GameState::default();
        s.cash = 3.99;
        let before = s.clone();
        assert!(try_buy(&mut s, 0).is_none());
        assert_eq!(s, before);
        // Hidden tier can't be bought even with cash.
        s.cash = 1e12;
        let before = s.clone();
        assert!(try_buy(&mut s, 2).is_none());
        assert_eq!(s, before);

        s.cash = 10.0;
        let o = try_buy(&mut s, 0).unwrap();
        assert_eq!(o.count, 1);
        assert!(close(o.cost, 4.0 * 1.07));
        assert!(close(s.cash, 10.0 - 4.0 * 1.07));
        assert_eq!(s.tiers[0].owned, 2);
        assert!(!o.unlocked);

        // x10 with cash for only 9: nothing happens.
        s.buy_mode = BuyMode::X10;
        s.cash = bulk_cost(0, 2, 10) * 0.999;
        let before = s.clone();
        assert!(try_buy(&mut s, 0).is_none());
        assert_eq!(s, before);

        // Unlock tier 1.
        s.buy_mode = BuyMode::X1;
        s.cash = 60.0;
        let o = try_buy(&mut s, 1).unwrap();
        assert!(o.unlocked);
        assert_eq!(s.cash, 0.0);
        assert_eq!(s.tiers[1].owned, 1);
    }

    #[test]
    fn next_buys_exact_milestones_or_nothing() {
        let mut s = GameState {
            buy_mode: BuyMode::Next,
            ..Default::default()
        };
        for (before, target) in [
            (1, 25),
            (24, 25),
            (25, 50),
            (399, 400),
            (400, 500),
            (500, 600),
            (699, 700),
        ] {
            s.tiers[0].owned = before;
            let count = target - before;
            assert_eq!(buy_quantity(&s, 0), count);
            let cost = bulk_cost(0, before, count);
            s.cash = cost.next_down();
            assert!(try_buy(&mut s, 0).is_none());
            assert_eq!(s.cash, cost.next_down());
            assert_eq!(s.tiers[0].owned, before);
            s.cash = cost;
            let outcome = try_buy(&mut s, 0).unwrap();
            assert_eq!(outcome.count, count);
            assert_eq!(outcome.milestones, vec![next_milestone(before).unwrap().1]);
            assert_eq!(s.cash, 0.0);
            assert_eq!(s.tiers[0].owned, target);
        }
    }

    #[test]
    fn next_unlocks_one_then_targets_first_speed_bonus() {
        let mut s = GameState {
            buy_mode: BuyMode::Next,
            cash: 60.0,
            ..Default::default()
        };
        assert_eq!(buy_quantity(&s, 1), 1);
        assert!(try_buy(&mut s, 1).unwrap().unlocked);
        assert_eq!(buy_quantity(&s, 1), 24);
    }

    #[test]
    fn buy_modes_quantities() {
        let mut s = GameState::default();
        s.cash = 1e6;
        for (mode, q) in [(BuyMode::X1, 1), (BuyMode::X10, 10), (BuyMode::X100, 100)] {
            s.buy_mode = mode;
            assert_eq!(buy_quantity(&s, 0), q);
            let mut t = s.clone();
            let o = try_buy(&mut t, 0).unwrap();
            assert_eq!(o.count, q);
            assert_eq!(t.tiers[0].owned, 1 + q);
        }
        s.buy_mode = BuyMode::Max;
        let k = max_affordable(0, 1, s.cash);
        assert!(k > 100);
        assert_eq!(buy_quantity(&s, 0), k);
        let o = try_buy(&mut s, 0).unwrap();
        assert_eq!(o.count, k);
        // Max with nothing affordable: displays 1, buy fails.
        s.cash = 0.0;
        assert_eq!(buy_quantity(&s, 0), 1);
        assert!(try_buy(&mut s, 0).is_none());
    }

    #[test]
    fn speed_milestones_thresholds() {
        assert_eq!(speed_milestones(24), 0);
        assert_eq!(speed_milestones(25), 1);
        assert_eq!(speed_milestones(50), 2);
        assert_eq!(speed_milestones(400), 6);
        assert_eq!(speed_milestones(401), 6);
        assert!(close(cycle_secs(0, 24), 0.6));
        assert!(close(cycle_secs(0, 25), 0.3));
        assert!(close(cycle_secs(0, 400), 0.6 / 64.0));
        assert_eq!(next_milestone(24).unwrap().0, 25);
        assert_eq!(next_milestone(25).unwrap().0, 50);
        assert_eq!(next_milestone(400).unwrap().0, 500);
        assert_eq!(
            next_milestone_for(3, 510),
            Some((600, Milestone::Revenue { tier: 3, at: 600 }))
        );
        assert_eq!(prev_milestone(10), 0);
        assert_eq!(prev_milestone(60), 50);
        assert_eq!(prev_milestone(650), 600);
    }

    #[test]
    fn revenue_milestones_every_100_after_500() {
        assert_eq!(revenue_milestones(0), 0);
        assert_eq!(revenue_milestones(499), 0);
        assert_eq!(revenue_milestones(500), 1);
        assert_eq!(revenue_milestones(599), 1);
        assert_eq!(revenue_milestones(600), 2);
        assert_eq!(revenue_milestones(700), 3);
        assert_eq!(revenue_milestones(1500), 11);
        let mut s = GameState::default();
        s.tiers[0].owned = 499;
        let r = revenue_per_cycle(&s, 0);
        s.tiers[0].owned = 500;
        assert!(close(revenue_per_cycle(&s, 0), r / 499.0 * 500.0 * 2.0));
    }

    #[test]
    fn global_milestone_needs_all_tiers() {
        let mut s = all_owned(25);
        s.tiers[8].owned = 24;
        assert_eq!(global_milestones(&s), 0);
        let r = revenue_per_cycle(&s, 0);
        s.tiers[8].owned = 25;
        assert_eq!(global_milestones(&s), 1);
        assert!(close(revenue_per_cycle(&s, 0), 2.0 * r));
        s = all_owned(400);
        assert_eq!(global_milestones(&s), 6);

        // Crossing reported by try_buy.
        let mut s = all_owned(30);
        s.tiers[4].owned = 20;
        s.cash = 1e30;
        s.buy_mode = BuyMode::X10;
        let o = try_buy(&mut s, 4).unwrap();
        assert!(o.milestones.contains(&Milestone::Global { at: 25 }));
        assert!(o.milestones.contains(&Milestone::Speed { tier: 4, at: 25 }));
    }

    #[test]
    fn multi_milestone_crossing_reports_each() {
        let mut s = GameState::default();
        s.tiers[0].owned = 20;
        s.cash = 1e12;
        s.buy_mode = BuyMode::X100;
        let o = try_buy(&mut s, 0).unwrap();
        assert_eq!(s.tiers[0].owned, 120);
        assert_eq!(
            o.milestones,
            vec![
                Milestone::Speed { tier: 0, at: 25 },
                Milestone::Speed { tier: 0, at: 50 },
                Milestone::Speed { tier: 0, at: 100 },
            ]
        );
        // Revenue milestones too.
        s.tiers[0].owned = 450;
        s.cash = 1e40;
        s.buy_mode = BuyMode::X100;
        let mut t = s.clone();
        try_buy(&mut t, 0).unwrap();
        let o = try_buy(&mut t, 0).unwrap(); // 550 -> 650
        assert_eq!(o.milestones, vec![Milestone::Revenue { tier: 0, at: 600 }]);
    }

    #[test]
    fn upgrade_applies_once_and_to_target_only() {
        let mut s = all_owned(10);
        s.cash = 20e3;
        let r0 = revenue_per_cycle(&s, 0);
        let r1 = revenue_per_cycle(&s, 1);
        assert!(try_upgrade(&mut s, 0));
        assert!(close(s.cash, 8e3));
        assert!(close(revenue_per_cycle(&s, 0), 3.0 * r0));
        assert!(close(revenue_per_cycle(&s, 1), r1));
        s.cash = 1e9;
        assert!(!try_upgrade(&mut s, 0));
        assert!(close(s.cash, 1e9));
        assert!(close(revenue_per_cycle(&s, 0), 3.0 * r0));
        // Unaffordable or out of range.
        s.cash = 0.0;
        assert!(!try_upgrade(&mut s, 1));
        assert!(!try_upgrade(&mut s, 99));
    }

    #[test]
    fn all_upgrade_affects_every_tier() {
        let mut s = all_owned(10);
        s.cash = 7e6;
        let before: Vec<f64> = (0..TIER_COUNT).map(|i| revenue_per_cycle(&s, i)).collect();
        assert!(try_upgrade(&mut s, 3)); // Smart Meters (All)
        for (i, b) in before.iter().enumerate() {
            assert!(close(revenue_per_cycle(&s, i), 3.0 * b));
        }
    }

    #[test]
    fn advance_closed_form_pays_exact_cycles() {
        let mut s = GameState::default();
        s.tiers[1].owned = 3;
        s.tiers[1].automated = true;
        s.tiers[1].running = true;
        let t = cycle_secs(1, 3);
        let r = revenue_per_cycle(&s, 1);
        let p = advance(&mut s, 10.25 * t);
        assert_eq!(p[1].cycles, 10);
        assert!(close(p[1].amount, 10.0 * r));
        assert!((s.tiers[1].progress - 0.25).abs() < 1e-9);
        assert!(close(s.cash, 10.0 * r));
        assert!(close(s.lifetime_earned, 10.0 * r));
        assert!(close(s.play_secs, 10.25 * t));
        // Tier 0 is manual and idle: nothing.
        assert_eq!(p[0], Payout::default());
        // Zero-owned tiers do nothing.
        assert_eq!(p[2], Payout::default());
        // Split dt pays the same as one big dt.
        let mut a = s.clone();
        let mut b = s.clone();
        advance(&mut a, 100.0);
        for _ in 0..100 {
            advance(&mut b, 1.0);
        }
        assert!(close(a.cash, b.cash));
    }

    #[test]
    fn manual_tier_pays_once_then_idles() {
        let mut s = GameState::default();
        assert!(start_cycle(&mut s, 0));
        assert!(!start_cycle(&mut s, 0)); // already running
        assert!(!start_cycle(&mut s, 1)); // not owned
        let p = advance(&mut s, 0.3);
        assert_eq!(p[0].cycles, 0);
        assert!((s.tiers[0].progress - 0.5).abs() < 1e-9);
        let p = advance(&mut s, 100.0);
        assert_eq!(p[0].cycles, 1);
        assert!(close(p[0].amount, 1.0));
        assert!(close(s.cash, 1.0));
        assert!(!s.tiers[0].running);
        assert_eq!(s.tiers[0].progress, 0.0);
        let p = advance(&mut s, 100.0);
        assert_eq!(p[0], Payout::default());
        assert!(close(s.cash, 1.0));
    }

    #[test]
    fn continuous_tier_pays_income_times_dt() {
        let mut s = GameState::default();
        s.tiers[0].owned = 400;
        s.cash = 1200.0;
        assert!(!is_continuous(&s, 0));
        assert!(try_hire(&mut s, 0));
        assert!(s.tiers[0].automated && s.tiers[0].running);
        assert_eq!(s.cash, 0.0);
        assert!(!try_hire(&mut s, 0));
        assert!(is_continuous(&s, 0));
        let inc = income_per_sec(&s, 0);
        assert!(close(total_income(&s), inc));
        let p = advance(&mut s, 0.0167);
        assert!(close(p[0].amount, inc * 0.0167));
        assert_eq!(p[0].cycles, (0.0167 / cycle_secs(0, 400)).floor() as u64);
        assert_eq!(s.tiers[0].progress, 0.0);
        assert!(close(s.cash, inc * 0.0167));
    }

    #[test]
    fn offline_only_automated() {
        let mut s = GameState::default();
        s.tiers[1].owned = 5; // manual, idle
        s.tiers[2].owned = 5;
        s.tiers[2].automated = true;
        s.tiers[2].running = true;
        let expect = income_per_sec(&s, 2) * 3600.0;
        let earned = apply_offline(&mut s, 3600.0);
        assert!(close(earned, expect));
        assert!(close(s.cash, expect));
        assert_eq!(s.play_secs, 0.0);
        // A running manual cycle pays at most once.
        let mut s = GameState::default();
        start_cycle(&mut s, 0);
        let earned = apply_offline(&mut s, 3600.0);
        assert!(close(earned, 1.0));
        assert!(!s.tiers[0].running);
    }

    #[test]
    fn offline_capped_at_8h() {
        let mut s = GameState::default();
        s.tiers[0].owned = 30;
        s.tiers[0].automated = true;
        s.tiers[0].running = true;
        let mut a = s.clone();
        let mut b = s.clone();
        let ea = apply_offline(&mut a, 10.0 * 86_400.0);
        let eb = apply_offline(&mut b, OFFLINE_CAP_SECS);
        assert!(ea > 0.0);
        assert_eq!(ea, eb);
        assert_eq!(a, b);
        assert_eq!(apply_offline(&mut s.clone(), f64::INFINITY), eb);
    }

    #[test]
    fn offline_negative_or_nan_is_zero() {
        let mut s = GameState::default();
        s.tiers[0].owned = 30;
        s.tiers[0].automated = true;
        let before = s.clone();
        assert_eq!(apply_offline(&mut s, -100.0), 0.0);
        assert_eq!(apply_offline(&mut s, f64::NAN), 0.0);
        assert_eq!(apply_offline(&mut s, f64::NEG_INFINITY), 0.0);
        assert_eq!(s, before);
    }

    #[test]
    fn tier_view_rules() {
        let mut s = GameState::default();
        assert_eq!(tier_view(&s, 0), TierView::Owned);
        assert_eq!(tier_view(&s, 1), TierView::Buildable);
        assert_eq!(tier_view(&s, 2), TierView::Hidden);
        s.tiers[0].owned = 0;
        assert_eq!(tier_view(&s, 0), TierView::Buildable);
    }

    #[test]
    fn hire_requires_owned_and_cash() {
        let mut s = GameState::default();
        s.cash = 1e9;
        assert!(!try_hire(&mut s, 1)); // not owned
        assert!(!try_hire(&mut s, 99));
        s.cash = 1199.0;
        assert!(!try_hire(&mut s, 0));
        assert!(!s.tiers[0].automated);
    }

    #[test]
    fn normalize_sanitizes() {
        let mut s = GameState::default();
        s.cash = f64::NAN;
        s.lifetime_earned = f64::INFINITY;
        s.tiers.truncate(3);
        s.tiers[1].progress = 1.5;
        s.tiers[2].progress = f64::NAN;
        s.upgrades = vec![true; 40];
        s.normalize();
        assert_eq!(s.cash, 0.0);
        assert_eq!(s.lifetime_earned, f64::MAX);
        assert_eq!(s.tiers.len(), TIER_COUNT);
        assert_eq!(s.upgrades.len(), UPGRADE_COUNT);
        assert!(s.tiers[1].progress < 1.0 && s.tiers[1].progress >= 0.0);
        assert_eq!(s.tiers[2].progress, 0.0);
        s.cash = f64::INFINITY;
        s.normalize();
        assert_eq!(s.cash, f64::MAX);
    }
}
