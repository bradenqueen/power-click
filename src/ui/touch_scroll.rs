//! Drag-to-scroll with momentum for every `ScrollArea` (MOBILE_PLAN.md §7.2, risk R2).
//!
//! Bevy's `ScrollArea` only reacts to the mouse wheel / trackpad, so this adds pointer-drag
//! scrolling (touch and mouse).
//!
//! ## Tap vs. drag
//! `bevy_ui_widgets::Button` activates on `PointerClick` only while it still has the `Pressed`
//! component. Picking emits `PointerClick` on release even if the pointer travelled, so a drag
//! that starts on a button would buy something. The rule here: once the total drag distance
//! exceeds [`DRAG_THRESHOLD`] (8 px) inside a `ScrollArea`, the gesture is a scroll, the pressed
//! button loses `Pressed` (so no `Activate`), and [`ScrollGesture::suppress_click`] is raised for
//! raw `PointerClick` observers (the progress bars). The next press clears it.
//!
//! The decision logic lives in the pure [`ScrollDrag`] state machine (unit tested below).
use bevy::picking::events::{PointerDrag, PointerDragEnd, PointerPress};
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, OverflowAxis, Pressed};
use bevy::ui_widgets::{Button, ScrollArea};

/// A press that moves further than this (logical px) is a scroll, not a tap.
pub const DRAG_THRESHOLD: f32 = 8.0;
/// Momentum decay rate: `v *= exp(-DECAY * dt)`.
pub const MOMENTUM_DECAY: f32 = 4.0;
/// Release speed (px/s) below which no momentum starts.
const MIN_FLING_SPEED: f32 = 40.0;
/// Coasting stops below this speed (px/s).
const STOP_SPEED: f32 = 8.0;

/// True once a drag has travelled far enough to be a scroll rather than a tap.
pub fn exceeds_threshold(total: Vec2) -> bool {
    total.length() > DRAG_THRESHOLD
}

/// Exponential momentum decay.
pub fn decay(v: Vec2, dt: f32) -> Vec2 {
    v * (-MOMENTUM_DECAY * dt).exp()
}

