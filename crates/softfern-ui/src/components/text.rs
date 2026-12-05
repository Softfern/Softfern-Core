//! Theme-aware text helpers.

use iced::widget::{self, Text};

use crate::theme::{TextRole, Theme};

/// Builds text with a semantic role, font, size, and color.
#[must_use]
pub fn styled<'a>(theme: &Theme, content: impl Into<String>, role: TextRole) -> Text<'a> {
    let palette = theme.ui_palette();
    let color = match role {
        TextRole::Caption => palette.text_muted,
        TextRole::Body | TextRole::Title | TextRole::Heading | TextRole::Display => palette.text,
        TextRole::Label => palette.text_secondary,
    };

    widget::text(content.into())
        .size(theme.font_size(role))
        .font(theme.font(role))
        .color(color)
}

/// Large display text.
#[must_use]
pub fn display<'a>(theme: &Theme, content: impl Into<String>) -> Text<'a> {
    styled(theme, content, TextRole::Display)
}

/// A page heading.
#[must_use]
pub fn heading<'a>(theme: &Theme, content: impl Into<String>) -> Text<'a> {
    styled(theme, content, TextRole::Heading)
}

/// A section title.
#[must_use]
pub fn title<'a>(theme: &Theme, content: impl Into<String>) -> Text<'a> {
    styled(theme, content, TextRole::Title)
}

/// Standard body copy.
#[must_use]
pub fn body<'a>(theme: &Theme, content: impl Into<String>) -> Text<'a> {
    styled(theme, content, TextRole::Body)
}

/// A control or form label.
#[must_use]
pub fn label<'a>(theme: &Theme, content: impl Into<String>) -> Text<'a> {
    styled(theme, content, TextRole::Label)
}

/// Small supporting text.
#[must_use]
pub fn caption<'a>(theme: &Theme, content: impl Into<String>) -> Text<'a> {
    styled(theme, content, TextRole::Caption)
}

/// Monospace text for code, paths, and shortcuts.
#[must_use]
pub fn mono<'a>(theme: &Theme, content: impl Into<String>) -> Text<'a> {
    widget::text(content.into())
        .size(theme.font_size(TextRole::Body))
        .font(theme.typography.monospace)
        .color(theme.ui_palette().text_secondary)
}
