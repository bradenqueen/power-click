//! FxPlugin: tweens, button feel and juice effects (PLAN.md §6.5). Owned by A4.
pub mod ease;
pub mod effects;
pub mod tween;

use crate::state::{GameSet, SaveSystems};
use bevy::prelude::*;

pub use tween::{Repeat, ScaleMul, Tween, TweenTarget};

pub struct FxPlugin;

impl Plugin for FxPlugin {
    fn build(&self, app: &mut App) {
        use effects::*;
        app.init_resource::<FxRng>()
            .init_resource::<FxSeq>()
            .init_resource::<FloatLimiter>()
            .init_resource::<ToastQueue>()
            .init_resource::<RotorSpin>()
            .add_systems(Startup, spawn_fx_layer.after(SaveSystems::Load))
            .add_systems(
                Update,
                (
                    // Spawners / message readers first, then the drivers that animate them.
                    (
                        register_buttons,
                        track_decor,
                        floating_income,
                        purchase_burst,
                        queue_toasts,
                        unlock_reveal,
                        hired_pop,
                        offline_modal_in,
                    ),
                    (drive_toasts, enforce_cap),
                    tween::drive_tweens,
                    (button_feel, drive_particles, spin_rotor),
                )
                    .chain()
                    .in_set(GameSet::Fx),
            );
    }
}
