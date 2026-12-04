//! The Miuix (HyperOS) design language.
//!
//! This module defines the semantic tokens used by the Miuix themes,
//! together with the shared metrics of the component system.
//!
//! The tokens are intentionally concrete values (not generated from a seed)
//! so the rendered result matches the component specification exactly.

use crate::{Color, theme::palette};

/// The semantic color tokens of a Miuix theme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tokens {
    /// Whether the theme is dark.
    pub is_dark: bool,

    /// The page background.
    pub background: Color,
    /// The surface of cards, menus and dialogs.
    pub surface: Color,
    /// The fill of inputs and secondary buttons.
    pub surface_container: Color,
    /// The fill of text inputs (dark mode raises the field above the page).
    pub input: Color,
    /// A raised surface, used by search bars and tracks.
    pub surface_container_high: Color,
    /// The highest raised surface (mainly dark mode).
    pub surface_container_highest: Color,

    /// The single accent color of the system.
    pub primary: Color,
    /// The content color on top of [`Tokens::primary`].
    pub on_primary: Color,
    /// A lighter accent, used for emphasis.
    pub primary_container: Color,
    /// The tinted container of the accent.
    pub tertiary_container: Color,
    /// The content color on top of [`Tokens::tertiary_container`].
    pub on_tertiary_container: Color,
    /// The neutral secondary fill.
    pub secondary: Color,

    /// The primary text color.
    pub text: Color,
    /// The secondary text color.
    pub text_secondary: Color,
    /// The color of summaries, placeholders and icons.
    pub text_summary: Color,
    /// The color of auxiliary actions and suffixes.
    pub text_actions: Color,
    /// The color of disabled text.
    pub text_disabled: Color,
    /// A weakened label color.
    pub text_variant: Color,

    /// The outline of controls.
    pub outline: Color,
    /// The hairline between regions.
    pub divider: Color,
    /// The empty part of a slider track.
    pub slider_track: Color,
    /// The fill of a disabled primary action.
    pub disabled_primary: Color,
    /// The fill of a disabled secondary action.
    pub disabled_secondary: Color,
    /// The destructive color.
    pub error: Color,
    /// The scrim behind overlays.
    pub dimming: Color,
}

impl Tokens {
    /// Applies the 4% hover overlay of the system.
    pub fn hover(&self, color: Color) -> Color {
        color.mix(
            if self.is_dark {
                Color::WHITE
            } else {
                Color::BLACK
            },
            0.04,
        )
    }

    /// Applies the 10% pressed overlay of the system.
    pub fn pressed(&self, color: Color) -> Color {
        color.mix(
            if self.is_dark {
                Color::WHITE
            } else {
                Color::BLACK
            },
            0.10,
        )
    }

    /// Returns the scrim used by modal overlays.
    pub fn scrim(&self) -> Color {
        self.dimming
    }
}

/// The light Miuix tokens.
pub const LIGHT: Tokens = Tokens {
    is_dark: false,

    background: Color::from_rgb8(0xF7, 0xF7, 0xF7),
    surface: Color::from_rgb8(0xFF, 0xFF, 0xFF),
    surface_container: Color::from_rgb8(0xF0, 0xF0, 0xF0),
    input: Color::from_rgb8(0xF0, 0xF0, 0xF0),
    surface_container_high: Color::from_rgb8(0xE8, 0xE8, 0xE8),
    surface_container_highest: Color::from_rgb8(0xE8, 0xE8, 0xE8),

    primary: Color::from_rgb8(0x34, 0x82, 0xFF),
    on_primary: Color::from_rgb8(0xFF, 0xFF, 0xFF),
    primary_container: Color::from_rgb8(0x5D, 0x9B, 0xFF),
    tertiary_container: Color::from_rgb8(0xEA, 0xF2, 0xFF),
    on_tertiary_container: Color::from_rgb8(0x34, 0x82, 0xFF),
    secondary: Color::from_rgb8(0xE6, 0xE6, 0xE6),

    text: Color::from_rgb8(0x00, 0x00, 0x00),
    text_secondary: Color::from_rgba8(0x00, 0x00, 0x00, 0.8),
    text_summary: Color::from_rgba8(0x00, 0x00, 0x00, 0.6),
    text_actions: Color::from_rgba8(0x00, 0x00, 0x00, 0.4),
    text_disabled: Color::from_rgb8(0xB2, 0xB2, 0xB2),
    text_variant: Color::from_rgb8(0x95, 0x95, 0x95),

    outline: Color::from_rgb8(0xD9, 0xD9, 0xD9),
    divider: Color::from_rgb8(0xE0, 0xE0, 0xE0),
    slider_track: Color::from_rgba8(0x00, 0x00, 0x00, 0.06),
    disabled_primary: Color::from_rgb8(0xC2, 0xD9, 0xFF),
    disabled_secondary: Color::from_rgb8(0xF2, 0xF2, 0xF2),
    error: Color::from_rgb8(0xE9, 0x46, 0x34),
    dimming: Color::from_rgba8(0x00, 0x00, 0x00, 0.3),
};