/// Apply `delta` (content moves with the finger, so the scroll offset moves against it) and
/// clamp to `0..=max`. Returns the new offset and a per-axis flag for "hit an edge".
pub fn scroll_by(pos: Vec2, delta: Vec2, max: Vec2, axes: BVec2) -> (Vec2, BVec2) {
    let mut out = pos;
    let mut edge = BVec2::FALSE;
    if axes.x {
        let want = pos.x - delta.x;
        out.x = want.clamp(0.0, max.x.max(0.0));
        edge.x = out.x != want;
    }
    if axes.y {
        let want = pos.y - delta.y;
        out.y = want.clamp(0.0, max.y.max(0.0));
        edge.y = out.y != want;
    }
    (out, edge)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Phase {
    #[default]
    Idle,
    /// Pointer is down, still within the tap slop.
    Pressed,
    /// Past the threshold: a scroll gesture.
    Scrolling,
    /// Finger lifted, momentum running.
    Coasting,
}

/// Per-`ScrollArea` gesture state machine.
#[derive(Component, Default, Debug)]
pub struct ScrollDrag {
    pub phase: Phase,
    /// px/s, same sign convention as the finger movement.
    pub velocity: Vec2,
    accum: Vec2,
}

impl ScrollDrag {
    /// Feed one `PointerDrag` (`total` = distance since press, `delta` = movement since the
    /// last event). Returns the finger delta to scroll by this event (zero while still a tap).
    pub fn drag(&mut self, total: Vec2, delta: Vec2) -> Vec2 {
        match self.phase {
            Phase::Scrolling => {
                self.accum += delta;
                delta
            }
            _ => {
                if exceeds_threshold(total) {
                    self.phase = Phase::Scrolling;
                    self.velocity = Vec2::ZERO;
                    self.accum = delta;
                    delta
                } else {
                    self.phase = Phase::Pressed;
                    Vec2::ZERO
                }
            }
        }
    }

    /// True while this gesture must not activate whatever is under the finger.
    pub fn is_scroll(&self) -> bool {
        self.phase == Phase::Scrolling
    }

    /// Pointer released.
    pub fn end(&mut self) {
        self.phase = match self.phase {
            Phase::Scrolling if self.velocity.length() >= MIN_FLING_SPEED => Phase::Coasting,
            _ => Phase::Idle,
        };
        if self.phase == Phase::Idle {
            self.velocity = Vec2::ZERO;
        }
        self.accum = Vec2::ZERO;
    }

    /// Advance one frame. While scrolling it refines the velocity estimate; while coasting it
    /// returns the finger-equivalent delta to apply this frame.
    pub fn tick(&mut self, dt: f32) -> Vec2 {
        if dt <= 0.0 {
            return Vec2::ZERO;
        }
        match self.phase {
            Phase::Scrolling => {
                let inst = self.accum / dt;
                self.velocity = self.velocity * 0.4 + inst * 0.6;
                self.accum = Vec2::ZERO;
                Vec2::ZERO
            }
            Phase::Coasting => {
                let step = self.velocity * dt;
                self.velocity = decay(self.velocity, dt);
                if self.velocity.length() < STOP_SPEED {
                    self.velocity = Vec2::ZERO;
                    self.phase = Phase::Idle;
                }
                step
            }
            _ => Vec2::ZERO,
        }
    }

    /// Back to idle with no velocity (a new press, or a cancelled touch).
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Stop momentum on an axis (hit an edge).
    pub fn stop_axes(&mut self, edge: BVec2) {
        if edge.x {
            self.velocity.x = 0.0;
        }
        if edge.y {
            self.velocity.y = 0.0;
        }
    }
}

/// Global gesture flag read by raw `PointerClick` observers (progress bars).
#[derive(Resource, Default, Debug)]
pub struct ScrollGesture {
    /// The current press turned into a scroll; ignore its click.
    pub suppress_click: bool,
}

fn has_scroll_ancestor(
    e: Entity,
    parents: &Query<&ChildOf>,
    areas: &Query<(), With<ScrollArea>>,
) -> bool {
    areas.contains(e) || parents.iter_ancestors(e).any(|a| areas.contains(a))
}

/// Each new press starts a fresh gesture: it stops any coasting momentum and clears a phase
/// left stuck by a cancelled touch (`PointerCancel` sends no `PointerDragEnd`).
fn on_press(
    _: On<PointerPress>,
    mut gesture: ResMut<ScrollGesture>,
    mut drags: Query<&mut ScrollDrag>,
) {
    gesture.suppress_click = false;
    for mut d in &mut drags {
        d.reset();
    }
}

/// Drag past the threshold inside a scroll area: cancel the press so no `Activate` fires.
fn cancel_press_on_scroll(
    drag: On<PointerDrag>,
    mut commands: Commands,
    pressed: Query<(), (With<Button>, With<Pressed>)>,
    parents: Query<&ChildOf>,
    areas: Query<(), With<ScrollArea>>,
    mut gesture: ResMut<ScrollGesture>,
) {
    if drag.button != PointerButton::Primary || !exceeds_threshold(drag.distance) {
        return;
    }
    let e = drag.entity;
    if !has_scroll_ancestor(e, &parents, &areas) {
        return;
    }
    gesture.suppress_click = true;
    if pressed.contains(e) {
        commands.entity(e).remove::<Pressed>();
    }
}

fn init_scroll_drag(
    mut commands: Commands,
    q: Query<Entity, (Added<ScrollArea>, Without<ScrollDrag>)>,
) {
    for e in &q {
        commands.entity(e).try_insert(ScrollDrag::default());
    }
}

type AreaItem<'a> = (
    &'a Node,
    &'a ComputedNode,
    &'a mut ScrollPosition,
    &'a mut ScrollDrag,
);

fn axes_of(node: &Node) -> BVec2 {
    BVec2::new(
        node.overflow.x == OverflowAxis::Scroll,
        node.overflow.y == OverflowAxis::Scroll,
    )
}

fn max_range(c: &ComputedNode) -> Vec2 {
    let visible = c.size() * c.inverse_scale_factor;
    let content = c.content_size() * c.inverse_scale_factor;
    (content - visible).max(Vec2::ZERO)
}

