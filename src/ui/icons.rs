//! 9 procedural tier icons built from nested nodes (PLAN.md §6.3), plus small UI glyphs
//! (lightning bolt, check mark, lock) since the fonts carry no symbol glyphs.
use super::markers::WindRotor;
use super::theme::*;
use bevy::picking::Pickable;
use bevy::prelude::*;

/// Size of the glyph area inside a badge.
pub const ICON: f32 = 40.0;

/// Builder for one absolutely positioned rectangle.
#[derive(Clone, Copy)]
pub struct S {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: BorderRadius,
    rot: f32,
    scale: Vec2,
    color: Color,
    border: f32,
    border_color: Color,
}

pub fn s(x: f32, y: f32, w: f32, h: f32) -> S {
    S {
        x,
        y,
        w,
        h,
        radius: BorderRadius::ZERO,
        rot: 0.0,
        scale: Vec2::ONE,
        color: Color::WHITE,
        border: 0.0,
        border_color: Color::NONE,
    }
}

impl S {
    pub fn r(mut self, r: f32) -> Self {
        self.radius = BorderRadius::all(px(r));
        self
    }
    pub fn radius(mut self, r: BorderRadius) -> Self {
        self.radius = r;
        self
    }
    pub fn round(mut self) -> Self {
        self.radius = BorderRadius::MAX;
        self
    }
    pub fn rot(mut self, deg: f32) -> Self {
        self.rot = deg;
        self
    }
    pub fn scale(mut self, x: f32, y: f32) -> Self {
        self.scale = Vec2::new(x, y);
        self
    }
    pub fn c(mut self, c: Color) -> Self {
        self.color = c;
        self
    }
    pub fn ring(mut self, width: f32, c: Color) -> Self {
        self.border = width;
        self.border_color = c;
        self.color = Color::NONE;
        self
    }
    pub fn b(self) -> impl Bundle {
        (
            Node {
                position_type: PositionType::Absolute,
                left: px(self.x),
                top: px(self.y),
                width: px(self.w),
                height: px(self.h),
                border: UiRect::all(px(self.border)),
                border_radius: self.radius,
                ..default()
            },
            BackgroundColor(self.color),
            BorderColor::all(self.border_color),
            UiTransform {
                rotation: Rot2::degrees(self.rot),
                scale: self.scale,
                ..UiTransform::IDENTITY
            },
            Pickable::IGNORE,
        )
    }
}

/// Colours used to draw one icon.
#[derive(Clone, Copy)]
struct Ink {
    /// Main glyph colour (contrasts with the badge).
    a: Color,
    /// Secondary glyph colour.
    b: Color,
    /// Detail colours (water, flame, cells), replaced by `a` when hidden.
    water: Color,
    flame_o: Color,
    flame_y: Color,
    cell: Color,
    glow: Color,
}

impl Ink {
    fn for_tier(tier: usize, hidden: bool) -> Self {
        if hidden {
            let c = TEXT_LO.with_alpha(0.4);
            return Self {
                a: c,
                b: c,
                water: c,
                flame_o: c,
                flame_y: c,
                cell: c,
                glow: Color::NONE,
            };
        }
        let acc = accent(tier);
        let a = ink_on(acc);
        let b = if a == BG_0 { TEXT_HI } else { BG_0 };
        Self {
            a,
            b,
            water: WATER,
            flame_o: Color::srgb_u32(0xFF7A1A),
            flame_y: Color::srgb_u32(0xFFE14D),
            cell: SOLAR_CELL,
            glow: Color::srgb_u32(0xF4D9FF),
        }
    }
}

