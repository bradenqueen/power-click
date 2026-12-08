//! Pacing gate (PLAN.md §11.2). Owned by A5.
//! The bot reacts in 1.0 s and plays 150 simulated minutes; every failure prints the table.
use power_tycoon::economy::data::TIER_COUNT;
use power_tycoon::sim::{self, SimConfig, SimReport};
use std::sync::OnceLock;

fn report() -> &'static SimReport {
    static REPORT: OnceLock<SimReport> = OnceLock::new();
    REPORT.get_or_init(|| {
        sim::run(SimConfig {
            reaction_secs: 1.0,
            step: 0.1,
            duration_secs: 150.0 * 60.0,
        })
    })
}

#[test]
fn tier2_bought_under_45s() {
    let r = report();
    let t = r.unlock_secs[1];
    assert!(
        t.is_some_and(|t| t < 45.0),
        "tier 2 unlocked at {t:?} s, want < 45 s\n{}",
        r.table()
    );
}

#[test]
fn first_operator_under_120s() {
    let r = report();
    let t = r.first_hire_secs();
    assert!(
        t.is_some_and(|t| t < 120.0),
        "first operator hired at {t:?} s, want < 120 s\n{}",
        r.table()
    );
}

#[test]
fn tier9_unlocked_between_30_and_90_min() {
    let r = report();
    let t = r.unlock_secs[TIER_COUNT - 1];
    assert!(
        t.is_some_and(|t| (30.0 * 60.0..=90.0 * 60.0).contains(&t)),
        "tier 9 unlocked at {t:?} s, want 1800..=5400 s\n{}",
        r.table()
    );
}

#[test]
fn unlock_gaps_at_most_20_min() {
    let r = report();
    let gap = r.max_unlock_gap_secs();
    assert!(
        gap.is_some_and(|(_, g)| g <= 20.0 * 60.0),
        "largest unlock gap (tier index, secs) = {gap:?}, want every tier unlocked and gap <= 1200 s\n{}",
        r.table()
    );
}

#[test]
fn dead_zone_after_minute_1_at_most_300s() {
    let r = report();
    assert!(
        r.longest_dead_zone_secs <= 300.0,
        "longest dead zone {:.1} s from {:.1} s, want <= 300 s\n{}",
        r.longest_dead_zone_secs,
        r.dead_zone_start_secs,
        r.table()
    );
}

#[test]
fn income_non_decreasing() {
    let r = report();
    assert!(r.income_monotonic, "total income decreased\n{}", r.table());
}

#[test]
fn all_values_finite() {
    let r = report();
    assert!(r.all_finite, "a value went non-finite\n{}", r.table());
}