/// Pointer drag messages -> scrolling; release -> momentum.
#[allow(clippy::too_many_arguments)]
fn drive_scroll(
    mut drags: MessageReader<PointerDrag>,
    mut ends: MessageReader<PointerDragEnd>,
    parents: Query<&ChildOf>,
    mut areas: Query<AreaItem, With<ScrollArea>>,
    ui_scale: Option<Res<UiScale>>,
    time: Res<Time<Real>>,
) {
    let inv_scale = 1.0 / ui_scale.map_or(1.0, |s| s.0).max(0.01);
    let find_area = |start: Entity, areas: &Query<AreaItem, With<ScrollArea>>| {
        if areas.contains(start) {
            return Some(start);
        }
        parents.iter_ancestors(start).find(|a| areas.contains(*a))
    };
    for d in drags.read() {
        if d.button != PointerButton::Primary {
            continue;
        }
        let Some(area) = find_area(d.entity, &areas) else {
            continue;
        };
        let Ok((node, computed, mut pos, mut state)) = areas.get_mut(area) else {
            continue;
        };
        let finger = state.drag(d.distance, d.delta) * inv_scale;
        if finger != Vec2::ZERO {
            let (np, edge) = scroll_by(pos.0, finger, max_range(computed), axes_of(node));
            if np != pos.0 {
                pos.0 = np;
            }
            state.stop_axes(edge);
        }
    }
    for e in ends.read() {
        if let Some(area) = find_area(e.entity, &areas)
            && let Ok((_, _, _, mut state)) = areas.get_mut(area)
        {
            state.end();
        }
    }
    let dt = time.delta_secs();
    for (node, computed, mut pos, mut state) in &mut areas {
        let step = state.tick(dt) * inv_scale;
        if step != Vec2::ZERO {
            let (np, edge) = scroll_by(pos.0, step, max_range(computed), axes_of(node));
            if np != pos.0 {
                pos.0 = np;
            }
            state.stop_axes(edge);
        }
    }
}

pub struct TouchScrollPlugin;

