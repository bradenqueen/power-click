//! EconomyPlugin: Game resource, wall clock tick, request handlers. Owned by A1.
pub mod achievements;
pub mod contracts;
pub mod data;
pub mod demand;
pub mod format;
pub mod markets;
pub mod math;
pub mod model;
pub mod orbital;
pub mod prestige;
pub mod research;
pub mod tenders;

use std::time::Instant;

use bevy::prelude::*;
use data::TIER_COUNT;
use model::{GameState, Payout};

use crate::messages::{
    BuyRequested, CycleCompleted, HireRequested, Hired, MilestoneReached, Purchased, SetBuyMode,
    StartCycleRequested, TierUnlocked, UpgradeBought, UpgradeRequested,
};
use crate::state::{AppState, GameSet};

#[derive(Resource, Default, Debug, Clone)]
pub struct Game(pub GameState);

/// Longest single tick (s); longer stalls are truncated.
pub const MAX_TICK_SECS: f64 = 3600.0;
/// Continuous tiers emit one batched `CycleCompleted` this often (s).
pub const CONTINUOUS_EMIT_SECS: f64 = 0.5;

/// Real-time clock for the economy (PLAN §4.4). `Time<Virtual>` clamps deltas,
/// so the economy measures wall time itself.
#[derive(Resource, Debug, Clone, Copy)]
pub struct WallClock {
    pub last: Instant,
    /// Tests: when `Some(dt)`, every tick advances by exactly `dt` seconds
    /// instead of measuring wall time.
    pub manual_dt: Option<f64>,
}

impl Default for WallClock {
    fn default() -> Self {
        Self {
            last: Instant::now(),
            manual_dt: None,
        }
    }
}

impl WallClock {
    /// A clock that advances by a fixed `dt` per tick (deterministic tests).
    pub fn manual(dt: f64) -> Self {
        Self {
            last: Instant::now(),
            manual_dt: Some(dt),
        }
    }

    /// Seconds to advance this frame, clamped to `[0, MAX_TICK_SECS]`.
    fn take_dt(&mut self) -> f64 {
        let now = Instant::now();
        let dt = self
            .manual_dt
            .unwrap_or_else(|| now.saturating_duration_since(self.last).as_secs_f64());
        self.last = now;
        if dt.is_nan() {
            0.0
        } else {
            dt.clamp(0.0, MAX_TICK_SECS)
        }
    }
}

/// Accumulates payouts of continuous tiers between `CycleCompleted` emissions.
#[derive(Resource, Debug, Default, Clone)]
pub struct ContinuousBatch {
    pub pending: [Payout; TIER_COUNT],
    pub elapsed: f64,
}

pub struct EconomyPlugin;

impl Plugin for EconomyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Game>()
            .init_resource::<WallClock>()
            .init_resource::<ContinuousBatch>()
            .add_systems(OnEnter(AppState::Playing), reset_clock)
            .add_systems(
                Update,
                (
                    tick,
                    handle_set_buy_mode,
                    handle_start_cycle,
                    handle_buy,
                    handle_hire,
                    handle_upgrade,
                )
                    .chain()
                    .in_set(GameSet::Economy),
            );
    }
}

/// Time spent in Loading / the offline modal is not paid again (offline
/// earnings were credited at load).
fn reset_clock(mut clock: ResMut<WallClock>) {
    clock.last = Instant::now();
}

fn tick(
    mut game: ResMut<Game>,
    mut clock: ResMut<WallClock>,
    mut batch: ResMut<ContinuousBatch>,
    mut out: MessageWriter<CycleCompleted>,
) {
    let dt = clock.take_dt();
    let s = &mut game.0;
    let continuous: [bool; TIER_COUNT] = std::array::from_fn(|i| math::is_continuous(s, i));
    let pays = math::advance(s, dt);

    batch.elapsed += dt;
    let flush = batch.elapsed >= CONTINUOUS_EMIT_SECS;
    if flush {
        batch.elapsed = 0.0;
    }
    for (tier, p) in pays.iter().enumerate() {
        let mut emit = Payout::default();
        if continuous[tier] {
            let acc = &mut batch.pending[tier];
            acc.cycles = acc.cycles.saturating_add(p.cycles);
            acc.amount += p.amount;
            if flush {
                emit = std::mem::take(acc);
            }
        } else {
            // Tier stopped being continuous (shouldn't happen): flush leftovers.
            let acc = std::mem::take(&mut batch.pending[tier]);
            emit.cycles = p.cycles.saturating_add(acc.cycles);
            emit.amount = p.amount + acc.amount;
        }
        if emit.cycles > 0 || emit.amount > 0.0 {
            out.write(CycleCompleted {
                tier,
                cycles: emit.cycles,
                amount: emit.amount,
            });
        }
    }
}

