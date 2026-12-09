//! UiPlugin: spawns the whole screen once, then sync systems update it in place.
pub mod hud;
pub mod icons;
pub mod layout;
pub mod markers;
pub mod offline;
pub mod side_panel;
pub mod theme;
pub mod tier_card;
pub mod widgets;

use crate::economy::Game;
use crate::economy::data::{TIER_COUNT, TIERS};
use crate::economy::math;
use crate::economy::model::{Milestone, TierView};
use crate::state::{AppState, GameSet, SaveSystems};
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;
use bevy::window::PrimaryWindow;
use markers::{Affordable, BuyButton, HireButton, UpgradeButton};
use theme::*;
use widgets::{ButtonState, set_enabled};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UiSnapshot>()
            .init_resource::<hud::CashDisplay>()
            .init_resource::<hud::SavedBlipTimer>()
            .init_resource::<side_panel::ActiveTab>()
            .add_systems(
                Startup,
                (
                    |mut commands: Commands| {
                        commands.spawn(Camera2d);
                    },
                    init_fonts,
                    spawn_screen,
                )
                    .chain()
                    .after(SaveSystems::Load),
            )
            .add_systems(Update, hud::buy_mode_keys.in_set(GameSet::Input))
            .add_systems(
                Update,
                (
                    snapshot,
                    (
                        tier_card::sync_card_views,
                        tier_card::sync_card_texts,
                        tier_card::sync_card_bars,
                        tier_card::sync_card_chips,
                        sync_affordability,
                        hud::sync_hud,
                        hud::sync_buy_mode,
                        hud::saved_blip,
                        side_panel::sync_tabs,
                        side_panel::sync_upgrades,
                        side_panel::sync_operators,
                        side_panel::sync_stats,
                        offline::roll_up,
                        responsive,
                    ),
                    widgets::style_buttons,
                )
                    .chain()
                    .in_set(GameSet::Ui),
            )
            .add_systems(OnEnter(AppState::OfflineReport), offline::spawn_modal)
            .add_systems(OnExit(AppState::OfflineReport), offline::despawn_modal);
    }
}

fn init_fonts(mut commands: Commands, fonts: Option<ResMut<Assets<Font>>>) {
    commands.insert_resource(Fonts::load(fonts.map(|f| f.into_inner())));
}

/// Root of the tier list grid (columns change with window width).
#[derive(Component)]
pub struct TierGrid;
/// The side panel (width changes with window width).
#[derive(Component)]
pub struct SidePanel;

