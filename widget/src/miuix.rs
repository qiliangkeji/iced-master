//! The Miuix implementation of every built-in widget style.
//!
//! These functions are only used when the active [`Theme`](crate::Theme) is
//! one of the Miuix variants. Other themes keep the classic iced look.

use crate::core::theme::miuix::{Tokens, elevation, radius};
use crate::core::{Background, Border, Color, Shadow};
use crate::core::border::Radius;
use crate::{
    button, checkbox, container, float, pane_grid, pick_list, progress_bar, radio, rule,
    scrollable, slider, table, text_editor, text_input, toggler,
};
#[cfg(feature = "qr_code")]
use crate::qr_code;

use crate::overlay::menu;

/// Returns a transparent border with the given radius.
fn rounded(r: f32) -> Border {
    Border {
        radius: r.into(),
        width: 0.0,
        color: Color::TRANSPARENT,
    }
}

/// Returns a border with the given radius, width and color.
fn stroked(r: f32, width: f32, color: Color) -> Border {
    Border {
        radius: r.into(),
        width,
        color,
    }
}

fn solid(color: Color) -> Background {
    Background::Color(color)
}

fn faded(color: Color, factor: f32) -> Color {
    color.scale_alpha(factor)
}

// ---------------------------------------------------------------------------
// Button
// ---------------------------------------------------------------------------

pub fn button_primary_style(t: &Tokens, status: button::Status) -> button::Style {
    let (background, text_color) = match status {
        button::Status::Active => (t.primary, t.on_primary),
        button::Status::Hovered => (t.hover(t.primary), t.on_primary),
        button::Status::Pressed => (t.pressed(t.primary), t.on_primary),
        button::Status::Disabled => (t.disabled_primary, t.on_primary),
    };

    button_style(background, text_color)
}

pub fn button_secondary_style(t: &Tokens, status: button::Status) -> button::Style {
    let (background, text_color) = match status {
        button::Status::Active => (t.surface_container, t.text),
        button::Status::Hovered => (t.hover(t.surface_container), t.text),
        button::Status::Pressed => (t.pressed(t.surface_container), t.text),
        button::Status::Disabled => (t.disabled_secondary, t.text_disabled),
    };

    button_style(background, text_color)
}

pub fn button_success_style(t: &Tokens, status: button::Status) -> button::Style {
    semantic_button(t, status, Color::from_rgb8(0x34, 0xC7, 0x59))
}

pub fn button_warning_style(t: &Tokens, status: button::Status) -> button::Style {
    semantic_button(t, status, Color::from_rgb8(0xFF, 0x95, 0x00))
}

pub fn button_danger_style(t: &Tokens, status: button::Status) -> button::Style {
    semantic_button(t, status, t.error)
}

