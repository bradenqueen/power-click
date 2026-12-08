// Verified against bevy 0.20.1 with `cargo check` (rustc 1.100.1) on 2026-12-08.
// Reference only: not part of the build. Copy patterns from here, not from memory.

use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets::{Activate, Button, observe},
    window::{ExitSystems, WindowCloseRequested, WindowResolution},
    winit::WinitSettings,
};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum AppState { #[default] Loading, OfflineReport, Playing }

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum GameSet { Input, Economy, Ui, Fx }

#[derive(Resource, Default, Serialize, Deserialize)]
struct Wallet { money: f64 }

#[derive(Message, Clone, Copy)]
struct PurchaseRequested { tier: usize }

#[derive(Component, Clone, Copy)]
struct TierId(usize);

#[derive(Component)]
struct MoneyLabel;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Power Tycoon".into(),
                resolution: WindowResolution::new(1280, 800),
                ..default()
            }),
            close_when_requested: true,
            ..default()
        }))
        .insert_resource(WinitSettings::game())
        .insert_resource(ClearColor(Color::srgb(0.05, 0.06, 0.09)))
        .init_state::<AppState>()
        .init_resource::<Wallet>()
        .add_message::<PurchaseRequested>()
        .configure_sets(Update, (GameSet::Input, GameSet::Economy, GameSet::Ui, GameSet::Fx)
            .chain().run_if(in_state(AppState::Playing)))
        .add_systems(Startup, setup)
        .add_systems(OnEnter(AppState::Loading), |mut n: ResMut<NextState<AppState>>| n.set(AppState::Playing))
        .add_systems(Update, (
            tick.in_set(GameSet::Economy),
            handle_purchase.in_set(GameSet::Economy).after(tick),
            update_label.in_set(GameSet::Ui),
            button_fx.in_set(GameSet::Fx),
        ))
        .add_systems(Last, (save_on_close.before(ExitSystems), save_on_exit.after(ExitSystems)))
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((
        Node { width: percent(100), height: percent(100), flex_direction: FlexDirection::Column,
               align_items: AlignItems::Center, justify_content: JustifyContent::Center, row_gap: px(12), ..default() },
        BackgroundGradient::from(LinearGradient::to_bottom(vec![
            ColorStop::auto(Color::srgb(0.08, 0.10, 0.18)), ColorStop::auto(Color::srgb(0.02, 0.02, 0.05))])),
        children![
            (Text::new("$0"), TextFont { font_size: FontSize::Px(40.0), ..default() },
             TextColor(Color::srgb(1.0, 0.85, 0.2)), MoneyLabel),
            (Button, Hovered::default(), TierId(0),
             Node { padding: UiRect::axes(px(24), px(12)), border_radius: BorderRadius::all(px(12)), ..default() },
             BackgroundColor(Color::srgb(0.2, 0.5, 0.9)),
             BoxShadow::new(Color::BLACK.with_alpha(0.6), px(0), px(4), px(0), px(10)),
             UiTransform::IDENTITY,
             observe(|ev: On<Activate>, q: Query<&TierId>, mut w: MessageWriter<PurchaseRequested>| {
                 if let Ok(t) = q.get(ev.entity) { w.write(PurchaseRequested { tier: t.0 }); }
             }),
             children![(Text::new("Buy Solar Panel"), TextFont::from_font_size(20.0), TextColor(Color::WHITE))]),
        ],
    ));
}

fn tick(time: Res<Time>, mut wallet: ResMut<Wallet>) {
    // Time<Virtual> clamps delta to 250ms by default: use wall clock for long gaps.
    wallet.money += 1.0 * time.delta_secs_f64();
}

fn handle_purchase(mut reader: MessageReader<PurchaseRequested>, mut wallet: ResMut<Wallet>) {
    for req in reader.read() { wallet.money -= 1.0 + req.tier as f64; }
}

fn update_label(wallet: Res<Wallet>, mut q: Query<&mut Text, With<MoneyLabel>>) {
    if !wallet.is_changed() { return; }
    for mut t in &mut q { **t = format!("${:.2}", wallet.money); }
}

fn button_fx(mut q: Query<(&Hovered, Has<Pressed>, &mut UiTransform), With<Button>>) {
    for (h, pressed, mut tf) in &mut q {
        tf.scale = Vec2::splat(if pressed { 0.95 } else if h.get() { 1.04 } else { 1.0 });
    }
}

fn now_unix() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }

fn save_on_close(mut r: MessageReader<WindowCloseRequested>, wallet: Res<Wallet>) {
    if r.read().next().is_some() { write_save(&wallet); }
}

fn save_on_exit(mut r: MessageReader<AppExit>, wallet: Res<Wallet>) {
    if r.read().next().is_some() { write_save(&wallet); }
}

fn write_save(wallet: &Wallet) {
    let Some(dir) = dirs::data_dir().map(|d| d.join("power_tycoon")) else { return };
    let _ = std::fs::create_dir_all(&dir);
    let json = serde_json::json!({ "version": 1, "saved_at": now_unix(), "wallet": wallet });
    let tmp = dir.join("save.json.tmp");
    if std::fs::write(&tmp, serde_json::to_vec_pretty(&json).unwrap()).is_ok() {
        let _ = std::fs::rename(&tmp, dir.join("save.json"));
    }
}
