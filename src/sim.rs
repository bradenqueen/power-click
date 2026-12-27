//! Greedy bot over GameState (Bevy-free). Owned by A5. PLAN.md §9 A5, §11.2.
//!
//! The bot plays with only `economy::math`: each fixed step it restarts idle manual
//! tiers after a reaction delay, buys the best action by payback time (or saves for a
//! clearly better one), then advances the closed-form economy.
use crate::economy::data::{TIER_COUNT, TIERS, UPGRADE_COUNT, UPGRADES, UpgradeTarget};
use crate::economy::format::fmt_money;
use crate::economy::math;
use crate::economy::model::{BuyMode, GameState, Milestone};
use std::fmt::Write as _;

/// Minutes at which income and cash are snapshotted.
pub const SNAPSHOT_MINUTES: [u32; 7] = [1, 5, 15, 30, 60, 90, 150];
/// A purchase counts as progress (ends a dead zone) if it raises income by this fraction.
pub const DEAD_ZONE_GAIN: f64 = 0.01;
/// Dead zones are only measured after this many seconds.
pub const DEAD_ZONE_AFTER_SECS: f64 = 60.0;
/// Gaps at least this long are listed in `SimReport::dead_zones`.
pub const DEAD_ZONE_LIST_SECS: f64 = 120.0;
/// Safety cap on purchases within a single step.
const MAX_BUYS_PER_STEP: u32 = 10_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimConfig {
    /// Delay before the bot restarts an idle manual tier.
    pub reaction_secs: f64,
    /// Fixed simulation step.
    pub step: f64,
    /// Total simulated time.
    pub duration_secs: f64,
}