impl Plugin for TouchScrollPlugin {
    fn build(&self, app: &mut App) {
        // Registered by the picking plugin in the real app; harmless if already present.
        app.add_message::<PointerDrag>()
            .add_message::<PointerDragEnd>()
            .init_resource::<ScrollGesture>()
            .add_observer(on_press)
            .add_observer(cancel_press_on_scroll)
            .add_systems(Update, (init_scroll_drag, drive_scroll).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::camera::NormalizedRenderTarget;
    use bevy::picking::backend::HitData;
    use bevy::picking::events::{Pointer, PointerClick, PointerRelease};
    use bevy::picking::pointer::{Location, PointerId};
    use bevy::ui_widgets::{Activate, ButtonPlugin};

    #[test]
    fn small_move_stays_a_tap() {
        let mut s = ScrollDrag::default();
        assert_eq!(s.drag(Vec2::new(3.0, 4.0), Vec2::new(3.0, 4.0)), Vec2::ZERO);
        assert!(!s.is_scroll());
        // exactly 8 px is still a tap; the threshold is strict.
        assert_eq!(
            s.drag(Vec2::new(0.0, 8.0), Vec2::new(-3.0, 4.0)),
            Vec2::ZERO
        );
        assert!(!s.is_scroll());
        s.end();
        assert_eq!(s.phase, Phase::Idle);
    }

    #[test]
    fn crossing_threshold_becomes_scroll() {
        let mut s = ScrollDrag::default();
        s.drag(Vec2::new(0.0, 5.0), Vec2::new(0.0, 5.0));
        let d = s.drag(Vec2::new(0.0, 9.5), Vec2::new(0.0, 4.5));
        assert_eq!(d, Vec2::new(0.0, 4.5));
        assert!(s.is_scroll());
        // After that every move scrolls, even back inside the slop.
        assert_eq!(
            s.drag(Vec2::new(0.0, 1.0), Vec2::new(0.0, -8.5)),
            Vec2::new(0.0, -8.5)
        );
    }

    #[test]
    fn fling_coasts_and_decays() {
        let mut s = ScrollDrag::default();
        s.drag(Vec2::new(0.0, 20.0), Vec2::new(0.0, 20.0));
        // 600 px/s of finger movement for a few frames.
        for _ in 0..6 {
            s.drag(Vec2::new(0.0, 30.0), Vec2::new(0.0, 10.0));
            s.tick(1.0 / 60.0);
        }
        assert!(s.velocity.y > 300.0, "v = {}", s.velocity.y);
        s.end();
        assert_eq!(s.phase, Phase::Coasting);
        let v0 = s.velocity.y;
        let step = s.tick(0.25);
        assert!(step.y > 0.0);
        let want = v0 * (-MOMENTUM_DECAY * 0.25f32).exp();
        assert!((s.velocity.y - want).abs() < 1e-3);
        for _ in 0..400 {
            s.tick(1.0 / 60.0);
        }
        assert_eq!(s.phase, Phase::Idle);
        assert_eq!(s.velocity, Vec2::ZERO);
    }

    #[test]
    fn held_still_before_release_has_no_momentum() {
        let mut s = ScrollDrag::default();
        s.drag(Vec2::new(0.0, 30.0), Vec2::new(0.0, 30.0));
        for _ in 0..20 {
            s.tick(1.0 / 60.0);
        }
        s.end();
        assert_eq!(s.phase, Phase::Idle);
    }

    #[test]
    fn scroll_clamps_to_content() {
        let max = Vec2::new(0.0, 500.0);
        let axes = BVec2::new(false, true);
        let (p, e) = scroll_by(Vec2::new(0.0, 100.0), Vec2::new(0.0, -50.0), max, axes);
        assert_eq!(p.y, 150.0);
        assert!(!e.y);
        let (p, e) = scroll_by(Vec2::new(0.0, 490.0), Vec2::new(0.0, -50.0), max, axes);
        assert_eq!(p.y, 500.0);
        assert!(e.y);
        let (p, e) = scroll_by(Vec2::new(0.0, 10.0), Vec2::new(0.0, 50.0), max, axes);
        assert_eq!(p.y, 0.0);
        assert!(e.y);
        // Non-scrollable axis is untouched.
        let (p, _) = scroll_by(Vec2::new(7.0, 0.0), Vec2::new(30.0, 0.0), max, axes);
        assert_eq!(p.x, 7.0);
    }

    // ---- ECS: a real Button inside a ScrollArea ----

    #[derive(Resource, Default)]
    struct Activations(u32);

    fn location(y: f32) -> Location {
        Location {
            target: NormalizedRenderTarget::None {
                width: 400,
                height: 800,
            },
            position: Vec2::new(100.0, y),
        }
    }

    fn hit() -> HitData {
        HitData::new(Entity::PLACEHOLDER, 0.0, None, None)
    }

    fn test_app() -> (App, Entity, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, ButtonPlugin, TouchScrollPlugin))
            .init_resource::<Activations>()
            .add_observer(|_: On<Activate>, mut n: ResMut<Activations>| n.0 += 1);
        let area = app
            .world_mut()
            .spawn((
                Node {
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ScrollArea,
                ComputedNode {
                    size: Vec2::new(400.0, 600.0),
                    content_size: Vec2::new(400.0, 1600.0),
                    inverse_scale_factor: 1.0,
                    ..default()
                },
            ))
            .id();
        let button = app.world_mut().spawn((Button, ChildOf(area))).id();
        app.update();
        (app, area, button)
    }

    fn press(app: &mut App, b: Entity) {
        app.world_mut().trigger(PointerPress {
            entity: b,
            pointer: Pointer::new(PointerId::Mouse, location(300.0)),
            button: PointerButton::Primary,
            hit: hit(),
            count: 1,
        });
        app.world_mut().flush();
    }

    fn drag_to(app: &mut App, b: Entity, dy: f32, delta: f32) {
        let ev = PointerDrag {
            entity: b,
            pointer: Pointer::new(PointerId::Mouse, location(300.0 + dy)),
            button: PointerButton::Primary,
            distance: Vec2::new(0.0, dy),
            delta: Vec2::new(0.0, delta),
        };
        app.world_mut().write_message(ev.clone());
        app.world_mut().trigger(ev);
        app.world_mut().flush();
    }

    fn release(app: &mut App, b: Entity) {
        let p = Pointer::new(PointerId::Mouse, location(300.0));
        app.world_mut().trigger(PointerClick {
            entity: b,
            pointer: p.clone(),
            button: PointerButton::Primary,
            hit: hit(),
            duration: core::time::Duration::from_millis(80),
            count: 1,
        });
        app.world_mut().trigger(PointerRelease {
            entity: b,
            pointer: p,
            button: PointerButton::Primary,
            hit: hit(),
        });
    }

    #[test]
    fn tap_activates_button() {
        let (mut app, _area, b) = test_app();
        press(&mut app, b);
        drag_to(&mut app, b, -4.0, -4.0); // jitter within the slop
        app.update();
        release(&mut app, b);
        app.update();
        assert_eq!(app.world().resource::<Activations>().0, 1);
    }

    #[test]
    fn drag_scrolls_and_does_not_activate() {
        let (mut app, area, b) = test_app();
        press(&mut app, b);
        assert!(app.world().entity(b).contains::<Pressed>());
        drag_to(&mut app, b, -6.0, -6.0);
        drag_to(&mut app, b, -30.0, -24.0);
        app.update();
        // Scrolled with the finger (content up = offset down), press cancelled.
        let y = app
            .world()
            .entity(area)
            .get::<ScrollPosition>()
            .unwrap()
            .0
            .y;
        assert!(y > 20.0 && y <= 30.0, "scroll y = {y}");
        assert!(!app.world().entity(b).contains::<Pressed>());
        assert!(app.world().resource::<ScrollGesture>().suppress_click);
        release(&mut app, b);
        app.update();
        assert_eq!(app.world().resource::<Activations>().0, 0);
        // The next press clears the suppression and works as a tap again.
        press(&mut app, b);
        assert!(!app.world().resource::<ScrollGesture>().suppress_click);
        release(&mut app, b);
        app.update();
        assert_eq!(app.world().resource::<Activations>().0, 1);
    }

    #[test]
    fn scroll_stays_within_bounds() {
        let (mut app, area, b) = test_app();
        press(&mut app, b);
        drag_to(&mut app, b, 40.0, 40.0); // pulls above the top
        app.update();
        let y = app
            .world()
            .entity(area)
            .get::<ScrollPosition>()
            .unwrap()
            .0
            .y;
        assert_eq!(y, 0.0);
        drag_to(&mut app, b, -5000.0, -5040.0);
        app.update();
        let y = app
            .world()
            .entity(area)
            .get::<ScrollPosition>()
            .unwrap()
            .0
            .y;
        assert_eq!(y, 1000.0);
    }

    fn phase_of(app: &App, area: Entity) -> (Phase, Vec2) {
        let d = app.world().entity(area).get::<ScrollDrag>().unwrap();
        (d.phase, d.velocity)
    }

    #[test]
    fn press_stops_coasting_momentum() {
        let (mut app, area, b) = test_app();
        app.world_mut().entity_mut(area).insert(ScrollDrag {
            phase: Phase::Coasting,
            velocity: Vec2::new(0.0, 900.0),
            ..default()
        });
        press(&mut app, b);
        assert_eq!(phase_of(&app, area), (Phase::Idle, Vec2::ZERO));
        // It no longer scrolls on later frames.
        app.update();
        let y = app
            .world()
            .entity(area)
            .get::<ScrollPosition>()
            .unwrap()
            .0
            .y;
        assert_eq!(y, 0.0);
    }

    #[test]
    fn press_clears_phase_stuck_by_cancelled_touch() {
        let (mut app, area, b) = test_app();
        press(&mut app, b);
        drag_to(&mut app, b, -30.0, -30.0);
        app.update();
        assert_eq!(phase_of(&app, area).0, Phase::Scrolling);
        // Touch cancelled: no PointerDragEnd. The next press must not inherit Scrolling.
        press(&mut app, b);
        assert_eq!(phase_of(&app, area), (Phase::Idle, Vec2::ZERO));
        // And it behaves as a fresh tap.
        release(&mut app, b);
        app.update();
        assert_eq!(app.world().resource::<Activations>().0, 1);
    }
}
