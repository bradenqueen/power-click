//! Full campaign from a fresh grid with no injected cash, then a saved reset.
use power_tycoon::{
    economy::{
        achievements::{AWARDS, Progress},
        contracts::CAMPAIGN,
        markets::REGIONS,
        prestige,
        research::TECH,
    },
    sim,
};

#[test]
fn fresh_grid_to_carbon_credits() {
    let (report, log) = sim::run_campaign(sim::SimConfig::default());
    println!("{log:?}\n{}", report.table());
    assert!(report.all_finite && report.income_monotonic);
    assert_eq!(log.jobs.len(), CAMPAIGN.len());
    assert_eq!(log.technologies.len(), TECH.len());
    assert_eq!(log.regions.len(), REGIONS.len());
    assert!(log.sales > 0 && log.orders > 0);
    let s = report.final_state;
    let count = Progress::from_game(&s).bonus_percent();
    assert_eq!(count, AWARDS.len());
    let fresh = prestige::restart(&s).expect("eligible for prestige");
    let mut loaded: power_tycoon::economy::model::GameState =
        serde_json::from_slice(&serde_json::to_vec(&fresh).unwrap()).unwrap();
    loaded.normalize();
    assert_eq!(loaded.credits, prestige::entitlement(s.lifetime_earned));
    assert_eq!(Progress::from_game(&loaded).bonus_percent(), count);
    assert_eq!(loaded.contracts, s.contracts);
    assert_eq!(loaded.research, s.research);
    assert!(prestige::restart(&loaded).is_none());
}