fn handle_set_buy_mode(mut game: ResMut<Game>, mut reader: MessageReader<SetBuyMode>) {
    for SetBuyMode(mode) in reader.read() {
        if game.0.buy_mode != *mode {
            game.0.buy_mode = *mode;
        }
    }
}

fn handle_start_cycle(mut game: ResMut<Game>, mut reader: MessageReader<StartCycleRequested>) {
    for req in reader.read() {
        math::start_cycle(&mut game.0, req.tier);
    }
}

fn handle_buy(
    mut game: ResMut<Game>,
    mut reader: MessageReader<BuyRequested>,
    mut purchased: MessageWriter<Purchased>,
    mut unlocked: MessageWriter<TierUnlocked>,
    mut milestones: MessageWriter<MilestoneReached>,
) {
    for req in reader.read() {
        let Some(o) = math::try_buy(&mut game.0, req.tier) else {
            continue;
        };
        purchased.write(Purchased {
            tier: o.tier,
            count: o.count,
            cost: o.cost,
        });
        if o.unlocked {
            unlocked.write(TierUnlocked { tier: o.tier });
        }
        for m in o.milestones {
            milestones.write(MilestoneReached(m));
        }
    }
}

fn handle_hire(
    mut game: ResMut<Game>,
    mut reader: MessageReader<HireRequested>,
    mut hired: MessageWriter<Hired>,
) {
    for req in reader.read() {
        if math::try_hire(&mut game.0, req.tier) {
            hired.write(Hired { tier: req.tier });
        }
    }
}

fn handle_upgrade(
    mut game: ResMut<Game>,
    mut reader: MessageReader<UpgradeRequested>,
    mut bought: MessageWriter<UpgradeBought>,
) {
    for req in reader.read() {
        if math::try_upgrade(&mut game.0, req.id) {
            bought.write(UpgradeBought { id: req.id });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::messages::add_messages;
    use bevy::state::app::StatesPlugin;

    fn app(dt: f64) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<AppState>();
        add_messages(&mut app);
        app.configure_sets(Update, GameSet::Economy.run_if(in_state(AppState::Playing)))
            .add_plugins(EconomyPlugin)
            .insert_resource(WallClock::manual(dt));
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Playing);
        app.update();
        app
    }

    fn cycles(app: &mut App) -> Vec<CycleCompleted> {
        app.world_mut()
            .resource_mut::<Messages<CycleCompleted>>()
            .drain()
            .collect()
    }

    #[test]
    fn plugin_buy_and_cycle() {
        let mut app = app(0.1);
        app.world_mut().resource_mut::<Game>().0.cash = 100.0;
        app.world_mut().write_message(BuyRequested { tier: 1 });
        app.world_mut()
            .write_message(StartCycleRequested { tier: 0 });
        app.update();
        let g = &app.world().resource::<Game>().0;
        assert_eq!(g.tiers[1].owned, 1);
        assert!(g.tiers[0].running);
        let n = app.world().resource::<Messages<TierUnlocked>>().len();
        assert_eq!(n, 1);
        cycles(&mut app);
        for _ in 0..7 {
            app.update();
        }
        let c = cycles(&mut app);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].tier, 0);
        assert_eq!(c[0].cycles, 1);
    }

    #[test]
    fn plugin_continuous_batches_every_half_second() {
        let mut app = app(0.1);
        {
            let s = &mut app.world_mut().resource_mut::<Game>().0;
            s.tiers[0].owned = 400;
            s.tiers[0].automated = true;
            s.tiers[0].running = true;
        }
        cycles(&mut app);
        let cash0 = app.world().resource::<Game>().0.cash;
        let mut msgs = Vec::new();
        for _ in 0..10 {
            app.update();
            msgs.extend(cycles(&mut app));
        }
        assert!((2..=3).contains(&msgs.len()), "{}", msgs.len());
        let paid: f64 = msgs.iter().map(|m| m.amount).sum();
        let cash = app.world().resource::<Game>().0.cash - cash0;
        assert!(paid > 0.0 && paid <= cash * (1.0 + 1e-9));
    }
}
