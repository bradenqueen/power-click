//! Marker components shared between UI (writer) and FX (reader). Contract from PLAN.md §4.3.
use crate::economy::model::BuyMode;
use bevy::prelude::*;

#[derive(Component)]
pub struct TierCard(pub usize);
/// Click = start manual cycle.
#[derive(Component)]
pub struct TierBadge(pub usize);
#[derive(Component)]
pub struct BuyButton(pub usize);
#[derive(Component)]
pub struct HireButton(pub usize);
/// Has Overflow::clip; FX adds sheen/stripes as children.
#[derive(Component)]
pub struct ProgressTrack(pub usize);
#[derive(Component)]
pub struct ProgressFill(pub usize);
#[derive(Component)]
pub struct UpgradeButton(pub usize);
#[derive(Component)]
pub struct BuyModeButton(pub BuyMode);
#[derive(Component)]
pub struct CashLabel;
#[derive(Component)]
pub struct IncomeLabel;
/// UI inserts/removes on buttons; FX pulses glow.
#[derive(Component)]
pub struct Affordable;
/// UI inserts/removes on ProgressTrack when cycle < FAST_VISUAL_CYCLE_SECS.
#[derive(Component)]
pub struct FastCycle;
/// Full-screen absolute root, GlobalZIndex(100), spawned by FX.
#[derive(Component)]
pub struct FxLayer;
/// Blades parent in the Wind icon; FX spins it while tier 4 (index 3) runs.
#[derive(Component)]
pub struct WindRotor;
/// The `AUTO` chip on a card (shown once the operator is hired); FX may pop it on `Hired`.
#[derive(Component)]
pub struct AutoChip(pub usize);
/// Full-screen dimmed backdrop of the offline "Welcome back" modal (FX may fade it in).
#[derive(Component)]
pub struct OfflineBackdrop;
/// The offline modal panel itself (FX may scale it in).
#[derive(Component)]
pub struct OfflineModal;
