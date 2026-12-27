//! All juice effects from PLAN.md §6.5 (everything except the progress-fill width and the cash
//! roll-up, which belong to the UI). Every system here runs in `GameSet::Fx`.
//!
//! Ownership: FX writes `UiTransform` / `BoxShadow` on `Button` entities, `UiTransform` on
//! `TierCard` / `WindRotor`, and anything it spawns. Every FX node is absolute-positioned and
//! `Pickable::IGNORE`, so it never affects layout or intercepts clicks.
use super::ease::{self, hump, in_out_sine, in_quad, out_back, out_cubic, out_quad};
use super::tween::{Repeat, ScaleMul, Tween, TweenTarget};
use crate::economy::Game;
use crate::economy::achievements::{AWARDS, Progress};
use crate::economy::data::{TIER_COUNT, TIERS};
use crate::economy::format::fmt_money;
use crate::economy::model::Milestone;
use crate::messages::{CycleCompleted, Hired, MilestoneReached, Purchased, TierUnlocked};
use crate::ui::markers::{
    Affordable, AutoChip, BuyButton, FastCycle, FxLayer, OfflineBackdrop, OfflineModal,
    ProgressFill, ProgressTrack, TierBadge, TierCard, WindRotor,
};
use crate::ui::theme::Fonts;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;
use std::collections::{HashMap, HashSet, VecDeque};
use std::f32::consts::TAU;

// ---------------------------------------------------------------------------------------------
// Local theme colors (PLAN.md §6.1), kept local to avoid coupling with ui::theme.

const fn hex(rgb: u32) -> Color {
    Color::srgb(
        ((rgb >> 16) & 0xFF) as f32 / 255.0,
        ((rgb >> 8) & 0xFF) as f32 / 255.0,
        (rgb & 0xFF) as f32 / 255.0,
    )
}

const ENERGY: Color = hex(0x3BF08A);
const MONEY: Color = hex(0xFFC23D);
const ELECTRIC: Color = hex(0x3DA9FF);
const BG_1: Color = hex(0x0E1528);
const LINE: Color = hex(0x2A3A63);
const TEXT_HI: Color = hex(0xEAF2FF);
const TEXT_MID: Color = hex(0x9FB0D6);

fn tier_accent(tier: usize) -> Color {
    TIERS.get(tier).map_or(ELECTRIC, |t| hex(t.accent))
}

// ---------------------------------------------------------------------------------------------
// Tunables (PLAN.md §6.5).

const HOVER_SCALE: f32 = 1.03;
const PRESS_SCALE: f32 = 0.94;
const PRESS_DOWN_SECS: f32 = 0.06;
const PRESS_UP_SECS: f32 = 0.14;
const HOVER_RATE: f32 = 18.0;
const POP_SECS: f32 = 0.18;
const POP_AMOUNT: f32 = 0.06;
const GLOW_PERIOD: f32 = 1.2;
const GLOW_MIN: f32 = 0.15;
const GLOW_MAX: f32 = 0.45;
/// One label per tier at a time. Payouts in between are summed into the next one.
const FLOAT_MIN_INTERVAL: f32 = FLOAT_SECS;
const FLOAT_RISE: f32 = 40.0;
const FLOAT_SECS: f32 = 0.9;
const FLOAT_FADE_SECS: f32 = 0.4;
const BURST_COUNT: usize = 8;
const BURST_SECS: f32 = 0.45;
const SHEEN_PERIOD: f32 = 1.6;
const STRIPE_PERIOD: f32 = 0.4;
const STRIPE_STEP: f32 = 16.0;
const TOAST_IN: f32 = 0.35;
const TOAST_HOLD: f32 = 2.0;
const TOAST_HOLD_BUSY: f32 = 1.2;
const TOAST_OUT: f32 = 0.25;
const TOAST_HIDDEN_Y: f32 = -110.0;
const TOAST_QUEUE_MAX: usize = 3;
const FX_CAP: u32 = 200;
const TRACK_GLOW_ALPHA: f32 = 0.35;
const WIND_TIER: usize = 3;

// ---------------------------------------------------------------------------------------------
// Shared state.

/// Small inline xorshift RNG (no `rand` crate).
#[derive(Resource)]
pub struct FxRng(u64);