/// The dark Miuix tokens.
pub const DARK: Tokens = Tokens {
    is_dark: true,

    background: Color::from_rgb8(0x24, 0x24, 0x24),
    surface: Color::from_rgb8(0x00, 0x00, 0x00),
    surface_container: Color::from_rgb8(0x43, 0x43, 0x43),
    input: Color::from_rgb8(0x2D, 0x2D, 0x2D),
    surface_container_high: Color::from_rgb8(0x2D, 0x2D, 0x2D),
    surface_container_highest: Color::from_rgb8(0x2D, 0x2D, 0x2D),

    primary: Color::from_rgb8(0x27, 0x7A, 0xF7),
    on_primary: Color::from_rgb8(0xFF, 0xFF, 0xFF),
    primary_container: Color::from_rgb8(0x47, 0x88, 0xFF),
    tertiary_container: Color::from_rgb8(0x2B, 0x3B, 0x54),
    on_tertiary_container: Color::from_rgb8(0x47, 0x88, 0xFF),
    secondary: Color::from_rgb8(0x43, 0x43, 0x43),

    text: Color::from_rgba8(0xFF, 0xFF, 0xFF, 0.9),
    text_secondary: Color::from_rgba8(0xFF, 0xFF, 0xFF, 0.8),
    text_summary: Color::from_rgba8(0xFF, 0xFF, 0xFF, 0.5),
    text_actions: Color::from_rgba8(0xFF, 0xFF, 0xFF, 0.4),
    text_disabled: Color::from_rgb8(0x66, 0x66, 0x66),
    text_variant: Color::from_rgb8(0x73, 0x73, 0x73),

    outline: Color::from_rgb8(0x40, 0x40, 0x40),
    divider: Color::from_rgb8(0x39, 0x39, 0x39),
    slider_track: Color::from_rgba8(0xFF, 0xFF, 0xFF, 0.15),
    disabled_primary: Color::from_rgb8(0x25, 0x3E, 0x64),
    disabled_secondary: Color::from_rgb8(0x2D, 0x2D, 0x2D),
    error: Color::from_rgb8(0xE9, 0x46, 0x34),
    dimming: Color::from_rgba8(0x00, 0x00, 0x00, 0.6),
};

/// The corner radius scale of the system.
pub mod radius {
    /// Small labels and tags.
    pub const SMALL: f32 = 8.0;
    /// Menu entries and inner blocks.
    pub const MENU: f32 = 12.0;
    /// Small cards and dropdowns.
    pub const CARD_SMALL: f32 = 14.0;
    /// The default surface radius.
    pub const CARD: f32 = 16.0;
    /// Sheets and floating action buttons.
    pub const SHEET: f32 = 28.0;
    /// Dialogs.
    pub const DIALOG: f32 = 32.0;
    /// Pills: buttons, switches and sliders.
    pub const PILL: f32 = 999.0;
}

/// The control height scale of the system.
pub mod height {
    /// Compact controls.
    pub const COMPACT: f32 = 40.0;
    /// Search fields.
    pub const SEARCH: f32 = 45.0;
    /// Lists and inputs.
    pub const REGULAR: f32 = 56.0;
    /// Navigation bars.
    pub const NAVIGATION: f32 = 64.0;
}

/// The spacing scale of the system (4pt base).
pub mod spacing {
    /// 4
    pub const XS: f32 = 4.0;
    /// 8
    pub const SM: f32 = 8.0;
    /// 12
    pub const MD: f32 = 12.0;
    /// 16
    pub const LG: f32 = 16.0;
    /// 24
    pub const XL: f32 = 24.0;
    /// 32
    pub const XXL: f32 = 32.0;
}

