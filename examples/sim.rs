//! Pacing report: `cargo run --example sim` (or `--release`). Owned by A5.
use power_tycoon::sim::{self, SimConfig};

fn main() {
    for reaction_secs in [0.5, 1.5] {
        let report = sim::run(SimConfig {
            reaction_secs,
            step: 0.1,
            duration_secs: 150.0 * 60.0,
        });
        println!("{}", report.table());
    }
}
