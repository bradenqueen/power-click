//! The current job lives at the top of the scrollable Stats page.
use super::{theme::*, widgets::*};
use crate::economy::{
    data::{TIER_COUNT, UPGRADE_COUNT},
    format::{fmt_count, fmt_money},
    markets, orbital,
};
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
    Project,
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
        p.spawn((
            para("", fonts.semi(FS_LABEL), TEXT_MID),
            Field::Project,
            Node {
                display: Display::None,
                ..default()
            },
        ));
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
                            if job.0 < CAMPAIGN.len() {
                                claim(&mut game.0, job.0);
                            } else {
                                orbital::build(&mut game.0, job.0 - CAMPAIGN.len());
                            }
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
    mut fields: Query<(&Field, &mut Text, &mut Node), Without<Claim>>,
) {
    let s = &game.0;
    let current = CAMPAIGN.get(s.contracts);
    let stage = orbital::STAGES.get(s.orbital_stage);
    let ready = current.map_or_else(|| orbital::ready(s), |job| job.progress(s) == job.target);
    let action = s.contracts + s.orbital_stage;
    for (mut index, mut state, mut node) in &mut buttons {
        set_display(&mut node, current.is_some() || stage.is_some());
        if index.0 != action {
            index.0 = action;
        }
        if state.enabled != ready {
            state.enabled = ready;
        }
    }
    for (field, mut text, mut node) in &mut fields {
        if matches!(field, Field::Project) {
            set_display(&mut node, current.is_none() && stage.is_some());
        }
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
            (None, Field::Title) => format!(
                "ORBITAL SOLAR   {}/{}",
                s.orbital_stage,
                orbital::STAGES.len()
            ),
            (None, Field::Task) => {
                stage.map_or_else(|| "Orbital network complete".into(), |p| p.name.into())
            }
            (None, Field::Project) => {
                if let Some(p) = stage {
                    let units = s.tiers.iter().filter(|t| t.owned >= 100).count();
                    let upgrades = s.upgrades.iter().filter(|&&b| b).count();
                    let full = s
                        .regions
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| markets::stock(s, *i) == markets::capacity(s))
                        .count();
                    let cost = if p.credits > 0 {
                        format!(" and {} reserve credits", fmt_count(p.credits))
                    } else {
                        String::new()
                    };
                    format!(
                        "Tiers at 100: {units}/{TIER_COUNT}   Upgrades: {upgrades}/{UPGRADE_COUNT}\nFull regions: {full}/{}   Reserve: {}\nSpend {}{cost} and all stored lots to add 2 slots per region permanently.",
                        markets::REGIONS.len(),
                        fmt_count(orbital::reserve(s)),
                        fmt_money(p.cash)
                    )
                } else {
                    String::new()
                }
            }
            (None, Field::Reward) => format!("{} slots / region", markets::capacity(s)),
            (None, Field::Action) => "BUILD".into(),
            _ => String::new(),
        };
        set_text(&mut text, &value);
    }
}