fn spawn_screen(mut commands: Commands, fonts: Res<Fonts>) {
    let fonts = fonts.into_inner();
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                min_height: px(0),
                min_width: px(0),
                overflow: Overflow::clip(),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            vgrad(BG_0, BG_0B),
        ))
        .with_children(|p| {
            hud::spawn_top_bar(p, fonts);
            // Body: tier list + side panel.
            p.spawn(Node {
                flex_grow: 1.0,
                min_height: px(0),
                flex_direction: FlexDirection::Row,
                padding: UiRect::all(px(GUTTER)),
                column_gap: px(GUTTER),
                ..default()
            })
            .with_children(|p| {
                // List wrapper (relative, so the buy-mode pill can float over it).
                p.spawn(Node {
                    flex_grow: 1.0,
                    min_width: px(0),
                    min_height: px(0),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|p| {
                    p.spawn((
                        Node {
                            flex_grow: 1.0,
                            min_height: px(0),
                            flex_direction: FlexDirection::Column,
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                        ScrollArea,
                    ))
                    .with_children(|p| {
                        p.spawn((
                            TierGrid,
                            Node {
                                display: Display::Grid,
                                width: percent(100),
                                grid_template_columns: vec![RepeatedGridTrack::flex(2, 1.0)],
                                grid_auto_rows: vec![GridTrack::px(CARD_H)],
                                row_gap: px(CARD_GAP),
                                column_gap: px(CARD_GAP),
                                // Room so the last row clears the floating buy-mode pill.
                                padding: UiRect::bottom(px(72)),
                                ..default()
                            },
                        ))
                        .with_children(|p| {
                            for i in 0..TIER_COUNT {
                                tier_card::spawn_card(p, fonts, i);
                            }
                        });
                    });
                    hud::spawn_buy_mode_pill(p, fonts);
                });
                side_panel::spawn_side_panel(p, fonts);
            });
        });
}

/// Per-tier numbers computed once per frame for every sync system.
#[derive(Clone, Copy, Debug)]
pub struct TierSnap {
    pub view: TierView,
    pub owned: u32,
    pub qty: u32,
    pub cost: f64,
    pub can_buy: bool,
    pub can_hire: bool,
    pub unit_cost0: f64,
    pub cycle: f64,
    pub revenue: f64,
    pub progress: f64,
    pub running: bool,
    pub automated: bool,
    pub fast: bool,
    pub next_milestone: Option<(u32, Milestone)>,
    pub milestone_frac: f64,
}

impl Default for TierSnap {
    fn default() -> Self {
        Self {
            view: TierView::Hidden,
            owned: 0,
            qty: 1,
            cost: 0.0,
            can_buy: false,
            can_hire: false,
            unit_cost0: 0.0,
            cycle: 1.0,
            revenue: 0.0,
            progress: 0.0,
            running: false,
            automated: false,
            fast: false,
            next_milestone: None,
            milestone_frac: 0.0,
        }
    }
}

#[derive(Resource, Default, Debug)]
pub struct UiSnapshot {
    pub tiers: [TierSnap; TIER_COUNT],
    pub income: f64,
}

fn snapshot(game: Res<Game>, mut snap: ResMut<UiSnapshot>) {
    let s = &game.0;
    if s.tiers.len() < TIER_COUNT {
        return;
    }
    for i in 0..TIER_COUNT {
        let st = &s.tiers[i];
        let qty = math::buy_quantity(s, i).max(1);
        let cost = math::bulk_cost(i, st.owned, qty);
        let cycle = math::cycle_secs(i, st.owned.max(1));
        let running = st.running || st.automated;
        let next = math::next_milestone(st.owned);
        let frac = match next {
            Some((at, _)) => {
                let prev = tier_card::prev_threshold(at);
                ((st.owned.saturating_sub(prev)) as f64 / (at - prev).max(1) as f64).clamp(0.0, 1.0)
            }
            None => 1.0,
        };
        snap.tiers[i] = TierSnap {
            view: math::tier_view(s, i),
            owned: st.owned,
            qty,
            cost,
            can_buy: cost.is_finite() && s.cash >= cost,
            can_hire: st.owned >= 1 && !st.automated && s.cash >= TIERS[i].operator_cost,
            unit_cost0: math::unit_cost(i, 0),
            cycle,
            revenue: math::revenue_per_cycle(s, i),
            progress: st.progress,
            running,
            automated: st.automated,
            fast: tier_card::is_fast(cycle, running && st.owned > 0),
            next_milestone: next,
            milestone_frac: frac,
        };
    }
    snap.income = math::total_income(s);
}

type AffQ<'w, 's, M, F> = Query<'w, 's, (Entity, &'static M, &'static mut ButtonState), F>;

/// Enabled flag + `Affordable` marker on buy / hire / upgrade buttons.
fn sync_affordability(
    mut commands: Commands,
    snap: Res<UiSnapshot>,
    game: Res<Game>,
    mut buys: AffQ<BuyButton, ()>,
    mut hires: AffQ<HireButton, Without<BuyButton>>,
    mut ups: AffQ<UpgradeButton, (Without<BuyButton>, Without<HireButton>)>,
    marked: Query<(), With<Affordable>>,
) {
    for (e, b, mut st) in &mut buys {
        let en = snap.tiers[b.0].can_buy;
        set_enabled(&mut commands, e, &mut st, en, false);
        fix_marker(&mut commands, e, en, marked.contains(e));
    }
    for (e, h, mut st) in &mut hires {
        let en = snap.tiers[h.0].can_hire;
        set_enabled(&mut commands, e, &mut st, en, false);
        fix_marker(&mut commands, e, en, marked.contains(e));
    }
    let s = &game.0;
    for (e, u, mut st) in &mut ups {
        let bought = s.upgrades.get(u.0).copied().unwrap_or(true);
        let en = !bought && s.cash >= crate::economy::data::UPGRADES[u.0].cost;
        set_enabled(&mut commands, e, &mut st, en, false);
        fix_marker(&mut commands, e, en, marked.contains(e));
    }
}

/// Buttons spawn `enabled = true` without the marker; reconcile once.
fn fix_marker(commands: &mut Commands, e: Entity, en: bool, has: bool) {
    if en && !has {
        commands.entity(e).insert(Affordable);
    } else if !en && has {
        commands.entity(e).remove::<Affordable>();
    }
}

/// UiScale from window size, tier grid columns and side panel width.
fn responsive(
    windows: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Option<ResMut<UiScale>>,
    mut grid: Query<&mut Node, (With<TierGrid>, Without<SidePanel>)>,
    mut panel: Query<&mut Node, (With<SidePanel>, Without<TierGrid>)>,
    mut last: Local<Option<(f32, f32)>>,
) {
    let Ok(win) = windows.single() else {
        return;
    };
    let (w, h) = (win.width(), win.height());
    if *last == Some((w, h)) {
        return;
    }
    *last = Some((w, h));
    if let Some(mut s) = ui_scale {
        let scale = (w / 1280.0).min(h / 800.0).clamp(0.85, 1.25);
        if (s.0 - scale).abs() > f32::EPSILON {
            s.0 = scale;
        }
    }
    let cols = if w >= TWO_COL_MIN_W { 2 } else { 1 };
    for mut node in &mut grid {
        node.grid_template_columns = vec![RepeatedGridTrack::flex(cols, 1.0)];
    }
    let pw = if w < NARROW_PANEL_MAX_W {
        SIDE_PANEL_W_NARROW
    } else {
        SIDE_PANEL_W
    };
    for mut node in &mut panel {
        node.width = px(pw);
    }
}

#[cfg(test)]
mod tests {
    use super::markers::{BuyButton, BuyModeButton, TierBadge};
    use super::*;
    use crate::economy::EconomyPlugin;
    use crate::economy::model::BuyMode;
    use bevy::state::app::StatesPlugin;
    use bevy::ui_widgets::Activate;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<AppState>()
            .init_resource::<crate::state::OfflineReport>();
        crate::messages::add_messages(&mut app);
        app.configure_sets(
            Update,
            (GameSet::Input, GameSet::Economy, GameSet::Ui, GameSet::Fx).chain(),
        )
        .add_plugins((EconomyPlugin, UiPlugin));
        app.update();
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Playing);
        app.update();
        app
    }

    fn find<C: Component>(app: &mut App, pred: impl Fn(&C) -> bool) -> Entity {
        let mut q = app.world_mut().query::<(Entity, &C)>();
        q.iter(app.world())
            .find(|(_, c)| pred(c))
            .map(|(e, _)| e)
            .expect("entity")
    }

    #[test]
    fn screen_spawns_once_with_all_cards() {
        let mut app = app();
        app.update();
        let mut q = app.world_mut().query::<&markers::TierCard>();
        assert_eq!(q.iter(app.world()).count(), TIER_COUNT);
    }

    #[test]
    fn buttons_write_requests() {
        let mut app = app();
        app.world_mut().resource_mut::<Game>().0.cash = 1e6;
        let buy = find::<BuyButton>(&mut app, |b| b.0 == 0);
        app.world_mut().trigger(Activate { entity: buy });
        app.update();
        app.update();
        assert_eq!(app.world().resource::<Game>().0.tiers[0].owned, 2);

        let mode = find::<BuyModeButton>(&mut app, |b| b.0 == BuyMode::X10);
        app.world_mut().trigger(Activate { entity: mode });
        app.update();
        app.update();
        assert_eq!(app.world().resource::<Game>().0.buy_mode, BuyMode::X10);

        let badge = find::<TierBadge>(&mut app, |b| b.0 == 0);
        app.world_mut().trigger(Activate { entity: badge });
        app.update();
        app.update();
        let t = &app.world().resource::<Game>().0.tiers[0];
        assert!(t.running || t.progress > 0.0 || app.world().resource::<Game>().0.cash > 0.0);
    }

    #[test]
    fn offline_modal_collects() {
        let mut app = app();
        app.world_mut()
            .insert_resource(crate::state::OfflineReport {
                secs: 120.0,
                earned: 50.0,
            });
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::OfflineReport);
        app.update();
        let mut q = app.world_mut().query::<&markers::OfflineModal>();
        assert_eq!(q.iter(app.world()).count(), 1);
        let collect =
            find::<widgets::ButtonStyle>(&mut app, |s| *s == widgets::ButtonStyle::Primary);
        app.world_mut().trigger(Activate { entity: collect });
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<State<AppState>>().get(),
            AppState::Playing
        );
        let mut q = app.world_mut().query::<&markers::OfflineBackdrop>();
        assert_eq!(q.iter(app.world()).count(), 0);
    }
}