impl Default for FxRng {
    fn default() -> Self {
        Self(0x9E37_79B9_7F4A_7C15)
    }
}

impl FxRng {
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// Uniform in [0, 1).
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next_f32()
    }
}

/// Short-lived FX root; counted against the global cap (`weight` = entities in its subtree).
#[derive(Component)]
pub struct FxTransient {
    pub seq: u64,
    pub weight: u32,
}

#[derive(Resource, Default)]
pub struct FxSeq(u64);

impl FxSeq {
    fn transient(&mut self, weight: u32) -> FxTransient {
        self.0 += 1;
        FxTransient {
            seq: self.0,
            weight,
        }
    }
}

/// Per-tier floating-text rate limiting; amounts arriving too fast are summed into the next one.
#[derive(Resource, Default)]
pub struct FloatLimiter {
    last: [f32; TIER_COUNT],
    pending: [f64; TIER_COUNT],
}

#[derive(Resource, Default)]
pub struct ToastQueue {
    pending: VecDeque<Notice>,
    previous: Option<Progress>,
}

#[derive(Resource, Default)]
pub struct RotorSpin {
    angle: f32,
    speed: f32,
}

/// Base for every FX-spawned node: absolute, never picked.
fn fx_node(node: Node) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            ..node
        },
        Pickable::IGNORE,
    )
}

// ---------------------------------------------------------------------------------------------
// FxLayer root.

pub fn spawn_fx_layer(mut commands: Commands) {
    commands.spawn((
        FxLayer,
        Name::new("FxLayer"),
        fx_node(Node {
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            ..default()
        }),
        GlobalZIndex(100),
    ));
}

// ---------------------------------------------------------------------------------------------
// Button feel: hover / press scale, affordable pop and glow.

#[derive(Clone, Copy, Debug, Default)]
enum PressPhase {
    #[default]
    Idle,
    Down {
        t: f32,
        from: f32,
    },
    Up {
        t: f32,
        from: f32,
    },
}

#[derive(Component, Debug)]
pub struct ButtonFeel {
    scale: f32,
    phase: PressPhase,
    was_pressed: bool,
    glowing: bool,
    glow_t: f32,
    pop_t: f32,
}

impl Default for ButtonFeel {
    fn default() -> Self {
        Self {
            scale: 1.0,
            phase: PressPhase::Idle,
            was_pressed: false,
            glowing: false,
            glow_t: 0.0,
            pop_t: POP_SECS,
        }
    }
}

impl ButtonFeel {
    /// Advance and return the hover/press scale times the affordable pop.
    fn step(&mut self, dt: f32, hovered: bool, pressed: bool) -> f32 {
        let rest = if hovered { HOVER_SCALE } else { 1.0 };
        if pressed && !self.was_pressed {
            self.phase = PressPhase::Down {
                t: 0.0,
                from: self.scale,
            };
        } else if !pressed && self.was_pressed {
            self.phase = PressPhase::Up {
                t: 0.0,
                from: self.scale,
            };
        }
        self.was_pressed = pressed;
        self.phase = match self.phase {
            PressPhase::Down { t, from } => {
                let t = t + dt;
                let k = out_quad((t / PRESS_DOWN_SECS).min(1.0));
                self.scale = from + (PRESS_SCALE - from) * k;
                PressPhase::Down { t, from }
            }
            PressPhase::Up { t, from } => {
                let t = t + dt;
                let k = (t / PRESS_UP_SECS).min(1.0);
                self.scale = from + (rest - from) * out_back(k);
                if k >= 1.0 {
                    PressPhase::Idle
                } else {
                    PressPhase::Up { t, from }
                }
            }
            PressPhase::Idle => {
                self.scale += (rest - self.scale) * (1.0 - (-HOVER_RATE * dt).exp());
                PressPhase::Idle
            }
        };
        let pop = if self.pop_t < POP_SECS {
            self.pop_t += dt;
            1.0 + POP_AMOUNT * hump((self.pop_t / POP_SECS).min(1.0))
        } else {
            1.0
        };
        self.scale * pop
    }
}

