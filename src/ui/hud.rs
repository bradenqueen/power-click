//! Top bar (logo, cash roll-up, income, save blip) and the floating buy-mode pill.
use super::UiSnapshot;
use super::icons::{spawn_bolt, spawn_check};
use super::markers::{BuyModeButton, CashLabel, IncomeLabel};
use super::phone::Adapt;
use super::theme::*;
use super::widgets::*;
use crate::economy::Game;
use crate::economy::format::{fmt_money, fmt_money_long, fmt_rate};
use crate::economy::model::BuyMode;
use crate::messages::{Saved, SetBuyMode};
use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

/// Displayed (rolled-up) cash value.
#[derive(Resource, Default)]
pub struct CashDisplay {
    pub value: f64,
    pub init: bool,
}

#[derive(Resource, Default)]
pub struct SavedBlipTimer {
    /// Seconds since the last `Saved`; `None` = idle.
    pub t: Option<f32>,
}

#[derive(Component)]
pub struct CashCaption;
/// Parts of the "✓ Saved" blip whose alpha is animated.
#[derive(Component, Clone)]
pub struct SavedInk;

pub fn spawn_top_bar(p: &mut ChildSpawnerCommands, fonts: &Fonts) {
    p.spawn((
        Node {
            height: px(TOP_BAR_H),
            flex_shrink: 0.0,
            padding: UiRect::axes(px(SP_5), px(0)),
            border: UiRect::bottom(px(1)),
            column_gap: px(SP_5),
            ..row(0.0)
        },
        BackgroundColor(BG_1),
        BorderColor {
            bottom: ELECTRIC.with_alpha(0.35),
            ..BorderColor::DEFAULT
        },
        BoxShadow::new(
            Color::srgba(0.0, 0.0, 0.0, 0.45),
            px(0),
            px(2),
            px(0),
            px(16),
        ),
        ZIndex(2),
        Adapt::TopBar,
    ))
    .with_children(|p| {
        // Phone only: small bolt in front of the cash.
        p.spawn((
            Node {
                display: Display::None,
                ..default()
            },
            Adapt::PhoneOnly,
            Pickable::IGNORE,
        ))
        .with_children(|p| spawn_bolt(p, 22.0, MONEY));
        // Logo.
        p.spawn((
            Node {
                width: px(250),
                ..row(SP_3)
            },
            Adapt::Logo,
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    width: px(38),
                    height: px(38),
                    border_radius: BorderRadius::all(px(10)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1)),
                    ..default()
                },
                vgrad(ELECTRIC, ELECTRIC_DIM),
                BorderColor::all(TEXT_HI.with_alpha(0.25)),
                BoxShadow::new(ELECTRIC.with_alpha(0.45), px(0), px(0), px(1), px(12)),
                Pickable::IGNORE,
            ))
            .with_children(|p| spawn_bolt(p, 24.0, MONEY));
            p.spawn((column(0.0), Pickable::IGNORE)).with_children(|p| {
                p.spawn((row(SP_1 + 2.0), Pickable::IGNORE))
                    .with_children(|p| {
                        p.spawn(label("POWER", fonts.bold(FS_H1 + 2.0), TEXT_HI));
                        p.spawn(label("TYCOON", fonts.bold(FS_H1 + 2.0), ELECTRIC));
                    });
                p.spawn(label(
                    "GRID OPERATIONS CONSOLE",
                    fonts.semi(FS_CAPTION - 1.0),
                    TEXT_LO,
                ));
            });
        });

        // Cash.
        p.spawn((
            Node {
                width: px(SLOT_CASH),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Adapt::CashSlot,
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((
                label("$0.00", fonts.mono(FS_CASH), MONEY),
                TextShadow {
                    offset: Vec2::new(0.0, 2.0),
                    color: MONEY.with_alpha(0.18),
                },
                CashLabel,
            ));
            p.spawn((
                label("", fonts.semi(FS_CAPTION + 1.0), TEXT_LO),
                CashCaption,
                Adapt::CashCaption,
            ));
        });

        p.spawn((
            Node {
                width: px(1),
                height: px(36),
                ..default()
            },
            BackgroundColor(LINE),
            Adapt::Divider,
            Pickable::IGNORE,
        ));

        // Income.
        p.spawn((
            Node {
                width: px(SLOT_RATE + 20.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Adapt::IncomeSlot,
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((
                label("INCOME", fonts.bold(FS_CAPTION), TEXT_LO),
                Adapt::IncomeCaption,
            ));
            p.spawn((
                label("+$0.00/s", fonts.mono(FS_TITLE + 2.0), ENERGY),
                IncomeLabel,
            ));
        });

        p.spawn((spacer(), Adapt::TopSpacer));

        // "✓ Saved" blip.
        p.spawn((
            Node {
                width: px(90),
                justify_content: JustifyContent::FlexEnd,
                ..row(SP_1 + 2.0)
            },
            Adapt::SavedBlip,
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            spawn_check(p, 14.0, ENERGY.with_alpha(0.0), SavedInk);
            p.spawn((
                label(
                    "Saved",
                    fonts.semi(FS_LABEL + 1.0),
                    TEXT_MID.with_alpha(0.0),
                ),
                SavedInk,
            ));
        });

        // Phone only: sync status button (cloud + status dot) that opens the Sync page.
        if crate::sync::ENABLED {
            super::phone::spawn_sync_button(p);
        }
    });
}

