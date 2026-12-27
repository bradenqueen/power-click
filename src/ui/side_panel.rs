//! Side panel with Upgrades / Crew / Market / Stats tabs.
use super::icons::{spawn_check, spawn_lock, spawn_tier_glyph};
use super::layout::LayoutMode;
use super::markers::{HireButton, UpgradeButton};
use super::phone::PhoneTabButton;
use super::phone::{Adapt, IconKind, spawn_icon};
use super::theme::*;
use super::tier_card::{V_BUILD, V_HIDDEN, V_OWNED, ViewOnly};
use super::widgets::*;
use super::{SidePanel, UiSnapshot};
use crate::economy::Game;
use crate::economy::achievements::{AWARDS, Progress};
use crate::economy::data::{
    GLOBAL_MILESTONES, TIER_COUNT, TIERS, UPGRADE_COUNT, UPGRADES, UpgradeTarget,
};
use crate::economy::format::{fmt_count, fmt_duration, fmt_money, fmt_rate};
use crate::economy::math;
use crate::economy::model::TierView;
use crate::fx::ease::out_cubic;
use crate::fx::tween::{Tween, TweenTarget};
use crate::messages::{HireRequested, UpgradeRequested};
use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ScrollArea, observe};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tab {
    #[default]
    Upgrades,
    Operators,
    Market,
    Stats,
    /// Cloud sync settings (`settings.rs`).
    Sync,
}

impl Tab {
    /// `PT_TAB` values (QA hook): `grid` is only meaningful on phones.
    pub fn from_env(v: &str) -> Option<Option<Tab>> {
        match v.trim().to_ascii_lowercase().as_str() {
            "grid" => Some(None),
            "upgrades" => Some(Some(Tab::Upgrades)),
            "crew" | "operators" => Some(Some(Tab::Operators)),
            "market" => Some(Some(Tab::Market)),
            "stats" => Some(Some(Tab::Stats)),
            "sync" | "settings" if crate::sync::ENABLED => Some(Some(Tab::Sync)),
            _ => None,
        }
    }
}

/// Selected side-panel tab (desktop).
#[derive(Resource, Default)]
pub struct ActiveTab(pub Tab);

/// Visible page on phones: `None` = the tier grid, otherwise a re-parented tab page.
#[derive(Resource, Default)]
pub struct PhonePage(pub Option<Tab>);

#[derive(Component)]
pub struct TabButton(pub Tab);
#[derive(Component)]
pub struct TabContent(pub Tab);

/// One upgrade row (shown when among the 5 cheapest unbought).
#[derive(Component)]
pub struct UpgradeRow(pub usize);
#[derive(Component)]
pub struct UpgradesOwnedText;
#[derive(Component)]
pub struct UpgradesDone;

/// Operator row part shown in state `0` = locked, `1` = hireable, `2` = hired.
#[derive(Component)]
pub struct OpPart {
    pub tier: usize,
    pub state: u8,
}
#[derive(Component)]
pub struct OpName(pub usize);
#[derive(Component)]
pub struct OpHiredText;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Stat {
    Lifetime,
    Income,
    PlayTime,
    Units,
    Operators,
    Upgrades,
    GridProgress,
    Autosave,
    GridBonus,
    GridHint,
    Awards,
    Award(usize),
}
#[derive(Component)]
pub struct GridFill;