fn glow_shadow(alpha: f32) -> BoxShadow {
    BoxShadow::new(ENERGY.with_alpha(alpha), px(0), px(0), px(0), px(8))
}

/// Registers new buttons (adds `ButtonFeel`, `ScaleMul`, and a `BoxShadow` if missing).
type NewButtons<'w, 's> =
    Query<'w, 's, (Entity, Has<BoxShadow>), (With<Button>, Without<ButtonFeel>)>;

pub fn register_buttons(mut commands: Commands, q: NewButtons) {
    for (e, has_shadow) in &q {
        let mut ec = commands.entity(e);
        ec.try_insert((ButtonFeel::default(), ScaleMul::default()));
        if !has_shadow {
            ec.try_insert(BoxShadow::default());
        }
    }
}

type FeelItem<'a> = (
    &'a mut ButtonFeel,
    Option<&'a ScaleMul>,
    Option<&'a Hovered>,
    Has<Pressed>,
    Has<Affordable>,
    &'a mut UiTransform,
    Option<&'a mut BoxShadow>,
);

/// Hover scale applies to mouse pointers only (touch has no hover). `Hovered` is derived from
/// `PointerId::Mouse` alone; additionally ignore it while a finger is down, so a mouse position
/// left over from before a touch cannot scale buttons.
pub fn button_feel(
    time: Res<Time>,
    touches: Option<Res<Touches>>,
    mut q: Query<FeelItem, With<Button>>,
) {
    let dt = time.delta_secs();
    let mouse_hover = touches.is_none_or(|t| t.iter().next().is_none());
    for (mut feel, mul, hovered, pressed, affordable, mut tf, shadow) in &mut q {
        // Affordable glow + pop.
        if affordable && !feel.glowing {
            feel.glowing = true;
            feel.glow_t = 0.0;
            feel.pop_t = 0.0;
        } else if !affordable && feel.glowing {
            feel.glowing = false;
            if let Some(mut sh) = shadow {
                *sh = BoxShadow::default();
            }
        } else if affordable && let Some(mut sh) = shadow {
            feel.glow_t = (feel.glow_t + dt) % (GLOW_PERIOD * 2.0);
            let raw = feel.glow_t / GLOW_PERIOD;
            let phase = if raw < 1.0 { raw } else { 2.0 - raw };
            let a = GLOW_MIN + (GLOW_MAX - GLOW_MIN) * in_out_sine(phase);
            *sh = glow_shadow(a);
        }

        let hot = mouse_hover && hovered.is_some_and(|h| h.get());
        let s = feel.step(dt, hot, pressed) * mul.map_or(1.0, |m| m.0);
        let s = Vec2::splat(s);
        if tf.scale.distance_squared(s) > 1e-10 {
            tf.scale = s;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Progress track decorations: sheen (normal) and stripes (FastCycle).

#[derive(Component)]
pub struct FxSheen {
    track: Entity,
}

#[derive(Component)]
pub struct FxStripes {
    track: Entity,
}

#[derive(Component)]
pub struct FxTrackGlow;

fn spawn_sheen(commands: &mut Commands, track: Entity) {
    // A clip box that mirrors the fill width (so the sheen only crosses the filled part), a
    // full-size mover translated in percent of that width, and the rotated band. The band sits
    // just off the left edge so it enters, sweeps, then idles off-screen for the rest of the period.
    commands.spawn((
        FxSheen { track },
        ChildOf(track),
        fx_node(Node {
            left: px(0),
            top: px(0),
            width: percent(0),
            height: percent(100),
            overflow: Overflow::clip(),
            ..default()
        }),
        Visibility::Hidden,
        children![(
            fx_node(Node {
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                ..default()
            }),
            UiTransform::IDENTITY,
            Tween::new(
                TweenTarget::TranslateXPercent,
                0.0,
                170.0,
                SHEEN_PERIOD,
                ease::linear,
            )
            .repeat(Repeat::Loop),
            children![(
                fx_node(Node {
                    left: px(-40),
                    top: percent(-60),
                    width: px(24),
                    height: percent(220),
                    ..default()
                }),
                BackgroundColor(Color::WHITE.with_alpha(0.25)),
                UiTransform::from_rotation(Rot2::degrees(20.0)),
            )],
        )],
    ));
}

fn spawn_stripes(commands: &mut Commands, track: Entity, width: f32) {
    let count = (((width + 2.0 * STRIPE_STEP) / STRIPE_STEP).ceil() as usize).clamp(10, 48);
    let carrier = commands
        .spawn((
            FxStripes { track },
            ChildOf(track),
            fx_node(Node {
                left: px(0),
                top: px(0),
                right: px(-2.0 * STRIPE_STEP),
                height: percent(100),
                ..default()
            }),
            UiTransform::IDENTITY,
            Tween::new(
                TweenTarget::TranslateX,
                0.0,
                -STRIPE_STEP,
                STRIPE_PERIOD,
                ease::linear,
            )
            .repeat(Repeat::Loop),
        ))
        .id();
    for i in 0..count {
        commands.spawn((
            ChildOf(carrier),
            fx_node(Node {
                left: px(i as f32 * STRIPE_STEP - 8.0),
                top: percent(-60),
                width: px(6),
                height: percent(220),
                ..default()
            }),
            BackgroundColor(Color::WHITE.with_alpha(0.22)),
            UiTransform::from_rotation(Rot2::degrees(25.0)),
        ));
    }
}

type TrackItem<'a> = (
    Entity,
    &'a ProgressTrack,
    Has<FastCycle>,
    &'a ComputedNode,
    Option<&'a BoxShadow>,
    Has<FxTrackGlow>,
);

/// Keeps one sheen per track, stripes while `FastCycle`, and the permanent operator glow.
pub fn track_decor(
    mut commands: Commands,
    game: Option<Res<Game>>,
    tracks: Query<TrackItem>,
    mut sheens: Query<(&FxSheen, &mut Visibility, &mut Node)>,
    fills: Query<(&ProgressFill, &Node), Without<FxSheen>>,
    stripes: Query<(Entity, &FxStripes)>,
) {
    let has_sheen: HashSet<Entity> = sheens.iter().map(|(s, ..)| s.track).collect();
    let mut fill_w = [Val::ZERO; TIER_COUNT];
    for (f, n) in &fills {
        if let Some(w) = fill_w.get_mut(f.0) {
            *w = n.width;
        }
    }
    let mut striped: HashSet<Entity> = HashSet::new();
    for (e, s) in &stripes {
        match tracks.get(s.track) {
            Ok((_, _, true, ..)) => {
                striped.insert(s.track);
            }
            _ => commands.entity(e).try_despawn(),
        }
    }

    let mut sheen_on: HashMap<Entity, Val> = HashMap::new();
    for (e, track, fast, computed, shadow, has_glow) in &tracks {
        if !has_sheen.contains(&e) {
            spawn_sheen(&mut commands, e);
        }
        if fast && !striped.contains(&e) {
            let w = computed.size().x * computed.inverse_scale_factor();
            spawn_stripes(&mut commands, e, if w > 1.0 { w } else { 320.0 });
        }
        let ts = game.as_ref().and_then(|g| g.0.tiers.get(track.0));
        let active = ts.is_some_and(|t| t.owned > 0 && (t.running || t.automated));
        if active && !fast {
            sheen_on.insert(e, fill_w.get(track.0).copied().unwrap_or(Val::ZERO));
        }
        // Operator glow: only on tracks whose shadow FX owns (or that have none).
        let automated = ts.is_some_and(|t| t.automated && t.owned > 0);
        let shadow_free = shadow.is_none_or(|s| s.0.is_empty());
        if automated && !has_glow && shadow_free {
            commands.entity(e).try_insert((
                BoxShadow::new(
                    ENERGY.with_alpha(TRACK_GLOW_ALPHA),
                    px(0),
                    px(0),
                    px(1),
                    px(10),
                ),
                FxTrackGlow,
            ));
        } else if !automated && has_glow {
            commands
                .entity(e)
                .try_insert(BoxShadow::default())
                .try_remove::<FxTrackGlow>();
        }
    }
    for (s, mut vis, mut node) in &mut sheens {
        let width = sheen_on.get(&s.track).copied();
        vis.set_if_neq(if width.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(w) = width
            && node.width != w
        {
            node.width = w;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Floating "+$X".

fn tier_cards(q: &Query<(Entity, &TierCard)>) -> [Option<Entity>; TIER_COUNT] {
    let mut out = [None; TIER_COUNT];
    for (e, c) in q {
        if let Some(slot) = out.get_mut(c.0) {
            *slot = Some(e);
        }
    }
    out
}

/// Rises over the tier badge, the one part of a card without text.
/// A label child of a card: a carrier that translates, with a text child that fades.
fn spawn_float_text(
    commands: &mut Commands,
    seq: &mut FxSeq,
    rng: &mut FxRng,
    card: Entity,
    text: String,
    color: Color,
    size: f32,
) {
    commands.spawn((
        seq.transient(2),
        ChildOf(card),
        fx_node(Node {
            left: px(rng.range(4.0, 8.0)),
            top: px(46),
            ..default()
        }),
        ZIndex(20),
        UiTransform::IDENTITY,
        Tween::new(
            TweenTarget::TranslateY,
            0.0,
            -FLOAT_RISE,
            FLOAT_SECS,
            out_cubic,
        )
        .despawn(),
        children![(
            Text::new(text),
            TextFont::from_font_size(size),
            TextColor(color),
            TextShadow {
                offset: Vec2::new(0.0, 1.5),
                color: Color::BLACK.with_alpha(0.7),
            },
            Pickable::IGNORE,
            Tween::new(TweenTarget::Alpha, 1.0, 0.0, FLOAT_FADE_SECS, ease::linear)
                .delay(FLOAT_SECS - FLOAT_FADE_SECS),
        )],
    ));
}

pub fn floating_income(
    mut commands: Commands,
    time: Res<Time>,
    mut reader: MessageReader<CycleCompleted>,
    mut limiter: ResMut<FloatLimiter>,
    mut seq: ResMut<FxSeq>,
    mut rng: ResMut<FxRng>,
    cards: Query<(Entity, &TierCard)>,
) {
    let now = time.elapsed_secs();
    for m in reader.read() {
        if m.tier < TIER_COUNT && m.amount.is_finite() && m.amount > 0.0 {
            limiter.pending[m.tier] += m.amount;
        }
    }
    // Amounts held back by the rate limit are flushed as soon as the tier may show again.
    let due: Vec<usize> = (0..TIER_COUNT)
        .filter(|&t| limiter.pending[t] > 0.0 && now - limiter.last[t] >= FLOAT_MIN_INTERVAL)
        .collect();
    if due.is_empty() {
        return;
    }
    let cards = tier_cards(&cards);
    for tier in due {
        let amount = std::mem::take(&mut limiter.pending[tier]);
        limiter.last[tier] = now;
        if let Some(card) = cards[tier] {
            let text = format!("+{}", fmt_money(amount));
            spawn_float_text(&mut commands, &mut seq, &mut rng, card, text, TEXT_HI, 14.0);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Purchase burst.

#[derive(Component)]
pub struct FxParticle {
    dir: Vec2,
    dist: f32,
    t: f32,
    dur: f32,
}

pub fn purchase_burst(
    mut commands: Commands,
    mut reader: MessageReader<Purchased>,
    mut seq: ResMut<FxSeq>,
    mut rng: ResMut<FxRng>,
    buttons: Query<(Entity, &BuyButton)>,
) {
    for m in reader.read() {
        let Some((btn, _)) = buttons.iter().find(|(_, b)| b.0 == m.tier) else {
            continue;
        };
        let color = tier_accent(m.tier);
        let offset = rng.range(0.0, TAU);
        for i in 0..BURST_COUNT {
            let angle = offset + i as f32 * TAU / BURST_COUNT as f32 + rng.range(-0.25, 0.25);
            commands.spawn((
                seq.transient(1),
                ChildOf(btn),
                fx_node(Node {
                    left: percent(50),
                    top: percent(50),
                    width: px(6),
                    height: px(6),
                    margin: UiRect::new(px(-3), px(0), px(-3), px(0)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                }),
                ZIndex(20),
                BackgroundColor(color),
                UiTransform::IDENTITY,
                FxParticle {
                    dir: Vec2::from_angle(angle),
                    dist: rng.range(40.0, 70.0),
                    t: 0.0,
                    dur: BURST_SECS,
                },
            ));
        }
    }
}

pub fn drive_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(
        Entity,
        &mut FxParticle,
        &mut UiTransform,
        &mut BackgroundColor,
    )>,
) {
    let dt = time.delta_secs();
    for (e, mut p, mut tf, mut bg) in &mut q {
        p.t += dt;
        let k = (p.t / p.dur).min(1.0);
        let d = out_cubic(k) * p.dist;
        tf.translation = Val2::px(p.dir.x * d, p.dir.y * d);
        tf.scale = Vec2::splat(1.0 + (0.2 - 1.0) * k);
        bg.0.set_alpha(1.0 - in_quad(k));
        if k >= 1.0 {
            commands.entity(e).try_despawn();
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Milestone toasts.

pub fn milestone_text(m: Milestone) -> String {
    let name = |t: usize| TIERS.get(t).map_or("?", |d| d.name).to_uppercase();
    match m {
        Milestone::Speed { tier, at } => format!("{} ×{at}: SPEED ×2", name(tier)),
        Milestone::Revenue { tier, at } => format!("{} ×{at}: PROFIT ×2", name(tier)),
        Milestone::Global { at } => format!("GRID MILESTONE: ALL TIERS ×{at}: PROFIT ×2"),
    }
}

fn milestone_color(m: Milestone) -> Color {
    match m {
        Milestone::Speed { tier, .. } | Milestone::Revenue { tier, .. } => tier_accent(tier),
        Milestone::Global { .. } => ELECTRIC,
    }
}

#[derive(Component)]
pub struct FxToast {
    t: f32,
}

enum Notice {
    Milestone(Milestone),
    Award(&'static str),
}

impl ToastQueue {
    fn track_awards(&mut self, current: Progress) {
        // On load, show existing awards in Stats without replaying the toasts.
        if let Some(previous) = self.previous.replace(current) {
            for award in AWARDS {
                if current.earned(award) && !previous.earned(award) {
                    self.pending.push_back(Notice::Award(award.name));
                }
            }
        }
    }
}

pub fn queue_toasts(
    mut reader: MessageReader<MilestoneReached>,
    mut queue: ResMut<ToastQueue>,
    game: Option<Res<Game>>,
) {
    for m in reader.read() {
        queue.pending.push_back(Notice::Milestone(m.0));
    }
    if let Some(game) = game {
        queue.track_awards(Progress::from_game(&game.0));
    }
    while queue.pending.len() > TOAST_QUEUE_MAX {
        queue.pending.pop_front();
    }
}

pub fn drive_toasts(
    mut commands: Commands,
    time: Res<Time>,
    mut queue: ResMut<ToastQueue>,
    layer: Query<Entity, With<FxLayer>>,
    fonts: Option<Res<Fonts>>,
    mut toasts: Query<(Entity, &mut FxToast, &mut UiTransform)>,
) {
    let dt = time.delta_secs();
    let hold = if queue.pending.is_empty() {
        TOAST_HOLD
    } else {
        TOAST_HOLD_BUSY
    };
    let mut alive = false;
    for (e, mut toast, mut tf) in &mut toasts {
        toast.t += dt;
        let t = toast.t;
        let y = if t < TOAST_IN {
            TOAST_HIDDEN_Y * (1.0 - out_back(t / TOAST_IN))
        } else if t < TOAST_IN + hold {
            0.0
        } else {
            let k = ((t - TOAST_IN - hold) / TOAST_OUT).min(1.0);
            if k >= 1.0 {
                commands.entity(e).try_despawn();
                continue;
            }
            TOAST_HIDDEN_Y * in_quad(k)
        };
        tf.translation = Val2::px(0.0, y);
        alive = true;
    }
    if alive {
        return;
    }
    let Some(layer) = layer.iter().next() else {
        return;
    };
    let Some(m) = queue.pending.pop_front() else {
        return;
    };
    let (caption, title, accent) = match m {
        Notice::Milestone(m) => ("MILESTONE", milestone_text(m), milestone_color(m)),
        Notice::Award(name) => (
            "ACHIEVEMENT  /  STATS",
            format!("{name}  +1% ALL PROFITS"),
            MONEY,
        ),
    };
    // Rajdhani (UI theme) has the × glyph; Bevy's default font does not.
    let (caption_font, title_font, text) = match fonts.as_deref() {
        Some(f) if f.bold != Handle::default() => (f.semi(11.0), f.bold(16.0), title),
        _ => (
            TextFont::from_font_size(11.0),
            TextFont::from_font_size(15.0),
            title.replace('×', "x"),
        ),
    };
    commands.spawn((
        FxToast { t: 0.0 },
        ChildOf(layer),
        fx_node(Node {
            top: px(76),
            left: percent(50),
            width: px(360),
            height: px(56),
            margin: UiRect::left(px(-180)),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(12),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(12)),
            overflow: Overflow::clip(),
            ..default()
        }),
        BackgroundColor(BG_1.with_alpha(0.97)),
        BorderColor::all(LINE),
        BoxShadow::new(Color::BLACK.with_alpha(0.6), px(0), px(8), px(0), px(24)),
        UiTransform::from_translation(Val2::px(0.0, TOAST_HIDDEN_Y)),
        children![
            (
                Node {
                    width: px(6),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(accent),
                Pickable::IGNORE,
            ),
            (
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    ..default()
                },
                Pickable::IGNORE,
                children![
                    (
                        Text::new(caption),
                        caption_font,
                        TextColor(TEXT_MID),
                        Pickable::IGNORE,
                    ),
                    (
                        Text::new(text),
                        title_font,
                        TextColor(TEXT_HI),
                        Pickable::IGNORE,
                    ),
                ],
            ),
        ],
    ));
}

// ---------------------------------------------------------------------------------------------
// Unlock reveal and operator hired.

pub fn unlock_reveal(
    mut commands: Commands,
    mut reader: MessageReader<TierUnlocked>,
    mut seq: ResMut<FxSeq>,
    cards: Query<(Entity, &TierCard)>,
    badges: Query<(Entity, &TierBadge)>,
) {
    for m in reader.read() {
        if let Some((card, _)) = cards.iter().find(|(_, c)| c.0 == m.tier) {
            commands.entity(card).try_insert(Tween::new(
                TweenTarget::Scale,
                0.96,
                1.0,
                0.4,
                out_back,
            ));
            commands.spawn((
                seq.transient(1),
                ChildOf(card),
                fx_node(Node {
                    left: px(0),
                    top: px(0),
                    width: percent(100),
                    height: percent(100),
                    border_radius: BorderRadius::all(px(12)),
                    ..default()
                }),
                ZIndex(30),
                BackgroundColor(Color::WHITE),
                Tween::new(TweenTarget::Alpha, 0.0, 0.8, 0.3, hump).despawn(),
            ));
        }
        if let Some((badge, _)) = badges.iter().find(|(_, b)| b.0 == m.tier) {
            commands.entity(badge).try_insert(Tween::new(
                TweenTarget::Rotation,
                -8.0,
                0.0,
                0.4,
                out_back,
            ));
        }
    }
}

pub fn hired_pop(
    mut commands: Commands,
    mut reader: MessageReader<Hired>,
    mut seq: ResMut<FxSeq>,
    mut rng: ResMut<FxRng>,
    cards: Query<(Entity, &TierCard)>,
    badges: Query<(Entity, &TierBadge)>,
    chips: Query<(Entity, &AutoChip)>,
) {
    let mut any = false;
    let mut hired = [false; TIER_COUNT];
    for m in reader.read() {
        if let Some(h) = hired.get_mut(m.tier) {
            *h = true;
            any = true;
        }
    }
    if !any {
        return;
    }
    let card_of = tier_cards(&cards);
    for tier in (0..TIER_COUNT).filter(|t| hired[*t]) {
        // The AUTO chip pops 0 -> 1; without a chip, the badge pops instead.
        let chip = chips
            .iter()
            .find(|(_, c)| c.0 == tier)
            .map(|(e, _)| (e, 0.0));
        let badge = || {
            badges
                .iter()
                .find(|(_, b)| b.0 == tier)
                .map(|(e, _)| (e, 0.6))
        };
        if let Some((e, from)) = chip.or_else(badge) {
            commands
                .entity(e)
                .try_insert(Tween::new(TweenTarget::Scale, from, 1.0, 0.3, out_back));
        }
        if let Some(card) = card_of[tier] {
            spawn_float_text(
                &mut commands,
                &mut seq,
                &mut rng,
                card,
                "AUTOMATED".to_string(),
                ENERGY,
                15.0,
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Offline modal entrance.

pub fn offline_modal_in(
    mut commands: Commands,
    backdrops: Query<Entity, Added<OfflineBackdrop>>,
    modals: Query<Entity, Added<OfflineModal>>,
) {
    for e in &backdrops {
        commands
            .entity(e)
            .try_insert(Tween::new(TweenTarget::Alpha, 0.0, 1.0, 0.2, ease::linear));
    }
    for e in &modals {
        commands
            .entity(e)
            .try_insert(Tween::new(TweenTarget::Scale, 0.9, 1.0, 0.3, out_back));
    }
}

// ---------------------------------------------------------------------------------------------
// Wind rotor.

pub fn spin_rotor(
    time: Res<Time>,
    game: Option<Res<Game>>,
    mut spin: ResMut<RotorSpin>,
    mut q: Query<&mut UiTransform, With<WindRotor>>,
) {
    let dt = time.delta_secs();
    let ts = game.as_ref().and_then(|g| g.0.tiers.get(WIND_TIER));
    let target = match ts {
        Some(t) if t.owned > 0 && (t.running || t.automated) => TAU / 1.2,
        Some(t) if t.owned > 0 => TAU / 6.0,
        _ => 0.0,
    };
    spin.speed += (target - spin.speed) * (1.0 - (-3.0 * dt).exp());
    if spin.speed.abs() < 1e-3 && target == 0.0 {
        return;
    }
    spin.angle = (spin.angle + spin.speed * dt) % TAU;
    let rot = Rot2::radians(spin.angle);
    for mut tf in &mut q {
        tf.rotation = rot;
    }
}

// ---------------------------------------------------------------------------------------------
// Global cap.

pub fn enforce_cap(mut commands: Commands, q: Query<(Entity, &FxTransient)>) {
    let total: u32 = q.iter().map(|(_, t)| t.weight).sum();
    if total <= FX_CAP {
        return;
    }
    let mut all: Vec<(u64, u32, Entity)> = q.iter().map(|(e, t)| (t.seq, t.weight, e)).collect();
    all.sort_unstable_by_key(|(s, ..)| *s);
    let mut excess = total - FX_CAP;
    for (_, w, e) in all {
        if excess == 0 {
            break;
        }
        commands.entity(e).try_despawn();
        excess = excess.saturating_sub(w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn awards_only_announce_new_unlocks_once() {
        let mut queue = ToastQueue::default();
        let mut game = Game::default();
        game.0.tiers[0].owned = 25;
        queue.track_awards(Progress::from_game(&game.0));
        assert!(queue.pending.is_empty());
        game.0.tiers[0].owned = 250;
        queue.track_awards(Progress::from_game(&game.0));
        queue.track_awards(Progress::from_game(&game.0));
        assert!(matches!(
            queue.pending.pop_front(),
            Some(Notice::Award("City lights"))
        ));
        assert!(queue.pending.is_empty());
    }

    #[test]
    fn toast_text_matches_spec() {
        assert_eq!(
            milestone_text(Milestone::Speed { tier: 0, at: 100 }),
            "ROOFTOP SOLAR ×100: SPEED ×2"
        );
        assert_eq!(
            milestone_text(Milestone::Global { at: 25 }),
            "GRID MILESTONE: ALL TIERS ×25: PROFIT ×2"
        );
    }

    #[test]
    fn rng_in_range() {
        let mut r = FxRng::default();
        for _ in 0..1000 {
            let v = r.next_f32();
            assert!((0.0..1.0).contains(&v));
        }
    }

    #[test]
    fn feel_press_and_release() {
        let mut f = ButtonFeel::default();
        for _ in 0..10 {
            f.step(0.016, false, true);
        }
        assert!((f.scale - PRESS_SCALE).abs() < 1e-3);
        for _ in 0..30 {
            f.step(0.016, false, false);
        }
        assert!((f.scale - 1.0).abs() < 1e-3);
    }
}
