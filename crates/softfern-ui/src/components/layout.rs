//! Toolbars, sidebars, dividers, and page surfaces.

use iced::widget::{container, rule, Container, Rule};
use iced::{Border, Element, Length, Padding, Theme as IcedTheme};

use crate::styles;
use crate::theme::{RadiusToken, Space, Theme};

/// Wraps content in a full-size page with the theme background.
#[must_use]
pub fn page<'a, Message>(
    theme: &Theme,
    content: impl Into<Element<'a, Message>>,
) -> Container<'a, Message> {
    let theme = theme.clone();
    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_iced_theme| styles::page(&theme))
}

/// Creates a horizontal toolbar.
#[must_use]
pub fn toolbar<'a, Message>(
    theme: &Theme,
    content: impl Into<Element<'a, Message>>,
) -> Container<'a, Message> {
    let theme = theme.clone();
    container(content)
        .width(Length::Fill)
        .padding(Padding::from([
            theme.space(Space::Sm),
            theme.space(Space::Lg),
        ]))
        .style(move |_iced_theme| {
            let palette = theme.ui_palette();
            iced::widget::container::Style {
                background: Some(iced::Background::Color(palette.surface)),
                text_color: Some(palette.text),
                border: Border {
                    color: palette.border,
                    width: 1.0,
                    radius: theme.radius(RadiusToken::Sm).into(),
                },
                ..iced::widget::container::Style::default()
            }
        })
}

/// Creates a sidebar panel.
///
/// The default width is 260 logical pixels, scaled by the theme. Use
/// [`sidebar_with_width`] for a custom width.
#[must_use]
pub fn sidebar<'a, Message>(
    theme: &Theme,
    content: impl Into<Element<'a, Message>>,
) -> Container<'a, Message> {
    sidebar_with_width(theme, 260.0, content)
}

/// Creates a sidebar with a custom unscaled width in logical pixels.
#[must_use]
pub fn sidebar_with_width<'a, Message>(
    theme: &Theme,
    width: f32,
    content: impl Into<Element<'a, Message>>,
) -> Container<'a, Message> {
    let theme = theme.clone();
    container(content)
        .width(Length::Fixed(width * theme.scale))
        .height(Length::Fill)
        .padding(theme.space(Space::Lg))
        .style(move |_iced_theme| styles::panel(&theme))
}

/// Creates a horizontal divider.
#[must_use]
pub fn divider(theme: &Theme) -> Rule<'static, IcedTheme> {
    horizontal_divider(theme)
}

/// Creates a horizontal divider.
#[must_use]
pub fn horizontal_divider(theme: &Theme) -> Rule<'static, IcedTheme> {
    let color = theme.ui_palette().border;
    rule::horizontal(1.0).style(move |_iced_theme| rule::Style {
        color,
        radius: 0.0.into(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    })
}

/// Creates a vertical divider.
#[must_use]
pub fn vertical_divider(theme: &Theme) -> Rule<'static, IcedTheme> {
    let color = theme.ui_palette().border;
    rule::vertical(1.0).style(move |_iced_theme| rule::Style {
        color,
        radius: 0.0.into(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    })
}
