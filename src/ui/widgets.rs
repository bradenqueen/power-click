//! Reusable bundle builders and the shared button look (PLAN.md §6.4).
use super::icons::spawn_check;
use super::markers::Affordable;
use super::theme::*;
use bevy::color::Luminance;
use bevy::picking::Pickable;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;

/// Visual family of a button. UI writes colours; FX writes scale and glow.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ButtonStyle {
    /// Main call to action (Collect).
    Primary,
    /// Purchase buttons: energy gradient when affordable, disabled look otherwise.
    Buy,
    /// Operator recruitment on the grid and in the crew list.
    Hire,
    /// Neutral secondary button.
    Ghost,
    /// Side panel tab.
    Tab,
    /// Buy-mode pill segment.
    Mode,
}

/// Logical state the colour system reads. `enabled` = affordable for `Buy` buttons.
#[derive(Component, Clone, Copy, Debug)]
pub struct ButtonState {
    pub enabled: bool,
    pub selected: bool,
    /// Last visual key applied, so colours are only written on change.
    applied: Option<(bool, bool, bool, bool)>,
}

impl ButtonState {
    /// Recolour the button after its [`ButtonStyle`] changed.
    pub fn restyle(&mut self) {
        self.applied = None;
    }
}

impl Default for ButtonState {
    fn default() -> Self {
        Self {
            enabled: true,
            selected: false,
            applied: None,
        }
    }
}

/// Role of a descendant of a button that the colour system recolours.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ink {
    /// Main label text.
    Label,
    /// Price text (turns DANGER when unaffordable).
    Cost,
    /// The affordable ✓ dot container (shown only when enabled).
    Dot,
    /// Tab underline (accent when selected).
    Underline,
}

/// Single-line text (never wraps).
pub fn label(text: impl Into<String>, font: TextFont, color: Color) -> impl Bundle {
    (
        Text::new(text),
        font,
        TextColor(color),
        TextLayout::no_wrap(),
        Pickable::IGNORE,
    )
}

/// Wrapping text.
pub fn para(text: impl Into<String>, font: TextFont, color: Color) -> impl Bundle {
    (Text::new(text), font, TextColor(color), Pickable::IGNORE)
}

/// Text that will be recoloured by its button.
pub fn ink(text: impl Into<String>, font: TextFont, role: Ink) -> impl Bundle {
    (
        Text::new(text),
        font,
        TextColor(TEXT_HI),
        role,
        TextLayout::no_wrap(),
        Pickable::IGNORE,
    )
}

/// Fixed-width slot so numbers never shift the layout. `end` right-aligns the content.
pub fn slot(width: f32, end: bool) -> impl Bundle {
    (
        Node {
            width: px(width),
            flex_shrink: 0.0,
            justify_content: if end {
                JustifyContent::FlexEnd
            } else {
                JustifyContent::FlexStart
            },
            align_items: AlignItems::Center,
            overflow: Overflow::clip_x(),
            ..default()
        },
        Pickable::IGNORE,
    )
}

pub fn spacer() -> impl Bundle {
    (
        Node {
            flex_grow: 1.0,
            ..default()
        },
        Pickable::IGNORE,
    )
}

pub fn row(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(gap),
        ..default()
    }
}

pub fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        ..default()
    }
}

/// Elevated surface. Level 0 = panel (BG_1), 1 = card (BG_2), 2 = well (BG_3).
pub fn panel(level: u8, node: Node) -> impl Bundle {
    let (bg, radius, shadow) = match level {
        0 => (BG_1, R_PANEL, panel_shadow()),
        1 => (BG_2, R_CARD, card_shadow()),
        _ => (BG_3, R_BUTTON, BoxShadow::default()),
    };
    (
        Node {
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(radius)),
            ..node
        },
        BackgroundColor(bg),
        BorderColor::all(LINE),
        shadow,
    )
}

/// Small rounded label with a tinted background.
pub fn chip(fonts: &Fonts, text: impl Into<String>, color: Color) -> impl Bundle {
    chip_with(fonts, text, color, Display::Flex)
}

