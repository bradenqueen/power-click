//! Tier cards: spawned once, variants (Owned / Buildable / Hidden) toggled in place.
use super::UiSnapshot;
use super::icons::{spawn_check, spawn_lock, spawn_tier_glyph};
use super::markers::*;
use super::phone::Adapt;
use super::theme::*;
use super::widgets::*;
use crate::economy::data::{FAST_VISUAL_CYCLE_SECS, SPEED_MILESTONES, TIERS};
use crate::economy::format::{fmt_duration, fmt_money};
use crate::economy::model::{Milestone, TierView};
use crate::messages::{BuyRequested, HireRequested, StartCycleRequested};
use bevy::picking::Pickable;
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

pub const V_OWNED: u8 = 1;
pub const V_BUILD: u8 = 2;
pub const V_HIDDEN: u8 = 4;

pub fn view_bit(v: TierView) -> u8 {
    match v {
        TierView::Owned => V_OWNED,
        TierView::Buildable => V_BUILD,
        TierView::Hidden => V_HIDDEN,
    }
}

/// Node shown only while its tier's view is in `mask`.
#[derive(Component, Clone, Copy)]
pub struct ViewOnly {
    pub tier: usize,
    pub mask: u8,
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CardTextKind {
    Title,
    Owned,
    Revenue,
    Timer,
    MilestoneHint,
    BuyLabel,
    BuyCost,
    HireCost,
    LockedCost,
}

#[derive(Component, Clone, Copy)]
pub struct CardText {
    pub tier: usize,
    pub kind: CardTextKind,
}

#[derive(Component)]
pub struct MilestoneFill(pub usize);
#[derive(Component)]
pub struct TapHint(pub usize);
/// Hire button wrapper (`hired == false`) or the hired-operator caption (`hired == true`).
#[derive(Component)]
pub struct OperatorSlot {
    pub tier: usize,
    pub hired: bool,
}

fn vo(tier: usize, mask: u8) -> ViewOnly {
    ViewOnly { tier, mask }
}

fn ct(tier: usize, kind: CardTextKind) -> CardText {
    CardText { tier, kind }
}

pub fn spawn_card(p: &mut ChildSpawnerCommands, fonts: &Fonts, tier: usize) {
    let acc = accent(tier);
    p.spawn((
        TierCard(tier),
        Adapt::Card,
        panel(
            1,
            Node {
                height: px(CARD_H),
                padding: UiRect::all(px(CARD_PAD)),
                column_gap: px(SP_3),
                flex_direction: FlexDirection::Row,
                min_width: px(0),
                ..default()
            },
        ),
        BackgroundGradient::default(),
    ))
    .with_children(|p| {
        // ---- Left column: badge + status chip ----
        p.spawn((
            Node {
                width: px(BADGE),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(SP_2),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((
                bevy::ui_widgets::Button,
                bevy::picking::hover::Hovered::default(),
                UiTransform::IDENTITY,
                BoxShadow::default(),
                TierBadge(tier),
                Node {
                    width: px(BADGE),
                    height: px(BADGE),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(14)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor::all(acc.with_alpha(0.6)),
                vgrad(acc, shade(acc, 0.55)),
                observe(
                    move |_: On<Activate>, mut w: MessageWriter<StartCycleRequested>| {
                        w.write(StartCycleRequested { tier });
                    },
                ),
            ))
            .with_children(|p| {
                p.spawn((
                    vo(tier, V_OWNED | V_BUILD),
                    Node::default(),
                    Pickable::IGNORE,
                ))
                .with_children(|p| spawn_tier_glyph(p, tier, false, true));
                p.spawn((vo(tier, V_HIDDEN), Node::default(), Pickable::IGNORE))
                    .with_children(|p| spawn_tier_glyph(p, tier, true, false));
            });
            p.spawn((
                AutoChip(tier),
                UiTransform::IDENTITY,
                chip_with(fonts, "AUTO", ENERGY, Display::None),
            ));
        });

        // ---- Right column ----
        p.spawn((
            Node {
                flex_grow: 1.0,
                min_width: px(0),
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
                ..default()
            },
            Adapt::CardRight,
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            // Row A: title + owned count / state chip.
            p.spawn((
                Node {
                    height: px(22),
                    ..row(SP_1)
                },
                Pickable::IGNORE,
            ))
            .with_children(|p| {
                p.spawn((
                    label(
                        TIERS[tier].name,
                        fonts.bold(if TIERS[tier].name.len() > 18 {
                            FS_BODY
                        } else {
                            FS_TITLE
                        }),
                        TEXT_HI,
                    ),
                    ct(tier, CardTextKind::Title),
                ));
                p.spawn(spacer());
                p.spawn((
                    vo(tier, V_OWNED),
                    Node {
                        align_items: AlignItems::Center,
                        ..row(0.0)
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|p| {
                    p.spawn(label("×", fonts.bold(FS_BODY), TEXT_MID));
                    p.spawn((
                        label("0", fonts.mono(FS_BODY), TEXT_HI),
                        ct(tier, CardTextKind::Owned),
                    ));
                });
                p.spawn((vo(tier, V_BUILD), Node::default(), Pickable::IGNORE))
                    .with_children(|p| {
                        p.spawn(chip(fonts, "NEW", TEXT_HI));
                    });
                p.spawn((vo(tier, V_HIDDEN), Node::default(), Pickable::IGNORE))
                    .with_children(|p| {
                        p.spawn(chip(fonts, "LOCKED", TEXT_MID));
                    });
            });

            // Row B: progress track + revenue (owned) / info line (locked).
            p.spawn((
                Node {
                    height: px(20),
                    ..row(SP_2)
                },
                Pickable::IGNORE,
            ))
            .with_children(|p| {
                p.spawn((
                    vo(tier, V_OWNED),
                    ProgressTrack(tier),
                    Node {
                        flex_grow: 1.0,
                        height: px(18),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(5)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(WELL),
                    BorderColor::all(LINE),
                    observe(
                        move |_: On<PointerClick>,
                              gesture: Res<super::touch_scroll::ScrollGesture>,
                              mut w: MessageWriter<StartCycleRequested>| {
                            // A press that turned into a scroll is not a tap.
                            if !gesture.suppress_click {
                                w.write(StartCycleRequested { tier });
                            }
                        },
                    ),
                ))
                .with_children(|p| {
                    p.spawn((
                        ProgressFill(tier),
                        Node {
                            width: percent(0),
                            height: percent(100),
                            border_radius: BorderRadius::all(px(R_CHIP)),
                            ..default()
                        },
                        BackgroundGradient::from(LinearGradient::to_right(vec![
                            ColorStop::auto(ENERGY_DIM),
                            ColorStop::auto(ENERGY),
                        ])),
                        Pickable::IGNORE,
                    ));
                    // Keep the prompt on the clickable track, clear of running progress.
                    p.spawn((
                        TapHint(tier),
                        Node {
                            display: Display::None,
                            position_type: PositionType::Absolute,
                            width: percent(100),
                            height: percent(100),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(R_CHIP)),
                            ..default()
                        },
                        BackgroundColor::default(),
                        BorderColor::all(ELECTRIC),
                        Pickable::IGNORE,
                        children![label("TAP TO RUN", fonts.bold(FS_LABEL), WATER)],
                    ));
                });
                p.spawn((vo(tier, V_OWNED), slot(SLOT_COST, true)))
                    .with_children(|p| {
                        p.spawn((
                            label("$0", fonts.mono(FS_BODY - 1.0), MONEY),
                            ct(tier, CardTextKind::Revenue),
                        ));
                        p.spawn(label("/run", fonts.semi(FS_LABEL), TEXT_MID));
                    });
                let unit = TIERS[tier].unit_name;
                let build_line = format!("Build your first {unit}");
                p.spawn((
                    vo(tier, V_BUILD),
                    label(build_line, fonts.semi(FS_LABEL), TEXT_MID),
                ));
                let hint = match tier {
                    0 => "Locked".to_string(),
                    _ => format!("Requires {}", TIERS[tier - 1].name),
                };
                p.spawn((
                    vo(tier, V_HIDDEN),
                    label(hint, fonts.semi(FS_LABEL), TEXT_MID),
                ));
            });

            // Row C: timer + next milestone.
            p.spawn((
                Node {
                    height: px(14),
                    ..row(SP_1)
                },
                Pickable::IGNORE,
            ))
            .with_children(|p| {
                p.spawn((vo(tier, V_OWNED), Adapt::TimerSlot, slot(SLOT_TIMER, false)))
                    .with_children(|p| {
                        p.spawn((
                            label("00:00.0", fonts.mono(FS_LABEL - 1.0), TEXT_MID),
                            ct(tier, CardTextKind::Timer),
                        ));
                    });
                p.spawn((
                    vo(tier, V_OWNED),
                    label("", fonts.semi(FS_LABEL), TEXT_MID),
                    ct(tier, CardTextKind::MilestoneHint),
                ));
                p.spawn(spacer());
                p.spawn((
                    vo(tier, V_OWNED),
                    Adapt::MsBar,
                    Node {
                        width: px(64),
                        height: px(6),
                        border_radius: BorderRadius::all(px(3)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(WELL),
                    Pickable::IGNORE,
                ))
                .with_children(|p| {
                    p.spawn((
                        MilestoneFill(tier),
                        Node {
                            width: percent(0),
                            height: percent(100),
                            border_radius: BorderRadius::all(px(3)),
                            ..default()
                        },
                        BackgroundColor(acc),
                        Pickable::IGNORE,
                    ));
                });
                let c = TIERS[tier];
                let info = format!(
                    "{} every {}s per unit",
                    fmt_money(c.base_revenue),
                    c.cycle_secs
                );
                p.spawn((vo(tier, V_BUILD), label(info, fonts.semi(FS_LABEL), MONEY)));
            });

            // Row D: buy/build button + hire button or operator caption.
            p.spawn((
                Node {
                    height: px(44),
                    ..row(SP_2)
                },
                Adapt::RowD,
                Pickable::IGNORE,
            ))
            .with_children(|p| {
                p.spawn((
                    vo(tier, V_OWNED | V_BUILD),
                    BuyButton(tier),
                    Adapt::Buy,
                    button(
                        ButtonStyle::Buy,
                        Node {
                            flex_direction: FlexDirection::Column,
                            ..sized(BUY_W, BUY_H)
                        },
                    ),
                    observe(move |_: On<Activate>, mut w: MessageWriter<BuyRequested>| {
                        w.write(BuyRequested { tier });
                    }),
                ))
                .with_children(|p| {
                    p.spawn((
                        ink("BUY ×1", fonts.bold(FS_BODY), Ink::Label),
                        ct(tier, CardTextKind::BuyLabel),
                    ));
                    p.spawn((
                        ink("$0", fonts.mono(FS_LABEL), Ink::Cost),
                        ct(tier, CardTextKind::BuyCost),
                    ));
                    spawn_afford_dot(p);
                });
                // Hidden: the price as a recessed, dashed-looking well.
                p.spawn((
                    vo(tier, V_HIDDEN),
                    Adapt::LockedWell,
                    Node {
                        width: px(BUY_W),
                        height: px(BUY_H),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(R_BUTTON)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        column_gap: px(SP_2),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(BG_0.with_alpha(0.5)),
                    BorderColor::all(LINE.with_alpha(0.6)),
                    Pickable::IGNORE,
                ))
                .with_children(|p| {
                    spawn_lock(p, TEXT_MID);
                    p.spawn((
                        label("$0", fonts.mono(FS_LABEL), TEXT_MID),
                        ct(tier, CardTextKind::LockedCost),
                    ));
                });
                p.spawn((spacer(), Adapt::RowSpacer));
                // Hire button (owned, no operator yet).
                p.spawn((
                    OperatorSlot { tier, hired: false },
                    HireButton(tier),
                    Adapt::Hire,
                    hire_button(Node {
                        display: Display::None,
                        ..sized(HIRE_W, HIRE_H)
                    }),
                    observe(
                        move |_: On<Activate>, mut w: MessageWriter<HireRequested>| {
                            w.write(HireRequested { tier });
                        },
                    ),
                ))
                .with_children(|p| {
                    hire_heading(p, fonts, "HIRE CREW");
                    p.spawn((
                        ink("$0", fonts.mono(FS_LABEL), Ink::Cost),
                        ct(tier, CardTextKind::HireCost),
                    ));
                    spawn_afford_dot(p);
                });
                // Hired operator caption.
                p.spawn((
                    OperatorSlot { tier, hired: true },
                    Adapt::HiredCaption,
                    Node {
                        display: Display::None,
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::FlexEnd,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|p| {
                    // Let long names wrap independently of the status check.
                    p.spawn((
                        para(TIERS[tier].operator_name, fonts.bold(FS_LABEL), TEXT_HI),
                        TextLayout::default().with_justify(Justify::Right),
                        Node {
                            max_width: percent(100),
                            ..default()
                        },
                    ));
                    p.spawn((row(SP_1), Pickable::IGNORE)).with_children(|p| {
                        spawn_check(p, 12.0, ENERGY, ());
                        p.spawn(label("Auto-running", fonts.semi(FS_LABEL), CREW));
                    });
                });
            });
        });
    });
}

/// Toggle variant nodes, card/badge surfaces and title when a tier's view changes.
#[allow(clippy::type_complexity)]
pub fn sync_card_views(
    snap: Res<UiSnapshot>,
    mut cache: Local<[Option<TierView>; 9]>,
    mut views: Query<(&ViewOnly, &mut Node)>,
    mut cards: Query<
        (
            &TierCard,
            &mut BackgroundColor,
            &mut BackgroundGradient,
            &mut BorderColor,
        ),
        Without<TierBadge>,
    >,
    mut badges: Query<
        (
            &TierBadge,
            &mut BackgroundGradient,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        Without<TierCard>,
    >,
    mut titles: Query<(&CardText, &mut Text, &mut TextColor)>,
) {
    let mut changed = [false; 9];
    let mut any = false;
    for (i, t) in snap.tiers.iter().enumerate() {
        if cache[i] != Some(t.view) {
            cache[i] = Some(t.view);
            changed[i] = true;
            any = true;
        }
    }
    if !any {
        return;
    }
    for (vo, mut node) in &mut views {
        if changed[vo.tier] {
            set_display(&mut node, vo.mask & view_bit(snap.tiers[vo.tier].view) != 0);
        }
    }
    for (card, mut bg, mut grad, mut border) in &mut cards {
        let i = card.0;
        if !changed[i] {
            continue;
        }
        let acc = accent(i);
        match snap.tiers[i].view {
            TierView::Owned => {
                bg.0 = BG_2;
                *grad = BackgroundGradient::from(LinearGradient::to_right(vec![
                    ColorStop::percent(acc.with_alpha(0.09), 0),
                    ColorStop::percent(acc.with_alpha(0.0), 60),
                ]));
                *border = BorderColor::all(LINE);
            }
            TierView::Buildable => {
                bg.0 = BG_1;
                *grad = BackgroundGradient::from(LinearGradient::to_right(vec![
                    ColorStop::percent(acc.with_alpha(0.05), 0),
                    ColorStop::percent(acc.with_alpha(0.0), 50),
                ]));
                *border = BorderColor::all(acc.with_alpha(0.35));
            }
            TierView::Hidden => {
                bg.0 = BG_1.with_alpha(0.7);
                *grad = BackgroundGradient::default();
                *border = BorderColor::all(LINE.with_alpha(0.5));
            }
        }
    }
    for (badge, mut grad, mut bg, mut border) in &mut badges {
        let i = badge.0;
        if !changed[i] {
            continue;
        }
        let acc = accent(i);
        match snap.tiers[i].view {
            TierView::Owned => {
                *grad = vgrad(acc, shade(acc, 0.55));
                bg.0 = Color::NONE;
                *border = BorderColor::all(acc.with_alpha(0.6));
            }
            TierView::Buildable => {
                *grad = vgrad(acc.with_alpha(0.4), shade(acc, 0.55).with_alpha(0.4));
                bg.0 = Color::NONE;
                *border = BorderColor::all(acc.with_alpha(0.35));
            }
            TierView::Hidden => {
                *grad = BackgroundGradient::default();
                bg.0 = BG_3.with_alpha(0.6);
                *border = BorderColor::all(LINE.with_alpha(0.6));
            }
        }
    }
    for (c, mut text, mut color) in &mut titles {
        if c.kind != CardTextKind::Title || !changed[c.tier] {
            continue;
        }
        let (s, col) = match snap.tiers[c.tier].view {
            TierView::Owned => (TIERS[c.tier].name, TEXT_HI),
            TierView::Buildable => (TIERS[c.tier].name, TEXT_MID),
            TierView::Hidden => ("???", TEXT_LO),
        };
        set_text(&mut text, s);
        set_color(&mut color, col);
    }
}

/// Per-frame card numbers. Text is only written when the string changes.
pub fn sync_card_texts(
    snap: Res<UiSnapshot>,
    mut texts: Query<(&CardText, &mut Text, &mut TextColor)>,
) {
    for (c, mut text, mut color) in &mut texts {
        let t = &snap.tiers[c.tier];
        match c.kind {
            CardTextKind::Title => {}
            CardTextKind::Owned => set_text(&mut text, &t.owned.to_string()),
            CardTextKind::Revenue => set_text(&mut text, &fmt_money(t.revenue)),
            CardTextKind::Timer => {
                if t.fast {
                    set_text(&mut text, "MAX SPEED");
                    set_color(&mut color, ENERGY);
                } else {
                    let secs = if t.running {
                        (1.0 - t.progress).max(0.0) * t.cycle
                    } else {
                        t.cycle
                    };
                    set_text(&mut text, &fmt_duration(secs));
                    set_color(&mut color, if t.running { TEXT_HI } else { TEXT_MID });
                }
            }
            CardTextKind::MilestoneHint => {
                let s = match t.next_milestone {
                    Some((at, Milestone::Speed { .. })) => format!("{at} » SPEED ×2"),
                    Some((at, _)) => format!("{at} » PROFIT ×2"),
                    None => "COMPLETE".to_string(),
                };
                set_text(&mut text, &s);
            }
            CardTextKind::BuyLabel => {
                let verb = if t.view == TierView::Owned {
                    "BUY"
                } else {
                    "BUILD"
                };
                let s = if t.view != TierView::Owned && t.qty == 1 {
                    verb.to_string()
                } else {
                    format!("{verb} ×{}", t.qty)
                };
                set_text(&mut text, &s);
            }
            CardTextKind::BuyCost => set_text(&mut text, &fmt_money(t.cost)),
            CardTextKind::HireCost => set_text(&mut text, &fmt_money(TIERS[c.tier].operator_cost)),
            CardTextKind::LockedCost => set_text(&mut text, &fmt_money(t.unit_cost0)),
        }
    }
}

/// Progress fill width, `FastCycle` marker and milestone bar.
#[allow(clippy::type_complexity)]
pub fn sync_card_bars(
    mut commands: Commands,
    snap: Res<UiSnapshot>,
    mut fills: Query<(&ProgressFill, &mut Node), Without<MilestoneFill>>,
    tracks: Query<(Entity, &ProgressTrack, Has<FastCycle>)>,
    mut ms: Query<(&MilestoneFill, &mut Node), Without<ProgressFill>>,
) {
    for (f, mut node) in &mut fills {
        let t = &snap.tiers[f.0];
        let pct = if t.fast {
            100.0
        } else if t.running {
            (t.progress * 100.0).clamp(0.0, 100.0) as f32
        } else {
            0.0
        };
        if node.width != percent(pct) {
            node.width = percent(pct);
        }
    }
    for (e, tr, has_fast) in &tracks {
        let fast = snap.tiers[tr.0].fast;
        if fast && !has_fast {
            commands.entity(e).insert(FastCycle);
        } else if !fast && has_fast {
            commands.entity(e).remove::<FastCycle>();
        }
    }
    for (m, mut node) in &mut ms {
        let w = percent((snap.tiers[m.0].milestone_frac * 100.0) as f32);
        if node.width != w {
            node.width = w;
        }
    }
}

/// TAP hint (pulsing), AUTO chip and hire button / operator caption.
#[allow(clippy::type_complexity)]
pub fn sync_card_chips(
    snap: Res<UiSnapshot>,
    time: Res<Time>,
    mut slots: Query<(&OperatorSlot, &mut Node), (Without<TapHint>, Without<AutoChip>)>,
    mut taps: Query<
        (
            &TapHint,
            &mut Node,
            &mut BackgroundColor,
            &mut BorderColor,
            &Children,
        ),
        (Without<AutoChip>, Without<OperatorSlot>),
    >,
    mut tap_text: Query<&mut TextColor>,
    mut autos: Query<(&AutoChip, &mut Node), (Without<TapHint>, Without<OperatorSlot>)>,
) {
    for (s, mut node) in &mut slots {
        let t = &snap.tiers[s.tier];
        set_display(
            &mut node,
            t.view == TierView::Owned && t.automated == s.hired,
        );
    }
    let pulse = 0.55 + 0.45 * (time.elapsed_secs() * 4.0).sin();
    for (tap, mut node, mut bg, mut border, children) in &mut taps {
        let t = &snap.tiers[tap.0];
        let show = t.view == TierView::Owned && !t.automated && !t.running;
        set_display(&mut node, show);
        if show {
            bg.0 = ELECTRIC.with_alpha(0.08 + 0.14 * pulse);
            *border = BorderColor::all(ELECTRIC.with_alpha(0.3 + 0.5 * pulse));
            for c in children.iter() {
                if let Ok(mut tc) = tap_text.get_mut(c) {
                    tc.0 = WATER.with_alpha(0.85 + 0.15 * pulse);
                }
            }
        }
    }
    for (a, mut node) in &mut autos {
        let t = &snap.tiers[a.0];
        set_display(&mut node, t.view == TierView::Owned && t.automated);
    }
}

/// Previous milestone threshold below `at` (for the milestone progress bar).
pub fn prev_threshold(at: u32) -> u32 {
    let mut prev = 0;
    for &m in SPEED_MILESTONES.iter() {
        if m < at {
            prev = m;
        }
    }
    if at > *SPEED_MILESTONES.last().unwrap_or(&0) + 100 {
        prev = prev.max(at - 100);
    }
    prev
}

pub fn is_fast(cycle: f64, active: bool) -> bool {
    active && cycle < FAST_VISUAL_CYCLE_SECS
}
