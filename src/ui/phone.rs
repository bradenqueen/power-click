//! Phone layout (MOBILE_PLAN.md §7.1): the same entities as the desktop screen, adapted in place.
//!
//! Nothing is respawned when `LayoutMode` changes. Marked nodes ([`Adapt`]) get their `Node`
//! fields rewritten for the current mode, the side-panel tab pages are re-parented into the
//! phone page container, text below 13 px is bumped (and restored on desktop), and the bottom
//! tab bar replaces the side panel.
use super::icons::s;
use super::layout::{LayoutMode, SafeArea};
use super::markers::CashLabel;
use super::side_panel::{PhonePage, Tab, TabContent};
use super::theme::*;
use super::widgets::*;
use crate::sync::SyncStatus;
use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

/// Top bar height on phones, excluding the safe-area inset.
pub const PHONE_TOP_BAR_H: f32 = 56.0;
/// Bottom tab bar height on phones, excluding the safe-area inset.
pub const PHONE_TAB_BAR_H: f32 = 64.0;
/// Tier card height on phones.
pub const PHONE_CARD_H: f32 = 148.0;
/// Smallest text size on phones.
pub const PHONE_MIN_FONT: f32 = 13.0;
/// Touch targets are at least this tall.
pub const TOUCH_MIN: f32 = 44.0;

/// Which node a layout rule applies to.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Adapt {
    Root,
    TopBar,
    PhoneOnly,
    Logo,
    CashSlot,
    CashCaption,
    Divider,
    IncomeSlot,
    IncomeCaption,
    TopSpacer,
    SavedBlip,
    SyncButton,
    Body,
    SidePanel,
    Pages,
    TierGrid,
    Card,
    CardRight,
    RowD,
    Buy,
    Hire,
    RowSpacer,
    HiredCaption,
    LockedWell,
    TimerSlot,
    MsBar,
    PillDock,
    Pill,
    ModeBtn,
    PillHint,
    TabBar,
    UpgradeBtn,
    OpRow,
    OpHire,
}

/// Container the tab pages move into on phones.
#[derive(Component)]
pub struct PhonePages;
#[derive(Component)]
pub struct PhoneTabBar;
/// Bottom tab: `None` = the tier grid.
#[derive(Component)]
pub struct PhoneTabButton(pub Option<Tab>);
/// Status dot on the top bar sync button.
#[derive(Component)]
pub struct SyncDot;
/// Font size before the phone bump.
#[derive(Component)]
pub struct BaseFont(pub FontSize);

fn flex(show: bool) -> Display {
    if show { Display::Flex } else { Display::None }
}

