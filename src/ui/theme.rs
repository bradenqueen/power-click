//! Palette, sizes, radii and fonts (PLAN.md §6.1).
use crate::economy::data::TIERS;
use bevy::prelude::*;

// ---- Palette ----
pub const BG_0: Color = Color::srgb_u32(0x070B16);
pub const BG_0B: Color = Color::srgb_u32(0x0B1222);
pub const BG_1: Color = Color::srgb_u32(0x0E1528);
pub const BG_2: Color = Color::srgb_u32(0x16203A);
pub const BG_3: Color = Color::srgb_u32(0x1F2C4D);
/// Recessed wells (progress tracks).
pub const WELL: Color = Color::srgb_u32(0x0A1120);
pub const LINE: Color = Color::srgb_u32(0x2A3A63);
pub const ELECTRIC: Color = Color::srgb_u32(0x3DA9FF);
pub const ELECTRIC_DIM: Color = Color::srgb_u32(0x1F6FD1);
pub const ENERGY: Color = Color::srgb_u32(0x3BF08A);
pub const ENERGY_DIM: Color = Color::srgb_u32(0x1FB866);
pub const MONEY: Color = Color::srgb_u32(0xFFC23D);
pub const CREW: Color = Color::srgb_u32(0xC7B6FF);
pub const CREW_BG: Color = Color::srgb_u32(0x39296A);
pub const FUSION: Color = Color::srgb_u32(0xC34DFF);
pub const TEXT_HI: Color = Color::srgb_u32(0xEAF2FF);
pub const TEXT_MID: Color = Color::srgb_u32(0x9FB0D6);
pub const TEXT_LO: Color = Color::srgb_u32(0x5E6E96);
pub const DISABLED_BG: Color = Color::srgb_u32(0x1A2236);
pub const DISABLED_FG: Color = Color::srgb_u32(0xA0ADCB);
pub const DANGER: Color = Color::srgb_u32(0xFF4D5E);
pub const WATER: Color = Color::srgb_u32(0x7FC8FF);
pub const SOLAR_CELL: Color = Color::srgb_u32(0x1D3C8F);

// ---- Type scale (px) ----
pub const FS_CASH: f32 = 34.0;
pub const FS_H1: f32 = 22.0;
pub const FS_TITLE: f32 = 18.0;
pub const FS_BODY: f32 = 15.0;
pub const FS_LABEL: f32 = 13.0;
pub const FS_CAPTION: f32 = 11.0;

// ---- Radii ----
pub const R_CHIP: f32 = 4.0;
pub const R_BUTTON: f32 = 8.0;
pub const R_CARD: f32 = 12.0;
pub const R_PANEL: f32 = 16.0;

// ---- Spacing ----
pub const SP_1: f32 = 4.0;
pub const SP_2: f32 = 8.0;
pub const SP_3: f32 = 12.0;
pub const SP_4: f32 = 16.0;
pub const SP_5: f32 = 24.0;
pub const SP_6: f32 = 32.0;
pub const CARD_PAD: f32 = 12.0;
pub const CARD_GAP: f32 = 10.0;
pub const GUTTER: f32 = 16.0;

// ---- Sizes ----
pub const TOP_BAR_H: f32 = 64.0;
pub const CARD_H: f32 = 132.0;
pub const BADGE: f32 = 56.0;
pub const SIDE_PANEL_W: f32 = 340.0;
pub const SIDE_PANEL_W_NARROW: f32 = 300.0;
pub const TWO_COL_MIN_W: f32 = 1180.0;
pub const NARROW_PANEL_MAX_W: f32 = 1100.0;
pub const SLOT_CASH: f32 = 220.0;
pub const SLOT_RATE: f32 = 160.0;
pub const SLOT_COST: f32 = 96.0;
pub const SLOT_TIMER: f32 = 72.0;
pub const BUY_W: f32 = 150.0;
pub const BUY_H: f32 = 44.0;
pub const HIRE_W: f32 = 150.0;
pub const HIRE_H: f32 = 44.0;
pub const MODE_W: f32 = 56.0;
pub const MODE_H: f32 = 32.0;

/// Embedded fonts. `mono` is Bevy's default font (monospaced digits) for all numbers.
#[derive(Resource, Clone, Default)]
pub struct Fonts {
    pub bold: Handle<Font>,
    pub semibold: Handle<Font>,
    pub mono: Handle<Font>,
}

impl Fonts {
    pub fn load(fonts: Option<&mut Assets<Font>>) -> Self {
        let Some(fonts) = fonts else {
            return Self::default();
        };
        Self {
            bold: fonts.add(Font::from_bytes(
                include_bytes!("../../assets/fonts/Rajdhani-Bold.ttf").to_vec(),
            )),
            semibold: fonts.add(Font::from_bytes(
                include_bytes!("../../assets/fonts/Rajdhani-SemiBold.ttf").to_vec(),
            )),
            mono: Handle::default(),
        }
    }
    pub fn bold(&self, size: f32) -> TextFont {
        tf(&self.bold, size)
    }
    pub fn semi(&self, size: f32) -> TextFont {
        tf(&self.semibold, size)
    }
    pub fn mono(&self, size: f32) -> TextFont {
        tf(&self.mono, size)
    }
}

fn tf(h: &Handle<Font>, size: f32) -> TextFont {
    TextFont {
        font: h.clone().into(),
        font_size: FontSize::Px(size),
        ..default()
    }
}

/// Tier accent colour from the balance table.
pub fn accent(tier: usize) -> Color {
    Color::srgb_u32(TIERS[tier.min(TIERS.len() - 1)].accent)
}

/// Accent scaled to `f` brightness (used for badge gradients).
pub fn shade(c: Color, f: f32) -> Color {
    let s = c.to_srgba();
    Color::srgba(s.red * f, s.green * f, s.blue * f, s.alpha)
}

/// Linear blend between two colours in sRGB.
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let (a, b) = (a.to_srgba(), b.to_srgba());
    Color::srgba(
        a.red + (b.red - a.red) * t,
        a.green + (b.green - a.green) * t,
        a.blue + (b.blue - a.blue) * t,
        a.alpha + (b.alpha - a.alpha) * t,
    )
}

/// Glyph ink that contrasts with the tier accent.
pub fn ink_on(c: Color) -> Color {
    let s = c.to_srgba();
    let lum = 0.2126 * s.red + 0.7152 * s.green + 0.0722 * s.blue;
    if lum > 0.42 { BG_0 } else { TEXT_HI }
}

pub fn card_shadow() -> BoxShadow {
    BoxShadow::new(
        Color::srgba(0.0, 0.0, 0.0, 0.5),
        px(0),
        px(4),
        px(0),
        px(12),
    )
}

pub fn panel_shadow() -> BoxShadow {
    BoxShadow::new(
        Color::srgba(0.0, 0.0, 0.0, 0.6),
        px(0),
        px(8),
        px(0),
        px(24),
    )
}

pub fn vgrad(top: Color, bottom: Color) -> BackgroundGradient {
    BackgroundGradient::from(LinearGradient::to_bottom(vec![
        ColorStop::auto(top),
        ColorStop::auto(bottom),
    ]))
}
