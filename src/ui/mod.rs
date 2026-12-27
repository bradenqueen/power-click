//! UiPlugin: spawns the whole screen once, then sync systems update it in place.
mod badges;
mod contracts;
mod demand;
pub mod hud;
pub mod icons;
pub mod layout;
pub mod markers;
mod markets;
pub mod offline;
pub mod phone;
mod prestige;
mod research;
pub mod settings;
pub mod side_panel;
mod tenders;
pub mod theme;
pub mod tier_card;
pub mod touch_scroll;
pub mod widgets;

use crate::economy::Game;
use crate::economy::data::{TIER_COUNT, TIERS};
use crate::economy::math;
use crate::economy::model::{Milestone, TierView};
use crate::state::{AppState, GameSet, SaveSystems};
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;
use bevy::window::PrimaryWindow;
use layout::LayoutMode;
use markers::{Affordable, BuyButton, HireButton, UpgradeButton};
use phone::Adapt;
use theme::*;
use widgets::{ButtonState, set_enabled};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        // `PT_TAB=grid|upgrades|crew|market|stats|sync` picks the first visible page (QA hook).
        let first_tab = std::env::var("PT_TAB")
            .ok()
            .and_then(|v| side_panel::Tab::from_env(&v));
        app.init_resource::<UiSnapshot>()
            .init_resource::<prestige::Review>()
            .init_resource::<hud::CashDisplay>()
            .init_resource::<hud::SavedBlipTimer>()
            .insert_resource(side_panel::ActiveTab(
                first_tab.flatten().unwrap_or_default(),
            ))
            .insert_resource(side_panel::PhonePage(first_tab.unwrap_or(None)))
            .init_resource::<LayoutMode>()
            .init_resource::<layout::SafeArea>()
            .add_message::<crate::sync::SyncRequest>()
            .init_resource::<settings::LinkEntry>()
            .add_plugins(touch_scroll::TouchScrollPlugin)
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
                    layout::update_layout_mode,
                    phone::apply_layout,
                    phone::bump_fonts,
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
                        phone::sync_phone_tabs,
                        phone::sync_status_dot,
                        settings::clear_entry_on_link,
                        settings::sync_settings,
                        side_panel::sync_upgrades,
                        side_panel::sync_operators,
                        side_panel::sync_stats,
                        contracts::sync,
                        (
                            research::sync,
                            markets::sync,
                            tenders::sync,
                            prestige::sync,
                            demand::sync,
                            badges::sync,
                        ),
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
            Adapt::Root,
            vgrad(BG_0, BG_0B),
        ))
        .with_children(|p| {
            hud::spawn_top_bar(p, fonts);
            // Body: tier list + side panel.
            p.spawn((
                Node {
                    flex_grow: 1.0,
                    min_height: px(0),
                    flex_direction: FlexDirection::Row,
                    padding: UiRect::all(px(GUTTER)),
                    column_gap: px(GUTTER),
                    ..default()
                },
                Adapt::Body,
            ))
            .with_children(|p| {
                // Only the list scrolls. Its sibling reserves space for the buy controls.
                p.spawn(Node {
                    flex_grow: 1.0,
                    min_width: px(0),
                    min_height: px(0),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|p| {
                    demand::spawn(p, fonts);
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
                            Adapt::TierGrid,
                            Node {
                                display: Display::Grid,
                                width: percent(100),
                                grid_template_columns: vec![RepeatedGridTrack::flex(2, 1.0)],
                                grid_auto_rows: vec![GridTrack::px(CARD_H)],
                                row_gap: px(CARD_GAP),
                                column_gap: px(CARD_GAP),
                                flex_shrink: 0.0,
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
                // Phone: the tab pages are re-parented in here (hidden on desktop).
                p.spawn((
                    phone::PhonePages,
                    Adapt::Pages,
                    Node {
                        display: Display::None,
                        position_type: PositionType::Absolute,
                        left: px(0),
                        right: px(0),
                        top: px(0),
                        bottom: px(0),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    },
                    BackgroundColor(Color::srgb_u32(0x0A101D)),
                ));
            });
            phone::spawn_tab_bar(p, fonts);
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
    mode: Res<LayoutMode>,
    ui_scale: Option<ResMut<UiScale>>,
    mut grid: Query<&mut Node, (With<TierGrid>, Without<SidePanel>)>,
    mut panel: Query<&mut Node, (With<SidePanel>, Without<TierGrid>)>,
    mut last: Local<Option<(f32, f32, LayoutMode)>>,
) {
    let Ok(win) = windows.single() else {
        return;
    };
    let (w, h) = (win.width(), win.height());
    if *last == Some((w, h, *mode)) {
        return;
    }
    *last = Some((w, h, *mode));
    let phone = *mode == LayoutMode::Phone;
    if let Some(mut s) = ui_scale {
        // Phones lay out in true logical px (touch targets are physical sizes).
        let scale = if phone {
            1.0
        } else {
            (w / 1280.0).min(h / 800.0).clamp(0.85, 1.25)
        };
        if (s.0 - scale).abs() > f32::EPSILON {
            s.0 = scale;
        }
    }
    let cols = if w >= TWO_COL_MIN_W && !phone { 2 } else { 1 };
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
    fn autosave_selector_cycles_supported_intervals() {
        let mut app = app();
        let button = find::<side_panel::AutosaveButton>(&mut app, |_| true);
        for secs in [30, 60, 5, 10] {
            app.world_mut().trigger(Activate { entity: button });
            app.update();
            assert_eq!(app.world().resource::<Game>().0.autosave_secs, secs);
        }
    }

    #[test]
    fn demand_button_pays_once_then_restores_the_contract() {
        let mut app = app();
        app.insert_resource(crate::economy::WallClock::manual(0.));
        let s = &mut app.world_mut().resource_mut::<Game>().0;
        s.play_secs = 180.;
        s.tiers[0].automated = true;
        app.update();
        let button = find::<demand::Action>(&mut app, |a| matches!(a, demand::Action::Order(1)));
        app.world_mut().trigger(Activate { entity: button });
        app.world_mut().trigger(Activate { entity: button });
        app.update();
        assert_eq!(app.world().resource::<Game>().0.cash, 15.);
        assert!(matches!(
            app.world().get::<demand::Action>(button),
            Some(demand::Action::None)
        ));
    }

    #[test]
    fn connected_region_sells_once_at_displayed_price() {
        let mut app = app();
        let button = find::<markets::Dispatch>(&mut app, |b| b.region == 0);
        let s = &mut app.world_mut().resource_mut::<Game>().0;
        s.cash = 2500.;
        s.tiers[1].owned = 5;
        s.tiers[0].automated = true;
        app.world_mut().trigger(Activate { entity: button });
        app.world_mut().resource_mut::<Game>().0.play_secs = 35.;
        app.update();
        let cash = app.world().resource::<Game>().0.cash;
        app.world_mut().trigger(Activate { entity: button });
        app.world_mut().trigger(Activate { entity: button });
        assert_eq!(app.world().resource::<Game>().0.cash, cash + 400.);
    }

    #[test]
    fn tender_button_delivers_one_order_per_draw() {
        use crate::economy::contracts::CAMPAIGN;
        let mut app = app();
        app.insert_resource(crate::economy::WallClock::manual(0.));
        let button = find::<tenders::Deliver>(&mut app, |_| true);
        let s = &mut app.world_mut().resource_mut::<Game>().0;
        s.contracts = CAMPAIGN.len();
        s.orbital_stage = 1;
        s.play_secs = 1e4;
        for r in &mut s.regions {
            r.connected = true;
        }
        app.update();
        // Grid banner and Market page both offer it. Only one tap may count.
        let banner = find::<demand::Action>(&mut app, |a| *a == demand::Action::Tender(0));
        app.world_mut().trigger(Activate { entity: button });
        app.world_mut().trigger(Activate { entity: button });
        app.world_mut().trigger(Activate { entity: banner });
        app.update();
        assert_eq!(app.world().resource::<Game>().0.tenders, 1);
        assert_eq!(app.world().get::<tenders::Deliver>(button).unwrap().0, 1);
    }

    #[test]
    fn paid_contract_funds_one_research_choice() {
        let mut app = app();
        let claim = find::<contracts::Claim>(&mut app, |_| true);
        let tech = find::<research::Learn>(&mut app, |b| b.0 == 0);
        app.world_mut().trigger(Activate { entity: tech });
        assert_eq!(app.world().resource::<Game>().0.research, 0);
        app.world_mut().resource_mut::<Game>().0.tiers[0].owned = 5;
        app.world_mut().trigger(Activate { entity: claim });
        app.update();
        app.world_mut().trigger(Activate { entity: tech });
        app.update();
        let s = &app.world().resource::<Game>().0;
        assert_eq!(s.research, 1);
        assert_eq!(math::revenue_per_cycle(s, 0), 5.25);
    }

    #[test]
    fn claim_button_tracks_the_displayed_job() {
        let mut app = app();
        let button = find::<contracts::Claim>(&mut app, |_| true);
        app.world_mut().trigger(Activate { entity: button });
        assert_eq!(app.world().resource::<Game>().0.contracts, 0);
        app.world_mut().resource_mut::<Game>().0.tiers[0].owned = 5;
        app.world_mut().resource_mut::<Game>().0.tiers[1].owned = 2;
        app.update();
        app.world_mut().trigger(Activate { entity: button });
        app.world_mut().trigger(Activate { entity: button });
        app.update();
        assert_eq!(app.world().resource::<Game>().0.cash, 25.);
        assert_eq!(app.world().get::<contracts::Claim>(button).unwrap().0, 1);
    }

    #[test]
    fn next_button_advances_to_successive_milestones() {
        let mut app = app();
        app.world_mut().resource_mut::<Game>().0.cash = 1e6;
        let mode = find::<BuyModeButton>(&mut app, |b| b.0 == BuyMode::Next);
        let buy = find::<BuyButton>(&mut app, |b| b.0 == 0);
        app.world_mut().trigger(Activate { entity: mode });
        app.update();
        for target in [25, 50] {
            app.world_mut().trigger(Activate { entity: buy });
            app.update();
            app.update();
            assert_eq!(app.world().resource::<Game>().0.tiers[0].owned, target);
        }
    }

    #[test]
    fn buy_controls_reserve_space_outside_the_scroller() {
        let mut app = app();
        for layout in [LayoutMode::Desktop, LayoutMode::Phone, LayoutMode::Desktop] {
            *app.world_mut().resource_mut::<LayoutMode>() = layout;
            app.update();
            let grid = find::<TierGrid>(&mut app, |_| true);
            let dock = find::<Adapt>(&mut app, |kind| *kind == Adapt::PillDock);
            let parent = |e| app.world().get::<ChildOf>(e).unwrap().parent();
            let scroller = parent(grid);
            assert!(app.world().get::<ScrollArea>(scroller).is_some());
            assert_eq!(parent(scroller), parent(dock));
            let node = app.world().get::<Node>(dock).unwrap();
            assert_eq!(node.position_type, PositionType::Relative);
            assert_eq!(node.flex_shrink, 0.0);
            assert_eq!(node.bottom, Val::Auto);
        }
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
    fn layout_switch_reparents_pages_without_respawn() {
        use side_panel::{PhonePage, Tab, TabContent};
        let mut app = app();
        app.update();
        let ids = |app: &mut App| -> Vec<Entity> {
            let mut q = app.world_mut().query::<(Entity, &TabContent)>();
            let mut v: Vec<_> = q.iter(app.world()).map(|(e, c)| (c.0 as u8, e)).collect();
            v.sort();
            v.into_iter().map(|(_, e)| e).collect()
        };
        let before = ids(&mut app);
        assert_eq!(before.len(), if crate::sync::ENABLED { 5 } else { 4 });
        let panel = find::<SidePanel>(&mut app, |_| true);
        let pages = find::<phone::PhonePages>(&mut app, |_| true);
        let parent = |app: &App, e: Entity| app.world().get::<ChildOf>(e).unwrap().parent();
        assert!(before.iter().all(|e| parent(&app, *e) == panel));

        *app.world_mut().resource_mut::<LayoutMode>() = LayoutMode::Phone;
        app.world_mut().resource_mut::<PhonePage>().0 = Some(Tab::Stats);
        app.update();
        app.update();
        assert!(before.iter().all(|e| parent(&app, *e) == pages));
        // Only the chosen page is displayed, and the tab bar / side panel swapped.
        let shown = before
            .iter()
            .filter(|e| app.world().get::<Node>(**e).unwrap().display != Display::None)
            .count();
        assert_eq!(shown, 1);
        let bar = find::<phone::PhoneTabBar>(&mut app, |_| true);
        assert_ne!(app.world().get::<Node>(bar).unwrap().display, Display::None);
        assert_eq!(
            app.world().get::<Node>(panel).unwrap().display,
            Display::None
        );

        *app.world_mut().resource_mut::<LayoutMode>() = LayoutMode::Desktop;
        app.update();
        app.update();
        assert!(before.iter().all(|e| parent(&app, *e) == panel));
        assert_eq!(ids(&mut app), before, "pages must be moved, not respawned");
        assert_eq!(app.world().get::<Node>(bar).unwrap().display, Display::None);
    }

    #[test]
    fn sync_buttons_write_requests() {
        use crate::sync::SyncRequest;
        if !crate::sync::ENABLED {
            return; // no Sync page is spawned while cloud sync is deferred
        }
        let mut app = app();
        app.update();
        let key = |app: &mut App, name: &str| -> Entity {
            let mut q = app.world_mut().query::<(Entity, &Children)>();
            let all: Vec<_> = q.iter(app.world()).map(|(e, c)| (e, c.to_vec())).collect();
            for (e, kids) in all {
                for k in kids {
                    if let Some(t) = app.world().get::<Text>(k)
                        && t.0 == name
                        && app.world().get::<bevy::ui_widgets::Button>(e).is_some()
                    {
                        return e;
                    }
                }
            }
            panic!("no button {name}");
        };
        for c in "0123456789ABCDEF".chars() {
            let k = key(&mut app, &c.to_string());
            app.world_mut().trigger(Activate { entity: k });
        }
        app.update();
        let link = key(&mut app, "LINK THIS DEVICE");
        app.world_mut().trigger(Activate { entity: link });
        let enable = key(&mut app, "TURN ON CLOUD SYNC");
        app.world_mut().trigger(Activate { entity: enable });
        let now = key(&mut app, "SYNC NOW");
        app.world_mut().trigger(Activate { entity: now });
        let mut r = app
            .world_mut()
            .resource_mut::<Messages<SyncRequest>>()
            .drain()
            .map(|m| format!("{m:?}"))
            .collect::<Vec<_>>();
        r.sort();
        assert_eq!(
            r,
            vec![
                "Enable".to_string(),
                "Link(\"PT-0123-4567-89AB-CDEF\")".to_string(),
                "Pull".to_string()
            ]
        );
    }

    #[test]
    fn sync_ui_follows_enabled_flag() {
        use side_panel::{Tab, TabButton, TabContent};
        let mut app = app();
        app.update();
        let w = app.world_mut();
        let desk = w.query::<&TabButton>().iter(w).any(|b| b.0 == Tab::Sync);
        let pages = w.query::<&TabContent>().iter(w).any(|c| c.0 == Tab::Sync);
        let phone = w
            .query::<&phone::PhoneTabButton>()
            .iter(w)
            .any(|b| b.0 == Some(Tab::Sync));
        let buttons = w.query::<&Adapt>().iter(w).any(|a| *a == Adapt::SyncButton);
        for found in [desk, pages, phone, buttons] {
            assert_eq!(found, crate::sync::ENABLED);
        }
        assert_eq!(Tab::from_env("sync").is_some(), crate::sync::ENABLED);
        assert!(Tab::from_env("stats").is_some());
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
        let modal = find::<markers::OfflineModal>(&mut app, |_| true);
        let mut q = app.world_mut().query::<(Entity, &widgets::ButtonStyle)>();
        let collect = q
            .iter(app.world())
            .map(|(e, _)| e)
            .find(|e| {
                app.world().get::<widgets::ButtonStyle>(*e) == Some(&widgets::ButtonStyle::Primary)
                    && app
                        .world()
                        .entity(*e)
                        .get::<ChildOf>()
                        .is_some_and(|c| c.parent() == modal)
            })
            .expect("collect button");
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