/// Rewrite the layout fields of one marked node for `phone` or desktop.
fn adapt(kind: Adapt, phone: bool, safe: &SafeArea, n: &mut Node) {
    use Adapt::*;
    match kind {
        Root => {
            n.padding = if phone {
                UiRect::new(px(safe.left), px(safe.right), px(0), px(0))
            } else {
                UiRect::ZERO
            };
        }
        TopBar => {
            if phone {
                n.height = px(PHONE_TOP_BAR_H + safe.top);
                // 4 px right when the 44 px sync button sits there, else match the left padding.
                let right = if crate::sync::ENABLED { 4 } else { 14 };
                n.padding = UiRect::new(px(14), px(right), px(safe.top), px(0));
                n.column_gap = px(SP_2);
            } else {
                n.height = px(TOP_BAR_H);
                n.padding = UiRect::axes(px(SP_5), px(0));
                n.column_gap = px(SP_5);
            }
        }
        PhoneOnly | SyncButton => n.display = flex(phone),
        Logo | Divider | IncomeCaption | TopSpacer | SavedBlip | CashCaption | PillHint
        | RowSpacer => n.display = flex(!phone),
        CashSlot => {
            if phone {
                n.width = Val::Auto;
                n.flex_grow = 1.0;
                n.min_width = px(0);
                n.align_items = AlignItems::FlexStart;
            } else {
                n.width = px(SLOT_CASH);
                n.flex_grow = 0.0;
                n.align_items = AlignItems::FlexEnd;
            }
        }
        IncomeSlot => {
            if phone {
                n.width = Val::Auto;
                n.align_items = AlignItems::FlexEnd;
            } else {
                n.width = px(SLOT_RATE + 20.0);
                n.align_items = AlignItems::default();
            }
        }
        Body => {
            if phone {
                n.padding = UiRect::new(px(10), px(10), px(8), px(0));
                n.column_gap = px(0);
            } else {
                n.padding = UiRect::all(px(GUTTER));
                n.column_gap = px(GUTTER);
            }
        }
        SidePanel => n.display = flex(!phone),
        Pages => {
            if !phone {
                n.display = Display::None;
            }
        }
        TierGrid => {
            n.grid_auto_rows = vec![GridTrack::px(if phone { PHONE_CARD_H } else { CARD_H })];
            n.row_gap = px(if phone { 12.0 } else { CARD_GAP });
        }
        Card => n.height = px(if phone { PHONE_CARD_H } else { CARD_H }),
        CardRight => {
            n.justify_content = if phone {
                JustifyContent::SpaceBetween
            } else {
                JustifyContent::default()
            };
        }
        RowD => n.height = px(if phone { 48 } else { 44 }),
        Buy => {
            if phone {
                n.width = Val::Auto;
                n.flex_basis = px(0);
                n.flex_grow = 1.4;
                // Leave room for the crew pill on a 320 px phone.
                n.min_width = px(92);
                n.height = px(48);
            } else {
                n.width = px(BUY_W);
                n.flex_basis = Val::Auto;
                n.flex_grow = 0.0;
                n.min_width = Val::Auto;
                n.height = px(BUY_H);
            }
        }
        Hire => {
            if phone {
                n.width = Val::Auto;
                n.flex_basis = px(0);
                n.flex_grow = 1.0;
                n.min_width = px(104);
                n.height = px(TOUCH_MIN);
            } else {
                n.width = px(HIRE_W);
                n.flex_basis = Val::Auto;
                n.flex_grow = 0.0;
                n.min_width = Val::Auto;
                n.height = px(HIRE_H);
            }
        }
        LockedWell => {
            if phone {
                n.width = Val::Auto;
                n.flex_grow = 1.0;
                n.height = px(48);
            } else {
                n.width = px(BUY_W);
                n.flex_grow = 0.0;
                n.height = px(BUY_H);
            }
        }
        HiredCaption => {
            if phone {
                n.flex_grow = 1.0;
                n.flex_basis = px(0);
                n.min_width = px(104);
            } else {
                n.flex_grow = 0.0;
                n.flex_basis = Val::Auto;
                n.min_width = Val::Auto;
            }
        }
        TimerSlot => n.width = px(SLOT_TIMER),
        MsBar => n.width = px(if phone { 44.0 } else { 64.0 }),
        PillDock => {
            n.padding = UiRect::new(px(0), px(0), px(SP_2), px(if phone { SP_2 } else { 0.0 }));
            n.justify_content = if phone {
                JustifyContent::Center
            } else {
                JustifyContent::FlexStart
            };
        }
        Pill => {
            n.width = if phone { percent(100) } else { Val::Auto };
            n.max_width = if phone { px(380) } else { Val::Auto };
            // Include the border and vertical padding around the full touch target.
            n.height = px(if phone { TOUCH_MIN + 12.0 } else { 44.0 });
        }
        ModeBtn => {
            n.width = px(if phone { TOUCH_MIN } else { MODE_W });
            n.flex_grow = if phone { 1.0 } else { 0.0 };
            n.height = px(if phone { TOUCH_MIN } else { MODE_H });
        }
        UpgradeBtn => {
            n.width = px(if phone { 96.0 } else { 92.0 });
            n.height = px(if phone { TOUCH_MIN } else { 36.0 });
        }
        OpHire => {
            n.width = px(if phone { 96.0 } else { 92.0 });
            n.height = px(if phone { TOUCH_MIN } else { HIRE_H });
        }
        OpRow => n.height = px(if phone { 64.0 } else { 56.0 }),
        TabBar => {
            n.display = flex(phone);
            n.height = px(PHONE_TAB_BAR_H + if phone { safe.bottom } else { 0.0 });
            n.padding = UiRect::bottom(px(if phone { safe.bottom } else { 0.0 }));
        }
    }
}

