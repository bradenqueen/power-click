//! Keep the active objective visible while building. A short order temporarily
//! takes the same space so the grid never shifts under a player's pointer.
use super::{theme::*, widgets::*};
use crate::{
    economy::{
        Game,
        contracts::{self, CAMPAIGN},
        demand,
        format::fmt_money,
        tenders,
    },
    state::AppState,
};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

#[derive(Component, Clone, Copy, PartialEq)]
pub enum Action {
    Order(u64),
    Job(usize),
    Tender(u32),
    None,
}

#[derive(Component)]
pub enum Field {
    Name,
    Body,
    Button,
}

pub fn spawn(p: &mut ChildSpawnerCommands, fonts: &Fonts) {
    p.spawn(panel(
        1,
        Node {
            margin: UiRect::bottom(px(SP_2)),
            padding: UiRect::axes(px(SP_3), px(SP_2)),
            flex_shrink: 0.,
            ..row(SP_2)
        },
    ))
    .with_children(|p| {
        p.spawn(Node {
            flex_grow: 1.,
            min_width: px(0),
            ..column(1.)
        })
        .with_children(|p| {
            p.spawn((label("", fonts.bold(FS_LABEL), MONEY), Field::Name));
            p.spawn((para("", fonts.semi(FS_BODY), TEXT_HI), Field::Body));
        });
        p.spawn((
            Action::None,
            button(ButtonStyle::Buy, sized(98., 44.)),
            observe(
                |ev: On<Activate>,
                 buttons: Query<&Action>,
                 state: Res<State<AppState>>,
                 mut game: ResMut<Game>| {
                    if *state.get() != AppState::Playing {
                        return;
                    }
                    match buttons.get(ev.entity) {
                        Ok(Action::Order(id)) => {
                            demand::accept(&mut game.0, *id);
                        }
                        Ok(Action::Job(i)) => {
                            contracts::claim(&mut game.0, *i);
                        }
                        Ok(Action::Tender(id)) => {
                            tenders::deliver(&mut game.0, *id);
                        }
                        _ => {}
                    }
                },
            ),
        ))
        .with_children(|p| {
            p.spawn((ink("", fonts.bold(FS_LABEL), Ink::Label), Field::Button));
        });
    });
}

pub fn sync(
    game: Res<Game>,
    mut buttons: Query<(&mut Action, &mut ButtonState)>,
    mut fields: Query<(&Field, &mut Text)>,
) {
    let s = &game.0;
    let (action, name, body, button) = if let Some(o) = demand::offer(s) {
        (
            Action::Order(o.id),
            format!("{}   {}s left", o.name, o.left),
            format!("{}s bonus   +{}", demand::bonus_secs(s), fmt_money(o.bonus)),
            "ACCEPT".into(),
        )
    } else if let Some(job) = CAMPAIGN.get(s.contracts) {
        let done = job.progress(s);
        let (action, button) = if done == job.target {
            (Action::Job(s.contracts), "CLAIM".into())
        } else {
            (Action::None, format!("{done} / {}", job.target))
        };
        (
            action,
            format!("CONTRACT   +{}   +1 RP", fmt_money(job.reward)),
            job.task.into(),
            button,
        )
    } else if crate::economy::orbital::ready(s) {
        // Building spends every stored lot, so it comes before the next tender.
        (
            Action::None,
            "ORBITAL SOLAR   /   STATS".into(),
            "Ready to build".into(),
            "READY".into(),
        )
    } else if tenders::open(s) && !tenders::needs_storage(s) {
        let size = tenders::size(s.tenders);
        let (action, button) = if tenders::ready(s) {
            (Action::Tender(s.tenders), "DELIVER".into())
        } else {
            (Action::None, format!("{} / {size}", tenders::stocked(s)))
        };
        (
            action,
            format!("EXPORT TENDER   +{}", fmt_money(tenders::reward(s))),
            format!("{size} lots from each region"),
            button,
        )
    } else if let Some(stage) = crate::economy::orbital::STAGES.get(s.orbital_stage) {
        (
            Action::None,
            "ORBITAL SOLAR   /   STATS".into(),
            stage.name.into(),
            format!(
                "{}/{}",
                s.orbital_stage,
                crate::economy::orbital::STAGES.len()
            ),
        )
    } else {
        let left = demand::PERIOD - s.play_secs as u64 % demand::PERIOD;
        let body = if s.tiers.iter().any(|t| t.automated) {
            "Next demand event"
        } else {
            "Hire crew for demand events"
        };
        (
            Action::None,
            "ALL CONTRACTS PAID".into(),
            body.into(),
            format!("{left}s"),
        )
    };
    for (mut current, mut state) in &mut buttons {
        if *current != action {
            *current = action;
        }
        let enabled = action != Action::None;
        if state.enabled != enabled {
            state.enabled = enabled;
        }
    }
    for (field, mut text) in &mut fields {
        set_text(
            &mut text,
            match field {
                Field::Name => &name,
                Field::Body => &body,
                Field::Button => &button,
            },
        );
    }
}
