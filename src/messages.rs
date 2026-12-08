//! All buffered messages (frozen contract, owned by LEAD).
use crate::economy::model::{BuyMode, Milestone};
use bevy::prelude::*;

// ---- Requests (UI -> Economy) ----
#[derive(Message, Clone, Copy, Debug)]
pub struct BuyRequested {
    pub tier: usize,
}
#[derive(Message, Clone, Copy, Debug)]
pub struct StartCycleRequested {
    pub tier: usize,
}
#[derive(Message, Clone, Copy, Debug)]
pub struct HireRequested {
    pub tier: usize,
}
#[derive(Message, Clone, Copy, Debug)]
pub struct UpgradeRequested {
    pub id: usize,
}
#[derive(Message, Clone, Copy, Debug)]
pub struct SetBuyMode(pub BuyMode);

// ---- Results (Economy -> UI / FX) ----
#[derive(Message, Clone, Copy, Debug)]
pub struct Purchased {
    pub tier: usize,
    pub count: u32,
    pub cost: f64,
}
#[derive(Message, Clone, Copy, Debug)]
pub struct TierUnlocked {
    pub tier: usize,
}
#[derive(Message, Clone, Copy, Debug)]
pub struct Hired {
    pub tier: usize,
}
#[derive(Message, Clone, Copy, Debug)]
pub struct UpgradeBought {
    pub id: usize,
}
/// At most one per tier per frame.
#[derive(Message, Clone, Copy, Debug)]
pub struct CycleCompleted {
    pub tier: usize,
    pub cycles: u64,
    pub amount: f64,
}
#[derive(Message, Clone, Copy, Debug)]
pub struct MilestoneReached(pub Milestone);
#[derive(Message, Clone, Copy, Debug)]
pub struct Saved;

pub fn add_messages(app: &mut App) {
    app.add_message::<BuyRequested>()
        .add_message::<StartCycleRequested>()
        .add_message::<HireRequested>()
        .add_message::<UpgradeRequested>()
        .add_message::<SetBuyMode>()
        .add_message::<Purchased>()
        .add_message::<TierUnlocked>()
        .add_message::<Hired>()
        .add_message::<UpgradeBought>()
        .add_message::<CycleCompleted>()
        .add_message::<MilestoneReached>()
        .add_message::<Saved>();
}
