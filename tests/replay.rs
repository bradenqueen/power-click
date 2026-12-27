//! Three consecutive grids from zero cash. Both paths use the same game
//! functions as the UI. No test-only grants or edits to purchased progress.
use power_tycoon::{
    economy::{
        achievements::Progress, contracts::CAMPAIGN, markets, math, model::GameState, orbital,
        prestige,
    },
    sim::{self, SimConfig},
};

#[test]
fn three_grids_fund_the_network_without_instant_replays() {
    for (reaction_secs, duration_secs, auto_first, away) in
        [(1., 4500., false, 0.), (1.5, 4200., true, 7200.)]
    {
        let mut s = GameState::default();
        for grid in 1..=3 {
            let (report, log) = sim::play_grid(
                SimConfig {
                    reaction_secs,
                    duration_secs,
                    step: 0.2,
                },
                s,
                auto_first,
            );
            s = report.final_state;
            let fusion = report.unlock_secs.last().unwrap().unwrap();
            println!(
                "grid={grid} reaction={reaction_secs} away={away} fusion={fusion:.1}s launches={:?} credits={} stage={} capacity={} tenders={}",
                log.launches,
                s.credits,
                s.orbital_stage,
                markets::capacity(&s),
                s.tenders
            );
            assert!(report.all_finite && report.income_monotonic);
            if grid == 1 {
                assert!((1800.0..=5400.0).contains(&fusion));
            } else {
                // A veteran should reach Fusion sooner, but not in seconds.
                assert!((480.0..1800.).contains(&fusion));
                // Jobs never pay twice. Tenders can still fund the late technologies.
                assert!(log.jobs.is_empty() && log.technologies.len() <= 3);
            }
            assert_eq!(s.contracts, CAMPAIGN.len());
            assert_eq!(s.orbital_stage, grid);
            assert_eq!(log.launches.len(), 1);
            assert!(log.launches[0] >= report.upgrade_secs.last().unwrap().unwrap());
            assert_eq!(markets::capacity(&s), 4 + 2 * grid as u32);
            math::apply_offline(&mut s, away);
            let fresh = prestige::restart(&s).unwrap();
            let mut reloaded: GameState =
                serde_json::from_slice(&serde_json::to_vec(&fresh).unwrap()).unwrap();
            reloaded.normalize();
            assert_eq!(reloaded.cash, 0.);
            assert_eq!(reloaded.orbital_stage, grid);
            assert_eq!(reloaded.research, s.research);
            assert_eq!(reloaded.tenders, s.tenders);
            assert_eq!(Progress::from_game(&reloaded), Progress::from_game(&s));
            assert_eq!(prestige::available(&reloaded), 0);
            assert_eq!(orbital::reserve(&reloaded), orbital::reserve(&fresh));
            assert_eq!(prestige::bonus_percent(reloaded.credits), 200);
            s = reloaded;
        }
    }
}