/// Apply [`Adapt`] rules, re-parent tab pages, restyle cash text. Runs on mode / inset changes.
#[allow(clippy::too_many_arguments)]
pub fn apply_layout(
    mut commands: Commands,
    mode: Res<LayoutMode>,
    safe: Res<SafeArea>,
    mut nodes: Query<(&Adapt, &mut Node)>,
    mut cash: Query<&mut TextFont, With<CashLabel>>,
    pages: Query<Entity, With<PhonePages>>,
    panel: Query<Entity, With<super::SidePanel>>,
    contents: Query<(Entity, &TabContent)>,
    mut done: Local<bool>,
) {
    if *done && !mode.is_changed() && !safe.is_changed() {
        return;
    }
    *done = true;
    let phone = *mode == LayoutMode::Phone;
    for (kind, mut node) in &mut nodes {
        adapt(*kind, phone, &safe, &mut node);
    }
    for mut f in &mut cash {
        f.font_size = FontSize::Px(if phone { 24.0 } else { FS_CASH });
    }
    // Move (never respawn) the tab pages between the side panel and the phone page container.
    let target = if phone {
        pages.single().ok()
    } else {
        panel.single().ok()
    };
    if let Some(target) = target {
        let mut list: Vec<_> = contents.iter().map(|(e, c)| (c.0 as u8, e)).collect();
        list.sort();
        for (_, e) in list {
            commands.entity(e).insert(ChildOf(target));
        }
    }
}

