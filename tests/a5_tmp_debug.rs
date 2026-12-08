#[test]
fn dbg_report() {
    let r = power_tycoon::sim::run(power_tycoon::sim::SimConfig::default());
    let m = |x: Option<f64>| x.map(|v| format!("{:.1}m", v / 60.0));
    println!("unlock {:?}", r.unlock_secs.map(m));
    println!("hire {:?}", r.hire_secs.map(m));
    println!("upg {:?}", r.upgrade_secs.map(m));
    println!("dead {:.1} from {:.1}", r.longest_dead_zone_secs, r.dead_zone_start_secs);
    for s in &r.snapshots { println!("{:?}", s); }
    println!("owned {:?}", r.final_state.tiers.iter().map(|t| t.owned).collect::<Vec<_>>());
    println!("purchases {} fin {} mono {}", r.total_purchases, r.all_finite, r.income_monotonic);
}
