//! "Welcome back" offline earnings modal (AppState::OfflineReport).
use super::icons::spawn_bolt;
use super::markers::{OfflineBackdrop, OfflineModal};
use super::theme::*;
use super::widgets::*;
use crate::economy::format::fmt_money;
use crate::state::{AppState, OfflineReport};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

/// The rolling "+$X" amount.
#[derive(Component)]
pub struct OfflineAmount {
    pub target: f64,
    pub elapsed: f32,
}

const ROLL_SECS: f32 = 1.2;

/// "2h 14m", "5m 03s", "42s".
pub fn fmt_away(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    let (h, m, sec) = (s / 3600, (s % 3600) / 60, s % 60);
    if h > 0 {
        format!("{h}h {m:02}m")
    } else if m > 0 {
        format!("{m}m {sec:02}s")
    } else {
        format!("{sec}s")
    }
}

pub fn spawn_modal(
    mut commands: Commands,
    fonts: Option<Res<Fonts>>,
    report: Option<Res<OfflineReport>>,
) {
    let fonts = fonts.map(|f| f.clone()).unwrap_or_default();
    let report = report.map(|r| *r).unwrap_or_default();
    commands
        .spawn((
            OfflineBackdrop,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.69)),
            GlobalZIndex(50),
        ))
        .with_children(|p| {
            p.spawn((
                OfflineModal,
                UiTransform::IDENTITY,
                panel(
                    0,
                    Node {
                        width: px(460),
                        max_width: percent(92),
                        padding: UiRect::new(px(SP_6), px(SP_6), px(SP_6), px(SP_5 + 4.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(SP_2),
                        ..default()
                    },
                ),
            ))
            .insert((
                BorderColor::all(ELECTRIC.with_alpha(0.35)),
                BoxShadow(vec![
                    ShadowStyle {
                        color: Color::srgba(0.0, 0.0, 0.0, 0.7),
                        x_offset: px(0),
                        y_offset: px(12),
                        spread_radius: px(0),
                        blur_radius: px(32),
                    },
                    ShadowStyle {
                        color: ELECTRIC.with_alpha(0.18),
                        x_offset: px(0),
                        y_offset: px(0),
                        spread_radius: px(2),
                        blur_radius: px(24),
                    },
                ]),
            ))
            .with_children(|p| {
                p.spawn((
                    Node {
                        width: px(56),
                        height: px(56),
                        border_radius: BorderRadius::all(px(16)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        margin: UiRect::bottom(px(SP_2)),
                        ..default()
                    },
                    vgrad(ELECTRIC, ELECTRIC_DIM),
                    BoxShadow::new(ELECTRIC.with_alpha(0.5), px(0), px(0), px(2), px(16)),
                ))
                .with_children(|p| spawn_bolt(p, 34.0, MONEY));
                p.spawn(label("WELCOME BACK", fonts.bold(FS_H1 + 6.0), TEXT_HI));
                p.spawn(label(
                    format!("While you were away ({})", fmt_away(report.secs)),
                    fonts.semi(FS_BODY + 1.0),
                    TEXT_MID,
                ));
                p.spawn((
                    Node {
                        margin: UiRect::vertical(px(SP_3)),
                        padding: UiRect::axes(px(SP_5), px(SP_3)),
                        border_radius: BorderRadius::all(px(R_CARD)),
                        border: UiRect::all(px(1)),
                        min_width: px(300),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(BG_0.with_alpha(0.6)),
                    BorderColor::all(MONEY.with_alpha(0.25)),
                ))
                .with_children(|p| {
                    p.spawn((
                        label("+$0.00", fonts.mono(40.0), MONEY),
                        TextShadow {
                            offset: Vec2::new(0.0, 2.0),
                            color: MONEY.with_alpha(0.2),
                        },
                        OfflineAmount {
                            target: report.earned,
                            elapsed: 0.0,
                        },
                    ));
                });
                p.spawn(label(
                    "Your operators kept the grid humming.",
                    fonts.semi(FS_LABEL + 1.0),
                    TEXT_LO,
                ));
                p.spawn((
                    button(
                        ButtonStyle::Primary,
                        Node {
                            margin: UiRect::top(px(SP_4)),
                            ..sized(220.0, 48.0)
                        },
                    ),
                    observe(|_: On<Activate>, mut next: ResMut<NextState<AppState>>| {
                        next.set(AppState::Playing);
                    }),
                ))
                .with_children(|p| {
                    p.spawn(ink("COLLECT", fonts.bold(FS_TITLE + 2.0), Ink::Label));
                });
            });
        });
}

pub fn despawn_modal(mut commands: Commands, q: Query<Entity, With<OfflineBackdrop>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

/// Amount rolls up from 0 over 1.2 s (out-cubic).
pub fn roll_up(time: Res<Time>, mut q: Query<(&mut OfflineAmount, &mut Text)>) {
    for (mut a, mut text) in &mut q {
        if a.elapsed >= ROLL_SECS {
            continue;
        }
        a.elapsed = (a.elapsed + time.delta_secs()).min(ROLL_SECS);
        let t = a.elapsed / ROLL_SECS;
        let e = 1.0 - (1.0 - t).powi(3);
        let v = if t >= 1.0 {
            a.target
        } else {
            a.target * e as f64
        };
        set_text(&mut text, &format!("+{}", fmt_money(v)));
    }
}
