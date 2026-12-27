//! The current job lives at the top of the scrollable Stats page.
use super::{theme::*, widgets::*};
use crate::economy::format::fmt_money;
use crate::{
    economy::{
        Game,
        contracts::{CAMPAIGN, claim},
    },
    state::AppState,
};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

#[derive(Component)]
pub struct Claim(pub usize);

#[derive(Component)]
pub enum Field {
    Title,
    Task,
    Reward,
    Action,
}

pub fn spawn(p: &mut ChildSpawnerCommands, fonts: &Fonts) {
    p.spawn(panel(
        1,
        Node {
            padding: UiRect::all(px(SP_3)),
            flex_shrink: 0.,
            ..column(SP_2)
        },
    ))
    .with_children(|p| {
        p.spawn((label("", fonts.bold(FS_LABEL), ELECTRIC), Field::Title));
        p.spawn((para("", fonts.semi(FS_BODY), TEXT_HI), Field::Task));
        p.spawn(row(SP_2)).with_children(|p| {
            p.spawn((label("", fonts.bold(FS_BODY), MONEY), Field::Reward));
            p.spawn(spacer());
            p.spawn((
                Claim(0),
                button(ButtonStyle::Buy, sized(112., 44.)),
                observe(
                    |ev: On<Activate>,
                     buttons: Query<&Claim>,
                     state: Res<State<AppState>>,
                     mut game: ResMut<Game>| {
                        if *state.get() == AppState::Playing
                            && let Ok(job) = buttons.get(ev.entity)
                        {
                            claim(&mut game.0, job.0);
                        }
                    },
                ),
            ))
            .with_children(|p| {
                p.spawn((ink("", fonts.bold(FS_BODY), Ink::Label), Field::Action));
            });
        });
    });
}

pub fn sync(
    game: Res<Game>,
    mut buttons: Query<(&mut Claim, &mut ButtonState, &mut Node)>,
    mut fields: Query<(&Field, &mut Text)>,
) {
    let s = &game.0;
    let current = CAMPAIGN.get(s.contracts);
    let ready = current.is_some_and(|job| job.progress(s) == job.target);
    for (mut index, mut state, mut node) in &mut buttons {
        set_display(&mut node, current.is_some());
        if index.0 != s.contracts {
            index.0 = s.contracts;
        }
        if state.enabled != ready {
            state.enabled = ready;
        }
    }
    for (field, mut text) in &mut fields {
        let value = match (current, field) {
            (Some(job), Field::Title) => format!(
                "CONTRACT {}/{}   {}",
                s.contracts + 1,
                CAMPAIGN.len(),
                job.client
            ),
            (Some(job), Field::Task) => job.task.into(),
            (Some(job), Field::Reward) => format!("+{}   +1 RP", fmt_money(job.reward)),
            (Some(_), Field::Action) if ready => "CLAIM".into(),
            (Some(job), Field::Action) => format!("{} / {}", job.progress(s), job.target),
            (None, Field::Title) => "CONTRACTS COMPLETE".into(),
            (None, Field::Task) => "Every customer is connected.".into(),
            (None, Field::Reward) => format!("{} RP earned", CAMPAIGN.len()),
            _ => String::new(),
        };
        set_text(&mut text, &value);
    }
}