impl Default for SimConfig {
    fn default() -> Self {
        Self {
            reaction_secs: 1.0,
            step: 0.1,
            duration_secs: 150.0 * 60.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snapshot {
    pub minute: u32,
    /// `math::total_income` (automated tiers only, what the top bar shows).
    pub income: f64,
    /// Bot estimate including manual tiers at `R / (cycle + reaction)`.
    pub effective_income: f64,
    pub cash: f64,
}

#[derive(Clone, Debug)]
pub struct SimReport {
    pub cfg: SimConfig,
    /// First time each tier had `owned > 0` (tier 0 starts owned at 0 s).
    pub unlock_secs: [Option<f64>; TIER_COUNT],
    pub hire_secs: [Option<f64>; TIER_COUNT],
    pub upgrade_secs: [Option<f64>; UPGRADE_COUNT],
    pub milestones: Vec<(f64, Milestone)>,
    pub snapshots: Vec<Snapshot>,
    /// Longest gap after `DEAD_ZONE_AFTER_SECS` without a purchase raising income by >= 1%.
    pub longest_dead_zone_secs: f64,
    /// Start of that gap.
    pub dead_zone_start_secs: f64,
    /// Every gap of at least `DEAD_ZONE_LIST_SECS`, as (start, length) in seconds.
    pub dead_zones: Vec<(f64, f64)>,
    /// Every successful buy / hire / upgrade (a unit counts as one).
    pub total_purchases: u32,
    /// Cash, income and progress stayed finite every step.
    pub all_finite: bool,
    /// `math::total_income` never decreased between steps.
    pub income_monotonic: bool,
    pub final_state: GameState,
}

impl SimReport {
    pub fn first_hire_secs(&self) -> Option<f64> {
        self.hire_secs.iter().flatten().copied().reduce(f64::min)
    }

    /// Largest gap between consecutive tier unlocks; `None` if some tier never unlocked.
    pub fn max_unlock_gap_secs(&self) -> Option<(usize, f64)> {
        let mut best: Option<(usize, f64)> = None;
        for i in 1..TIER_COUNT {
            let gap = self.unlock_secs[i]? - self.unlock_secs[i - 1]?;
            if best.is_none_or(|(_, g)| gap > g) {
                best = Some((i, gap));
            }
        }
        best
    }

    /// Human-readable report with aligned columns.
    pub fn table(&self) -> String {
        let c = &self.cfg;
        let mut out = String::new();
        let _ = writeln!(
            out,
            "=== Power Tycoon pacing sim: reaction {:.1} s, step {:.2} s, {:.0} min ===",
            c.reaction_secs,
            c.step,
            c.duration_secs / 60.0
        );
        let _ = writeln!(
            out,
            "{:<2} {:<22} {:>9} {:>9} {:>9} {:>6} {:>4}",
            "#", "Tier", "Unlocked", "Operator", "Speed25", "Owned", "Spd"
        );
        for (i, def) in TIERS.iter().enumerate() {
            let first_speed = self.milestones.iter().find_map(|(t, m)| match m {
                Milestone::Speed { tier, .. } if *tier == i => Some(*t),
                _ => None,
            });
            let owned = self.final_state.tiers.get(i).map_or(0, |t| t.owned);
            let _ = writeln!(
                out,
                "{:<2} {:<22} {:>9} {:>9} {:>9} {:>6} {:>4}",
                i + 1,
                def.name,
                fmt_time(self.unlock_secs[i]),
                fmt_time(self.hire_secs[i]),
                fmt_time(first_speed),
                owned,
                math::speed_milestones(owned),
            );
        }

        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "{:<3} {:<26} {:>10} {:>9}",
            "#", "Upgrade", "Cost", "Bought"
        );
        for (i, def) in UPGRADES.iter().enumerate() {
            let _ = writeln!(
                out,
                "{:<3} {:<26} {:>10} {:>9}",
                i + 1,
                def.name,
                fmt_money(def.cost),
                fmt_time(self.upgrade_secs[i]),
            );
        }

        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "{:>6} {:>14} {:>14} {:>12}",
            "Minute", "Income/s", "Eff. income/s", "Cash"
        );
        for s in &self.snapshots {
            let _ = writeln!(
                out,
                "{:>6} {:>14} {:>14} {:>12}",
                s.minute,
                format!("{}/s", fmt_money(s.income)),
                format!("{}/s", fmt_money(s.effective_income)),
                fmt_money(s.cash),
            );
        }

        let (mut speed, mut revenue, mut global) = (0, 0, 0);
        for (_, m) in &self.milestones {
            match m {
                Milestone::Speed { .. } => speed += 1,
                Milestone::Revenue { .. } => revenue += 1,
                Milestone::Global { .. } => global += 1,
            }
        }
        let first_global = self.milestones.iter().find_map(|(t, m)| match m {
            Milestone::Global { .. } => Some(*t),
            _ => None,
        });
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "Milestones: {speed} speed, {revenue} revenue, {global} global (first global {})",
            fmt_time(first_global)
        );
        let gap = self
            .max_unlock_gap_secs()
            .map_or("n/a".to_string(), |(i, g)| {
                format!("{} (tier {} -> {})", fmt_time(Some(g)), i, i + 1)
            });
        let _ = writeln!(out, "Largest unlock gap: {gap}");
        let _ = writeln!(
            out,
            "Longest dead zone after 1 min: {:.1} s (from {})",
            self.longest_dead_zone_secs,
            fmt_time(Some(self.dead_zone_start_secs))
        );
        let zones: Vec<String> = self
            .dead_zones
            .iter()
            .map(|&(start, len)| format!("{}+{:.0}s", fmt_time(Some(start)), len))
            .collect();
        let _ = writeln!(
            out,
            "Gaps >= {:.0} s: {}",
            DEAD_ZONE_LIST_SECS,
            if zones.is_empty() {
                "none".to_string()
            } else {
                zones.join(", ")
            }
        );
        let _ = writeln!(
            out,
            "Purchases: {}   all finite: {}   income monotonic: {}",
            self.total_purchases, self.all_finite, self.income_monotonic
        );
        out
    }
}

/// `m:ss` (or `-` for never).
fn fmt_time(secs: Option<f64>) -> String {
    match secs {
        Some(s) if s.is_finite() => {
            let total = s.max(0.0).round() as u64;
            format!("{}:{:02}", total / 60, total % 60)
        }
        _ => "-".to_string(),
    }
}

