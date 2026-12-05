//! Shared container styles for application surfaces.

use iced::widget::container;
use iced::{Background, Border, Color, Shadow, Vector};

use crate::theme::{RadiusToken, Theme};

/// The page background.
#[must_use]
pub fn page(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(theme.ui_palette().background)),
        text_color: Some(theme.ui_palette().text),
        ..container::Style::default()
    }
}

/// A raised card or grouped settings section.
#[must_use]
pub fn card(theme: &Theme) -> container::Style {
    let palette = theme.ui_palette();
    container::Style {
        background: Some(Background::Color(palette.surface)),
        text_color: Some(palette.text),
        border: Border {
            color: palette.border,
            width: 1.0,
            radius: theme.radius(RadiusToken::Lg).into(),
        },
        shadow: Shadow {
            color: palette.shadow,
            offset: Vector::new(0.0, 1.0),
            blur_radius: 3.0,
        },
        ..container::Style::default()
    }
}

/// A flat panel used for sidebars and adjacent regions.
#[must_use]
pub fn panel(theme: &Theme) -> container::Style {
    let palette = theme.ui_palette();
    container::Style {
        background: Some(Background::Color(palette.background_subtle)),
        text_color: Some(palette.text),
        border: Border {
            color: palette.border,
            width: 1.0,
            radius: theme.radius(RadiusToken::Lg).into(),
        },
        ..container::Style::default()
    }
}

/// A dialog or popover surface with an elevated shadow.
#[must_use]
pub fn elevated(theme: &Theme) -> container::Style {
    let palette = theme.ui_palette();
    container::Style {
        background: Some(Background::Color(palette.surface_elevated)),
        text_color: Some(palette.text),
        border: Border {
            color: palette.border_strong,
            width: 1.0,
            radius: theme.radius(RadiusToken::Xl).into(),
        },
        shadow: Shadow {
            color: palette.shadow,
            offset: Vector::new(0.0, 6.0),
            blur_radius: 24.0,
        },
        ..container::Style::default()
    }
}

/// A dimming layer placed behind a modal.
#[must_use]
pub fn scrim(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(theme.ui_palette().scrim)),
        ..container::Style::default()
    }
}

/// A compact tooltip bubble.
#[must_use]
pub fn tooltip(theme: &Theme) -> container::Style {
    let palette = theme.ui_palette();
    container::Style {
        background: Some(Background::Color(palette.surface_elevated)),
        text_color: Some(palette.text),
        border: Border {
            color: palette.border_strong,
            width: 1.0,
            radius: theme.radius(RadiusToken::Sm).into(),
        },
        shadow: Shadow {
            color: palette.shadow,
            offset: Vector::new(0.0, 2.0),
            blur_radius: 8.0,
        },
        ..container::Style::default()
    }
}

/// A solid color container style with no border.
#[must_use]
pub fn solid(color: Color) -> container::Style {
    container::Style {
        background: Some(Background::Color(color)),
        ..container::Style::default()
    }
}