type AllFonts<'w, 's> = Query<'w, 's, (Entity, &'static mut TextFont, Option<&'static BaseFont>)>;
type NewFonts<'w, 's> =
    Query<'w, 's, (Entity, &'static mut TextFont), (Added<TextFont>, Without<BaseFont>)>;

/// Bump text below 13 px on phones (remembering the original), restore on desktop.
/// Runs fully on a mode change, and for newly spawned text while on a phone.
pub fn bump_fonts(
    mut commands: Commands,
    mode: Res<LayoutMode>,
    mut texts: ParamSet<(AllFonts, NewFonts)>,
) {
    let phone = *mode == LayoutMode::Phone;
    if mode.is_changed() {
        for (e, mut f, base) in &mut texts.p0() {
            if phone {
                if let FontSize::Px(v) = f.font_size
                    && v < PHONE_MIN_FONT
                    && base.is_none()
                {
                    commands.entity(e).insert(BaseFont(f.font_size));
                    f.font_size = FontSize::Px(PHONE_MIN_FONT);
                }
            } else if let Some(b) = base {
                f.font_size = b.0;
                commands.entity(e).remove::<BaseFont>();
            }
        }
    } else if phone {
        for (e, mut f) in &mut texts.p1() {
            if let FontSize::Px(v) = f.font_size
                && v < PHONE_MIN_FONT
            {
                commands.entity(e).insert(BaseFont(f.font_size));
                f.font_size = FontSize::Px(PHONE_MIN_FONT);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Icons (the fonts carry no symbol glyphs, so these are drawn from nodes).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IconKind {
    Grid,
    Upgrades,
    Crew,
    Market,
    Stats,
    Cloud,
}

/// A `size`×`size` icon drawn from filled nodes. `tag` is added to every piece so a button's
/// colour system can recolour it (`Ink::Label`).
pub fn spawn_icon(
    p: &mut ChildSpawnerCommands,
    kind: IconKind,
    size: f32,
    color: Color,
    tag: impl Bundle + Clone,
) {
    let u = size / 24.0;
    p.spawn((
        Node {
            width: px(size),
            height: px(size),
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|p| {
        let mut piece = |x: f32, y: f32, w: f32, h: f32, r: f32, rot: f32| {
            p.spawn((
                s(x * u, y * u, w * u, h * u).r(r * u).rot(rot).c(color).b(),
                tag.clone(),
            ));
        };
        match kind {
            IconKind::Grid => {
                for (x, y) in [(2.0, 2.0), (13.0, 2.0), (2.0, 13.0), (13.0, 13.0)] {
                    piece(x, y, 9.0, 9.0, 3.0, 0.0);
                }
            }
            IconKind::Upgrades => {
                piece(10.5, 8.0, 3.0, 13.0, 1.5, 0.0);
                piece(7.0, 1.5, 3.0, 10.0, 1.5, 45.0);
                piece(14.0, 1.5, 3.0, 10.0, 1.5, -45.0);
                piece(4.0, 21.0, 16.0, 2.5, 1.25, 0.0);
            }
            IconKind::Crew => {
                piece(8.0, 2.5, 8.0, 8.0, 4.0, 0.0);
                piece(4.0, 13.0, 16.0, 8.5, 6.0, 0.0);
            }
            // Two opposing trade arrows.
            IconKind::Market => {
                piece(3.0, 6.0, 16.0, 3.0, 1.5, 0.0);
                piece(13.5, 3.2, 8.5, 3.0, 1.5, 45.0);
                piece(13.5, 8.8, 8.5, 3.0, 1.5, -45.0);
                piece(5.0, 16.0, 16.0, 3.0, 1.5, 0.0);
                piece(2.0, 13.2, 8.5, 3.0, 1.5, -45.0);
                piece(2.0, 18.8, 8.5, 3.0, 1.5, 45.0);
            }
            IconKind::Stats => {
                piece(3.0, 12.0, 5.0, 10.0, 1.5, 0.0);
                piece(9.5, 6.0, 5.0, 16.0, 1.5, 0.0);
                piece(16.0, 2.0, 5.0, 20.0, 1.5, 0.0);
            }
            IconKind::Cloud => {
                piece(2.0, 11.0, 20.0, 9.0, 4.5, 0.0);
                piece(5.0, 7.0, 9.0, 9.0, 4.5, 0.0);
                piece(11.0, 4.0, 10.0, 10.0, 5.0, 0.0);
            }
        }
    });
}

/// The bottom tab bar (spawned once; shown only in phone mode).
pub fn spawn_tab_bar(p: &mut ChildSpawnerCommands, fonts: &Fonts) {
    p.spawn((
        PhoneTabBar,
        Adapt::TabBar,
        Node {
            display: Display::None,
            height: px(PHONE_TAB_BAR_H),
            flex_shrink: 0.0,
            border: UiRect::top(px(1)),
            ..row(0.0)
        },
        BackgroundColor(BG_1),
        BorderColor {
            top: ELECTRIC.with_alpha(0.3),
            ..BorderColor::DEFAULT
        },
        BoxShadow::new(
            Color::srgba(0.0, 0.0, 0.0, 0.5),
            px(0),
            px(-2),
            px(0),
            px(16),
        ),
        ZIndex(2),
    ))
    .with_children(|p| {
        let mut tabs = vec![
            (None, "Grid", IconKind::Grid),
            (Some(Tab::Upgrades), "Upgrades", IconKind::Upgrades),
            (Some(Tab::Operators), "Crew", IconKind::Crew),
            (Some(Tab::Market), "Market", IconKind::Market),
            (Some(Tab::Stats), "Stats", IconKind::Stats),
        ];
        if crate::sync::ENABLED {
            tabs.push((Some(Tab::Sync), "Sync", IconKind::Cloud));
        }
        for (tab, name, icon) in tabs {
            p.spawn((
                PhoneTabButton(tab),
                button(
                    ButtonStyle::Tab,
                    Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        height: percent(100),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(2),
                        border_radius: BorderRadius::ZERO,
                        ..default()
                    },
                ),
                observe(move |_: On<Activate>, mut page: ResMut<PhonePage>| {
                    page.0 = tab;
                }),
            ))
            .with_children(|p| {
                spawn_icon(p, icon, 24.0, TEXT_MID, Ink::Label);
                p.spawn(ink(name, fonts.bold(FS_LABEL), Ink::Label));
                if let Some(tab) = tab {
                    super::badges::spawn(p, tab, 8.0, percent(26));
                }
                // Selected marker along the top edge.
                p.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: px(-1),
                        left: px(SP_4),
                        right: px(SP_4),
                        height: px(3),
                        border_radius: BorderRadius::bottom(px(2)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    Ink::Underline,
                    Pickable::IGNORE,
                ));
            });
        }
    });
}

/// Selected state of the bottom tabs, and the page container visibility.
pub fn sync_phone_tabs(
    mode: Res<LayoutMode>,
    page: Res<PhonePage>,
    mut tabs: Query<(&PhoneTabButton, &mut ButtonState)>,
    mut pages: Query<&mut Node, With<PhonePages>>,
) {
    let phone = *mode == LayoutMode::Phone;
    for (b, mut st) in &mut tabs {
        let sel = b.0 == page.0;
        if st.selected != sel {
            st.selected = sel;
        }
    }
    for mut n in &mut pages {
        set_display(&mut n, phone && page.0.is_some());
    }
}

// ---------------------------------------------------------------------------------------------
// Top bar sync button.

/// Cloud button with a status dot; opens the Sync page.
pub fn spawn_sync_button(p: &mut ChildSpawnerCommands) {
    p.spawn((
        Adapt::SyncButton,
        button(
            ButtonStyle::Tab,
            Node {
                display: Display::None,
                border_radius: BorderRadius::MAX,
                ..sized(TOUCH_MIN, TOUCH_MIN)
            },
        ),
        observe(|_: On<Activate>, mut page: ResMut<PhonePage>| {
            page.0 = Some(Tab::Sync);
        }),
    ))
    .with_children(|p| {
        spawn_icon(p, IconKind::Cloud, 24.0, TEXT_MID, Ink::Label);
        p.spawn((
            SyncDot,
            Node {
                position_type: PositionType::Absolute,
                right: px(9),
                bottom: px(9),
                width: px(11),
                height: px(11),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(TEXT_LO),
            BorderColor::all(BG_1),
            Pickable::IGNORE,
        ));
    });
}

/// Colour of the status dot for a [`SyncStatus`].
pub fn status_color(status: SyncStatus) -> Color {
    match status {
        SyncStatus::Off => TEXT_LO,
        SyncStatus::Idle => ENERGY,
        SyncStatus::Pulling | SyncStatus::Pushing => ELECTRIC,
        SyncStatus::Offline => MONEY,
        SyncStatus::Error => DANGER,
    }
}

pub fn sync_status_dot(
    status: Option<Res<SyncStatus>>,
    time: Res<Time>,
    mut dots: Query<&mut BackgroundColor, With<SyncDot>>,
) {
    let st = status.map_or(SyncStatus::Off, |s| *s);
    let mut c = status_color(st);
    if matches!(st, SyncStatus::Pulling | SyncStatus::Pushing) {
        c = c.with_alpha(0.55 + 0.45 * (time.elapsed_secs() * 6.0).sin());
    }
    for mut bg in &mut dots {
        set_bg(&mut bg, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phone_rules_respect_touch_minimums() {
        let safe = SafeArea {
            top: 48.0,
            bottom: 34.0,
            ..default()
        };
        let mut n = Node::default();
        adapt(Adapt::Buy, true, &safe, &mut n);
        assert_eq!(n.height, px(48));
        adapt(Adapt::Hire, true, &safe, &mut n);
        assert_eq!(n.height, px(44));
        adapt(Adapt::ModeBtn, true, &safe, &mut n);
        assert_eq!(n.width, px(TOUCH_MIN));
        assert_eq!(n.flex_grow, 1.0);
        assert_eq!(n.height, px(44));
        adapt(Adapt::TopBar, true, &safe, &mut n);
        assert_eq!(n.height, px(56.0 + 48.0));
        adapt(Adapt::TabBar, true, &safe, &mut n);
        assert_eq!(n.height, px(64.0 + 34.0));
        assert_eq!(n.padding.bottom, px(34));
        assert_eq!(n.display, Display::Flex);
    }

    #[test]
    fn action_pair_fits_a_320_px_phone() {
        let mut buy = Node::default();
        let mut crew = Node::default();
        adapt(Adapt::Buy, true, &SafeArea::default(), &mut buy);
        for kind in [Adapt::Hire, Adapt::HiredCaption] {
            adapt(kind, true, &SafeArea::default(), &mut crew);
            let (Val::Px(left), Val::Px(right)) = (buy.min_width, crew.min_width) else {
                panic!("expected fixed minimums")
            };
            let available = 320.0 - 2.0 * (10.0 + 1.0 + CARD_PAD) - BADGE - SP_3;
            assert!(left >= TOUCH_MIN && right >= TOUCH_MIN);
            assert!(left + SP_2 + right <= available);
        }
    }

    #[test]
    fn desktop_rules_restore_original_sizes() {
        let safe = SafeArea::default();
        let mut n = Node::default();
        adapt(Adapt::Buy, false, &safe, &mut n);
        assert_eq!((n.width, n.height), (px(BUY_W), px(BUY_H)));
        adapt(Adapt::Card, false, &safe, &mut n);
        assert_eq!(n.height, px(CARD_H));
        adapt(Adapt::TabBar, false, &safe, &mut n);
        assert_eq!(n.display, Display::None);
        adapt(Adapt::SidePanel, false, &safe, &mut n);
        assert_eq!(n.display, Display::Flex);
    }
}