pub fn button_text_style(t: &Tokens, status: button::Status) -> button::Style {
    let (background, text_color) = match status {
        button::Status::Active => (None, t.primary),
        button::Status::Hovered => (Some(solid(t.tertiary_container)), t.primary),
        button::Status::Pressed => (Some(solid(t.hover(t.tertiary_container))), t.primary),
        button::Status::Disabled => (None, t.text_disabled),
    };

    button::Style {
        background,
        text_color,
        border: rounded(radius::CARD),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn button_background_style(t: &Tokens, status: button::Status) -> button::Style {
    let (background, text_color) = match status {
        button::Status::Active => (t.surface, t.text),
        button::Status::Hovered => (t.hover(t.surface), t.text),
        button::Status::Pressed => (t.pressed(t.surface), t.text),
        button::Status::Disabled => (t.disabled_secondary, t.text_disabled),
    };

    button::Style {
        background: Some(solid(background)),
        text_color,
        border: stroked(radius::CARD, 1.0, t.divider),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn button_subtle_style(t: &Tokens, status: button::Status) -> button::Style {
    let (background, text_color) = match status {
        button::Status::Active => (t.surface_container, t.text),
        button::Status::Hovered => (t.hover(t.surface_container), t.text),
        button::Status::Pressed => (t.pressed(t.surface_container), t.text),
        button::Status::Disabled => (t.disabled_secondary, t.text_disabled),
    };

    button_style(background, text_color)
}

fn semantic_button(t: &Tokens, status: button::Status, color: Color) -> button::Style {
    let (background, text_color) = match status {
        button::Status::Active => (color, t.on_primary),
        button::Status::Hovered => (t.hover(color), t.on_primary),
        button::Status::Pressed => (t.pressed(color), t.on_primary),
        button::Status::Disabled => (faded(color, 0.4), t.on_primary),
    };

    button_style(background, text_color)
}

fn button_style(background: Color, text_color: Color) -> button::Style {
    button::Style {
        background: Some(solid(background)),
        text_color,
        border: rounded(radius::CARD),
        shadow: Shadow::default(),
        snap: true,
    }
}

// ---------------------------------------------------------------------------
// Checkbox
// ---------------------------------------------------------------------------

pub fn checkbox_style(t: &Tokens, status: checkbox::Status) -> checkbox::Style {
    let (is_checked, is_disabled) = match status {
        checkbox::Status::Active { is_checked }
        | checkbox::Status::Hovered { is_checked } => (is_checked, false),
        checkbox::Status::Disabled { is_checked } => (is_checked, true),
    };

    let (background, icon_color, border) = if is_checked {
        (
            t.primary,
            t.on_primary,
            rounded(radius::SMALL),
        )
    } else {
        (
            t.surface_container,
            Color::TRANSPARENT,
            stroked(radius::SMALL, 1.0, t.text_variant),
        )
    };

    checkbox::Style {
        background: solid(if is_disabled {
            faded(background, 0.4)
        } else if is_checked {
            background
        } else if matches!(status, checkbox::Status::Hovered { .. }) {
            t.hover(background)
        } else {
            background
        }),
        icon_color: if is_disabled {
            faded(icon_color, 0.6)
        } else {
            icon_color
        },
        border: if is_disabled {
            Border {
                color: faded(border.color, 0.4),
                ..border
            }
        } else {
            border
        },
        text_color: Some(if is_disabled {
            t.text_disabled
        } else {
            t.text
        }),
    }
}

// ---------------------------------------------------------------------------
// Radio
// ---------------------------------------------------------------------------

pub fn radio_style(t: &Tokens, status: radio::Status) -> radio::Style {
    let (is_selected, is_hovered) = match status {
        radio::Status::Active { is_selected } => (is_selected, false),
        radio::Status::Hovered { is_selected } => (is_selected, true),
    };

    radio::Style {
        background: solid(if is_selected {
            Color::TRANSPARENT
        } else if is_hovered {
            t.hover(t.surface_container)
        } else {
            t.surface_container
        }),
        dot_color: if is_selected {
            t.primary
        } else {
            Color::TRANSPARENT
        },
        border_width: if is_selected { 2.0 } else { 1.0 },
        border_color: if is_selected { t.primary } else { t.text_variant },
        text_color: Some(t.text),
    }
}

// ---------------------------------------------------------------------------
// Toggler
// ---------------------------------------------------------------------------

pub fn toggler_style(t: &Tokens, status: toggler::Status) -> toggler::Style {
    let (is_toggled, is_disabled, is_hovered) = match status {
        toggler::Status::Active { is_toggled } => (is_toggled, false, false),
        toggler::Status::Hovered { is_toggled } => (is_toggled, false, true),
        toggler::Status::Disabled { is_toggled } => (is_toggled, true, false),
    };

    let track = if is_toggled {
        t.primary
    } else {
        t.secondary
    };

    toggler::Style {
        background: solid(if is_disabled {
            faded(track, 0.4)
        } else if is_hovered {
            t.hover(track)
        } else {
            track
        }),
        background_border_width: 0.0,
        background_border_color: Color::TRANSPARENT,
        foreground: solid(if is_disabled {
            faded(t.surface, 0.8)
        } else {
            t.surface
        }),
        foreground_border_width: 0.0,
        foreground_border_color: Color::TRANSPARENT,
        text_color: Some(if is_disabled {
            t.text_disabled
        } else {
            t.text
        }),
        border_radius: None,
        padding_ratio: 0.14,
    }
}

// ---------------------------------------------------------------------------
// Slider
// ---------------------------------------------------------------------------

pub fn slider_style(t: &Tokens, status: slider::Status) -> slider::Style {
    let active = match status {
        slider::Status::Active => t.primary,
        slider::Status::Hovered => t.hover(t.primary),
        slider::Status::Dragged => t.pressed(t.primary),
    };

    slider::Style {
        rail: slider::Rail {
            backgrounds: (solid(active), solid(t.slider_track)),
            width: 6.0,
            border: rounded(radius::PILL),
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 10.0 },
            background: solid(if t.is_dark {
                Color::from_rgb8(0xF2, 0xF2, 0xF2)
            } else {
                t.surface
            }),
            border_width: 1.0,
            border_color: if t.is_dark {
                Color::BLACK.scale_alpha(0.20)
            } else {
                Color::BLACK.scale_alpha(0.06)
            },
        },
    }
}

// ---------------------------------------------------------------------------
// Text input / editor
// ---------------------------------------------------------------------------

pub fn text_input_style(t: &Tokens, status: text_input::Status) -> text_input::Style {
    let active = text_input::Style {
        background: solid(t.input),
        border: rounded(radius::CARD),
        placeholder: t.text_summary,
        value: t.text,
        selection: t.primary.scale_alpha(0.30),
    };

    match status {
        text_input::Status::Active => active,
        text_input::Status::Hovered => text_input::Style {
            background: solid(t.hover(t.input)),
            ..active
        },
        text_input::Status::Focused { .. } => text_input::Style {
            border: stroked(radius::CARD, 2.0, t.primary),
            ..active
        },
        text_input::Status::Disabled => text_input::Style {
            background: solid(t.input),
            placeholder: t.text_disabled,
            value: t.text_disabled,
            ..active
        },
    }
}

pub fn text_editor_style(t: &Tokens, status: text_editor::Status) -> text_editor::Style {
    let active = text_editor::Style {
        background: solid(t.input),
        border: rounded(radius::CARD),
        placeholder: t.text_summary,
        value: t.text,
        selection: t.primary.scale_alpha(0.30),
    };

    match status {
        text_editor::Status::Active => active,
        text_editor::Status::Hovered => text_editor::Style {
            background: solid(t.hover(t.input)),
            ..active
        },
        text_editor::Status::Focused { .. } => text_editor::Style {
            border: stroked(radius::CARD, 2.0, t.primary),
            ..active
        },
        text_editor::Status::Disabled => text_editor::Style {
            background: solid(t.input),
            placeholder: t.text_disabled,
            value: t.text_disabled,
            ..active
        },
    }
}

// ---------------------------------------------------------------------------
// Pick list
// ---------------------------------------------------------------------------

pub fn pick_list_style(t: &Tokens, status: pick_list::Status) -> pick_list::Style {
    let active = pick_list::Style {
        text_color: t.text,
        placeholder_color: t.text_summary,
        handle_color: t.text_actions,
        background: solid(t.input),
        border: rounded(radius::CARD),
    };

    match status {
        pick_list::Status::Active => active,
        pick_list::Status::Hovered | pick_list::Status::Opened { .. } => pick_list::Style {
            background: solid(t.hover(t.input)),
            ..active
        },
        pick_list::Status::Disabled => pick_list::Style {
            text_color: t.text_disabled,
            placeholder_color: t.text_disabled,
            handle_color: t.text_disabled,
            background: solid(t.input),
            ..active
        },
    }
}

// ---------------------------------------------------------------------------
// Container
// ---------------------------------------------------------------------------

pub fn container_card_style(t: &Tokens) -> container::Style {
    container::Style {
        text_color: Some(t.text),
        background: Some(solid(t.surface)),
        border: rounded(radius::CARD),
        shadow: elevation::card(),
        snap: true,
    }
}

pub fn container_dialog_style(t: &Tokens) -> container::Style {
    container::Style {
        text_color: Some(t.text),
        background: Some(solid(t.surface)),
        border: rounded(radius::DIALOG),
        shadow: elevation::dialog(),
        snap: true,
    }
}

pub fn container_sheet_style(t: &Tokens) -> container::Style {
    container::Style {
        text_color: Some(t.text),
        background: Some(solid(t.surface)),
        border: Border {
            radius: Radius {
                top_left: radius::SHEET,
                top_right: radius::SHEET,
                bottom_right: 0.0,
                bottom_left: 0.0,
            },
            ..Border::default()
        },
        shadow: elevation::dialog(),
        snap: true,
    }
}

pub fn container_bordered_style(t: &Tokens) -> container::Style {
    container::Style {
        text_color: Some(t.text),
        background: Some(solid(t.surface)),
        border: stroked(radius::CARD, 1.0, t.divider),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn container_dark_style(t: &Tokens) -> container::Style {
    container::Style {
        text_color: Some(faded(t.on_primary, 0.9)),
        background: Some(solid(Color::from_rgb8(0x30, 0x30, 0x30))),
        border: rounded(radius::MENU),
        shadow: elevation::popover(),
        snap: true,
    }
}

pub fn container_semantic_style(
    _t: &Tokens,
    background: Color,
    text: Color,
) -> container::Style {
    container::Style {
        text_color: Some(text),
        background: Some(solid(background)),
        border: rounded(radius::CARD),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn container_primary_style(t: &Tokens) -> container::Style {
    container_semantic_style(t, t.primary, t.on_primary)
}

pub fn container_secondary_style(t: &Tokens) -> container::Style {
    container_semantic_style(t, t.secondary, t.text)
}

pub fn container_success_style(t: &Tokens) -> container::Style {
    container_semantic_style(t, Color::from_rgb8(0x34, 0xC7, 0x59), t.on_primary)
}

pub fn container_warning_style(t: &Tokens) -> container::Style {
    container_semantic_style(t, Color::from_rgb8(0xFF, 0x95, 0x00), t.on_primary)
}

pub fn container_danger_style(t: &Tokens) -> container::Style {
    container_semantic_style(t, t.error, t.on_primary)
}

/// A dark tooltip surface.
pub fn container_tooltip_style(t: &Tokens) -> container::Style {
    container::Style {
        text_color: Some(faded(t.on_primary, 0.9)),
        background: Some(solid(Color::from_rgb8(0x30, 0x30, 0x30))),
        border: rounded(radius::MENU),
        shadow: elevation::popover(),
        snap: true,
    }
}

/// A popover surface.
pub fn container_popover_style(t: &Tokens) -> container::Style {
    container::Style {
        text_color: Some(t.text),
        background: Some(solid(t.surface)),
        border: rounded(radius::CARD),
        shadow: elevation::popover(),
        snap: true,
    }
}

// ---------------------------------------------------------------------------
// Table
// ---------------------------------------------------------------------------

pub fn table_style(t: &Tokens) -> table::Style {
    table::Style {
        separator_x: solid(t.divider),
        separator_y: solid(t.divider),
    }
}

// ---------------------------------------------------------------------------
// Pane grid
// ---------------------------------------------------------------------------

pub fn pane_grid_style(t: &Tokens) -> pane_grid::Style {
    pane_grid::Style {
        hovered_region: pane_grid::Highlight {
            background: solid(t.primary.scale_alpha(0.10)),
            border: stroked(radius::SMALL, 2.0, t.primary),
        },
        hovered_split: pane_grid::Line {
            color: t.primary.scale_alpha(0.5),
            width: 2.0,
        },
        picked_split: pane_grid::Line {
            color: t.primary,
            width: 2.0,
        },
    }
}

// ---------------------------------------------------------------------------
// Scrollable
// ---------------------------------------------------------------------------

pub fn scrollable_style(t: &Tokens, status: scrollable::Status) -> scrollable::Style {
    let thumb = if t.is_dark {
        Color::WHITE.scale_alpha(0.2)
    } else {
        Color::BLACK.scale_alpha(0.2)
    };

    let rail = scrollable::Rail {
        background: None,
        border: rounded(2.0),
        scroller: scrollable::Scroller {
            background: solid(thumb),
            border: rounded(2.0),
        },
    };

    let auto_scroll = scrollable::AutoScroll {
        background: solid(t.surface),
        border: stroked(radius::PILL, 1.0, t.divider),
        shadow: elevation::popover(),
        icon: t.text_summary,
    };

    let hovered_rail = scrollable::Rail {
        scroller: scrollable::Scroller {
            background: solid(t.text_actions),
            ..rail.scroller
        },
        ..rail
    };

    let dragged_rail = scrollable::Rail {
        scroller: scrollable::Scroller {
            background: solid(t.text_summary),
            ..rail.scroller
        },
        ..rail
    };

    match status {
        scrollable::Status::Active { .. } => scrollable::Style {
            container: container::Style::default(),
            vertical_rail: rail,
            horizontal_rail: rail,
            gap: None,
            auto_scroll,
        },
        scrollable::Status::Hovered {
            is_horizontal_scrollbar_hovered,
            is_vertical_scrollbar_hovered,
            ..
        } => scrollable::Style {
            container: container::Style::default(),
            vertical_rail: if is_vertical_scrollbar_hovered {
                hovered_rail
            } else {
                rail
            },
            horizontal_rail: if is_horizontal_scrollbar_hovered {
                hovered_rail
            } else {
                rail
            },
            gap: None,
            auto_scroll,
        },
        scrollable::Status::Dragged {
            is_horizontal_scrollbar_dragged,
            is_vertical_scrollbar_dragged,
            ..
        } => scrollable::Style {
            container: container::Style::default(),
            vertical_rail: if is_vertical_scrollbar_dragged {
                dragged_rail
            } else {
                rail
            },
            horizontal_rail: if is_horizontal_scrollbar_dragged {
                dragged_rail
            } else {
                rail
            },
            gap: None,
            auto_scroll,
        },
    }
}

// ---------------------------------------------------------------------------
// Progress bar
// ---------------------------------------------------------------------------

pub fn progress_bar_style(t: &Tokens, color: Color) -> progress_bar::Style {
    progress_bar::Style {
        background: solid(t.slider_track),
        bar: solid(color),
        border: rounded(radius::PILL),
    }
}

// ---------------------------------------------------------------------------
// Rule
// ---------------------------------------------------------------------------

pub fn rule_style(t: &Tokens) -> rule::Style {
    rule::Style {
        color: t.divider,
        radius: 0.0.into(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    }
}

// ---------------------------------------------------------------------------
// QR code
// ---------------------------------------------------------------------------

#[cfg(feature = "qr_code")]
pub fn qr_code_style(_t: &Tokens) -> qr_code::Style {
    qr_code::Style {
        cell: Color::BLACK,
        background: Color::WHITE,
    }
}

// ---------------------------------------------------------------------------
// Menu
// ---------------------------------------------------------------------------

pub fn menu_style(t: &Tokens) -> menu::Style {
    menu::Style {
        background: solid(t.surface),
        border: rounded(radius::MENU),
        text_color: t.text,
        selected_text_color: t.primary,
        selected_background: solid(t.tertiary_container),
        shadow: elevation::popover(),
    }
}

// ---------------------------------------------------------------------------
// Float
// ---------------------------------------------------------------------------

pub fn float_style(_t: &Tokens) -> float::Style {
    float::Style {
        shadow: elevation::popover(),
        shadow_border_radius: radius::CARD.into(),
    }
}

// ---------------------------------------------------------------------------
// Markdown
// ---------------------------------------------------------------------------

#[cfg(feature = "markdown")]
pub fn markdown_link_style(t: &Tokens) -> Color {
    t.primary
}

#[cfg(feature = "markdown")]
pub fn markdown_inline_code_style(t: &Tokens) -> crate::markdown::InlineCode {
    crate::markdown::InlineCode {
        padding: crate::core::padding::horizontal(4).vertical(1),
        highlight: crate::markdown::Highlight {
            background: solid(t.surface_container),
            border: rounded(radius::SMALL),
        },
        color: t.text,
    }
}

#[cfg(feature = "markdown")]
pub fn markdown_code_block_style(t: &Tokens) -> container::Style {
    container::Style {
        text_color: Some(faded(t.on_primary, 0.9)),
        background: Some(solid(Color::from_rgb8(0x30, 0x30, 0x30))),
        border: rounded(radius::MENU),
        ..container::Style::default()
    }
}

#[cfg(feature = "markdown")]
pub fn markdown_quote_style(t: &Tokens) -> container::Style {
    container::Style {
        text_color: Some(t.text_secondary),
        background: Some(solid(t.surface_container)),
        border: rounded(radius::MENU),
        ..container::Style::default()
    }
}



