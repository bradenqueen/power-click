use super::{side_panel::header, theme::*, widgets::*};
use crate::{
    economy::{
        Game,
        data::TIERS,
        format::fmt_money,
        markets::{self, REGIONS},
        tenders,
    },
    state::AppState,
};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

#[derive(Component)]
pub struct Dispatch {
    pub region: usize,
    quote: u32,
    selling: bool,
}

#[derive(Component)]
pub enum Field {
    Price,
    Forecast,
    Status(usize),
    Action(usize),
}

pub fn spawn(p: &mut ChildSpawnerCommands, fonts: &Fonts) {
    header(
        p,
        fonts,
        "REGIONAL GRID",
        (label("", fonts.bold(FS_BODY), MONEY), Field::Price),
    );
    p.spawn((label("", fonts.semi(FS_LABEL), ELECTRIC), Field::Forecast));
    p.spawn(para("Each region adds +1% to all profits and stores export lots while you play. Sell now or wait for a better price.",fonts.semi(FS_LABEL),TEXT_MID));
    for (i, r) in REGIONS.iter().enumerate() {
        p.spawn(panel(
            1,
            Node {
                flex_shrink: 0.,
                padding: UiRect::all(px(SP_2)),
                ..column(SP_1)
            },
        ))
        .with_children(|p| {
            p.spawn(label(r.name, fonts.bold(FS_BODY), TEXT_HI));
            p.spawn((para("", fonts.semi(FS_LABEL), TEXT_MID), Field::Status(i)));
            p.spawn((
                Dispatch {
                    region: i,
                    quote: 0,
                    selling: false,
                },
                button(
                    ButtonStyle::Buy,
                    Node {
                        height: px(44),
                        ..default()
                    },
                ),
                observe(
                    |ev: On<Activate>,
                     buttons: Query<&Dispatch>,
                     state: Res<State<AppState>>,
                     mut game: ResMut<Game>| {
                        if *state.get() != AppState::Playing {
                            return;
                        }
                        let Ok(b) = buttons.get(ev.entity) else {
                            return;
                        };
                        if b.selling {
                            markets::sell(&mut game.0, b.region, b.quote);
                        } else {
                            markets::connect(&mut game.0, b.region);
                        }
                    },
                ),
            ))
            .with_children(|p| {
                p.spawn((ink("", fonts.bold(FS_BODY), Ink::Label), Field::Action(i)));
            });
        });
    }
}

pub fn sync(
    game: Res<Game>,
    mut buttons: Query<(&mut Dispatch, &mut ButtonState, &mut ButtonStyle)>,
    mut fields: Query<(&Field, &mut Text)>,
) {
    let s = &game.0;
    let (quote, next, seconds) = markets::quote(s.play_secs);
    let crew = s.tiers.iter().filter(|t| t.automated).count();
    // Lots saved for a tender can still be sold, but that is not the main action.
    let saving = tenders::open(s) && !tenders::needs_storage(s);
    for (mut b, mut st, mut style) in &mut buttons {
        let i = b.region;
        let selling = s.regions[i].connected;
        let wanted = if selling && saving {
            ButtonStyle::Ghost
        } else {
            ButtonStyle::Buy
        };
        if *style != wanted {
            *style = wanted;
            st.restyle();
        }
        if b.selling != selling || b.quote != quote {
            b.selling = selling;
            b.quote = quote;
        }
        let enabled = if selling {
            markets::stock(s, i) > 0
        } else {
            markets::qualifies(s, i) && s.cash >= REGIONS[i].price
        };
        if st.enabled != enabled {
            st.enabled = enabled;
        }
    }
    for (field, mut text) in &mut fields {
        let value = match *field {
            Field::Price => format!("MARKET {quote}%"),
            Field::Forecast => format!("Next price {next}% in {seconds}s"),
            Field::Status(i) if s.regions[i].connected => format!(
                "Online   +1% profit   |   {}/{} lots {}",
                markets::stock(s, i),
                markets::capacity(s),
                if saving { "saved for tender" } else { "stored" }
            ),
            Field::Status(i) => {
                let r = &REGIONS[i];
                format!(
                    "{} {}/{}   |   Crew {}/{}",
                    TIERS[r.tier].name,
                    s.tiers[r.tier].owned.min(r.units),
                    r.units,
                    crew.min(r.crew),
                    r.crew
                )
            }
            Field::Action(i) if !s.regions[i].connected => {
                format!("CONNECT   {}", fmt_money(REGIONS[i].price))
            }
            Field::Action(i) if markets::stock(s, i) == 0 => format!(
                "NEXT LOT IN {}s",
                (markets::batch_secs(s) - (s.play_secs - s.regions[i].since)).ceil() as u32
            ),
            Field::Action(i) => format!("SELL ALL   +{}", fmt_money(markets::proceeds(s, i))),
        };
        set_text(&mut text, &value);
    }
}