fn icon_root() -> impl Bundle {
    (
        Node {
            width: px(ICON),
            height: px(ICON),
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
    )
}

/// Spawn tier `tier`'s glyph (40×40) as a child of `p`. `rotor` adds the `WindRotor` marker.
pub fn spawn_tier_glyph(p: &mut ChildSpawnerCommands, tier: usize, hidden: bool, rotor: bool) {
    let k = Ink::for_tier(tier, hidden);
    p.spawn(icon_root()).with_children(|p| match tier {
        0 => solar(p, k),
        1 => diesel(p, k),
        2 => solar_farm(p, k),
        3 => wind(p, k, rotor),
        4 => hydro(p, k),
        5 => gas(p, k),
        6 => nuclear(p, k),
        7 => transmission(p, k),
        _ => fusion(p, k),
    });
}

fn solar(p: &mut ChildSpawnerCommands, k: Ink) {
    // House wall under the roof.
    p.spawn(s(7.0, 27.0, 26.0, 13.0).c(k.a.with_alpha(0.45)).b());
    p.spawn(s(17.0, 31.0, 6.0, 9.0).r(1.0).c(k.a).b());
    // Roof.
    p.spawn(s(0.0, 23.0, 40.0, 6.0).r(2.0).rot(-15.0).c(k.a).b());
    // Panel: 3×2 dark-blue cells with 2 px gaps on a frame, tilted with the roof.
    p.spawn((s(3.0, 4.0, 34.0, 18.0).c(Color::NONE).rot(-15.0).b(),))
        .with_children(|p| {
            p.spawn(s(-1.0, -1.0, 36.0, 20.0).r(2.0).c(k.a).b());
            for row in 0..2 {
                for col in 0..3 {
                    let x = 1.0 + col as f32 * 11.0;
                    let y = 1.0 + row as f32 * 8.5;
                    p.spawn(s(x, y, 10.0, 7.5).r(1.0).c(k.cell).b());
                }
            }
        });
}

fn diesel(p: &mut ChildSpawnerCommands, k: Ink) {
    // Smoke.
    p.spawn(s(26.0, 0.0, 6.0, 6.0).round().c(k.a.with_alpha(0.5)).b());
    p.spawn(s(32.0, -4.0, 6.0, 6.0).round().c(k.a.with_alpha(0.3)).b());
    // Stack.
    p.spawn(s(24.0, 6.0, 6.0, 12.0).r(1.0).c(k.a).b());
    // Body.
    p.spawn(s(5.0, 16.0, 30.0, 20.0).r(4.0).c(k.a).b());
    // Grille.
    for i in 0..3 {
        p.spawn(s(10.0, 21.0 + i as f32 * 4.0, 12.0, 2.0).c(k.b).b());
    }
    p.spawn(s(26.0, 21.0, 5.0, 5.0).round().c(k.b).b());
    // Skids.
    p.spawn(s(3.0, 36.0, 34.0, 3.0).r(1.0).c(k.a).b());
}

fn solar_farm(p: &mut ChildSpawnerCommands, k: Ink) {
    p.spawn(s(0.0, 36.0, 40.0, 2.0).r(1.0).c(k.a).b());
    for i in 0..3 {
        let x = 1.0 + i as f32 * 13.5;
        p.spawn(s(x + 5.0, 26.0, 2.0, 10.0).c(k.a).b());
        p.spawn(s(x, 9.0, 12.0, 18.0).r(1.5).rot(-20.0).c(k.a).b());
        p.spawn(s(x + 2.0, 11.0, 8.0, 6.5).r(1.0).rot(-20.0).c(k.cell).b());
        p.spawn(s(x + 2.0, 18.5, 8.0, 6.5).r(1.0).rot(-20.0).c(k.cell).b());
    }
}

fn wind(p: &mut ChildSpawnerCommands, k: Ink, rotor: bool) {
    // Tower.
    p.spawn(s(18.5, 15.0, 3.0, 25.0).r(1.0).c(k.a).b());
    p.spawn(s(14.0, 38.0, 12.0, 2.0).r(1.0).c(k.a).b());
    // Rotor: a 32×32 holder centred on the hub (20, 14). Each blade holder is 3×32 centred on
    // the hub with only its top half painted, so rotating it pivots around the hub.
    let mut holder = p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(4.0),
            top: px(-2.0),
            width: px(32.0),
            height: px(32.0),
            ..default()
        },
        UiTransform::IDENTITY,
        Pickable::IGNORE,
    ));
    if rotor {
        holder.insert(WindRotor);
    }
    holder.with_children(|p| {
        for deg in [0.0, 120.0, 240.0] {
            p.spawn(s(14.5, 0.0, 3.0, 32.0).c(Color::NONE).rot(deg).b())
                .with_children(|p| {
                    p.spawn(
                        s(0.0, 0.0, 3.0, 16.0)
                            .radius(BorderRadius::px(1.5, 1.5, 0.5, 0.5))
                            .c(k.a)
                            .b(),
                    );
                });
        }
    });
    // Hub.
    p.spawn(s(17.0, 11.0, 6.0, 6.0).round().c(k.a).b());
    p.spawn(s(19.0, 13.0, 2.0, 2.0).round().c(k.b).b());
}