/// Income the bot can actually realize: automated tiers at full rate, manual tiers
/// at one cycle per `cycle + reaction`.
fn effective_income(s: &GameState, reaction: f64) -> f64 {
    (0..TIER_COUNT)
        .filter(|&i| s.tiers[i].owned > 0)
        .map(|i| {
            if s.tiers[i].automated {
                math::income_per_sec(s, i)
            } else {
                let cycle = math::cycle_secs(i, s.tiers[i].owned);
                math::revenue_per_cycle(s, i) / (cycle + reaction)
            }
        })
        .sum()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Action {
    /// Buy `count` units of a tier (1, or up to the next milestone).
    Units {
        tier: usize,
        count: u32,
    },
    Hire(usize),
    Upgrade(usize),
}

#[derive(Clone, Copy, Debug)]
struct Candidate {
    action: Action,
    cost: f64,
    /// Seconds until affordable plus payback seconds.
    score: f64,
}

/// Apply `action` to a copy of `s` with unlimited cash; return the copy if it applied.
fn apply_unchecked(s: &GameState, action: Action) -> Option<GameState> {
    let mut t = s.clone();
    t.buy_mode = BuyMode::X1;
    t.cash = f64::MAX / 4.0;
    let ok = match action {
        Action::Units { tier, count: 1 } => math::try_buy(&mut t, tier).is_some(),
        // Bundles only matter for income, which depends on `owned` alone.
        Action::Units { tier, count } => {
            t.tiers[tier].owned = t.tiers[tier].owned.saturating_add(count);
            true
        }
        Action::Hire(tier) => math::try_hire(&mut t, tier),
        Action::Upgrade(id) => math::try_upgrade(&mut t, id),
    };
    ok.then_some(t)
}

fn action_cost(s: &GameState, action: Action) -> f64 {
    match action {
        Action::Units { tier, count } => math::bulk_cost(tier, s.tiers[tier].owned, count),
        Action::Hire(tier) => TIERS[tier].operator_cost,
        Action::Upgrade(id) => UPGRADES[id].cost,
    }
}

fn candidate_actions(s: &GameState) -> Vec<Action> {
    let mut out = Vec::with_capacity(2 * TIER_COUNT + TIER_COUNT + UPGRADE_COUNT);
    for tier in 0..TIER_COUNT {
        let owned = s.tiers[tier].owned;
        let buildable = tier == 0 || s.tiers[tier - 1].owned > 0 || owned > 0;
        if !buildable {
            continue;
        }
        out.push(Action::Units { tier, count: 1 });
        // Also consider buying straight up to the next milestone (a real player's habit).
        if owned > 0
            && let Some((at, _)) = math::next_milestone(owned)
            && at > owned + 1
        {
            out.push(Action::Units {
                tier,
                count: at - owned,
            });
        }
        if owned > 0 && !s.tiers[tier].automated {
            out.push(Action::Hire(tier));
        }
    }
    for (id, def) in UPGRADES.iter().enumerate() {
        if s.upgrades[id] {
            continue;
        }
        let relevant = match def.target {
            UpgradeTarget::Tier(t) => s.tiers[t].owned > 0,
            UpgradeTarget::All => true,
        };
        if relevant {
            out.push(Action::Upgrade(id));
        }
    }
    out
}

/// What the bot does this instant.
#[derive(Clone, Copy, Debug)]
enum Decision {
    Buy(Action),
    /// Saving for something better (or nothing useful exists).
    Wait,
}

/// Rank actions by `wait + payback`, where wait is the time to afford one at the
/// current income. If the winner is affordable, buy it. Otherwise save for it, except
/// that an affordable action whose payback is shorter than that wait is bought anyway
/// (it repays itself before the saving target would be reached, so it never delays it).
fn decide(s: &GameState, reaction: f64) -> Decision {
    let base = effective_income(s, reaction);
    let mut best: Option<Candidate> = None;
    let mut best_affordable: Option<(Action, f64)> = None; // (action, payback)
    for action in candidate_actions(s) {
        let cost = action_cost(s, action);
        if !cost.is_finite() || cost <= 0.0 {
            continue;
        }
        let Some(after) = apply_unchecked(s, action) else {
            continue;
        };
        let delta = effective_income(&after, reaction) - base;
        if delta <= 0.0 || !delta.is_finite() {
            continue;
        }
        let payback = cost / delta;
        let affordable = s.cash >= cost;
        let wait = if affordable {
            0.0
        } else if base > 0.0 {
            (cost - s.cash) / base
        } else {
            f64::INFINITY
        };
        let score = wait + payback;
        if !score.is_finite() {
            continue;
        }
        if best.is_none_or(|b| score < b.score) {
            best = Some(Candidate {
                action,
                cost,
                score,
            });
        }
        if affordable && best_affordable.is_none_or(|(_, p)| payback < p) {
            best_affordable = Some((action, payback));
        }
    }
    let Some(best) = best else {
        return Decision::Wait;
    };
    if s.cash >= best.cost {
        return Decision::Buy(best.action);
    }
    let wait = if base > 0.0 {
        (best.cost - s.cash) / base
    } else {
        f64::INFINITY
    };
    match best_affordable {
        Some((action, payback)) if payback < wait => Decision::Buy(action),
        _ => Decision::Wait,
    }
}

struct Recorder {
    report: SimReport,
    last_progress_secs: f64,
}

impl Recorder {
    fn note_progress(&mut self, now: f64) {
        let from = self.last_progress_secs.max(DEAD_ZONE_AFTER_SECS);
        let gap = now - from;
        if gap >= DEAD_ZONE_LIST_SECS {
            self.report.dead_zones.push((from, gap));
        }
        if gap > self.report.longest_dead_zone_secs {
            self.report.longest_dead_zone_secs = gap;
            self.report.dead_zone_start_secs = from;
        }
        self.last_progress_secs = now;
    }
}

/// Execute `action` on the real state, recording what happened. Returns false if it failed.
fn execute(s: &mut GameState, action: Action, now: f64, rec: &mut Recorder) -> bool {
    match action {
        Action::Units { tier, count } => {
            for _ in 0..count {
                let Some(outcome) = math::try_buy(s, tier) else {
                    return false;
                };
                rec.report.total_purchases += 1;
                if rec.report.unlock_secs[tier].is_none() {
                    rec.report.unlock_secs[tier] = Some(now);
                }
                for m in outcome.milestones {
                    rec.report.milestones.push((now, m));
                }
            }
            true
        }
        Action::Hire(tier) => {
            let ok = math::try_hire(s, tier);
            if ok {
                rec.report.total_purchases += 1;
                rec.report.hire_secs[tier] = Some(now);
            }
            ok
        }
        Action::Upgrade(id) => {
            let ok = math::try_upgrade(s, id);
            if ok {
                rec.report.total_purchases += 1;
                rec.report.upgrade_secs[id] = Some(now);
            }
            ok
        }
    }
}

fn state_is_finite(s: &GameState) -> bool {
    s.cash.is_finite()
        && math::total_income(s).is_finite()
        && s.tiers.iter().all(|t| t.progress.is_finite())
}

/// Run the greedy bot for `cfg.duration_secs` of simulated time.
pub fn run(cfg: SimConfig) -> SimReport {
    run_with(cfg, GameState::default(), |_, _, _| {})
}

/// Exercise the optional progression systems alongside the base purchase bot.
/// Check optional goals each second, holding exports for premium prices.
pub fn run_campaign(cfg: SimConfig) -> (SimReport, CampaignReport) {
    play_grid(cfg, GameState::default(), false)
}

/// Start from a fresh or newly prestiged grid. Optional automation-first play
/// reverses the order in which the player explores each research branch.
pub fn play_grid(
    cfg: SimConfig,
    start: GameState,
    auto_first: bool,
) -> (SimReport, CampaignReport) {
    use crate::economy::{contracts, demand, markets, orbital, prestige, research, tenders};
    let mut log = CampaignReport::default();
    let mut next = 1.;
    let report = run_with(cfg, start, |s, now, rec| {
        if now < next {
            return;
        }
        next = now + 1.;
        // A pure payback strategy skips late operators and cheap early-tier
        // upgrades. A completionist buys them for the crew and research goals.
        if let Some(i) = (0..TIER_COUNT).find(|&i| {
            s.tiers[i].owned > 0 && !s.tiers[i].automated && s.cash >= 2. * TIERS[i].operator_cost
        }) {
            execute(s, Action::Hire(i), now, rec);
        }
        if let Some(i) =
            (0..UPGRADE_COUNT).find(|&i| !s.upgrades[i] && s.cash >= 2. * UPGRADES[i].cost)
        {
            execute(s, Action::Upgrade(i), now, rec);
        }
        let job = s.contracts;
        if contracts::claim(s, job) {
            log.jobs.push(now);
        }
        for i in 0..research::TECH.len() {
            let i = if auto_first && i < 4 { i ^ 1 } else { i };
            if research::learn(s, i) {
                log.technologies.push(now);
                break;
            }
        }
        let stockpiling = orbital::grid_ready(s)
            && orbital::STAGES
                .get(s.orbital_stage)
                .is_some_and(|stage| orbital::reserve(s) >= stage.credits);
        let tendering = tenders::open(s) && !tenders::needs_storage(s);
        let tender = s.tenders;
        if !stockpiling && tenders::deliver(s, tender) {
            log.tenders += 1;
        }
        for i in 0..markets::REGIONS.len() {
            // Leave money available for the bot's next construction project.
            if s.cash >= 2. * markets::REGIONS[i].price && markets::connect(s, i) {
                log.regions.push(now);
            }
            let price = markets::quote(s.play_secs).0;
            if !stockpiling && !tendering && price >= 125 && markets::sell(s, i, price) {
                log.sales += 1;
            }
        }
        let stage = s.orbital_stage;
        if orbital::build(s, stage) {
            log.launches.push(now);
        }
        if let Some(o) = demand::offer(s)
            && demand::accept(s, o.id)
        {
            log.orders += 1;
        }
        if log.first_credit.is_none() && prestige::available(s) > 0 {
            log.first_credit = Some(now);
        }
    });
    (report, log)
}

#[derive(Default, Debug)]
pub struct CampaignReport {
    /// Elapsed active seconds for each completed job.
    pub jobs: Vec<f64>,
    pub technologies: Vec<f64>,
    pub regions: Vec<f64>,
    pub first_credit: Option<f64>,
    pub launches: Vec<f64>,
    pub orders: u32,
    pub sales: u32,
    pub tenders: u32,
}

fn run_with(
    cfg: SimConfig,
    mut s: GameState,
    mut optional: impl FnMut(&mut GameState, f64, &mut Recorder),
) -> SimReport {
    let step = if cfg.step > 0.0 { cfg.step } else { 0.1 };
    let reaction = cfg.reaction_secs.max(0.0);
    let steps = (cfg.duration_secs / step).round().max(0.0) as u64;

    s.buy_mode = BuyMode::X1;
    let mut unlock_secs = [None; TIER_COUNT];
    unlock_secs[0] = Some(0.0);
    let mut rec = Recorder {
        report: SimReport {
            cfg,
            unlock_secs,
            hire_secs: [None; TIER_COUNT],
            upgrade_secs: [None; UPGRADE_COUNT],
            milestones: Vec::new(),
            snapshots: Vec::new(),
            longest_dead_zone_secs: 0.0,
            dead_zone_start_secs: DEAD_ZONE_AFTER_SECS,
            dead_zones: Vec::new(),
            total_purchases: 0,
            all_finite: true,
            income_monotonic: true,
            final_state: GameState::default(),
        },
        last_progress_secs: 0.0,
    };

    let mut idle_since: [Option<f64>; TIER_COUNT] = [None; TIER_COUNT];
    let mut prev_income = math::total_income(&s);
    let mut next_snapshot = 0;

    for n in 0..=steps {
        let now = n as f64 * step;

        // Snapshots (taken before acting at that instant).
        while next_snapshot < SNAPSHOT_MINUTES.len()
            && now + 1e-9 >= f64::from(SNAPSHOT_MINUTES[next_snapshot]) * 60.0
        {
            rec.report.snapshots.push(Snapshot {
                minute: SNAPSHOT_MINUTES[next_snapshot],
                income: math::total_income(&s) + 0.0, // no "-0"
                effective_income: effective_income(&s, reaction),
                cash: s.cash,
            });
            next_snapshot += 1;
        }
        if n == steps {
            break;
        }

        let before = effective_income(&s, reaction);
        optional(&mut s, now, &mut rec);
        if effective_income(&s, reaction) > before * (1. + DEAD_ZONE_GAIN) {
            rec.note_progress(now);
        }

        // Restart idle manual tiers after the reaction delay.
        for (tier, idle) in idle_since.iter_mut().enumerate() {
            let t = &s.tiers[tier];
            if t.owned == 0 || t.automated || t.running {
                *idle = None;
                continue;
            }
            let since = *idle.get_or_insert(now);
            if now - since + 1e-9 >= reaction && math::start_cycle(&mut s, tier) {
                *idle = None;
            }
        }

        // Buy until the bot decides to save.
        for _ in 0..MAX_BUYS_PER_STEP {
            let Decision::Buy(action) = decide(&s, reaction) else {
                break;
            };
            let before = effective_income(&s, reaction);
            if !execute(&mut s, action, now, &mut rec) {
                break;
            }
            let after = effective_income(&s, reaction);
            if after >= before * (1.0 + DEAD_ZONE_GAIN) {
                rec.note_progress(now);
            }
        }

        math::advance(&mut s, step);

        let income = math::total_income(&s);
        if income < prev_income * (1.0 - 1e-12) {
            rec.report.income_monotonic = false;
        }
        prev_income = income;
        if !state_is_finite(&s) {
            rec.report.all_finite = false;
        }
    }

    let end = steps as f64 * step;
    rec.note_progress(end);
    rec.report.final_state = s;
    rec.report
}
