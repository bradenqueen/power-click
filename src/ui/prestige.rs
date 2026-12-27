use super::{
    hud::CashDisplay,
    layout::LayoutMode,
    side_panel::{ActiveTab, PhonePage, Tab},
    theme::*,
    widgets::*,
};
use crate::economy::format::{fmt_count, fmt_money};
use crate::{
    economy::{ContinuousBatch, Game, prestige},
    messages::Saved,
    save::SaveCtx,
    state::AppState,
};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

#[derive(Resource, Default)]
pub struct Review {
    armed: bool,
    failed: bool,
}

#[derive(Component, Copy, Clone, PartialEq)]
pub enum Action {
    Review,
    Cancel,
    Confirm,
}

#[derive(Component)]
pub enum Field {
    Credits,
    Offer,
    Warning,
}

pub fn spawn(p: &mut ChildSpawnerCommands, fonts: &Fonts) {
    p.spawn(panel(
        1,
        Node {
            flex_shrink: 0.,
            padding: UiRect::all(px(SP_3)),
            ..column(SP_2)
        },
    ))
    .with_children(|p| {
        p.spawn(label("CARBON CREDITS", fonts.bold(FS_LABEL), ELECTRIC));
        p.spawn((para("", fonts.bold(FS_BODY), MONEY), Field::Credits));
        p.spawn((para("", fonts.semi(FS_LABEL), TEXT_MID), Field::Offer));
        p.spawn((para("", fonts.semi(FS_LABEL), TEXT_HI), Field::Warning));
        p.spawn(row(SP_2)).with_children(|p| {
            for (action, title) in [
                (Action::Review, "REVIEW"),
                (Action::Cancel, "CANCEL"),
                (Action::Confirm, "RESET GRID"),
            ] {
                p.spawn((
                    action,
                    button(ButtonStyle::Ghost, sized(110., 44.)),
                    observe(
                        move |_: On<Activate>,
                              state: Res<State<AppState>>,
                              mut game: ResMut<Game>,
                              mut review: ResMut<Review>,
                              ctx: Option<ResMut<SaveCtx>>,
                              mut cash: ResMut<CashDisplay>,
                              mut batch: ResMut<ContinuousBatch>,
                              mut saved: MessageWriter<Saved>| {
                            if *state.get() != AppState::Playing {
                                return;
                            }
                            match action {
                                Action::Review => {
                                    review.armed = prestige::available(&game.0) > 0;
                                    review.failed = false;
                                }
                                Action::Cancel => review.armed = false,
                                Action::Confirm if review.armed => {
                                    review.armed = false;
                                    if ctx.is_some_and(|mut ctx| ctx.restart_grid(&mut game)) {
                                        cash.init = false;
                                        *batch = Default::default();
                                        saved.write(Saved);
                                    } else {
                                        review.failed = true;
                                    }
                                }
                                _ => {}
                            }
                        },
                    ),
                ))
                .with_children(|p| {
                    p.spawn(label(
                        title,
                        fonts.bold(FS_LABEL),
                        if action == Action::Confirm {
                            DANGER
                        } else {
                            TEXT_HI
                        },
                    ));
                });
            }
        });
    });
}

pub fn sync(
    game: Res<Game>,
    mut review: ResMut<Review>,
    mode: Res<LayoutMode>,
    tab: Res<ActiveTab>,
    page: Res<PhonePage>,
    mut buttons: Query<(&Action, &mut Node)>,
    mut fields: Query<(&Field, &mut Text)>,
) {
    let visible = match *mode {
        LayoutMode::Desktop => tab.0 == Tab::Stats,
        LayoutMode::Phone => page.0 == Some(Tab::Stats),
    };
    if !visible && review.armed {
        review.armed = false;
    }
    let s = &game.0;
    let incoming = prestige::available(s);
    let boost = prestige::bonus_percent(s.credits);
    let additional = prestige::bonus_percent(s.credits.saturating_add(incoming)) - boost;
    let reserve = crate::economy::orbital::reserve(s);
    for (action, mut node) in &mut buttons {
        set_display(
            &mut node,
            incoming > 0 && ((*action == Action::Review) != review.armed),
        );
    }
    for (field, mut text) in &mut fields {
        let value=match field {
            Field::Credits=>format!("{} total   +{boost}% profit   {} reserve",fmt_count(s.credits),fmt_count(reserve)),
            Field::Offer if incoming>0=>format!("New grid: +{} credits (+{additional}% profit, +{} reserve).",fmt_count(incoming),fmt_count(incoming-additional/2)),
            Field::Offer if s.credits==u32::MAX=>"Maximum credits reached.".into(),
            Field::Offer=>format!("Next credit at {} lifetime. First 100 add +2% each. Extras fund Orbital Solar.",fmt_money(prestige::next_target(s))),
            Field::Warning if review.failed=>"Could not save. Your grid is unchanged.".into(),
            Field::Warning if review.armed=>"Permanent reset! Lose cash, tiers, crew, upgrades, regions and stored lots. Keep orbital stages, credits, achievements, contracts, research and lifetime totals.".into(),
            Field::Warning if incoming>0=>"Review what resets before committing.".into(),
            Field::Warning=>"Claim new credits by resetting the grid.".into(),
        };
        set_text(&mut text, &value);
    }
}