pub fn spawn_side_panel(p: &mut ChildSpawnerCommands, fonts: &Fonts) {
    p.spawn((
        SidePanel,
        Adapt::SidePanel,
        panel(
            0,
            Node {
                width: px(SIDE_PANEL_W),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                overflow: Overflow::clip(),
                ..default()
            },
        ),
    ))
    .with_children(|p| {
        // Tab bar.
        p.spawn((
            Node {
                height: px(48),
                flex_shrink: 0.0,
                padding: UiRect::axes(px(SP_1), px(SP_1)),
                border: UiRect::bottom(px(1)),
                ..row(SP_1)
            },
            BorderColor {
                bottom: LINE,
                ..BorderColor::DEFAULT
            },
            BackgroundColor(BG_0.with_alpha(0.25)),
        ))
        .with_children(|p| {
            for (tab, name) in [
                (Tab::Upgrades, "UPGRADES"),
                (Tab::Operators, "CREW"),
                (Tab::Market, "MARKET"),
                (Tab::Stats, "STATS"),
            ] {
                p.spawn((
                    TabButton(tab),
                    button(
                        ButtonStyle::Tab,
                        Node {
                            flex_grow: 1.0,
                            flex_shrink: 1.0,
                            height: percent(100),
                            ..default()
                        },
                    ),
                    observe(move |_: On<Activate>, mut active: ResMut<ActiveTab>| {
                        active.0 = tab;
                    }),
                ))
                .with_children(|p| {
                    p.spawn(ink(name, fonts.bold(FS_BODY), Ink::Label));
                    super::badges::spawn(p, tab, 5.0, px(1));
                    p.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: px(-SP_1),
                            left: px(SP_4),
                            right: px(SP_4),
                            height: px(3),
                            border_radius: BorderRadius::all(px(2)),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        Ink::Underline,
                        Pickable::IGNORE,
                    ));
                });
            }
            // Small cloud tab for the sync page.
            if crate::sync::ENABLED {
                p.spawn((
                    TabButton(Tab::Sync),
                    button(
                        ButtonStyle::Tab,
                        Node {
                            width: px(44),
                            height: percent(100),
                            ..default()
                        },
                    ),
                    observe(|_: On<Activate>, mut active: ResMut<ActiveTab>| {
                        active.0 = Tab::Sync;
                    }),
                ))
                .with_children(|p| {
                    spawn_icon(p, IconKind::Cloud, 22.0, TEXT_MID, Ink::Label);
                    p.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: px(-SP_1),
                            left: px(SP_2),
                            right: px(SP_2),
                            height: px(3),
                            border_radius: BorderRadius::all(px(2)),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        Ink::Underline,
                        Pickable::IGNORE,
                    ));
                });
            }
        });

        // Tab contents (re-parented into the phone page container on phones).
        p.spawn(tab_content(Tab::Upgrades))
            .with_children(|p| spawn_upgrades(p, fonts));
        p.spawn(tab_content(Tab::Operators))
            .with_children(|p| spawn_operators(p, fonts));
        p.spawn(tab_content(Tab::Market)).with_children(|p| {
            super::tenders::spawn(p, fonts);
            super::markets::spawn(p, fonts);
        });
        p.spawn(tab_content(Tab::Stats))
            .with_children(|p| spawn_stats(p, fonts));
        if crate::sync::ENABLED {
            p.spawn(tab_content(Tab::Sync))
                .with_children(|p| super::settings::spawn_sync_page(p, fonts));
        }
    });
}

/// Scrollable page node for one tab.
fn tab_content(tab: Tab) -> impl Bundle {
    (
        TabContent(tab),
        Node {
            display: if tab == Tab::Upgrades {
                Display::Flex
            } else {
                Display::None
            },
            flex_grow: 1.0,
            min_height: px(0),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(SP_4)),
            row_gap: px(SP_2),
            overflow: Overflow::scroll_y(),
            ..default()
        },
        ScrollArea,
    )
}

pub(super) fn header(p: &mut ChildSpawnerCommands, fonts: &Fonts, title: &str, right: impl Bundle) {
    p.spawn((
        Node {
            height: px(24),
            flex_shrink: 0.0,
            margin: UiRect::bottom(px(SP_1)),
            ..row(SP_2)
        },
        Pickable::IGNORE,
    ))
    .with_children(|p| {
        p.spawn(label(title, fonts.bold(FS_LABEL), TEXT_LO));
        p.spawn(spacer());
        p.spawn(right);
    });
}

