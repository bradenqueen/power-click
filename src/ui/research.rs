use super::{side_panel::header, theme::*, widgets::*};
use crate::{
    economy::{
        Game,
        research::{self, TECH},
    },
    state::AppState,
};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

#[derive(Component)]
pub struct Learn(pub usize);
/// Card of one technology, hidden once learned like bought upgrades.
#[derive(Component)]
pub struct TechCard(usize);
#[derive(Component)]
pub enum Field {
    Points,
    Action(usize),
}

pub fn spawn(p: &mut ChildSpawnerCommands, fonts: &Fonts) {
    header(
        p,
        fonts,
        "RESEARCH",
        (label("", fonts.bold(FS_BODY), MONEY), Field::Points),
    );
    p.spawn(para(
        "Each paid contract gives 1 research point. Later, so does every 5th export tender.",
        fonts.semi(FS_LABEL),
        TEXT_MID,
    ));
    for (i, t) in TECH.iter().enumerate() {
        p.spawn((
            TechCard(i),
            panel(
                1,
                Node {
                    flex_shrink: 0.,
                    padding: UiRect::all(px(SP_2)),
                    ..row(SP_2)
                },
            ),
        ))
        .with_children(|p| {
            p.spawn(Node {
                flex_grow: 1.,
                min_width: px(0),
                ..column(1.)
            })
            .with_children(|p| {
                p.spawn(label(t.name, fonts.bold(FS_BODY), TEXT_HI));
                p.spawn(label(t.effect, fonts.semi(FS_LABEL), ENERGY));
                if !t.parents.is_empty() {
                    let parents = t
                        .parents
                        .iter()
                        .map(|&j| TECH[j].name)
                        .collect::<Vec<_>>()
                        .join(" + ");
                    p.spawn(para(
                        format!("Requires {parents}"),
                        fonts.semi(FS_LABEL),
                        TEXT_MID,
                    ));
                }
            });
            p.spawn((
                Learn(i),
                button(ButtonStyle::Buy, sized(86., 44.)),
                observe(
                    move |_: On<Activate>, state: Res<State<AppState>>, mut game: ResMut<Game>| {
                        if *state.get() == AppState::Playing {
                            research::learn(&mut game.0, i);
                        }
                    },
                ),
            ))
            .with_children(|p| {
                p.spawn((ink("", fonts.bold(FS_LABEL), Ink::Label), Field::Action(i)));
            });
        });
    }
}

pub fn sync(
    game: Res<Game>,
    mut buttons: Query<(&Learn, &mut ButtonState)>,
    mut cards: Query<(&TechCard, &mut Node)>,
    mut fields: Query<(&Field, &mut Text)>,
) {
    let s = &game.0;
    for (card, mut node) in &mut cards {
        set_display(&mut node, !research::learned(s, card.0));
    }
    for (id, mut st) in &mut buttons {
        let enabled = research::can_learn(s, id.0);
        if st.enabled != enabled {
            st.enabled = enabled;
        }
    }
    for (field, mut text) in &mut fields {
        let value = match *field {
            Field::Points => {
                let known = (0..TECH.len()).filter(|&i| research::learned(s, i)).count();
                format!(
                    "{} RP   {known}/{} learned",
                    research::points(s),
                    TECH.len()
                )
            }
            Field::Action(i) if TECH[i].parents.iter().any(|&p| !research::learned(s, p)) => {
                "LOCKED".into()
            }
            Field::Action(i) => format!("{} RP", TECH[i].cost),
        };
        set_text(&mut text, &value);
    }
}
