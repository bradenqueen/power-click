//! Export tender card at the top of the Market page.
use super::{theme::*, widgets::*};
use crate::{
    economy::{
        Game,
        contracts::CAMPAIGN,
        format::fmt_money,
        markets::{self, REGIONS},
        tenders,
    },
    state::AppState,
};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

/// Holds the number of tenders delivered when the button was last drawn.
#[derive(Component)]
pub struct Deliver(pub u32);

#[derive(Component)]
pub enum Field {
    Rating,
    Task,
    Terms,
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
        p.spawn(row(SP_2)).with_children(|p| {
            p.spawn(label("EXPORT TENDER", fonts.bold(FS_LABEL), ELECTRIC));
            p.spawn(spacer());
            p.spawn((label("", fonts.bold(FS_LABEL), MONEY), Field::Rating));
        });
        p.spawn((para("", fonts.semi(FS_BODY), TEXT_HI), Field::Task));
        p.spawn((para("", fonts.semi(FS_LABEL), TEXT_MID), Field::Terms));
        p.spawn((
            Deliver(0),
            button(
                ButtonStyle::Buy,
                Node {
                    height: px(44),
                    ..default()
                },
            ),
            observe(
                |ev: On<Activate>,
                 buttons: Query<&Deliver>,
                 state: Res<State<AppState>>,
                 mut game: ResMut<Game>| {
                    if *state.get() == AppState::Playing
                        && let Ok(b) = buttons.get(ev.entity)
                    {
                        tenders::deliver(&mut game.0, b.0);
                    }
                },
            ),
        ))
        .with_children(|p| {
            p.spawn((ink("", fonts.bold(FS_BODY), Ink::Label), Field::Action));
        });
    });
}

pub fn sync(
    game: Res<Game>,
    mut buttons: Query<(&mut Deliver, &mut ButtonState, &mut Node)>,
    mut fields: Query<(&Field, &mut Text)>,
) {
    let s = &game.0;
    let (open, ready) = (tenders::open(s), tenders::ready(s));
    let size = tenders::size(s.tenders);
    for (mut b, mut st, mut node) in &mut buttons {
        set_display(&mut node, open);
        if b.0 != s.tenders {
            b.0 = s.tenders;
        }
        if st.enabled != ready {
            st.enabled = ready;
        }
    }
    for (field, mut text) in &mut fields {
        let value = match field {
            Field::Rating if s.tenders == 0 => String::new(),
            Field::Rating => format!("+{}% ALL PROFITS", tenders::bonus_percent(s)),
            Field::Task if !open => {
                let linked = s.regions.iter().filter(|r| r.connected).count();
                format!(
                    "Opens with every contract paid ({}/{}) and every region connected ({linked}/{}).",
                    s.contracts,
                    CAMPAIGN.len(),
                    REGIONS.len()
                )
            }
            Field::Task => format!("Deliver {size} lots from each region"),
            Field::Terms if open && tenders::needs_storage(s) => format!(
                "Stores hold {}. Build the next Orbital Solar stage in Stats for more room.",
                markets::capacity(s)
            ),
            Field::Terms => {
                let gain = if s.tenders < tenders::RATED {
                    format!("+{}% to all profits for good. ", tenders::STEP_PERCENT)
                } else {
                    String::new()
                };
                let per = tenders::PER_POINT;
                format!(
                    "Pays {}% of par. {gain}1 research point in {}.",
                    tenders::PRICE,
                    per - s.tenders % per
                )
            }
            Field::Action if ready => {
                format!("DELIVER   +{}", fmt_money(tenders::reward(s)))
            }
            Field::Action => format!("{} / {size} LOTS EACH", tenders::stocked(s)),
        };
        set_text(&mut text, &value);
    }
}