/// `chip` with an initial display (hidden chips are toggled by sync systems).
pub fn chip_with(
    fonts: &Fonts,
    text: impl Into<String>,
    color: Color,
    display: Display,
) -> impl Bundle {
    (
        Node {
            display,
            padding: UiRect::axes(px(6), px(1)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(R_CHIP)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(color.with_alpha(0.14)),
        BorderColor::all(color.with_alpha(0.55)),
        Pickable::IGNORE,
        children![label(text, fonts.bold(FS_CAPTION + 1.0), color)],
    )
}

pub fn hire_button(node: Node) -> impl Bundle {
    button(
        ButtonStyle::Hire,
        Node {
            flex_direction: FlexDirection::Column,
            border_radius: BorderRadius::MAX,
            ..node
        },
    )
}

pub fn hire_heading(p: &mut ChildSpawnerCommands, fonts: &Fonts, title: &str) {
    use super::phone::{IconKind, spawn_icon};
    p.spawn((row(SP_1), Pickable::IGNORE)).with_children(|p| {
        spawn_icon(p, IconKind::Crew, 14.0, CREW, Ink::Label);
        p.spawn(ink(title, fonts.bold(FS_LABEL), Ink::Label));
    });
}

/// Base for every clickable button. Add a `Node` override via `node`.
pub fn button(style: ButtonStyle, node: Node) -> impl Bundle {
    let radius = node.border_radius;
    (
        Button,
        Hovered::default(),
        UiTransform::IDENTITY,
        BoxShadow::default(),
        style,
        ButtonState::default(),
        Node {
            border: if style == ButtonStyle::Tab {
                UiRect::ZERO
            } else {
                UiRect::all(px(1))
            },
            border_radius: if radius == BorderRadius::ZERO {
                BorderRadius::all(px(R_BUTTON))
            } else {
                radius
            },
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_shrink: 0.0,
            ..node
        },
        BackgroundColor(BG_3),
        BorderColor::all(LINE),
        BackgroundGradient::default(),
    )
}

pub fn sized(w: f32, h: f32) -> Node {
    Node {
        width: px(w),
        height: px(h),
        ..default()
    }
}

/// The ✓ dot in the top-right corner of affordable purchase buttons.
pub fn spawn_afford_dot(p: &mut ChildSpawnerCommands) {
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: px(-6),
            right: px(-6),
            width: px(16),
            height: px(16),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::MAX,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            display: Display::None,
            ..default()
        },
        BackgroundColor(ENERGY),
        BorderColor::all(BG_1),
        Ink::Dot,
        Pickable::IGNORE,
    ))
    .with_children(|p| spawn_check(p, 10.0, BG_0, ()));
}

/// Toggle a node's display only when needed.
pub fn set_display(node: &mut Mut<Node>, show: bool) {
    let d = if show { Display::Flex } else { Display::None };
    if node.display != d {
        node.display = d;
    }
}

pub fn set_text(text: &mut Mut<Text>, s: &str) {
    if text.0 != s {
        text.0.clear();
        text.0.push_str(s);
    }
}

pub fn set_color(tc: &mut Mut<TextColor>, c: Color) {
    if tc.0 != c {
        tc.0 = c;
    }
}

pub fn set_bg(bg: &mut Mut<BackgroundColor>, c: Color) {
    if bg.0 != c {
        bg.0 = c;
    }
}

/// Set a button's logical enabled flag and keep the `Affordable` marker in sync.
pub fn set_enabled(
    commands: &mut Commands,
    e: Entity,
    st: &mut Mut<ButtonState>,
    enabled: bool,
    mark: bool,
) {
    if st.enabled != enabled {
        st.enabled = enabled;
        if mark {
            if enabled {
                commands.entity(e).insert(Affordable);
            } else {
                commands.entity(e).remove::<Affordable>();
            }
        }
    }
}

type StyleQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static ButtonStyle,
        &'static mut ButtonState,
        &'static Hovered,
        Has<Pressed>,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
        &'static mut BackgroundGradient,
    ),
>;

type InkQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Ink,
        Option<&'static mut TextColor>,
        Option<&'static mut BackgroundColor>,
        &'static mut Node,
    ),
    Without<ButtonStyle>,
>;