/// The elevation of the system.
pub mod elevation {
    use crate::{Color, Shadow, Vector};

    /// A resting card.
    pub fn card() -> Shadow {
        Shadow {
            color: Color::BLACK.scale_alpha(0.05),
            offset: Vector::new(0.0, 4.0),
            blur_radius: 16.0,
        }
    }

    /// A dropdown or popover.
    pub fn popover() -> Shadow {
        Shadow {
            color: Color::BLACK.scale_alpha(0.08),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 28.0,
        }
    }

    /// A dialog or bottom sheet.
    pub fn dialog() -> Shadow {
        Shadow {
            color: Color::BLACK.scale_alpha(0.12),
            offset: Vector::new(0.0, 16.0),
            blur_radius: 40.0,
        }
    }
}

/// Returns the [`Tokens`] of a Miuix theme.
pub fn tokens(theme: &super::Theme) -> Option<&'static Tokens> {
    match theme {
        super::Theme::MiuixLight => Some(&LIGHT),
        super::Theme::MiuixDark => Some(&DARK),
        _ => None,
    }
}

/// Returns the [`Palette`] of a Miuix theme.
pub(crate) fn palette(tokens: &Tokens) -> palette::Palette {
    palette::Palette {
        background: palette::Background {
            base: palette::Pair {
                color: tokens.background,
                text: tokens.text,
            },
            weakest: palette::Pair {
                color: tokens.input,
                text: tokens.text,
            },
            weaker: palette::Pair {
                color: tokens.surface_container_high,
                text: tokens.text,
            },
            weak: palette::Pair {
                color: tokens.surface_container_high,
                text: tokens.text,
            },
            neutral: palette::Pair {
                color: tokens.outline,
                text: tokens.text,
            },
            strong: palette::Pair {
                color: tokens.outline,
                text: tokens.text,
            },
            stronger: palette::Pair {
                color: tokens.text_disabled,
                text: tokens.text,
            },
            strongest: palette::Pair {
                color: tokens.text_disabled,
                text: tokens.text,
            },
        },
        primary: palette::Swatch {
            base: palette::Pair {
                color: tokens.primary,
                text: tokens.on_primary,
            },
            weak: palette::Pair {
                color: tokens.primary_container,
                text: tokens.on_primary,
            },
            strong: palette::Pair {
                color: tokens.pressed(tokens.primary),
                text: tokens.on_primary,
            },
        },
        secondary: palette::Swatch {
            base: palette::Pair {
                color: tokens.secondary,
                text: tokens.text,
            },
            weak: palette::Pair {
                color: tokens.surface_container_high,
                text: tokens.text,
            },
            strong: palette::Pair {
                color: tokens.outline,
                text: tokens.text,
            },
        },
        success: palette::Swatch {
            base: palette::Pair {
                color: Color::from_rgb8(0x34, 0xC7, 0x59),
                text: tokens.on_primary,
            },
            weak: palette::Pair {
                color: Color::from_rgb8(0x34, 0xC7, 0x59).mix(Color::WHITE, 0.75),
                text: Color::from_rgb8(0x1B, 0x7A, 0x35),
            },
            strong: palette::Pair {
                color: Color::from_rgb8(0x2A, 0xA8, 0x4A),
                text: tokens.on_primary,
            },
        },
        warning: palette::Swatch {
            base: palette::Pair {
                color: Color::from_rgb8(0xFF, 0x95, 0x00),
                text: tokens.on_primary,
            },
            weak: palette::Pair {
                color: Color::from_rgb8(0xFF, 0xF4, 0xE5),
                text: Color::from_rgb8(0x8A, 0x50, 0x00),
            },
            strong: palette::Pair {
                color: Color::from_rgb8(0xE0, 0x84, 0x00),
                text: tokens.on_primary,
            },
        },
        danger: palette::Swatch {
            base: palette::Pair {
                color: tokens.error,
                text: tokens.on_primary,
            },
            weak: palette::Pair {
                color: tokens.error.mix(Color::WHITE, 0.9),
                text: tokens.error,
            },
            strong: palette::Pair {
                color: tokens.error.mix(Color::BLACK, 0.15),
                text: tokens.on_primary,
            },
        },
        is_dark: tokens.is_dark,
    }
}