fn row_card(h: f32) -> impl Bundle {
    (
        Node {
            height: px(h),
            flex_shrink: 0.0,
            padding: UiRect::axes(px(SP_3 - 2.0), px(SP_2)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            ..row(SP_3 - 2.0)
        },
        BackgroundColor(BG_2),
        BorderColor::all(LINE.with_alpha(0.7)),
    )
}

fn spawn_upgrades(p: &mut ChildSpawnerCommands, fonts: &Fonts) {
    header(
        p,
        fonts,
        "NEXT UPGRADES",
        (
            label("owned 0/16", fonts.semi(FS_LABEL), TEXT_MID),
            UpgradesOwnedText,
        ),
    );
    let mut order: Vec<usize> = (0..UPGRADE_COUNT).collect();
    order.sort_by(|a, b| UPGRADES[*a].cost.total_cmp(&UPGRADES[*b].cost));
    for id in order {
        let def = UPGRADES[id];
        let (color, target) = match def.target {
            UpgradeTarget::Tier(t) => (accent(t), format!("{} profit ×3", short_name(t))),
            UpgradeTarget::All => (FUSION, "All tiers profit ×3".to_string()),
        };
        p.spawn((UpgradeRow(id), row_card(64.0)))
            .insert(Node {
                display: Display::None,
                height: px(64),
                flex_shrink: 0.0,
                padding: UiRect::axes(px(SP_3 - 2.0), px(SP_2)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(10)),
                ..row(SP_3 - 2.0)
            })
            .with_children(|p| {
                p.spawn((
                    Node {
                        width: px(40),
                        height: px(40),
                        flex_shrink: 0.0,
                        border_radius: BorderRadius::all(px(10)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(1)),
                        ..default()
                    },
                    vgrad(color, shade(color, 0.55)),
                    BorderColor::all(color.with_alpha(0.6)),
                    Pickable::IGNORE,
                ))
                .with_children(|p| {
                    p.spawn(label("×3", fonts.bold(FS_TITLE), ink_on(color)));
                });
                p.spawn((
                    Node {
                        flex_grow: 1.0,
                        min_width: px(0),
                        overflow: Overflow::clip_x(),
                        ..column(0.0)
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|p| {
                    p.spawn(para(def.name, fonts.bold(FS_BODY + 1.0), TEXT_HI));
                    p.spawn(label(
                        target,
                        fonts.semi(FS_LABEL - 1.0),
                        if def.target == UpgradeTarget::All {
                            FUSION.lighter(0.1)
                        } else {
                            TEXT_MID
                        },
                    ));
                });
                p.spawn((
                    UpgradeButton(id),
                    Adapt::UpgradeBtn,
                    button(ButtonStyle::Buy, sized(92.0, 36.0)),
                    observe(
                        move |_: On<Activate>, mut w: MessageWriter<UpgradeRequested>| {
                            w.write(UpgradeRequested { id });
                        },
                    ),
                ))
                .with_children(|p| {
                    p.spawn(ink(fmt_money(def.cost), fonts.mono(FS_LABEL), Ink::Cost));
                    spawn_afford_dot(p);
                });
            });
    }
    p.spawn((
        UpgradesDone,
        Node {
            display: Display::None,
            padding: UiRect::all(px(SP_4)),
            justify_content: JustifyContent::Center,
            ..row(SP_2)
        },
    ))
    .with_children(|p| {
        spawn_check(p, 16.0, ENERGY, ());
        p.spawn(label(
            "Every upgrade installed",
            fonts.semi(FS_BODY),
            TEXT_MID,
        ));
    });
    tip(
        p,
        fonts,
        "Each upgrade triples a tier's profit. Violet upgrades boost every tier at once.",
    );
    super::research::spawn(p, fonts);
}

/// Compact tier name for captions ("Transmission", "Fusion").
fn short_name(t: usize) -> &'static str {
    match t {
        0 => "Rooftop Solar",
        2 => "Solar Farm",
        _ => TIERS[t].name.split(' ').next().unwrap_or(TIERS[t].name),
    }
}

/// Footer hint pinned to the bottom of a tab.
fn tip(p: &mut ChildSpawnerCommands, fonts: &Fonts, text: &str) {
    p.spawn((
        Node {
            flex_grow: 1.0,
            min_height: px(SP_2),
            ..default()
        },
        Pickable::IGNORE,
    ));
    p.spawn((
        Node {
            flex_shrink: 0.0,
            padding: UiRect::all(px(SP_3)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            align_items: AlignItems::FlexStart,
            ..row(SP_2)
        },
        BackgroundColor(ELECTRIC.with_alpha(0.06)),
        BorderColor::all(ELECTRIC.with_alpha(0.2)),
        Pickable::IGNORE,
    ))
    .with_children(|p| {
        p.spawn(chip(fonts, "TIP", ELECTRIC));
        p.spawn((
            Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px(0),
                ..default()
            },
            para(text, fonts.semi(FS_LABEL), TEXT_MID),
        ));
    });
}

/// 36 px tier badge with a scaled-down glyph (owned/buildable and hidden variants).
fn mini_badge(p: &mut ChildSpawnerCommands, tier: usize) {
    let acc = accent(tier);
    p.spawn((
        Node {
            width: px(36),
            height: px(36),
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|p| {
        for hidden in [false, true] {
            let mask = if hidden { V_HIDDEN } else { V_OWNED | V_BUILD };
            let mut e = p.spawn((
                ViewOnly { tier, mask },
                Node {
                    position_type: PositionType::Absolute,
                    width: px(36),
                    height: px(36),
                    border_radius: BorderRadius::all(px(10)),
                    border: UiRect::all(px(1)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
                BorderColor::all(if hidden { LINE } else { acc.with_alpha(0.6) }),
                Pickable::IGNORE,
            ));
            if hidden {
                e.insert(BackgroundColor(BG_3.with_alpha(0.6)));
            } else {
                e.insert(vgrad(acc, shade(acc, 0.55)));
            }
            e.with_children(|p| {
                p.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(-3),
                        top: px(-3),
                        ..default()
                    },
                    UiTransform::from_scale(Vec2::splat(0.7)),
                    Pickable::IGNORE,
                ))
                .with_children(|p| spawn_tier_glyph(p, tier, hidden, false));
            });
        }
    });
}

fn spawn_operators(p: &mut ChildSpawnerCommands, fonts: &Fonts) {
    header(
        p,
        fonts,
        "OPERATORS",
        (
            label("hired 0/9", fonts.semi(FS_LABEL), TEXT_MID),
            OpHiredText,
        ),
    );
    for (tier, def) in TIERS.iter().enumerate() {
        p.spawn((row_card(56.0), Adapt::OpRow)).with_children(|p| {
            mini_badge(p, tier);
            p.spawn((
                Node {
                    flex_grow: 1.0,
                    min_width: px(0),
                    overflow: Overflow::clip_x(),
                    ..column(0.0)
                },
                Pickable::IGNORE,
            ))
            .with_children(|p| {
                p.spawn((
                    label(def.operator_name, fonts.bold(FS_BODY - 1.0), TEXT_HI),
                    OpName(tier),
                ));
                p.spawn((
                    label(def.name, fonts.semi(FS_LABEL - 1.0), TEXT_MID),
                    OpName(tier + 100),
                ));
            });
            // Locked.
            p.spawn((
                OpPart { tier, state: 0 },
                Node {
                    width: px(76),
                    justify_content: JustifyContent::Center,
                    ..row(SP_1 + 2.0)
                },
                Pickable::IGNORE,
            ))
            .with_children(|p| {
                spawn_lock(p, TEXT_LO);
                p.spawn(label("LOCKED", fonts.bold(FS_LABEL - 1.0), TEXT_LO));
            });
            // Hire.
            p.spawn((
                OpPart { tier, state: 1 },
                HireButton(tier),
                Adapt::OpHire,
                hire_button(Node {
                    display: Display::None,
                    ..sized(92.0, HIRE_H)
                }),
                observe(
                    move |_: On<Activate>, mut w: MessageWriter<HireRequested>| {
                        w.write(HireRequested { tier });
                    },
                ),
            ))
            .with_children(|p| {
                hire_heading(p, fonts, "HIRE");
                p.spawn(ink(
                    fmt_money(def.operator_cost),
                    fonts.mono(FS_LABEL),
                    Ink::Cost,
                ));
                spawn_afford_dot(p);
            });
            // Hired.
            p.spawn((
                OpPart { tier, state: 2 },
                Node {
                    display: Display::None,
                    width: px(92),
                    height: px(28),
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(R_BUTTON)),
                    ..row(SP_1 + 2.0)
                },
                BackgroundColor(ENERGY.with_alpha(0.10)),
                BorderColor::all(ENERGY.with_alpha(0.45)),
                Pickable::IGNORE,
            ))
            .with_children(|p| {
                spawn_check(p, 12.0, ENERGY, ());
                p.spawn(label("ON DUTY", fonts.bold(FS_LABEL - 1.0), ENERGY));
            });
        });
    }
}

fn stat_row(p: &mut ChildSpawnerCommands, fonts: &Fonts, name: &str, stat: Stat, color: Color) {
    p.spawn((
        Node {
            height: px(36),
            flex_shrink: 0.0,
            border: UiRect::bottom(px(1)),
            ..row(SP_2)
        },
        BorderColor {
            bottom: LINE.with_alpha(0.5),
            ..BorderColor::DEFAULT
        },
        Pickable::IGNORE,
    ))
    .with_children(|p| {
        p.spawn(label(name, fonts.semi(FS_BODY), TEXT_MID));
        p.spawn(spacer());
        p.spawn((label("", fonts.mono(FS_BODY), color), stat));
    });
}

#[derive(Component)]
pub struct AutosaveButton;

fn spawn_stats(p: &mut ChildSpawnerCommands, fonts: &Fonts) {
    super::contracts::spawn(p, fonts);
    super::prestige::spawn(p, fonts);
    header(p, fonts, "UTILITY REPORT", spacer());
    stat_row(p, fonts, "Lifetime earnings", Stat::Lifetime, MONEY);
    stat_row(p, fonts, "Income", Stat::Income, ENERGY);
    stat_row(p, fonts, "Time on the job", Stat::PlayTime, TEXT_HI);
    stat_row(p, fonts, "Units built", Stat::Units, TEXT_HI);
    stat_row(p, fonts, "Operators hired", Stat::Operators, TEXT_HI);
    stat_row(p, fonts, "Upgrades owned", Stat::Upgrades, TEXT_HI);
    p.spawn((row(SP_2), Pickable::IGNORE)).with_children(|p| {
        p.spawn(label("Autosave interval", fonts.semi(FS_BODY), TEXT_MID));
        p.spawn(spacer());
        p.spawn((
            AutosaveButton,
            button(ButtonStyle::Ghost, sized(112., 44.)),
            observe(
                |_: On<Activate>,
                 state: Res<State<crate::state::AppState>>,
                 mut game: ResMut<Game>| {
                    if *state.get() == crate::state::AppState::Playing {
                        game.0.cycle_autosave();
                    }
                },
            ),
        ))
        .with_children(|p| {
            p.spawn((label("", fonts.bold(FS_LABEL), TEXT_HI), Stat::Autosave));
        });
    });
    // Global milestone block.
    p.spawn(panel(
        1,
        Node {
            margin: UiRect::top(px(SP_3)),
            padding: UiRect::all(px(SP_3)),
            flex_shrink: 0.0,
            ..column(SP_2)
        },
    ))
    .with_children(|p| {
        p.spawn((row(SP_2), Pickable::IGNORE)).with_children(|p| {
            p.spawn(label("GRID MILESTONE", fonts.bold(FS_LABEL), ELECTRIC));
            p.spawn(spacer());
            p.spawn((
                label("", fonts.bold(FS_LABEL), FUSION.lighter(0.1)),
                Stat::GridBonus,
            ));
        });
        p.spawn((
            label("", fonts.semi(FS_LABEL), TEXT_MID),
            Stat::GridProgress,
        ));
        p.spawn((
            Node {
                height: px(8),
                border_radius: BorderRadius::all(px(4)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(WELL),
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((
                GridFill,
                Node {
                    width: percent(0),
                    height: percent(100),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                BackgroundGradient::from(LinearGradient::to_right(vec![
                    ColorStop::auto(ELECTRIC_DIM),
                    ColorStop::auto(ELECTRIC),
                ])),
                Pickable::IGNORE,
            ));
        });
        p.spawn((para("", fonts.semi(FS_LABEL), TEXT_MID), Stat::GridHint));
    });

    header(
        p,
        fonts,
        "ACHIEVEMENTS",
        (label("", fonts.bold(FS_BODY), MONEY), Stat::Awards),
    );
    p.spawn(para(
        "Each award adds 1% to all profits, even offline.",
        fonts.semi(FS_LABEL),
        TEXT_MID,
    ));
    for (i, a) in AWARDS.iter().enumerate() {
        p.spawn(row_card(58.)).with_children(|p| {
            p.spawn(column(1.)).with_children(|p| {
                p.spawn(label(a.name, fonts.bold(FS_BODY), TEXT_HI));
                p.spawn(label(a.description, fonts.semi(FS_LABEL), TEXT_MID));
            });
            p.spawn(spacer());
            p.spawn((label("", fonts.bold(FS_BODY), ELECTRIC), Stat::Award(i)));
        });
    }
}

#[allow(clippy::too_many_arguments)]
pub fn sync_tabs(
    active: Res<ActiveTab>,
    page: Res<PhonePage>,
    mode: Res<LayoutMode>,
    mut buttons: Query<(&TabButton, &mut ButtonState), Without<PhoneTabButton>>,
    mut contents: Query<(Entity, &TabContent, &mut Node)>,
    mut first: Local<bool>,
    mut commands: Commands,
) {
    let animate = *first;
    if !active.is_changed() && !page.is_changed() && !mode.is_changed() && *first {
        return;
    }
    *first = true;
    let shown = match *mode {
        LayoutMode::Desktop => Some(active.0),
        LayoutMode::Phone => page.0,
    };
    for (b, mut st) in &mut buttons {
        let sel = b.0 == active.0;
        if st.selected != sel {
            st.selected = sel;
        }
    }
    for (e, c, mut node) in &mut contents {
        let show = Some(c.0) == shown;
        let was = node.display != Display::None;
        set_display(&mut node, show);
        if show && !was && animate {
            // Tab switch: short slide-in (PLAN.md §6.5).
            commands.entity(e).insert((
                UiTransform::IDENTITY,
                Tween::new(TweenTarget::TranslateY, 10.0, 0.0, 0.18, out_cubic),
            ));
        }
    }
}

pub fn sync_upgrades(
    game: Res<Game>,
    mut rows: Query<(&UpgradeRow, &mut Node), Without<UpgradesDone>>,
    mut done: Query<&mut Node, (With<UpgradesDone>, Without<UpgradeRow>)>,
    mut owned_text: Query<&mut Text, With<UpgradesOwnedText>>,
) {
    if !game.is_changed() {
        return;
    }
    let s = &game.0;
    let mut unbought: Vec<usize> = (0..UPGRADE_COUNT)
        .filter(|&i| !s.upgrades.get(i).copied().unwrap_or(false))
        .collect();
    unbought.sort_by(|a, b| UPGRADES[*a].cost.total_cmp(&UPGRADES[*b].cost));
    unbought.truncate(5);
    for (r, mut node) in &mut rows {
        set_display(&mut node, unbought.contains(&r.0));
    }
    for mut node in &mut done {
        set_display(&mut node, unbought.is_empty());
    }
    let owned = s.upgrades.iter().filter(|b| **b).count();
    for mut t in &mut owned_text {
        set_text(&mut t, &format!("owned {owned}/{UPGRADE_COUNT}"));
    }
}

pub fn sync_operators(
    snap: Res<UiSnapshot>,
    mut parts: Query<(&OpPart, &mut Node)>,
    mut names: Query<(&OpName, &mut Text, &mut TextColor), Without<OpHiredText>>,
    mut hired: Query<&mut Text, (With<OpHiredText>, Without<OpName>)>,
) {
    for (part, mut node) in &mut parts {
        let t = &snap.tiers[part.tier];
        let state = if t.automated {
            2
        } else if t.owned > 0 {
            1
        } else {
            0
        };
        set_display(&mut node, state == part.state);
    }
    for (n, mut text, mut color) in &mut names {
        let tier = n.0 % 100;
        let sub = n.0 >= 100;
        let hidden = snap.tiers[tier].view == TierView::Hidden;
        let s = match (sub, hidden) {
            (false, false) => TIERS[tier].operator_name,
            (true, false) => TIERS[tier].name,
            (false, true) => "???",
            (true, true) => "Unknown technology",
        };
        set_text(&mut text, s);
        let c = match (sub, hidden) {
            (false, false) => TEXT_HI,
            (true, false) => TEXT_MID,
            _ => TEXT_LO,
        };
        set_color(&mut color, c);
    }
    let n = snap.tiers.iter().filter(|t| t.automated).count();
    for mut t in &mut hired {
        set_text(&mut t, &format!("hired {n}/{TIER_COUNT}"));
    }
}

/// Count only units that move a tier toward the current grid goal.
/// Suggest the weakest tier, breaking ties in unlock order to avoid spoilers.
fn grid_goal(s: &crate::economy::model::GameState) -> (String, String, f32) {
    let Some((i, weakest)) = s.tiers.iter().enumerate().min_by_key(|(_, t)| t.owned) else {
        return Default::default();
    };
    let Some(target) = GLOBAL_MILESTONES.into_iter().find(|&m| weakest.owned < m) else {
        return (
            "All grid milestones reached".into(),
            "Every tier has reached the final target.".into(),
            1.,
        );
    };
    let prev = math::prev_milestone(weakest.owned);
    let total = (target - prev) * TIER_COUNT as u32;
    let done: u32 = s.tiers.iter().map(|t| t.owned.min(target) - prev).sum();
    let ready = s.tiers.iter().filter(|t| t.owned >= target).count();
    let name = TIERS[i].name;
    let action = if weakest.owned == 0 {
        format!("Build {name} for {}.", fmt_money(math::bulk_cost(i, 0, 1)))
    } else {
        let count = target - weakest.owned;
        format!(
            "{name}: add {count} for {}.",
            fmt_money(math::bulk_cost(i, weakest.owned, count))
        )
    };
    (
        format!("{ready}/{} tiers at {target} for ×2 profit", TIER_COUNT),
        action,
        done as f32 / total as f32,
    )
}

pub fn sync_stats(
    game: Res<Game>,
    snap: Res<UiSnapshot>,
    mut stats: Query<(&Stat, &mut Text, &mut TextColor)>,
    mut fill: Query<&mut Node, With<GridFill>>,
) {
    let s = &game.0;
    let (grid, hint, frac) = grid_goal(s);
    let g = math::global_milestones(s);

    let progress = Progress::from_game(s);
    for (stat, mut text, mut color) in &mut stats {
        let v = match stat {
            Stat::Awards => {
                let n = progress.bonus_percent();
                format!("{n}/{}   +{n}% PROFIT", AWARDS.len())
            }
            Stat::Award(i) => {
                let a = AWARDS[*i];
                let earned = progress.earned(a);
                let ink = if earned { ENERGY } else { ELECTRIC };
                if color.0 != ink {
                    color.0 = ink;
                }
                if earned {
                    "EARNED  +1%".into()
                } else {
                    format!("{} / {}", progress.value(a), a.target)
                }
            }
            Stat::Autosave => format!("{}s   CHANGE", s.autosave_secs),
            Stat::Lifetime => fmt_money(s.lifetime_earned),
            Stat::Income => fmt_rate(snap.income),
            Stat::PlayTime => fmt_duration(s.play_secs),
            Stat::Units => fmt_count(
                s.tiers
                    .iter()
                    .map(|t| t.owned)
                    .fold(0u32, |a, b| a.saturating_add(b)),
            ),
            Stat::Operators => format!(
                "{}/{}",
                s.tiers.iter().filter(|t| t.automated).count(),
                TIER_COUNT
            ),
            Stat::Upgrades => format!(
                "{}/{}",
                s.upgrades.iter().filter(|b| **b).count(),
                UPGRADE_COUNT
            ),
            Stat::GridProgress => grid.clone(),
            Stat::GridHint => hint.clone(),
            Stat::GridBonus => format!("PROFIT ×{}", 1u64 << g.min(62)),
        };
        set_text(&mut text, &v);
    }
    for mut node in &mut fill {
        let w = percent(frac.clamp(0.0, 1.0) * 100.0);
        if node.width != w {
            node.width = w;
        }
    }
}

#[cfg(test)]
mod grid_tests {
    use super::*;
    #[test]
    fn hint_follows_unlock_order_then_tracks_remaining_units() {
        let mut s = crate::economy::model::GameState::default();
        let (_, hint, fraction) = grid_goal(&s);
        assert_eq!(hint, "Build Diesel Generators for $60.00.");
        assert!(fraction > 0.);
        for t in &mut s.tiers {
            t.owned = 500;
        }
        s.tiers[2].owned = 49;
        let (summary, hint, fraction) = grid_goal(&s);
        assert!(summary.starts_with("8/9 tiers at 50"));
        assert!(hint.starts_with("Solar Farms: add 1"));
        assert!((fraction - 224. / 225.).abs() < 1e-6);
        s.tiers[2].owned = 400;
        assert_eq!(grid_goal(&s).2, 1.);
    }
}