fn hydro(p: &mut ChildSpawnerCommands, k: Ink) {
    // Wall: centre rect plus two slanted wedges.
    p.spawn(s(3.0, 3.0, 8.0, 26.0).rot(14.0).c(k.a).b());
    p.spawn(s(29.0, 3.0, 8.0, 26.0).rot(-14.0).c(k.a).b());
    p.spawn(s(8.0, 2.0, 24.0, 26.0).r(1.0).c(k.a).b());
    // Spillway.
    p.spawn(s(17.0, 6.0, 6.0, 14.0).r(1.0).c(k.b.with_alpha(0.6)).b());
    // Water.
    for (i, w) in [26.0, 22.0, 18.0].iter().enumerate() {
        let x = 7.0 + (26.0 - w) / 2.0;
        p.spawn(s(x, 30.0 + i as f32 * 4.0, *w, 3.0).round().c(k.water).b());
    }
}

fn gas(p: &mut ChildSpawnerCommands, k: Ink) {
    // Building at the base.
    p.spawn(s(2.0, 28.0, 14.0, 12.0).r(1.0).c(k.a.with_alpha(0.75)).b());
    // Chimney with bands.
    p.spawn(
        s(18.0, 14.0, 16.0, 26.0)
            .radius(BorderRadius::px(2.0, 2.0, 0.0, 0.0))
            .c(k.a)
            .b(),
    );
    p.spawn(s(18.0, 19.0, 16.0, 3.0).c(k.b.with_alpha(0.45)).b());
    p.spawn(s(18.0, 26.0, 16.0, 3.0).c(k.b.with_alpha(0.45)).b());
    // Flame: teardrops (three rounded corners) rotated 45° so the sharp corner points up.
    let tear = |sz: f32| BorderRadius::px(0.0, sz, sz, sz);
    p.spawn(
        s(20.0, 1.0, 12.0, 12.0)
            .radius(tear(6.0))
            .rot(45.0)
            .c(k.flame_o)
            .b(),
    );
    p.spawn(
        s(22.5, 5.0, 7.0, 7.0)
            .radius(tear(3.5))
            .rot(45.0)
            .c(k.flame_y)
            .b(),
    );
}

fn nuclear(p: &mut ChildSpawnerCommands, k: Ink) {
    // Steam.
    p.spawn(s(14.0, 0.0, 12.0, 8.0).round().c(k.a.with_alpha(0.35)).b());
    // Cooling tower.
    p.spawn(
        s(6.0, 8.0, 28.0, 31.0)
            .radius(BorderRadius::px(14.0, 14.0, 4.0, 4.0))
            .c(k.a)
            .b(),
    );
    // Trefoil: three quarter-round blades pivoting around the tower centre (20, 25).
    for deg in [0.0, 120.0, 240.0] {
        p.spawn(s(12.0, 17.0, 16.0, 16.0).c(Color::NONE).rot(deg + 45.0).b())
            .with_children(|p| {
                p.spawn(
                    s(0.0, 0.0, 8.0, 8.0)
                        .radius(BorderRadius::px(8.0, 0.0, 0.0, 0.0))
                        .c(k.b)
                        .b(),
                );
            });
    }
    p.spawn(s(18.0, 23.0, 4.0, 4.0).round().c(k.a).b());
    p.spawn(s(18.75, 23.75, 2.5, 2.5).round().c(k.b).b());
}