pub fn spawn_buy_mode_pill(p: &mut ChildSpawnerCommands, fonts: &Fonts) {
    // Full-width dock that floats over the list; the pill sits left (desktop) or centred (phone).
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            bottom: px(SP_3),
            padding: UiRect::left(px(SP_3)),
            justify_content: JustifyContent::FlexStart,
            ..default()
        },
        Adapt::PillDock,
        Pickable::IGNORE,
    ))
    .with_children(|p| spawn_pill(p, fonts));
}

fn spawn_pill(p: &mut ChildSpawnerCommands, fonts: &Fonts) {
    p.spawn((
        Node {
            height: px(44),
            padding: UiRect::axes(px(6), px(5)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::MAX,
            ..row(SP_1)
        },
        Adapt::Pill,
        BackgroundColor(BG_1.with_alpha(0.94)),
        BorderColor::all(LINE),
        panel_shadow(),
    ))
    .with_children(|p| {
        p.spawn((
            Node {
                margin: UiRect::axes(px(SP_2), px(0)),
                ..default()
            },
            Adapt::PillHint,
            label("BUY", fonts.bold(FS_LABEL), TEXT_LO),
        ));
        for mode in BuyMode::ALL {
            p.spawn((
                BuyModeButton(mode),
                Adapt::ModeBtn,
                button(
                    ButtonStyle::Mode,
                    Node {
                        border_radius: BorderRadius::MAX,
                        ..sized(MODE_W, MODE_H)
                    },
                ),
                observe(move |_: On<Activate>, mut w: MessageWriter<SetBuyMode>| {
                    w.write(SetBuyMode(mode));
                }),
            ))
            .with_children(|p| {
                p.spawn(ink(
                    mode.label().replace('x', "×"),
                    fonts.bold(FS_BODY),
                    Ink::Label,
                ));
            });
        }
        p.spawn((
            Node {
                margin: UiRect::new(px(SP_2), px(SP_2), px(0), px(0)),
                ..default()
            },
            Adapt::PillHint,
            label("1-5", fonts.semi(FS_CAPTION), TEXT_LO.with_alpha(0.7)),
        ));
    });
}

/// Keys 1-5 select the buy mode.
pub fn buy_mode_keys(keys: Option<Res<ButtonInput<KeyCode>>>, mut w: MessageWriter<SetBuyMode>) {
    let Some(keys) = keys else {
        return;
    };
    let map = [
        (KeyCode::Digit1, BuyMode::X1),
        (KeyCode::Digit2, BuyMode::X10),
        (KeyCode::Digit3, BuyMode::X100),
        (KeyCode::Digit4, BuyMode::Max),
        (KeyCode::Digit5, BuyMode::Next),
    ];
    for (k, m) in map {
        if keys.just_pressed(k) {
            w.write(SetBuyMode(m));
        }
    }
}

/// Cash roll-up, long-word caption and income label.
#[allow(clippy::type_complexity)]
pub fn sync_hud(
    game: Res<Game>,
    snap: Res<UiSnapshot>,
    time: Res<Time>,
    mut disp: ResMut<CashDisplay>,
    mut cash: Query<&mut Text, (With<CashLabel>, Without<CashCaption>, Without<IncomeLabel>)>,
    mut caption: Query<&mut Text, (With<CashCaption>, Without<CashLabel>, Without<IncomeLabel>)>,
    mut income: Query<&mut Text, (With<IncomeLabel>, Without<CashLabel>, Without<CashCaption>)>,
) {
    let real = game.0.cash;
    if !disp.init || !disp.value.is_finite() || !real.is_finite() {
        disp.value = real;
        disp.init = true;
    } else {
        let dt = time.delta_secs_f64();
        disp.value += (real - disp.value) * (1.0 - (-12.0 * dt).exp());
        if (real - disp.value).abs() <= real.abs() * 0.005 {
            disp.value = real;
        }
    }
    let v = disp.value.max(0.0);
    for mut t in &mut cash {
        set_text(&mut t, &fmt_money(v));
    }
    let long = if v >= 1e3 {
        fmt_money_long(v).to_uppercase()
    } else {
        "CASH ON HAND".to_string()
    };
    for mut t in &mut caption {
        set_text(&mut t, &long);
    }
    let rate = format!("+{}", fmt_rate(snap.income));
    for mut t in &mut income {
        set_text(&mut t, &rate);
    }
}

pub fn sync_buy_mode(game: Res<Game>, mut q: Query<(&BuyModeButton, &mut ButtonState)>) {
    for (b, mut st) in &mut q {
        let sel = b.0 == game.0.buy_mode;
        if st.selected != sel {
            st.selected = sel;
        }
    }
}

/// "✓ Saved" fades in, holds, fades out.
pub fn saved_blip(
    mut saved: MessageReader<Saved>,
    time: Res<Time>,
    mut timer: ResMut<SavedBlipTimer>,
    mut texts: Query<&mut TextColor, With<SavedInk>>,
    mut strokes: Query<&mut BackgroundColor, (With<SavedInk>, Without<Text>)>,
) {
    if saved.read().count() > 0 {
        timer.t = Some(0.0);
    }
    let Some(t) = timer.t.as_mut() else {
        return;
    };
    *t += time.delta_secs();
    let t = *t;
    let alpha = if t < 0.2 {
        t / 0.2
    } else if t < 1.0 {
        1.0
    } else {
        (1.0 - (t - 1.0) / 0.4).max(0.0)
    };
    if t > 1.4 {
        timer.t = None;
    }
    for mut c in &mut texts {
        c.0 = TEXT_MID.with_alpha(alpha);
    }
    for mut c in &mut strokes {
        c.0 = ENERGY.with_alpha(alpha);
    }
}