/// Apply the §6.4 button state table. Only writes when the visual key changes.
pub fn style_buttons(mut buttons: StyleQuery, children: Query<&Children>, mut inks: InkQuery) {
    for (e, style, mut st, hovered, pressed, mut bg, mut border, mut grad) in &mut buttons {
        let key = (st.enabled, st.selected, hovered.get(), pressed);
        if st.applied == Some(key) {
            continue;
        }
        st.applied = Some(key);
        let (en, sel, hov, prs) = key;
        let tweak = |c: Color| {
            if prs {
                c.darker(0.08)
            } else if hov {
                c.lighter(0.06)
            } else {
                c
            }
        };
        let hover_border = ELECTRIC.with_alpha(0.6);
        let (fill, gradient, edge, label_c, cost_c, dot, underline) = match style {
            ButtonStyle::Hire => (
                tweak(if en { CREW_BG } else { BG_1 }),
                None,
                if hov {
                    TEXT_HI
                } else if en {
                    CREW
                } else {
                    CREW.with_alpha(0.42)
                },
                if en { TEXT_HI } else { CREW },
                if en { CREW } else { TEXT_MID },
                en,
                Color::NONE,
            ),
            ButtonStyle::Buy if en => (
                Color::NONE,
                Some((tweak(ENERGY), tweak(ENERGY_DIM))),
                if hov {
                    TEXT_HI.with_alpha(0.7)
                } else {
                    ENERGY.with_alpha(0.7)
                },
                BG_0,
                BG_0,
                true,
                Color::NONE,
            ),
            ButtonStyle::Buy => (
                tweak(DISABLED_BG),
                None,
                if hov {
                    LINE.lighter(0.06)
                } else {
                    LINE.with_alpha(0.7)
                },
                DISABLED_FG,
                Color::srgb_u32(0xFF929C),
                false,
                Color::NONE,
            ),
            ButtonStyle::Primary => (
                Color::NONE,
                Some((tweak(ELECTRIC), tweak(ELECTRIC_DIM))),
                if hov {
                    TEXT_HI.with_alpha(0.7)
                } else {
                    ELECTRIC.with_alpha(0.8)
                },
                TEXT_HI,
                TEXT_HI,
                false,
                Color::NONE,
            ),
            ButtonStyle::Ghost => (
                tweak(BG_3),
                None,
                if hov { hover_border } else { LINE },
                TEXT_HI,
                TEXT_MID,
                false,
                Color::NONE,
            ),
            ButtonStyle::Tab => (
                if hov && !sel {
                    BG_3.with_alpha(0.5)
                } else {
                    Color::NONE
                },
                None,
                Color::NONE,
                if sel {
                    TEXT_HI
                } else if hov {
                    TEXT_MID.lighter(0.1)
                } else {
                    TEXT_MID
                },
                TEXT_MID,
                false,
                if sel { ELECTRIC } else { Color::NONE },
            ),
            ButtonStyle::Mode => (
                if sel {
                    tweak(ELECTRIC)
                } else if prs {
                    BG_3.darker(0.08)
                } else if hov {
                    BG_3
                } else {
                    Color::NONE
                },
                None,
                Color::NONE,
                if sel {
                    BG_0
                } else if hov {
                    TEXT_HI
                } else {
                    TEXT_MID
                },
                TEXT_MID,
                false,
                Color::NONE,
            ),
        };
        if bg.0 != fill {
            bg.0 = fill;
        }
        let new_grad = match gradient {
            Some((a, b)) => vgrad(a, b),
            None => BackgroundGradient::default(),
        };
        if grad.0 != new_grad.0 {
            *grad = new_grad;
        }
        let new_border = BorderColor::all(edge);
        if *border != new_border {
            *border = new_border;
        }
        for d in children.iter_descendants(e) {
            let Ok((role, tc, dbg, mut node)) = inks.get_mut(d) else {
                continue;
            };
            match role {
                Ink::Label => {
                    // Text is recoloured via `TextColor`; icons drawn from filled nodes
                    // (no `TextColor`) via their background.
                    match (tc, dbg) {
                        (Some(mut tc), _) => set_color(&mut tc, label_c),
                        (None, Some(mut b)) => set_bg(&mut b, label_c),
                        _ => {}
                    }
                }
                Ink::Cost => {
                    if let Some(mut tc) = tc {
                        set_color(&mut tc, cost_c);
                    }
                }
                Ink::Dot => set_display(&mut node, dot),
                Ink::Underline => {
                    if let Some(mut b) = dbg {
                        set_bg(&mut b, underline);
                    }
                }
            }
        }
    }
}