fn transmission(p: &mut ChildSpawnerCommands, k: Ink) {
    // Lattice legs splaying from the top of the pylon.
    p.spawn(s(13.6, 6.0, 3.0, 33.0).rot(18.0).c(k.a).b());
    p.spawn(s(23.4, 6.0, 3.0, 33.0).rot(-18.0).c(k.a).b());
    p.spawn(s(18.0, 3.0, 4.0, 35.0).r(1.0).c(k.a.with_alpha(0.6)).b());
    p.spawn(s(10.0, 38.0, 20.0, 2.0).r(1.0).c(k.a).b());
    // Crossbars.
    p.spawn(s(6.0, 9.0, 28.0, 3.0).r(1.0).c(k.a).b());
    p.spawn(s(10.0, 17.0, 20.0, 3.0).r(1.0).c(k.a).b());
    // Insulators.
    for x in [6.0, 31.0, 10.0, 27.0] {
        let y = if x == 6.0 || x == 31.0 { 12.0 } else { 20.0 };
        p.spawn(s(x, y, 3.0, 4.0).r(1.0).c(k.b).b());
    }
}

fn fusion(p: &mut ChildSpawnerCommands, k: Ink) {
    p.spawn(s(3.0, 3.0, 34.0, 34.0).round().ring(3.0, k.a).b());
    p.spawn(
        s(3.0, 3.0, 34.0, 34.0)
            .round()
            .ring(3.0, k.a)
            .rot(60.0)
            .scale(1.0, 0.4)
            .b(),
    );
    p.spawn((
        s(13.0, 13.0, 14.0, 14.0).round().c(k.glow).b(),
        BoxShadow::new(k.glow.with_alpha(0.8), px(0), px(0), px(2), px(8)),
    ));
}

// ---- Small UI glyphs ----

/// Lightning bolt in a `size`×`size` box (size ≈ 24).
pub fn spawn_bolt(p: &mut ChildSpawnerCommands, size: f32, c: Color) {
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
        // Upper stroke down-left, a jog to the right, then the lower stroke down-left to the tip.
        p.spawn(
            s(8.5 * u, -0.2 * u, 5.5 * u, 14.4 * u)
                .rot(34.0)
                .r(1.0)
                .c(c)
                .b(),
        );
        p.spawn(
            s(5.5 * u, 10.0 * u, 13.0 * u, 4.5 * u)
                .rot(-8.0)
                .r(1.0)
                .c(c)
                .b(),
        );
        p.spawn(
            s(10.75 * u, 9.8 * u, 4.5 * u, 14.4 * u)
                .rot(34.0)
                .r(1.0)
                .c(c)
                .b(),
        );
    });
}

/// Check mark in a `size`×`size` box. Its strokes carry `tag` so callers can recolour them.
pub fn spawn_check(p: &mut ChildSpawnerCommands, size: f32, c: Color, tag: impl Bundle + Clone) {
    let u = size / 16.0;
    let t = (2.6 * u).max(2.0);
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
        p.spawn((
            s(2.0 * u, 7.5 * u, t, 6.5 * u).rot(-45.0).c(c).r(1.0).b(),
            tag.clone(),
        ));
        p.spawn((
            s(8.0 * u, 2.0 * u, t, 12.5 * u).rot(40.0).c(c).r(1.0).b(),
            tag,
        ));
    });
}

/// Padlock in a 14×16 box.
pub fn spawn_lock(p: &mut ChildSpawnerCommands, c: Color) {
    p.spawn((
        Node {
            width: px(14.0),
            height: px(16.0),
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|p| {
        p.spawn(
            s(3.0, 0.0, 8.0, 10.0)
                .radius(BorderRadius::px(4.0, 4.0, 0.0, 0.0))
                .ring(2.0, c)
                .b(),
        );
        p.spawn(s(0.0, 7.0, 14.0, 9.0).r(2.0).c(c).b());
    });
}
